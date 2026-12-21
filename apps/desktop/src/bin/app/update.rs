//! Updates from GitHub releases (see .github/workflows/release-desktop.yml).
//!
//! A release has `rl-tracker-app.exe`, `rl-tracker-full.exe` and
//! `SHA256SUMS.txt`; each program updates to its own exe (`crate::ASSET`).
//! Installing downloads the exe, checks it against the checksum, swaps it in
//! for the running exe (Windows allows renaming a running exe: the old one becomes
//! `<name>.old.exe`, removed on the next start) and starts the new one.
//!
//! Which repository: `RL_TRACKER_UPDATE_REPO` ("owner/name") at build time,
//! else `GITHUB_REPOSITORY`, which GitHub Actions sets. A local build has
//! neither, so it never updates itself. (`RL_TRACKER_UPDATE_API` at build time
//! swaps api.github.com for a test server.)

use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tracing::info;

use crate::ASSET;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const SUMS: &str = "SHA256SUMS.txt";
/// Given to the new exe so it waits for this one to quit.
pub const UPDATED_FLAG: &str = "--updated";

pub fn repo() -> Option<&'static str> {
    option_env!("RL_TRACKER_UPDATE_REPO").or(option_env!("GITHUB_REPOSITORY")).filter(|r| r.contains('/'))
}

/// A newer release than this build.
#[derive(Debug, Clone)]
pub struct Release {
    pub version: String,
    exe_url: String,
    sums_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
}

fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!("rl-tracker-app/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()?)
}

/// The latest release, if it is newer than this build.
pub async fn check() -> Result<Option<Release>> {
    let Some(repo) = repo() else { return Ok(None) };
    let res = client()?
        .get(format!("{}/repos/{repo}/releases/latest", option_env!("RL_TRACKER_UPDATE_API").unwrap_or("https://api.github.com")))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?;
    if res.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None); // no releases yet
    }
    let rel: GhRelease = res.error_for_status()?.json().await?;
    if rel.draft || rel.prerelease || !is_newer(&rel.tag_name, VERSION) {
        return Ok(None);
    }
    let url = |name: &str| rel.assets.iter().find(|a| a.name == name).map(|a| a.browser_download_url.clone());
    let (Some(exe_url), Some(sums_url)) = (url(ASSET), url(SUMS)) else {
        bail!("release {} is missing {ASSET} or {SUMS}", rel.tag_name);
    };
    Ok(Some(Release { version: rel.tag_name.trim_start_matches('v').to_string(), exe_url, sums_url }))
}

/// Downloads and checks the new exe, puts it in place of this one and starts
/// it. The caller then quits.
pub async fn install(rel: &Release) -> Result<()> {
    let http = client()?;
    let sums = http.get(&rel.sums_url).send().await?.error_for_status()?.text().await?;
    let want = sums
        .lines()
        .find_map(|l| l.split_once(char::is_whitespace).filter(|(_, name)| name.trim().trim_start_matches('*') == ASSET))
        .map(|(hash, _)| hash.trim().to_ascii_lowercase())
        .context("the release's checksums don't list the app")?;
    let bytes = http.get(&rel.exe_url).send().await?.error_for_status()?.bytes().await?;
    let got = format!("{:x}", Sha256::digest(&bytes));
    if got != want {
        bail!("the download is damaged (checksum mismatch)");
    }

    let current = std::env::current_exe()?;
    let new = current.with_extension("new.exe");
    let old = old_exe(&current);
    std::fs::write(&new, &bytes).with_context(|| format!("can't write {}", new.display()))?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&current, &old).context("can't move the running app aside")?;
    if let Err(e) = std::fs::rename(&new, &current) {
        let _ = std::fs::rename(&old, &current);
        return Err(e).context("can't put the new version in place");
    }
    info!("installed {}; restarting", rel.version);
    Command::new(&current).arg(UPDATED_FLAG).spawn().context("can't start the new version")?;
    Ok(())
}

/// Removes the exe a previous update left behind.
pub fn clean_up() {
    if let Ok(current) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_exe(&current));
        let _ = std::fs::remove_file(current.with_extension("new.exe"));
    }
}

fn old_exe(current: &std::path::Path) -> PathBuf {
    current.with_extension("old.exe")
}

/// "v0.2.0" newer than "0.1.9"? Anything unparsable is not newer.
fn is_newer(tag: &str, current: &str) -> bool {
    fn parse(v: &str) -> Option<(u64, u64, u64)> {
        let mut it = v.trim().trim_start_matches('v').split(['.', '-', '+']).map(|p| p.parse::<u64>().ok());
        Some((it.next()??, it.next()??, it.next()??))
    }
    matches!((parse(tag), parse(current)), (Some(t), Some(c)) if t > c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("v1.0.0", "0.99.0"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("v0.0.9", "0.1.0"));
        assert!(!is_newer("nightly", "0.1.0"));
    }
}
