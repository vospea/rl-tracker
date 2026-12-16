//! Rocket League's Stats API switch: `TAGame\Config\DefaultStatsAPI.ini` in the
//! game folder. A fresh install has `PacketSendRate=0`, which keeps the API off
//! (nothing listens on the port), so the client can't see any matches. This
//! finds the game (Steam and Epic) and turns the API on.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The setting file, relative to the game folder.
pub const INI: &str = r"TAGame\Config\DefaultStatsAPI.ini";
const SECTION: &str = "[TAGame.MatchStatsExporter_TA]";
/// Updates per second we turn it on with (the game caps it at 120).
pub const RATE: u32 = 30;
pub const DEFAULT_PORT: u16 = 49123;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    Steam,
    Epic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Install {
    pub store: Store,
    /// The game folder (holds `TAGame`).
    pub dir: PathBuf,
}

impl Install {
    pub fn ini(&self) -> PathBuf {
        self.dir.join(INI)
    }
}

/// What the file says, as far as tracking is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub port: Option<u16>,
    pub rate: Option<u32>,
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut s = Settings { port: None, rate: None };
        let mut in_section = false;
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('[') {
                in_section = line.eq_ignore_ascii_case(SECTION);
                continue;
            }
            let Some((key, value)) = line.split_once('=').filter(|_| in_section) else { continue };
            match key.trim() {
                k if k.eq_ignore_ascii_case("Port") => s.port = value.trim().parse().ok(),
                k if k.eq_ignore_ascii_case("PacketSendRate") => s.rate = value.trim().parse().ok(),
                _ => {}
            }
        }
        s
    }

    /// Both a port and a send rate: the game will listen.
    pub fn enabled(&self) -> bool {
        self.rate.is_some_and(|r| r > 0) && self.port.is_some_and(|p| p > 0)
    }
}

/// Returns the file with the API turned on: `PacketSendRate` set to [`RATE`]
/// if it is 0 or missing, `Port` to [`DEFAULT_PORT`] likewise. Everything else
/// (comments, other keys, line endings) is kept.
pub fn enable_text(text: &str) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut seen_section = false;
    let (mut has_port, mut has_rate) = (false, false);

    // Adds the missing keys at the end of the section.
    let finish = |out: &mut Vec<String>, has_port: bool, has_rate: bool| {
        // Before the blank lines that end the section.
        let at = out.iter().rposition(|l| !l.trim().is_empty()).map_or(out.len(), |i| i + 1);
        let mut add = Vec::new();
        if !has_port {
            add.push(format!("Port={DEFAULT_PORT}"));
        }
        if !has_rate {
            add.push(format!("PacketSendRate={RATE}"));
        }
        out.splice(at..at, add);
    };

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_section {
                finish(&mut out, has_port, has_rate);
            }
            in_section = trimmed.eq_ignore_ascii_case(SECTION);
            seen_section |= in_section;
            out.push(line.to_string());
            continue;
        }
        if in_section {
            if let Some((key, value)) = trimmed.split_once('=') {
                let key = key.trim();
                let zero = value.trim().parse::<u32>().map_or(true, |v| v == 0);
                if key.eq_ignore_ascii_case("Port") {
                    has_port = true;
                    if zero {
                        out.push(format!("Port={DEFAULT_PORT}"));
                        continue;
                    }
                } else if key.eq_ignore_ascii_case("PacketSendRate") {
                    has_rate = true;
                    if zero {
                        out.push(format!("PacketSendRate={RATE}"));
                        continue;
                    }
                }
            }
        }
        out.push(line.to_string());
    }
    if in_section {
        finish(&mut out, has_port, has_rate);
    }
    if !seen_section {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(SECTION.to_string());
        out.push(format!("Port={DEFAULT_PORT}"));
        out.push(format!("PacketSendRate={RATE}"));
    }
    let mut joined = out.join(nl);
    if text.ends_with('\n') || !seen_section {
        joined.push_str(nl);
    }
    joined
}

pub fn read(ini: &Path) -> io::Result<Settings> {
    Ok(Settings::parse(&fs::read_to_string(ini)?))
}

/// Turns the API on in this file. Fails with `PermissionDenied` when the game
/// folder needs administrator rights (Epic's default under Program Files).
pub fn enable(ini: &Path) -> io::Result<()> {
    let text = fs::read_to_string(ini)?;
    let new = enable_text(&text);
    if new != text {
        fs::write(ini, new)?;
    }
    Ok(())
}

/// Every Rocket League install found, with its setting file present.
pub fn find_installs() -> Vec<Install> {
    let mut found: Vec<Install> = Vec::new();
    let mut add = |store, dir: PathBuf| {
        let install = Install { store, dir };
        let key = |i: &Install| i.dir.to_string_lossy().to_lowercase().replace('/', "\\").trim_end_matches('\\').to_string();
        if install.ini().is_file() && !found.iter().any(|f| key(f) == key(&install)) {
            found.push(install);
        }
    };
    // For testing (and odd setups): use only this game folder.
    if let Some(dir) = std::env::var_os("RL_TRACKER_GAME_DIR") {
        add(Store::Steam, PathBuf::from(dir));
        return found;
    }
    for lib in steam_libraries() {
        add(Store::Steam, lib.join("steamapps").join("common").join("rocketleague"));
    }
    for dir in epic_installs() {
        add(Store::Epic, dir);
    }
    found
}

