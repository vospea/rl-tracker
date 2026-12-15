//! Follows matches through Stats API events and produces a [`MatchSummary`]
//! when one ends. (Originally ported from the web app's in-server listener,
//! which this client replaced.)
//!
//! Pure state machine: the caller passes in the current time, which keeps it
//! easy to test. Call [`Tracker::tick`] regularly so a finished match is
//! emitted even if the game goes quiet.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};

use crate::protocol::{match_guid, MatchEnded, Message, UpdateState};
use crate::summary::{MatchSummary, Playlist, PlayerLine, SCHEMA_VERSION};

/// Wait for a few more UpdateState ticks after MatchEnded so final scores are in.
pub const RECORD_DELAY: Duration = Duration::from_millis(1500);
/// How many finished matches to remember, to ignore their post-match events.
const RECENT_LIMIT: usize = 16;

/// What the tracker reports back.
#[derive(Debug, Clone)]
pub enum TrackerEvent {
    MatchStarted { guid: String },
    MatchFinished(MatchSummary),
}

/// Who you are, if known: in-game names or PrimaryIds, from `--me` and from
/// the IDs the server has on your account.
#[derive(Debug, Clone, Default)]
pub struct Identity {
    pub me: Vec<String>,
}

impl Identity {
    fn matches(&self, p: &TrackedPlayer) -> bool {
        self.me
            .iter()
            .any(|me| p.primary_id == *me || p.name.eq_ignore_ascii_case(me.trim()))
    }
}

#[derive(Debug, Clone)]
struct TrackedPlayer {
    name: String,
    primary_id: String,
    team_num: u8,
    score: i64,
    goals: i64,
    shots: i64,
    assists: i64,
    saves: i64,
    demos: i64,
    touches: i64,
}

#[derive(Debug)]
struct MatchState {
    guid: String,
    started_at: DateTime<Utc>,
    arena: Option<String>,
    /// Keyed by PrimaryId + name, so players who leave keep their last stats.
    players: HashMap<(String, String), TrackedPlayer>,
    max_team_size: usize,
    scores: [i64; 2],
    overtime: bool,
    /// Frames in which only this team had live car data, i.e. your team.
    local_votes: [u32; 2],
    round_started: bool,
    /// Set by MatchEnded: (winner, when).
    ended: Option<(Option<u8>, Instant)>,
}

impl MatchState {
    fn new(guid: &str) -> Self {
        Self {
            guid: guid.to_string(),
            started_at: Utc::now(),
            arena: None,
            players: HashMap::new(),
            max_team_size: 0,
            scores: [0, 0],
            overtime: false,
            local_votes: [0, 0],
            round_started: false,
            ended: None,
        }
    }

    fn local_team(&self) -> Option<u8> {
        match self.local_votes {
            [0, 0] => None,
            [a, b] => Some(if a >= b { 0 } else { 1 }),
        }
    }
}

pub struct Tracker {
    identity: Identity,
    state: Option<MatchState>,
    /// Matches already reported with a result. The podium screen keeps sending
    /// events for them, which must not start a "new" match. Matches you left
    /// early aren't listed, so rejoining one still tracks it.
    finished: VecDeque<String>,
}

impl Tracker {
    pub fn new(identity: Identity) -> Self {
        Self { identity, state: None, finished: VecDeque::new() }
    }

    /// Who you are changed (e.g. after linking): applies to the next finished match.
    pub fn set_identity(&mut self, identity: Identity) {
        self.identity = identity;
    }

    pub fn handle(&mut self, msg: &Message, now: Instant) -> Vec<TrackerEvent> {
        let mut out = Vec::new();
        let guid = match_guid(&msg.data).to_string();
        if !guid.is_empty() && self.finished.contains(&guid) {
            return self.tick(now);
        }

        match msg.event.as_str() {
            "MatchCreated" | "MatchInitialized" if !guid.is_empty() => {
                self.ensure_state(&guid, &mut out);
            }
            "RoundStarted" if !guid.is_empty() => {
                self.ensure_state(&guid, &mut out).round_started = true;
            }
            "UpdateState" => {
                if let Ok(update) = serde_json::from_value::<UpdateState>(msg.data.clone()) {
                    self.on_update(update, &mut out);
                }
            }
            "MatchEnded" if !guid.is_empty() => {
                let winner = serde_json::from_value::<MatchEnded>(msg.data.clone())
                    .ok()
                    .and_then(|e| team(e.winner_team_num));
                let st = self.ensure_state(&guid, &mut out);
                if st.ended.is_none() {
                    st.ended = Some((winner, now));
                }
            }
            "MatchDestroyed" => {
                let same = self.state.as_ref().is_some_and(|s| guid.is_empty() || s.guid == guid);
                if same {
                    self.close_current(&mut out);
                }
            }
            _ => {}
        }

        out.extend(self.tick(now));
        out
    }

