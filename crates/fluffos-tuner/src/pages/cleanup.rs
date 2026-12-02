use crate::app::TunerApp;
use crate::theme::{self, alpha};
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Align2, Id, Sense, Ui, vec2};
use fluff_core::cleaner::{TARGETS, format_bytes};

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let busy = app.clean.scanning || app.clean.cleaning;
    widgets::card(ui, Id::unique("clean_head"), &p, false, None, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let total: u64 = app
                .clean
                .results
                .iter()
                .filter(|(id, _)| app.clean.selected.contains(*id))
                .map(|(_, r)| r.bytes)
                .sum();
            ui.vertical(|ui| {
                let headline = if app.clean.results.is_empty() {
                    app.t("cleanup.not_scanned")
                } else {
                    app.ta("cleanup.found", &[("size", &format_bytes(total))])
                };
                ui.label(egui::RichText::new(headline).font(theme::display(20.0)).color(p.text));
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    let scan_label = if app.clean.scanning {
                        app.t("cleanup.scanning")
                    } else {
                        app.t("cleanup.scan")
                    };
                    if widgets::button(ui, &scan_label, Some("search"), Kind::Ghost, !busy, &p).clicked() {
                        app.clean.scanning = true;
                        app.worker.send(Cmd::Scan);
                    }
                    let clean_label = if app.clean.cleaning {
                        app.t("cleanup.cleaning")
                    } else {
                        app.t("cleanup.clean")
                    };
                    let can_clean = !busy && !app.clean.results.is_empty() && !app.clean.selected.is_empty();
                    if widgets::button(ui, &clean_label, Some("cleanup"), Kind::Primary, can_clean, &p).clicked() {
                        app.clean.cleaning = true;
                        let ids: Vec<&'static str> = TARGETS
                            .iter()
                            .map(|t| t.id)
                            .filter(|id| app.clean.selected.contains(id))
                            .collect();
                        app.worker.send(Cmd::Clean(ids));
                    }
                    if widgets::button(ui, &app.t("cleanup.recycle"), Some("close"), Kind::Subtle, !busy, &p).clicked()
                    {
                        app.worker.send(Cmd::EmptyRecycleBin);
                    }
                });
                if busy {
                    ui.add_space(10.0);
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(420.0), 12.0), Sense::hover());
                    widgets::strap_bar(ui.painter(), r, 0.0, true, &p, now);
                    ui.ctx().request_repaint();
                }
            });
        });
    });
    ui.add_space(12.0);
    let max = app.clean.results.values().map(|r| r.bytes).max().unwrap_or(1).max(1);
    for t in TARGETS {
        let mut on = app.clean.selected.contains(t.id);
        let name = app.t(&format!("clean.{}.name", t.id));
        let desc = app.t(&format!("clean.{}.desc", t.id));
        let result = app.clean.results.get(t.id).copied();
        widgets::card(ui, Id::unique(("clean", t.id)), &p, false, None, |ui| {
            ui.horizontal(|ui| {
                if widgets::check(ui, &mut on, &name, &p).changed() {
                    if on {
                        app.clean.selected.insert(t.id);
                    } else {
                        app.clean.selected.remove(t.id);
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(r) = result {
                        ui.label(
                            egui::RichText::new(format_bytes(r.bytes))
                                .font(theme::mono(14.0))
                                .color(if r.bytes > 0 { p.accent_hi } else { p.text_faint }),
                        );
                    } else {
                        ui.label(egui::RichText::new("—").font(theme::mono(14.0)).color(p.text_faint));
                    }
                    if t.admin {
                        widgets::marker(ui, "admin", p.text_faint, &app.t("tweaks.admin"));
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                ui.label(egui::RichText::new(&desc).font(theme::body(12.5)).color(p.text_dim));
            });
            if let Some(r) = result {
                ui.add_space(4.0);
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
                widgets::thin_progress(ui.painter(), bar, r.bytes as f32 / max as f32, p.accent, &p);
                ui.painter().text(
                    bar.right_bottom() + vec2(0.0, 12.0),
                    Align2::RIGHT_CENTER,
                    app.ta("cleanup.files", &[("n", &r.files.to_string())]),
                    theme::body(11.0),
                    alpha(p.text_faint, 0.9),
                );
                ui.add_space(12.0);
            }
        });
        ui.add_space(8.0);
    }
}
