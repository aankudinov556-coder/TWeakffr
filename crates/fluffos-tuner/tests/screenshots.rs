//! Renders every page in both themes to PNG (wgpu, headless).
//!
//! Run: `FLUFF_SCREENSHOTS=docs/screenshots cargo test -p fluffos-tuner --test screenshots -- --nocapture`
//! Skipped when `FLUFF_SCREENSHOTS` is not set (CI machines may lack a GPU).

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fluff_core::Category;
use fluff_core::i18n::Lang;
use fluff_core::settings::{Settings, ThemePref};
use fluffos_tuner::TunerApp;
use fluffos_tuner::app::Page;

fn shoot(
    dir: &std::path::Path,
    name: &str,
    theme: ThemePref,
    lang: Lang,
    setup: impl FnOnce(&mut Harness<'_, TunerApp>),
) {
    shoot_sized(dir, name, egui::vec2(1320.0, 860.0), theme, lang, setup);
}

fn shoot_sized(
    dir: &std::path::Path,
    name: &str,
    size: egui::Vec2,
    theme: ThemePref,
    lang: Lang,
    setup: impl FnOnce(&mut Harness<'_, TunerApp>),
) {
    let tmp = tempfile::tempdir().unwrap();
    let settings = Settings {
        theme,
        lang,
        animations: true,
        ..Default::default()
    };
    let app = fluffos_tuner::test_app(tmp.path(), settings);
    let mut h = Harness::builder()
        .with_size(size)
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 30.0)
        .with_max_steps(400)
        .wgpu()
        .build_eframe(move |_cc| app);
    h.run_steps(30);
    setup(&mut h);
    h.run_steps(40);
    match h.render() {
        Ok(img) => {
            let path = dir.join(format!("{name}.png"));
            img.save(&path).unwrap();
            println!("wrote {}", path.display());
        }
        Err(e) => panic!("render failed: {e}"),
    }
}

#[test]
fn render_all_pages() {
    let Some(dir) = std::env::var_os("FLUFF_SCREENSHOTS") else {
        eprintln!("FLUFF_SCREENSHOTS not set, skipping");
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let go = |page: Page| {
        move |h: &mut Harness<'_, TunerApp>| {
            let now = h.ctx.input(|i| i.time);
            h.state_mut().go(page, now);
        }
    };
    for (theme, suffix) in [(ThemePref::Dark, "dark"), (ThemePref::Light, "light")] {
        shoot(&dir, &format!("dashboard_{suffix}"), theme, Lang::Ru, |_| {});
        shoot(
            &dir,
            &format!("gaming_{suffix}"),
            theme,
            Lang::Ru,
            go(Page::Category(Category::Gaming)),
        );
    }
    // the whole home page in one frame: hero, monitoring, categories, this PC
    shoot_sized(
        &dir,
        "dashboard_full_dark",
        egui::vec2(1320.0, 1280.0),
        ThemePref::Dark,
        Lang::Ru,
        |_| {},
    );
    shoot(&dir, "profiles_dark", ThemePref::Dark, Lang::Ru, go(Page::Profiles));
    shoot(
        &dir,
        "danger_zone_dark",
        ThemePref::Dark,
        Lang::Ru,
        go(Page::Category(Category::Security)),
    );
    shoot(
        &dir,
        "privacy_en_dark",
        ThemePref::Dark,
        Lang::En,
        go(Page::Category(Category::Privacy)),
    );
    shoot(&dir, "cleanup_dark", ThemePref::Dark, Lang::Ru, |h| {
        let now = h.ctx.input(|i| i.time);
        h.state_mut().go(Page::Cleanup, now);
        h.run_steps(2);
        h.get_by_label("Сканировать").click();
    });
    shoot(&dir, "settings_light", ThemePref::Light, Lang::Ru, go(Page::Settings));
    shoot(&dir, "pending_dark", ThemePref::Dark, Lang::Ru, |h| {
        let now = h.ctx.input(|i| i.time);
        h.state_mut().go(Page::Category(Category::Performance), now);
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::CheckBox, "Мгновенные меню").click();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::CheckBox, "Приоритет активного окна")
            .click();
    });
    shoot(&dir, "danger_modal_dark", ThemePref::Dark, Lang::Ru, |h| {
        let now = h.ctx.input(|i| i.time);
        h.state_mut().go(Page::Category(Category::Security), now);
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::CheckBox, "Отключить VBS и целостность памяти")
            .click();
    });
    shoot(&dir, "search_dark", ThemePref::Dark, Lang::Ru, |h| {
        h.state_mut().search = "мыш".into();
    });
    shoot(&dir, "backups_dark", ThemePref::Dark, Lang::Ru, |h| {
        let now = h.ctx.input(|i| i.time);
        h.state_mut().send(
            fluffos_tuner::worker::Cmd::Apply {
                ids: vec![
                    "gaming.game_mode".into(),
                    "privacy.telemetry".into(),
                    "interface.file_extensions".into(),
                ],
                restore_point: false,
            },
            now,
        );
        h.run_steps(5);
        let now = h.ctx.input(|i| i.time);
        h.state_mut().go(Page::Backups, now);
    });
}
