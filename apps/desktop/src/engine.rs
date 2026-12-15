//! The parts both front ends run: the game connection loop, where finished
//! matches go, the uploader and the device-link flow. Front ends follow along
//! through a [`Listener`].

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Result};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;
use tokio::sync::{watch, Notify};
use tokio::task::JoinHandle;
use tracing::{info, warn};

use crate::api::{Api, DeviceCode, Granted, Poll};
use crate::decoder::Decoder;
use crate::queue::{self, Queue};
use crate::summary::MatchSummary;
use crate::tracker::{Identity, Tracker, TrackerEvent};

const RECONNECT_DELAY: Duration = Duration::from_secs(3);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(250);

/// What happened, for a front end to show.
#[derive(Debug, Clone)]
pub enum Event {
    GameConnected,
    GameDisconnected,
    MatchFinished(Box<MatchSummary>),
    /// The match was saved to the upload queue.
    Queued { queued: usize },
    /// The match is held for `secs` before it may upload (screenshots can be added).
    Held { stem: String, secs: u64 },
    /// Held matches became uploadable.
    Released { held_left: usize, queued: usize },
    /// `summary`: the match that was uploaded (if its file could be read back).
    Uploaded { status: String, queued: usize, summary: Option<Box<crate::summary::MatchSummary>> },
    UploadRetrying { why: String, queued: usize },
    /// The server refuses this client's token.
    Unauthorized,
}

pub type Listener = Arc<dyn Fn(Event) + Send + Sync>;

pub fn no_listener() -> Listener {
    Arc::new(|_| {})
}

/// Where finished matches go.
pub struct Output {
    pub json: bool,
    pub log: Option<PathBuf>,
    /// Queue matches for upload (the uploader picks them up when linked).
    pub queue: Option<(Queue, Arc<Notify>)>,
    /// Hold each match this many seconds before it may upload (see [`release_loop`]).
    pub hold: Option<Arc<AtomicU64>>,
    pub listener: Listener,
}

/// Connects to the game, reads until it closes the socket, and reconnects forever.
/// `identity` can change while running (e.g. after linking).
pub async fn run_game(addr: String, mut identity: watch::Receiver<Identity>, out: Output) {
    let mut tracker = Tracker::new(identity.borrow_and_update().clone());
    let mut warned = false;
    loop {
        match tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(&addr)).await {
            Ok(Ok(stream)) => {
                info!("connected to the game");
                (out.listener)(Event::GameConnected);
                warned = false;
                if let Err(e) = read_stream(stream, &mut tracker, &mut identity, &out).await {
                    warn!("connection error: {e}");
                }
                for ev in tracker.on_disconnect() {
                    report(ev, &out);
                }
                (out.listener)(Event::GameDisconnected);
                info!("disconnected; waiting for the game");
            }
            Ok(Err(e)) if !warned => {
                warn!("can't reach the Stats API ({e}). Is Rocket League running with PacketSendRate > 0?");
                warned = true;
            }
            Err(_) if !warned => {
                warn!("timed out connecting to {addr}");
                warned = true;
            }
            _ => {}
        }
        if identity.has_changed().unwrap_or(false) {
            tracker.set_identity(identity.borrow_and_update().clone());
        }
        tokio::time::sleep(RECONNECT_DELAY).await;
    }
}

async fn read_stream(
    mut stream: TcpStream,
    tracker: &mut Tracker,
    identity: &mut watch::Receiver<Identity>,
    out: &Output,
) -> Result<()> {
    let mut decoder = Decoder::new();
    let mut buf = vec![0u8; 64 * 1024];
    let mut ticker = tokio::time::interval(TICK);

    loop {
        tokio::select! {
            read = stream.read(&mut buf) => {
                let n = read?;
                if n == 0 {
                    return Ok(()); // game closed the connection
                }
                let now = Instant::now();
                for msg in decoder.push(&buf[..n]) {
                    for ev in tracker.handle(&msg, now) {
                        report(ev, out);
                    }
                }
            }
            _ = ticker.tick() => {
                if identity.has_changed().unwrap_or(false) {
                    tracker.set_identity(identity.borrow_and_update().clone());
                }
                for ev in tracker.tick(Instant::now()) {
                    report(ev, out);
                }
            }
        }
    }
}

