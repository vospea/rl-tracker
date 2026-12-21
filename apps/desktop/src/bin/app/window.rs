//! The window (egui) and the tray icon. Left-click the tray icon to show the
//! window; closing it only hides it. The tray menu has Open and Quit; the
//! window's menu (top right) has the dashboard, settings and updates.
//!
//! In the full client (`rl-tracker-full`) the window is the dashboard instead
//! (see [`Full`]); this app's own controls are one of its pages.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};

use anyhow::Result;
use eframe::egui::{self, Color32, CornerRadius, IconData, Margin, RichText, ViewportBuilder, ViewportCommand};
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use tokio::sync::mpsc;
use tracing::{info, warn};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use chrono::{DateTime, Utc};
use rl_tracker::api::LastMatch;
use rl_tracker::config::{self, Config};
use rl_tracker::icon::{self, Badge};

use crate::placement::{self, Placement};
use crate::platform::{self, WINDOW_TITLE};
use crate::update;
use crate::worker::{self, Cmd, Poke, Shared, State, StatsApi, UpdateStatus};

/// The brand teal, as on the website.
const ACCENT: Color32 = Color32::from_rgb(0x39, 0xc5, 0xbb);
/// Darker teal behind selected items, so white text on it stays readable.
const ACCENT_DEEP: Color32 = Color32::from_rgb(0x1f, 0x9a, 0x92);
/// Text on an ACCENT fill.
const ON_ACCENT: Color32 = Color32::from_rgb(0x0a, 0x0a, 0x0b);
const GREEN: Color32 = Color32::from_rgb(0x0a, 0xac, 0x23);
const AMBER: Color32 = Color32::from_rgb(0xf0, 0xa0, 0x20);
const RED: Color32 = Color32::from_rgb(0xdc, 0x3c, 0x3d);
const LOCAL_SERVER: &str = "http://localhost:3000";
const WIDTH: f32 = 380.0;
const SCREENSHOT_KEYS: [&str; 8] = ["off", "F5", "F6", "F7", "F8", "F9", "F10", "F11"];
const HOLD_CHOICES: [u64; 7] = [0, 15, 30, 45, 60, 90, 120];

/// The full client's window: the website's pages, with this app's own
/// controls (linking, game status, settings) on one of them.
pub trait Full {
    /// Draws the whole window. `status` is the tracking status (colour and
    /// words); `client` draws this app's controls where the page wants them.
    fn ui(&mut self, ui: &mut egui::Ui, status: (Color32, &str), client: &mut dyn FnMut(&mut egui::Ui));
    /// This PC was linked or unlinked, or the server changed.
    fn relink(&mut self, server: &str, token: Option<String>);
}

/// Makes the full client's window: (context, server, token).
pub type MakeFull = fn(&eframe::CreationContext<'_>, &str, Option<String>) -> Box<dyn Full>;

pub fn run(dir: PathBuf, visible: bool, saved: Option<Placement>, full: Option<MakeFull>) -> eframe::Result {
    let size = 64;
    let icon = IconData { rgba: icon::rgba(size, Badge::None), width: size, height: size };
    let viewport = ViewportBuilder::default().with_title(WINDOW_TITLE).with_visible(visible).with_icon(Arc::new(icon));
    let mut viewport = if full.is_some() {
        viewport.with_inner_size([1240.0, 820.0]).with_min_inner_size([860.0, 560.0])
    } else {
        viewport.with_inner_size([WIDTH, 460.0]).with_resizable(false).with_maximize_button(false)
    };
    if let Some(p) = saved {
        viewport = viewport.with_position([p.x, p.y]);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, dir, full)?) as Box<dyn eframe::App>)),
    )
}

/// Set by the tray handlers (which run outside egui), read in `logic`.
#[derive(Default)]
struct Signals {
    show: AtomicBool,
    quit: AtomicBool,
}

