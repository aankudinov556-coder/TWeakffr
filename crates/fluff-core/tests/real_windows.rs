//! Tests against the REAL Windows backend. They change the system, so they
//! only run when `FLUFF_REAL_SYSTEM=1` is set — CI does this on disposable
//! `windows-latest` runners. Never set it on your own PC.
#![cfg(windows)]

use fluff_core::backup::BackupStore;
use fluff_core::windows::WindowsSystem;
use fluff_core::{Action, Engine, RegValue, System, TweakStatus, catalog};

fn enabled() -> bool {
    let on = std::env::var_os("FLUFF_REAL_SYSTEM").is_some();
    if !on {
        eprintln!("FLUFF_REAL_SYSTEM not set — skipping real-system test");
    }
    on
}

fn engine() -> Engine {
    Engine::new(Box::new(WindowsSystem::new()), BackupStore::memory())
}

/// Every registry value a tweak touches, read straight from the registry.
fn reg_snapshot(sys: &dyn System, id: &str) -> Vec<(String, Option<RegValue>)> {
    let mut out = Vec::new();
    for a in &catalog().get(id).unwrap().actions {
        match a {
            Action::Reg { hive, key, name, .. } => {
                out.push((format!(r"{hive}\{key}\{name}"), sys.reg_read(*hive, key, name).unwrap()));
            }
            Action::RegEachSubkey { hive, key, name, .. } => {
                for s in sys.reg_subkeys(*hive, key).unwrap() {
                    let k = format!(r"{key}\{s}");
                    out.push((format!(r"{hive}\{k}\{name}"), sys.reg_read(*hive, &k, name).unwrap()));
                }
            }
            Action::Service { name, .. } => {
                out.push((
                    format!("svc {name}"),
                    sys.service_start(name).unwrap().map(|s| RegValue::Dword(s.as_dword())),
                ));
            }
            _ => {}
        }
    }
    out
}

#[test]
fn every_status_probe_works_on_real_windows() {
    if !enabled() {
        return;
    }
    let e = engine();
    let os = e.sys.os_info();
    println!("OS: {} (admin: {})", os.pretty(), e.sys.is_admin());
    let mut unknown = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for t in &catalog().tweaks {
        let s = e.status(t);
        *counts
            .entry(format!("{s:?}").split('(').next().unwrap().to_owned())
            .or_insert(0) += 1;
        if let TweakStatus::Unknown(err) = &s {
            unknown.push(format!("{}: {err}", t.id));
        }
    }
    println!("status histogram: {counts:?}");
    assert!(unknown.is_empty(), "probes failed:\n{}", unknown.join("\n"));
}

#[test]
fn real_apply_and_revert_restores_exact_state() {
    if !enabled() {
        return;
    }
    let ids = [
        "interface.file_extensions",
        "interface.classic_context_menu",
        "performance.menu_show_delay",
        "performance.priority_separation",
        "performance.ntfs_8dot3",
        "privacy.telemetry",
        "privacy.advertising_id",
        "gaming.game_dvr_off",
        "gaming.mouse_accel_off",
        "network.throttling_off",
        "network.nagle_off",
        "updates.no_auto_restart",
        "services.retail_demo",
        "privacy.telemetry_tasks",
        "power.usb_suspend_off",
        "power.ultimate_plan",
    ];
    let mut e = engine();
    let mut tested = 0;
    for id in ids {
        let t = catalog().get(id).unwrap();
        let before = e.status(t);
        if before == TweakStatus::Unsupported || before.is_applied() {
            println!("skip {id}: {before:?}");
            continue;
        }
        let snap = reg_snapshot(&*e.sys, id);
        let plan_before = e.sys.power_active_scheme().unwrap();
        e.apply(t).unwrap_or_else(|err| panic!("{id} apply: {err}"));
        assert_eq!(e.status(t), TweakStatus::Applied, "{id} after apply");
        e.revert(t).unwrap_or_else(|err| panic!("{id} revert: {err}"));
        assert_eq!(e.status(t), before, "{id} after revert");
        assert_eq!(reg_snapshot(&*e.sys, id), snap, "{id}: registry not restored exactly");
        assert_eq!(
            e.sys.power_active_scheme().unwrap(),
            plan_before,
            "{id}: power plan changed"
        );
        println!("ok {id}");
        tested += 1;
    }
    assert!(tested >= 8, "only {tested} tweaks could be tested on this runner");
}

#[test]
fn created_keys_are_removed_and_missing_services_skipped_on_real_windows() {
    if !enabled() {
        return;
    }
    use fluff_core::{Category, Hive, Restart, Risk, Tweak};
    let key = r"Software\FluffOSTunerRealTest";
    let t = Tweak {
        id: "test.rollback".into(),
        category: Category::Interface,
        risk: Risk::Safe,
        restart: Restart::None,
        min_build: 0,
        recommended: false,
        actions: vec![
            Action::Reg {
                hive: Hive::Hkcu,
                key: format!(r"{key}\A"),
                name: "x".into(),
                value: RegValue::Dword(1),
                default: None,
            },
            // a service that does not exist is skipped as "not applicable"
            Action::Service {
                name: "FluffOSDefinitelyMissingSvc".into(),
                start: fluff_core::StartType::Disabled,
                default: fluff_core::StartType::Manual,
            },
            Action::Reg {
                hive: Hive::Hkcu,
                key: format!(r"{key}\B"),
                name: "y".into(),
                value: RegValue::Dword(1),
                default: None,
            },
        ],
    };
    let mut e = engine();
    // the missing service is skipped (not applicable), so apply succeeds…
    e.apply(&t).unwrap();
    e.revert(&t).unwrap();
    assert!(
        !e.sys.reg_key_exists(Hive::Hkcu, key).unwrap(),
        "test keys must be cleaned up"
    );
}
