//! RL Tracker full client: the tray app (tracking and uploading, as
//! `rl-tracker-app` does) with the website's pages in its window: dashboard,
//! matches, playlists, friends and profiles, settings. Pick this or the small
//! app, not both: they share the data folder and only one runs at a time.
//!
//! The tray app's code is shared from `../app`; the pages read everything
//! from the website (`/api/client/*`), which does all the calculating.

#![cfg_attr(windows, windows_subsystem = "windows")]

// The tray app.
#[path = "../app/overlay.rs"]
mod overlay;
#[path = "../app/placement.rs"]
mod placement;
#[path = "../app/platform.rs"]
mod platform;
#[path = "../app/start.rs"]
mod start;
#[path = "../app/update.rs"]
mod update;
#[path = "../app/window.rs"]
mod window;
#[path = "../app/worker.rs"]
mod worker;

// The pages.
mod app;
mod chart;
mod net;
mod pages;
mod types;
mod widgets;

/// This program's file in a release, for updates.
pub const ASSET: &str = "rl-tracker-full.exe";

fn main() {
    start::run(Some(|cc, server, token| Box::new(app::App::new(cc, server, token))));
}
