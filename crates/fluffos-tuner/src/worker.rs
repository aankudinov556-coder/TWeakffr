//! Owns the [`Engine`] and does all system work off the UI thread.
//!
//! In tests an *inline* worker processes commands synchronously so UI tests
//! are deterministic.

use fluff_core::backup::{BackupStore, now_unix};
use fluff_core::cleaner::{self, CleanResult, ScanResult};
use fluff_core::journal::{Entry, EntryKind, Journal};
use fluff_core::settings::{AppPaths, ExportedConfig};
use fluff_core::{Engine, Restart, TweakStatus, catalog};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Refresh,
    Apply { ids: Vec<String>, restore_point: bool },
    Revert(Vec<String>),
    Reset(Vec<String>),
    RestorePoint,
    Scan,
    Clean(Vec<&'static str>),
    EmptyRecycleBin,
    RestartExplorer,
    Export(PathBuf),
    Import(PathBuf),
    ClearJournal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpKind {
    Apply,
    Revert,
    Reset,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SysInfo {
    pub os: String,
    pub build: u32,
    pub gpus: Vec<String>,
    pub admin: bool,
    pub simulated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Info(SysInfo),
    Statuses(Vec<(String, TweakStatus)>),
    RefreshDone,
    Progress {
        done: usize,
        total: usize,
        current: String,
    },
    OpDone {
        kind: OpKind,
        ok: Vec<String>,
        failed: Vec<(String, String)>,
        restart: Option<Restart>,
        warnings: Vec<String>,
    },
    Backups(Vec<(String, u64)>),
    Journal(Vec<Entry>),
    RestorePoint(Result<(), String>),
    ScanDone(Vec<(&'static str, ScanResult)>),
    CleanDone(CleanResult),
    Exported(Result<PathBuf, String>),
    Imported(Result<usize, String>),
}

struct Inner {
    engine: Engine,
    journal: Journal,
    simulated: bool,
}

pub struct Worker {
    tx: Option<Sender<Cmd>>,
    rx: Option<Receiver<Event>>,
    inline: Option<(Box<Inner>, VecDeque<Event>)>,
}

impl Worker {
    fn make_inner(simulated: bool, paths: &AppPaths, persist: bool) -> Inner {
        let backups = if persist {
            BackupStore::load(paths.backups()).unwrap_or_else(|_| BackupStore::memory())
        } else {
            BackupStore::memory()
        };
        let journal = if persist {
            Journal::load(paths.journal())
        } else {
            Journal::memory()
        };
        Inner {
            engine: Engine::new(fluff_core::platform_system(simulated), backups),
            journal,
            simulated: fluff_core::is_simulated(simulated),
        }
    }

    /// Background thread worker. A `--demo` session keeps its backups and
    /// journal apart from the real ones (see [`AppPaths::demo`]).
    pub fn spawn(ctx: egui::Context, demo: bool, paths: AppPaths) -> Self {
        let paths = if demo { paths.demo() } else { paths };
        let (ctx_tx, ctx_rx) = channel::<Cmd>();
        let (ev_tx, ev_rx) = channel::<Event>();
        std::thread::Builder::new()
            .name("fluff-worker".into())
            .spawn(move || {
                let mut inner = Self::make_inner(demo, &paths, true);
                let mut emit = |e: Event| {
                    let _ = ev_tx.send(e);
                    ctx.request_repaint();
                };
                inner.startup(&mut emit);
                while let Ok(cmd) = ctx_rx.recv() {
                    inner.handle(cmd, &mut emit);
                }
            })
            .expect("spawn worker thread");
        Self {
            tx: Some(ctx_tx),
            rx: Some(ev_rx),
            inline: None,
        }
    }

    /// Synchronous worker on a simulated machine (tests). Backups/journal
    /// are persisted under `paths` when `persist` is true.
    pub fn inline(paths: &AppPaths, persist: bool) -> Self {
        let mut inner = Self::make_inner(true, paths, persist);
        let mut q = VecDeque::new();
        inner.startup(&mut |e| q.push_back(e));
        Self {
            tx: None,
            rx: None,
            inline: Some((Box::new(inner), q)),
        }
    }

    pub fn send(&mut self, cmd: Cmd) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(cmd);
        } else if let Some((inner, q)) = &mut self.inline {
            let mut out = Vec::new();
            inner.handle(cmd, &mut |e| out.push(e));
            q.extend(out);
        }
    }

    pub fn poll(&mut self) -> Vec<Event> {
        if let Some(rx) = &self.rx {
            rx.try_iter().collect()
        } else if let Some((_, q)) = &mut self.inline {
            q.drain(..).collect()
        } else {
            Vec::new()
        }
    }

    /// Direct engine access for tests (inline mode only).
    pub fn engine(&self) -> Option<&Engine> {
        self.inline.as_ref().map(|(i, _)| &i.engine)
    }
}

impl Inner {
    fn startup(&mut self, emit: &mut dyn FnMut(Event)) {
        let os = self.engine.sys.os_info();
        emit(Event::Info(SysInfo {
            os: os.pretty(),
            build: os.build,
            gpus: self.engine.sys.gpu_names(),
            admin: self.engine.sys.is_admin(),
            simulated: self.simulated,
        }));
        self.refresh(emit);
        self.emit_backups(emit);
        emit(Event::Journal(self.journal.entries.clone()));
    }

    fn refresh(&mut self, emit: &mut dyn FnMut(Event)) {
        let mut batch = Vec::new();
        for t in &catalog().tweaks {
            batch.push((t.id.clone(), self.engine.status(t)));
            if batch.len() >= 16 {
                emit(Event::Statuses(std::mem::take(&mut batch)));
            }
        }
        if !batch.is_empty() {
            emit(Event::Statuses(batch));
        }
        emit(Event::RefreshDone);
    }

    fn emit_backups(&self, emit: &mut dyn FnMut(Event)) {
        emit(Event::Backups(
            self.engine
                .backups
                .tweaks
                .values()
                .map(|b| (b.tweak_id.clone(), b.created))
                .collect(),
        ));
    }

    fn status_of(&self, ids: &[String]) -> Vec<(String, TweakStatus)> {
        ids.iter()
            .filter_map(|id| catalog().get(id))
            .map(|t| (t.id.clone(), self.engine.status(t)))
            .collect()
    }

    fn handle(&mut self, cmd: Cmd, emit: &mut dyn FnMut(Event)) {
        match cmd {
            Cmd::Refresh => self.refresh(emit),
            Cmd::Apply { ids, restore_point } => {
                if restore_point && !ids.is_empty() {
                    let r = self.create_point();
                    emit(Event::RestorePoint(r));
                }
                self.batch(OpKind::Apply, ids, emit);
            }
            Cmd::Revert(ids) => self.batch(OpKind::Revert, ids, emit),
            Cmd::Reset(ids) => self.batch(OpKind::Reset, ids, emit),
            Cmd::RestorePoint => {
                let r = self.create_point();
                emit(Event::RestorePoint(r));
                emit(Event::Journal(self.journal.entries.clone()));
            }
            Cmd::Scan => {
                let mut out = Vec::new();
                for t in cleaner::TARGETS {
                    let r = if self.simulated {
                        fake_scan(t.id)
                    } else {
                        let roots = cleaner::resolve_roots(t, |s| self.engine.sys.expand_env(s));
                        cleaner::scan(&roots, t.pattern)
                    };
                    out.push((t.id, r));
                }
                emit(Event::ScanDone(out));
            }
            Cmd::Clean(ids) => {
                let mut total = CleanResult::default();
                for id in ids {
                    let Some(t) = cleaner::target(id) else { continue };
                    let r = if self.simulated {
                        let s = fake_scan(id);
                        CleanResult {
                            freed: s.bytes,
                            deleted: s.files,
                            skipped: 0,
                        }
                    } else {
                        let roots = cleaner::resolve_roots(t, |s| self.engine.sys.expand_env(s));
                        cleaner::clean(&roots, t.pattern)
                    };
                    total.freed += r.freed;
                    total.deleted += r.deleted;
                    total.skipped += r.skipped;
                }
                self.journal.push(
                    EntryKind::Cleanup,
                    None,
                    format!("{} ({} files)", cleaner::format_bytes(total.freed), total.deleted),
                );
                emit(Event::CleanDone(total));
                emit(Event::Journal(self.journal.entries.clone()));
            }
            Cmd::EmptyRecycleBin => {
                let _ = self.engine.sys.empty_recycle_bin();
                self.journal.push(EntryKind::Cleanup, None, "Recycle Bin");
                emit(Event::Journal(self.journal.entries.clone()));
            }
            Cmd::RestartExplorer => {
                let _ = self.engine.sys.restart_explorer();
            }
            Cmd::Export(path) => {
                let ids: Vec<String> = catalog()
                    .tweaks
                    .iter()
                    .filter(|t| self.engine.status(t).is_applied())
                    .map(|t| t.id.clone())
                    .collect();
                let r = std::fs::write(&path, ExportedConfig::new(ids).to_json())
                    .map(|_| path.clone())
                    .map_err(|e| e.to_string());
                emit(Event::Exported(r));
            }
            Cmd::Import(path) => {
                let parsed = std::fs::read_to_string(&path)
                    .map_err(|e| e.to_string())
                    .and_then(|s| ExportedConfig::from_json(&s, |id| catalog().get(id).is_some()));
                match parsed {
                    Ok(cfg) => {
                        let n = cfg.tweaks.len();
                        emit(Event::Imported(Ok(n)));
                        self.batch(OpKind::Apply, cfg.tweaks, emit);
                    }
                    Err(e) => emit(Event::Imported(Err(e))),
                }
            }
            Cmd::ClearJournal => {
                self.journal.clear();
                emit(Event::Journal(Vec::new()));
            }
        }
    }

    fn create_point(&mut self) -> Result<(), String> {
        let r = self
            .engine
            .sys
            .create_restore_point("FluffOS Tuner")
            .map_err(|e| e.to_string());
        match &r {
            Ok(()) => self.journal.push(EntryKind::RestorePoint, None, "FluffOS Tuner"),
            Err(e) => self
                .journal
                .push(EntryKind::Failed, None, format!("restore point: {e}")),
        }
        r
    }

    fn batch(&mut self, kind: OpKind, ids: Vec<String>, emit: &mut dyn FnMut(Event)) {
        let total = ids.len();
        let mut ok = Vec::new();
        let mut failed = Vec::new();
        let mut warnings = Vec::new();
        let mut restart: Option<Restart> = None;
        for (i, id) in ids.iter().enumerate() {
            emit(Event::Progress {
                done: i,
                total,
                current: id.clone(),
            });
            let Some(t) = catalog().get(id) else {
                failed.push((id.clone(), "unknown tweak".into()));
                continue;
            };
            let res = match kind {
                OpKind::Apply => self.engine.apply(t),
                OpKind::Revert => self.engine.revert(t),
                OpKind::Reset => self.engine.reset_default(t),
            };
            match res {
                Ok(o) => {
                    restart = match (restart, o.restart) {
                        (Some(Restart::Reboot), _) | (_, Some(Restart::Reboot)) => Some(Restart::Reboot),
                        (a, b) => a.or(b),
                    };
                    warnings.extend(o.warnings);
                    let entry = match kind {
                        OpKind::Apply => EntryKind::Applied,
                        OpKind::Revert => EntryKind::Reverted,
                        OpKind::Reset => EntryKind::Reset,
                    };
                    self.journal.push(entry, Some(id), String::new());
                    ok.push(id.clone());
                }
                Err(e) => {
                    self.journal.push(EntryKind::Failed, Some(id), e.to_string());
                    failed.push((id.clone(), e.to_string()));
                }
            }
        }
        emit(Event::Progress {
            done: total,
            total,
            current: String::new(),
        });
        emit(Event::Statuses(self.status_of(&ids)));
        emit(Event::OpDone {
            kind,
            ok,
            failed,
            restart,
            warnings,
        });
        self.emit_backups(emit);
        emit(Event::Journal(self.journal.entries.clone()));
    }
}

/// Plausible, deterministic sizes for the simulated machine.
fn fake_scan(id: &str) -> ScanResult {
    let (mb, files) = match id {
        "user_temp" => (1240.0, 3120),
        "windows_temp" => (310.0, 412),
        "update_cache" => (2150.0, 96),
        "delivery_optimization" => (880.0, 31),
        "thumbnails" => (96.0, 12),
        "shader_cache" => (1530.0, 2210),
        "crash_dumps" => (412.0, 18),
        "logs" => (64.0, 40),
        _ => (0.0, 0),
    };
    ScanResult {
        bytes: (mb * 1024.0 * 1024.0) as u64,
        files,
    }
}

/// Default export location: Documents\FluffOS-Tuner.json
pub fn default_export_path() -> PathBuf {
    dirs_document().join("FluffOS-Tuner.json")
}

fn dirs_document() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Documents"))
        .filter(|p| p.exists())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir)
}