struct App {
    state: Shared,
    cmds: mpsc::UnboundedSender<Cmd>,
    signals: Arc<Signals>,
    tray: TrayIcon,
    tray_shown: Option<(Badge, String)>,
    server_input: String,
    server_seen: String,
    server_error: Option<String>,
    autostart: bool,
    hotkeys: Option<GlobalHotKeyManager>,
    hotkey: Option<HotKey>,
    /// Id of the registered screenshot key, read by the hotkey handler (0 = none).
    hotkey_id: Arc<AtomicU32>,
    hotkey_error: Option<String>,
    show_settings: bool,
    /// Started by an update: say so until dismissed.
    just_updated: bool,
    /// Data folder, for remembering where the window was.
    dir: PathBuf,
    /// The window frame's last known top-left corner.
    last_pos: Option<egui::Pos2>,
    /// The full client's window (None in the small app, and while it draws).
    full: Option<Box<dyn Full>>,
    is_full: bool,
    /// The server and whether linked, as last given to `full`.
    link_seen: (String, bool),
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, dir: PathBuf, make_full: Option<MakeFull>) -> Result<Self> {
        let ctx = cc.egui_ctx.clone();
        style(&ctx);
        let cfg = Config::load(&dir).unwrap_or_default();
        let link_seen = (cfg.server().to_string(), cfg.token.is_some());
        let full = make_full.map(|make| make(cc, cfg.server(), cfg.token.clone()));

        let data_dir = dir.clone();
        // Background work on its own thread; it repaints the window when something changes.
        let state: Shared = Arc::new(Mutex::new(State::default()));
        let (cmds, cmd_rx) = mpsc::unbounded_channel();
        let screenshot_key = cfg.screenshot_key().to_string();
        {
            let state = state.clone();
            let repaint = ctx.clone();
            let poke: Poke = Arc::new(move || repaint.request_repaint());
            std::thread::Builder::new().name("worker".into()).spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio runtime");
                rt.block_on(worker::run(dir, state, cmd_rx, poke));
            })?;
        }

        // Tray: left-click opens the window, right-click shows Open / Quit.
        let signals = Arc::new(Signals::default());
        let open = MenuItem::new("Open RL Tracker", true, None);
        let quit = MenuItem::new("Quit", true, None);
        let menu = Menu::new();
        menu.append_items(&[&open, &PredefinedMenuItem::separator(), &quit])?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(WINDOW_TITLE)
            .with_icon(tray_image(Badge::None)?)
            .build()?;
        {
            let (signals, ctx) = (signals.clone(), ctx.clone());
            TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
                let open = matches!(
                    e,
                    TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. }
                        | TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }
                );
                if open {
                    signals.show.store(true, Ordering::SeqCst);
                    ctx.request_repaint();
                }
            }));
        }
        {
            let (signals, ctx) = (signals.clone(), ctx.clone());
            let (open_id, quit_id): (MenuId, MenuId) = (open.id().clone(), quit.id().clone());
            MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
                if e.id == open_id {
                    signals.show.store(true, Ordering::SeqCst);
                } else if e.id == quit_id {
                    signals.quit.store(true, Ordering::SeqCst);
                }
                ctx.request_repaint();
            })));
        }

        // The screenshot key works while the game has focus (it's a system-wide hotkey).
        let hotkey_id = Arc::new(AtomicU32::new(0));
        {
            let (cmds, ctx, current) = (cmds.clone(), ctx.clone(), hotkey_id.clone());
            GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
                if e.state == HotKeyState::Pressed && e.id == current.load(Ordering::SeqCst) {
                    let _ = cmds.send(Cmd::Screenshot);
                    ctx.request_repaint();
                }
            }));
        }
        let hotkeys = GlobalHotKeyManager::new().map_err(|e| warn!("hotkeys unavailable: {e}")).ok();

        let mut app = Self {
            state,
            cmds,
            signals,
            tray,
            tray_shown: None,
            server_input: String::new(),
            server_seen: String::new(),
            server_error: None,
            autostart: platform::autostart_enabled(),
            hotkeys,
            hotkey: None,
            hotkey_id,
            hotkey_error: None,
            show_settings: false,
            just_updated: std::env::args().any(|a| a == update::UPDATED_FLAG),
            dir: data_dir,
            last_pos: None,
            is_full: full.is_some(),
            full,
            link_seen,
        };
        app.register_hotkey(&screenshot_key);
        // The error is shown in the settings.
        app.show_settings = app.hotkey_error.is_some();
        Ok(app)
    }

    /// Swaps the screenshot hotkey ("off" for none).
    fn register_hotkey(&mut self, key: &str) {
        let Some(manager) = &self.hotkeys else { return };
        if let Some(old) = self.hotkey.take() {
            let _ = manager.unregister(old);
        }
        self.hotkey_id.store(0, Ordering::SeqCst);
        self.hotkey_error = None;
        if key.eq_ignore_ascii_case("off") || key.is_empty() {
            return;
        }
        match key.parse::<HotKey>() {
            Ok(hotkey) => match manager.register(hotkey) {
                Ok(()) => {
                    self.hotkey_id.store(hotkey.id(), Ordering::SeqCst);
                    self.hotkey = Some(hotkey);
                }
                Err(e) => self.hotkey_error = Some(format!("{key} is taken by another app ({e})")),
            },
            Err(e) => self.hotkey_error = Some(format!("can't use {key}: {e}")),
        }
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.cmds.send(cmd);
    }

    /// Icon dot and tooltip, updated only when they change.
    fn update_tray(&mut self, s: &State) {
        let badge = badge(s);
        let mut tip = format!("RL Tracker\n{}\n{}", account_line(s), if s.game { "In game" } else { "Waiting for Rocket League" });
        if s.queued > 0 {
            tip.push_str(&format!("\n{} waiting to upload", s.queued));
        }
        let tip: String = tip.chars().take(120).collect();
        if self.tray_shown.as_ref() == Some(&(badge, tip.clone())) {
            return;
        }
        if let Ok(img) = tray_image(badge) {
            let _ = self.tray.set_icon(Some(img));
        }
        let _ = self.tray.set_tooltip(Some(&tip));
        self.tray_shown = Some((badge, tip));
    }
}

