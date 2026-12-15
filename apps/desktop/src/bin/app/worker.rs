//! Background work for the tray app: tracking, uploading and linking, on its
//! own thread. It writes [`State`] and pokes the UI; the UI sends [`Cmd`]s.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::sync::{mpsc, watch, Notify};
use tracing::{info, warn};

use rl_tracker::api::{Api, Granted};
use rl_tracker::config::Config;
use rl_tracker::engine::{self, Event, Listener, Output, Uploader};
use rl_tracker::queue::Queue;
use rl_tracker::tracker::Identity;

/// Also the check-in that shows "Client online" on the website (which counts a
/// client as offline after 3 minutes without one).
const ME_REFRESH: Duration = Duration::from_secs(60);

/// What the window and tray show.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub server: String,
    /// Has a token (even if the server since rejected it).
    pub linked: bool,
    pub game: bool,
    pub user: Option<String>,
    pub unauthorized: bool,
    /// The code waiting for approval in the browser, and the page to approve it on.
    pub linking: Option<String>,
    pub link_url: Option<String>,
    pub queued: usize,
    pub last_match: Option<String>,
    /// The last match is held until then (screenshots can still be added).
    pub held_until: Option<Instant>,
    pub held_stem: Option<String>,
    pub held_shots: usize,
    /// Result of the last screenshot, for the window.
    pub shot_message: Option<(bool, String)>,
    pub hold_secs: u64,
    pub screenshot_key: String,
    pub problem: Option<String>,
}

pub enum Cmd {
    Link,
    CancelLink,
    Unlink,
    /// Change the website (only while not linked); `None` = the built-in default.
    SetServer(Option<String>),
    /// Screenshot Rocket League (the hotkey) and attach it to the held match.
    Screenshot,
    SetHold(u64),
    SetScreenshotKey(String),
}

pub type Shared = Arc<Mutex<State>>;
pub type Poke = Arc<dyn Fn() + Send + Sync>;

