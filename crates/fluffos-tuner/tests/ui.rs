//! End-to-end UI tests: the real app driven through AccessKit with
//! egui_kittest on a simulated Windows 11 (no GPU needed).

use egui::Key;
use egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fluff_core::i18n::Lang;
use fluff_core::profiles::{ProfileId, profile_tweaks};
use fluff_core::settings::{Settings, ThemePref};
use fluff_core::{Category, TweakStatus, catalog};
use fluffos_tuner::TunerApp;
use fluffos_tuner::app::{Modal, Page};

struct T {
    h: Harness<'static, TunerApp>,
    _dir: tempfile::TempDir,
}

fn app_with(settings: Settings) -> T {
    let dir = tempfile::tempdir().unwrap();
    let app = fluffos_tuner::test_app(dir.path(), settings);
    let mut h = Harness::builder()
        .with_size(egui::vec2(1320.0, 860.0))
        .with_max_steps(200)
        .build_eframe(move |_| app);
    h.run_steps(4);
    T { h, _dir: dir }
}

fn app() -> T {
    app_with(Settings {
        animations: false,
        ..Default::default()
    })
}

impl T {
    fn steps(&mut self, n: usize) {
        self.h.run_steps(n);
    }

    fn click(&mut self, role: Role, label: &str) {
        // scrolling is animated: let it settle before clicking
        self.h.get_by_role_and_label(role, label).scroll_to_me();
        self.steps(30);
        self.h.get_by_role_and_label(role, label).click();
        self.steps(3);
    }

    fn nav(&mut self, label: &str) {
        self.click(Role::Button, label);
    }

    fn has(&self, label: &str) -> bool {
        self.h.query_all_by_label(label).next().is_some()
    }

    fn has_contains(&self, part: &str) -> bool {
        self.h.query_all_by_label_contains(part).next().is_some()
    }

    fn app(&self) -> &TunerApp {
        self.h.state()
    }

    fn app_mut(&mut self) -> &mut TunerApp {
        self.h.state_mut()
    }

    fn engine_status(&self, id: &str) -> TweakStatus {
        let e = self.app().worker.engine().expect("inline worker");
        e.status(catalog().get(id).unwrap())
    }
}

#[test]
fn boots_into_dashboard_with_full_sidebar() {
    let t = app();
    assert!(t.has_contains("Оптимизировано "), "the home headline states the PC");
    assert!(!t.has_contains("Привет"), "no greeting headline");
    for cat in Category::ALL {
        let name = fluff_core::i18n::tr(Lang::Ru, &format!("cat.{}.name", cat.key())).to_owned();
        assert!(
            t.h.query_by_role_and_label(Role::Button, &name).is_some(),
            "sidebar misses {name}"
        );
    }
    for item in [
        "Главная",
        "Пресеты",
        "Очистка",
        "Резервные копии",
        "Журнал",
        "Настройки",
        "О программе",
    ] {
        assert!(
            t.h.query_by_role_and_label(Role::Button, item).is_some(),
            "sidebar misses {item}"
        );
    }
    assert_eq!(t.app().statuses.len(), catalog().len(), "every status loaded");
    assert!(t.app().info.simulated);
}

#[test]
fn toggle_apply_and_revert_a_tweak() {
    let mut t = app();
    t.nav("Игры");
    assert_eq!(t.app().page, Page::Category(Category::Gaming));
    assert!(t.has("Игровой режим"));

    t.click(Role::CheckBox, "Игровой режим");
    assert_eq!(t.app().pending.get("gaming.game_mode"), Some(&true));
    assert!(t.has_contains("Изменений: 1") || !t.app().pending.is_empty());

    t.click(Role::Button, "Применить");
    t.steps(3);
    assert!(t.app().pending.is_empty());
    assert!(t.app().is_applied("gaming.game_mode"));
    assert_eq!(t.engine_status("gaming.game_mode"), TweakStatus::Applied);
    assert!(t.app().backups.contains_key("gaming.game_mode"));
    assert!(t.app().busy.is_none());
    assert!(t.app().toasts.items.iter().any(|x| x.text.contains("Применено: 1")));

    // switch it off again → revert from backup
    t.click(Role::CheckBox, "Игровой режим");
    assert_eq!(t.app().pending.get("gaming.game_mode"), Some(&false));
    t.click(Role::Button, "Применить");
    t.steps(3);
    assert_eq!(t.engine_status("gaming.game_mode"), TweakStatus::NotApplied);
    assert!(!t.app().backups.contains_key("gaming.game_mode"));
}

