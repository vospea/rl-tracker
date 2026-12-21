//! Settings: sessions, linked PCs, in-game IDs and sign-ins. Linking another
//! sign-in and deleting the account open the website (they need a browser).

use eframe::egui::{self, RichText};
use serde_json::json;

use crate::app::{action, Act, App};
use crate::types::SettingsPage;
use crate::widgets::{self, muted, LOSS, MUTED, WIN};

impl App {
    pub fn settings_page(&mut self, ui: &mut egui::Ui, d: &SettingsPage) {
        ui.label(RichText::new("Settings").size(24.0).strong());
        muted(ui, format!("Signed in as {}", d.name));
        ui.add_space(8.0);

        // ---------------- Sessions
        widgets::titled(ui, "Sessions", "", |ui| {
            muted(
                ui,
                "A break longer than this between two matches starts a new session. You can also start one by hand on the dashboard.",
            );
            if self.gap_input.is_empty() {
                self.gap_input = d.settings.session_gap_minutes.to_string();
            }
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.gap_input).desired_width(60.0));
                ui.label("minutes");
                let parsed = self.gap_input.trim().parse::<u32>().ok();
                let valid = parsed.is_some_and(|m| (5..=1440).contains(&m));
                let changed = parsed != Some(d.settings.session_gap_minutes);
                if ui.add_enabled(valid && changed, egui::Button::new("Save")).clicked() {
                    let m = parsed.unwrap_or(30);
                    self.act(Act::Do(action("setSessionGap", json!({ "minutes": m })), format!("Sessions now split after {m} min")));
                }
                if !valid {
                    ui.label(RichText::new("Between 5 and 1440").small().color(LOSS));
                }
            });
        });
        ui.add_space(8.0);

        // ---------------- Sign-ins
        widgets::titled(ui, "Connected accounts", "", |ui| {
            muted(ui, "Signing in with Steam or Epic Games proves which in-game player is you.");
            for (provider, label) in [("steam", "Steam"), ("epic", "Epic Games")] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).strong());
                    match d.logins.iter().find(|l| l.provider_id == provider) {
                        Some(l) => {
                            ui.label(RichText::new(&l.account_id).monospace().small().color(MUTED));
                        }
                        None => muted(ui, "Not linked"),
                    }
                });
            }
            if ui.button("Link or unlink on the website").clicked() {
                self.act(Act::OpenWebsite("/settings".into()));
            }
        });
        ui.add_space(8.0);

        // ---------------- PCs
        widgets::titled(ui, "Desktop clients", "", |ui| {
            egui::Grid::new("devices").striped(true).spacing([22.0, 8.0]).show(ui, |ui| {
                for h in ["Client", "Linked", "Last seen", "Matches", ""] {
                    ui.label(RichText::new(h).small().color(MUTED));
                }
                ui.end_row();
                for dev in &d.devices {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&dev.name).strong());
                        if dev.this_pc {
                            ui.label(RichText::new("this PC").small().color(MUTED));
                        }
                    });
                    ui.label(RichText::new(widgets::ago(dev.created_at)).color(MUTED));
                    ui.label(RichText::new(dev.last_seen_at.map_or("—".into(), widgets::ago)).color(MUTED));
                    ui.label(dev.matches.to_string());
                    let text = if dev.this_pc {
                        "Unlinking this PC stops uploads from it until you link it again in the tray app. This window will stop working too."
                    } else {
                        "That PC stops uploading until it's linked again."
                    };
                    if ui.button(RichText::new("Unlink").color(LOSS)).clicked() {
                        self.act(Act::Confirm {
                            title: format!("Unlink {}?", dev.name),
                            text: text.into(),
                            button: "Unlink".into(),
                            body: action("revokeDevice", json!({ "id": dev.id })),
                            done: format!("{} unlinked", dev.name),
                            then: None,
                        });
                    }
                    ui.end_row();
                }
            });
        });
        ui.add_space(8.0);

        // ---------------- In-game IDs
        widgets::titled(ui, "In-game accounts", "", |ui| {
            muted(
                ui,
                "Your Rocket League IDs. Steam and Epic IDs are verified by signing in with that account; others are claimed by the desktop client.",
            );
            if d.player_accounts.is_empty() {
                muted(ui, "None yet. They appear after your first match.");
            }
            egui::Grid::new("player-accounts").striped(true).spacing([22.0, 8.0]).show(ui, |ui| {
                for a in &d.player_accounts {
                    ui.label(RichText::new(&a.name).strong());
                    ui.label(RichText::new(&a.platform).color(MUTED));
                    if a.verified {
                        ui.label(RichText::new("Verified").small().color(WIN));
                    } else {
                        ui.label(RichText::new("Claimed").small().color(MUTED));
                    }
                    ui.label(format!("{} matches", a.matches));
                    if ui.button("Remove").clicked() {
                        self.act(Act::Confirm {
                            title: format!("Remove {}?", a.name),
                            text: format!(
                                "{} ({}) is no longer counted as you. Its matches stay. Remove it if it was claimed by mistake.",
                                a.name, a.primary_id
                            ),
                            button: "Remove".into(),
                            body: action("removePlayerAccount", json!({ "id": a.id })),
                            done: format!("{} removed", a.name),
                            then: None,
                        });
                    }
                    ui.end_row();
                }
            });
        });
        ui.add_space(8.0);

        // ---------------- Danger
        widgets::titled(ui, "Delete account", "", |ui| {
            muted(ui, "Deleting your account removes all your matches, PCs, friends and settings. It's done on the website.");
            if ui.button(RichText::new("Delete on the website").color(LOSS)).clicked() {
                self.act(Act::OpenWebsite("/settings#delete".into()));
            }
        });
    }
}
