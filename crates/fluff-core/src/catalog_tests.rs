//! Invariants of the whole catalog + engine round-trips for every tweak.

use crate::backup::BackupStore;
use crate::catalog::catalog;
use crate::engine::{Engine, EngineError};
use crate::mock::MockSystem;
use crate::model::*;
use crate::parse::find_guid;
use std::collections::HashMap;

fn fresh() -> MockSystem {
    MockSystem::fresh_windows11(&catalog().tweaks)
}

fn engine(m: MockSystem) -> Engine {
    Engine::new(Box::new(m), BackupStore::memory())
}

/// Human-readable difference between two machine states.
fn diff(a: &crate::mock::MockState, b: &crate::mock::MockState) -> String {
    let mut out = Vec::new();
    for (k, v) in &a.keys {
        match b.keys.get(k) {
            None => out.push(format!("only left: key {k:?} {v:?}")),
            Some(w) if w != v => out.push(format!("key {k:?}: {v:?} != {w:?}")),
            _ => {}
        }
    }
    for k in b.keys.keys() {
        if !a.keys.contains_key(k) {
            out.push(format!("only right: key {k:?}"));
        }
    }
    if a.tasks != b.tasks {
        out.push(format!("tasks {:?} != {:?}", a.tasks, b.tasks));
    }
    if a.active_scheme != b.active_scheme || a.schemes != b.schemes {
        out.push(format!(
            "power {} / {:?} != {} / {:?}",
            a.active_scheme,
            a.schemes.keys(),
            b.active_scheme,
            b.schemes.keys()
        ));
    }
    if a.appx != b.appx {
        out.push(format!("appx {:?} != {:?}", a.appx, b.appx));
    }
    if a.paths != b.paths || a.flags != b.flags {
        out.push(format!(
            "paths/flags {:?} {:?} != {:?} {:?}",
            a.paths, a.flags, b.paths, b.flags
        ));
    }
    out.join("\n")
}

fn state(e: &Engine) -> crate::mock::MockState {
    e.sys.as_mock().expect("tests use the mock backend").state.clone()
}

// ---------------------------------------------------------------------------
// static invariants
// ---------------------------------------------------------------------------

#[test]
fn catalog_is_large_and_ids_are_unique_and_well_formed() {
    let c = catalog();
    assert!(c.len() >= 100, "catalog has only {} tweaks", c.len());
    let mut seen = HashMap::new();
    for t in &c.tweaks {
        assert!(seen.insert(t.id.clone(), ()).is_none(), "duplicate id {}", t.id);
        assert!(
            t.id.starts_with(&format!("{}.", t.category.key())),
            "{} does not start with its category",
            t.id
        );
        assert!(
            t.id.chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' || ch == '.'),
            "bad id {}",
            t.id
        );
        assert!(!t.actions.is_empty(), "{} has no actions", t.id);
        assert!(t.min_build >= 22000, "{} targets pre-Windows 11", t.id);
        assert!(c.get(&t.id).is_some());
    }
    for cat in Category::ALL {
        assert!(c.by_category(cat).count() > 0, "category {cat:?} is empty");
        assert_eq!(Category::from_key(cat.key()), Some(cat));
    }
}

#[test]
fn risk_rules() {
    for t in &catalog().tweaks {
        if t.recommended {
            assert_eq!(t.risk, Risk::Safe, "{} is recommended but not safe", t.id);
            assert!(t.reversible(), "{} is recommended but irreversible", t.id);
        }
        if t.category == Category::Security {
            assert_eq!(t.risk, Risk::Dangerous, "{} in danger zone must be dangerous", t.id);
        }
        if !t.reversible() {
            assert_ne!(t.risk, Risk::Dangerous);
        }
    }
}

#[test]
fn registry_paths_are_well_formed() {
    for t in &catalog().tweaks {
        for a in &t.actions {
            let (key, name) = match a {
                Action::Reg { key, name, .. } | Action::RegEachSubkey { key, name, .. } => (key, name),
                _ => continue,
            };
            assert!(!key.starts_with('\\') && !key.ends_with('\\'), "{}: {key}", t.id);
            assert!(!key.contains(r"\\"), "{}: double backslash in {key}", t.id);
            assert!(!key.to_uppercase().starts_with("HKEY"), "{}: hive in key {key}", t.id);
            assert!(!name.contains('\\'), "{}: backslash in value name {name}", t.id);
        }
    }
}

