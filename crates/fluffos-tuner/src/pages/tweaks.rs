//! Category pages and search results: one panel per list, one row per
//! tweak, separated by hairlines. The paw toggle sits on the right.

use crate::anim;
use crate::app::TunerApp;
use crate::icons;
use crate::theme::{self, alpha, lerp_color};
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Frame, Id, Margin, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use fluff_core::{Category, Restart, Risk, Tweak, TweakStatus, catalog};

pub fn category(app: &mut TunerApp, ui: &mut Ui, cat: Category, now: f64) {
    let p = app.palette;
    if cat == Category::Security {
        danger_banner(app, ui);
        ui.add_space(16.0);
    }
    let (a, n) = app.category_counts(cat);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.ta(
                "tweaks.count",
                &[("applied", &a.to_string()), ("total", &n.to_string())],
            ))
            .font(theme::body(14.0))
            .color(p.text_dim),
        );
        ui.add_space(8.0);
        let (bar, _) = ui.allocate_exact_size(vec2(160.0, 4.0), Sense::hover());
        widgets::thin_progress(
            ui.painter(),
            bar,
            if n > 0 { a as f32 / n as f32 } else { 0.0 },
            p.accent,
            &p,
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if cat != Category::Security
                && cat != Category::Apps
                && widgets::button(ui, &app.t("tweaks.enable_safe"), Some("check"), Kind::Subtle, true, &p).clicked()
            {
                for t in catalog().by_category(cat).filter(|t| t.risk == Risk::Safe) {
                    if app.status(&t.id) != Some(&TweakStatus::Unsupported) {
                        app.set_desired(t, true);
                    }
                }
            }
        });
    });
    ui.add_space(12.0);
    let list: Vec<&'static Tweak> = catalog().by_category(cat).collect();
    tweak_list(app, ui, Id::unique(("list", cat.key())), &list, now);
}

pub fn search(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let q = app.search.trim().to_lowercase();
    let found: Vec<&'static Tweak> = catalog()
        .tweaks
        .iter()
        .filter(|t| {
            if t.category == Category::Security && !app.settings.show_danger_zone {
                return false;
            }
            let name = app.t(&t.name_key()).to_lowercase();
            let desc = app.t(&t.desc_key()).to_lowercase();
            name.contains(&q) || desc.contains(&q) || t.id.contains(&q)
        })
        .collect();
    if found.is_empty() {
        ui.add_space(32.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(120.0, 136.0), Sense::hover());
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, false);
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(app.t("tweaks.nothing_found"))
                    .font(theme::body(14.0))
                    .color(p.text_dim),
            );
        });
        return;
    }
    for cat in Category::ALL {
        let group: Vec<&'static Tweak> = found.iter().copied().filter(|t| t.category == cat).collect();
        if group.is_empty() {
            continue;
        }
        widgets::heading(ui, &app.t(&format!("cat.{}.name", cat.key())), &p);
        ui.add_space(8.0);
        tweak_list(app, ui, Id::unique(("search", cat.key())), &group, now);
        ui.add_space(24.0);
    }
}

fn tweak_list(app: &mut TunerApp, ui: &mut Ui, id: Id, list: &[&'static Tweak], now: f64) {
    let p = app.palette;
    widgets::panel(ui, id, &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, t) in list.iter().enumerate() {
            if i > 0 {
                widgets::separator(ui, &p);
            }
            tweak_row(app, ui, t, now);
        }
    });
}

fn danger_banner(app: &TunerApp, ui: &mut Ui) {
    let p = app.palette;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    let banner = app.t("danger.banner");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &banner));
    let painter = ui.painter();
    painter.rect(
        r,
        8.0,
        alpha(p.danger, 0.06),
        Stroke::new(1.0, alpha(p.danger, 0.3)),
        egui::StrokeKind::Inside,
    );
    icons::paint(
        ui,
        "danger",
        Rect::from_min_size(r.left_center() + vec2(16.0, -8.0), Vec2::splat(16.0)),
        p.danger,
    );
    let galley = ui.painter().layout(banner, theme::body(14.0), p.text, r.width() - 64.0);
    ui.painter().galley(
        pos2(r.left() + 44.0, r.center().y - galley.size().y / 2.0),
        galley,
        p.text,
    );
}

fn status_color(app: &TunerApp, s: Option<&TweakStatus>) -> egui::Color32 {
    let p = app.palette;
    match s {
        Some(TweakStatus::Applied) => p.accent,
        Some(TweakStatus::Partial | TweakStatus::Unknown(_)) => p.warning,
        _ => p.text_faint,
    }
}

