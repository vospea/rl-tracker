//! RL Tracker command-line client: follows matches through Rocket League's
//! Stats API and uploads each result to the RL Tracker website.
//!
//! `rl-tracker link` links it to your account once; plain `rl-tracker` then
//! tracks and uploads. The tray app (`rl-tracker-app`) does the same without a
//! terminal window.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use clap::{Args as ClapArgs, Parser, Subcommand};
use tokio::sync::{watch, Notify};
use tracing::{info, warn};

use rl_tracker::api::Api;
use rl_tracker::config::{self, Config};
use rl_tracker::engine::{self, Output, Uploader};
use rl_tracker::queue::Queue;
use rl_tracker::tracker::Identity;

#[derive(Parser, Debug)]
#[command(version, about = "Tracks Rocket League matches and uploads them to RL Tracker")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    run: RunArgs,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Link this PC to your RL Tracker account (opens the browser).
    Link {
        /// The RL Tracker website.
        #[arg(long, env = "RL_TRACKER_SERVER")]
        server: Option<String>,
        /// Name shown in Settings (default: this PC's name).
        #[arg(long)]
        name: Option<String>,
    },
    /// Unlink this PC: the server stops accepting its uploads.
    Unlink,
    /// Show the link, your in-game IDs and the upload queue.
    Status,
}

#[derive(ClapArgs, Debug)]
struct RunArgs {
    /// Host the game's Stats API listens on.
    #[arg(long, env = "RL_STATS_HOST", default_value = "127.0.0.1")]
    host: String,

    /// TCP port (`Port=` in TAGame\Config\DefaultStatsAPI.ini).
    #[arg(long, env = "RL_STATS_PORT", default_value_t = 49123)]
    port: u16,

    /// Extra in-game name or PrimaryId that is you (your linked IDs are used automatically).
    #[arg(long)]
    me: Option<String>,

    /// Don't upload or queue; only print (and log) results.
    #[arg(long)]
    offline: bool,

    /// Append every finished match as one JSON line to this file.
    #[arg(long, value_name = "FILE")]
    log: Option<PathBuf>,

    /// Print every finished match as JSON too.
    #[arg(long)]
    json: bool,
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();
    let dir = config::data_dir();
    match cli.command {
        Some(Command::Link { server, name }) => link(&dir, server, name).await,
        Some(Command::Unlink) => unlink(&dir).await,
        Some(Command::Status) => status(&dir).await,
        None => track(&dir, cli.run).await,
    }
}

async fn link(dir: &Path, server: Option<String>, name: Option<String>) -> Result<()> {
    let mut cfg = Config::load(dir)?;
    let server = server.unwrap_or_else(|| cfg.server().to_string());
    let api = Api::new(&server)?;
    let device_name = name.unwrap_or_else(engine::device_name);

    let granted = engine::device_link(&api, &device_name, |code| {
        println!();
        println!("  Link this PC to your RL Tracker account:");
        println!("    1. Open {}", code.verification_uri);
        println!("    2. Enter the code  {}", code.user_code);
        println!();
        if open::that_detached(&code.verification_uri_complete).is_ok() {
            println!("  (Opened it in your browser. Waiting for you to approve…)");
        }
    })
    .await?;

    cfg.server = Some(server);
    cfg.token = Some(granted.access_token);
    cfg.device_id = Some(granted.device_id);
    cfg.user_name = Some(granted.user.name.clone());
    cfg.me_ids.clear();
    if let Ok(Some(me)) = api.me(cfg.token.as_deref().unwrap_or_default()).await {
        cfg.me_ids = me.player_accounts.iter().map(|a| a.primary_id.clone()).collect();
    }
    cfg.save(dir)?;

    println!();
    println!("  Linked as {}. Start the RL Tracker app (or run `rl-tracker`) to track.", granted.user.name);
    if cfg.me_ids.is_empty() {
        println!("  (No in-game ID on your account yet: sign in with Steam, or play a match and it's picked up.)");
    }
    Ok(())
}

