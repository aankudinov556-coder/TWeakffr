//! Disk cleanup: the found size is the headline, the targets are one list
//! with a checkbox, a neutral size bar and the figures in mono.

use crate::app::TunerApp;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Frame, Id, Margin, Sense, Ui, vec2};
use fluff_core::cleaner::{TARGETS, format_bytes};

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let busy = app.clean.scanning || app.clean.cleaning;
    let total: u64 = app
        .clean
        .results
        .iter()
        .filter(|(id, _)| app.clean.selected.contains(*id))
        .map(|(_, r)| r.bytes)
        .sum();
    let headline = if app.clean.results.is_empty() {
        app.t("cleanup.not_scanned")
    } else {
        app.ta("cleanup.found", &[("size", &format_bytes(total))])
    };
    widgets::text(ui, &headline, theme::display(24.0), p.text);
    ui.add_space(4.0);
    widgets::text(ui, &app.t("cleanup.hint"), theme::body(14.0), p.text_dim);
    ui.add_space(16.0);
    ui.horizontal_wrapped(|ui| {
        let scanned = !app.clean.results.is_empty();
        let scan_label = if app.clean.scanning {
            app.t("cleanup.scanning")
        } else {
            app.t("cleanup.scan")
        };
        // before the first scan, scanning is the main action; after it, cleaning is
        let scan_kind = if scanned { Kind::Ghost } else { Kind::Primary };
        if widgets::button(ui, &scan_label, Some("search"), scan_kind, !busy, &p).clicked() {
            app.clean.scanning = true;
            app.worker.send(Cmd::Scan);
        }
        if scanned {
            let clean_label = if app.clean.cleaning {
                app.t("cleanup.cleaning")
            } else {
                app.t("cleanup.clean")
            };
            let can_clean = !busy && !app.clean.selected.is_empty() && total > 0;
            if widgets::button(ui, &clean_label, None, Kind::Primary, can_clean, &p).clicked() {
                app.clean.cleaning = true;
                let ids: Vec<&'static str> = TARGETS
                    .iter()
                    .map(|t| t.id)
                    .filter(|id| app.clean.selected.contains(id))
                    .collect();
                app.worker.send(Cmd::Clean(ids));
            }
        }
        if widgets::button(ui, &app.t("cleanup.recycle"), None, Kind::Subtle, !busy, &p).clicked() {
            app.worker.send(Cmd::EmptyRecycleBin);
        }
    });
    if busy {
        ui.add_space(12.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(360.0), 4.0), Sense::hover());
        widgets::progress(ui.painter(), r, 0.0, true, &p, now);
        ui.ctx().request_repaint();
    }
    ui.add_space(24.0);

    let max = app.clean.results.values().map(|r| r.bytes).max().unwrap_or(1).max(1);
    widgets::panel(ui, Id::unique("clean_list"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, t) in TARGETS.iter().enumerate() {
            if i > 0 {
                widgets::separator(ui, &p);
            }
            let mut on = app.clean.selected.contains(t.id);
            let name = app.t(&format!("clean.{}.name", t.id));
            let desc = app.t(&format!("clean.{}.desc", t.id));
            let result = app.clean.results.get(t.id).copied();
            Frame::new().inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    let left_w = (ui.available_width() - 160.0).max(200.0);
                    ui.vertical(|ui| {
                        ui.set_width(left_w);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal(|ui| {
                            if widgets::check(ui, &mut on, &name, &p).changed() {
                                if on {
                                    app.clean.selected.insert(t.id);
                                } else {
                                    app.clean.selected.remove(t.id);
                                }
                            }
                            if t.admin {
                                widgets::marker(ui, "admin", p.text_faint, &app.t("tweaks.admin"));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            widgets::text(ui, &desc, theme::body(13.0), p.text_dim);
                        });
                        if let Some(r) = result {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.add_space(24.0);
                                let (bar, _) =
                                    ui.allocate_exact_size(vec2((left_w - 24.0).min(320.0), 4.0), Sense::hover());
                                widgets::thin_progress(
                                    ui.painter(),
                                    bar,
                                    r.bytes as f32 / max as f32,
                                    p.text_faint,
                                    &p,
                                );
                            });
                        }
                    });
                    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let (size, color) = match result {
                            Some(r) => (format_bytes(r.bytes), if r.bytes > 0 { p.text } else { p.text_faint }),
                            None => ("—".to_owned(), p.text_faint),
                        };
                        ui.label(egui::RichText::new(size).font(theme::mono(14.0)).color(color));
                        if let Some(r) = result {
                            ui.label(
                                egui::RichText::new(app.ta("cleanup.files", &[("n", &r.files.to_string())]))
                                    .font(theme::body(12.0))
                                    .color(p.text_faint),
                            );
                        }
                    });
                });
            });
        }
    });
}
