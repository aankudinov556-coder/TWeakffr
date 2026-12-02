//! User preferences and on-disk locations.

use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemePref {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: ThemePref,
    /// Play UI animations (off = reduced motion).
    pub animations: bool,
    pub show_mascot: bool,
    pub restore_point_before_apply: bool,
    /// Show the "Security" danger zone in the sidebar.
    pub show_danger_zone: bool,
    pub ui_scale: f32,
    pub first_run: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::Ru,
            theme: ThemePref::System,
            animations: true,
            show_mascot: true,
            restore_point_before_apply: true,
            show_danger_zone: true,
            ui_scale: 1.0,
            first_run: true,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .map(|mut s: Settings| {
                s.ui_scale = s.ui_scale.clamp(0.75, 2.0);
                s
            })
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), crate::backup::StoreError> {
        crate::backup::write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }
}

/// Where the app keeps its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPaths {
    pub dir: PathBuf,
}

impl AppPaths {
    pub const APP_DIR: &'static str = "FluffOS Tuner";

    /// Resolution order:
    /// 1. `FLUFFOS_TUNER_HOME` environment variable;
    /// 2. portable mode: a `portable.txt` next to the executable;
    /// 3. `%LOCALAPPDATA%\FluffOS Tuner` (or the platform data dir).
    pub fn detect() -> Self {
        if let Some(dir) = std::env::var_os("FLUFFOS_TUNER_HOME") {
            return Self { dir: dir.into() };
        }
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
            && dir.join("portable.txt").exists()
        {
            return Self {
                dir: dir.join("FluffOS Tuner Data"),
            };
        }
        let base = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir);
        Self {
            dir: base.join(Self::APP_DIR),
        }
    }

    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Data of a `--demo` session. Its backups and journal live in a `demo`
    /// subfolder, so a simulated session can never leave backups behind
    /// that a real session would then "revert" onto the real registry.
    pub fn demo(&self) -> Self {
        Self {
            dir: self.dir.join("demo"),
        }
    }

    pub fn settings(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    pub fn backups(&self) -> PathBuf {
        self.dir.join("backups.json")
    }

    pub fn journal(&self) -> PathBuf {
        self.dir.join("journal.jsonl")
    }

    /// Optional user mascot overrides (`<pose>.png`).
    pub fn mascot_dir(&self) -> PathBuf {
        self.dir.join("mascot")
    }
}

/// Exported configuration: the list of applied tweak ids.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportedConfig {
    pub app: String,
    pub version: String,
    pub tweaks: Vec<String>,
}

impl ExportedConfig {
    pub fn new(tweaks: Vec<String>) -> Self {
        Self {
            app: "FluffOS Tuner".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            tweaks,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("serializable")
    }

    /// Parses an exported file and drops ids unknown to this build.
    pub fn from_json(s: &str, known: impl Fn(&str) -> bool) -> Result<Self, String> {
        let mut cfg: ExportedConfig = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if cfg.app != "FluffOS Tuner" {
            return Err("not a FluffOS Tuner config".into());
        }
        cfg.tweaks.retain(|t| known(t));
        cfg.tweaks.dedup();
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_data_is_kept_apart_from_real_data() {
        let real = AppPaths::at("/data/FluffOS Tuner");
        let demo = real.demo();
        assert_ne!(demo.backups(), real.backups());
        assert_ne!(demo.journal(), real.journal());
        assert!(demo.backups().starts_with(&real.dir), "still inside the app folder");
    }

    #[test]
    fn settings_roundtrip_and_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("s.json");
        assert_eq!(Settings::load(&p), Settings::default());
        let s = Settings {
            lang: Lang::En,
            theme: ThemePref::Dark,
            ui_scale: 1.25,
            ..Default::default()
        };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
    }

    #[test]
    fn settings_tolerate_partial_and_bad_values() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("s.json");
        std::fs::write(&p, r#"{"lang":"En","ui_scale":9.0}"#).unwrap();
        let s = Settings::load(&p);
        assert_eq!(s.lang, Lang::En);
        assert_eq!(s.ui_scale, 2.0);
        assert!(s.animations);
        std::fs::write(&p, "garbage").unwrap();
        assert_eq!(Settings::load(&p), Settings::default());
    }

    #[test]
    fn export_import() {
        let cfg = ExportedConfig::new(vec!["a.b".into(), "x.y".into()]);
        let back = ExportedConfig::from_json(&cfg.to_json(), |id| id == "a.b").unwrap();
        assert_eq!(back.tweaks, vec!["a.b"]);
        assert!(ExportedConfig::from_json("{}", |_| true).is_err());
        assert!(ExportedConfig::from_json(r#"{"app":"Other","version":"1","tweaks":[]}"#, |_| true).is_err());
    }

    #[test]
    fn paths_layout() {
        let p = AppPaths::at("/x");
        assert_eq!(p.settings(), PathBuf::from("/x/settings.json"));
        assert_eq!(p.backups(), PathBuf::from("/x/backups.json"));
        assert_eq!(p.journal(), PathBuf::from("/x/journal.jsonl"));
    }
}
