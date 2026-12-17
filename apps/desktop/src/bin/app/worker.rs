//! Background work for the tray app: tracking, uploading and linking, on its
//! own thread. It writes [`State`] and pokes the UI; the UI sends [`Cmd`]s.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::sync::{mpsc, watch, Notify};
use tracing::{info, warn};

use rl_tracker::api::{Api, Granted, LastMatch, SessionInfo};
use rl_tracker::config::Config;
use rl_tracker::engine::{self, Event, Listener, Output, Uploader};
use rl_tracker::queue::Queue;
use rl_tracker::statsapi;
use rl_tracker::tracker::Identity;

use crate::overlay::{self, Tone};
use crate::platform;
use crate::update::{self, Release};

/// Also the check-in that shows "Client online" on the website (which counts a
/// client as offline after 3 minutes without one).
const ME_REFRESH: Duration = Duration::from_secs(60);
/// How often a running app looks for a new version (also once at startup).
const UPDATE_CHECK: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Debug, Clone, Default, PartialEq)]
pub enum UpdateStatus {
    /// Not built by the release workflow: no updates.
    Off,
    #[default]
    Idle,
    Checking,
    /// Only after "Check for updates".
    UpToDate,
    Available(String),
    Installing(String),
    Failed(String),
}

/// Rocket League's Stats API setting (see `rl_tracker::statsapi`).
#[derive(Debug, Clone, Default, PartialEq)]
pub enum StatsApi {
    /// Not checked yet, or the game wasn't found: nothing to show.
    #[default]
    Unknown,
    On,
    /// Off in these setting files: no matches can be tracked.
    Off(Vec<PathBuf>),
    Enabling,
    /// Turned on by the app: the game needs a restart to pick it up.
    JustEnabled,
    Failed(String),
}

enum UpdateMsg {
    Checked { manual: bool, result: Result<Option<Release>> },
    Installed(Result<()>),
}

