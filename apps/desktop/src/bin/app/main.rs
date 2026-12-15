//! RL Tracker app: tracks and uploads matches like `rl-tracker`, without a
//! terminal. It lives in the system tray; left-click the icon for the window
//! (account, server, game status, settings), right-click for Open/Quit.
//! Closing the window keeps it running in the tray. Started with
//! `--background` (as "Start with Windows" does), it starts hidden.
//! Logs go to `client.log` in the data folder.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod worker;
mod platform;
mod window;

use std::fs::{self, File};
use std::path::Path;
use std::sync::Mutex;

use tracing::{error, info};

use rl_tracker::config;

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;

fn main() {
    let dir = config::data_dir();
    let _ = fs::create_dir_all(&dir);
    init_logging(&dir);
    std::panic::set_hook(Box::new(|p| error!("panic: {p}")));

    if !platform::single_instance() {
        info!("already running; showing its window");
        platform::show_existing();
        return;
    }
    // Keep an older "Start with Windows" entry (without --background) current.
    if platform::autostart_enabled() {
        let _ = platform::set_autostart(true);
    }

    let background = std::env::args().any(|a| a == platform::BACKGROUND_FLAG);
    info!("RL Tracker app {} starting{}", env!("CARGO_PKG_VERSION"), if background { " in the background" } else { "" });

    if let Err(e) = window::run(dir, !background) {
        error!("the window failed: {e}");
    }
    info!("quit");
}

fn init_logging(dir: &Path) {
    let path = dir.join("client.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG_BYTES) {
        let _ = fs::rename(&path, dir.join("client.old.log"));
    }
    let Ok(file) = File::options().create(true).append(true).open(&path) else { return };
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(Mutex::new(file))
        .with_ansi(false)
        .with_target(false)
        .init();
}