impl App {
    /// Saves where the window is, so the next start (or the updated version) opens there.
    fn remember_placement(&self, visible: bool) {
        if let Some(pos) = self.last_pos {
            placement::save(&self.dir, Placement { x: pos.x, y: pos.y, visible });
        }
    }
}

impl eframe::App for App {
    /// Runs even while the window is hidden (when something calls request_repaint).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(r) = ctx.input(|i| i.viewport().outer_rect) {
            self.last_pos = Some(r.min);
        }
        if self.state.lock().unwrap().restart {
            self.signals.quit.store(true, Ordering::SeqCst);
        }
        let quitting = self.signals.quit.load(Ordering::SeqCst);
        if quitting {
            info!("quitting");
            self.remember_placement(platform::own_window_visible().unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            // The window's X hides it; the app keeps tracking in the tray.
            self.remember_placement(false);
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        if self.signals.show.swap(false, Ordering::SeqCst) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        let s = self.state.lock().unwrap().clone();
        self.update_tray(&s);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let s = self.state.lock().unwrap().clone();
        if s.server != self.server_seen {
            self.server_seen = s.server.clone();
            self.server_input = s.server.clone();
        }

        if self.is_full {
            self.full_ui(ui, &s);
            return;
        }
        ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
        let content = egui::Frame::central_panel(ui.style()).inner_margin(Margin::same(14)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            self.top_bar(ui, &s);
            self.update_banner(ui, &s);
            self.account_card(ui, &s);
            if s.linked && !s.unauthorized && s.linking.is_none() {
                session_card(ui, &s);
            }
            self.game_card(ui, &s);
            if self.show_settings {
                self.settings_card(ui, &s);
            }
        });

        // Fit the window to its content (it changes, e.g. while a link code shows).
        let want = content.response.rect.height().ceil();
        let have = ui.ctx().input(|i| i.viewport().inner_rect.map(|r| r.height()));
        if have.is_some_and(|h| (h - want).abs() > 1.0) {
            ui.ctx().send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(WIDTH, want)));
        }
    }
}

// ---------------------------------------------------------------- sections

impl App {
    /// The full client: the dashboard draws the window, with this app's
    /// controls on its "This PC" page.
    fn full_ui(&mut self, ui: &mut egui::Ui, s: &State) {
        let Some(mut full) = self.full.take() else { return };
        let link = (s.server.clone(), s.linked);
        if !link.0.is_empty() && link != self.link_seen {
            self.link_seen = link;
            let token = Config::load(&self.dir).ok().and_then(|c| c.token);
            full.relink(&s.server, if s.linked { token } else { None });
        }
        full.ui(ui, status(s), &mut |ui| self.client_panel(ui, s));
        self.full = Some(full);
    }