    /// Emits a match once RECORD_DELAY has passed since MatchEnded.
    pub fn tick(&mut self, now: Instant) -> Vec<TrackerEvent> {
        let ready = self
            .state
            .as_ref()
            .and_then(|s| s.ended)
            .is_some_and(|(_, at)| now.duration_since(at) >= RECORD_DELAY);
        let mut out = Vec::new();
        if ready {
            self.close_current(&mut out);
        }
        out
    }

    /// The game closed the connection: treat it like leaving the match.
    pub fn on_disconnect(&mut self) -> Vec<TrackerEvent> {
        let mut out = Vec::new();
        self.close_current(&mut out);
        out
    }

    /// Live info for status display: (playlist, blue, orange). Used by the tray UI later.
    #[allow(dead_code)]
    pub fn live(&self) -> Option<(Playlist, i64, i64)> {
        self.state.as_ref().filter(|s| s.ended.is_none()).map(|s| {
            (
                Playlist::detect(s.arena.as_deref(), s.max_team_size),
                s.scores[0],
                s.scores[1],
            )
        })
    }

    // ----- internals ------------------------------------------------------

    fn ensure_state(&mut self, guid: &str, out: &mut Vec<TrackerEvent>) -> &mut MatchState {
        if self.state.as_ref().is_some_and(|s| s.guid != guid) {
            self.close_current(out);
        }
        if self.state.is_none() {
            out.push(TrackerEvent::MatchStarted { guid: guid.to_string() });
        }
        self.state.get_or_insert_with(|| MatchState::new(guid))
    }

    /// Finishes the current match: a result if it ended, otherwise "left early".
    fn close_current(&mut self, out: &mut Vec<TrackerEvent>) {
        if let Some(st) = self.state.take() {
            if let Some(summary) = self.finish(st) {
                if !summary.abandoned {
                    self.finished.push_back(summary.guid.clone());
                    if self.finished.len() > RECENT_LIMIT {
                        self.finished.pop_front();
                    }
                }
                out.push(TrackerEvent::MatchFinished(summary));
            }
        }
    }

    fn on_update(&mut self, u: UpdateState, out: &mut Vec<TrackerEvent>) {
        // Offline games (freeplay, training, bots) have no MatchGuid: ignore.
        if u.match_guid.is_empty() {
            return;
        }
        let st = self.ensure_state(&u.match_guid, out);
        let ended = st.ended.is_some();

        if !ended {
            let mut sizes = [0usize; 2];
            let mut local = [false; 2];
            for p in &u.players {
                if let Some(t) = team(p.team_num) {
                    sizes[t as usize] += 1;
                    if p.has_live_car_data() {
                        local[t as usize] = true;
                    }
                }
            }
            st.max_team_size = st.max_team_size.max(sizes[0]).max(sizes[1]);
            if local[0] != local[1] {
                st.local_votes[if local[0] { 0 } else { 1 }] += 1;
            }
        }

        for p in &u.players {
            let Some(team_num) = team(p.team_num) else { continue };
            let key = (p.primary_id.clone(), p.name.clone());
            // After MatchEnded only refresh players we already know.
            if ended && !st.players.contains_key(&key) {
                continue;
            }
            st.players.insert(
                key,
                TrackedPlayer {
                    name: p.name.clone(),
                    primary_id: if p.primary_id.is_empty() {
                        format!("Unknown|{}|0", p.name)
                    } else {
                        p.primary_id.clone()
                    },
                    team_num,
                    score: p.score,
                    goals: p.goals,
                    shots: p.shots,
                    assists: p.assists,
                    saves: p.saves,
                    demos: p.demos,
                    touches: p.touches,
                },
            );
        }

        if let Some(game) = u.game {
            if !game.arena.is_empty() {
                st.arena = Some(game.arena);
            }
            for t in &game.teams {
                if let Some(i) = team(t.team_num) {
                    st.scores[i as usize] = st.scores[i as usize].max(t.score);
                }
            }
            st.overtime |= game.overtime;
        }
    }

