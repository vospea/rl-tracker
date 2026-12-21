//! All matches, with fixing and deleting.

use eframe::egui::{self, RichText};

use super::TableOpts;
use crate::app::App;
use crate::types::Matches;
use crate::widgets::MUTED;

impl App {
    pub fn matches_page(&mut self, ui: &mut egui::Ui, d: &Matches) {
        ui.label(RichText::new("Matches").size(24.0).strong());
        ui.label(
            RichText::new("Fix a wrongly detected playlist or queue with Edit at the end of each row. Showing the latest 300.")
                .color(MUTED),
        );
        ui.add_space(8.0);
        self.match_table(ui, &d.matches, &d.meta, TableOpts { show_playlist: true, editable: true, id: "all-matches" });
    }
}
