//! Matches waiting to be uploaded, one JSON file each in `queue\`, so they
//! survive the server being down, no internet, or the client being closed.
//! Matches the server refuses for good are moved to `queue\rejected\`.
//!
//! The app can hold a match for a while first (`.held` instead of `.json`),
//! so screenshots can be added before it's uploaded; [`Queue::release_due`]
//! turns held files into normal ones once their time is up, also after a restart.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::Result;
use tokio::sync::Notify;
use tracing::{info, warn};

use crate::api::{Api, UploadError};
use crate::config::write_atomic;
use crate::engine::{Event, Listener};
use crate::summary::MatchSummary;

const MIN_BACKOFF: Duration = Duration::from_secs(5);
const MAX_BACKOFF: Duration = Duration::from_secs(300);

#[derive(Clone)]
pub struct Queue {
    dir: PathBuf,
}

impl Queue {
    pub fn new(data_dir: &Path) -> Self {
        Self { dir: data_dir.join("queue") }
    }

    pub fn push(&self, summary: &MatchSummary) -> Result<PathBuf> {
        self.write(summary, "json")
    }

    /// Queues a match that isn't uploaded until [`Self::release_due`] lets it go.
    pub fn push_held(&self, summary: &MatchSummary) -> Result<PathBuf> {
        self.write(summary, "held")
    }

    fn write(&self, summary: &MatchSummary, ext: &str) -> Result<PathBuf> {
        fs::create_dir_all(&self.dir)?;
        let path = self.dir.join(format!("{}.{ext}", Self::stem(summary)));
        write_atomic(&path, serde_json::to_string(summary)?.as_bytes())?;
        Ok(path)
    }

    /// Time first so files sort oldest-first; the guid keeps names unique.
    pub fn stem(summary: &MatchSummary) -> String {
        let safe_guid: String = summary.guid.chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect();
        format!("{}-{safe_guid}", summary.ended_at.timestamp_millis())
    }

    fn files(&self, ext: &str) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(&self.dir) else { return Vec::new() };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == ext))
            .collect();
        files.sort();
        files
    }

    /// Held matches, oldest first.
    pub fn held(&self) -> Vec<PathBuf> {
        self.files("held")
    }

    /// The held match with this stem, if it's still held.
    pub fn read_held(&self, stem: &str) -> Option<MatchSummary> {
        let text = fs::read_to_string(self.dir.join(format!("{stem}.held"))).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Rewrites a held match (e.g. with MMR added). Fails if it was released meanwhile.
    pub fn update_held(&self, summary: &MatchSummary) -> Result<()> {
        let path = self.dir.join(format!("{}.held", Self::stem(summary)));
        anyhow::ensure!(path.exists(), "the match was already uploaded");
        write_atomic(&path, serde_json::to_string(summary)?.as_bytes())
    }

    /// Makes held matches older than `hold` uploadable. Returns how many.
    pub fn release_due(&self, hold: Duration) -> usize {
        let now = SystemTime::now();
        let mut released = 0;
        for path in self.held() {
            // Counted from the match end (the name starts with it), so editing
            // a held match (adding MMR) doesn't restart its wait.
            let ended = path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.split('-').next())
                .and_then(|ms| ms.parse::<u64>().ok())
                .map(|ms| SystemTime::UNIX_EPOCH + Duration::from_millis(ms));
            let age = ended
                .or_else(|| fs::metadata(&path).and_then(|m| m.modified()).ok())
                .and_then(|t| now.duration_since(t).ok())
                .unwrap_or(Duration::MAX);
            if age >= hold {
                match fs::rename(&path, path.with_extension("json")) {
                    Ok(()) => released += 1,
                    Err(e) => warn!("couldn't release {}: {e}", path.display()),
                }
            }
        }
        released
    }

    /// Matches ready to upload, oldest first.
    pub fn pending(&self) -> Vec<PathBuf> {
        self.files("json")
    }

    fn reject(&self, path: &Path) {
        let dir = self.dir.join("rejected");
        let moved = fs::create_dir_all(&dir).and_then(|_| fs::rename(path, dir.join(path.file_name().unwrap_or_default())));
        if let Err(e) = moved {
            warn!("couldn't set aside {}: {e}", path.display());
        }
    }
}

