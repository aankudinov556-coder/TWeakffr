use crate::app::TunerApp;
use crate::platform;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{Id, Ui};
use fluff_core::i18n::Lang;
use fluff_core::settings::ThemePref;

/// Accessor of a boolean setting.
type BoolField = fn(&mut fluff_core::settings::Settings) -> &mut bool;

fn row(app: &TunerApp, ui: &mut Ui, label: &str, hint: Option<&str>, add: impl FnOnce(&mut Ui)) {
    let p = app.palette;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(label).font(theme::bold(14.5)).color(p.text));
            if let Some(h) = hint {
                ui.label(egui::RichText::new(h).font(theme::body(12.0)).color(p.text_faint));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
    ui.add_space(12.0);
}

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    let mut changed = false;
    widgets::card(ui, Id::unique("settings_main"), &p, false, None, |ui| {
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
    ui.add_space(12.0);
    widgets::card(ui, Id::unique("settings_data"), &p, false, None, |ui| {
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
        widgets::text(ui, &app.t("settings.mascot_folder"), theme::body(12.5), p.text_faint);
    });
    if changed {
        app.save_settings();
    }
}
