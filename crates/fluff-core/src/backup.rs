//! Persistent snapshots of the state that existed before a tweak was applied.
//!
//! Every backup entry stores the *action itself* next to its snapshot, so a
//! backup stays restorable even if a later version of the catalog changes
//! the tweak definition.

use crate::model::{Action, RegValue, StartType};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// State of one action before it was applied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Snapshot {
    Reg {
        prev: Option<RegValue>,
        /// When the key did not exist: the deepest ancestor that existed
        /// (`""` = hive root). Keys created below it are removed on restore.
        created_below: Option<String>,
    },
    RegEach {
        entries: Vec<(String, Option<RegValue>)>,
    },
    Service {
        prev: StartType,
    },
    Task {
        prev: bool,
    },
    PowerSetting {
        scheme: String,
        ac: u32,
        dc: u32,
    },
    PowerPlan {
        prev_active: String,
        created: bool,
    },
    Shell {
        was_applied: bool,
    },
    Appx {
        was_installed: bool,
    },
    /// The action did not apply to this machine (service/task missing...).
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupEntry {
    pub action: Action,
    pub snapshot: Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TweakBackup {
    pub tweak_id: String,
    /// Unix timestamp (seconds).
    pub created: u64,
    pub entries: Vec<BackupEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupStore {
    #[serde(default = "format_version")]
    pub version: u32,
    #[serde(default)]
    pub tweaks: BTreeMap<String, TweakBackup>,
    #[serde(skip)]
    path: Option<PathBuf>,
}

fn format_version() -> u32 {
    1
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("I/O error on {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

impl BackupStore {
    /// In-memory store (never written to disk).
    pub fn memory() -> Self {
        Self {
            version: format_version(),
            ..Default::default()
        }
    }

    /// Loads the store from `path`. A missing file gives an empty store; a
    /// corrupted file is moved aside to `*.corrupt` so it is never silently
    /// overwritten.
    pub fn load(path: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let path = path.into();
        let mut store = match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<BackupStore>(&text) {
                Ok(s) => s,
                Err(_) => {
                    let aside = path.with_extension("json.corrupt");
                    let _ = std::fs::rename(&path, &aside);
                    Self::memory()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::memory(),
            Err(e) => {
                return Err(StoreError::Io {
                    path: path.display().to_string(),
                    source: e,
                });
            }
        };
        store.path = Some(path);
        Ok(store)
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Atomically writes the store (temp file + rename).
    pub fn save(&self) -> Result<(), StoreError> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        write_atomic(path, serde_json::to_string_pretty(self)?.as_bytes())
    }

    pub fn get(&self, id: &str) -> Option<&TweakBackup> {
        self.tweaks.get(id)
    }

    pub fn contains(&self, id: &str) -> bool {
        self.tweaks.contains_key(id)
    }

    /// Keeps the oldest backup: re-applying a tweak must not overwrite the
    /// original pre-tweak state.
    pub fn insert_if_absent(&mut self, backup: TweakBackup) -> bool {
        if self.tweaks.contains_key(&backup.tweak_id) {
            return false;
        }
        self.tweaks.insert(backup.tweak_id.clone(), backup);
        true
    }

    pub fn remove(&mut self, id: &str) -> Option<TweakBackup> {
        self.tweaks.remove(id)
    }

    pub fn len(&self) -> usize {
        self.tweaks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tweaks.is_empty()
    }
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let io = |source| StoreError::Io {
        path: path.display().to_string(),
        source,
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(io)?;
    std::fs::rename(&tmp, path).map_err(io)?;
    Ok(())
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Hive;

    fn sample() -> TweakBackup {
        TweakBackup {
            tweak_id: "perf.x".into(),
            created: 42,
            entries: vec![BackupEntry {
                action: Action::Reg {
                    hive: Hive::Hkcu,
                    key: r"Control Panel\Desktop".into(),
                    name: "MenuShowDelay".into(),
                    value: RegValue::Sz("0".into()),
                    default: Some(RegValue::Sz("400".into())),
                },
                snapshot: Snapshot::Reg {
                    prev: Some(RegValue::Sz("400".into())),
                    created_below: None,
                },
            }],
        }
    }

    #[test]
    fn roundtrip_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("backups.json");
        let mut store = BackupStore::load(&path).unwrap();
        assert!(store.is_empty());
        assert!(store.insert_if_absent(sample()));
        store.save().unwrap();
        let loaded = BackupStore::load(&path).unwrap();
        assert_eq!(loaded.tweaks, store.tweaks);
        assert_eq!(loaded.len(), 1);
    }

    #[test]
    fn keeps_oldest_backup() {
        let mut store = BackupStore::memory();
        assert!(store.insert_if_absent(sample()));
        let mut newer = sample();
        newer.created = 99;
        assert!(!store.insert_if_absent(newer));
        assert_eq!(store.get("perf.x").unwrap().created, 42);
    }

    #[test]
    fn corrupted_file_is_moved_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("backups.json");
        std::fs::write(&path, "{ not json").unwrap();
        let store = BackupStore::load(&path).unwrap();
        assert!(store.is_empty());
        assert!(dir.path().join("backups.json.corrupt").exists());
        assert!(!path.exists());
    }
}
