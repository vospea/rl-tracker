//! Startup shared by the app (`rl-tracker-app`) and the full client
//! (`rl-tracker-full`): one instance at a time, logging, then the window.

use std::fs::{self, File};
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tracing::{error, info};

use rl_tracker::config;

use crate::{placement, platform, update, window};

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024;

/// Starts the app; `full` makes its window the full client's dashboard.
pub fn run(full: Option<window::MakeFull>) {
    // Run as administrator by the app itself, only to change the game's setting file.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == platform::ENABLE_STATS_API_FLAG) {
        let code = match args.get(i + 1).map(Path::new) {
            Some(ini) if ini.file_name().is_some_and(|n| n.eq_ignore_ascii_case("DefaultStatsAPI.ini")) => {
                match rl_tracker::statsapi::enable(ini) {
                    Ok(()) => 0,
                    Err(_) => 2,
                }
            }
            _ => 3,
        };
        std::process::exit(code);
    }

    let dir = config::data_dir();
    let _ = fs::create_dir_all(&dir);
    init_logging(&dir);
    std::panic::set_hook(Box::new(|p| error!("panic: {p}")));

    // After an update the old version is still quitting: wait for it.
    let updated = std::env::args().any(|a| a == update::UPDATED_FLAG);
    let started = Instant::now();
    let mut first = platform::single_instance();
    while !first && updated && started.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(250));
        first = platform::single_instance();
    }
    if !first {
        info!("already running; showing its window");
        platform::show_existing();
        return;
    }
    update::clean_up();
    // Keep an older "Start with Windows" entry (without --background) current.
    if platform::autostart_enabled() {
        let _ = platform::set_autostart(true);
    }

    let background = std::env::args().any(|a| a == platform::BACKGROUND_FLAG);
    info!(
        "RL Tracker {} {} starting{}{}",
        if full.is_some() { "full client" } else { "app" },
        update::VERSION,
        if background { " in the background" } else { "" },
        if updated { " (just updated)" } else { "" },
    );

    // Reopen where the window was; after an update, only show it if it was open.
    let saved = placement::load(&dir);
    let visible = if updated { saved.map_or(true, |p| p.visible) } else { !background };
    if let Err(e) = window::run(dir, visible, saved, full) {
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
