//! Append-only history of everything the app changed.

use crate::backup::now_unix;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryKind {
    Applied,
    Reverted,
    Reset,
    Failed,
    Cleanup,
    RestorePoint,
    Info,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub ts: u64,
    pub kind: EntryKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tweak: Option<String>,
    pub message: String,
}

pub struct Journal {
    path: Option<PathBuf>,
    pub entries: Vec<Entry>,
    max: usize,
}

impl Journal {
    pub const DEFAULT_MAX: usize = 1000;

    pub fn memory() -> Self {
        Self {
            path: None,
            entries: Vec::new(),
            max: Self::DEFAULT_MAX,
        }
    }

    /// Loads a JSON-lines journal; unreadable lines are skipped.
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let entries = std::fs::read_to_string(&path)
            .map(|s| {
                s.lines()
                    .filter_map(|l| serde_json::from_str::<Entry>(l).ok())
                    .collect()
            })
            .unwrap_or_default();
        let mut j = Self {
            path: Some(path),
            entries,
            max: Self::DEFAULT_MAX,
        };
        j.trim();
        j
    }

    fn trim(&mut self) {
        if self.entries.len() > self.max {
            let drop = self.entries.len() - self.max;
            self.entries.drain(..drop);
        }
    }

    pub fn push(&mut self, kind: EntryKind, tweak: Option<&str>, message: impl Into<String>) {
        let entry = Entry {
            ts: now_unix(),
            kind,
            tweak: tweak.map(str::to_owned),
            message: message.into(),
        };
        if let Some(path) = &self.path {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                if let Ok(line) = serde_json::to_string(&entry) {
                    let _ = writeln!(f, "{line}");
                }
            }
        }
        self.entries.push(entry);
        if self.entries.len() > self.max * 2 {
            self.trim();
            self.rewrite();
        }
    }

    fn rewrite(&self) {
        if let Some(path) = &self.path {
            let text: String = self
                .entries
                .iter()
                .filter_map(|e| serde_json::to_string(e).ok())
                .map(|l| l + "\n")
                .collect();
            let _ = crate::backup::write_atomic(path, text.as_bytes());
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        if let Some(path) = &self.path {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persists_and_reloads() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal.jsonl");
        let mut j = Journal::load(&path);
        j.push(EntryKind::Applied, Some("perf.x"), "ok");
        j.push(EntryKind::Failed, None, "boom");
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"garbage line\n")
            .unwrap();
        let j2 = Journal::load(&path);
        assert_eq!(j2.entries.len(), 2);
        assert_eq!(j2.entries[0].tweak.as_deref(), Some("perf.x"));
        assert_eq!(j2.entries[1].kind, EntryKind::Failed);
    }

    #[test]
    fn trims_to_max() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal.jsonl");
        let mut j = Journal::load(&path);
        j.max = 5;
        for i in 0..20 {
            j.push(EntryKind::Info, None, format!("{i}"));
        }
        assert!(j.entries.len() <= 10);
        let reloaded = Journal::load(&path);
        assert!(reloaded.entries.len() <= Journal::DEFAULT_MAX);
        assert_eq!(j.entries.last().unwrap().message, "19");
    }

    #[test]
    fn clear_removes_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("journal.jsonl");
        let mut j = Journal::load(&path);
        j.push(EntryKind::Info, None, "x");
        assert!(path.exists());
        j.clear();
        assert!(!path.exists());
        assert!(j.entries.is_empty());
    }
}
