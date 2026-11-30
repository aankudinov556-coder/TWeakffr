//! Category pages and search results: tweak cards with visor toggles.

use crate::anim;
use crate::app::TunerApp;
use crate::icons;
use crate::theme::{self, alpha};
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Id, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use fluff_core::{Category, Restart, Risk, Tweak, TweakStatus, catalog};

pub fn category(app: &mut TunerApp, ui: &mut Ui, cat: Category, now: f64) {
    let p = app.palette;
    if cat == Category::Security {
        danger_banner(app, ui, now);
        ui.add_space(12.0);
    }
    let (a, n) = app.category_counts(cat);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.ta(
                "tweaks.count",
                &[("applied", &a.to_string()), ("total", &n.to_string())],
            ))
            .font(theme::bold(13.0))
            .color(p.text_dim),
        );
        let bar = ui.allocate_exact_size(vec2(160.0, 6.0), Sense::hover()).0;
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
    ui.add_space(10.0);
    let list: Vec<&'static Tweak> = catalog().by_category(cat).collect();
    for (i, t) in list.into_iter().enumerate() {
        tweak_card(app, ui, t, i, now);
        ui.add_space(8.0);
    }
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
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(120.0, 130.0), Sense::hover());
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, false);
            ui.label(
                egui::RichText::new(app.t("tweaks.nothing_found"))
                    .font(theme::body(15.0))
                    .color(p.text_dim),
            );
        });
        return;
    }
    let mut last_cat = None;
    for (i, t) in found.into_iter().enumerate() {
        if last_cat != Some(t.category) {
            last_cat = Some(t.category);
            ui.add_space(6.0);
            widgets::heading(ui, &app.t(&format!("cat.{}.name", t.category.key())), &p);
            ui.add_space(4.0);
        }
        tweak_card(app, ui, t, i, now);
        ui.add_space(8.0);
    }
}

fn danger_banner(app: &TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
    let banner = app.t("danger.banner");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &banner));
    let painter = ui.painter().with_clip_rect(r);
    painter.rect_filled(r, 14.0, alpha(p.danger, 0.10));
    // scrolling hazard stripes along the top edge
    let shift = if app.settings.animations {
        ((now * 18.0) % 24.0) as f32
    } else {
        0.0
    };
    let stripe_h = 6.0;
    let mut x = r.left() - 24.0 + shift;
    while x < r.right() {
        let poly = vec![
            pos2(x, r.top() + stripe_h),
            pos2(x + 8.0, r.top()),
            pos2(x + 16.0, r.top()),
            pos2(x + 8.0, r.top() + stripe_h),
        ];
        painter.add(egui::Shape::convex_polygon(poly, alpha(p.danger, 0.5), Stroke::NONE));
        x += 24.0;
    }
    painter.rect_stroke(
        r,
        14.0,
        Stroke::new(1.0, alpha(p.danger, 0.4)),
        egui::StrokeKind::Inside,
    );
    icons::paint(
        ui,
        "danger",
        Rect::from_min_size(r.left_center() + vec2(16.0, -9.0), Vec2::splat(20.0)),
        p.danger,
    );
    let galley = ui
        .painter()
        .layout(app.t("danger.banner"), theme::bold(13.5), p.text, r.width() - 70.0);
    ui.painter().galley(
        pos2(r.left() + 48.0, r.center().y - galley.size().y / 2.0 + 2.0),
        galley,
        p.text,
    );
}

fn status_text(app: &TunerApp, s: Option<&TweakStatus>) -> (String, egui::Color32) {
    let p = app.palette;
    match s {
        None => (app.t("status.scanning"), p.text_faint),
        Some(TweakStatus::Applied) => (app.t("status.applied"), p.success),
        Some(TweakStatus::NotApplied) => (app.t("status.not_applied"), p.text_faint),
        Some(TweakStatus::Partial) => (app.t("status.partial"), p.warning),
        Some(TweakStatus::Unsupported) => (app.t("status.unsupported"), p.text_faint),
        Some(TweakStatus::Unknown(_)) => (app.t("status.unknown"), p.warning),
    }
}