/// Runs tracking, uploading and linking on the background thread.
pub async fn run(dir: PathBuf, state: Shared, mut cmds: mpsc::UnboundedReceiver<Cmd>, poke: Poke) {
    let mut cfg = Config::load(&dir).unwrap_or_else(|e| {
        warn!("{e:#}; starting with a fresh config");
        Config::default()
    });
    let queue = Queue::new(&dir);
    let wake = Arc::new(Notify::new());
    let update = {
        let state = state.clone();
        let poke = poke.clone();
        move |f: &dyn Fn(&mut State)| {
            f(&mut state.lock().unwrap());
            poke();
        }
    };
    update(&|s| {
        s.hold_secs = cfg.hold_seconds();
        s.screenshot_key = cfg.screenshot_key().to_string();
        s.server = cfg.server().to_string();
        s.linked = cfg.token.is_some();
        s.user = cfg.user_name.clone().filter(|_| cfg.token.is_some());
        s.queued = queue.pending().len();
    });

    let listener: Listener = {
        let update = update.clone();
        Arc::new(move |ev: Event| match ev {
            Event::GameConnected => update(&|s| s.game = true),
            Event::GameDisconnected => update(&|s| s.game = false),
            Event::MatchFinished(m) => {
                let line = m.display_line().split_whitespace().collect::<Vec<_>>().join(" ");
                update(&|s| s.last_match = Some(line.clone()));
            }
            Event::Queued { queued } => update(&|s| s.queued = queued),
            Event::Held { stem, secs } => update(&|s| {
                s.held_until = Some(Instant::now() + Duration::from_secs(secs));
                s.held_stem = Some(stem.clone());
                s.held_shots = 0;
                s.shot_message = None;
            }),
            Event::Released { held_left, queued } => update(&|s| {
                s.queued = queued;
                if held_left == 0 {
                    s.held_until = None;
                    s.held_stem = None;
                }
            }),
            Event::Uploaded { queued, .. } => update(&|s| {
                s.queued = queued;
                s.problem = None;
            }),
            Event::UploadRetrying { why, queued } => {
                warn!("upload problem: {why}");
                update(&|s| {
                    s.queued = queued;
                    s.problem = Some(format!("Can't upload right now ({queued} waiting)"));
                })
            }
            Event::Unauthorized => update(&|s| s.unauthorized = true),
        })
    };

    let (identity_tx, identity_rx) = watch::channel(Identity { me: cfg.me_ids.clone() });
    let mut uploader = Uploader::new(queue.clone(), wake.clone(), listener.clone());
    if let Some(token) = cfg.token.clone() {
        match Api::new(cfg.server()) {
            Ok(api) => uploader.start(api, token),
            Err(e) => warn!("{e}"),
        }
    }

    let hold = Arc::new(AtomicU64::new(cfg.hold_seconds()));
    tokio::spawn(engine::release_loop(queue.clone(), hold.clone(), wake.clone(), listener.clone()));
    tokio::spawn(engine::run_game(
        engine::default_game_addr(),
        identity_rx,
        Output { json: false, log: None, queue: Some((queue.clone(), wake)), hold: Some(hold.clone()), listener },
    ));

    let (done_tx, mut done_rx) = mpsc::unbounded_channel::<Result<Granted>>();
    let mut linking: Option<tokio::task::JoinHandle<()>> = None;
    let mut me_timer = tokio::time::interval(ME_REFRESH);

    loop {
        tokio::select! {
            Some(cmd) = cmds.recv() => match cmd {
                Cmd::Link => {
                    if let Some(t) = linking.take() { t.abort(); }
                    let Ok(api) = Api::new(cfg.server()) else { continue };
                    let done = done_tx.clone();
                    let update = update.clone();
                    update(&|s| s.problem = None);
                    linking = Some(tokio::spawn(async move {
                        let res = engine::device_link(&api, &engine::device_name(), |code| {
                            let user_code = code.user_code.clone();
                            let url = code.verification_uri_complete.clone();
                            update(&|s| {
                                s.linking = Some(user_code.clone());
                                s.link_url = Some(url.clone());
                            });
                            let _ = open::that_detached(&code.verification_uri_complete);
                        })
                        .await;
                        let _ = done.send(res);
                    }));
                }
                Cmd::CancelLink => {
                    if let Some(t) = linking.take() { t.abort(); }
                    update(&|s| { s.linking = None; s.link_url = None; });
                }
                Cmd::Unlink => {
                    uploader.stop();
                    if let (Some(token), Ok(api)) = (cfg.token.clone(), Api::new(cfg.server())) {
                        if let Err(e) = api.unlink(&token).await {
                            warn!("couldn't tell the server about unlinking: {e}");
                        }
                    }
                    cfg.forget_link();
                    save(&cfg, &dir);
                    let _ = identity_tx.send(Identity::default());
                    let server = cfg.server().to_string();
                    update(&|s| { s.user = None; s.linked = false; s.unauthorized = false; s.problem = None; s.server = server.clone(); });
                    info!("unlinked");
                }
                Cmd::Screenshot => {
                    let held = { let s = state.lock().unwrap(); s.held_stem.clone().filter(|_| s.held_until.is_some()) };
                    let stem = held.clone().unwrap_or_else(|| format!("{}-no-match", chrono::Utc::now().timestamp_millis()));
                    let (dir, queue, update) = (dir.clone(), queue.clone(), update.clone());
                    tokio::spawn(async move {
                        let res = tokio::task::spawn_blocking(move || screenshot_and_read(&dir, &queue, &stem, held.is_some())).await;
                        let (ok, msg) = match res {
                            Ok(Ok(msg)) => (true, msg),
                            Ok(Err(e)) => {
                                warn!("screenshot failed: {e:#}");
                                (false, format!("Screenshot failed: {e}"))
                            }
                            Err(e) => (false, format!("Screenshot failed: {e}")),
                        };
                        let attached = held_now(&ok, &msg);
                        update(&|s| {
                            if attached { s.held_shots += 1; }
                            s.shot_message = Some((ok, msg.clone()));
                        });
                    });
                }
                Cmd::SetHold(secs) => {
                    let secs = secs.min(600);
                    hold.store(secs, Ordering::Relaxed);
                    cfg.hold_seconds = Some(secs);
                    save(&cfg, &dir);
                    update(&|s| s.hold_secs = secs);
                }
                Cmd::SetScreenshotKey(key) => {
                    cfg.screenshot_key = Some(key.clone());
                    save(&cfg, &dir);
                    update(&|s| s.screenshot_key = key.clone());
                }
                Cmd::SetServer(server) => {
                    if cfg.token.is_some() || linking.is_some() {
                        continue; // the menu disables this; a link belongs to one server
                    }
                    cfg.server = server;
                    save(&cfg, &dir);
                    let server = cfg.server().to_string();
                    info!("server set to {server}");
                    update(&|s| { s.server = server.clone(); s.problem = None; });
                }
            },
            Some(res) = done_rx.recv() => {
                linking = None;
                match res {
                    Ok(granted) => {
                        info!("linked as {}", granted.user.name);
                        cfg.token = Some(granted.access_token);
                        cfg.device_id = Some(granted.device_id);
                        cfg.user_name = Some(granted.user.name.clone());
                        cfg.me_ids.clear();
                        refresh_me(&mut cfg, &identity_tx, &update).await;
                        save(&cfg, &dir);
                        if let (Some(token), Ok(api)) = (cfg.token.clone(), Api::new(cfg.server())) {
                            uploader.start(api, token);
                        }
                        let name = granted.user.name.clone();
                        update(&|s| { s.linking = None; s.link_url = None; s.linked = true; s.user = Some(name.clone()); s.unauthorized = false; });
                    }
                    Err(e) => {
                        warn!("linking failed: {e:#}");
                        let msg = format!("Linking failed: {e}");
                        update(&|s| { s.linking = None; s.link_url = None; s.problem = Some(msg.clone()); });
                    }
                }
            },
            _ = me_timer.tick() => {
                if cfg.token.is_some() {
                    let before = (cfg.user_name.clone(), cfg.me_ids.clone());
                    refresh_me(&mut cfg, &identity_tx, &update).await;
                    if (cfg.user_name.clone(), cfg.me_ids.clone()) != before {
                        save(&cfg, &dir);
                    }
                }
            },
        }
    }
}

