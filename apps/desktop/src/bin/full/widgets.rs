//! Look and small building blocks shared by the pages.

use chrono::{Local, Utc};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, RichText, Stroke};

use crate::types::{MatchRow, Meta, Streak, Time};

pub const ACCENT: Color32 = Color32::from_rgb(0x39, 0xc5, 0xbb);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(0x1f, 0x9a, 0x92);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x0b);
pub const WIN: Color32 = Color32::from_rgb(0x0a, 0xac, 0x23);
pub const LOSS: Color32 = Color32::from_rgb(0xdc, 0x3c, 0x3d);
pub const AMBER: Color32 = Color32::from_rgb(0xf0, 0xa0, 0x20);
pub const BG: Color32 = Color32::from_rgb(0x0f, 0x0f, 0x11);
pub const CARD: Color32 = Color32::from_rgb(0x17, 0x17, 0x1a);
pub const BORDER: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2f);
pub const MUTED: Color32 = Color32::from_rgb(0x8f, 0x8f, 0x99);
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xec);

pub fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::from_rgb(0x0b, 0x0b, 0x0d);
    v.faint_bg_color = Color32::from_rgb(0x14, 0x14, 0x17);
    v.selection.bg_fill = ACCENT_DEEP;
    v.selection.stroke.color = Color32::WHITE;
    v.hyperlink_color = ACCENT;
    v.override_text_color = Some(TEXT);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    ctx.set_visuals(v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
    });
}

// ---------------------------------------------------------------- text

pub fn signed(n: i32) -> String {
    match n {
        0 => "0".into(),
        n if n > 0 => format!("+{n}"),
        n => format!("−{}", n.unsigned_abs()),
    }
}

pub fn tone(n: i32) -> Color32 {
    match n {
        0 => TEXT,
        n if n > 0 => WIN,
        _ => LOSS,
    }
}

pub fn pct(v: Option<f64>) -> String {
    v.map_or("—".into(), |v| format!("{:.0}%", v * 100.0))
}

pub fn fixed1(v: Option<f64>) -> String {
    v.map_or("—".into(), |v| format!("{v:.1}"))
}

/// "just now", "4 min ago", "2 h ago", "3 days ago" (like the website).
pub fn ago(t: Time) -> String {
    let sec = (Utc::now() - t).num_seconds().max(0);
    if sec < 60 {
        return "just now".into();
    }
    let min = (sec as f64 / 60.0).round() as i64;
    if min < 60 {
        return format!("{min} min ago");
    }
    let h = (min as f64 / 60.0).round() as i64;
    if h < 24 {
        return format!("{h} h ago");
    }
    let d = (h as f64 / 24.0).round() as i64;
    format!("{d} day{} ago", if d == 1 { "" } else { "s" })
}

pub fn duration(from: Time, to: Time) -> String {
    let min = (to - from).num_minutes().max(0);
    if min < 60 { format!("{min} min") } else { format!("{} h {} min", min / 60, min % 60) }
}

/// "Sat 14 Dec 20:31" in local time.
pub fn local(t: Time) -> String {
    t.with_timezone(&Local).format("%a %e %b %H:%M").to_string()
}

pub fn date(t: Time) -> String {
    t.with_timezone(&Local).format("%e %b %Y").to_string().trim().to_string()
}

pub fn queue_label(meta: &Meta, key: &str) -> String {
    meta.queues.iter().find(|q| q.key == key).map_or_else(|| key.to_string(), |q| q.label.clone())
}

// ---------------------------------------------------------------- blocks

pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    const PAD: i8 = 14;
    // The frame adds its margin and border around the content: leave room for them.
    let inner = (ui.available_width() - 2.0 * (PAD as f32 + 1.0)).max(0.0);
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(PAD))
        .show(ui, |ui| {
            ui.set_width(inner);
            add(ui)
        })
        .inner
}

/// A titled card, with an optional note on the right of the title.
pub fn titled<R>(ui: &mut egui::Ui, title: &str, note: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(title).strong().size(15.0));
            if !note.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(note).color(MUTED).small());
                });
            }
        });
        ui.add_space(6.0);
        add(ui)
    })
}

/// A page title.
pub fn heading_large(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(24.0).strong());
}

pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(17.0).strong());
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(MUTED));
}

/// A number with a label above and a hint below.
pub fn tile(ui: &mut egui::Ui, label: &str, value: RichText, hint: &str) {
    card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(label).small().color(MUTED));
        ui.label(value.size(24.0).strong());
        ui.label(RichText::new(hint).small().color(MUTED));
    });
}

/// Lays `n` equal columns of tiles in rows of `per_row`.
pub fn tile_grid(ui: &mut egui::Ui, per_row: usize, tiles: Vec<(&str, RichText, String)>) {
    for row in tiles.chunks(per_row) {
        ui.columns(per_row, |cols| {
            for (i, (label, value, hint)) in row.iter().enumerate() {
                tile(&mut cols[i], label, value.clone(), hint);
            }
        });
    }
}

pub fn net_text(net: i32) -> RichText {
    RichText::new(signed(net)).color(tone(net)).strong()
}

pub fn streak_text(s: &Option<Streak>) -> RichText {
    match s {
        Some(s) => RichText::new(format!("{}{}", if s.is_win() { "W" } else { "L" }, s.count))
            .color(if s.is_win() { WIN } else { LOSS })
            .strong(),
        None => RichText::new("—").color(MUTED),
    }
}

pub fn mmr_text(change: Option<i32>) -> RichText {
    match change {
        Some(c) => RichText::new(signed(c)).color(tone(c)),
        None => RichText::new("—").color(MUTED),
    }
}

/// Small W/L squares, oldest first.
pub fn chips(ui: &mut egui::Ui, results: &[String]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        for r in results {
            let win = r == "W";
            let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            let color = if win { WIN } else { LOSS };
            ui.painter().rect_filled(rect, CornerRadius::same(3), color.gamma_multiply(0.25));
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, r, egui::FontId::proportional(10.0), color);
        }
    });
}

/// A round initial, green-ringed when the person is playing now.
pub fn avatar(ui: &mut egui::Ui, name: &str, size: f32, online: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    p.circle_filled(rect.center(), size / 2.0, Color32::from_rgb(0x26, 0x26, 0x2c));
    let letter: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    p.text(rect.center(), egui::Align2::CENTER_CENTER, letter, egui::FontId::proportional(size * 0.45), TEXT);
    if online {
        p.circle_stroke(rect.center(), size / 2.0, Stroke::new(2.0, WIN));
    }
}

/// The W/L/Left badge for a match.
pub fn result_badge(ui: &mut egui::Ui, m: &MatchRow) {
    let (text, color) = match (m.won, m.abandoned) {
        (_, true) => ("Left", AMBER),
        (Some(true), _) => ("W", WIN),
        (Some(false), _) => ("L", LOSS),
        (None, _) => ("–", MUTED),
    };
    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).strong().color(color));
        });
}

pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).strong().color(ON_ACCENT)).fill(ACCENT))
}

/// Toggle-button row (e.g. the queue filter); returns the new value when clicked.
pub fn segmented(ui: &mut egui::Ui, options: &[(&str, &str)], current: &str) -> Option<String> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (key, label) in options {
            let on = *key == current;
            let text = if on { RichText::new(*label).color(ON_ACCENT).strong() } else { RichText::new(*label) };
            let b = egui::Button::new(text).fill(if on { ACCENT } else { CARD });
            if ui.add(b).clicked() && !on {
                picked = Some(key.to_string());
            }
        }
    });
    picked
}
