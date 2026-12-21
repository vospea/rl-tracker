//! Talks to the website on a background thread, so the window never waits.
//! A request fills a `Shared<Remote<T>>` and repaints the window when done.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;
use serde::de::DeserializeOwned;
use tokio::runtime::Handle;

pub type Shared<T> = Arc<Mutex<T>>;

/// One view's data: what was last loaded, and whether a reload is running.
pub struct Remote<T> {
    pub data: Option<T>,
    pub loading: bool,
    pub error: Option<String>,
}

impl<T> Default for Remote<T> {
    fn default() -> Self {
        Self { data: None, loading: false, error: None }
    }
}

pub fn shared<T>() -> Shared<Remote<T>> {
    Arc::new(Mutex::new(Remote::default()))
}

/// How a request went wrong, as a sentence for the window.
#[derive(Debug, Clone)]
pub enum Failure {
    /// The token was revoked (or this PC was never linked).
    Unauthorized,
    Other(String),
}

#[derive(Clone)]
pub struct Net {
    rt: Handle,
    http: reqwest::Client,
    base: String,
    token: Option<String>,
    ctx: egui::Context,
    /// Set when the server says the token is no good.
    pub unauthorized: Shared<bool>,
}

impl Net {
    pub fn new(ctx: egui::Context, base: &str, token: Option<String>) -> Self {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
        let handle = rt.handle().clone();
        std::thread::Builder::new()
            .name("net".into())
            .spawn(move || rt.block_on(std::future::pending::<()>()))
            .expect("net thread");
        let http = reqwest::Client::builder()
            .user_agent(concat!("rl-tracker-full/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(30))
            .build()
            .expect("http client");
        Self {
            rt: handle,
            http,
            base: base.trim_end_matches('/').to_string(),
            token,
            ctx,
            unauthorized: Arc::new(Mutex::new(false)),
        }
    }

    /// Uses another link (linked, unlinked or another server).
    pub fn relink(&mut self, base: &str, token: Option<String>) {
        self.base = base.trim_end_matches('/').to_string();
        self.token = token;
        // A fresh flag: answers to the old link still in flight can't set it.
        self.unauthorized = Arc::new(Mutex::new(false));
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn linked(&self) -> bool {
        self.token.is_some()
    }

    /// Loads `/api/client/<view>?<query>` into `slot`, keeping the old data meanwhile.
    pub fn load<T: DeserializeOwned + Send + 'static>(&self, slot: &Shared<Remote<T>>, view: &str, query: &[(&str, String)]) {
        {
            let mut s = slot.lock().unwrap();
            s.loading = true;
        }
        let (slot, me) = (slot.clone(), self.clone());
        let url = format!("{}/api/client/{view}", self.base);
        let query: Vec<(String, String)> = query.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        self.rt.spawn(async move {
            let result = me.get::<T>(&url, &query).await;
            {
                let mut s = slot.lock().unwrap();
                s.loading = false;
                match result {
                    Ok(data) => {
                        s.data = Some(data);
                        s.error = None;
                    }
                    Err(Failure::Unauthorized) => {
                        *me.unauthorized.lock().unwrap() = true;
                        s.error = Some("This PC isn't linked any more.".into());
                    }
                    Err(Failure::Other(e)) => s.error = Some(e),
                }
            }
            me.ctx.request_repaint();
        });
    }

    async fn get<T: DeserializeOwned>(&self, url: &str, query: &[(String, String)]) -> Result<T, Failure> {
        let token = self.token.as_deref().ok_or(Failure::Unauthorized)?;
        let mut url = reqwest::Url::parse(url).map_err(|e| Failure::Other(format!("Bad server address ({e})")))?;
        url.query_pairs_mut().extend_pairs(query);
        let res = self
            .http
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| Failure::Other(format!("Can't reach the website ({})", short_err(&e))))?;
        read(res).await
    }

    /// Sends one change (`/api/client/action`); `done` gets the outcome.
    pub fn action(&self, body: serde_json::Value, done: impl FnOnce(Result<serde_json::Value, String>) + Send + 'static) {
        let me = self.clone();
        self.rt.spawn(async move {
            let result = async {
                let token = me.token.as_deref().ok_or(Failure::Unauthorized)?;
                let res = me
                    .http
                    .post(format!("{}/api/client/action", me.base))
                    .bearer_auth(token)
                    .json(&body)
                    .send()
                    .await
                    .map_err(|e| Failure::Other(format!("Can't reach the website ({})", short_err(&e))))?;
                read::<serde_json::Value>(res).await
            }
            .await;
            done(result.map_err(|f| match f {
                Failure::Unauthorized => {
                    *me.unauthorized.lock().unwrap() = true;
                    "This PC isn't linked any more.".to_string()
                }
                Failure::Other(e) => e,
            }));
            me.ctx.request_repaint();
        });
    }
}

async fn read<T: DeserializeOwned>(res: reqwest::Response) -> Result<T, Failure> {
    let status = res.status();
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(Failure::Unauthorized);
    }
    let text = res.text().await.map_err(|e| Failure::Other(short_err(&e)))?;
    if !status.is_success() {
        #[derive(serde::Deserialize)]
        struct ErrorBody {
            error_description: Option<String>,
        }
        let msg = serde_json::from_str::<ErrorBody>(&text).ok().and_then(|b| b.error_description);
        return Err(Failure::Other(msg.unwrap_or_else(|| match status.as_u16() {
            404 => "Not found. It may have been removed, or the website is older than this app.".into(),
            _ => format!("The website answered {status}"),
        })));
    }
    serde_json::from_str(&text).map_err(|e| Failure::Other(format!("Unexpected answer from the website ({e})")))
}

fn short_err(e: &reqwest::Error) -> String {
    if e.is_timeout() {
        "timed out".into()
    } else if e.is_connect() {
        "no connection".into()
    } else {
        e.to_string()
    }
}
