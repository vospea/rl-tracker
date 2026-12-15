//! Rocket League Stats API messages.
//!
//! The game listens on TCP (default port 49123) and streams JSON objects back
//! to back, with no separator: `{"Event":"UpdateState","Data":"{...}"}{...}`.
//! `Data` is itself a JSON-encoded *string* (some builds send an object), so it
//! is decoded in two steps.

use serde::Deserialize;
use serde_json::Value;

/// A decoded message: event name plus its (already unwrapped) data.
#[derive(Debug, Clone)]
pub struct Message {
    pub event: String,
    pub data: Value,
}

/// Turns one raw top-level JSON value into a [`Message`].
/// Returns `None` for anything that isn't `{ "Event": string, "Data": ... }`.
pub fn into_message(raw: Value) -> Option<Message> {
    let Value::Object(mut obj) = raw else { return None };
    let event = match obj.remove("Event")? {
        Value::String(s) => s,
        _ => return None,
    };
    let data = match obj.remove("Data").unwrap_or(Value::Null) {
        Value::String(s) => serde_json::from_str(&s).ok()?,
        other => other,
    };
    Some(Message { event, data })
}

/// Reads `MatchGuid` from any event's data. Empty for offline games.
pub fn match_guid(data: &Value) -> &str {
    data.get("MatchGuid").and_then(Value::as_str).unwrap_or("")
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct UpdateState {
    #[serde(rename = "MatchGuid")]
    pub match_guid: String,
    #[serde(rename = "Players")]
    pub players: Vec<Player>,
    #[serde(rename = "Game")]
    pub game: Option<Game>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Player {
    #[serde(rename = "Name")]
    pub name: String,
    /// "Platform|Uid|Splitscreen", e.g. "Epic|abc123|0".
    #[serde(rename = "PrimaryId")]
    pub primary_id: String,
    #[serde(rename = "TeamNum")]
    pub team_num: i64,
    #[serde(rename = "Score")]
    pub score: i64,
    #[serde(rename = "Goals")]
    pub goals: i64,
    #[serde(rename = "Shots")]
    pub shots: i64,
    #[serde(rename = "Assists")]
    pub assists: i64,
    #[serde(rename = "Saves")]
    pub saves: i64,
    #[serde(rename = "Touches")]
    pub touches: i64,
    #[serde(rename = "Demos")]
    pub demos: i64,
    /// Live car fields: only sent for players on *your* team (or when spectating).
    #[serde(rename = "Boost")]
    pub boost: Option<f64>,
    #[serde(rename = "bHasCar")]
    pub has_car: Option<bool>,
}

impl Player {
    pub fn has_live_car_data(&self) -> bool {
        self.boost.is_some() || self.has_car.is_some()
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Game {
    #[serde(rename = "Teams")]
    pub teams: Vec<Team>,
    #[serde(rename = "TimeSeconds")]
    pub time_seconds: f64,
    #[serde(rename = "bOvertime")]
    pub overtime: bool,
    #[serde(rename = "Arena")]
    pub arena: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Team {
    #[serde(rename = "TeamNum")]
    pub team_num: i64,
    #[serde(rename = "Score")]
    pub score: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct MatchEnded {
    #[serde(rename = "MatchGuid")]
    pub match_guid: String,
    #[serde(rename = "WinnerTeamNum")]
    pub winner_team_num: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn unwraps_string_encoded_data() {
        let raw = json!({ "Event": "MatchEnded", "Data": "{\"MatchGuid\":\"A\",\"WinnerTeamNum\":1}" });
        let msg = into_message(raw).unwrap();
        assert_eq!(msg.event, "MatchEnded");
        let ended: MatchEnded = serde_json::from_value(msg.data).unwrap();
        assert_eq!(ended.match_guid, "A");
        assert_eq!(ended.winner_team_num, 1);
    }

    #[test]
    fn accepts_object_data_and_extra_fields() {
        let raw = json!({ "Event": "UpdateState", "Data": {
            "MatchGuid": "B",
            "Players": [{ "Name": "x", "PrimaryId": "Epic|1|0", "TeamNum": 0, "Boost": 33, "Loadout": ["Body_Octane"] }],
            "Game": { "Teams": [{ "TeamNum": 0, "Score": 2 }], "TimeSeconds": 120, "Arena": "Stadium_P" }
        }});
        let msg = into_message(raw).unwrap();
        let s: UpdateState = serde_json::from_value(msg.data).unwrap();
        assert_eq!(s.players[0].name, "x");
        assert!(s.players[0].has_live_car_data());
        assert_eq!(s.game.unwrap().teams[0].score, 2);
    }

    #[test]
    fn rejects_non_messages() {
        assert!(into_message(json!([1, 2])).is_none());
        assert!(into_message(json!({ "Data": {} })).is_none());
    }
}
