use crate::app::TunerApp;
use crate::theme;
use crate::widgets;
use egui::{Id, Sense, Ui, vec2};

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    widgets::card(ui, Id::unique("about"), &p, false, None, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(152.0, 176.0), Sense::hover());
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, true);
            ui.add_space(24.0);
            ui.vertical(|ui| {
                ui.set_max_width(560.0);
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.label(
                    egui::RichText::new("FluffOS Tuner")
                        .font(theme::display(24.0))
                        .color(p.text),
                );
                ui.label(
                    egui::RichText::new(app.ta("about.version", &[("v", env!("CARGO_PKG_VERSION"))]))
                        .font(theme::mono(12.0))
                        .color(p.text_faint),
                );
                ui.add_space(12.0);
                widgets::text(ui, &app.t("about.text"), theme::body(14.0), p.text_dim);
                ui.add_space(12.0);
                widgets::text(ui, &app.t("about.mascot"), theme::body(13.0), p.text_dim);
                widgets::text(ui, &app.t("about.fonts"), theme::body(13.0), p.text_faint);
                widgets::text(ui, &app.t("about.design"), theme::body(13.0), p.text_faint);
                widgets::text(ui, &app.t("about.license"), theme::body(13.0), p.text_faint);
            });
        });
    });
}
