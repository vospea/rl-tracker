//! RL Tracker app: tracks and uploads matches like `rl-tracker`, without a
//! terminal. It lives in the system tray; left-click the icon for the window
//! (account, server, game status, settings), right-click for Open/Quit.
//! Closing the window keeps it running in the tray. Started with
//! `--background` (as "Start with Windows" does), it starts hidden.
//! Logs go to `client.log` in the data folder.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod overlay;
mod placement;
mod platform;
mod start;
mod update;
mod window;
mod worker;

/// This program's file in a release, for updates.
pub const ASSET: &str = "rl-tracker-app.exe";

fn main() {
    start::run(None);
}
