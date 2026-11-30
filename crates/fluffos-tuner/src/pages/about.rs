use crate::app::TunerApp;
use crate::theme::{self, alpha};
use crate::widgets;
use egui::{Id, Sense, Ui, vec2};

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    widgets::card(ui, Id::unique("about"), &p, false, None, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(150.0, 170.0), Sense::hover());
            crate::background::glow(ui.painter(), r.center(), 110.0, alpha(p.accent, 0.12));
            let animate = app.settings.animations;
            app.mascot.paint(ui, r, &p, animate, true);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(egui::RichText::new("FluffOS").font(theme::display(30.0)).color(p.text));
                    ui.label(
                        egui::RichText::new("Tuner")
                            .font(theme::display(30.0))
                            .color(p.accent_hi),
                    );
                });
                ui.label(
                    egui::RichText::new(app.ta("about.version", &[("v", env!("CARGO_PKG_VERSION"))]))
                        .font(theme::mono(12.5))
                        .color(p.text_faint),
                );
                ui.add_space(10.0);
                widgets::text(ui, &app.t("about.text"), theme::body(14.0), p.text_dim);
                ui.add_space(8.0);
                widgets::text(ui, &app.t("about.mascot"), theme::body(13.0), p.glow);
                widgets::text(ui, &app.t("about.fonts"), theme::body(12.5), p.text_faint);
                widgets::text(ui, &app.t("about.license"), theme::body(12.5), p.text_faint);
            });
        });
    });
}