    /// This app's controls, for the full client's "This PC" page.
    fn client_panel(&mut self, ui: &mut egui::Ui, s: &State) {
        ui.set_max_width(ui.available_width().min(460.0));
        ui.spacing_mut().item_spacing.y = 8.0;
        self.update_banner(ui, s);
        self.account_card(ui, s);
        self.game_card(ui, s);
        self.settings_card(ui, s);
        card(ui, "APP", |ui| {
            let busy = matches!(s.update, UpdateStatus::Checking | UpdateStatus::Installing(_));
            ui.horizontal(|ui| {
                if ui.button("Open data folder").clicked() {
                    let _ = open::that_detached(config::data_dir());
                }
                if s.update != UpdateStatus::Off
                    && ui.add_enabled(!busy, egui::Button::new("Check for updates")).clicked()
                {
                    self.send(Cmd::CheckForUpdates);
                }
            });
            ui.label(RichText::new(version_note(&s.update)).weak().small());
            if ui.button("Quit RL Tracker").on_hover_text("Stop tracking and remove the tray icon").clicked() {
                self.signals.quit.store(true, Ordering::SeqCst);
                ui.ctx().request_repaint();
            }
        });
    }

    /// Status on the left, the menu on the right.
    fn top_bar(&mut self, ui: &mut egui::Ui, s: &State) {
        ui.horizontal(|ui| {
            let (color, text) = status(s);
            dot(ui, color);
            ui.label(RichText::new(text).color(color).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let button = menu_icon(ui);
                egui::Popup::menu(&button).align(egui::RectAlign::BOTTOM_END).show(|ui| {
                    ui.set_min_width(180.0);
                    self.menu(ui, s);
                });
            });
        });
    }

    fn menu(&mut self, ui: &mut egui::Ui, s: &State) {
        if ui.button("Open dashboard").clicked() {
            let _ = open::that_detached(&s.server);
        }
        if ui.button("Open data folder").clicked() {
            let _ = open::that_detached(config::data_dir());
        }
        let label = if self.show_settings { "Hide settings" } else { "Settings" };
        if ui.button(label).clicked() {
            self.show_settings = !self.show_settings;
        }
        ui.separator();
        let busy = matches!(s.update, UpdateStatus::Checking | UpdateStatus::Installing(_));
        if s.update != UpdateStatus::Off
            && ui.add_enabled(!busy, egui::Button::new("Check for updates")).clicked()
        {
            self.send(Cmd::CheckForUpdates);
        }
        ui.label(RichText::new(version_note(&s.update)).weak().small());
        ui.separator();
        if ui.button("Quit RL Tracker").on_hover_text("Stop tracking and remove the tray icon").clicked() {
            self.signals.quit.store(true, Ordering::SeqCst);
            ui.ctx().request_repaint();
        }
    }

    /// Shown while there is something to do or see about an update.
    fn update_banner(&mut self, ui: &mut egui::Ui, s: &State) {
        if self.just_updated && !matches!(s.update, UpdateStatus::Available(_) | UpdateStatus::Installing(_)) {
            egui::Frame::group(ui.style())
                .inner_margin(Margin::same(12))
                .corner_radius(CornerRadius::same(8))
                .stroke(egui::Stroke::new(1.0, GREEN))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Updated to version {}", update::VERSION)).color(GREEN).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("OK").clicked() {
                                self.just_updated = false;
                            }
                        });
                    });
                });
        }
        let (text, color, button) = match &s.update {
            UpdateStatus::Available(v) => (format!("Version {v} is available"), ACCENT, Some("Update and restart")),
            UpdateStatus::Installing(v) => (format!("Updating to {v}…"), ACCENT, None),
            UpdateStatus::Failed(msg) => (msg.clone(), AMBER, None),
            _ => return,
        };
        egui::Frame::group(ui.style())
            .inner_margin(Margin::same(12))
            .corner_radius(CornerRadius::same(8))
            .stroke(egui::Stroke::new(1.0, color))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(text).color(color).strong());
                let Some(button) = button else { return };
                let in_match = s.held_until.is_some();
                if in_match {
                    ui.label(RichText::new("After this match has uploaded.").weak().small());
                }
                if ui.add_enabled(!in_match, egui::Button::new(button)).clicked() {
                    self.send(Cmd::InstallUpdate);
                }
            });
    }

    fn account_card(&mut self, ui: &mut egui::Ui, s: &State) {
        card(ui, "ACCOUNT", |ui| {
            if let Some(code) = &s.linking {
                ui.label("Approve this code in your browser:");
                ui.label(RichText::new(code).monospace().size(28.0).strong().color(ACCENT));
                ui.horizontal(|ui| {
                    if let Some(url) = &s.link_url {
                        if ui.button("Open browser again").clicked() {
                            let _ = open::that_detached(url);
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.send(Cmd::CancelLink);
                    }
                });
            } else if s.linked && !s.unauthorized {
                ui.horizontal(|ui| {
                    ui.label("Signed in as");
                    ui.label(RichText::new(s.user.as_deref().unwrap_or("…")).strong());
                });
                if ui.button("Unlink this PC").clicked() {
                    self.send(Cmd::Unlink);
                }
            } else {
                if s.unauthorized {
                    ui.label(RichText::new("This PC was unlinked on the website.").color(AMBER));
                } else {
                    ui.label("Link this PC to your account to upload your matches.");
                }
                if primary_button(ui, "Link account").clicked() {
                    self.send(Cmd::Link);
                }
            }
        });
    }

    /// Part of the settings: which website matches go to (rarely changed).
    fn server_section(&mut self, ui: &mut egui::Ui, s: &State) {
        ui.label(RichText::new("Server").strong());
        {
            let can_change = !s.linked && s.linking.is_none();
            if !can_change {
                ui.label(RichText::new(host_label(&s.server)).monospace());
                ui.label(RichText::new("Unlink first to change the server.").weak().small());
                return;
            }
            ui.horizontal(|ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.server_input)
                        .hint_text("https://…")
                        .desired_width(ui.available_width() - 60.0),
                );
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let changed = normalize_server(&self.server_input).as_deref() != Some(s.server.as_str());
                if ui.add_enabled(changed, egui::Button::new("Save")).clicked() || (enter && changed) {
                    match normalize_server(&self.server_input) {
                        Some(url) => {
                            self.server_error = None;
                            let is_default = url == config::DEFAULT_SERVER;
                            self.send(Cmd::SetServer((!is_default).then_some(url)));
                        }
                        None => self.server_error = Some("That isn't a website address.".into()),
                    }
                }
            });
            if let Some(err) = &self.server_error {
                ui.label(RichText::new(err).color(RED).small());
            }
            let show_default = s.server != config::DEFAULT_SERVER;
            let show_local = config::DEFAULT_SERVER != LOCAL_SERVER && s.server != LOCAL_SERVER;
            if !show_default && !show_local {
                return;
            }
            ui.horizontal(|ui| {
                if show_default && ui.small_button("Use default").clicked() {
                    self.server_error = None;
                    self.send(Cmd::SetServer(None));
                }
                if show_local && ui.small_button("Use localhost (development)").clicked()
                {
                    self.server_error = None;
                    self.send(Cmd::SetServer(Some(LOCAL_SERVER.into())));
                }
            });
        }
    }

    /// Upload status and the Stats API fix. Whether the game is connected shows in the top bar.
    fn game_card(&self, ui: &mut egui::Ui, s: &State) {
        card(ui, "MATCHES", |ui| {
            self.stats_api(ui, s);
            let (color, line) = self.upload_status(s);
            ui.label(RichText::new(line).color(color));
            if s.held_until.is_some() {
                ui.ctx().request_repaint_after(Duration::from_millis(500));
            }
        });
    }

    /// The "Turn on Stats API" fix, while the game's setting is off.
    fn stats_api(&self, ui: &mut egui::Ui, s: &State) {
        match &s.stats_api {
            StatsApi::Off(_) | StatsApi::Failed(_) => {
                ui.label(
                    RichText::new("Rocket League's Stats API is turned off, so your matches can't be tracked.")
                        .color(AMBER),
                );
                if let StatsApi::Failed(msg) = &s.stats_api {
                    ui.label(RichText::new(msg).color(RED).small());
                }
                let button = egui::Button::new("Turn on Stats API");
                if ui
                    .add(button)
                    .on_hover_text("Changes TAGame\\Config\\DefaultStatsAPI.ini in the game folder. Windows may ask for permission.")
                    .clicked()
                {
                    self.send(Cmd::EnableStatsApi);
                }
            }
            StatsApi::Enabling => {
                ui.label(RichText::new("Turning on the Stats API…").color(ACCENT));
            }
            StatsApi::JustEnabled => {
                ui.label(RichText::new("Stats API turned on. Restart Rocket League if it's open.").color(GREEN));
            }
            StatsApi::Unknown | StatsApi::On => {}
        }
    }

    /// One line: waiting to upload (with the screenshot key), problems, or done.
    fn upload_status(&self, s: &State) -> (Color32, String) {
        if let Some((false, msg)) = &s.shot_message {
            if s.held_until.is_some() {
                return (AMBER, msg.clone());
            }
        }
        if let Some(until) = s.held_until {
            let left = until.saturating_duration_since(Instant::now()).as_secs();
            let mut line = format!("Uploading in {left}s");
            if self.hotkey.is_some() {
                line.push_str(&format!(" · {} for a screenshot", s.screenshot_key));
            }
            if let Some((true, msg)) = &s.shot_message {
                line = format!("{msg} · uploading in {left}s");
            }
            return (ACCENT, line);
        }
        match (&s.problem, s.queued) {
            (Some(p), _) => (AMBER, p.clone()),
            (None, 0) => (ui_weak(), "All matches uploaded".into()),
            (None, n) if !s.linked || s.unauthorized => (AMBER, format!("{} waiting: link to upload", match_count(n))),
            (None, n) => (Color32::GRAY, format!("{} waiting to upload", match_count(n))),
        }
    }

    fn settings_card(&mut self, ui: &mut egui::Ui, s: &State) {
        card(ui, "SETTINGS", |ui| {
            if ui.checkbox(&mut self.autostart, "Start with Windows").changed() {
                if let Err(e) = platform::set_autostart(self.autostart) {
                    warn!("couldn't change Start with Windows: {e}");
                }
                self.autostart = platform::autostart_enabled();
            }
            egui::Grid::new("settings-grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label("Screenshot key");
                let mut key = s.screenshot_key.clone();
                egui::ComboBox::from_id_salt("shot-key").width(110.0).selected_text(&key).show_ui(ui, |ui| {
                    for k in SCREENSHOT_KEYS {
                        ui.selectable_value(&mut key, k.to_string(), k);
                    }
                });
                if key != s.screenshot_key {
                    self.register_hotkey(&key);
                    self.send(Cmd::SetScreenshotKey(key));
                }
                ui.end_row();
                ui.label("Upload after");
                let mut secs = s.hold_secs;
                egui::ComboBox::from_id_salt("hold").width(110.0).selected_text(hold_label(secs)).show_ui(ui, |ui| {
                    for c in HOLD_CHOICES {
                        ui.selectable_value(&mut secs, c, hold_label(c));
                    }
                });
                if secs != s.hold_secs {
                    self.send(Cmd::SetHold(secs));
                }
                ui.end_row();
            });
            if let Some(err) = &self.hotkey_error {
                ui.label(RichText::new(err).color(RED).small());
            }
            ui.separator();
            self.server_section(ui, s);
            ui.separator();
            let quit_where = if self.is_full { "below" } else { "in the menu (top right)" };
            ui.label(
                RichText::new(format!(
                    "Closing this window keeps RL Tracker running in the tray. To stop it, use Quit {quit_where} or the tray icon."
                ))
                .weak()
                .small(),
            );
        });
    }
}