/// Steam's own folder and its other libraries (from `libraryfolders.vdf`).
fn steam_libraries() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(windows)]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;
        if let Ok(p) = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(r"Software\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"))
        {
            roots.push(PathBuf::from(p));
        }
        if let Ok(p) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\WOW6432Node\Valve\Steam")
            .and_then(|k| k.get_value::<String, _>("InstallPath"))
        {
            roots.push(PathBuf::from(p));
        }
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));

    let mut libs = roots.clone();
    for root in &roots {
        if let Ok(text) = fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")) {
            libs.extend(vdf_paths(&text));
        }
    }
    libs
}

/// The `"path"` values in a `libraryfolders.vdf`.
fn vdf_paths(text: &str) -> Vec<PathBuf> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('"').filter(|p| !p.trim().is_empty());
            (parts.next()? .eq_ignore_ascii_case("path")).then(|| parts.next())?
        })
        .map(|p| PathBuf::from(p.replace("\\\\", "\\")))
        .collect()
}

/// Rocket League's folder according to the Epic launcher ("Sugar" is its app name).
fn epic_installs() -> Vec<PathBuf> {
    let data = std::env::var_os("ProgramData").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let mut dirs = Vec::new();
    let is_rl = |v: &serde_json::Value| {
        v["AppName"].as_str() == Some("Sugar")
            || v["InstallLocation"].as_str().is_some_and(|l| l.to_lowercase().trim_end_matches(['\\', '/']).ends_with("rocketleague"))
    };
    if let Some(list) = fs::read_to_string(data.join(r"Epic\UnrealEngineLauncher\LauncherInstalled.dat"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    {
        for item in list["InstallationList"].as_array().into_iter().flatten().filter(|v| is_rl(v)) {
            if let Some(loc) = item["InstallLocation"].as_str() {
                dirs.push(PathBuf::from(loc));
            }
        }
    }
    if let Ok(entries) = fs::read_dir(data.join(r"Epic\EpicGamesLauncher\Data\Manifests")) {
        for entry in entries.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "item")) {
            let Some(item) = fs::read_to_string(entry.path()).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else {
                continue;
            };
            if let Some(loc) = item["InstallLocation"].as_str().filter(|_| is_rl(&item)) {
                dirs.push(PathBuf::from(loc));
            }
        }
    }
    dirs.push(PathBuf::from(r"C:\Program Files\Epic Games\rocketleague"));
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRESH: &str = "[TAGame.MatchStatsExporter_TA]\r\n\r\n; Port the client will listen for tcp connections on\r\nPort=49123\r\n\r\n; How many times per second (capped at 120, 0 disables this feature)\r\nPacketSendRate=0";

    #[test]
    fn reads_settings() {
        assert_eq!(Settings::parse(FRESH), Settings { port: Some(49123), rate: Some(0) });
        assert!(!Settings::parse(FRESH).enabled());
        assert!(Settings::parse("[TAGame.MatchStatsExporter_TA]\nPort=49123\nPacketSendRate=120\n").enabled());
        // Keys outside the section don't count.
        assert!(!Settings::parse("[Other]\nPort=1\nPacketSendRate=30\n").enabled());
    }

    #[test]
    fn turns_it_on_and_keeps_the_rest() {
        let on = enable_text(FRESH);
        assert_eq!(on, FRESH.replace("PacketSendRate=0", "PacketSendRate=30"));
        assert!(Settings::parse(&on).enabled());
        // Already on: unchanged.
        assert_eq!(enable_text(&on), on);
        let custom = "[TAGame.MatchStatsExporter_TA]\nPort=50000\nPacketSendRate=60\n";
        assert_eq!(enable_text(custom), custom);
    }

    #[test]
    fn adds_missing_keys() {
        let on = enable_text("[TAGame.MatchStatsExporter_TA]\nWebPort=49124\n\n[Next]\nX=1\n");
        assert_eq!(on, "[TAGame.MatchStatsExporter_TA]\nWebPort=49124\nPort=49123\nPacketSendRate=30\n\n[Next]\nX=1\n");
        let on = enable_text("");
        assert!(Settings::parse(&on).enabled());
        let on = enable_text("[TAGame.MatchStatsExporter_TA]\nPort=0\n");
        assert_eq!(Settings::parse(&on), Settings { port: Some(49123), rate: Some(30) });
    }

    /// `cargo test -- --ignored --nocapture finds_installs`: what this PC has.
    #[test]
    #[ignore]
    fn finds_installs() {
        for i in find_installs() {
            println!("{:?} {} {:?}", i.store, i.dir.display(), read(&i.ini()));
        }
    }

    #[test]
    fn reads_steam_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(vdf_paths(vdf), vec![PathBuf::from(r"C:\Program Files (x86)\Steam"), PathBuf::from(r"D:\SteamLibrary")]);
    }
}