#[test]
fn no_two_tweaks_touch_the_same_thing() {
    let mut owners: HashMap<String, String> = HashMap::new();
    for t in &catalog().tweaks {
        for a in &t.actions {
            let target = match a {
                Action::Reg { hive, key, name, .. } | Action::RegEachSubkey { hive, key, name, .. } => {
                    format!("reg:{hive}\\{key}\\{name}").to_ascii_lowercase()
                }
                Action::Service { name, .. } => format!("svc:{name}").to_ascii_lowercase(),
                Action::Task { path, .. } => format!("task:{path}").to_ascii_lowercase(),
                Action::PowerSetting { setting, .. } => format!("power:{setting}"),
                Action::PowerPlan(p) => format!("plan:{}", p.guid),
                Action::AppxRemove { package } => format!("appx:{package}").to_ascii_lowercase(),
                Action::Shell { apply, .. } => format!("shell:{}", apply[0]),
            };
            if let Some(prev) = owners.insert(target.clone(), t.id.clone()) {
                assert_eq!(prev, t.id, "{target} is changed by both {prev} and {}", t.id);
                panic!("{target} is changed twice by {}", t.id);
            }
        }
    }
}

#[test]
fn defaults_differ_from_targets() {
    for t in &catalog().tweaks {
        for a in &t.actions {
            match a {
                Action::Reg { value, default, .. } | Action::RegEachSubkey { value, default, .. } => {
                    assert_ne!(Some(value), default.as_ref(), "{} is a no-op", t.id)
                }
                Action::Service { start, default, .. } => assert_ne!(start, default, "{}", t.id),
                Action::Task { enabled, default, .. } => assert_ne!(enabled, default, "{}", t.id),
                Action::PowerSetting { ac, default_ac, .. } => assert_ne!(ac, default_ac, "{}", t.id),
                Action::Shell { apply, revert, .. } => {
                    assert!(!apply.is_empty() && !revert.is_empty(), "{}", t.id)
                }
                _ => {}
            }
        }
    }
}

#[test]
fn guids_are_valid() {
    for t in &catalog().tweaks {
        for a in &t.actions {
            let guids: Vec<&str> = match a {
                Action::PowerSetting { subgroup, setting, .. } => vec![subgroup, setting],
                Action::PowerPlan(p) => vec![&p.source, &p.guid, &p.fallback],
                _ => continue,
            };
            for g in guids {
                assert_eq!(find_guid(g).as_deref(), Some(g), "{}: bad guid {g}", t.id);
            }
        }
    }
}

