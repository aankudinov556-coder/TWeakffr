//! Backups: what can be rolled back, newest first, one list. The restore
//! point is the main action; exporting and importing are secondary.

use super::local_time;
use crate::app::{Modal, TunerApp};
use crate::icons;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::worker::{Cmd, default_export_path};
use egui::{Frame, Id, Margin, Rect, Sense, Ui, Vec2, vec2};
use fluff_core::catalog;

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let idle = app.busy.is_none();
    ui.horizontal_wrapped(|ui| {
        if widgets::button(
            ui,
            &app.t("backups.create_point"),
            Some("flag"),
            Kind::Primary,
            idle,
            &p,
        )
        .clicked()
        {
            app.worker.send(Cmd::RestorePoint);
        }
        if widgets::button(ui, &app.t("backups.export"), Some("export"), Kind::Ghost, true, &p).clicked() {
            app.worker.send(Cmd::Export(default_export_path()));
        }
        if widgets::button(ui, &app.t("backups.import"), Some("import"), Kind::Ghost, idle, &p).clicked() {
            app.send(Cmd::Import(default_export_path()), now);
        }
        if !app.backups.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::button(ui, &app.t("backups.revert_all"), None, Kind::DangerGhost, idle, &p).clicked() {
                    app.modal = Some(Modal::RevertAll);
                }
            });
        }
    });
    ui.add_space(8.0);
    widgets::text(ui, &app.t("backups.point_hint"), theme::body(13.0), p.text_faint);
    ui.add_space(24.0);

    if app.backups.is_empty() {
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(120.0, 136.0), Sense::hover());
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, false);
            ui.add_space(8.0);
            widgets::text(ui, &app.t("backups.empty"), theme::body(14.0), p.text_dim);
        });
        return;
    }
    let mut items: Vec<(String, u64)> = app.backups.iter().map(|(k, v)| (k.clone(), *v)).collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    widgets::panel(ui, Id::unique("backup_list"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut first = true;
        for (id, ts) in items {
            let Some(t) = catalog().get(&id) else { continue };
            if !first {
                widgets::separator(ui, &p);
            }
            first = false;
            Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    icons::paint(
                        ui,
                        icons::category(t.category),
                        Rect::from_center_size(r.center(), Vec2::splat(16.0)),
                        p.text_faint,
                    );
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            egui::RichText::new(app.t(&t.name_key()))
                                .font(theme::medium(14.0))
                                .color(p.text),
                        );
                        ui.label(
                            egui::RichText::new(app.ta("backups.created", &[("date", &local_time(ts))]))
                                .font(theme::body(12.0))
                                .color(p.text_faint),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = app.t("tweaks.revert");
                        let a11y = format!("{label}: {}", app.t(&t.name_key()));
                        if widgets::button_a11y(ui, &label, &a11y, None, Kind::Ghost, idle, &p).clicked() {
                            app.send(Cmd::Revert(vec![id.clone()]), now);
                        }
                    });
                });
            });
        }
    });
}