fn tweak_row(app: &mut TunerApp, ui: &mut Ui, t: &'static Tweak, now: f64) {
    let p = app.palette;
    let status = app.status(&t.id).cloned();
    let applied = status.as_ref().is_some_and(TweakStatus::is_applied);
    let unsupported = status == Some(TweakStatus::Unsupported);
    let effective = app.effective(&t.id);
    let pending = app.pending.contains_key(&t.id);
    let expanded = app.expanded.contains(&t.id);
    let name = app.t(&t.name_key());
    let desc = app.t(&t.desc_key());

    // the row is a click target behind its content (expands the details)
    let id = Id::unique(("tweak", &t.id));
    let prev: Option<Rect> = ui.ctx().data(|d| d.get_temp(id.with("rect")));
    let row_resp = prev.map(|r| ui.interact(r, id, Sense::click()));
    let hovered = prev.is_some_and(|r| ui.rect_contains_pointer(r));
    let h = ui
        .ctx()
        .animate_bool_with_time_and_easing(id.with("h"), hovered, widgets::FAST, anim::ease);
    let bg_idx = ui.painter().add(egui::Shape::Noop);

    let mut toggled = false;
    let frame = Frame::new().inner_margin(Margin::symmetric(20, 16));
    let inner = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if unsupported {
            ui.set_opacity(0.5);
        }
        ui.horizontal(|ui| {
            let (dot, _) = ui.allocate_exact_size(vec2(12.0, 20.0), Sense::hover());
            widgets::status_dot(ui.painter(), dot.center(), status_color(app, status.as_ref()), applied);
            ui.add_space(8.0);
            let right_w = 232.0;
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - right_w).max(160.0));
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(egui::RichText::new(&name).font(theme::medium(15.0)).color(p.text));
                widgets::text(ui, &desc, theme::body(13.0), p.text_dim);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if widgets::toggle(ui, effective, pending, !unsupported && app.busy.is_none(), &p, &name).clicked() {
                    toggled = true;
                }
                ui.add_space(8.0);
                if unsupported {
                    widgets::chip(ui, &p, &app.t("status.unsupported"), p.text_faint, None);
                } else if t.risk != Risk::Safe && t.category != Category::Security {
                    // inside the danger zone the page itself says it
                    widgets::chip(ui, &p, &app.t(&format!("risk.{}", t.risk.key())), p.risk(t.risk), None);
                }
                if !t.reversible() {
                    widgets::marker(ui, "lock", p.danger, &app.t("tweaks.irreversible"));
                }
                match t.restart {
                    Restart::Reboot => {
                        widgets::marker(ui, "reboot", p.text_faint, &app.t("tweaks.reboot"));
                    }
                    Restart::Explorer => {
                        widgets::marker(ui, "folder", p.text_faint, &app.t("tweaks.explorer"));
                    }
                    Restart::None => {}
                }
                if t.needs_admin() {
                    widgets::marker(ui, "admin", p.text_faint, &app.t("tweaks.admin"));
                }
            });
        });
        let open = ui
            .ctx()
            .animate_bool_with_time_and_easing(id.with("open"), expanded, 0.2, anim::ease);
        if open > 0.0 {
            ui.add_space(12.0 * open);
            ui.set_opacity(open);
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(
                        egui::RichText::new(app.t("tweaks.technical"))
                            .font(theme::body(12.0))
                            .color(p.text_faint),
                    );
                    for a in &t.actions {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(a.describe())
                                    .font(theme::mono(12.0))
                                    .color(p.text_dim),
                            )
                            .wrap(),
                        );
                    }
                    if t.min_build > 22000 {
                        ui.label(
                            egui::RichText::new(app.ta("tweaks.min_build", &[("build", &t.min_build.to_string())]))
                                .font(theme::body(12.0))
                                .color(p.text_faint),
                        );
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let idle = app.busy.is_none();
                        let has_backup = app.backups.contains_key(&t.id);
                        if has_backup
                            && widgets::button(ui, &app.t("tweaks.revert"), Some("revert"), Kind::Ghost, idle, &p)
                                .clicked()
                        {
                            app.send(Cmd::Revert(vec![t.id.clone()]), now);
                        }
                        if widgets::button(
                            ui,
                            &app.t("tweaks.reset"),
                            Some("reset"),
                            Kind::Subtle,
                            idle && t.reversible(),
                            &p,
                        )
                        .clicked()
                        {
                            app.send(Cmd::Reset(vec![t.id.clone()]), now);
                        }
                        if has_backup {
                            widgets::chip(ui, &p, &app.t("tweaks.has_backup"), p.text_faint, Some("backups"));
                        }
                    });
                });
            });
        }
    });
    let rect = inner.response.rect;
    ui.ctx().data_mut(|d| d.insert_temp(id.with("rect"), rect));
    // hover surface step and the pending / dangerous strap on the left edge
    let mut shapes = Vec::new();
    if h > 0.0 {
        shapes.push(egui::Shape::rect_filled(
            rect.shrink(4.0),
            8.0,
            alpha(lerp_color(p.surface, p.surface2, 0.7), h),
        ));
    }
    // the strap marks only what is about to change
    let strap = pending.then_some(p.lilac);
    if let Some(c) = strap {
        shapes.push(egui::Shape::rect_filled(
            Rect::from_min_max(
                pos2(rect.left(), rect.top() + 12.0),
                pos2(rect.left() + 2.0, rect.bottom() - 12.0),
            ),
            1.0,
            c,
        ));
    }
    ui.painter().set(bg_idx, egui::Shape::Vec(shapes));

    if toggled {
        app.request_toggle(t);
    } else if row_resp.is_some_and(|r| r.clicked()) {
        if expanded {
            app.expanded.remove(&t.id);
        } else {
            app.expanded.insert(t.id.clone());
        }
    }
}
