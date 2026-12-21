//! The pages, as `impl App` blocks, plus the match table they share.

mod dashboard;
mod friends;
mod matches;
mod playlist;
mod profile;
mod settings;

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::app::{action, Act, App, Page};
use crate::types::{MatchRow, Meta, PlaylistSummary, SessionView};
use crate::widgets::{self, mmr_text, muted, queue_label, result_badge, signed, tone, LOSS, MUTED, TEXT, WIN};

pub struct TableOpts {
    pub show_playlist: bool,
    /// Your own matches: offer fixing the playlist/queue and deleting.
    pub editable: bool,
    pub id: &'static str,
}

impl App {
    /// Matches newest first, like the website's table.
    pub fn match_table(&mut self, ui: &mut egui::Ui, rows: &[MatchRow], meta: &Meta, opts: TableOpts) {
        if rows.is_empty() {
            muted(ui, "No matches yet. Run the tray app next to Rocket League and play an online match.");
            return;
        }
        let with = rows.iter().any(|m| !m.together.is_empty());
        egui::ScrollArea::horizontal().id_salt(opts.id).show(ui, |ui| {
            egui::Grid::new(opts.id).striped(true).spacing([18.0, 8.0]).min_col_width(0.0).show(ui, |ui| {
                let head = |ui: &mut egui::Ui, t: &str| {
                    ui.label(RichText::new(t).small().color(MUTED));
                };
                for h in ["Result", "Score"] {
                    head(ui, h);
                }
                if opts.show_playlist {
                    head(ui, "Playlist");
                }
                for h in ["Queue", "Goals", "Assists", "Saves", "Shots", "Points", "MMR"] {
                    head(ui, h);
                }
                if with {
                    head(ui, "With");
                }
                head(ui, "When");
                if opts.editable {
                    head(ui, "");
                }
                ui.end_row();

                for m in rows {
                    result_badge(ui, m);
                    let (mine, theirs) = m.score();
                    ui.label(RichText::new(format!("{mine}–{theirs}{}", if m.overtime { " OT" } else { "" })).strong());
                    if opts.show_playlist {
                        ui.label(&m.playlist_label);
                    }
                    ui.label(RichText::new(queue_label(meta, &m.queue)).color(MUTED));
                    match &m.me {
                        Some(l) => {
                            for v in [l.goals, l.assists, l.saves, l.shots, l.score] {
                                ui.label(format!("{v:.0}"));
                            }
                        }
                        None => {
                            for _ in 0..5 {
                                ui.label(RichText::new("—").color(MUTED));
                            }
                        }
                    }
                    match (m.mmr, m.mmr_change) {
                        (Some(mmr), Some(c)) => {
                            ui.horizontal(|ui| {
                                ui.label(mmr.to_string());
                                ui.label(RichText::new(format!("({})", signed(c))).color(tone(c)).small());
                            });
                        }
                        (Some(mmr), None) => {
                            ui.label(mmr.to_string());
                        }
                        _ => {
                            ui.label(RichText::new("—").color(MUTED));
                        }
                    }
                    if with {
                        self.together(ui, m);
                    }
                    ui.label(RichText::new(widgets::ago(m.ended_at)).color(MUTED)).on_hover_text(widgets::local(m.ended_at));
                    if opts.editable {
                        self.match_menu(ui, m, meta);
                    }
                    ui.end_row();
                }
            });
        });
    }

