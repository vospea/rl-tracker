//! Friends: cards, the leaderboard, and requests (search, accept, decline).

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::app::{action, Act, App, FriendsTab, Page};
use crate::types::{FriendRequest, Friends, Overview};
use crate::widgets::{self, avatar, heading, muted, pct, primary, MUTED, WIN};

impl App {
    pub fn friends_page(&mut self, ui: &mut egui::Ui, d: &Friends) {
        ui.label(RichText::new("Friends").size(24.0).strong());
        muted(
            ui,
            if d.friends.is_empty() {
                "Add friends to compare stats and see each other's matches.".to_string()
            } else {
                format!("You and {} friend{}", d.friends.len(), if d.friends.len() == 1 { "" } else { "s" })
            },
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.friends_tab, FriendsTab::Friends, "Friends");
            let req = if d.incoming.is_empty() { "Requests".to_string() } else { format!("Requests ({})", d.incoming.len()) };
            ui.selectable_value(&mut self.friends_tab, FriendsTab::Requests, req);
        });
        ui.add_space(8.0);
        match self.friends_tab {
            FriendsTab::Friends => self.friends_tab_view(ui, d),
            FriendsTab::Requests => self.requests_tab(ui, d),
        }
    }

    fn friends_tab_view(&mut self, ui: &mut egui::Ui, d: &Friends) {
        if d.friends.is_empty() {
            widgets::card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    muted(ui, "No friends yet. Send a request to compare stats and see each other's matches.");
                    if primary(ui, "Add a friend").clicked() {
                        self.friends_tab = FriendsTab::Requests;
                    }
                });
            });
        } else {
            for row in d.friends.chunks(3) {
                ui.columns(3, |cols| {
                    for (i, o) in row.iter().enumerate() {
                        self.friend_card(&mut cols[i], o);
                    }
                });
            }
        }
        ui.add_space(12.0);
        heading(ui, "Leaderboard");
        let mut rows: Vec<&Overview> = std::iter::once(&d.me).chain(d.friends.iter()).collect();
        rows.sort_by(|a, b| b.summary.net.cmp(&a.summary.net).then(b.summary.wins.cmp(&a.summary.wins)));
        widgets::card(ui, |ui| {
            egui::Grid::new("leaderboard").striped(true).spacing([20.0, 8.0]).show(ui, |ui| {
                for h in ["#", "Player", "Net", "Record", "Win rate", "Streak", "Best", "Goals", "Saves", "Points", "MMR ±"] {
                    ui.label(RichText::new(h).small().color(MUTED));
                }
                ui.end_row();
                for (i, o) in rows.iter().enumerate() {
                    let s = &o.summary;
                    ui.label(RichText::new((i + 1).to_string()).color(MUTED));
                    let name = if o.is_me { format!("{} (you)", o.user.name) } else { o.user.name.clone() };
                    let r = ui.add(egui::Label::new(RichText::new(name).strong()).sense(egui::Sense::click()));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.act(Act::Go(Page::Profile(o.user.id.clone())));
                    }
                    ui.label(widgets::net_text(s.net));
                    ui.label(format!("{}–{}", s.wins, s.losses));
                    ui.label(pct(s.win_rate));
                    ui.label(widgets::streak_text(&s.current_streak));
                    ui.label(format!("{}W", s.best_win_streak));
                    ui.label(format!("{:.0}", s.totals.goals));
                    ui.label(format!("{:.0}", s.totals.saves));
                    ui.label(format!("{:.0}", s.totals.score));
                    ui.label(widgets::mmr_text(s.mmr_change));
                    ui.end_row();
                }
            });
        });
        ui.label(
            RichText::new("Goals, saves and points count matches where the client knew which player you were. MMR ± only counts matches with a scoreboard screenshot.")
                .small()
                .color(MUTED),
        );
    }

    fn friend_card(&mut self, ui: &mut egui::Ui, o: &Overview) {
        let s = &o.summary;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                avatar(ui, &o.user.name, 36.0, o.user.online);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(&o.user.name).strong());
                    if o.user.online {
                        ui.label(RichText::new("Playing now").small().color(WIN));
                    } else {
                        let last = o.last_played.map_or("No matches yet".to_string(), |t| format!("Last played {}", widgets::ago(t)));
                        ui.label(RichText::new(last).small().color(MUTED));
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}–{}", s.wins, s.losses)).size(18.0).strong());
                ui.label(widgets::net_text(s.net));
                ui.label(widgets::streak_text(&s.current_streak));
            });
            let last: Vec<String> = s.last_results.iter().rev().take(5).rev().cloned().collect();
            widgets::chips(ui, &last);
            if ui.link("View profile").clicked() {
                self.act(Act::Go(Page::Profile(o.user.id.clone())));
            }
        });
    }

    fn requests_tab(&mut self, ui: &mut egui::Ui, d: &Friends) {
        widgets::titled(ui, "Add a friend", "", |ui| {
            muted(ui, "Search by name to send a request. Once they accept, you both see each other's stats and matches.");
            let r = ui.add(egui::TextEdit::singleline(&mut self.search_text).hint_text("Name (at least 2 letters)").desired_width(320.0));
            if r.changed() {
                let q = self.search_text.clone();
                self.act(Act::Search(q));
            }
            let search = self.search.clone();
            let s = search.lock().unwrap();
            if s.loading {
                ui.spinner();
            }
            if let Some(found) = &s.data {
                if found.people.is_empty() && self.search_text.trim().chars().count() >= 2 {
                    muted(ui, "Nobody found with that name.");
                }
                for p in &found.people {
                    ui.horizontal(|ui| {
                        avatar(ui, &p.name, 26.0, p.online);
                        ui.label(&p.name);
                        match p.status.as_str() {
                            "friends" => muted(ui, "Friends"),
                            "sent" => muted(ui, "Request sent"),
                            "received" => {
                                if primary(ui, "Accept").clicked() {
                                    self.act(Act::Do(action("sendFriendRequest", json!({ "id": p.id })), "You're now friends".into()));
                                    self.act(Act::Search(self.search_text.clone()));
                                }
                            }
                            _ => {
                                if primary(ui, "Add friend").clicked() {
                                    self.act(Act::Do(action("sendFriendRequest", json!({ "id": p.id })), format!("Request sent to {}", p.name)));
                                    self.act(Act::Search(self.search_text.clone()));
                                }
                            }
                        }
                    });
                }
            }
        });
        ui.add_space(8.0);
        widgets::titled(ui, "Received", "", |ui| {
            if d.incoming.is_empty() {
                muted(ui, "No requests waiting on you.");
            }
            for r in &d.incoming {
                self.request_row(ui, r, true);
            }
        });
        ui.add_space(8.0);
        widgets::titled(ui, "Sent", "", |ui| {
            if d.outgoing.is_empty() {
                muted(ui, "No requests waiting on others.");
            }
            for r in &d.outgoing {
                self.request_row(ui, r, false);
            }
        });
    }

    fn request_row(&mut self, ui: &mut egui::Ui, r: &FriendRequest, incoming: bool) {
        ui.horizontal(|ui| {
            avatar(ui, &r.user.name, 28.0, r.user.online);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(&r.user.name).strong());
                let note = if incoming {
                    format!("Sent you a request {}", widgets::ago(r.created_at))
                } else {
                    format!("Waiting for them to accept · {}", widgets::ago(r.created_at))
                };
                ui.label(RichText::new(note).small().color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if incoming {
                    if ui.button("Decline").clicked() {
                        self.act(Act::Do(action("dismissFriendRequest", json!({ "id": r.id })), "Request declined".into()));
                    }
                    if primary(ui, "Accept").clicked() {
                        self.act(Act::Do(action("acceptFriendRequest", json!({ "id": r.id })), format!("You and {} are now friends", r.user.name)));
                    }
                } else if ui.button("Cancel").clicked() {
                    self.act(Act::Do(action("dismissFriendRequest", json!({ "id": r.id })), "Request cancelled".into()));
                }
            });
        });
    }
}