    fn finish(&self, st: MatchState) -> Option<MatchSummary> {
        let abandoned = st.ended.is_none();
        // Leaving a lobby before kickoff isn't a game.
        if abandoned && !st.round_started {
            return None;
        }
        if st.players.is_empty() {
            return None;
        }

        let winner_team = st.ended.and_then(|(w, _)| w);
        let local_team = st.local_team();
        let mut players: Vec<&TrackedPlayer> = st.players.values().collect();
        players.sort_by(|a, b| a.team_num.cmp(&b.team_num).then(b.score.cmp(&a.score)));

        let me = players.iter().find(|p| self.identity.matches(p)).copied();
        let my_team = me.map(|p| p.team_num).or(local_team);
        let won = match (my_team, abandoned, winner_team) {
            (Some(_), true, _) => Some(false),
            (Some(mine), false, Some(w)) => Some(mine == w),
            _ => None,
        };

        Some(MatchSummary {
            schema_version: SCHEMA_VERSION,
            guid: st.guid.clone(),
            playlist: Playlist::detect(st.arena.as_deref(), st.max_team_size),
            arena: st.arena.clone(),
            team_size: st.max_team_size,
            started_at: st.started_at,
            ended_at: Utc::now(),
            overtime: st.overtime,
            abandoned,
            winner_team,
            blue_score: st.scores[0],
            orange_score: st.scores[1],
            local_team,
            my_team,
            won,
            players: players
                .iter()
                .map(|p| PlayerLine {
                    name: p.name.clone(),
                    primary_id: p.primary_id.clone(),
                    team_num: p.team_num,
                    score: p.score,
                    goals: p.goals,
                    shots: p.shots,
                    assists: p.assists,
                    saves: p.saves,
                    demos: p.demos,
                    touches: p.touches,
                    on_local_team: local_team == Some(p.team_num),
                    is_me: me.is_some_and(|m| std::ptr::eq(m, *p)),
                    mmr: None,
                    mmr_change: None,
                })
                .collect(),
        })
    }
}