fn report(ev: TrackerEvent, out: &Output) {
    match ev {
        TrackerEvent::MatchStarted { guid } => info!("match started ({guid})"),
        TrackerEvent::MatchFinished(summary) => {
            info!("{}", summary.display_line());
            if out.json {
                println!("{}", serde_json::to_string_pretty(&summary).unwrap_or_default());
            }
            if let Some(path) = &out.log {
                if let Err(e) = append_jsonl(path, &summary) {
                    warn!("couldn't write {}: {e}", path.display());
                }
            }
            let hold = out.hold.as_ref().map(|h| h.load(Ordering::Relaxed)).filter(|&s| s > 0);
            let queued = out.queue.as_ref().map(|(queue, wake)| {
                let pushed = match hold {
                    Some(_) => queue.push_held(&summary),
                    None => queue.push(&summary),
                };
                match pushed {
                    Ok(_) if hold.is_none() => wake.notify_one(),
                    Ok(_) => {}
                    Err(e) => warn!("couldn't queue the match for upload: {e}"),
                }
                queue.pending().len()
            });
            let stem = Queue::stem(&summary);
            (out.listener)(Event::MatchFinished(Box::new(summary)));
            if let Some(queued) = queued {
                match hold {
                    Some(secs) => (out.listener)(Event::Held { stem, secs }),
                    None => (out.listener)(Event::Queued { queued }),
                }
            }
        }
    }
}

fn append_jsonl(path: &PathBuf, summary: &MatchSummary) -> Result<()> {
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "{}", serde_json::to_string(summary)?)?;
    Ok(())
}

/// Releases held matches once their hold is over (checked every second; the
/// hold can change while running). Also releases leftovers from a previous run.
pub async fn release_loop(queue: Queue, hold: Arc<AtomicU64>, wake: Arc<Notify>, listener: Listener) {
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        tick.tick().await;
        let released = queue.release_due(Duration::from_secs(hold.load(Ordering::Relaxed)));
        if released > 0 {
            info!("{released} held match(es) ready to upload");
            wake.notify_one();
            listener(Event::Released { held_left: queue.held().len(), queued: queue.pending().len() });
        }
    }
}

/// Runs the upload loop while linked; can be restarted with a new token.
pub struct Uploader {
    queue: Queue,
    wake: Arc<Notify>,
    listener: Listener,
    task: Option<JoinHandle<()>>,
}

impl Uploader {
    pub fn new(queue: Queue, wake: Arc<Notify>, listener: Listener) -> Self {
        Self { queue, wake, listener, task: None }
    }

    pub fn start(&mut self, api: Api, token: String) {
        self.stop();
        self.task = Some(tokio::spawn(queue::upload_loop(
            api,
            token,
            self.queue.clone(),
            self.wake.clone(),
            self.listener.clone(),
        )));
        self.wake.notify_one();
    }

    pub fn stop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}

/// The device-link flow: asks for a code, calls `on_code` (to show it and open
/// the browser), then waits until it's approved in the browser.
pub async fn device_link(api: &Api, device_name: &str, on_code: impl FnOnce(&DeviceCode)) -> Result<Granted> {
    let code = api.device_code(device_name).await?;
    on_code(&code);

    let deadline = Instant::now() + Duration::from_secs(code.expires_in);
    let mut interval = Duration::from_secs(code.interval.max(1));
    loop {
        if Instant::now() >= deadline {
            bail!("the code expired; start linking again");
        }
        tokio::time::sleep(interval).await;
        match api.poll_token(&code.device_code).await {
            Ok(Poll::Granted(g)) => return Ok(g),
            Ok(Poll::Pending) => {}
            Ok(Poll::SlowDown) => interval += Duration::from_secs(5),
            Ok(Poll::Failed(why)) => bail!("linking failed: {why}"),
            Err(e) => warn!("can't reach the server ({e}); still waiting"),
        }
    }
}

pub fn device_name() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "My PC".into())
}

/// The game's Stats API address, `RL_STATS_HOST` / `RL_STATS_PORT` overriding the defaults.
pub fn default_game_addr() -> String {
    let host = std::env::var("RL_STATS_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port = std::env::var("RL_STATS_PORT").ok().and_then(|p| p.parse::<u16>().ok()).unwrap_or(49123);
    format!("{host}:{port}")
}
