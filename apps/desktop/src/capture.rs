//! Screenshots of the Rocket League window (Windows Graphics Capture, like
//! OBS: pixels only, nothing is read from the game). Saved as PNG in
//! `screenshots\` in the data folder; nothing is uploaded.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use image::RgbaImage;
use xcap::Window;

/// Screenshots kept in the folder (older ones are deleted).
const KEEP: usize = 20;

/// Captures Rocket League and saves it as `screenshots\<stem>-<n>.png`.
pub fn capture_rocket_league(data_dir: &Path, stem: &str) -> Result<(PathBuf, RgbaImage)> {
    let window = find_window()?;
    if window.is_minimized().unwrap_or(false) {
        bail!("Rocket League is minimized");
    }
    let image = window.capture_image().map_err(|e| anyhow!("capture failed: {e}"))?;
    if image.pixels().all(|p| p.0[..3] == [0, 0, 0]) {
        bail!("the capture came out black (exclusive fullscreen? use borderless)");
    }

    let dir = data_dir.join("screenshots");
    std::fs::create_dir_all(&dir)?;
    let path = (1..)
        .map(|n| dir.join(format!("{stem}-{n}.png")))
        .find(|p| !p.exists())
        .expect("a free file name");
    image.save(&path).with_context(|| format!("saving {}", path.display()))?;
    prune(&dir);
    Ok((path, image))
}

fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut shots: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "png"))
        .collect();
    shots.sort(); // names start with the match time
    for old in shots.iter().take(shots.len().saturating_sub(KEEP)) {
        let _ = std::fs::remove_file(old);
    }
}

fn find_window() -> Result<Window> {
    let windows = Window::all().map_err(|e| anyhow!("can't list windows: {e}"))?;
    windows
        .into_iter()
        .find(|w| {
            let app = w.app_name().unwrap_or_default().to_ascii_lowercase();
            let title = w.title().unwrap_or_default().to_ascii_lowercase();
            app.contains("rocketleague") || app.contains("rocket league") || title.starts_with("rocket league")
        })
        .ok_or_else(|| anyhow!("Rocket League isn't open"))
}
