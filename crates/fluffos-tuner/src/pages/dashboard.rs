//! Home. The bright moment is Byte on her stage; everything else is quiet:
//! the state of the PC as the headline, one main chart, figures in a list.

use crate::app::{Page, TunerApp};
use crate::charts;
use crate::icons;
use crate::monitor::HISTORY;
use crate::theme::{self, lerp_color};
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Align2, Frame, Id, Margin, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use fluff_core::profiles::ProfileId;
use fluff_core::{Category, catalog};

fn gb(bytes: u64) -> f64 {
    bytes as f64 / 1024.0 / 1024.0 / 1024.0
}

/// Splits the width into a wide and a narrow column (2/3 + 1/3);
/// `f` gets `true` for the wide one.
fn split(ui: &mut Ui, gap: f32, mut f: impl FnMut(bool, &mut Ui)) {
    let total = ui.available_width();
    let w1 = ((total - gap) * 2.0 / 3.0).floor();
    let w2 = total - gap - w1;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (wide, w) in [(true, w1), (false, w2)] {
            ui.vertical(|ui| {
                ui.set_width(w);
                f(wide, ui);
            });
        }
    });
}

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let snap = app.monitor.snapshot();
    let last = snap.last();

    // ---------------------------------------------------------------- hero
    widgets::card(ui, Id::unique("hero"), &p, false, None, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            // Byte's stage: a lighter neutral alcove so her black fur reads
            let (stage, _) = ui.allocate_exact_size(vec2(208.0, 232.0), Sense::hover());
            // radius 8 inside the card's 12 (nested radii shrink inwards)
            let fill = lerp_color(p.surface2, p.text, if p.dark { 0.03 } else { 0.0 });
            ui.painter()
                .rect(stage, 8.0, fill, Stroke::new(1.0, p.border), StrokeKind::Inside);
            if app.settings.show_mascot {
                let animate = app.settings.animations;
                app.mascot.paint(ui, stage.shrink2(vec2(12.0, 8.0)), &p, animate, true);
            }
            ui.add_space(32.0);
            ui.vertical(|ui| {
                ui.set_max_width(520.0);
                ui.add_space(24.0);
                let (applied, total) = app.recommended_score();
                let target = if total > 0 { applied as f32 / total as f32 } else { 0.0 };
                widgets::text(
                    ui,
                    &app.ta(
                        "dash.headline",
                        &[("applied", &applied.to_string()), ("total", &total.to_string())],
                    ),
                    theme::display(28.0),
                    p.text,
                );
                ui.add_space(12.0);
                let shown = ui.ctx().animate_value_with_time(Id::unique("score"), target, 0.5);
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width().min(360.0), 6.0), Sense::hover());
                widgets::progress(ui.painter(), bar, shown, false, &p, now);
                ui.add_space(16.0);
                widgets::text(ui, &app.t("dash.hello_sub"), theme::body(16.0), p.text_dim);
                ui.add_space(4.0);
                let tip = app.t(&format!("mascot.tip_{}", 1 + ((now / 8.0) as usize) % 4));
                widgets::text(ui, &tip, theme::body(13.0), p.text_faint);
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    if widgets::button(
                        ui,
                        &app.t("dash.apply_recommended"),
                        None,
                        Kind::Primary,
                        app.busy.is_none() && applied < total,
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
                });
            });
        });
    });
    ui.add_space(32.0);

    // ---------------------------------------------------------------- monitoring
    widgets::heading(ui, &app.t("dash.live"), &p);
    ui.add_space(12.0);
    split(ui, 16.0, |wide, ui| {
        if wide {
            widgets::card(ui, Id::unique("cpu_chart"), &p, false, None, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(app.t("dash.cpu_chart"))
                                .font(theme::body(14.0))
                                .color(p.text_dim),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", last.cpu))
                                .font(theme::mono(28.0))
                                .color(p.text),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        ui.label(
                            egui::RichText::new(app.t("dash.chart_span"))
                                .font(theme::body(12.0))
                                .color(p.text_faint),
                        );
                    });
                });
                ui.add_space(16.0);
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 192.0), Sense::hover());
                let plot = Rect::from_min_max(r.min + vec2(40.0, 0.0), r.max - vec2(0.0, 20.0));
                charts::grid(ui.painter(), plot, &p);
                for (k, label) in [(0.0, "100%"), (0.5, "50%"), (1.0, "0%")] {
                    ui.painter().text(
                        pos2(r.left(), plot.top() + plot.height() * k),
                        Align2::LEFT_CENTER,
                        label,
                        theme::mono(12.0),
                        p.text_faint,
                    );
                }
                ui.painter().text(
                    plot.left_bottom() + vec2(0.0, 6.0),
                    Align2::LEFT_TOP,
                    app.t("dash.minute_ago"),
                    theme::mono(12.0),
                    p.text_faint,
                );
                ui.painter().text(
                    plot.right_bottom() + vec2(0.0, 6.0),
                    Align2::RIGHT_TOP,
                    app.t("dash.now"),
                    theme::mono(12.0),
                    p.text_faint,
                );
                charts::area(
                    ui.painter(),
                    plot,
                    &snap.series(|s| s.cpu / 100.0),
                    HISTORY,
                    snap.scroll,
                    p.accent,
                );
            });
        } else {
            let mut rows: Vec<(String, String)> = vec![
                (
                    app.t("dash.ram"),
                    format!("{:.1} / {:.0} GB", gb(last.ram_used), gb(last.ram_total)),
                ),
                (app.t("dash.down"), charts::rate(last.rx)),
                (app.t("dash.up"), charts::rate(last.tx)),
                (
                    app.t("dash.disk"),
                    format!("{:.0} / {:.0} GB", gb(snap.disk_used), gb(snap.disk_total)),
                ),
            ];
            if let Some(g) = last.gpu {
                rows.insert(1, (app.t("dash.gpu"), format!("{g:.0}%")));
            }
            widgets::panel(ui, Id::unique("stats"), &p, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, (k, v)) in rows.iter().enumerate() {
                    if i > 0 {
                        widgets::separator(ui, &p);
                    }
                    Frame::new().inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(k).font(theme::body(14.0)).color(p.text_dim));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(v).font(theme::mono(14.0)).color(p.text));
                            });
                        });
                    });
                }
            });
        }
    });
    ui.add_space(32.0);

    // ---------------------------------------------------------------- system + coverage
    split(ui, 16.0, |wide, ui| {
        if wide {
            widgets::heading(ui, &app.t("dash.coverage"), &p);
            ui.add_space(12.0);
            widgets::panel(ui, Id::unique("coverage"), &p, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut first = true;
                for cat in Category::ALL {
                    if cat == Category::Security && !app.settings.show_danger_zone {
                        continue;
                    }
                    if !first {
                        widgets::separator(ui, &p);
                    }
                    first = false;
                    let (a, n) = app.category_counts(cat);
                    let name = app.t(&format!("cat.{}.name", cat.key()));
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, format!("{name} {a}/{n}")));
                    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), widgets::FAST);
                    if h > 0.0 {
                        ui.painter()
                            .rect_filled(r.shrink(4.0), 8.0, theme::alpha(p.surface2, h * 0.7));
                    }
                    icons::paint(
                        ui,
                        icons::category(cat),
                        Rect::from_min_size(r.left_center() + vec2(20.0, -8.0), Vec2::splat(16.0)),
                        p.text_faint,
                    );
                    ui.painter().text(
                        r.left_center() + vec2(48.0, 0.0),
                        Align2::LEFT_CENTER,
                        &name,
                        theme::body(14.0),
                        p.text,
                    );
                    let bar =
                        Rect::from_min_size(pos2(r.left() + 232.0, r.center().y - 2.0), vec2(r.width() - 320.0, 4.0));
                    let frac = if n > 0 { a as f32 / n as f32 } else { 0.0 };
                    widgets::thin_progress(ui.painter(), bar, frac, p.text_faint, &p);
                    ui.painter().text(
                        r.right_center() - vec2(20.0, 0.0),
                        Align2::RIGHT_CENTER,
                        format!("{a}/{n}"),
                        theme::mono(12.0),
                        p.text_dim,
                    );
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.go(Page::Category(cat), now);
                    }
                }
            });
        } else {
            widgets::heading(ui, &app.t("dash.system_info"), &p);
            ui.add_space(12.0);
            let uptime = app.ta(
                "dash.uptime_value",
                &[
                    ("h", &(snap.uptime / 3600).to_string()),
                    ("m", &format!("{:02}", (snap.uptime % 3600) / 60)),
                ],
            );
            let rows: Vec<(String, String)> = vec![
                (
                    app.t("dash.os"),
                    if app.info.os.is_empty() {
                        "—".into()
                    } else {
                        app.info.os.clone()
                    },
                ),
                (app.t("dash.cpu"), snap.cpu_name.clone()),
                (app.t("dash.threads_label"), snap.threads.to_string()),
                (
                    app.t("dash.gpu"),
                    app.info.gpus.first().cloned().unwrap_or_else(|| "—".into()),
                ),
                (app.t("dash.ram"), format!("{:.0} GB", gb(last.ram_total))),
                (app.t("dash.uptime"), uptime),
                (
                    app.t("dash.applied_total"),
                    format!(
                        "{} / {}",
                        app.statuses.values().filter(|s| s.is_applied()).count(),
                        catalog().len()
                    ),
                ),
            ];
            widgets::panel(ui, Id::unique("sysinfo"), &p, |ui| {
                Frame::new().inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 12.0;
                    for (k, v) in rows {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(egui::RichText::new(k).font(theme::body(12.0)).color(p.text_faint));
                            ui.add(
                                egui::Label::new(egui::RichText::new(v).font(theme::body(14.0)).color(p.text))
                                    .truncate(),
                            );
                        });
                    }
                });
            });
        }
    });
}
