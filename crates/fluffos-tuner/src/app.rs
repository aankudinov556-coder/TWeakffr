//! Application state and the root layout.

use crate::anim;
use crate::background;
use crate::icons;
use crate::mascot::{Mascot, Pose, Reaction};
use crate::monitor::Monitor;
use crate::pages;
use crate::platform;
use crate::theme::{self, Palette, alpha, lerp_color};
use crate::toast::{ToastAction, ToastKind, Toasts};
use crate::widgets::{self, Kind};
use crate::worker::{Cmd, Event, OpKind, SysInfo, Worker};
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};
use fluff_core::cleaner::ScanResult;
use fluff_core::i18n::{Lang, tr, tr_args};
use fluff_core::journal::Entry;
use fluff_core::profiles::ProfileId;
use fluff_core::settings::{AppPaths, Settings, ThemePref};
use fluff_core::{Category, Restart, Risk, Tweak, TweakStatus, catalog};
use std::collections::{BTreeMap, HashMap, HashSet};

pub const SIDEBAR_W: f32 = 264.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Profiles,
    Category(Category),
    Cleanup,
    Backups,
    Journal,
    Settings,
    About,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Busy {
    pub done: usize,
    pub total: usize,
    pub current: String,
    pub since: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Modal {
    Danger { id: String, understood: bool },
    Profile(ProfileId),
    RevertAll,
}

#[derive(Default)]
pub struct CleanState {
    pub results: HashMap<&'static str, ScanResult>,
    pub selected: HashSet<&'static str>,
    pub scanning: bool,
    pub cleaning: bool,
}

pub struct TunerApp {
    pub settings: Settings,
    pub paths: AppPaths,
    persist_settings: bool,
    pub page: Page,
    page_since: f64,
    pub statuses: HashMap<String, TweakStatus>,
    pub refreshing: bool,
    pub backups: BTreeMap<String, u64>,
    pub journal: Vec<Entry>,
    /// Desired state of tweaks the user toggled but did not apply yet.
    pub pending: BTreeMap<String, bool>,
    pub expanded: HashSet<String>,
    pub search: String,
    pub focus_search: bool,
    pub busy: Option<Busy>,
    outstanding: usize,
    pub toasts: Toasts,
    pub modal: Option<Modal>,
    pub mascot: Mascot,
    pose_until: (Pose, f64),
    pub monitor: Monitor,
    pub worker: Worker,
    pub info: SysInfo,
    pub clean: CleanState,
    pub needs_reboot: bool,
    last_activity: f64,
    pub palette: Palette,
    applied_style: Option<Palette>,
    applied_zoom: f32,
    initialized: bool,
}

impl TunerApp {
    pub fn new(settings: Settings, paths: AppPaths, worker: Worker, monitor: Monitor, persist_settings: bool) -> Self {
        let mut clean = CleanState::default();
        for t in fluff_core::cleaner::TARGETS {
            if t.default_on {
                clean.selected.insert(t.id);
            }
        }
        Self {
            settings,
            paths,
            persist_settings,
            page: Page::Dashboard,
            page_since: 0.0,
            statuses: HashMap::new(),
            refreshing: true,
            backups: BTreeMap::new(),
            journal: Vec::new(),
            pending: BTreeMap::new(),
            expanded: HashSet::new(),
            search: String::new(),
            focus_search: false,
            busy: None,
            outstanding: 0,
            toasts: Toasts::default(),
            modal: None,
            mascot: Mascot::default(),
            pose_until: (Pose::Greet, 4.0),
            monitor,
            worker,
            info: SysInfo::default(),
            clean,
            needs_reboot: false,
            last_activity: 0.0,
            palette: Palette::DARK,
            applied_style: None,
            applied_zoom: 0.0,
            initialized: false,
        }
    }

    // ------------------------------------------------------------ helpers

    pub fn lang(&self) -> Lang {
        self.settings.lang
    }

    pub fn t(&self, key: &str) -> String {
        tr(self.settings.lang, key).to_owned()
    }

    pub fn ta(&self, key: &str, args: &[(&str, &str)]) -> String {
        tr_args(self.settings.lang, key, args)
    }

    pub fn status(&self, id: &str) -> Option<&TweakStatus> {
        self.statuses.get(id)
    }

    pub fn is_applied(&self, id: &str) -> bool {
        self.status(id).is_some_and(TweakStatus::is_applied)
    }

    /// What the toggle shows: pending desire or the real state.
    pub fn effective(&self, id: &str) -> bool {
        self.pending.get(id).copied().unwrap_or_else(|| self.is_applied(id))
    }

    pub fn set_desired(&mut self, t: &Tweak, on: bool) {
        if on == self.is_applied(&t.id) {
            self.pending.remove(&t.id);
        } else {
            self.pending.insert(t.id.clone(), on);
        }
    }

    /// Toggle request from the UI; dangerous tweaks go through a modal.
    pub fn request_toggle(&mut self, t: &Tweak) {
        let target = !self.effective(&t.id);
        if target && t.risk == Risk::Dangerous {
            self.modal = Some(Modal::Danger {
                id: t.id.clone(),
                understood: false,
            });
        } else {
            self.set_desired(t, target);
        }
    }

    pub fn go(&mut self, page: Page, now: f64) {
        if self.page != page {
            self.page = page;
            self.page_since = now;
        }
        self.search.clear();
    }

    pub fn send(&mut self, cmd: Cmd, now: f64) {
        let is_op = matches!(cmd, Cmd::Apply { .. } | Cmd::Revert(_) | Cmd::Reset(_) | Cmd::Import(_));
        if is_op {
            self.outstanding += 1;
            if self.busy.is_none() {
                self.busy = Some(Busy {
                    done: 0,
                    total: 0,
                    current: String::new(),
                    since: now,
                });
            }
        }
        self.worker.send(cmd);
    }

    /// Applies all pending toggles.
    pub fn apply_pending(&mut self, now: f64) {
        let (on, off): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending).into_iter().partition(|(_, v)| *v);
        let on: Vec<String> = on.into_iter().map(|(k, _)| k).collect();
        let off: Vec<String> = off.into_iter().map(|(k, _)| k).collect();
        if !on.is_empty() {
            let rp = self.settings.restore_point_before_apply;
            self.send(
                Cmd::Apply {
                    ids: on,
                    restore_point: rp,
                },
                now,
            );
        }
        if !off.is_empty() {
            self.send(Cmd::Revert(off), now);
        }
    }

    pub fn recommended_score(&self) -> (usize, usize) {
        let mut applied = 0;
        let mut total = 0;
        for t in catalog().tweaks.iter().filter(|t| t.recommended) {
            match self.status(&t.id) {
                Some(TweakStatus::Unsupported) => {}
                Some(s) => {
                    total += 1;
                    if s.is_applied() {
                        applied += 1;
                    }
                }
                None => total += 1,
            }
        }
        (applied, total)
    }

    pub fn category_counts(&self, cat: Category) -> (usize, usize) {
        let mut a = 0;
        let mut n = 0;
        for t in catalog().by_category(cat) {
            if self.status(&t.id) == Some(&TweakStatus::Unsupported) {
                continue;
            }
            n += 1;
            if self.is_applied(&t.id) {
                a += 1;
            }
        }
        (a, n)
    }

    pub fn save_settings(&self) {
        if self.persist_settings {
            let _ = self.settings.save(&self.paths.settings());
        }
    }

    fn flash_pose(&mut self, pose: Pose, now: f64, secs: f64) {
        self.pose_until = (pose, now + secs);
    }

    // ------------------------------------------------------------ events

    fn handle_events(&mut self, now: f64) {
        for ev in self.worker.poll() {
            match ev {
                Event::Info(i) => self.info = i,
                Event::Statuses(list) => {
                    for (id, s) in list {
                        self.statuses.insert(id, s);
                    }
                }
                Event::RefreshDone => self.refreshing = false,
                Event::Progress { done, total, current } => {
                    if let Some(b) = &mut self.busy {
                        b.done = done;
                        b.total = total;
                        b.current = current;
                    }
                }
                Event::OpDone {
                    kind,
                    ok,
                    failed,
                    restart,
                    warnings,
                } => {
                    self.outstanding = self.outstanding.saturating_sub(1);
                    if self.outstanding == 0 {
                        self.busy = None;
                    }
                    if !ok.is_empty() {
                        let key = if kind == OpKind::Apply {
                            "toast.applied"
                        } else {
                            "toast.reverted"
                        };
                        let msg = self.ta(key, &[("n", &ok.len().to_string())]);
                        self.toasts.push(ToastKind::Success, msg, now);
                        self.mascot.react(Reaction::Bounce, now);
                        self.flash_pose(Pose::Success, now, 3.0);
                    }
                    for (id, err) in &failed {
                        let name = catalog()
                            .get(id)
                            .map(|t| self.t(&t.name_key()))
                            .unwrap_or_else(|| id.clone());
                        let msg = self.ta("toast.failed", &[("err", &format!("{name}: {err}"))]);
                        self.toasts.push(ToastKind::Error, msg, now);
                    }
                    if !failed.is_empty() {
                        self.mascot.react(Reaction::Shake, now);
                        self.flash_pose(Pose::Error, now, 3.5);
                    }
                    for w in warnings {
                        self.toasts.push(ToastKind::Warn, w, now);
                    }
                    match restart {
                        Some(Restart::Reboot) => {
                            self.needs_reboot = true;
                            let msg = self.t("toast.reboot");
                            self.toasts.push(ToastKind::Info, msg, now);
                        }
                        Some(Restart::Explorer) => {
                            let msg = self.t("toast.explorer");
                            let label = self.t("toast.restart_explorer");
                            self.toasts
                                .push_action(ToastKind::Info, msg, (label, ToastAction::RestartExplorer), now);
                        }
                        _ => {}
                    }
                }
                Event::Backups(list) => self.backups = list.into_iter().collect(),
                Event::Journal(j) => self.journal = j,
                Event::RestorePoint(r) => match r {
                    Ok(()) => {
                        let msg = self.t("toast.point_created");
                        self.toasts.push(ToastKind::Success, msg, now);
                    }
                    Err(e) => {
                        let msg = self.ta("toast.point_failed", &[("err", &e)]);
                        self.toasts.push(ToastKind::Warn, msg, now);
                    }
                },
                Event::ScanDone(r) => {
                    self.clean.scanning = false;
                    self.clean.results = r.into_iter().collect();
                    self.flash_pose(Pose::Thinking, now, 1.0);
                }
                Event::CleanDone(r) => {
                    self.clean.cleaning = false;
                    for id in &self.clean.selected {
                        self.clean.results.remove(id);
                    }
                    let msg = self.ta(
                        "toast.cleaned",
                        &[("size", &fluff_core::cleaner::format_bytes(r.freed))],
                    );
                    self.toasts.push(ToastKind::Success, msg, now);
                    self.mascot.react(Reaction::Hop, now);
                    self.flash_pose(Pose::Success, now, 2.5);
                }
                Event::Exported(r) => match r {
                    Ok(p) => {
                        let msg = self.ta("backups.export_done", &[("path", &p.display().to_string())]);
                        self.toasts.push(ToastKind::Success, msg, now);
                    }
                    Err(e) => {
                        let msg = self.ta("toast.failed", &[("err", &e)]);
                        self.toasts.push(ToastKind::Error, msg, now);
                    }
                },
                Event::Imported(r) => match r {
                    Ok(n) => {
                        let msg = self.ta("backups.import_done", &[("n", &n.to_string())]);
                        self.toasts.push(ToastKind::Info, msg, now);
                    }
                    Err(e) => {
                        self.outstanding = self.outstanding.saturating_sub(1);
                        if self.outstanding == 0 {
                            self.busy = None;
                        }
                        let msg = self.ta("backups.import_failed", &[("err", &e)]);
                        self.toasts.push(ToastKind::Error, msg, now);
                    }
                },
            }
        }
    }

    fn current_pose(&self, now: f64) -> Pose {
        if self.busy.is_some() {
            return Pose::Working;
        }
        if matches!(self.modal, Some(Modal::Danger { .. })) {
            return Pose::Warning;
        }
        if now < self.pose_until.1 {
            return self.pose_until.0;
        }
        if self.clean.scanning {
            return Pose::Thinking;
        }
        match self.page {
            Page::Cleanup => return Pose::Cleaning,
            Page::Category(Category::Gaming) => return Pose::Gaming,
            Page::Category(Category::Privacy) => return Pose::Privacy,
            Page::Category(Category::Security) => return Pose::Warning,
            Page::About => return Pose::Peek,
            _ => {}
        }
        if self.monitor.snapshot().last().cpu > 85.0 {
            return Pose::Hot;
        }
        if now - self.last_activity > 120.0 {
            return Pose::Sleeping;
        }
        if self.needs_reboot {
            return Pose::Reboot;
        }
        Pose::Idle
    }

    // ------------------------------------------------------------ root

    /// Draws the whole UI into the root `ui`.
    pub fn ui_root(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ui.input(|i| i.time);
        if !self.initialized {
            self.initialized = true;
            ctx.set_fonts(theme::fonts());
            icons::install(&ctx);
            self.mascot.load_art(&ctx, &self.paths.mascot_dir());
            self.page_since = now;
            self.last_activity = now;
        }
        if ui.input(|i| i.pointer.is_moving() || !i.events.is_empty()) {
            self.last_activity = now;
        }
        self.handle_events(now);

        // theme (animated cross-fade between palettes)
        let dark = match self.settings.theme {
            ThemePref::Dark => true,
            ThemePref::Light => false,
            ThemePref::System => ctx.system_theme().map(|t| t == egui::Theme::Dark).unwrap_or(true),
        };
        let k = if self.settings.animations {
            ctx.animate_bool_with_time(Id::unique("theme_dark"), dark, 0.45)
        } else if dark {
            1.0
        } else {
            0.0
        };
        self.palette = Palette::lerp(&Palette::LIGHT, &Palette::DARK, k);
        if self.applied_style != Some(self.palette) {
            theme::style(&ctx, &self.palette);
            self.applied_style = Some(self.palette);
        }
        if (self.applied_zoom - self.settings.ui_scale).abs() > f32::EPSILON {
            ctx.set_zoom_factor(self.settings.ui_scale);
            self.applied_zoom = self.settings.ui_scale;
        }
        let p = self.palette;

        // keyboard
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
            self.focus_search = true;
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            if self.modal.is_some() {
                self.modal = None;
            } else {
                self.search.clear();
            }
        }
        // drag & drop import
        let dropped: Vec<_> = ui.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        for path in dropped {
            if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
                self.send(Cmd::Import(path), now);
            }
        }

        let full = ui.max_rect();
        background::paint(ui.painter(), full, &p);

        egui::Panel::left("sidebar")
            .exact_size(SIDEBAR_W)
            .resizable(false)
            .frame(Frame::new().fill(p.sidebar).inner_margin(Margin::same(16)))
            .show(ui, |ui| self.sidebar(ui, now));
        ui.painter().vline(
            full.left() + SIDEBAR_W - 0.5,
            full.y_range(),
            Stroke::new(1.0, p.border),
        );

        egui::CentralPanel::default()
            .frame(Frame::new().inner_margin(Margin {
                left: 32,
                right: 32,
                top: 24,
                bottom: 0,
            }))
            .show(ui, |ui| {
                self.top_bar(ui, now);
                let mut pending_space = if self.pending.is_empty() { 32.0 } else { 96.0 };
                if self.settings.show_mascot && self.page != Page::Dashboard {
                    pending_space = f32::max(pending_space, 128.0);
                }
                egui::ScrollArea::vertical()
                    .id_salt(("page", format!("{:?}", self.page)))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // one entrance: a short fade and an 8 px rise
                        let t = if self.settings.animations {
                            anim::ease(anim::progress(now, self.page_since, 0.3))
                        } else {
                            1.0
                        };
                        if t < 1.0 {
                            ctx.request_repaint();
                        }
                        ui.set_opacity(t);
                        Frame::new()
                            .inner_margin(Margin {
                                left: 0,
                                right: 4,
                                top: ((1.0 - t) * 8.0).round() as i8,
                                bottom: 0,
                            })
                            .show(ui, |ui| {
                                if self.search.trim().is_empty() {
                                    match self.page {
                                        Page::Dashboard => pages::dashboard::show(self, ui, now),
                                        Page::Profiles => pages::profiles::show(self, ui, now),
                                        Page::Category(c) => pages::tweaks::category(self, ui, c, now),
                                        Page::Cleanup => pages::cleanup::show(self, ui, now),
                                        Page::Backups => pages::backups::show(self, ui, now),
                                        Page::Journal => pages::journal::show(self, ui, now),
                                        Page::Settings => pages::settings::show(self, ui, now),
                                        Page::About => pages::about::show(self, ui, now),
                                    }
                                } else {
                                    pages::tweaks::search(self, ui, now);
                                }
                                ui.add_space(pending_space);
                            });
                    });
            });

        let content = Rect::from_min_max(pos2(full.left() + SIDEBAR_W, full.top()), full.max);
        self.apply_bar(&ctx, content, now);
        let pose = self.current_pose(now);
        self.mascot.set_pose(pose, now);
        if self.settings.show_mascot && self.page != Page::Dashboard {
            self.buddy(&ctx, content, now);
        }
        let anchor = if self.settings.show_mascot && self.page != Page::Dashboard {
            pos2(content.right() - 96.0, content.bottom() - 122.0)
        } else {
            pos2(content.right() - 24.0, content.bottom() - 24.0)
        };
        if let Some(ToastAction::RestartExplorer) = self.toasts.show(&ctx, anchor, &p, now) {
            self.worker.send(Cmd::RestartExplorer);
        }
        self.modals(&ctx, now);
        self.busy_overlay(&ctx, now);
    }

    // ------------------------------------------------------------ sidebar

    fn sidebar(&mut self, ui: &mut Ui, now: f64) {
        let p = self.palette;
        // logo: Byte's head mark + the product name in one color
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(32.0, 40.0), Sense::hover());
            crate::visor::head(
                ui.painter(),
                r.center() + vec2(0.0, 5.0),
                12.0,
                &p,
                crate::visor::Expr::Happy,
                0.0,
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("FluffOS Tuner")
                    .font(theme::medium(16.0))
                    .color(p.text),
            );
        });
        ui.add_space(8.0);

        let painter = ui.painter().clone();
        let pill_idx = painter.add(Shape::Noop);
        let mut selected_rect: Option<Rect> = None;

        egui::ScrollArea::vertical()
            .id_salt("nav")
            .auto_shrink([false, true])
            .max_height(ui.available_height() - 92.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                self.nav_section(ui, "nav.section_overview");
                for (page, icon, key) in [
                    (Page::Dashboard, "visor", "nav.dashboard"),
                    (Page::Profiles, "layers", "nav.profiles"),
                ] {
                    if let Some(r) = self.nav_item(ui, page, icon, &self.t(key), None, now) {
                        selected_rect = Some(r);
                    }
                }
                self.nav_section(ui, "nav.section_tweaks");
                for cat in Category::ALL {
                    if cat == Category::Security && !self.settings.show_danger_zone {
                        continue;
                    }
                    let (a, n) = self.category_counts(cat);
                    let label = self.t(&format!("cat.{}.name", cat.key()));
                    if let Some(r) = self.nav_item(
                        ui,
                        Page::Category(cat),
                        icons::category(cat),
                        &label,
                        Some(format!("{a}/{n}")),
                        now,
                    ) {
                        selected_rect = Some(r);
                    }
                }
                self.nav_section(ui, "nav.section_tools");
                let backups = (!self.backups.is_empty()).then(|| self.backups.len().to_string());
                for (page, icon, key, badge) in [
                    (Page::Cleanup, "cleanup", "nav.cleanup", None),
                    (Page::Backups, "backups", "nav.backups", backups),
                    (Page::Journal, "journal", "nav.journal", None),
                    (Page::Settings, "settings", "nav.settings", None),
                    (Page::About, "paw", "nav.about", None),
                ] {
                    if let Some(r) = self.nav_item(ui, page, icon, &self.t(key), badge, now) {
                        selected_rect = Some(r);
                    }
                }
            });

        // animated selection pill
        if let Some(r) = selected_rect {
            // the active row is a surface step with a hairline highlight
            let ctx = ui.ctx();
            let y = ctx.animate_value_with_time(
                Id::unique("nav_pill_y"),
                r.top(),
                if self.settings.animations { 0.18 } else { 0.0 },
            );
            let pill = Rect::from_min_size(pos2(r.left(), y), r.size());
            let clip = ui.clip_rect();
            let shapes = vec![
                Shape::rect_filled(pill, 8.0, p.surface2),
                Shape::hline(
                    pill.x_range().shrink(8.0),
                    pill.top() + 0.5,
                    Stroke::new(1.0, alpha(Color32::WHITE, if p.dark { 0.06 } else { 0.0 })),
                ),
            ];
            if clip.intersects(pill) {
                painter.set(pill_idx, Shape::Vec(shapes));
            }
        }

        // footer
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(4.0);
            let (badge, color) = if self.info.simulated {
                (self.t("app.demo_badge"), p.warning)
            } else if self.info.admin {
                (self.t("app.admin_badge"), p.success)
            } else {
                (self.t("app.no_admin_badge"), p.danger)
            };
            ui.horizontal_wrapped(|ui| {
                let chip = widgets::chip(
                    ui,
                    &p,
                    &badge,
                    color,
                    Some(if self.info.simulated { "eye" } else { "admin" }),
                );
                if self.info.simulated {
                    chip.on_hover_text(self.t("app.demo_hint"));
                }
            });
            if !self.info.admin
                && !self.info.simulated
                && widgets::button(ui, &self.t("app.restart_admin"), Some("admin"), Kind::Subtle, true, &p).clicked()
            {
                platform::restart_as_admin();
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let (icon, next) = if p.dark {
                    ("sun", ThemePref::Light)
                } else {
                    ("moon", ThemePref::Dark)
                };
                if widgets::icon_button(ui, icon, &self.t("settings.theme"), &p).clicked() {
                    self.settings.theme = next;
                    self.save_settings();
                }
                let other = if self.settings.lang == Lang::Ru {
                    Lang::En
                } else {
                    Lang::Ru
                };
                if widgets::icon_button(ui, "globe", other.native_name(), &p).clicked() {
                    self.settings.lang = other;
                    self.save_settings();
                }
                ui.label(
                    egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                        .font(theme::mono(12.0))
                        .color(p.text_faint),
                );
            });
        });
    }

    /// Section label: sentence case, muted, closer to its own items
    /// (16 above, 4 below).
    fn nav_section(&self, ui: &mut Ui, key: &str) {
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(self.t(key))
                    .font(theme::body(12.0))
                    .color(self.palette.text_faint),
            );
        });
        ui.add_space(4.0);
    }

    /// Navigation row: 32 px, icon column at 12, label at 40, quiet mono
    /// count on the right. Returns the row rect when it is the selected one.
    fn nav_item(
        &mut self,
        ui: &mut Ui,
        page: Page,
        icon: &str,
        label: &str,
        badge: Option<String>,
        now: f64,
    ) -> Option<Rect> {
        let p = self.palette;
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.page == page, label));
        let selected = self.page == page && self.search.is_empty();
        let h = ui
            .ctx()
            .animate_bool_with_time_and_easing(resp.id, resp.hovered(), widgets::FAST, anim::ease);
        if h > 0.0 && !selected {
            ui.painter().rect_filled(rect, 8.0, alpha(p.surface2, h * 0.6));
        }
        let color = if selected {
            p.text
        } else {
            lerp_color(p.text_dim, p.text, h)
        };
        let icon_color = if selected {
            p.accent_hi
        } else if page == Page::Category(Category::Security) {
            alpha(p.danger, 0.85)
        } else {
            lerp_color(p.text_faint, p.text_dim, h)
        };
        icons::paint(
            ui,
            icon,
            Rect::from_min_size(rect.left_center() + vec2(12.0, -8.0), Vec2::splat(16.0)),
            icon_color,
        );
        let badge_w = if let Some(b) = badge {
            let r = ui.painter().text(
                rect.right_center() - vec2(12.0, 0.0),
                Align2::RIGHT_CENTER,
                b,
                theme::mono(12.0),
                p.text_faint,
            );
            r.width() + 16.0
        } else {
            0.0
        };
        let text_pos = rect.left_center() + vec2(40.0, 0.0);
        let clip = Rect::from_min_max(
            pos2(text_pos.x, rect.top()),
            pos2(rect.right() - badge_w, rect.bottom()),
        );
        let font = if selected {
            theme::medium(14.0)
        } else {
            theme::body(14.0)
        };
        ui.painter()
            .with_clip_rect(clip)
            .text(text_pos, Align2::LEFT_CENTER, label, font, color);
        if resp.clicked() {
            self.go(page, now);
        }
        let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        selected.then_some(rect)
    }

    // ------------------------------------------------------------ top bar

    fn page_title(&self) -> (String, String, &'static str) {
        if !self.search.trim().is_empty() {
            return (self.t("tweaks.search_results"), String::new(), "search");
        }
        match self.page {
            Page::Dashboard => (self.t("nav.dashboard"), String::new(), "visor"),
            Page::Profiles => (self.t("profiles.title"), self.t("profiles.subtitle"), "layers"),
            Page::Category(c) => (
                self.t(&format!("cat.{}.name", c.key())),
                self.t(&format!("cat.{}.desc", c.key())),
                icons::category(c),
            ),
            Page::Cleanup => (self.t("cleanup.title"), self.t("cleanup.subtitle"), "cleanup"),
            Page::Backups => (self.t("backups.title"), self.t("backups.subtitle"), "backups"),
            Page::Journal => (self.t("journal.title"), String::new(), "journal"),
            Page::Settings => (self.t("settings.title"), String::new(), "settings"),
            Page::About => (self.t("about.title"), String::new(), "paw"),
        }
    }

    fn top_bar(&mut self, ui: &mut Ui, now: f64) {
        let p = self.palette;
        let (title, subtitle, _icon) = self.page_title();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(&title).font(theme::display(28.0)).color(p.text));
                if !subtitle.is_empty() {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&subtitle).font(theme::body(14.0)).color(p.text_dim));
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                let focus = std::mem::take(&mut self.focus_search);
                let before = self.search.clone();
                let hint = self.t("tweaks.search");
                widgets::search_box(ui, &mut self.search, &hint, 280.0, &p, focus);
                if before.is_empty() && !self.search.is_empty() {
                    self.page_since = now;
                }
            });
        });
        ui.add_space(24.0);
        if self.needs_reboot {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
            let text = self.t("toast.reboot");
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
            ui.painter()
                .rect(r, 8.0, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
            icons::paint(
                ui,
                "reboot",
                Rect::from_min_size(r.left_center() + vec2(12.0, -8.0), Vec2::splat(16.0)),
                p.warning,
            );
            ui.painter().text(
                r.left_center() + vec2(40.0, 0.0),
                Align2::LEFT_CENTER,
                self.t("toast.reboot"),
                theme::body(14.0),
                p.text,
            );
            ui.add_space(16.0);
        }
    }

    // ------------------------------------------------------------ overlays

    fn apply_bar(&mut self, ctx: &egui::Context, content: Rect, now: f64) {
        let p = self.palette;
        let show = !self.pending.is_empty() && self.busy.is_none();
        let t = ctx.animate_bool_with_time_and_easing(Id::unique("apply_bar"), show, 0.3, anim::ease);
        if t <= 0.0 {
            return;
        }
        // fades in and rises 8 px into place
        let w = 464.0f32.min(content.width() - 64.0);
        let y = content.bottom() - 88.0 + (1.0 - t) * 8.0;
        let rect = Rect::from_min_size(pos2(content.center().x - w / 2.0, y), vec2(w, 64.0));
        egui::Area::new(Id::unique("apply_bar_area"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                ui.set_opacity(t);
                let painter = ui.painter();
                painter.add(
                    egui::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: p.shadow,
                    }
                    .as_shape(rect, CornerRadius::same(12)),
                );
                painter.rect(rect, 12.0, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
                let n = self.pending.len();
                let text = self.ta("tweaks.pending", &[("n", &n.to_string())]);
                painter.text(
                    rect.left_center() + vec2(20.0, 0.0),
                    Align2::LEFT_CENTER,
                    text,
                    theme::medium(14.0),
                    p.text,
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(rect.shrink2(vec2(12.0, 12.0)))
                        .layout(Layout::right_to_left(Align::Center)),
                );
                if widgets::button(&mut child, &self.t("tweaks.apply"), None, Kind::Primary, true, &p).clicked() {
                    self.apply_pending(now);
                }
                if widgets::button(&mut child, &self.t("tweaks.discard"), None, Kind::Ghost, true, &p).clicked() {
                    self.pending.clear();
                }
            });
    }

    fn buddy(&mut self, ctx: &egui::Context, content: Rect, _now: f64) {
        let size = vec2(96.0, 112.0);
        let rect = Rect::from_min_size(content.max - size - vec2(16.0, 0.0), size);
        let p = self.palette;
        let animate = self.settings.animations;
        // fade away when the pointer comes close, so Byte never hides controls
        let near = ctx
            .pointer_latest_pos()
            .map(|pos| rect.expand(40.0).contains(pos))
            .unwrap_or(false);
        let fade = ctx.animate_bool_with_time_and_easing(Id::unique("buddy_fade"), near, 0.2, anim::ease);
        egui::Area::new(Id::unique("buddy"))
            .order(egui::Order::Middle)
            .fixed_pos(rect.min)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(1.0 - 0.85 * fade);
                ui.allocate_exact_size(size, Sense::hover());
                self.mascot.paint(ui, rect, &p, animate, false);
            });
    }

    fn modals(&mut self, ctx: &egui::Context, now: f64) {
        let Some(modal) = self.modal.clone() else { return };
        let p = self.palette;
        let frame = Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(16))
            .inner_margin(Margin::same(24))
            .shadow(egui::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: p.shadow,
            });
        let mut close = false;
        egui::Modal::new(Id::unique("modal"))
            .frame(frame)
            .backdrop_color(alpha(Color32::BLACK, if p.dark { 0.6 } else { 0.3 }))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                match modal {
                    Modal::Danger { id, mut understood } => {
                        let Some(t) = catalog().get(&id) else {
                            close = true;
                            return;
                        };
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(112.0, 128.0), Sense::hover());
                            self.mascot.paint(ui, r, &p, self.settings.animations, false);
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(self.t("danger.confirm_title"))
                                        .font(theme::display(20.0))
                                        .color(p.text),
                                );
                                ui.add_space(4.0);
                                let name = self.t(&t.name_key());
                                widgets::text(
                                    ui,
                                    &self.ta("danger.confirm_text", &[("name", &name)]),
                                    theme::body(14.0),
                                    p.text_dim,
                                );
                            });
                        });
                        ui.add_space(16.0);
                        if widgets::check(ui, &mut understood, &self.t("danger.confirm_check"), &p).changed() {
                            self.modal = Some(Modal::Danger {
                                id: id.clone(),
                                understood,
                            });
                        }
                        ui.add_space(24.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button(ui, &self.t("danger.confirm"), None, Kind::Danger, understood, &p)
                                .clicked()
                            {
                                self.set_desired(t, true);
                                close = true;
                            }
                            if widgets::button(ui, &self.t("danger.cancel"), None, Kind::Ghost, true, &p).clicked() {
                                close = true;
                            }
                        });
                    }
                    Modal::Profile(profile) => {
                        let ids = fluff_core::profiles::profile_tweaks(catalog(), profile);
                        let todo: Vec<&Tweak> = ids
                            .iter()
                            .filter_map(|id| catalog().get(id))
                            .filter(|t| {
                                !self.is_applied(&t.id) && self.status(&t.id) != Some(&TweakStatus::Unsupported)
                            })
                            .collect();
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                            ui.painter()
                                .rect(r, 8.0, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
                            icons::paint(ui, profile.icon(), r.shrink(12.0), p.text_dim);
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(
                                    egui::RichText::new(self.t(&format!("profile.{}.name", profile.key())))
                                        .font(theme::display(20.0))
                                        .color(p.text),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        self.ta("profiles.will_change", &[("n", &todo.len().to_string())]),
                                    )
                                    .color(p.text_dim),
                                );
                            });
                        });
                        ui.add_space(16.0);
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            for t in &todo {
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 20.0), Sense::hover());
                                    widgets::status_dot(ui.painter(), r.center(), p.text_faint, false);
                                    ui.label(
                                        egui::RichText::new(self.t(&t.name_key()))
                                            .font(theme::body(14.0))
                                            .color(p.text),
                                    );
                                    if !t.reversible() {
                                        widgets::chip(ui, &p, &self.t("tweaks.irreversible"), p.danger, None);
                                    }
                                });
                            }
                        });
                        if todo.iter().any(|t| !t.reversible()) {
                            ui.add_space(8.0);
                            widgets::text(ui, &self.t("profiles.irreversible_note"), theme::body(13.0), p.danger);
                        }
                        ui.add_space(24.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button(
                                ui,
                                &self.t("profiles.apply"),
                                Some("check"),
                                Kind::Primary,
                                !todo.is_empty(),
                                &p,
                            )
                            .clicked()
                            {
                                let ids: Vec<String> = todo.iter().map(|t| t.id.clone()).collect();
                                for id in &ids {
                                    self.pending.remove(id);
                                }
                                let rp = self.settings.restore_point_before_apply;
                                self.send(Cmd::Apply { ids, restore_point: rp }, now);
                                close = true;
                            }
                            if widgets::button(ui, &self.t("danger.cancel"), None, Kind::Ghost, true, &p).clicked() {
                                close = true;
                            }
                        });
                    }
                    Modal::RevertAll => {
                        ui.label(
                            egui::RichText::new(self.t("backups.revert_all"))
                                .font(theme::display(20.0))
                                .color(p.text),
                        );
                        ui.add_space(8.0);
                        widgets::text(ui, &self.t("backups.revert_all_text"), theme::body(14.0), p.text_dim);
                        ui.add_space(24.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::button(ui, &self.t("backups.revert_all"), None, Kind::Danger, true, &p)
                                .clicked()
                            {
                                let ids: Vec<String> = self.backups.keys().rev().cloned().collect();
                                self.send(Cmd::Revert(ids), now);
                                close = true;
                            }
                            if widgets::button(ui, &self.t("danger.cancel"), None, Kind::Ghost, true, &p).clicked() {
                                close = true;
                            }
                        });
                    }
                }
            });
        if close {
            self.modal = None;
        }
    }

    fn busy_overlay(&mut self, ctx: &egui::Context, now: f64) {
        let Some(busy) = self.busy.clone() else { return };
        let p = self.palette;
        let screen = ctx.content_rect();
        let fade = anim::ease(anim::progress(now, busy.since, 0.3));
        egui::Area::new(Id::unique("busy"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (bg, _) = ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter().rect_filled(bg, 0.0, alpha(Color32::BLACK, 0.5 * fade));
                let card = Rect::from_center_size(screen.center(), vec2(440.0, 232.0));
                ui.painter()
                    .rect(card, 16.0, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
                let m = Rect::from_min_size(card.min + vec2(24.0, 24.0), vec2(128.0, 152.0));
                self.mascot.paint(ui, m, &p, true, false);
                let x = card.left() + 176.0;
                ui.painter().text(
                    pos2(x, card.top() + 48.0),
                    Align2::LEFT_CENTER,
                    self.t("mascot.working"),
                    theme::display(20.0),
                    p.text,
                );
                let current = catalog()
                    .get(&busy.current)
                    .map(|t| self.t(&t.name_key()))
                    .unwrap_or_default();
                let galley = ui
                    .painter()
                    .layout(current, theme::body(14.0), p.text_dim, card.right() - x - 24.0);
                ui.painter().galley(pos2(x, card.top() + 72.0), galley, p.text_dim);
                if busy.total > 0 {
                    ui.painter().text(
                        pos2(x, card.top() + 136.0),
                        Align2::LEFT_CENTER,
                        format!("{} / {}", busy.done, busy.total),
                        theme::mono(14.0),
                        p.text_dim,
                    );
                }
                let bar = Rect::from_min_size(
                    pos2(card.left() + 24.0, card.bottom() - 32.0),
                    vec2(card.width() - 48.0, 6.0),
                );
                let frac = if busy.total > 0 {
                    busy.done as f32 / busy.total as f32
                } else {
                    0.0
                };
                widgets::progress(ui.painter(), bar, frac, busy.total == 0, &p, now);
            });
        ctx.request_repaint();
    }
}

impl eframe::App for TunerApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.ui_root(ui);
    }

    fn on_exit(&mut self) {
        self.save_settings();
    }
}