/// Fetches the account's name and in-game IDs (used to recognise you).
async fn refresh_me(cfg: &mut Config, identity: &watch::Sender<Identity>, update: &impl Fn(&dyn Fn(&mut State))) {
    let (Some(token), Ok(api)) = (cfg.token.clone(), Api::new(cfg.server())) else { return };
    match api.me(&token).await {
        Ok(Some(me)) => {
            cfg.user_name = Some(me.user.name.clone());
            cfg.me_ids = me.player_accounts.iter().map(|a| a.primary_id.clone()).collect();
            let ids = cfg.me_ids.clone();
            identity.send_if_modified(|i| {
                let changed = i.me != ids;
                if changed {
                    i.me = ids.clone();
                }
                changed
            });
            let name = me.user.name;
            update(&|s| {
                s.user = Some(name.clone());
                s.unauthorized = false;
            });
        }
        Ok(None) => update(&|s| s.unauthorized = true),
        Err(e) => warn!("can't reach {} ({e})", cfg.server()),
    }
}

fn save(cfg: &Config, dir: &Path) {
    if let Err(e) = cfg.save(dir) {
        warn!("couldn't save the config: {e:#}");
    }
}

/// Takes a screenshot, reads MMR from it and adds it to the held match.
/// Returns the line to show.
fn screenshot_and_read(dir: &Path, queue: &Queue, stem: &str, held: bool) -> Result<String> {
    let (path, image) = rl_tracker::capture::capture_rocket_league(dir, stem)?;
    info!("screenshot saved: {}", path.display());
    let Some(mut summary) = queue.read_held(stem).filter(|_| held) else {
        return Ok("Screenshot saved (no match waiting)".into());
    };
    let readings = rl_tracker::scoreboard::read_screenshot(&image, &summary.players, summary.winner_team)?;
    for r in &readings {
        let p = &mut summary.players[r.player];
        p.mmr = Some(r.mmr);
        if r.change.is_some() {
            p.mmr_change = r.change;
        }
    }
    info!("read MMR for {} of {} players", readings.len(), summary.players.len());
    queue.update_held(&summary)?;
    let me = summary.players.iter().find(|p| p.is_me);
    Ok(match me.and_then(|p| p.mmr.map(|m| (m, p.mmr_change))) {
        Some((mmr, Some(change))) => format!("MMR {mmr} ({change:+}) added"),
        Some((mmr, None)) => format!("MMR {mmr} added"),
        None if readings.is_empty() => "No MMR found: take it on the scoreboard".into(),
        None => format!("MMR read for {} players, not you", readings.len()),
    })
}

/// Whether a screenshot result counts toward the held match.
fn held_now(ok: &bool, msg: &str) -> bool {
    *ok && !msg.starts_with("Screenshot saved (no match")
}
