//! Net wins after each game: a line with a dot per game (green win, red loss)
//! and a dashed zero line. Hover a dot for the game.

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Stroke};

use crate::types::Point;
use crate::widgets::{signed, ACCENT, BORDER, LOSS, MUTED, WIN};

pub fn net_chart(ui: &mut egui::Ui, points: &[Point], height: f32, labels: &dyn Fn(&str) -> String) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    let painter = ui.painter_at(rect);
    if points.is_empty() {
        painter.text(rect.center(), Align2::CENTER_CENTER, "No games yet", FontId::proportional(13.0), MUTED);
        return;
    }

    // Room for the axis labels on the left.
    let plot = egui::Rect::from_min_max(rect.min + egui::vec2(34.0, 8.0), rect.max - egui::vec2(8.0, 8.0));
    let lo = points.iter().map(|p| p.net).min().unwrap_or(0).min(0);
    let hi = points.iter().map(|p| p.net).max().unwrap_or(0).max(0);
    let span = (hi - lo).max(1) as f32;
    let n = points.len();
    let x = |i: usize| {
        if n == 1 { plot.center().x } else { plot.left() + plot.width() * i as f32 / (n - 1) as f32 }
    };
    let y = |v: i32| plot.bottom() - plot.height() * (v - lo) as f32 / span;

    // Axis: top, zero and bottom values.
    let label = |v: i32| {
        painter.text(Pos2::new(plot.left() - 8.0, y(v)), Align2::RIGHT_CENTER, signed(v), FontId::proportional(11.0), MUTED);
    };
    label(hi);
    if lo != 0 && hi != 0 {
        label(0);
    }
    if lo != hi {
        label(lo);
    }
    let zero = y(0);
    painter.add(egui::Shape::dashed_line(
        &[Pos2::new(plot.left(), zero), Pos2::new(plot.right(), zero)],
        Stroke::new(1.0, BORDER),
        5.0,
        4.0,
    ));

    let pts: Vec<Pos2> = points.iter().enumerate().map(|(i, p)| Pos2::new(x(i), y(p.net))).collect();
    painter.add(egui::Shape::line(pts.clone(), Stroke::new(2.0, ACCENT)));
    let radius = if n > 60 { 2.0 } else { 3.5 };
    for (p, pos) in points.iter().zip(&pts) {
        painter.circle_filled(*pos, radius, if p.won { WIN } else { LOSS });
    }

    // Tooltip for the nearest game.
    if let Some(hover) = response.hover_pos() {
        let (i, pos) = pts
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.x - hover.x).abs().total_cmp(&(b.1.x - hover.x).abs()))
            .expect("points");
        painter.circle_stroke(*pos, radius + 3.0, Stroke::new(1.5, Color32::WHITE));
        let p = &points[i];
        response.on_hover_ui_at_pointer(|ui| {
            ui.label(format!("Game {} · {}", p.game, if p.won { "Win" } else { "Loss" }));
            ui.label(format!("Net {}", signed(p.net)));
            ui.label(labels(&p.playlist));
        });
    }
}