#[test]
fn discard_pending_changes() {
    let mut t = app();
    t.nav("Производительность");
    t.click(Role::CheckBox, "Мгновенные меню");
    t.click(Role::CheckBox, "Приоритет активного окна");
    assert_eq!(t.app().pending.len(), 2);
    // toggling back removes it from pending instead of queueing a no-op
    t.click(Role::CheckBox, "Мгновенные меню");
    assert_eq!(t.app().pending.len(), 1);
    t.click(Role::Button, "Отмена");
    assert!(t.app().pending.is_empty());
    assert_eq!(
        t.engine_status("performance.priority_separation"),
        TweakStatus::NotApplied
    );
}

#[test]
fn select_safe_marks_only_safe_tweaks() {
    let mut t = app();
    t.nav("Питание");
    t.click(Role::Button, "Отметить безопасные");
    let pending = &t.app().pending;
    assert!(!pending.is_empty());
    for id in pending.keys() {
        let tw = catalog().get(id).unwrap();
        assert_eq!(tw.category, Category::Power);
        assert_eq!(tw.risk, fluff_core::Risk::Safe, "{id}");
    }
}

#[test]
fn dangerous_tweak_needs_explicit_confirmation() {
    let mut t = app();
    t.nav("Опасная зона");
    assert!(t.has_contains("снижают защиту системы"));
    t.click(Role::CheckBox, "Отключить VBS и целостность памяти");
    assert!(matches!(t.app().modal, Some(Modal::Danger { .. })));
    assert!(t.app().pending.is_empty(), "nothing queued before confirmation");
    assert!(t.has("Точно включить?"));

    // the confirm button is disabled until the risk checkbox is ticked
    t.h.get_by_role_and_label(Role::Button, "Включить").click();
    t.steps(3);
    assert!(t.app().pending.is_empty());

    t.click(Role::CheckBox, "Я понимаю риски и знаю, как откатить изменения");
    t.click(Role::Button, "Включить");
    assert!(t.app().modal.is_none());
    assert_eq!(t.app().pending.get("security.vbs_off"), Some(&true));
}

#[test]
fn escape_closes_modal() {
    let mut t = app();
    t.nav("Опасная зона");
    t.click(Role::CheckBox, "UAC без запросов");
    assert!(t.app().modal.is_some());
    t.h.key_press(Key::Escape);
    t.steps(3);
    assert!(t.app().modal.is_none());
    assert!(t.app().pending.is_empty());
}

#[test]
fn danger_zone_can_be_hidden() {
    let t = app_with(Settings {
        animations: false,
        show_danger_zone: false,
        ..Default::default()
    });
    assert!(t.h.query_by_role_and_label(Role::Button, "Опасная зона").is_none());
}

#[test]
fn preset_applies_everything_it_lists() {
    let mut t = app();
    t.nav("Пресеты");
    let name = fluff_core::i18n::tr(Lang::Ru, "profile.recommended.name").to_owned();
    t.click(Role::Button, &format!("Применить: {name}"));
    assert_eq!(t.app().modal, Some(Modal::Profile(ProfileId::Recommended)));
    t.click(Role::Button, "Применить пресет");
    t.steps(4);
    for id in profile_tweaks(catalog(), ProfileId::Recommended) {
        assert!(t.app().is_applied(&id), "{id} not applied");
    }
    let (a, total) = t.app().recommended_score();
    assert_eq!(a, total, "score must be 100%");
    assert!(t.has("Применён"));
}