// ---------------------------------------------------------------- helpers

/// The tracking status, for the top bar (or the full client's sidebar).
fn status(s: &State) -> (Color32, &'static str) {
    match badge(s) {
        Badge::Good => (GREEN, "Tracking"),
        Badge::Warn => (AMBER, "Needs attention"),
        Badge::None => (Color32::GRAY, "Waiting for game"),
    }
}

fn version_note(u: &UpdateStatus) -> String {
    match u {
        UpdateStatus::Off => format!("Version {} · development build", update::VERSION),
        UpdateStatus::Checking => "Checking…".into(),
        UpdateStatus::UpToDate => format!("Version {} · up to date", update::VERSION),
        _ => format!("Version {}", update::VERSION),
    }
}

fn card(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    card_with_note(ui, title, None, add);
}

/// A card with a small note at the right of its title.
fn card_with_note(ui: &mut egui::Ui, title: &str, note: Option<&str>, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(Margin::same(12))
        .corner_radius(CornerRadius::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).small().strong().weak());
                if let Some(note) = note {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(note).small().weak());
                    });
                }
            });
            add(ui);
        });
}

/// The session so far, as on the dashboard, and the last match.
fn session_card(ui: &mut egui::Ui, s: &State) {
    if s.session.is_none() && s.last_result.is_none() {
        return;
    }
    let now = Utc::now();
    let (title, note) = match &s.session {
        Some(x) if x.active => ("THIS SESSION", Some(format!("started {}", ago(now, x.started_at)))),
        Some(x) => ("LAST SESSION", Some(format!("ended {}", ago(now, x.ended_at)))),
        None => ("THIS SESSION", None),
    };
    card_with_note(ui, title, note.as_deref(), |ui| {
        match &s.session {
            Some(x) => {
                let streak = match &x.streak {
                    Some(st) => (format!("{}{}", if st.is_win() { "W" } else { "L" }, st.count), if st.is_win() { GREEN } else { RED }),
                    None => ("–".into(), ui_weak()),
                };
                let mmr = match x.mmr_change {
                    Some(c) => (signed(c), tone(c)),
                    None => ("–".into(), ui_weak()),
                };
                ui.columns(4, |cols| {
                    stat(&mut cols[0], "Record", format!("{}–{}", x.wins, x.losses), text_color());
                    stat(&mut cols[1], "Streak", streak.0, streak.1);
                    stat(&mut cols[2], "Net", signed(x.net), tone(x.net));
                    stat(&mut cols[3], "MMR", mmr.0, mmr.1);
                });
            }
            None => {
                ui.label(RichText::new("New session: no games yet").weak());
            }
        }
        if let Some(m) = &s.last_result {
            last_match_line(ui, m, now);
        }
    });
}