#[test]
fn shell_commands_use_known_tools() {
    let allowed = ["powercfg.exe", "bcdedit.exe", "powershell.exe"];
    for t in &catalog().tweaks {
        for a in &t.actions {
            if let Action::Shell { apply, revert, .. } = a {
                for c in apply.iter().chain(revert) {
                    assert!(allowed.contains(&c.program.as_str()), "{}: {}", t.id, c.program);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// engine round-trips on a simulated fresh Windows 11
// ---------------------------------------------------------------------------

#[test]
fn every_tweak_starts_not_applied() {
    let e = engine(fresh());
    for t in &catalog().tweaks {
        assert_eq!(e.status(t), TweakStatus::NotApplied, "{}", t.id);
    }
}

#[test]
fn every_tweak_applies_and_reverts_exactly() {
    for t in &catalog().tweaks {
        let mut e = engine(fresh());
        let before = state(&e);
        e.apply(t).unwrap_or_else(|err| panic!("{}: {err}", t.id));
        assert_eq!(e.status(t), TweakStatus::Applied, "{} after apply", t.id);
        assert!(e.has_backup(&t.id));
        if t.reversible() {
            e.revert(t).unwrap_or_else(|err| panic!("{} revert: {err}", t.id));
            assert_eq!(e.status(t), TweakStatus::NotApplied, "{} after revert", t.id);
            let after = state(&e);
            assert!(
                after == before,
                "{}: revert did not restore the machine:\n{}",
                t.id,
                diff(&after, &before)
            );
            assert!(!e.has_backup(&t.id));
        } else {
            let err = e.revert(t).unwrap_err();
            assert!(matches!(err, EngineError::Partial(_)), "{}", t.id);
        }
    }
}

#[test]
fn all_tweaks_together_then_revert_all() {
    let mut e = engine(fresh());
    let before = state(&e);
    let c = catalog();
    for t in &c.tweaks {
        e.apply(t).unwrap_or_else(|err| panic!("{}: {err}", t.id));
    }
    for t in &c.tweaks {
        assert_eq!(e.status(t), TweakStatus::Applied, "{}", t.id);
    }
    for t in c.tweaks.iter().rev().filter(|t| t.reversible()) {
        e.revert(t).unwrap_or_else(|err| panic!("{}: {err}", t.id));
    }
    let mut after = state(&e);
    // removed apps cannot come back – restore them in the comparison
    after.appx = before.appx.clone();
    after.paths = before.paths.clone();
    after.flags.retain(|k, _| k != "shell:apps.onedrive");
    let mut b = before.clone();
    b.flags.retain(|k, _| k != "shell:apps.onedrive");
    assert!(after == b, "{}", diff(&after, &b));
}

#[test]
fn reset_to_defaults_without_backup() {
    for t in catalog().tweaks.iter().filter(|t| t.reversible()) {
        let mut e = engine(fresh());
        e.apply(t).unwrap();
        e.backups.remove(&t.id); // simulate lost backups
        e.revert(t).unwrap_or_else(|err| panic!("{}: {err}", t.id));
        assert_eq!(e.status(t), TweakStatus::NotApplied, "{} after reset", t.id);
    }
}

fn fail_pattern(a: &Action) -> String {
    match a {
        Action::Reg { key, name, .. } => format!(r"{key}\{name}"),
        Action::RegEachSubkey { name, .. } => format!(r"\{name}"),
        Action::Service { name, .. } => format!("service {name}"),
        Action::Task { path, .. } => format!("task {path}"),
        Action::PowerSetting { setting, .. } => format!("power setting {setting}"),
        Action::PowerPlan(p) => format!("power {}", p.guid),
        Action::AppxRemove { package } => format!("appx {package}"),
        Action::Shell { apply, .. } => apply.last().unwrap().to_string(),
    }
    .to_ascii_lowercase()
}

#[test]
fn failed_apply_rolls_back_everything() {
    // irreversible actions (app removal) cannot be rolled back by nature
    for t in catalog()
        .tweaks
        .iter()
        .filter(|t| t.actions.len() >= 2 && t.reversible())
    {
        let mut m = fresh();
        m.fail_writes_containing = Some(fail_pattern(t.actions.last().unwrap()));
        let mut e = engine(m);
        let before = state(&e);
        let err = e.apply(t).expect_err(&t.id);
        assert!(matches!(err, EngineError::Failed { .. }), "{}: {err}", t.id);
        let after = state(&e);
        assert!(
            after == before,
            "{}: failed apply left changes behind:\n{}",
            t.id,
            diff(&after, &before)
        );
        assert!(!e.has_backup(&t.id));
    }
}

#[test]
fn reapply_keeps_original_backup() {
    let t = catalog().get("performance.menu_show_delay").unwrap();
    let mut e = engine(fresh());
    e.apply(t).unwrap();
    let first = e.backups.get(&t.id).unwrap().clone();
    e.apply(t).unwrap();
    assert_eq!(e.backups.get(&t.id).unwrap(), &first);
    e.revert(t).unwrap();
    assert_eq!(
        e.sys
            .reg_read(Hive::Hkcu, r"Control Panel\Desktop", "MenuShowDelay")
            .unwrap(),
        Some(RegValue::Sz("400".into()))
    );
}

#[test]
fn power_plan_is_created_and_removed() {
    use crate::catalog::power_consts::*;
    let t = catalog().get("power.ultimate_plan").unwrap();
    let mut e = engine(fresh());
    assert!(!e.sys.power_scheme_exists(FLUFF_ULTIMATE).unwrap());
    e.apply(t).unwrap();
    assert_eq!(e.sys.power_active_scheme().unwrap(), FLUFF_ULTIMATE);
    e.revert(t).unwrap();
    assert_eq!(e.sys.power_active_scheme().unwrap(), BALANCED);
    assert!(!e.sys.power_scheme_exists(FLUFF_ULTIMATE).unwrap());
}

#[test]
fn power_settings_target_active_scheme() {
    let t = catalog().get("power.cpu_min_100").unwrap();
    let mut e = engine(fresh());
    let plan = catalog().get("power.ultimate_plan").unwrap();
    e.apply(plan).unwrap();
    e.apply(t).unwrap();
    assert_eq!(e.status(t), TweakStatus::Applied);
    // switching back to Balanced: the setting there was never changed
    e.revert(plan).unwrap();
    assert_eq!(e.status(t), TweakStatus::NotApplied);
}

#[test]
fn classic_context_menu_cleans_created_keys() {
    let t = catalog().get("interface.classic_context_menu").unwrap();
    let mut e = engine(fresh());
    let clsid = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    e.apply(t).unwrap();
    assert!(
        e.sys
            .reg_key_exists(Hive::Hkcu, &format!(r"{clsid}\InprocServer32"))
            .unwrap()
    );
    e.revert(t).unwrap();
    assert!(!e.sys.reg_key_exists(Hive::Hkcu, clsid).unwrap());
}

#[test]
fn unsupported_build_is_detected() {
    let t = catalog().get("privacy.recall_off").unwrap();
    let mut m = fresh();
    m.state.reg_set(
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
        RegValue::Sz("22631".into()),
    );
    let mut e = engine(m);
    assert_eq!(e.status(t), TweakStatus::Unsupported);
    assert!(matches!(e.apply(t), Err(EngineError::Unsupported)));
}

#[test]
fn missing_services_and_tasks_are_unsupported() {
    let t = catalog().get("services.fax").unwrap();
    let e = engine(MockSystem::new());
    assert_eq!(e.status(t), TweakStatus::Unsupported);
    let t = catalog().get("privacy.telemetry_tasks").unwrap();
    assert_eq!(e.status(t), TweakStatus::Unsupported);
}

#[test]
fn admin_is_required_for_machine_wide_tweaks() {
    let mut m = fresh();
    m.admin = false;
    let mut e = engine(m);
    let hklm = catalog().get("performance.priority_separation").unwrap();
    assert!(matches!(e.apply(hklm), Err(EngineError::NeedsAdmin)));
    let hkcu = catalog().get("interface.file_extensions").unwrap();
    assert!(!hkcu.needs_admin());
    e.apply(hkcu).unwrap();
}

#[test]
fn partial_status() {
    let t = catalog().get("gaming.mouse_accel_off").unwrap();
    let mut e = engine(fresh());
    e.sys
        .reg_write(
            Hive::Hkcu,
            r"Control Panel\Mouse",
            "MouseSpeed",
            &RegValue::Sz("0".into()),
        )
        .unwrap();
    assert_eq!(e.status(t), TweakStatus::Partial);
}

#[test]
fn backups_persist_across_engine_instances() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("backups.json");
    let t = catalog().get("privacy.telemetry").unwrap();
    let m = fresh();
    let mut e = Engine::new(Box::new(m), BackupStore::load(&path).unwrap());
    e.apply(t).unwrap();
    let applied_state = state(&e);
    // a new process: same machine, fresh engine, backups from disk
    let mut m2 = fresh();
    m2.state = applied_state;
    let mut e2 = Engine::new(Box::new(m2), BackupStore::load(&path).unwrap());
    assert!(e2.has_backup(&t.id));
    e2.revert(t).unwrap();
    assert_eq!(state(&e2), fresh().state);
    assert!(BackupStore::load(&path).unwrap().is_empty());
}

// ---------------------------------------------------------------------------
// property test: revert restores arbitrary pre-existing user values
// ---------------------------------------------------------------------------

mod prop {
    use super::*;
    use proptest::prelude::*;

    fn arb_value() -> impl Strategy<Value = Option<RegValue>> {
        prop_oneof![
            Just(None),
            any::<u32>().prop_map(|v| Some(RegValue::Dword(v))),
            "[a-z0-9]{0,6}".prop_map(|s| Some(RegValue::Sz(s))),
        ]
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]

        #[test]
        fn revert_restores_random_prior_state(
            idx in 0usize..1000,
            values in proptest::collection::vec(arb_value(), 1..16),
        ) {
            let reg_tweaks: Vec<&Tweak> = catalog()
                .tweaks
                .iter()
                .filter(|t| t.actions.iter().all(|a| matches!(a, Action::Reg { .. })))
                .collect();
            let t = reg_tweaks[idx % reg_tweaks.len()];
            let mut m = fresh();
            for (a, v) in t.actions.iter().zip(values.iter().cycle()) {
                if let Action::Reg { hive, key, name, .. } = a {
                    match v {
                        Some(v) => m.state.reg_set(*hive, key, name, v.clone()),
                        None => m.state.reg_remove(*hive, key, name),
                    }
                }
            }
            let mut e = engine(m);
            let before = state(&e);
            e.apply(t).unwrap();
            prop_assert_eq!(e.status(t), TweakStatus::Applied);
            e.revert(t).unwrap();
            let after = state(&e);
            prop_assert!(after == before, "{}", diff(&after, &before));
        }
    }
}