    /// Friends (or you) who uploaded the same match: teammates, then opponents.
    fn together(&mut self, ui: &mut egui::Ui, m: &MatchRow) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let mut mates: Vec<_> = m.together.iter().collect();
            mates.sort_by_key(|p| p.teammate != Some(true));
            for p in mates {
                let (color, role) = match p.teammate {
                    Some(true) => (WIN, "teammate"),
                    Some(false) => (LOSS, "opponent"),
                    None => (TEXT, "in this match"),
                };
                let name = if p.you { "You".to_string() } else { p.name.clone() };
                let r = ui.add(egui::Label::new(RichText::new(&name).color(color).small()).sense(egui::Sense::click()));
                let r = r.on_hover_text(format!("{name} · {role}"));
                if r.clicked() && !p.you {
                    self.act(Act::Go(Page::Profile(p.id.clone())));
                }
            }
        });
    }

    fn match_menu(&mut self, ui: &mut egui::Ui, m: &MatchRow, meta: &Meta) {
        let mut chosen: Option<Act> = None;
        ui.menu_button("Edit", |ui| {
            ui.menu_button("Playlist", |ui| {
                for p in &meta.playlists {
                    if ui.selectable_label(p.key == m.playlist, format!("{} ({})", p.label, p.short)).clicked() {
                        chosen = Some(Act::Do(
                            action("updateMatch", json!({ "id": m.id, "playlist": p.key })),
                            format!("Moved to {}", p.label),
                        ));
                        ui.close();
                    }
                }
            });
            ui.menu_button("Queue", |ui| {
                for q in &meta.queues {
                    if ui.selectable_label(q.key == m.queue, &q.label).clicked() {
                        chosen = Some(Act::Do(
                            action("updateMatch", json!({ "id": m.id, "queue": q.key })),
                            format!("Moved to {}", q.label),
                        ));
                        ui.close();
                    }
                }
            });
            ui.separator();
            if ui.button(RichText::new("Delete match").color(LOSS)).clicked() {
                let (mine, theirs) = m.score();
                chosen = Some(Act::Confirm {
                    title: "Delete this match?".into(),
                    text: format!(
                        "{mine}–{theirs} in {}, {}. It's removed from your history and stats. This can't be undone.",
                        m.playlist_label,
                        widgets::local(m.ended_at)
                    ),
                    button: "Delete".into(),
                    body: action("deleteMatch", json!({ "id": m.id })),
                    done: "Match deleted".into(),
                    then: None,
                });
                ui.close();
            }
        });
        if let Some(a) = chosen {
            self.act(a);
        }
    }

    /// The session block: four numbers, per-playlist table and the trend chart.
    pub fn session_block(&mut self, ui: &mut egui::Ui, s: &SessionView) {
        let sum = &s.summary;
        let totals = &sum.totals;
        widgets::tile_grid(
            ui,
            4,
            vec![
                ("Session gain", widgets::net_text(sum.net), "wins minus losses".into()),
                ("Record", RichText::new(format!("{}–{}", sum.wins, sum.losses)), format!("{} win rate", widgets::pct(sum.win_rate))),
                ("Streak", widgets::streak_text(&sum.current_streak), format!("Best this session: {}W", sum.best_win_streak)),
                (
                    "Your goals / saves",
                    RichText::new(format!("{:.0} / {:.0}", totals.goals, totals.saves)),
                    format!("{:.0} assists · {:.0} shots", totals.assists, totals.shots),
                ),
            ],
        );
        if s.series.is_empty() {
            return;
        }
        ui.add_space(4.0);
        ui.columns(2, |cols| {
            widgets::titled(&mut cols[0], "Session by playlist", "", |ui| {
                egui::Grid::new("session-playlists").striped(true).spacing([18.0, 8.0]).show(ui, |ui| {
                    for h in ["Playlist", "Record", "Gain", "Streak", "MMR"] {
                        ui.label(RichText::new(h).small().color(MUTED));
                    }
                    ui.end_row();
                    for p in &s.by_playlist {
                        ui.label(&p.label);
                        ui.label(format!("{}–{}", p.summary.wins, p.summary.losses));
                        ui.label(widgets::net_text(p.summary.net));
                        ui.label(widgets::streak_text(&p.summary.current_streak));
                        ui.label(mmr_text(p.summary.mmr_change));
                        ui.end_row();
                    }
                });
            });
            let labels = s.by_playlist.iter().map(|p| (p.playlist.clone(), p.label.clone())).collect::<Vec<_>>();
            let note = format!(
                "avg {} goals, {} saves per game",
                widgets::fixed1(sum.averages.as_ref().map(|a| a.goals)),
                widgets::fixed1(sum.averages.as_ref().map(|a| a.saves))
            );
            widgets::titled(&mut cols[1], "Session trend", &note, |ui| {
                crate::chart::net_chart(ui, &s.series, 200.0, &|k| label_of(&labels, k));
            });
        });
    }

    /// One playlist as a clickable card.
    pub fn playlist_card(&mut self, ui: &mut egui::Ui, p: &PlaylistSummary, clickable: bool) {
        let response = widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.label).strong().size(15.0));
                ui.label(RichText::new(&p.short).color(MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(mmr) = p.summary.mmr {
                        ui.label(RichText::new("MMR").small().color(MUTED));
                        ui.label(RichText::new(mmr.to_string()).strong());
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}–{}", p.summary.wins, p.summary.losses)).size(20.0).strong());
                ui.label(widgets::net_text(p.summary.net).size(16.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(widgets::streak_text(&p.summary.current_streak));
                });
            });
            let last: Vec<String> = p.summary.last_results.iter().rev().take(10).rev().cloned().collect();
            widgets::chips(ui, &last);
            if let Some(net) = p.session_net {
                let mut line = format!("This session {}", signed(net));
                if let Some(mmr) = p.session_mmr {
                    line.push_str(&format!(" · MMR {}", signed(mmr)));
                }
                ui.label(RichText::new(line).small().color(MUTED));
            }
        });
        let _ = response;
        if clickable {
            let r = ui.interact(ui.min_rect(), ui.scope_id().with(("playlist-card", &p.playlist)), egui::Sense::click());
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.act(Act::Go(Page::Playlist(p.playlist.clone())));
            }
        }
    }
}

pub fn label_of(labels: &[(String, String)], key: &str) -> String {
    labels.iter().find(|(k, _)| k == key).map_or_else(|| key.to_string(), |(_, l)| l.clone())
}