pub fn tweak_card(app: &mut TunerApp, ui: &mut Ui, t: &'static Tweak, index: usize, now: f64) {
    let p = app.palette;
    let status = app.status(&t.id).cloned();
    let applied = status.as_ref().is_some_and(TweakStatus::is_applied);
    let unsupported = status == Some(TweakStatus::Unsupported);
    let effective = app.effective(&t.id);
    let pending = app.pending.contains_key(&t.id);
    let expanded = app.expanded.contains(&t.id);
    let name = app.t(&t.name_key());
    let desc = app.t(&t.desc_key());

    // staggered entrance
    let since = ui
        .ctx()
        .data(|d| d.get_temp::<f64>(Id::unique(("card_seen", &t.id))))
        .unwrap_or_else(|| {
            ui.ctx()
                .data_mut(|d| d.insert_temp(Id::unique(("card_seen", &t.id)), now));
            now
        });
    let enter = if app.settings.animations {
        anim::ease_out(anim::progress(now, since + index.min(12) as f64 * 0.03, 0.35))
    } else {
        1.0
    };
    if enter < 1.0 {
        ui.ctx().request_repaint();
    }
    ui.add_space((1.0 - enter) * 10.0);

    let accent = match (pending, t.risk) {
        (true, _) => Some(p.glow),
        (false, Risk::Dangerous) => Some(p.danger),
        _ => None,
    };
    let mut toggled = false;
    let card = widgets::card(ui, Id::unique(("tweak", &t.id)), &p, true, accent, |ui| {
        ui.set_opacity(if unsupported { 0.55 } else { enter });
        ui.horizontal(|ui| {
            // status LED
            let (led, _) = ui.allocate_exact_size(vec2(16.0, 36.0), Sense::hover());
            let (_, color) = status_text(app, status.as_ref());
            widgets::status_led(
                ui.painter(),
                led.center(),
                if applied { p.success } else { color },
                applied,
                now,
            );
            let right_w = 250.0;
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - right_w).max(160.0));
                ui.label(egui::RichText::new(&name).font(theme::bold(15.0)).color(p.text));
                widgets::text(ui, &desc, theme::body(13.0), p.text_dim);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let resp = widgets::toggle(ui, effective, pending, !unsupported && app.busy.is_none(), &p, &name);
                if resp.clicked() {
                    toggled = true;
                }
                ui.add_space(4.0);
                if unsupported {
                    widgets::chip(ui, &app.t("status.unsupported"), p.text_faint, None);
                } else {
                    widgets::chip(ui, &app.t(&format!("risk.{}", t.risk.key())), p.risk(t.risk), None);
                }
                if !t.reversible() {
                    widgets::marker(ui, "lock", p.danger, &app.t("tweaks.irreversible"));
                }
                match t.restart {
                    Restart::Reboot => {
                        widgets::marker(ui, "reboot", p.warning, &app.t("tweaks.reboot"));
                    }
                    Restart::Explorer => {
                        widgets::marker(ui, "folder", p.accent_hi, &app.t("tweaks.explorer"));
                    }
                    Restart::None => {}
                }
                if t.needs_admin() {
                    widgets::marker(ui, "admin", p.text_faint, &app.t("tweaks.admin"));
                }
            });
        });
        // details
        let open = ui
            .ctx()
            .animate_bool_with_time(Id::unique(("open", &t.id)), expanded, 0.2);
        if open > 0.0 {
            ui.add_space(8.0 * open);
            let (sep, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter()
                .hline(sep.x_range(), sep.center().y, Stroke::new(1.0, alpha(p.border, open)));
            ui.add_space(8.0 * open);
            ui.set_opacity(open);
            ui.label(
                egui::RichText::new(app.t("tweaks.technical"))
                    .font(theme::bold(12.0))
                    .color(p.text_faint),
            );
            for a in &t.actions {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("› {}", a.describe()))
                            .font(theme::mono(11.5))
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
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let has_backup = app.backups.contains_key(&t.id);
                if has_backup {
                    widgets::chip(ui, &app.t("tweaks.has_backup"), p.success, Some("backups"));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let idle = app.busy.is_none();
                    if widgets::button(
                        ui,
                        &app.t("tweaks.reset"),
                        Some("reset"),
                        Kind::Ghost,
                        idle && t.reversible(),
                        &p,
                    )
                    .clicked()
                    {
                        app.send(Cmd::Reset(vec![t.id.clone()]), now);
                    }
                    if has_backup
                        && widgets::button(ui, &app.t("tweaks.revert"), Some("revert"), Kind::Subtle, idle, &p)
                            .clicked()
                    {
                        app.send(Cmd::Revert(vec![t.id.clone()]), now);
                    }
                });
            });
        }
    });
    if toggled {
        app.request_toggle(t);
    } else if card.response.clicked() {
        if expanded {
            app.expanded.remove(&t.id);
        } else {
            app.expanded.insert(t.id.clone());
        }
    }
}