/// What the window and tray show.
#[derive(Debug, Clone, Default)]
pub struct State {
    pub server: String,
    /// Has a token (even if the server since rejected it).
    pub linked: bool,
    pub game: bool,
    pub user: Option<String>,
    /// From the website: the current session and the last recorded match.
    pub session: Option<SessionInfo>,
    pub last_result: Option<LastMatch>,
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
    pub update: UpdateStatus,
    pub stats_api: StatsApi,
    /// The new version is in place and started: the window should quit.
    pub restart: bool,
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
    CheckForUpdates,
    InstallUpdate,
    /// Turn on Rocket League's Stats API (asks for administrator rights if needed).
    EnableStatsApi,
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
    // Fetches the session again right after an upload, instead of on the next tick.
    let me_now = Arc::new(Notify::new());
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
        let me_now = me_now.clone();
        Arc::new(move |ev: Event| match ev {
            Event::GameConnected => update(&|s| {
                s.game = true;
                // It's evidently on.
                if matches!(s.stats_api, StatsApi::Off(_) | StatsApi::JustEnabled | StatsApi::Failed(_)) {
                    s.stats_api = StatsApi::On;
                }
            }),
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
            Event::Uploaded { queued, status, summary } => {
                if let Some(m) = summary.filter(|_| status != "duplicate") {
                    // Not for a backlog of old matches (e.g. after being offline).
                    let recent = chrono::Utc::now() - m.ended_at < chrono::Duration::minutes(15);
                    if recent {
                        let (tone, text) = if status == "paused" {
                            (Tone::Warn, "Not recorded: tracking is paused on the website".to_string())
                        } else {
                            upload_notice(&m)
                        };
                        overlay::show("RL Tracker · Match uploaded", &text, tone);
                    }
                }
                if status != "duplicate" {
                    me_now.notify_one();
                }
                update(&|s| {
                    s.queued = queued;
                    s.problem = None;
                });
            }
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
    let mut update_timer = tokio::time::interval(UPDATE_CHECK);
    let (update_tx, mut update_rx) = mpsc::unbounded_channel::<UpdateMsg>();
    let mut release: Option<Release> = None;
    if update::repo().is_none() {
        update(&|s| s.update = UpdateStatus::Off);
    }
    let check_for_updates = |manual: bool| {
        let tx = update_tx.clone();
        tokio::spawn(async move {
            let result = update::check().await;
            let _ = tx.send(UpdateMsg::Checked { manual, result });
        });
    };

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
                    update(&|s| {
                        s.user = None;
                        s.session = None;
                        s.last_result = None;
                        s.linked = false;
                        s.unauthorized = false;
                        s.problem = None;
                        s.server = server.clone();
                    });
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
                        let tone = if ok && msg.starts_with("MMR ") { Tone::Good } else { Tone::Warn };
                        overlay::show("RL Tracker · Screenshot", &msg, tone);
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
                Cmd::CheckForUpdates => {
                    if update::repo().is_some() {
                        update(&|s| s.update = UpdateStatus::Checking);
                        check_for_updates(true);
                    }
                }
                Cmd::InstallUpdate => {
                    let Some(rel) = release.clone() else { continue };
                    if matches!(state.lock().unwrap().update, UpdateStatus::Installing(_)) { continue }
                    info!("updating to {}", rel.version);
                    update(&|s| s.update = UpdateStatus::Installing(rel.version.clone()));
                    let tx = update_tx.clone();
                    tokio::spawn(async move {
                        let _ = tx.send(UpdateMsg::Installed(update::install(&rel).await));
                    });
                }
                Cmd::EnableStatsApi => {
                    let StatsApi::Off(inis) = state.lock().unwrap().stats_api.clone() else { continue };
                    update(&|s| s.stats_api = StatsApi::Enabling);
                    let update = update.clone();
                    tokio::spawn(async move {
                        let res = tokio::task::spawn_blocking(move || enable_stats_api(&inis))
                            .await
                            .unwrap_or_else(|e| Err(e.to_string()));
                        let status = match res {
                            Ok(()) => StatsApi::JustEnabled,
                            Err(msg) => {
                                warn!("couldn't turn on the Stats API: {msg}");
                                StatsApi::Failed(msg)
                            }
                        };
                        update(&|s| s.stats_api = status.clone());
                    });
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
            _ = update_timer.tick() => {
                if update::repo().is_some() {
                    check_for_updates(false);
                }
            },
            Some(msg) = update_rx.recv() => match msg {
                UpdateMsg::Checked { manual, result } => match result {
                    Ok(Some(rel)) => {
                        info!("version {} is available", rel.version);
                        let v = rel.version.clone();
                        release = Some(rel);
                        update(&|s| if !matches!(s.update, UpdateStatus::Installing(_)) { s.update = UpdateStatus::Available(v.clone()) });
                    }
                    Ok(None) => update(&|s| if matches!(s.update, UpdateStatus::Checking | UpdateStatus::Failed(_)) {
                        s.update = if manual { UpdateStatus::UpToDate } else { UpdateStatus::Idle };
                    }),
                    Err(e) => {
                        warn!("update check failed: {e:#}");
                        if manual {
                            let msg = format!("Couldn't check for updates: {e}");
                            update(&|s| s.update = UpdateStatus::Failed(msg.clone()));
                        }
                    }
                },
                UpdateMsg::Installed(Ok(())) => update(&|s| s.restart = true),
                UpdateMsg::Installed(Err(e)) => {
                    warn!("update failed: {e:#}");
                    let msg = format!("Update failed: {e}");
                    update(&|s| s.update = UpdateStatus::Failed(msg.clone()));
                }
            },
            _ = me_timer.tick() => {
                check_stats_api(&state, &update);
                refresh_and_save(&mut cfg, &dir, &identity_tx, &update).await;
            },
            _ = me_now.notified() => refresh_and_save(&mut cfg, &dir, &identity_tx, &update).await,
        }
    }
}

/// Looks at the game's setting file (not while the game is connected, which
/// shows it's on) and updates the status, keeping one the user should still see.
fn check_stats_api(state: &Shared, update: &impl Fn(&dyn Fn(&mut State))) {
    if state.lock().unwrap().game {
        return;
    }
    let installs = statsapi::find_installs();
    let off: Vec<PathBuf> =
        installs.iter().map(|i| i.ini()).filter(|ini| statsapi::read(ini).is_ok_and(|s| !s.enabled())).collect();
    let found = if installs.is_empty() {
        StatsApi::Unknown
    } else if off.is_empty() {
        StatsApi::On
    } else {
        StatsApi::Off(off)
    };
    let current = state.lock().unwrap().stats_api.clone();
    let next = match (&current, &found) {
        (StatsApi::Enabling, _) | (StatsApi::JustEnabled, StatsApi::On) | (StatsApi::Failed(_), StatsApi::Off(_)) => current.clone(),
        _ => found,
    };
    if next != current {
        if let StatsApi::Off(inis) = &next {
            info!("the Stats API is off in {}", inis.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", "));
        }
        update(&|s| s.stats_api = next.clone());
    }
}

