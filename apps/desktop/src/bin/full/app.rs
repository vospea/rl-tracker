//! The window: a sidebar with the pages, a top bar with the queue filter, and
//! the current page. Pages are in `pages/`; each draws from its loaded view
//! and asks for changes through `Act`s, handled after the frame. "This PC"
//! is the tray app's own controls (linking, game status, its settings).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText};
use serde_json::{json, Value};

use crate::net::{shared, Net, Remote, Shared};
use crate::types::*;
use crate::widgets::{self, ACCENT, BG, BORDER, CARD, LOSS, MUTED, WIN};

/// How often the open page reloads by itself.
const AUTO_RELOAD: Duration = Duration::from_secs(60);

#[derive(Clone, PartialEq)]
pub enum Page {
    Dashboard,
    Matches,
    Playlist(String),
    Friends,
    Profile(String),
    Settings,
    /// The tray app's controls.
    ThisPc,
}

/// What a page wants done; handled after the frame.
pub enum Act {
    Go(Page),
    Back,
    /// A change on the website, with the message to show when it worked.
    Do(Value, String),
    /// Ask first; `Do` when confirmed.
    Confirm { title: String, text: String, button: String, body: Value, done: String, then: Option<Page> },
    Search(String),
    OpenWebsite(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum FriendsTab {
    Friends,
    Requests,
}

pub struct Confirm {
    pub title: String,
    pub text: String,
    pub button: String,
    pub body: Value,
    pub done: String,
    /// Where to go once confirmed (e.g. away from a removed friend).
    pub then: Option<Page>,
}

pub struct App {
    pub net: Net,
    pub page: Page,
    history: Vec<Page>,
    /// ALL, RANKED, CASUAL, TOURNAMENT or PRIVATE.
    pub queue: String,
    pub dashboard: Shared<Remote<Dashboard>>,
    pub matches: Shared<Remote<Matches>>,
    pub playlist: Shared<Remote<PlaylistPage>>,
    pub friends: Shared<Remote<Friends>>,
    pub profile: Shared<Remote<Profile>>,
    pub settings: Shared<Remote<SettingsPage>>,
    pub search: Shared<Remote<Search>>,
    pub search_text: String,
    pub friends_tab: FriendsTab,
    pub gap_input: String,
    toasts: Shared<Vec<(Instant, bool, String)>>,
    /// Set by a finished change: reload what's open.
    changed: Shared<bool>,
    confirm: Option<Confirm>,
    acts: Vec<Act>,
    loaded_at: Instant,
    /// The tracking status, for the sidebar.
    status: (Color32, String),
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, server: &str, token: Option<String>) -> Self {
        widgets::style(&cc.egui_ctx);
        let mut app = Self {
            net: Net::new(cc.egui_ctx.clone(), server, token),
            page: Page::Dashboard,
            history: Vec::new(),
            queue: "ALL".into(),
            dashboard: shared(),
            matches: shared(),
            playlist: shared(),
            friends: shared(),
            profile: shared(),
            settings: shared(),
            search: shared(),
            search_text: String::new(),
            friends_tab: FriendsTab::Friends,
            gap_input: String::new(),
            toasts: Arc::new(Mutex::new(Vec::new())),
            changed: Arc::new(Mutex::new(false)),
            confirm: None,
            acts: Vec::new(),
            loaded_at: Instant::now(),
            status: (MUTED, String::new()),
        };
        app.reload();
        app
    }

    pub fn act(&mut self, a: Act) {
        self.acts.push(a);
    }

    fn q(&self) -> (&'static str, String) {
        ("queue", self.queue.to_lowercase())
    }

    /// Loads the open page again.
    pub fn reload(&mut self) {
        self.loaded_at = Instant::now();
        let q = self.q();
        match &self.page {
            Page::Dashboard => self.net.load(&self.dashboard, "dashboard", &[q]),
            Page::Matches => self.net.load(&self.matches, "matches", &[q, ("take", "300".into())]),
            Page::Playlist(p) => self.net.load(&self.playlist, "playlist", &[q, ("playlist", p.clone())]),
            Page::Friends => self.net.load(&self.friends, "friends", &[q]),
            Page::Profile(id) => self.net.load(&self.profile, "profile", &[q, ("id", id.clone())]),
            Page::Settings => self.net.load(&self.settings, "settings", &[]),
            Page::ThisPc => {}
        }
    }

    fn go(&mut self, page: Page) {
        if page == self.page {
            self.reload();
            return;
        }
        // A different playlist or person: don't flash the previous one.
        match &page {
            Page::Playlist(p) if !matches!(&self.page, Page::Playlist(x) if x == p) => *self.playlist.lock().unwrap() = Remote::default(),
            Page::Profile(id) if !matches!(&self.page, Page::Profile(x) if x == id) => *self.profile.lock().unwrap() = Remote::default(),
            _ => {}
        }
        let previous = std::mem::replace(&mut self.page, page);
        self.history.push(previous);
        if self.history.len() > 30 {
            self.history.remove(0);
        }
        self.reload();
    }

    fn toast(&self, ok: bool, text: String) {
        self.toasts.lock().unwrap().push((Instant::now(), ok, text));
    }

    fn handle(&mut self, act: Act) {
        match act {
            Act::Go(p) => self.go(p),
            Act::Back => {
                if let Some(p) = self.history.pop() {
                    self.page = p;
                    self.reload();
                }
            }
            Act::Do(body, done) => {
                let (toasts, changed) = (self.toasts.clone(), self.changed.clone());
                self.net.action(body, move |r| {
                    let (ok, text) = match r {
                        Ok(v) => (true, friendly(&done, &v)),
                        Err(e) => (false, e),
                    };
                    toasts.lock().unwrap().push((Instant::now(), ok, text));
                    *changed.lock().unwrap() = true;
                });
            }
            Act::Confirm { title, text, button, body, done, then } => {
                self.confirm = Some(Confirm { title, text, button, body, done, then });
            }
            Act::Search(q) => {
                if q.trim().chars().count() >= 2 {
                    self.net.load(&self.search, "search", &[("q", q.trim().to_string())]);
                } else {
                    *self.search.lock().unwrap() = Remote::default();
                }
            }
            Act::OpenWebsite(path) => {
                let url = format!("{}{path}", self.net.base());
                if let Err(e) = open::that_detached(&url) {
                    self.toast(false, format!("Couldn't open the browser ({e})"));
                }
            }
        }
    }

    // ------------------------------------------------------------ chrome

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(RichText::new("RL").italics().strong().size(20.0));
            ui.label(RichText::new("Tracker").italics().strong().size(20.0).color(ACCENT));
        });
        ui.add_space(16.0);
        let items = [
            (Page::Dashboard, "Dashboard"),
            (Page::Matches, "Matches"),
            (Page::Friends, "Friends"),
            (Page::Settings, "Settings"),
            (Page::ThisPc, "This PC"),
        ];
        let requests = self.friends.lock().unwrap().data.as_ref().map_or(0, |f| f.incoming.len());
        for (page, label) in items {
            let on = match (&self.page, &page) {
                (Page::Playlist(_), Page::Dashboard) => true,
                (Page::Profile(_), Page::Friends) => true,
                (a, b) => a == b,
            };
            let text = if page == Page::Friends && requests > 0 { format!("{label}  ({requests})") } else { label.into() };
            let text = if on { RichText::new(text).strong().color(ACCENT) } else { RichText::new(text) };
            let button = egui::Button::new(text).fill(if on { CARD } else { BG }).min_size(egui::vec2(ui.available_width(), 32.0));
            if ui.add(button).clicked() {
                self.act(Act::Go(page));
            }
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(10.0);
            ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).small().color(MUTED));
            if ui.link("Open the website").clicked() {
                self.act(Act::OpenWebsite("/dashboard".into()));
            }
            ui.add_space(6.0);
            // The tracking status; click for the details on "This PC".
            let (color, text) = self.status.clone();
            let status = ui.horizontal(|ui| {
                ui.add_space(6.0);
                let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.0, color);
                ui.label(RichText::new(text).color(color).strong());
            });
            if status.response.interact(egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.act(Act::Go(Page::ThisPc));
            }
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if !self.history.is_empty() && matches!(self.page, Page::Playlist(_) | Page::Profile(_)) && ui.button("← Back").clicked() {
                self.act(Act::Back);
            }
            if self.page == Page::ThisPc {
                return;
            }
            let uses_queue = !matches!(self.page, Page::Settings);
            if uses_queue {
                let options = [("ALL", "All"), ("RANKED", "Ranked"), ("CASUAL", "Casual"), ("TOURNAMENT", "Tournament"), ("PRIVATE", "Private")];
                if let Some(q) = widgets::segmented(ui, &options, &self.queue) {
                    self.queue = q;
                    self.reload();
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Reload").clicked() {
                    self.reload();
                }
                if self.loading() {
                    ui.spinner();
                }
            });
        });
    }

    fn loading(&self) -> bool {
        match &self.page {
            Page::Dashboard => self.dashboard.lock().unwrap().loading,
            Page::Matches => self.matches.lock().unwrap().loading,
            Page::Playlist(_) => self.playlist.lock().unwrap().loading,
            Page::Friends => self.friends.lock().unwrap().loading,
            Page::Profile(_) => self.profile.lock().unwrap().loading,
            Page::Settings => self.settings.lock().unwrap().loading,
            Page::ThisPc => false,
        }
    }

    fn page_body(&mut self, ui: &mut egui::Ui, client: &mut dyn FnMut(&mut egui::Ui)) {
        match self.page.clone() {
            Page::ThisPc => {
                widgets::heading_large(ui, "This PC");
                widgets::muted(ui, "RL Tracker on this PC: the link to your account, the game and its own settings.");
                ui.add_space(10.0);
                client(ui);
            }
            Page::Dashboard => {
                let slot = self.dashboard.clone();
                show(ui, &slot, |ui, d| self.dashboard_page(ui, d));
            }
            Page::Matches => {
                let slot = self.matches.clone();
                show(ui, &slot, |ui, d| self.matches_page(ui, d));
            }
            Page::Playlist(_) => {
                let slot = self.playlist.clone();
                show(ui, &slot, |ui, d| self.playlist_page(ui, d));
            }
            Page::Friends => {
                let slot = self.friends.clone();
                show(ui, &slot, |ui, d| self.friends_page(ui, d));
            }
            Page::Profile(_) => {
                let slot = self.profile.clone();
                show(ui, &slot, |ui, d| self.profile_page(ui, d));
            }
            Page::Settings => {
                let slot = self.settings.clone();
                show(ui, &slot, |ui, d| self.settings_page(ui, d));
            }
        }
    }

    fn toasts(&self, ctx: &egui::Context) {
        let mut toasts = self.toasts.lock().unwrap();
        toasts.retain(|(t, _, _)| t.elapsed() < Duration::from_secs(4));
        if toasts.is_empty() {
            return;
        }
        egui::Area::new(egui::Id::unique("toasts"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -16.0))
            .show(ctx, |ui| {
                for (_, ok, text) in toasts.iter() {
                    egui::Frame::new()
                        .fill(CARD)
                        .stroke(egui::Stroke::new(1.0, if *ok { WIN } else { LOSS }))
                        .corner_radius(8)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.label(text);
                        });
                }
            });
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(c) = &self.confirm else { return };
        let mut close = false;
        let mut go = false;
        let response = egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
            ui.set_max_width(360.0);
            ui.label(RichText::new(&c.title).strong().size(16.0));
            ui.add_space(4.0);
            ui.label(&c.text);
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let danger = egui::Button::new(RichText::new(&c.button).color(egui::Color32::WHITE).strong()).fill(LOSS);
                if ui.add(danger).clicked() {
                    go = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        if go {
            let c = self.confirm.take().expect("confirm");
            self.act(Act::Do(c.body, c.done));
            if let Some(page) = c.then {
                self.act(Act::Go(page));
            }
        } else if close || response.should_close() {
            self.confirm = None;
        }
    }

    /// Until this PC is linked: the tray app's controls, which have Link account.
    fn not_linked(&mut self, ui: &mut egui::Ui, client: &mut dyn FnMut(&mut egui::Ui)) {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            widgets::heading_large(ui, "Link this PC");
            widgets::muted(ui, "Link RL Tracker to your account to upload your matches and see your stats here.");
            ui.add_space(10.0);
            client(ui);
        });
    }
}