/// Seconds since the epoch → age for tests.
pub fn age_secs(ts: u64) -> u64 {
    now_unix().saturating_sub(ts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worker() -> (Worker, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let w = Worker::inline(&AppPaths::at(dir.path()), true);
        (w, dir)
    }

    #[test]
    fn startup_reports_info_and_every_status() {
        let (mut w, _d) = worker();
        let ev = w.poll();
        assert!(matches!(&ev[0], Event::Info(i) if i.simulated && i.build == 26100));
        let n: usize = ev
            .iter()
            .map(|e| if let Event::Statuses(v) = e { v.len() } else { 0 })
            .sum();
        assert_eq!(n, catalog().len());
        assert!(ev.contains(&Event::RefreshDone));
    }

    #[test]
    fn apply_and_revert_cycle_emits_events() {
        let (mut w, dir) = worker();
        w.poll();
        w.send(Cmd::Apply {
            ids: vec!["gaming.game_mode".into(), "privacy.telemetry".into()],
            restore_point: true,
        });
        let ev = w.poll();
        assert!(ev.iter().any(|e| matches!(e, Event::RestorePoint(Ok(())))));
        assert!(ev.iter().any(
            |e| matches!(e, Event::OpDone { kind: OpKind::Apply, ok, failed, .. } if ok.len() == 2 && failed.is_empty())
        ));
        assert!(ev.iter().any(|e| matches!(e, Event::Backups(b) if b.len() == 2)));
        assert!(dir.path().join("backups.json").exists());
        assert!(dir.path().join("journal.jsonl").exists());

        w.send(Cmd::Revert(vec!["gaming.game_mode".into()]));
        let ev = w.poll();
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::Statuses(s) if s[0].1 == TweakStatus::NotApplied))
        );
        assert!(ev.iter().any(|e| matches!(e, Event::Backups(b) if b.len() == 1)));
    }

    #[test]
    fn restart_requirement_is_aggregated() {
        let (mut w, _d) = worker();
        w.poll();
        w.send(Cmd::Apply {
            ids: vec!["interface.file_extensions".into(), "performance.ntfs_8dot3".into()],
            restore_point: false,
        });
        let ev = w.poll();
        assert!(ev.iter().any(|e| matches!(
            e,
            Event::OpDone {
                restart: Some(Restart::Reboot),
                ..
            }
        )));
    }

    #[test]
    fn simulated_cleanup_never_touches_disk() {
        let (mut w, _d) = worker();
        w.poll();
        w.send(Cmd::Scan);
        let ev = w.poll();
        let Event::ScanDone(r) = &ev[0] else { panic!("{ev:?}") };
        assert_eq!(r.len(), cleaner::TARGETS.len());
        w.send(Cmd::Clean(vec!["user_temp", "update_cache"]));
        let ev = w.poll();
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::CleanDone(c) if c.freed > 3_000_000_000))
        );
    }

    #[test]
    fn export_import() {
        let (mut w, dir) = worker();
        w.poll();
        w.send(Cmd::Apply {
            ids: vec!["gaming.game_mode".into()],
            restore_point: false,
        });
        w.poll();
        let path = dir.path().join("cfg.json");
        w.send(Cmd::Export(path.clone()));
        assert!(matches!(&w.poll()[0], Event::Exported(Ok(_))));
        assert!(std::fs::read_to_string(&path).unwrap().contains("gaming.game_mode"));
        w.send(Cmd::Import(path));
        assert!(w.poll().iter().any(|e| matches!(e, Event::Imported(Ok(1)))));
        w.send(Cmd::Import(dir.path().join("missing.json")));
        assert!(w.poll().iter().any(|e| matches!(e, Event::Imported(Err(_)))));
    }

    #[test]
    fn failures_are_reported_not_panicking() {
        let (mut w, _d) = worker();
        w.poll();
        w.send(Cmd::Apply {
            ids: vec!["nope.nope".into()],
            restore_point: false,
        });
        let ev = w.poll();
        assert!(
            ev.iter()
                .any(|e| matches!(e, Event::OpDone { failed, .. } if failed.len() == 1))
        );
    }
}