async fn unlink(dir: &Path) -> Result<()> {
    let mut cfg = Config::load(dir)?;
    let Some(token) = cfg.token.clone() else {
        println!("This PC isn't linked.");
        return Ok(());
    };
    match Api::new(cfg.server())?.unlink(&token).await {
        Ok(()) => println!("Unlinked. The server no longer accepts this PC's token."),
        Err(e) => println!(
            "Removed the token here, but couldn't tell the server ({e}). Unlink it in Settings on the website."
        ),
    }
    cfg.forget_link();
    cfg.save(dir)
}

async fn status(dir: &Path) -> Result<()> {
    let cfg = Config::load(dir)?;
    let queued = Queue::new(dir).pending().len();
    println!("Data folder:  {}", dir.display());
    println!("Server:       {}", cfg.server());
    match &cfg.token {
        None => println!("Linked:       no (run `rl-tracker link`)"),
        Some(token) => match Api::new(cfg.server())?.me(token).await {
            Ok(Some(me)) => {
                println!("Linked as:    {}", me.user.name);
                for a in &me.player_accounts {
                    let tag = if a.verified { "verified" } else { "claimed" };
                    println!("In-game ID:   {} ({}, {tag})", a.primary_id, a.name);
                }
            }
            Ok(None) => println!("Linked:       no longer (unlinked on the website); run `rl-tracker link`"),
            Err(e) => println!(
                "Linked as:    {} (server unreachable: {e})",
                cfg.user_name.as_deref().unwrap_or("?")
            ),
        },
    }
    println!("Queued:       {queued} match(es) waiting to upload");
    Ok(())
}

async fn track(dir: &Path, args: RunArgs) -> Result<()> {
    let mut cfg = Config::load(dir).context("reading the client config")?;
    let queue = Queue::new(dir);
    let wake = Arc::new(Notify::new());
    let mut uploader = Uploader::new(queue.clone(), wake.clone(), engine::no_listener());

    if args.offline {
        info!("offline mode: results are not uploaded");
    } else if let Some(token) = cfg.token.clone() {
        let api = Api::new(cfg.server())?;
        match api.me(&token).await {
            Ok(Some(info)) => {
                cfg.user_name = Some(info.user.name.clone());
                cfg.me_ids = info.player_accounts.iter().map(|a| a.primary_id.clone()).collect();
                if let Err(e) = cfg.save(dir) {
                    warn!("couldn't save the config: {e}");
                }
                info!("uploading to {} as {}", cfg.server(), info.user.name);
            }
            Ok(None) => warn!("the server no longer accepts this PC (unlinked?). Matches are queued; run `rl-tracker link`."),
            Err(e) => warn!("can't reach {} ({e}); matches are queued until it's back", cfg.server()),
        }
        let waiting = queue.pending().len();
        if waiting > 0 {
            info!("{waiting} queued match(es) from before will be uploaded");
        }
        uploader.start(api, token);
    } else {
        warn!("not linked to an account: matches are queued and uploaded once you run `rl-tracker link`.");
    }

    let mut me: Vec<String> = args.me.iter().cloned().collect();
    me.extend(cfg.me_ids.iter().cloned());
    let (_identity_tx, identity_rx) = watch::channel(Identity { me });
    let output = Output {
        json: args.json,
        log: args.log,
        queue: (!args.offline).then(|| (queue.clone(), wake.clone())),
        hold: None,
        listener: engine::no_listener(),
    };
    // Matches the app was still holding (for screenshots) are uploaded here too.
    if !args.offline {
        let hold = Arc::new(std::sync::atomic::AtomicU64::new(cfg.hold_seconds()));
        tokio::spawn(engine::release_loop(queue, hold, wake, engine::no_listener()));
    }

    let addr = format!("{}:{}", args.host, args.port);
    info!("RL Tracker client {} — waiting for Rocket League on {addr}", env!("CARGO_PKG_VERSION"));
    tokio::select! {
        _ = engine::run_game(addr, identity_rx, output) => {}
        _ = tokio::signal::ctrl_c() => info!("stopping"),
    }
    Ok(())
}
