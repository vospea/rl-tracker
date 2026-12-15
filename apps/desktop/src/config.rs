//! Where the client keeps its state: `%APPDATA%\rl-tracker` on Windows
//! (`RL_TRACKER_HOME` overrides it, e.g. for tests).
//!
//! `config.json` holds the server URL, the device token and the in-game IDs
//! the server knows for your account; `queue\` holds matches waiting to upload.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// The website a fresh install links to. Release builds for other people set it
/// at build time: `RL_TRACKER_DEFAULT_SERVER=https://… cargo build --release`.
pub const DEFAULT_SERVER: &str = match option_env!("RL_TRACKER_DEFAULT_SERVER") {
    Some(url) => url,
    None => "http://localhost:3000",
};

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("RL_TRACKER_HOME") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("rl-tracker")
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_name: Option<String>,
    /// Your in-game IDs, as last fetched from the server (used when it's unreachable).
    #[serde(default)]
    pub me_ids: Vec<String>,
    /// App: seconds a finished match waits before uploading (time to take screenshots).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_seconds: Option<u64>,
    /// App: key that screenshots Rocket League ("F8"), or "off".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot_key: Option<String>,
}

pub const DEFAULT_HOLD_SECONDS: u64 = 30;
pub const DEFAULT_SCREENSHOT_KEY: &str = "F8";

impl Config {
    fn path(dir: &Path) -> PathBuf {
        dir.join("config.json")
    }

    pub fn load(dir: &Path) -> Result<Self> {
        let path = Self::path(dir);
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).with_context(|| format!("{} is not valid", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("can't read {}", path.display())),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir).with_context(|| format!("can't create {}", dir.display()))?;
        write_atomic(&Self::path(dir), serde_json::to_string_pretty(self)?.as_bytes())
    }

    pub fn hold_seconds(&self) -> u64 {
        self.hold_seconds.unwrap_or(DEFAULT_HOLD_SECONDS)
    }

    pub fn screenshot_key(&self) -> &str {
        self.screenshot_key.as_deref().unwrap_or(DEFAULT_SCREENSHOT_KEY)
    }

    pub fn server(&self) -> &str {
        self.server.as_deref().unwrap_or(DEFAULT_SERVER)
    }

    /// Drops the token and everything learned from it, including the server, so
    /// the next link uses the built-in default (or `link --server`) again.
    pub fn forget_link(&mut self) {
        self.server = None;
        self.token = None;
        self.device_id = None;
        self.user_name = None;
        self.me_ids.clear();
    }
}

/// Writes to a temporary file first, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes).with_context(|| format!("can't write {}", tmp.display()))?;
    fs::rename(&tmp, path).with_context(|| format!("can't write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_config_is_default_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("rlt-config-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let c = Config::load(&dir).unwrap();
        assert!(c.token.is_none());
        assert_eq!(c.server(), DEFAULT_SERVER);

        let c = Config { token: Some("rlt_x".into()), me_ids: vec!["Steam|1|0".into()], ..c };
        c.save(&dir).unwrap();
        let back = Config::load(&dir).unwrap();
        assert_eq!(back.token.as_deref(), Some("rlt_x"));
        assert_eq!(back.me_ids, vec!["Steam|1|0".to_string()]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
