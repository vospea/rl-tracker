//! The views the website sends to the dashboard (`/api/client/*`, see
//! apps/web/src/lib/client-api.ts). Field names follow the JSON (camelCase).

use chrono::{DateTime, Utc};
use serde::Deserialize;

pub type Time = DateTime<Utc>;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub score: f64,
    pub goals: f64,
    pub assists: f64,
    pub saves: f64,
    pub shots: f64,
    pub demos: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Streak {
    #[serde(rename = "type")]
    pub kind: String,
    pub count: u32,
}

impl Streak {
    pub fn is_win(&self) -> bool {
        self.kind == "W"
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub games: u32,
    pub wins: u32,
    pub losses: u32,
    pub net: i32,
    pub win_rate: Option<f64>,
    pub current_streak: Option<Streak>,
    pub best_win_streak: u32,
    pub worst_loss_streak: u32,
    pub totals: Line,
    pub averages: Option<Line>,
    pub shooting_pct: Option<f64>,
    #[serde(default)]
    pub last_results: Vec<String>,
    pub mmr: Option<i32>,
    pub mmr_change: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct KeyLabel {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlaylistMeta {
    pub key: String,
    pub label: String,
    pub short: String,
}

/// What the menus offer.
#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    pub queues: Vec<KeyLabel>,
    pub playlists: Vec<PlaylistMeta>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub queue: String,
    pub playlist_override: String,
    pub session_gap_minutes: u32,
    pub tracking_paused: bool,
}

/// Net wins after each decided game, for the chart.
#[derive(Debug, Clone, Deserialize)]
pub struct Point {
    pub game: u32,
    pub net: i32,
    pub won: bool,
    pub playlist: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistSummary {
    pub playlist: String,
    pub label: String,
    pub short: String,
    pub summary: Summary,
    #[serde(default)]
    pub session_net: Option<i32>,
    #[serde(default)]
    pub session_mmr: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub active: bool,
    pub start: Time,
    pub end: Time,
    pub summary: Summary,
    pub by_playlist: Vec<PlaylistSummary>,
    pub series: Vec<Point>,
}

/// Someone else in a match: you, or a friend who uploaded it too.
#[derive(Debug, Clone, Deserialize)]
pub struct Mate {
    pub id: String,
    pub name: String,
    pub you: bool,
    pub teammate: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRow {
    /// Participant id (what the match actions change).
    pub id: String,
    pub playlist: String,
    pub playlist_label: String,
    pub queue: String,
    pub ended_at: Time,
    pub won: Option<bool>,
    pub abandoned: bool,
    pub overtime: bool,
    pub team: Option<i32>,
    pub blue_score: u32,
    pub orange_score: u32,
    pub me: Option<Line>,
    pub mmr: Option<i32>,
    pub mmr_change: Option<i32>,
    #[serde(default)]
    pub together: Vec<Mate>,
}

impl MatchRow {
    /// (yours, theirs); orange is team 1.
    pub fn score(&self) -> (u32, u32) {
        if self.team == Some(1) { (self.orange_score, self.blue_score) } else { (self.blue_score, self.orange_score) }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub meta: Meta,
    pub settings: Settings,
    pub match_count: u32,
    pub session: Option<SessionView>,
    pub playlists: Vec<PlaylistSummary>,
    pub recent: Vec<MatchRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Matches {
    pub meta: Meta,
    pub matches: Vec<MatchRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SessionRow {
    pub start: Time,
    pub end: Time,
    pub summary: Summary,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlaylistPage {
    pub meta: Meta,
    pub label: String,
    pub short: String,
    pub summary: Summary,
    pub series: Vec<Point>,
    pub sessions: Vec<SessionRow>,
    pub matches: Vec<MatchRow>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FriendUser {
    pub id: String,
    pub name: String,
    pub online: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub user: FriendUser,
    pub is_me: bool,
    pub summary: Summary,
    pub last_played: Option<Time>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendRequest {
    pub id: String,
    pub user: FriendUser,
    pub created_at: Time,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Friends {
    pub me: Overview,
    pub friends: Vec<Overview>,
    pub incoming: Vec<FriendRequest>,
    pub outgoing: Vec<FriendRequest>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Together {
    pub games: u32,
    pub teammates: u32,
    pub wins_together: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub meta: Meta,
    pub person: FriendUser,
    pub is_me: bool,
    pub friends_since: Option<Time>,
    pub last_played: Option<Time>,
    pub summary: Summary,
    pub together: Option<Together>,
    pub session: Option<SessionView>,
    pub playlists: Vec<PlaylistSummary>,
    pub recent: Vec<MatchRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub created_at: Time,
    pub last_seen_at: Option<Time>,
    pub matches: u32,
    pub this_pc: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAccount {
    pub id: String,
    pub primary_id: String,
    pub platform: String,
    pub name: String,
    pub verified: bool,
    pub matches: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Login {
    pub provider_id: String,
    pub account_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPage {
    pub name: String,
    pub settings: Settings,
    pub devices: Vec<Device>,
    pub player_accounts: Vec<PlayerAccount>,
    pub logins: Vec<Login>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// none, friends, sent or received.
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Search {
    pub people: Vec<Person>,
}