#[test]
fn expanding_a_card_shows_technical_details() {
    let mut t = app();
    t.nav("Интерфейс");
    let rect =
        t.h.get_by_role_and_label(Role::Label, "Показывать расширения файлов")
            .rect();
    // click on the card body (the title label), not on the toggle
    t.h.get_by_role_and_label(Role::Label, "Показывать расширения файлов")
        .click();
    t.steps(4);
    assert!(
        t.app().expanded.contains("interface.file_extensions"),
        "card at {rect:?} did not expand"
    );
    assert!(t.has("Что именно меняется"));
    assert!(t.has_contains("HideFileExt"));
}

#[test]
fn search_finds_across_categories() {
    let mut t = app();
    t.app_mut().search = "мыш".into();
    t.steps(3);
    assert!(t.has("Мышь без акселерации"));
    assert!(!t.has("Игровой режим"));
    t.app_mut().search = "zzzz-nothing".into();
    t.steps(3);
    assert!(t.has("Ничего не найдено"));
    t.h.key_press(Key::Escape);
    t.steps(2);
    assert!(t.app().search.is_empty());
}

#[test]
fn ctrl_f_focuses_search() {
    let mut t = app();
    t.h.key_press_modifiers(egui::Modifiers::COMMAND, Key::F);
    t.steps(3);
    let focused = t.h.ctx.memory(|m| m.has_focus(egui::Id::unique("search_box")));
    assert!(focused);
}

#[test]
fn language_switch_relabels_everything() {
    let mut t = app();
    t.nav("Настройки");
    t.click(Role::RadioButton, "English");
    t.steps(3);
    assert_eq!(t.app().settings.lang, Lang::En);
    assert!(t.h.query_by_role_and_label(Role::Button, "Settings").is_some());
    assert!(t.h.query_by_role_and_label(Role::Button, "Gaming").is_some());
    assert!(t.h.query_by_role_and_label(Role::Button, "Игры").is_none());
}

#[test]
fn theme_switch_changes_palette() {
    let mut t = app_with(Settings {
        animations: false,
        theme: ThemePref::Dark,
        ..Default::default()
    });
    assert!(t.app().palette.dark);
    t.nav("Настройки");
    t.click(Role::RadioButton, "Светлая");
    t.steps(3);
    assert_eq!(t.app().settings.theme, ThemePref::Light);
    assert!(!t.app().palette.dark);
    assert_eq!(t.app().palette, fluffos_tuner::theme::Palette::LIGHT);
}

#[test]
fn settings_toggles_work() {
    let mut t = app();
    t.nav("Настройки");
    assert!(t.app().settings.restore_point_before_apply);
    t.click(Role::CheckBox, "Создавать точку восстановления перед применением");
    assert!(!t.app().settings.restore_point_before_apply);
    t.click(Role::CheckBox, "Показывать Byte");
    assert!(!t.app().settings.show_mascot);
}

#[test]
fn cleanup_scan_and_clean() {
    let mut t = app();
    t.nav("Очистка");
    assert!(t.has("Диск ещё не проверен"));
    t.click(Role::Button, "Сканировать");
    t.steps(3);
    assert_eq!(t.app().clean.results.len(), fluff_core::cleaner::TARGETS.len());
    assert!(t.has_contains("Найдено:"));
    // deselect one target
    t.click(Role::CheckBox, "Кэш Windows Update");
    assert!(!t.app().clean.selected.contains("update_cache"));
    t.click(Role::Button, "Очистить выбранное");
    t.steps(3);
    assert!(!t.app().clean.cleaning);
    assert!(t.app().toasts.items.iter().any(|x| x.text.starts_with("Освобождено")));
    assert!(
        t.app().clean.results.contains_key("update_cache"),
        "unselected target untouched"
    );
}