/// Turns the API on in each file, as administrator where the folder needs it.
fn enable_stats_api(inis: &[PathBuf]) -> std::result::Result<(), String> {
    for ini in inis {
        match statsapi::enable(ini) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
                info!("{} needs administrator rights; asking", ini.display());
                match platform::enable_stats_api_elevated(ini) {
                    Ok(0) => {}
                    Ok(code) => return Err(format!("Couldn't change the game's settings (code {code})")),
                    // ERROR_CANCELLED: "No" on the Windows prompt.
                    Err(e) if e.raw_os_error() == Some(1223) => return Err("Windows asked for permission and it was declined".into()),
                    Err(e) => return Err(format!("Couldn't ask for permission: {e}")),
                }
            }
            Err(e) => return Err(format!("Couldn't change {}: {e}", ini.display())),
        }
        if !statsapi::read(ini).is_ok_and(|s| s.enabled()) {
            return Err(format!("{} still has the Stats API off", ini.display()));
        }
        info!("turned on the Stats API in {}", ini.display());
    }
    Ok(())
}

/// Fetches the account's name and in-game IDs (used to recognise you).
async fn refresh_and_save(
    cfg: &mut Config,
    dir: &Path,
    identity: &watch::Sender<Identity>,
    update: &impl Fn(&dyn Fn(&mut State)),
) {
    if cfg.token.is_none() {
        return;
    }
    let before = (cfg.user_name.clone(), cfg.me_ids.clone());
    refresh_me(cfg, identity, update).await;
    if (cfg.user_name.clone(), cfg.me_ids.clone()) != before {
        save(cfg, dir);
    }
}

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
            let (session, last) = (me.session, me.last_match);
            update(&|s| {
                s.user = Some(name.clone());
                s.session = session.clone();
                s.last_result = last.clone();
                s.unauthorized = false;
            });
        }
        Ok(None) => update(&|s| s.unauthorized = true),
        Err(e) => warn!("can't reach {} ({e})", cfg.server()),
    }
}

/// "Win · 4–3 · MMR 933 (+10)", coloured by the result.
fn upload_notice(m: &rl_tracker::summary::MatchSummary) -> (Tone, String) {
    let (tone, result) = match (m.won, m.abandoned) {
        (_, true) => (Tone::Warn, "Left"),
        (Some(true), _) => (Tone::Good, "Win"),
        (Some(false), _) => (Tone::Bad, "Loss"),
        (None, _) => (Tone::Warn, "Match"),
    };
    let (mine, theirs) = match m.my_team {
        Some(1) => (m.orange_score, m.blue_score),
        _ => (m.blue_score, m.orange_score),
    };
    let mut text = format!("{result} · {mine}–{theirs}{}", if m.overtime { " OT" } else { "" });
    if let Some(mmr) = m.me().and_then(|p| p.mmr) {
        text.push_str(&format!(" · MMR {mmr}"));
        if let Some(change) = m.me().and_then(|p| p.mmr_change) {
            text.push_str(&format!(" ({}{})", if change >= 0 { "+" } else { "−" }, change.abs()));
        }
    } else {
        text.push_str(&format!(" · {}", m.playlist.label()));
    }
    (tone, text)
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
