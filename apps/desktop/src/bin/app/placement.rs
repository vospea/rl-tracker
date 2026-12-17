//! Remembers where the window was (`window.json` in the data folder), so the
//! app reopens in the same spot, also right after installing an update.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

const FILE: &str = "window.json";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Placement {
    /// Top-left corner of the window frame, in egui points.
    pub x: f32,
    pub y: f32,
    /// The window was open (not just in the tray) when the app quit.
    pub visible: bool,
}

/// The saved placement, if any and still on a connected monitor.
pub fn load(dir: &Path) -> Option<Placement> {
    parse(&fs::read_to_string(dir.join(FILE)).ok()?).filter(|p| crate::platform::on_screen(p.x, p.y))
}

fn parse(json: &str) -> Option<Placement> {
    serde_json::from_str::<Placement>(json).ok().filter(|p| p.x.is_finite() && p.y.is_finite())
}

pub fn save(dir: &Path, p: Placement) {
    if let Ok(json) = serde_json::to_string(&p) {
        let _ = fs::write(dir.join(FILE), json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_saved_placement() {
        let p = Placement { x: 120.0, y: -40.5, visible: true };
        assert_eq!(parse(&serde_json::to_string(&p).unwrap()), Some(p));
        assert_eq!(parse("not json"), None);
        assert_eq!(parse(r#"{"x":1,"y":2}"#), None);
    }
}