#[test]
fn backups_page_reverts_everything() {
    let mut t = app();
    let now = t.h.ctx.input(|i| i.time);
    t.app_mut().send(
        fluffos_tuner::worker::Cmd::Apply {
            ids: vec!["privacy.telemetry".into(), "interface.file_extensions".into()],
            restore_point: true,
        },
        now,
    );
    t.steps(3);
    assert_eq!(t.app().backups.len(), 2);
    t.nav("Резервные копии");
    assert!(t.has("Минимум телеметрии"));
    t.click(Role::Button, "Откатить всё");
    assert_eq!(t.app().modal, Some(Modal::RevertAll));
    // the modal has its own "Откатить всё" button on top
    let buttons =
        t.h.get_all_by_role_and_label(Role::Button, "Откатить всё")
            .collect::<Vec<_>>();
    buttons.last().unwrap().click();
    t.steps(4);
    assert!(t.app().backups.is_empty());
    assert_eq!(t.engine_status("privacy.telemetry"), TweakStatus::NotApplied);
    assert!(t.has("Пока пусто: ни один твик не применён"));
}

#[test]
fn journal_records_operations() {
    let mut t = app();
    t.nav("Игры");
    t.click(Role::CheckBox, "Отключить Game DVR");
    t.click(Role::Button, "Применить");
    t.steps(3);
    t.nav("Журнал");
    assert!(
        t.app()
            .journal
            .iter()
            .any(|e| e.tweak.as_deref() == Some("gaming.game_dvr_off"))
    );
    assert!(t.has_contains("Отключить Game DVR"));
    t.click(Role::Button, "Очистить журнал");
    t.steps(3);
    assert!(t.app().journal.is_empty());
}

#[test]
fn reboot_banner_after_reboot_tweak() {
    let mut t = app();
    t.nav("Производительность");
    t.click(Role::CheckBox, "NTFS: без коротких имён 8.3");
    t.click(Role::Button, "Применить");
    t.steps(4);
    assert!(t.app().needs_reboot);
    assert!(t.has_contains("Перезагрузи ПК"));
}

#[test]
fn every_page_renders_in_every_language_and_theme() {
    let pages = [
        Page::Dashboard,
        Page::Profiles,
        Page::Cleanup,
        Page::Backups,
        Page::Journal,
        Page::Settings,
        Page::About,
    ]
    .into_iter()
    .chain(Category::ALL.map(Page::Category));
    let pages: Vec<Page> = pages.collect();
    for lang in Lang::ALL {
        for theme in [ThemePref::Dark, ThemePref::Light] {
            let mut t = app_with(Settings {
                lang,
                theme,
                animations: true,
                ..Default::default()
            });
            for page in &pages {
                let now = t.h.ctx.input(|i| i.time);
                t.app_mut().go(*page, now);
                t.steps(3);
                assert_eq!(t.app().page, *page);
            }
        }
    }
}

/// Every literal key passed to `t("...")` / `ta("...")` in the GUI sources
/// must exist in both locales.
#[test]
fn all_ui_translation_keys_exist() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![];
    let mut stack = vec![src];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                files.push(p);
            }
        }
    }
    let mut missing = vec![];
    let mut checked = 0;
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        for marker in [
            ".t(\"",
            ".ta(\"",
            "(\"settings.",
            "(\"mascot.",
            "(\"toast.",
            "(\"backups.",
        ] {
            let mut rest = text.as_str();
            while let Some(i) = rest.find(marker) {
                let after = &rest[i + marker.len()..];
                let end = after.find('"').unwrap();
                let key = match marker.strip_prefix("(\"") {
                    Some(prefix) => format!("{prefix}{}", &after[..end]),
                    None => after[..end].to_owned(),
                };
                rest = &after[end..];
                if key.contains('{') || !key.contains('.') || key.ends_with(".json") {
                    continue;
                }
                checked += 1;
                for lang in Lang::ALL {
                    if !fluff_core::i18n::has_key(lang, &key) {
                        missing.push(format!("{}: {key} ({})", lang.code(), f.display()));
                    }
                }
            }
        }
    }
    assert!(checked > 80, "only {checked} keys found — scanner broken?");
    assert!(missing.is_empty(), "missing keys:\n{}", missing.join("\n"));
}