fn text_color() -> Color32 {
    Color32::from_gray(230)
}

/// A number with its label underneath.
fn stat(ui: &mut egui::Ui, label: &str, value: String, color: Color32) {
    ui.vertical_centered(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(value).size(20.0).strong().color(color));
        ui.label(RichText::new(label).small().weak());
    });
}

/// The last match as a row under the stats: [W] 3–1 OT  Doubles  +9 … last match · 4 min ago.
fn last_match_line(ui: &mut egui::Ui, m: &LastMatch, now: DateTime<Utc>) {
    let (letter, color) = match (m.won, m.abandoned) {
        (_, true) => ("Left", AMBER),
        (Some(true), _) => ("W", GREEN),
        (Some(false), _) => ("L", RED),
        (None, _) => ("–", ui_weak()),
    };
    ui.add_space(2.0);
    ui.separator();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        egui::Frame::new()
            .fill(color.gamma_multiply(0.18))
            .corner_radius(CornerRadius::same(4))
            .inner_margin(Margin::symmetric(6, 1))
            .show(ui, |ui| {
                ui.label(RichText::new(letter).strong().color(color));
            });
        let score = format!("{}–{}{}", m.my_score, m.their_score, if m.overtime { " OT" } else { "" });
        ui.label(RichText::new(score).strong().color(text_color()));
        ui.label(RichText::new(&m.playlist).weak());
        if let Some(c) = m.mmr_change {
            ui.label(RichText::new(signed(c)).color(tone(c)));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("last match · {}", ago(now, m.ended_at))).small().weak());
        });
    });
}

