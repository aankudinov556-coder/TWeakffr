//! Presets as one list: name, what it does, how much is already applied
//! and one action per row. Only the recommended preset gets the accent.

use crate::app::{Modal, TunerApp};
use crate::icons;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{Frame, Id, Margin, Sense, Ui, Vec2};
use fluff_core::profiles::{ProfileId, profile_tweaks};
use fluff_core::{TweakStatus, catalog};

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    widgets::panel(ui, Id::unique("profiles"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, profile) in ProfileId::ALL.into_iter().enumerate() {
            if i > 0 {
                widgets::separator(ui, &p);
            }
            let ids = profile_tweaks(catalog(), profile);
            let supported: Vec<&String> = ids
                .iter()
                .filter(|id| app.status(id) != Some(&TweakStatus::Unsupported))
                .collect();
            let done = supported.iter().filter(|id| app.is_applied(id)).count();
            let todo = supported.len() - done;
            let name = app.t(&format!("profile.{}.name", profile.key()));
            Frame::new().inner_margin(Margin::symmetric(20, 16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    icons::paint(ui, profile.icon(), r.shrink(2.0), p.text_faint);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 240.0).max(200.0));
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(egui::RichText::new(&name).font(theme::medium(15.0)).color(p.text));
                        widgets::text(
                            ui,
                            &app.t(&format!("profile.{}.desc", profile.key())),
                            theme::body(13.0),
                            p.text_dim,
                        );
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(app.ta(
                                "profiles.count",
                                &[("total", &supported.len().to_string()), ("done", &done.to_string())],
                            ))
                            .font(theme::body(12.0))
                            .color(p.text_faint),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if todo == 0 {
                            widgets::chip(ui, &p, &app.t("profiles.done"), p.success, Some("check"));
                        } else {
                            let kind = if profile == ProfileId::Recommended {
                                Kind::Primary
                            } else {
                                Kind::Ghost
                            };
                            let label = app.t("profiles.apply_short");
                            let a11y = format!("{label}: {name}");
                            if widgets::button_a11y(ui, &label, &a11y, None, kind, app.busy.is_none(), &p).clicked() {
                                app.modal = Some(Modal::Profile(profile));
                            }
                        }
                    });
                });
            });
        }
    });
}
