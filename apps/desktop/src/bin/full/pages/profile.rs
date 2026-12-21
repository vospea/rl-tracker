//! A friend's (or your own) profile: headline numbers, session, playlists,
//! career and recent matches.

use eframe::egui::{self, RichText};
use serde_json::json;

use super::{label_of, TableOpts};
use crate::app::{action, Act, App, Page};
use crate::types::Profile;
use crate::widgets::{self, avatar, fixed1, heading, muted, pct, signed, tone, MUTED, WIN};

impl App {
    pub fn profile_page(&mut self, ui: &mut egui::Ui, d: &Profile) {
        let s = &d.summary;
        ui.horizontal(|ui| {
            avatar(ui, &d.person.name, 56.0, d.person.online);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&d.person.name).size(24.0).strong());
                    if d.is_me {
                        ui.label(RichText::new("You").color(MUTED));
                    }
                });
                let mut line = if d.person.online {
                    "Playing now".to_string()
                } else {
                    d.last_played.map_or("No matches yet".into(), |t| format!("Last played {}", widgets::ago(t)))
                };
                if let Some(since) = d.friends_since {
                    line.push_str(&format!(" · Friends since {}", widgets::date(since)));
                }
                ui.label(RichText::new(line).color(if d.person.online { WIN } else { MUTED }));
            });
            if !d.is_me {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Remove friend").clicked() {
                        self.act(Act::Confirm {
                            title: format!("Remove {} as a friend?", d.person.name),
                            text: "You stop seeing each other's stats and matches. You can send a new request later.".into(),
                            button: "Remove".into(),
                            body: action("removeFriend", json!({ "id": d.person.id })),
                            done: format!("Removed {}", d.person.name),
                            then: Some(Page::Friends),
                        });
                    }
                });
            }
        });
        ui.add_space(10.0);

        // ---------------- Headline numbers
        let fourth = match &d.together {
            Some(t) => (
                "With you",
                RichText::new(if t.games > 0 { format!("{} games", t.games) } else { "—".into() }),
                if t.teammates > 0 {
                    format!("{}–{} as teammates", t.wins_together, t.teammates - t.wins_together)
                } else {
                    "No shared matches yet".into()
                },
            ),
            None => ("Net", widgets::net_text(s.net), "Wins minus losses".to_string()),
        };
        widgets::tile_grid(
            ui,
            4,
            vec![
                (
                    "Record",
                    RichText::new(if s.games > 0 { format!("{}–{}", s.wins, s.losses) } else { "—".into() }),
                    format!("{} games · {} won", s.games, pct(s.win_rate)),
                ),
                ("Streak", widgets::streak_text(&s.current_streak), format!("Best {}W · worst {}L", s.best_win_streak, s.worst_loss_streak)),
                (
                    "MMR",
                    RichText::new(s.mmr.map_or("—".into(), |m| m.to_string())),
                    s.mmr_change.map_or("No scoreboard read yet".into(), |c| format!("{} overall", signed(c))),
                ),
                fourth,
            ],
        );
        ui.add_space(8.0);

        // ---------------- Session + side column
        ui.columns(2, |cols| {
            match &d.session {
                Some(sess) if !sess.series.is_empty() => {
                    let note = format!(
                        "{} {} · {}",
                        if sess.active { "Started" } else { "Ended" },
                        widgets::ago(if sess.active { sess.start } else { sess.end }),
                        widgets::duration(sess.start, sess.end)
                    );
                    let labels = sess.by_playlist.iter().map(|p| (p.playlist.clone(), p.label.clone())).collect::<Vec<_>>();
                    widgets::titled(&mut cols[0], if sess.active { "Current session" } else { "Last session" }, &note, |ui| {
                        let ss = &sess.summary;
                        ui.horizontal(|ui| {
                            for (label, value) in [
                                ("Net", widgets::net_text(ss.net)),
                                ("Record", RichText::new(format!("{}–{}", ss.wins, ss.losses)).strong()),
                                ("Streak", widgets::streak_text(&ss.current_streak)),
                                ("MMR", widgets::mmr_text(ss.mmr_change)),
                                ("Goals · saves", RichText::new(format!("{:.0} · {:.0}", ss.totals.goals, ss.totals.saves)).strong()),
                            ] {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.label(RichText::new(label).small().color(MUTED));
                                    ui.label(value.size(17.0));
                                });
                                ui.add_space(14.0);
                            }
                        });
                        ui.add_space(6.0);
                        crate::chart::net_chart(ui, &sess.series, 220.0, &|k| label_of(&labels, k));
                    });
                }
                _ => {
                    widgets::card(&mut cols[0], |ui| {
                        muted(ui, "No session to show yet.");
                    });
                }
            }

            let side = &mut cols[1];
            widgets::titled(side, "Playlists", "", |ui| {
                if d.playlists.is_empty() {
                    muted(ui, "No matches here yet.");
                }
                for p in &d.playlists {
                    ui.horizontal(|ui| {
                        let r = ui.add(egui::Label::new(RichText::new(&p.label).strong()).sense(egui::Sense::click()));
                        if d.is_me && r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            self.act(Act::Go(Page::Playlist(p.playlist.clone())));
                        }
                        ui.label(RichText::new(format!("{} · {}–{}", p.short, p.summary.wins, p.summary.losses)).color(MUTED));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(mmr) = p.summary.mmr {
                                ui.label(RichText::new("MMR").small().color(MUTED));
                                ui.label(RichText::new(mmr.to_string()).strong());
                            }
                        });
                    });
                }
            });
            side.add_space(8.0);
            widgets::titled(side, "Career", "", |ui| {
                egui::Grid::new("career").spacing([24.0, 6.0]).show(ui, |ui| {
                    let avg = s.averages.clone();
                    let rows: [(&str, f64, Option<f64>); 5] = [
                        ("Goals", s.totals.goals, avg.as_ref().map(|a| a.goals)),
                        ("Assists", s.totals.assists, avg.as_ref().map(|a| a.assists)),
                        ("Saves", s.totals.saves, avg.as_ref().map(|a| a.saves)),
                        ("Shots", s.totals.shots, avg.as_ref().map(|a| a.shots)),
                        ("Demos", s.totals.demos, avg.as_ref().map(|a| a.demos)),
                    ];
                    for (label, total, per) in rows {
                        ui.label(RichText::new(label).color(MUTED));
                        ui.label(RichText::new(format!("{} / game", fixed1(per))).small().color(MUTED));
                        ui.label(RichText::new(format!("{total:.0}")).strong());
                        ui.end_row();
                    }
                    ui.label(RichText::new("Points").color(MUTED));
                    ui.label(RichText::new(avg.as_ref().map_or("—".into(), |a| format!("{:.0} / game", a.score))).small().color(MUTED));
                    ui.label(RichText::new(format!("{:.0}", s.totals.score)).strong());
                    ui.end_row();
                    ui.label(RichText::new("Shot accuracy").color(MUTED));
                    ui.label("");
                    ui.label(RichText::new(pct(s.shooting_pct)).strong());
                    ui.end_row();
                });
                if let Some(c) = s.mmr_change {
                    ui.label(RichText::new(format!("MMR {} over the tracked games", signed(c))).small().color(tone(c)));
                }
            });
        });
        ui.add_space(12.0);
        heading(ui, "Recent matches");
        // A friend's matches aren't yours to edit.
        self.match_table(ui, &d.recent, &d.meta, TableOpts { show_playlist: true, editable: false, id: "profile-matches" });
    }
}