fn team(n: i64) -> Option<u8> {
    match n {
        0 => Some(0),
        1 => Some(1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn msg(event: &str, data: serde_json::Value) -> Message {
        Message { event: event.into(), data }
    }

    /// A 2v2 tick: you (blue) get live car data, the other team doesn't.
    fn update(guid: &str, blue: i64, orange: i64) -> Message {
        msg(
            "UpdateState",
            json!({
                "MatchGuid": guid,
                "Players": [
                    { "Name": "Me", "PrimaryId": "Epic|me|0", "TeamNum": 0, "Goals": blue, "Boost": 50 },
                    { "Name": "Mate", "PrimaryId": "Steam|m|0", "TeamNum": 0, "Boost": 20 },
                    { "Name": "Opp1", "PrimaryId": "Steam|o1|0", "TeamNum": 1, "Goals": orange },
                    { "Name": "Opp2", "PrimaryId": "Steam|o2|0", "TeamNum": 1 }
                ],
                "Game": {
                    "Teams": [{ "TeamNum": 0, "Score": blue }, { "TeamNum": 1, "Score": orange }],
                    "TimeSeconds": 100, "bOvertime": false, "Arena": "Stadium_P"
                }
            }),
        )
    }

    fn finished(events: Vec<TrackerEvent>) -> Vec<MatchSummary> {
        events
            .into_iter()
            .filter_map(|e| match e {
                TrackerEvent::MatchFinished(s) => Some(s),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn records_a_win_after_the_delay() {
        let mut t = Tracker::new(Identity { me: vec!["me".into()] });
        let t0 = Instant::now();
        t.handle(&msg("MatchCreated", json!({ "MatchGuid": "G1" })), t0);
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G1" })), t0);
        t.handle(&update("G1", 3, 1), t0);
        let early = t.handle(&msg("MatchEnded", json!({ "MatchGuid": "G1", "WinnerTeamNum": 0 })), t0);
        assert!(finished(early).is_empty(), "waits for final ticks");

        let done = finished(t.tick(t0 + RECORD_DELAY));
        assert_eq!(done.len(), 1);
        let m = &done[0];
        assert_eq!(m.playlist, Playlist::Doubles);
        assert_eq!((m.blue_score, m.orange_score), (3, 1));
        assert_eq!(m.local_team, Some(0));
        assert_eq!(m.won, Some(true));
        assert_eq!(m.me().unwrap().goals, 3);
    }

    #[test]
    fn detects_your_team_without_identity() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G2" })), t0);
        t.handle(&update("G2", 0, 2), t0);
        t.handle(&msg("MatchEnded", json!({ "MatchGuid": "G2", "WinnerTeamNum": 1 })), t0);
        let m = &finished(t.handle(&msg("MatchDestroyed", json!({ "MatchGuid": "G2" })), t0))[0];
        assert_eq!(m.my_team, Some(0));
        assert_eq!(m.won, Some(false));
        assert!(m.me().is_none());
    }

    #[test]
    fn leaving_mid_match_is_a_loss() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G3" })), t0);
        t.handle(&update("G3", 2, 0), t0);
        let m = &finished(t.handle(&msg("MatchDestroyed", json!({ "MatchGuid": "G3" })), t0))[0];
        assert!(m.abandoned);
        assert_eq!(m.won, Some(false));
    }

    #[test]
    fn leaving_before_kickoff_is_ignored() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&update("G4", 0, 0), t0);
        assert!(finished(t.handle(&msg("MatchDestroyed", json!({ "MatchGuid": "G4" })), t0)).is_empty());
    }

    #[test]
    fn ignores_offline_games() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&update("", 1, 0), t0);
        assert!(t.live().is_none());
    }

    #[test]
    fn disconnect_mid_match_counts_as_left() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G5" })), t0);
        t.handle(&update("G5", 0, 0), t0);
        let m = &finished(t.on_disconnect())[0];
        assert!(m.abandoned);
    }

    #[test]
    fn podium_events_after_a_result_are_ignored() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G7" })), t0);
        t.handle(&update("G7", 1, 0), t0);
        t.handle(&msg("MatchEnded", json!({ "MatchGuid": "G7", "WinnerTeamNum": 0 })), t0);
        assert_eq!(finished(t.tick(t0 + RECORD_DELAY)).len(), 1);

        let later = t0 + RECORD_DELAY * 2;
        let events = t.handle(&update("G7", 1, 0), later);
        assert!(events.is_empty(), "no new match for the same guid");
        assert!(t.live().is_none());
        assert!(finished(t.handle(&msg("MatchDestroyed", json!({ "MatchGuid": "G7" })), later)).is_empty());
    }

    #[test]
    fn rejoining_a_match_you_left_is_tracked_again() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G8" })), t0);
        t.handle(&update("G8", 0, 0), t0);
        assert!(finished(t.on_disconnect())[0].abandoned);

        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G8" })), t0);
        t.handle(&update("G8", 2, 0), t0);
        t.handle(&msg("MatchEnded", json!({ "MatchGuid": "G8", "WinnerTeamNum": 0 })), t0);
        let m = &finished(t.tick(t0 + RECORD_DELAY))[0];
        assert_eq!(m.won, Some(true));
        assert!(!m.abandoned);
    }

    #[test]
    fn keeps_scores_from_players_who_left() {
        let mut t = Tracker::new(Identity::default());
        let t0 = Instant::now();
        t.handle(&msg("RoundStarted", json!({ "MatchGuid": "G6" })), t0);
        t.handle(&update("G6", 1, 1), t0);
        // Opp2 leaves: next tick has only three players.
        t.handle(
            &msg("UpdateState", json!({ "MatchGuid": "G6", "Players": [
                { "Name": "Me", "PrimaryId": "Epic|me|0", "TeamNum": 0, "Boost": 1 }
            ]})),
            t0,
        );
        t.handle(&msg("MatchEnded", json!({ "MatchGuid": "G6", "WinnerTeamNum": 0 })), t0);
        let m = &finished(t.tick(t0 + RECORD_DELAY))[0];
        assert_eq!(m.players.len(), 4);
        assert_eq!(m.team_size, 2);
    }
}
