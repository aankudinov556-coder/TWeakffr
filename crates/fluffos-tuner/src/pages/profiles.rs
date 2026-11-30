use super::{columns, fit_columns};
use crate::app::{Modal, TunerApp};
use crate::icons;
use crate::theme::{self, alpha};
use crate::widgets::{self, Kind};
use egui::{Id, Sense, Ui, Vec2, vec2};
use fluff_core::profiles::{ProfileId, profile_tweaks};
use fluff_core::{TweakStatus, catalog};

pub fn show(app: &mut TunerApp, ui: &mut Ui, now: f64) {
    let p = app.palette;
    let n = fit_columns(ui, 300.0, 3);
    for chunk in ProfileId::ALL.chunks(n) {
        columns(ui, chunk.len(), 12.0, |i, ui| {
            let profile = chunk[i];
            let ids = profile_tweaks(catalog(), profile);
            let supported: Vec<_> = ids
                .iter()
                .filter(|id| app.status(id) != Some(&TweakStatus::Unsupported))
                .collect();
            let done = supported.iter().filter(|id| app.is_applied(id)).count();
            let todo = supported.len() - done;
            let color = match profile {
                ProfileId::Gaming => p.glow,
                ProfileId::Privacy => p.success,
                ProfileId::Maximum => p.warning,
                ProfileId::Debloat => p.danger,
                _ => p.accent_hi,
            };
            let card = widgets::card(ui, Id::unique(("profile", profile.key())), &p, true, None, |ui| {
                ui.set_min_height(196.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                    let t = ui.input(|i| i.time) as f32;
                    let pulse = if app.settings.animations {
                        0.5 + 0.5 * (t * 1.7 + i as f32).sin()
                    } else {
                        0.5
                    };
                    crate::background::glow(ui.painter(), r.center(), 40.0, alpha(color, 0.10 + 0.08 * pulse));
                    ui.painter().rect(
                        r,
                        14.0,
                        alpha(color, 0.14),
                        egui::Stroke::new(1.0, alpha(color, 0.4)),
                        egui::StrokeKind::Inside,
                    );
                    icons::paint(ui, profile.icon(), r.shrink(12.0), color);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(app.t(&format!("profile.{}.name", profile.key())))
                                .font(theme::display(18.0))
                                .color(p.text),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {}",
                                ids.len(),
                                app.t("nav.section_tweaks").to_lowercase()
                            ))
                            .font(theme::mono(11.5))
                            .color(p.text_faint),
                        );
                    });
                });
                ui.add_space(8.0);
                widgets::text(
                    ui,
                    &app.t(&format!("profile.{}.desc", profile.key())),
                    theme::body(13.0),
                    p.text_dim,
                );
                ui.add_space(10.0);
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
                let frac = if supported.is_empty() {
                    0.0
                } else {
                    done as f32 / supported.len() as f32
                };
                widgets::led_bar(ui.painter(), bar, frac, false, &p, now);
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!(
                        "{} / {}",
                        app.ta("profiles.already", &[("n", &done.to_string())]),
                        supported.len()
                    ))
                    .font(theme::body(12.0))
                    .color(p.text_faint),
                );
                ui.add_space(8.0);
                if todo == 0 {
                    widgets::chip(ui, &app.t("profiles.done"), p.success, Some("check"));
                } else {
                    let label = app.ta("profiles.will_change", &[("n", &todo.to_string())]);
                    if widgets::button(ui, &label, Some("sparkle"), Kind::Primary, app.busy.is_none(), &p).clicked() {
                        app.modal = Some(Modal::Profile(profile));
                    }
                }
            });
            if card.response.clicked() && todo > 0 {
                app.modal = Some(Modal::Profile(profile));
            }
        });
        ui.add_space(12.0);
    }
}