/// "+3", "−2" (a real minus sign) or "0".
fn signed(n: i32) -> String {
    match n {
        0 => "0".into(),
        n if n > 0 => format!("+{n}"),
        n => format!("−{}", n.unsigned_abs()),
    }
}

fn tone(n: i32) -> Color32 {
    match n {
        0 => text_color(),
        n if n > 0 => GREEN,
        _ => RED,
    }
}

/// "just now", "4 min ago", "2 h ago", "3 days ago".
fn ago(now: DateTime<Utc>, then: DateTime<Utc>) -> String {
    let mins = (now - then).num_minutes().max(0);
    match mins {
        0 => "just now".into(),
        1..=59 => format!("{mins} min ago"),
        60..=1439 => format!("{} h ago", mins / 60),
        _ => match mins / 1440 {
            1 => "yesterday".into(),
            d => format!("{d} days ago"),
        },
    }
}

/// "1 match", "3 matches".
fn match_count(n: usize) -> String {
    if n == 1 { "1 match".into() } else { format!("{n} matches") }
}

fn hold_label(secs: u64) -> String {
    if secs == 0 { "right away".into() } else { format!("{secs} s") }
}

fn ui_weak() -> Color32 {
    Color32::from_gray(140)
}

/// The menu button: three lines (the default font has no "☰").
fn menu_icon(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 24.0), egui::Sense::click());
    let visuals = ui.style().interact(&response);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, CornerRadius::same(4), visuals.weak_bg_fill);
    }
    let stroke = egui::Stroke::new(1.5, visuals.fg_stroke.color);
    for dy in [-5.0, 0.0, 5.0] {
        let y = rect.center().y + dy;
        ui.painter().line_segment([egui::pos2(rect.center().x - 7.0, y), egui::pos2(rect.center().x + 7.0, y)], stroke);
    }
    response.on_hover_text("Menu")
}