impl crate::window::Full for App {
    fn relink(&mut self, server: &str, token: Option<String>) {
        self.net.relink(server, token);
        // Nothing of the previous account may show.
        self.dashboard = shared();
        self.matches = shared();
        self.playlist = shared();
        self.friends = shared();
        self.profile = shared();
        self.settings = shared();
        self.search = shared();
        self.history.clear();
        if self.net.linked() {
            self.page = Page::Dashboard;
        }
        self.reload();
    }

    fn ui(&mut self, ui: &mut egui::Ui, status: (Color32, &str), client: &mut dyn FnMut(&mut egui::Ui)) {
        self.status = (status.0, status.1.to_string());
        let ctx = ui.ctx().clone();
        if std::mem::take(&mut *self.changed.lock().unwrap()) {
            self.reload();
        }
        if self.loaded_at.elapsed() > AUTO_RELOAD && !self.loading() {
            self.reload();
        }
        ctx.request_repaint_after(AUTO_RELOAD);

        let unlinked = !self.net.linked() || *self.net.unauthorized.lock().unwrap();
        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(190.0)
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 0)).stroke(egui::Stroke::new(1.0, BORDER)))
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin::symmetric(22, 14)))
            .show(ui, |ui| {
                if unlinked {
                    self.not_linked(ui, client);
                    return;
                }
                self.top_bar(ui);
                ui.add_space(8.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    // set_max_width can also widen: cap it to the space there is.
                    let width = ui.available_width().min(1180.0);
                    ui.set_max_width(width);
                    self.page_body(ui, client);
                    ui.add_space(20.0);
                });
            });
        self.confirm_dialog(&ctx);
        self.toasts(&ctx);

        for act in std::mem::take(&mut self.acts) {
            self.handle(act);
        }
    }
}

/// Draws a page from its loaded view, or a loading / error state.
fn show<T>(ui: &mut egui::Ui, slot: &Shared<Remote<T>>, draw: impl FnOnce(&mut egui::Ui, &T)) {
    let s = slot.lock().unwrap();
    if let Some(err) = &s.error {
        ui.colored_label(LOSS, err);
        ui.add_space(6.0);
    }
    match &s.data {
        Some(d) => draw(ui, d),
        None if s.loading => {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| ui.spinner());
        }
        None => {}
    }
}

/// The message after a change, e.g. what a friend request did.
fn friendly(done: &str, v: &Value) -> String {
    match v.get("result").and_then(Value::as_str) {
        Some("accepted") => "You're now friends".into(),
        Some("already") => "Already sent".into(),
        _ => done.to_string(),
    }
}

/// Shorthand for an action body.
pub fn action(kind: &str, fields: Value) -> Value {
    let mut body = json!({ "type": kind });
    if let (Some(b), Some(f)) = (body.as_object_mut(), fields.as_object()) {
        for (k, v) in f {
            b.insert(k.clone(), v.clone());
        }
    }
    body
}
