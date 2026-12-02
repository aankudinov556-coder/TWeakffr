//! End-to-end tests of the `fluffctl` binary in demo mode.

use std::process::Command;

fn fluffctl(home: &std::path::Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_fluffctl"))
        .args(args)
        .env("FLUFFOS_TUNER_HOME", home)
        .output()
        .expect("run fluffctl");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn help_and_info() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, out, _) = fluffctl(dir.path(), &["--help"]);
    assert!(ok);
    assert!(out.contains("USAGE"));
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "info"]);
    assert!(ok);
    assert!(out.contains("Windows 11 Pro 24H2"), "{out}");
    assert!(out.contains("NVIDIA"));
}

#[test]
fn list_shows_every_tweak() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "list"]);
    assert!(ok);
    assert_eq!(out.lines().count(), fluff_core::catalog().len());
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "--lang", "ru", "list", "gaming"]);
    assert!(ok);
    assert!(out.contains("Игровой режим"), "{out}");
    let (ok, _, err) = fluffctl(dir.path(), &["--demo", "list", "nope"]);
    assert!(!ok);
    assert!(err.contains("unknown category"));
}

#[test]
fn apply_writes_backup_and_refuses_dangerous() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, out, _) = fluffctl(
        dir.path(),
        &["--demo", "apply", "performance.menu_show_delay", "privacy.telemetry"],
    );
    assert!(ok, "{out}");
    assert!(out.contains("2 applied, 0 failed"));
    // a demo session never writes next to the real backups
    assert!(!dir.path().join("backups.json").exists());
    let backups = std::fs::read_to_string(dir.path().join("demo").join("backups.json")).unwrap();
    assert!(backups.contains("performance.menu_show_delay"));
    assert!(backups.contains("MenuShowDelay"));

    let (ok, _, err) = fluffctl(dir.path(), &["--demo", "apply", "security.vbs_off"]);
    assert!(!ok);
    assert!(err.contains("--yes-dangerous"));
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "apply", "security.vbs_off", "--yes-dangerous"]);
    assert!(ok, "{out}");
}

#[test]
fn profiles_and_dry_run() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "profiles"]);
    assert!(ok);
    for p in ["recommended", "gaming", "privacy", "laptop", "debloat", "maximum"] {
        assert!(out.contains(p), "{p} missing");
    }
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "profile", "gaming", "--dry-run"]);
    assert!(ok);
    assert!(out.contains("→ gaming.game_mode"));
    assert!(!dir.path().join("backups.json").exists(), "dry run must not write");
    assert!(
        !dir.path().join("demo").join("backups.json").exists(),
        "dry run must not write"
    );
}

#[test]
fn export_import_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cfg.json");
    std::fs::write(
        &file,
        r#"{"app":"FluffOS Tuner","version":"0.1.0","tweaks":["gaming.game_mode","does.not_exist"]}"#,
    )
    .unwrap();
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "import", file.to_str().unwrap()]);
    assert!(ok, "{out}");
    assert!(out.contains("1 applied"));
    let (ok, out, _) = fluffctl(dir.path(), &["--demo", "export", file.to_str().unwrap()]);
    assert!(ok, "{out}");
}

#[test]
fn unknown_things_fail_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let (ok, _, err) = fluffctl(dir.path(), &["--demo", "apply", "nope.nope"]);
    assert!(!ok);
    assert!(err.contains("unknown tweak"));
    let (ok, _, err) = fluffctl(dir.path(), &["--demo", "frobnicate"]);
    assert!(!ok);
    assert!(err.contains("unknown command"));
    let (ok, _, _) = fluffctl(dir.path(), &["--lang", "de", "list"]);
    assert!(!ok);
}
