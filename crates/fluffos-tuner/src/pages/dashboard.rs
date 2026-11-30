//! Home: hero with Byte, optimization score, live charts, system info and
//! category coverage.

use super::columns;
use crate::app::{Page, TunerApp};
use crate::charts;
use crate::icons;
use crate::monitor::HISTORY;
use crate::theme::{self, alpha};
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Align2, Id, Rect, Sense, Ui, Vec2, pos2, vec2};
use fluff_core::profiles::ProfileId;
use fluff_core::{Category, catalog};

fn gb(bytes: u64) -> f64 {
    bytes as f64 / 1024.0 / 1024.0 / 1024.0
}

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let snap = app.monitor.snapshot();

    // ---------------------------------------------------------------- hero
    widgets::card(ui, Id::unique("hero"), &p, false, None, |ui| {
        ui.set_min_height(206.0);
        ui.horizontal(|ui| {
            let (m, _) = ui.allocate_exact_size(vec2(180.0, 200.0), Sense::hover());
            if app.settings.show_mascot {
                let animate = app.settings.animations;
                app.mascot.paint(ui, m, &p, animate, true);
            }
            ui.add_space(8.0);
            let ring_w = 190.0;
            ui.vertical(|ui| {
                ui.set_width(ui.available_width() - ring_w);
                ui.add_space(14.0);
                ui.label(
                    egui::RichText::new(app.t("dash.hello"))
                        .font(theme::display(28.0))
                        .color(p.text),
                );
                ui.add_space(2.0);
                widgets::text(ui, &app.t("dash.hello_sub"), theme::body(15.0), p.text_dim);
                ui.add_space(6.0);
                let tip = app.t(&format!("mascot.tip_{}", 1 + ((now / 8.0) as usize) % 4));
                widgets::text(ui, &tip, theme::body(12.5), p.text_faint);
                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    if widgets::button(
                        ui,
                        &app.t("dash.apply_recommended"),
                        Some("sparkle"),
                        Kind::Primary,
                        app.busy.is_none(),
                        &p,
                    )
                    .clicked()
                    {
                        app.modal = Some(crate::app::Modal::Profile(ProfileId::Recommended));
                    }
                    if widgets::button(ui, &app.t("dash.restore_point"), Some("flag"), Kind::Ghost, true, &p).clicked()
                    {
                        app.worker.send(Cmd::RestorePoint);
                    }
                    if widgets::button(ui, &app.t("dash.clean_disk"), Some("cleanup"), Kind::Ghost, true, &p).clicked()
                    {
                        app.go(Page::Cleanup, now);
                    }
                });
            });
            // score ring
            let (r, _) = ui.allocate_exact_size(vec2(ring_w, 200.0), Sense::hover());
            let (applied, total) = app.recommended_score();
            let target = if total > 0 { applied as f32 / total as f32 } else { 0.0 };
            let shown = ui.ctx().animate_value_with_time(Id::unique("score"), target, 1.2);
            let c = r.center();
            crate::background::glow(ui.painter(), c, 90.0, alpha(p.accent, 0.10));
            charts::led_ring(ui.painter(), c, 70.0, shown, &p, now);
            ui.painter().text(
                c - vec2(0.0, 8.0),
                Align2::CENTER_CENTER,
                format!("{:.0}%", shown * 100.0),
                theme::display(30.0),
                p.text,
            );
            ui.painter().text(
                c + vec2(0.0, 18.0),
                Align2::CENTER_CENTER,
                app.t("dash.score"),
                theme::bold(11.5),
                p.text_dim,
            );
            ui.painter().text(
                pos2(c.x, r.bottom() - 4.0),
                Align2::CENTER_BOTTOM,
                app.ta(
                    "dash.score_hint",
                    &[("applied", &applied.to_string()), ("total", &total.to_string())],
                ),
                theme::body(11.0),
                p.text_faint,
            );
        });
    });
    ui.add_space(14.0);

    // ---------------------------------------------------------------- live
    widgets::heading(ui, &app.t("dash.live"), &p);
    ui.add_space(6.0);
    let last = snap.last();
    let cols = if ui.available_width() > 900.0 { 4 } else { 2 };
    let cards: Vec<(&str, String, String, Vec<f32>, egui::Color32)> = {
        let ram_frac = |s: &crate::monitor::Sample| {
            if s.ram_total > 0 {
                s.ram_used as f32 / s.ram_total as f32
            } else {
                0.0
            }
        };
        let max_rx = snap
            .history
            .iter()
            .map(|s| s.rx.max(s.tx))
            .fold(64.0 * 1024.0, f64::max);
        let mut v = vec![
            (
                "cpu",
                app.t("dash.cpu"),
                format!("{:.0}%", last.cpu),
                snap.series(|s| s.cpu / 100.0),
                p.accent_hi,
            ),
            (
                "ram",
                app.t("dash.ram"),
                format!("{:.1} / {:.0} GB", gb(last.ram_used), gb(last.ram_total)),
                snap.series(ram_frac),
                p.glow,
            ),
            (
                "network",
                app.t("dash.net"),
                format!("↓ {}", charts::rate(last.rx)),
                snap.series(|s| (s.rx / max_rx) as f32),
                p.success,
            ),
        ];
        match last.gpu {
            Some(g) => v.push((
                "gpu",
                app.t("dash.gpu"),
                format!("{g:.0}%"),
                snap.series(|s| s.gpu.unwrap_or(0.0) / 100.0),
                p.warning,
            )),
            None => v.push((
                "disk",
                app.t("dash.disk"),
                format!("{:.0} / {:.0} GB", gb(snap.disk_used), gb(snap.disk_total)),
                vec![],
                p.warning,
            )),
        }
        v
    };
    for chunk in cards.chunks(cols) {
        columns(ui, chunk.len(), 12.0, |i, ui| {
            let (icon, title, value, series, color) = &chunk[i];
            widgets::card(ui, Id::unique(("stat", *icon)), &p, false, None, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    ui.painter().rect_filled(r, 9.0, alpha(*color, 0.14));
                    icons::paint(ui, icon, r.shrink(5.0), *color);
                    ui.label(egui::RichText::new(title).font(theme::bold(13.0)).color(p.text_dim));
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(value).font(theme::mono(19.0)).color(p.text));
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
                charts::grid(ui.painter(), r, &p);
                if series.is_empty() {
                    let frac = if snap.disk_total > 0 {
                        snap.disk_used as f32 / snap.disk_total as f32
                    } else {
                        0.0
                    };
                    let bar = Rect::from_min_size(pos2(r.left(), r.center().y - 6.0), vec2(r.width(), 12.0));
                    widgets::led_bar(ui.painter(), bar, frac, false, &p, now);
                } else {
                    charts::area(ui.painter(), r, series, HISTORY, snap.scroll, *color);
                }
            });
        });
        ui.add_space(12.0);
    }

    // ---------------------------------------------------------------- info + categories
    columns(ui, 2, 12.0, |i, ui| {
        if i == 0 {
            widgets::card(ui, Id::unique("sysinfo"), &p, false, None, |ui| {
                widgets::heading(ui, &app.t("dash.system_info"), &p);
                ui.add_space(8.0);
                let uptime = format!("{}h {:02}m", snap.uptime / 3600, (snap.uptime % 3600) / 60);
                let rows: Vec<(&str, String, String)> = vec![
                    (
                        "visor",
                        app.t("dash.os"),
                        if app.info.os.is_empty() {
                            "—".into()
                        } else {
                            app.info.os.clone()
                        },
                    ),
                    (
                        "cpu",
                        app.t("dash.cpu"),
                        format!(
                            "{} · {}",
                            snap.cpu_name,
                            app.ta("dash.threads", &[("n", &snap.threads.to_string())])
                        ),
                    ),
                    (
                        "gpu",
                        app.t("dash.gpu"),
                        app.info.gpus.first().cloned().unwrap_or_else(|| "—".into()),
                    ),
                    ("ram", app.t("dash.ram"), format!("{:.0} GB", gb(last.ram_total))),
                    ("clock", app.t("dash.uptime"), uptime),
                    (
                        "check",
                        app.t("dash.applied_total"),
                        format!(
                            "{} / {}",
                            app.statuses.values().filter(|s| s.is_applied()).count(),
                            catalog().len()
                        ),
                    ),
                ];
                for (icon, k, v) in rows {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                        icons::paint(ui, icon, r, p.accent_hi);
                        ui.label(egui::RichText::new(k).font(theme::bold(13.0)).color(p.text_dim));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(egui::RichText::new(v).font(theme::body(13.0)).color(p.text))
                                    .truncate(),
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            });
        } else {
            widgets::card(ui, Id::unique("cats"), &p, false, None, |ui| {
                widgets::heading(ui, &app.t("nav.section_tweaks"), &p);
                ui.add_space(8.0);
                for cat in Category::ALL {
                    if cat == Category::Security && !app.settings.show_danger_zone {
                        continue;
                    }
                    let (a, n) = app.category_counts(cat);
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                    let name = app.t(&format!("cat.{}.name", cat.key()));
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, format!("{name} {a}/{n}")));
                    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.1);
                    let color = if cat == Category::Security {
                        p.danger
                    } else {
                        p.accent_hi
                    };
                    icons::paint(
                        ui,
                        icons::category(cat),
                        Rect::from_min_size(r.left_center() - vec2(0.0, 8.0), Vec2::splat(16.0)),
                        color,
                    );
                    ui.painter().text(
                        r.left_center() + vec2(24.0 + h * 3.0, 0.0),
                        Align2::LEFT_CENTER,
                        &name,
                        theme::body(13.0),
                        p.text,
                    );
                    let bar =
                        Rect::from_min_size(pos2(r.left() + 170.0, r.center().y - 3.0), vec2(r.width() - 220.0, 6.0));
                    let frac = if n > 0 { a as f32 / n as f32 } else { 0.0 };
                    widgets::thin_progress(ui.painter(), bar, frac, color, &p);
                    ui.painter().text(
                        r.right_center(),
                        Align2::RIGHT_CENTER,
                        format!("{a}/{n}"),
                        theme::mono(11.5),
                        p.text_dim,
                    );
                    if resp.clicked() {
                        app.go(Page::Category(cat), now);
                    }
                    ui.add_space(2.0);
                }
            });
        }
    });
}
