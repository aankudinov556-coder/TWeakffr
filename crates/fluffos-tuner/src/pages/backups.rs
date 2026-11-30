use super::local_time;
use crate::app::{Modal, TunerApp};
use crate::icons;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::worker::{Cmd, default_export_path};
use egui::{Id, Sense, Ui, Vec2};
use fluff_core::catalog;

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    widgets::card(ui, Id::unique("backup_actions"), &p, false, None, |ui| {
        ui.horizontal_wrapped(|ui| {
            if widgets::button(
                ui,
                &app.t("backups.create_point"),
                Some("flag"),
                Kind::Primary,
                app.busy.is_none(),
                &p,
            )
            .clicked()
            {
                app.worker.send(Cmd::RestorePoint);
            }
            if widgets::button(ui, &app.t("backups.export"), Some("export"), Kind::Ghost, true, &p).clicked() {
                app.worker.send(Cmd::Export(default_export_path()));
            }
            if widgets::button(
                ui,
                &app.t("backups.import"),
                Some("import"),
                Kind::Ghost,
                app.busy.is_none(),
                &p,
            )
            .clicked()
            {
                let path = default_export_path();
                app.send(Cmd::Import(path), now);
            }
            if !app.backups.is_empty()
                && widgets::button(
                    ui,
                    &app.t("backups.revert_all"),
                    Some("revert"),
                    Kind::Danger,
                    app.busy.is_none(),
                    &p,
                )
                .clicked()
            {
                app.modal = Some(Modal::RevertAll);
            }
        });
        ui.add_space(6.0);
        widgets::text(ui, &app.t("backups.point_hint"), theme::body(12.5), p.text_faint);
    });
    ui.add_space(12.0);
    if app.backups.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(120.0, 130.0), Sense::hover());
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, false);
            ui.label(
                egui::RichText::new(app.t("backups.empty"))
                    .font(theme::body(15.0))
                    .color(p.text_dim),
            );
        });
        return;
    }
    let mut items: Vec<(String, u64)> = app.backups.iter().map(|(k, v)| (k.clone(), *v)).collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (id, ts) in items {
        let Some(t) = catalog().get(&id) else { continue };
        widgets::card(ui, Id::unique(("backup", &id)), &p, false, None, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                ui.painter().rect_filled(r, 10.0, theme::alpha(p.accent, 0.14));
                icons::paint(ui, icons::category(t.category), r.shrink(7.0), p.accent_hi);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new(app.t(&t.name_key()))
                            .font(theme::bold(14.5))
                            .color(p.text),
                    );
                    ui.label(
                        egui::RichText::new(app.ta("backups.created", &[("date", &local_time(ts))]))
                            .font(theme::body(12.0))
                            .color(p.text_faint),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::button(
                        ui,
                        &app.t("tweaks.revert"),
                        Some("revert"),
                        Kind::Subtle,
                        app.busy.is_none(),
                        &p,
                    )
                    .clicked()
                    {
                        app.send(Cmd::Revert(vec![id.clone()]), now);
                    }
                });
            });
        });
        ui.add_space(8.0);
    }
}