/// A small status dot (the default font has no "●").
fn dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(ON_ACCENT))
            .fill(ACCENT)
            .min_size(egui::vec2(ui.available_width(), 32.0)),
    )
}

fn style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.selection.bg_fill = ACCENT_DEEP;
    visuals.selection.stroke.color = Color32::WHITE;
    visuals.hyperlink_color = ACCENT;
    ctx.set_visuals(visuals);
}

fn badge(s: &State) -> Badge {
    let api_off = matches!(s.stats_api, StatsApi::Off(_) | StatsApi::Failed(_));
    if !s.linked || s.unauthorized || s.problem.is_some() || api_off {
        Badge::Warn
    } else if s.game {
        Badge::Good
    } else {
        Badge::None
    }
}

fn account_line(s: &State) -> String {
    if let Some(code) = &s.linking {
        format!("Approve code {code} in your browser")
    } else if s.unauthorized {
        "Unlinked on the website".into()
    } else if let (true, Some(user)) = (s.linked, &s.user) {
        format!("Signed in as {user}")
    } else {
        "Not linked".into()
    }
}

fn tray_image(badge: Badge) -> Result<Icon> {
    const SIZE: u32 = 32;
    Ok(Icon::from_rgba(icon::rgba(SIZE, badge), SIZE, SIZE)?)
}

/// "https://example.com/" → "example.com".
fn host_label(url: &str) -> String {
    url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string()
}

/// Turns typed text into a server origin such as `https://example.com`
/// (adds https:// when missing; drops any path).
fn normalize_server(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.contains(char::is_whitespace) {
        return None;
    }
    let with_scheme = if text.contains("://") { text.to_string() } else { format!("https://{text}") };
    let url = reqwest::Url::parse(&with_scheme).ok()?;
    let host_ok = url.host_str().is_some_and(|h| h.contains('.') || h == "localhost");
    if !matches!(url.scheme(), "http" | "https") || !host_ok {
        return None;
    }
    Some(url.origin().ascii_serialization())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_server_addresses() {
        assert_eq!(normalize_server("rl-tracker.example.nl").as_deref(), Some("https://rl-tracker.example.nl"));
        assert_eq!(normalize_server(" https://x.nl/link?code=1 ").as_deref(), Some("https://x.nl"));
        assert_eq!(normalize_server("http://localhost:3000/").as_deref(), Some("http://localhost:3000"));
        assert_eq!(normalize_server("not a url"), None);
        assert_eq!(normalize_server("ftp://x.nl"), None);
        assert_eq!(normalize_server("intranet"), None);
    }

    #[test]
    fn wording() {
        assert_eq!(match_count(1), "1 match");
        assert_eq!(match_count(3), "3 matches");
        assert_eq!(signed(4), "+4");
        assert_eq!(signed(-2), "−2");
        assert_eq!(signed(0), "0");
        let now = Utc::now();
        assert_eq!(ago(now, now), "just now");
        assert_eq!(ago(now, now - chrono::Duration::minutes(4)), "4 min ago");
        assert_eq!(ago(now, now - chrono::Duration::minutes(125)), "2 h ago");
        assert_eq!(ago(now, now - chrono::Duration::hours(30)), "yesterday");
        assert_eq!(ago(now, now - chrono::Duration::days(3)), "3 days ago");
    }
}
