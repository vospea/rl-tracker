//! The finished-match record. This is what the client will upload later, so
//! it carries a schema version and uses camelCase like the web app.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSummary {
    pub schema_version: u32,
    pub guid: String,
    pub playlist: Playlist,
    pub arena: Option<String>,
    pub team_size: usize,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub overtime: bool,
    /// You left before the end (counted as a loss).
    pub abandoned: bool,
    pub winner_team: Option<u8>,
    pub blue_score: i64,
    pub orange_score: i64,
    /// Team the game streamed live car data for.
    pub local_team: Option<u8>,
    /// Your team: from `--me` if it matched a player, else `local_team`.
    pub my_team: Option<u8>,
    pub won: Option<bool>,
    pub players: Vec<PlayerLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerLine {
    pub name: String,
    pub primary_id: String,
    pub team_num: u8,
    pub score: i64,
    pub goals: i64,
    pub shots: i64,
    pub assists: i64,
    pub saves: i64,
    pub demos: i64,
    pub touches: i64,
    pub on_local_team: bool,
    pub is_me: bool,
    /// MMR after the match and its change, read from a scoreboard screenshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mmr: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mmr_change: Option<i64>,
}

/// Same keys as the web app (apps/web/src/lib/playlists.ts).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Playlist {
    Duel,
    Doubles,
    Standard,
    Chaos,
    Hoops,
    Dropshot,
    Other,
}

impl Playlist {
    /// The Stats API doesn't name the playlist: special arenas first, then team size.
    pub fn detect(arena: Option<&str>, team_size: usize) -> Self {
        let a = arena.unwrap_or("").to_ascii_lowercase();
        if a.contains("hoops") {
            return Self::Hoops;
        }
        if a.contains("shattershot") {
            return Self::Dropshot;
        }
        match team_size {
            1 => Self::Duel,
            2 => Self::Doubles,
            3 => Self::Standard,
            4 => Self::Chaos,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Duel => "Duel 1v1",
            Self::Doubles => "Doubles 2v2",
            Self::Standard => "Standard 3v3",
            Self::Chaos => "Chaos 4v4",
            Self::Hoops => "Hoops",
            Self::Dropshot => "Dropshot",
            Self::Other => "Other",
        }
    }
}

impl MatchSummary {
    pub fn me(&self) -> Option<&PlayerLine> {
        self.players.iter().find(|p| p.is_me)
    }

    /// One readable line, e.g. `WIN   Standard 3v3  4-2 OT  Stadium | you: 2G 1A 3Sv 5Sh 512`.
    pub fn display_line(&self) -> String {
        let result = match (self.won, self.abandoned) {
            (_, true) => "LEFT ",
            (Some(true), _) => "WIN  ",
            (Some(false), _) => "LOSS ",
            (None, _) => "???  ",
        };
        let (mine, theirs) = match self.my_team {
            Some(1) => (self.orange_score, self.blue_score),
            _ => (self.blue_score, self.orange_score),
        };
        let arena = self
            .arena
            .as_deref()
            .map(|a| a.trim_end_matches("_P").replace('_', " "))
            .unwrap_or_default();
        let mut line = format!(
            "{result} {:<13} {mine}-{theirs}{}  {arena}",
            self.playlist.label(),
            if self.overtime { " OT" } else { "" },
        );
        if let Some(me) = self.me() {
            line.push_str(&format!(
                " | you: {}G {}A {}Sv {}Sh {}",
                me.goals, me.assists, me.saves, me.shots, me.score
            ));
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_playlists() {
        assert_eq!(Playlist::detect(Some("Stadium_P"), 1), Playlist::Duel);
        assert_eq!(Playlist::detect(Some("Stadium_P"), 3), Playlist::Standard);
        assert_eq!(Playlist::detect(Some("HoopsStadium_P"), 2), Playlist::Hoops);
        assert_eq!(Playlist::detect(Some("ShatterShot_P"), 3), Playlist::Dropshot);
        assert_eq!(Playlist::detect(None, 7), Playlist::Other);
    }

    #[test]
    fn serializes_like_the_web_app() {
        let json = serde_json::to_value(Playlist::Doubles).unwrap();
        assert_eq!(json, "DOUBLES");
    }
}
