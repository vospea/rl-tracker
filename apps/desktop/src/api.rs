//! Talks to the RL Tracker web server: device linking (RFC 8628 style),
//! `/api/me` and match uploads.

use std::time::Duration;

use anyhow::{anyhow, Result};
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::json;

const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Clone)]
pub struct Api {
    http: reqwest::Client,
    base: String,
}

/// Why an upload didn't go through, which decides what happens to the match.
#[derive(Debug)]
pub enum UploadError {
    /// The token was revoked or is unknown: stop and keep the queue.
    Unauthorized,
    /// The server will never accept this match (bad data, old schema): set it aside.
    Rejected(String),
    /// Network trouble, rate limit or a server error: try again later.
    Retry(String),
}

#[derive(Debug, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug, Deserialize)]
pub struct Granted {
    pub access_token: String,
    pub device_id: String,
    pub user: NamedUser,
}

#[derive(Debug, Deserialize)]
pub struct NamedUser {
    pub name: String,
}

pub enum Poll {
    Pending,
    SlowDown,
    Granted(Granted),
    Failed(String),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub user: NamedUser,
    pub player_accounts: Vec<PlayerAccount>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAccount {
    pub primary_id: String,
    pub name: String,
    #[serde(default)]
    pub verified: bool,
}

#[derive(Debug, Default, Deserialize)]
struct ErrorBody {
    #[serde(default)]
    error: String,
    #[serde(default)]
    error_description: Option<String>,
    #[serde(default)]
    issues: Vec<String>,
}

impl ErrorBody {
    fn describe(&self) -> String {
        let mut s = self.error.clone();
        if let Some(d) = &self.error_description {
            s = format!("{s}: {d}");
        }
        if !self.issues.is_empty() {
            s = format!("{s} ({})", self.issues.join("; "));
        }
        s
    }
}

impl Api {
    pub fn new(server: &str) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .user_agent(concat!("rl-tracker-client/", env!("CARGO_PKG_VERSION")))
            .build()?;
        Ok(Self { http, base: server.trim_end_matches('/').to_string() })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    pub async fn device_code(&self, device_name: &str) -> Result<DeviceCode> {
        let res = self
            .http
            .post(self.url("/api/device/code"))
            .json(&json!({ "deviceName": device_name }))
            .send()
            .await
            .map_err(|e| anyhow!("can't reach {}: {e}", self.base))?;
        if !res.status().is_success() {
            let status = res.status();
            let body: ErrorBody = res.json().await.unwrap_or_default();
            return Err(anyhow!("server said {status}: {}", body.describe()));
        }
        Ok(res.json().await?)
    }

    pub async fn poll_token(&self, device_code: &str) -> Result<Poll> {
        let res = self
            .http
            .post(self.url("/api/device/token"))
            .json(&json!({ "device_code": device_code }))
            .send()
            .await?;
        if res.status().is_success() {
            return Ok(Poll::Granted(res.json().await?));
        }
        let body: ErrorBody = res.json().await.unwrap_or_default();
        Ok(match body.error.as_str() {
            "authorization_pending" => Poll::Pending,
            "slow_down" => Poll::SlowDown,
            "expired_token" => Poll::Failed("the code expired; run `rl-tracker link` again".into()),
            "access_denied" => Poll::Failed("linking was declined in the browser".into()),
            _ => Poll::Failed(body.describe()),
        })
    }

    /// `Ok(None)` means the token is no longer valid.
    pub async fn me(&self, token: &str) -> Result<Option<Me>> {
        let res = self.http.get(self.url("/api/me")).bearer_auth(token).send().await?;
        if res.status() == StatusCode::UNAUTHORIZED {
            return Ok(None);
        }
        let res = res.error_for_status()?;
        Ok(Some(res.json().await?))
    }

    /// Revokes this client's own token on the server.
    pub async fn unlink(&self, token: &str) -> Result<()> {
        let res = self.http.delete(self.url("/api/device")).bearer_auth(token).send().await?;
        if res.status().is_success() || res.status() == StatusCode::UNAUTHORIZED {
            Ok(())
        } else {
            Err(anyhow!("server said {}", res.status()))
        }
    }

    /// Uploads one match (already serialized). Returns the server's status, such as "recorded".
    pub async fn upload(&self, token: &str, body: String) -> Result<String, UploadError> {
        let res = self
            .http
            .post(self.url("/api/ingest"))
            .bearer_auth(token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| UploadError::Retry(e.to_string()))?;

        let status = res.status();
        if status.is_success() {
            #[derive(Deserialize)]
            struct Ok_ {
                status: String,
            }
            return Ok(res.json::<Ok_>().await.map(|b| b.status).unwrap_or_else(|_| "ok".into()));
        }
        let body: ErrorBody = res.json().await.unwrap_or_default();
        Err(match status {
            StatusCode::UNAUTHORIZED => UploadError::Unauthorized,
            StatusCode::TOO_MANY_REQUESTS | StatusCode::REQUEST_TIMEOUT => UploadError::Retry(body.describe()),
            s if s.is_client_error() => UploadError::Rejected(format!("{s}: {}", body.describe())),
            s => UploadError::Retry(format!("{s}: {}", body.describe())),
        })
    }
}
