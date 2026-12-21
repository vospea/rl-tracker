//! Dashboard: what you're queueing for, the session, playlists, recent matches.

use eframe::egui::{self, RichText};
use serde_json::json;

use super::TableOpts;
use crate::app::{action, Act, App, Page};
use crate::types::{Dashboard, Settings};
use crate::widgets::{self, heading, muted, MUTED};

impl App {
    pub fn dashboard_page(&mut self, ui: &mut egui::Ui, d: &Dashboard) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Dashboard").size(24.0).strong());
            let filter = if self.queue == "ALL" { String::new() } else { format!(" in {}", self.queue.to_lowercase()) };
            ui.label(RichText::new(format!("{} matches tracked{filter}", d.match_count)).color(MUTED));
        });
        ui.add_space(6.0);
        self.now_playing(ui, d);
        ui.add_space(12.0);

        // ---------------- Session
        ui.horizontal(|ui| {
            let title = match &d.session {
                Some(s) if !s.active => "Last session",
                _ => "Current session",
            };
            heading(ui, title);
            let note = match &d.session {
                Some(s) => format!(
                    "{} {} · {}",
                    if s.active { "Started" } else { "Ended" },
                    widgets::ago(if s.active { s.start } else { s.end }),
                    widgets::duration(s.start, s.end)
                ),
                None => "No games yet. Your next match starts it.".into(),
            };
            muted(ui, note);
        });
        if let Some(s) = &d.session {
            self.session_block(ui, s);
        }
        ui.add_space(14.0);

        // ---------------- Playlists
        heading(ui, "Playlists");
        if d.playlists.is_empty() {
            muted(ui, "Nothing here yet. Play an online match and it shows up automatically.");
        } else {
            for row in d.playlists.chunks(3) {
                ui.columns(3, |cols| {
                    for (i, p) in row.iter().enumerate() {
                        self.playlist_card(&mut cols[i], p, true);
                    }
                });
            }
        }
        ui.add_space(14.0);

        // ---------------- Recent
        ui.horizontal(|ui| {
            heading(ui, "Recent matches");
            if ui.link("View all").clicked() {
                self.act(Act::Go(Page::Matches));
            }
        });
        self.match_table(ui, &d.recent, &d.meta, TableOpts { show_playlist: true, editable: false, id: "recent" });
    }

    /// The Stats API can't tell ranked from casual, so you say what you're queueing for.
    fn now_playing(&mut self, ui: &mut egui::Ui, d: &Dashboard) {
        let s: &Settings = &d.settings;
        widgets::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Queueing for").color(MUTED));
                let current = widgets::queue_label(&d.meta, &s.queue);
                egui::ComboBox::from_id_salt("np-queue").selected_text(current).width(130.0).show_ui(ui, |ui| {
                    for q in &d.meta.queues {
                        if ui.selectable_label(q.key == s.queue, &q.label).clicked() && q.key != s.queue {
                            self.act(Act::Do(action("setQueue", json!({ "queue": q.key })), format!("New matches go to {}", q.label)));
                        }
                    }
                });
                ui.add_space(10.0);
                ui.label(RichText::new("Playlist").color(MUTED));
                let current = if s.playlist_override == "AUTO" {
                    "Auto-detect (team size)".to_string()
                } else {
                    d.meta.playlists.iter().find(|p| p.key == s.playlist_override).map_or(s.playlist_override.clone(), |p| p.label.clone())
                };
                egui::ComboBox::from_id_salt("np-playlist").selected_text(current).width(190.0).show_ui(ui, |ui| {
                    if ui.selectable_label(s.playlist_override == "AUTO", "Auto-detect (team size)").clicked() && s.playlist_override != "AUTO" {
                        self.act(Act::Do(action("setPlaylistOverride", json!({ "playlist": "AUTO" })), "Playlist: auto-detect".into()));
                    }
                    for p in d.meta.playlists.iter().filter(|p| p.key != "OTHER") {
                        if ui.selectable_label(p.key == s.playlist_override, format!("{} ({})", p.label, p.short)).clicked()
                            && p.key != s.playlist_override
                        {
                            self.act(Act::Do(action("setPlaylistOverride", json!({ "playlist": p.key })), format!("Playlist: {}", p.label)));
                        }
                    }
                });
                ui.add_space(10.0);
                let mut on = !s.tracking_paused;
                let label = if on { "Tracking on" } else { "Tracking paused" };
                if ui.checkbox(&mut on, label).changed() {
                    let msg = if on { "Tracking on" } else { "Tracking paused" };
                    self.act(Act::Do(action("setTrackingPaused", json!({ "paused": !on })), msg.into()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("New session").on_hover_text("Start counting a fresh session now").clicked() {
                        self.act(Act::Do(action("startNewSession", json!({})), "New session started".into()));
                    }
                });
            });
        });
    }
}
