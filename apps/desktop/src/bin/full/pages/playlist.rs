//! One playlist: all-time numbers, the net chart, sessions and matches.

use eframe::egui::{self, RichText};

use super::TableOpts;
use crate::app::App;
use crate::types::PlaylistPage;
use crate::widgets::{self, fixed1, heading, mmr_text, muted, pct, signed, tone, MUTED};

impl App {
    pub fn playlist_page(&mut self, ui: &mut egui::Ui, d: &PlaylistPage) {
        let s = &d.summary;
        ui.horizontal(|ui| {
            ui.label(RichText::new(&d.label).size(24.0).strong());
            ui.label(RichText::new(&d.short).size(18.0).color(MUTED));
        });
        if let Some(mmr) = s.mmr {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{mmr} MMR")).strong());
                if let Some(c) = s.mmr_change {
                    ui.label(RichText::new(signed(c)).color(tone(c)));
                    muted(ui, "over the tracked games");
                }
            });
        }
        ui.add_space(8.0);

        let avg = |f: fn(&crate::types::Line) -> f64| fixed1(s.averages.as_ref().map(f));
        widgets::tile_grid(
            ui,
            4,
            vec![
                ("Record", RichText::new(format!("{}–{}", s.wins, s.losses)), format!("{} win rate", pct(s.win_rate))),
                ("Current streak", widgets::streak_text(&s.current_streak), format!("Last: {}", s.last_results.join(" "))),
                ("Best win streak", RichText::new(s.best_win_streak.to_string()), format!("Longest loss streak: {}", s.worst_loss_streak)),
                ("Net wins (all time)", widgets::net_text(s.net), format!("{} games", s.games)),
                ("Goals / game", RichText::new(avg(|l| l.goals)), format!("{:.0} total", s.totals.goals)),
                ("Assists / game", RichText::new(avg(|l| l.assists)), format!("{:.0} total", s.totals.assists)),
                ("Saves / game", RichText::new(avg(|l| l.saves)), format!("{:.0} total", s.totals.saves)),
                ("Shooting", RichText::new(pct(s.shooting_pct)), format!("{:.0} of {:.0} shots", s.totals.goals, s.totals.shots)),
            ],
        );
        ui.add_space(6.0);
        let label = d.label.clone();
        widgets::titled(ui, "Net wins over time", "wins minus losses after each game", |ui| {
            crate::chart::net_chart(ui, &d.series, 240.0, &|_| label.clone());
        });
        ui.add_space(12.0);

        heading(ui, "Sessions");
        if d.sessions.is_empty() {
            muted(ui, "No sessions yet.");
        } else {
            widgets::card(ui, |ui| {
                egui::Grid::new("playlist-sessions").striped(true).spacing([22.0, 8.0]).show(ui, |ui| {
                    for h in ["Date", "Length", "Record", "Gain", "MMR", "Best streak", "Goals", "Saves"] {
                        ui.label(RichText::new(h).small().color(MUTED));
                    }
                    ui.end_row();
                    for sess in &d.sessions {
                        let ss = &sess.summary;
                        ui.label(widgets::local(sess.start));
                        ui.label(RichText::new(widgets::duration(sess.start, sess.end)).color(MUTED));
                        ui.label(format!("{}–{}", ss.wins, ss.losses));
                        ui.label(widgets::net_text(ss.net));
                        ui.label(mmr_text(ss.mmr_change));
                        ui.label(format!("{}W", ss.best_win_streak));
                        ui.label(format!("{:.0}", ss.totals.goals));
                        ui.label(format!("{:.0}", ss.totals.saves));
                        ui.end_row();
                    }
                });
            });
        }
        ui.add_space(12.0);
        heading(ui, "Matches");
        self.match_table(ui, &d.matches, &d.meta, TableOpts { show_playlist: false, editable: true, id: "playlist-matches" });
    }
}
