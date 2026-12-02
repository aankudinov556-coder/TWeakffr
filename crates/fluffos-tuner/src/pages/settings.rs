use crate::app::TunerApp;
use crate::platform;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{Frame, Id, Margin, Ui};
use fluff_core::i18n::Lang;
use fluff_core::settings::ThemePref;

/// Accessor of a boolean setting.
type BoolField = fn(&mut fluff_core::settings::Settings) -> &mut bool;

/// One settings row: label (+ hint) on the left, the control on the right.
/// Rows after the first are separated by a hairline.
fn row(app: &TunerApp, ui: &mut Ui, label: &str, hint: Option<&str>, add: impl FnOnce(&mut Ui)) {
    let p = app.palette;
    if ui.min_rect().height() > 1.0 {
        widgets::separator(ui, &p);
    }
    Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            let title = egui::RichText::new(label).font(theme::body(14.0)).color(p.text);
            match hint {
                // a lone label sits on the row's center line, next to the control
                None => {
                    ui.label(title);
                }
                Some(h) => {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(title);
                        ui.label(egui::RichText::new(h).font(theme::body(12.0)).color(p.text_faint));
                    });
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
        });
    });
}

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    let mut changed = false;
    widgets::panel(ui, Id::unique("settings_main"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut lang = app.settings.lang;
        row(app, ui, &app.t("settings.language"), None, |ui| {
            let opts: Vec<(Lang, String)> = Lang::ALL.iter().map(|l| (*l, l.native_name().to_owned())).collect();
            if widgets::segmented(ui, Id::unique("lang"), &opts, &mut lang, &p) {
                changed = true;
            }
        });
        app.settings.lang = lang;

        let mut theme_pref = app.settings.theme;
        let opts = vec![
            (ThemePref::System, app.t("settings.theme_system")),
            (ThemePref::Dark, app.t("settings.theme_dark")),
            (ThemePref::Light, app.t("settings.theme_light")),
        ];
        row(app, ui, &app.t("settings.theme"), None, |ui| {
            if widgets::segmented(ui, Id::unique("theme"), &opts, &mut theme_pref, &p) {
                changed = true;
            }
        });
        app.settings.theme = theme_pref;

        let toggles: [(&str, Option<&str>, BoolField); 4] = [
            ("settings.animations", Some("settings.animations_hint"), |s| {
                &mut s.animations
            }),
            ("settings.mascot", None, |s| &mut s.show_mascot),
            ("settings.restore_point", None, |s| &mut s.restore_point_before_apply),
            ("settings.danger_zone", None, |s| &mut s.show_danger_zone),
        ];
        for (key, hint, field) in toggles {
            let label = app.t(key);
            let hint = hint.map(|h| app.t(h));
            let mut value = *field(&mut app.settings);
            row(app, ui, &label, hint.as_deref(), |ui| {
                if widgets::toggle(ui, value, false, true, &p, &label).clicked() {
                    value = !value;
                    changed = true;
                }
            });
            *field(&mut app.settings) = value;
        }

        let mut scale = app.settings.ui_scale;
        row(app, ui, &app.t("settings.scale"), None, |ui| {
            let r = ui.add(
                egui::Slider::new(&mut scale, 0.8..=1.5)
                    .step_by(0.05)
                    .show_value(true)
                    .fixed_decimals(2),
            );
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                changed = true;
            }
        });
        app.settings.ui_scale = scale;
    });
    ui.add_space(24.0);
    widgets::panel(ui, Id::unique("settings_data"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let dir = app.paths.dir.display().to_string();
        row(app, ui, &app.t("settings.data_folder"), Some(&dir), |ui| {
            if widgets::button(
                ui,
                &app.t("settings.open_folder"),
                Some("folder"),
                Kind::Ghost,
                true,
                &p,
            )
            .clicked()
            {
                let _ = std::fs::create_dir_all(&app.paths.dir);
                platform::open_folder(&app.paths.dir);
            }
        });
        widgets::separator(ui, &p);
        Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            widgets::text(ui, &app.t("settings.mascot_folder"), theme::body(13.0), p.text_faint);
        });
    });
    if changed {
        app.save_settings();
    }
}