/// Uploads queued matches whenever `wake` fires, retrying with backoff while
/// the server is unreachable. Returns if the server no longer accepts the token.
pub async fn upload_loop(api: Api, token: String, queue: Queue, wake: Arc<Notify>, listener: Listener) {
    let mut backoff = MIN_BACKOFF;
    loop {
        let mut retry = false;
        for path in queue.pending() {
            let body = match fs::read_to_string(&path) {
                Ok(b) => b,
                Err(e) => {
                    warn!("can't read {}: {e}", path.display());
                    continue;
                }
            };
            let summary = serde_json::from_str(&body).ok().map(Box::new);
            match api.upload(&token, body).await {
                Ok(status) => {
                    info!("uploaded match ({status})");
                    if let Err(e) = fs::remove_file(&path) {
                        warn!("couldn't remove {}: {e}", path.display());
                    }
                    listener(Event::Uploaded { status, queued: queue.pending().len(), summary });
                    backoff = MIN_BACKOFF;
                }
                Err(UploadError::Rejected(why)) => {
                    warn!("server refused a match ({why}); kept in queue\\rejected");
                    queue.reject(&path);
                    listener(Event::UploadRetrying { why: format!("a match was refused: {why}"), queued: queue.pending().len() });
                }
                Err(UploadError::Unauthorized) => {
                    warn!(
                        "the server no longer accepts this client (unlinked in Settings?). \
                         Matches stay queued; run `rl-tracker link` to link it again."
                    );
                    listener(Event::Unauthorized);
                    return;
                }
                Err(UploadError::Retry(why)) => {
                    let left = queue.pending().len();
                    warn!("upload failed ({why}); {left} match(es) queued, retrying in {}s", backoff.as_secs());
                    listener(Event::UploadRetrying { why, queued: left });
                    retry = true;
                    break;
                }
            }
        }

        if retry {
            tokio::select! {
                _ = tokio::time::sleep(backoff) => {}
                _ = wake.notified() => {}
            }
            backoff = (backoff * 2).min(MAX_BACKOFF);
        } else {
            wake.notified().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::summary::{MatchSummary, Playlist, SCHEMA_VERSION};

    fn summary() -> MatchSummary {
        MatchSummary {
            schema_version: SCHEMA_VERSION,
            guid: "ABC123".into(),
            playlist: Playlist::Doubles,
            arena: None,
            team_size: 2,
            started_at: chrono::Utc::now(),
            ended_at: chrono::Utc::now(),
            overtime: false,
            abandoned: false,
            winner_team: Some(0),
            blue_score: 1,
            orange_score: 0,
            local_team: Some(0),
            my_team: Some(0),
            won: Some(true),
            players: vec![],
        }
    }

    #[test]
    fn held_matches_are_released_after_the_hold() {
        let dir = std::env::temp_dir().join(format!("rlt-queue-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let q = Queue::new(&dir);
        let first = summary();
        q.push_held(&first).unwrap();
        assert_eq!((q.held().len(), q.pending().len()), (1, 0));
        assert_eq!(q.release_due(Duration::from_secs(60)), 0, "still held");
        let mut m = q.read_held(&Queue::stem(&first)).expect("held");
        m.blue_score = 5;
        q.update_held(&m).unwrap();
        assert_eq!(q.release_due(Duration::from_secs(60)), 0, "editing doesn't restart or release it");
        assert_eq!(q.release_due(Duration::ZERO), 1);
        assert_eq!((q.held().len(), q.pending().len()), (0, 1));
        fs::remove_dir_all(&dir).unwrap();
    }
}
