//! Applies, detects and reverts tweaks.
//!
//! Guarantees:
//! * **Atomic apply** – if any action fails, every action already executed is
//!   rolled back from its snapshot, so the PC is left as it was.
//! * **Exact revert** – reverting restores the captured pre-tweak state
//!   (including deleting values/keys that did not exist before).
//! * **Reset** – without a backup, a tweak can be reset to stock Windows
//!   defaults declared in the catalog.

use crate::backup::{BackupEntry, BackupStore, Snapshot, TweakBackup, now_unix};
use crate::model::{Action, Probe, RegValue, Restart, Tweak, TweakStatus};
use crate::system::{SysError, System, parent_key};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("not supported on this Windows build")]
    Unsupported,
    #[error("administrator rights are required")]
    NeedsAdmin,
    #[error("action `{action}` failed: {source} (changes were rolled back)")]
    Failed { action: String, source: SysError },
    #[error("some actions could not be restored: {0:?}")]
    Partial(Vec<String>),
    #[error("could not save backups: {0}")]
    Store(#[from] crate::backup::StoreError),
}

/// Result of a successful operation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub restart: Option<Restart>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionState {
    Applied,
    NotApplied,
    NotApplicable,
    Error(String),
}

pub struct Engine {
    pub sys: Box<dyn System>,
    pub backups: BackupStore,
    os_build: u32,
}

impl Engine {
    pub fn new(sys: Box<dyn System>, backups: BackupStore) -> Self {
        let os_build = sys.os_info().build;
        Self {
            sys,
            backups,
            os_build,
        }
    }

    pub fn os_build(&self) -> u32 {
        self.os_build
    }

    // ------------------------------------------------------------------
    // detection
    // ------------------------------------------------------------------

    pub fn action_state(&self, action: &Action) -> ActionState {
        let sys = &*self.sys;
        let res: Result<ActionState, SysError> = (|| {
            Ok(match action {
                Action::Reg {
                    hive,
                    key,
                    name,
                    value,
                    ..
                } => bool_state(sys.reg_read(*hive, key, name)?.as_ref() == Some(value)),
                Action::RegEachSubkey {
                    hive,
                    key,
                    name,
                    value,
                    ..
                } => {
                    let subs = sys.reg_subkeys(*hive, key)?;
                    if subs.is_empty() {
                        ActionState::NotApplicable
                    } else {
                        let mut all = true;
                        for s in &subs {
                            if sys.reg_read(*hive, &format!(r"{key}\{s}"), name)?.as_ref()
                                != Some(value)
                            {
                                all = false;
                                break;
                            }
                        }
                        bool_state(all)
                    }
                }
                Action::Service { name, start, .. } => match sys.service_start(name)? {
                    None => ActionState::NotApplicable,
                    Some(cur) => bool_state(cur == *start),
                },
                Action::Task { path, enabled, .. } => match sys.task_enabled(path)? {
                    None => ActionState::NotApplicable,
                    Some(cur) => bool_state(cur == *enabled),
                },
                Action::PowerSetting {
                    subgroup,
                    setting,
                    ac,
                    dc,
                    ..
                } => {
                    let scheme = sys.power_active_scheme()?;
                    match sys.power_read(&scheme, subgroup, setting) {
                        Err(SysError::NotFound(_)) => ActionState::NotApplicable,
                        Err(e) => return Err(e),
                        Ok((cur_ac, cur_dc)) => {
                            bool_state(cur_ac == *ac && dc.is_none_or(|dc| dc == cur_dc))
                        }
                    }
                }
                Action::PowerPlan(plan) => {
                    bool_state(sys.power_active_scheme()?.eq_ignore_ascii_case(&plan.guid))
                }
                Action::Shell { probe, .. } => bool_state(self.probe(probe)?),
                Action::AppxRemove { package } => bool_state(!sys.appx_installed(package)?),
            })
        })();
        res.unwrap_or_else(|e| ActionState::Error(e.to_string()))
    }

    fn probe(&self, probe: &Probe) -> Result<bool, SysError> {
        let sys = &*self.sys;
        Ok(match probe {
            Probe::RegEquals {
                hive,
                key,
                name,
                value,
            } => sys.reg_read(*hive, key, name)?.as_ref() == Some(value),
            Probe::LineStartsWith { cmd, prefix } => {
                let out = sys.exec_probe(cmd)?;
                let prefix = prefix.to_ascii_lowercase();
                out.stdout
                    .lines()
                    .any(|l| l.trim_start().to_ascii_lowercase().starts_with(&prefix))
            }
            Probe::OutputEquals { cmd, expect } => {
                let out = sys.exec_probe(cmd)?;
                out.stdout.trim().eq_ignore_ascii_case(expect.trim())
            }
            Probe::PathAbsent(path) => !sys.path_exists(path),
        })
    }

    pub fn status(&self, tweak: &Tweak) -> TweakStatus {
        if self.os_build != 0 && self.os_build < tweak.min_build {
            return TweakStatus::Unsupported;
        }
        let mut applied = 0usize;
        let mut total = 0usize;
        for a in &tweak.actions {
            match self.action_state(a) {
                ActionState::Applied => {
                    applied += 1;
                    total += 1;
                }
                ActionState::NotApplied => total += 1,
                ActionState::NotApplicable => {}
                ActionState::Error(e) => return TweakStatus::Unknown(e),
            }
        }
        if total == 0 {
            TweakStatus::Unsupported
        } else if applied == total {
            TweakStatus::Applied
        } else if applied == 0 {
            TweakStatus::NotApplied
        } else {
            TweakStatus::Partial
        }
    }

    // ------------------------------------------------------------------
    // apply
    // ------------------------------------------------------------------

    pub fn apply(&mut self, tweak: &Tweak) -> Result<Outcome, EngineError> {
        if self.status(tweak) == TweakStatus::Unsupported {
            return Err(EngineError::Unsupported);
        }
        if tweak.needs_admin() && !self.sys.is_admin() {
            return Err(EngineError::NeedsAdmin);
        }
        let mut done: Vec<BackupEntry> = Vec::with_capacity(tweak.actions.len());
        for action in &tweak.actions {
            let snapshot = match self.capture(action) {
                Ok(s) => s,
                Err(e) => {
                    self.rollback(&done);
                    return Err(EngineError::Failed {
                        action: action.describe(),
                        source: e,
                    });
                }
            };
            if let Err(e) = self.execute(action, &snapshot) {
                // best effort: undo partial effects of the failed action too
                let _ = self.restore(action, &snapshot);
                self.rollback(&done);
                return Err(EngineError::Failed {
                    action: action.describe(),
                    source: e,
                });
            }
            done.push(BackupEntry {
                action: action.clone(),
                snapshot,
            });
        }
        let inserted = self.backups.insert_if_absent(TweakBackup {
            tweak_id: tweak.id.clone(),
            created: now_unix(),
            entries: done,
        });
        if inserted {
            self.backups.save()?;
        }
        Ok(Outcome {
            restart: restart_of(tweak),
            warnings: Vec::new(),
        })
    }

    fn rollback(&mut self, done: &[BackupEntry]) {
        for entry in done.iter().rev() {
            let _ = self.restore(&entry.action, &entry.snapshot);
        }
    }

    fn capture(&self, action: &Action) -> Result<Snapshot, SysError> {
        let sys = &*self.sys;
        Ok(match action {
            Action::Reg {
                hive, key, name, ..
            } => {
                let created_below = if sys.reg_key_exists(*hive, key)? {
                    None
                } else {
                    let mut cur = parent_key(key);
                    loop {
                        match cur {
                            None => break Some(String::new()),
                            Some(k) if sys.reg_key_exists(*hive, k)? => break Some(k.to_owned()),
                            Some(k) => cur = parent_key(k),
                        }
                    }
                };
                Snapshot::Reg {
                    prev: sys.reg_read(*hive, key, name)?,
                    created_below,
                }
            }
            Action::RegEachSubkey {
                hive, key, name, ..
            } => {
                let mut entries = Vec::new();
                for s in sys.reg_subkeys(*hive, key)? {
                    let v = sys.reg_read(*hive, &format!(r"{key}\{s}"), name)?;
                    entries.push((s, v));
                }
                if entries.is_empty() {
                    Snapshot::Skipped
                } else {
                    Snapshot::RegEach { entries }
                }
            }
            Action::Service { name, .. } => match sys.service_start(name)? {
                Some(prev) => Snapshot::Service { prev },
                None => Snapshot::Skipped,
            },
            Action::Task { path, .. } => match sys.task_enabled(path)? {
                Some(prev) => Snapshot::Task { prev },
                None => Snapshot::Skipped,
            },
            Action::PowerSetting {
                subgroup, setting, ..
            } => {
                let scheme = sys.power_active_scheme()?;
                match sys.power_read(&scheme, subgroup, setting) {
                    Ok((ac, dc)) => Snapshot::PowerSetting { scheme, ac, dc },
                    Err(SysError::NotFound(_)) => Snapshot::Skipped,
                    Err(e) => return Err(e),
                }
            }
            Action::PowerPlan(plan) => Snapshot::PowerPlan {
                prev_active: sys.power_active_scheme()?,
                created: !sys.power_scheme_exists(&plan.guid)?,
            },
            Action::Shell { probe, .. } => Snapshot::Shell {
                was_applied: self.probe(probe)?,
            },
            Action::AppxRemove { package } => Snapshot::Appx {
                was_installed: sys.appx_installed(package)?,
            },
        })
    }

    fn execute(&mut self, action: &Action, snapshot: &Snapshot) -> Result<(), SysError> {
        if matches!(snapshot, Snapshot::Skipped) {
            return Ok(());
        }
        let sys = &mut *self.sys;
        match action {
            Action::Reg {
                hive,
                key,
                name,
                value,
                ..
            } => sys.reg_write(*hive, key, name, value),
            Action::RegEachSubkey {
                hive,
                key,
                name,
                value,
                ..
            } => {
                if let Snapshot::RegEach { entries } = snapshot {
                    for (s, _) in entries {
                        sys.reg_write(*hive, &format!(r"{key}\{s}"), name, value)?;
                    }
                }
                Ok(())
            }
            Action::Service { name, start, .. } => sys.set_service_start(name, *start),
            Action::Task { path, enabled, .. } => sys.set_task_enabled(path, *enabled),
            Action::PowerSetting {
                subgroup,
                setting,
                ac,
                dc,
                ..
            } => {
                let Snapshot::PowerSetting {
                    scheme,
                    dc: cur_dc,
                    ..
                } = snapshot
                else {
                    return Ok(());
                };
                sys.power_write(scheme, subgroup, setting, *ac, dc.unwrap_or(*cur_dc))?;
                sys.power_set_active(scheme)
            }
            Action::PowerPlan(plan) => {
                if !sys.power_scheme_exists(&plan.guid)? {
                    sys.power_duplicate(&plan.source, &plan.guid, &plan.name)?;
                }
                sys.power_set_active(&plan.guid)
            }
            Action::Shell { apply, .. } => run_all(sys, apply),
            Action::AppxRemove { package } => {
                if sys.appx_installed(package)? {
                    sys.appx_remove(package)?;
                }
                Ok(())
            }
        }
    }

    // ------------------------------------------------------------------
    // revert / reset
    // ------------------------------------------------------------------

    fn restore(&mut self, action: &Action, snapshot: &Snapshot) -> Result<(), SysError> {
        let sys = &mut *self.sys;
        match (action, snapshot) {
            (_, Snapshot::Skipped) => Ok(()),
            (
                Action::Reg {
                    hive, key, name, ..
                },
                Snapshot::Reg {
                    prev,
                    created_below,
                },
            ) => {
                match prev {
                    Some(v) => sys.reg_write(*hive, key, name, v)?,
                    None => sys.reg_delete_value(*hive, key, name)?,
                }
                if let Some(anc) = created_below {
                    let mut cur = Some(key.as_str());
                    while let Some(k) = cur {
                        if k.eq_ignore_ascii_case(anc) || !sys.reg_delete_key_if_empty(*hive, k)? {
                            break;
                        }
                        cur = parent_key(k);
                    }
                }
                Ok(())
            }
            (
                Action::RegEachSubkey {
                    hive, key, name, ..
                },
                Snapshot::RegEach { entries },
            ) => {
                for (s, prev) in entries {
                    let k = format!(r"{key}\{s}");
                    if !sys.reg_key_exists(*hive, &k)? {
                        continue; // interface disappeared
                    }
                    match prev {
                        Some(v) => sys.reg_write(*hive, &k, name, v)?,
                        None => sys.reg_delete_value(*hive, &k, name)?,
                    }
                }
                Ok(())
            }
            (Action::Service { name, .. }, Snapshot::Service { prev }) => {
                sys.set_service_start(name, *prev)
            }
            (Action::Task { path, .. }, Snapshot::Task { prev }) => {
                sys.set_task_enabled(path, *prev)
            }
            (
                Action::PowerSetting {
                    subgroup, setting, ..
                },
                Snapshot::PowerSetting { scheme, ac, dc },
            ) => {
                if !sys.power_scheme_exists(scheme)? {
                    return Ok(());
                }
                sys.power_write(scheme, subgroup, setting, *ac, *dc)?;
                let active = sys.power_active_scheme()?;
                sys.power_set_active(&active)
            }
            (
                Action::PowerPlan(plan),
                Snapshot::PowerPlan {
                    prev_active,
                    created,
                },
            ) => {
                let target = if sys.power_scheme_exists(prev_active)? {
                    prev_active.as_str()
                } else {
                    plan.fallback.as_str()
                };
                sys.power_set_active(target)?;
                if *created && sys.power_scheme_exists(&plan.guid)? {
                    sys.power_delete(&plan.guid)?;
                }
                Ok(())
            }
            (Action::Shell { revert, .. }, Snapshot::Shell { was_applied }) => {
                if *was_applied {
                    Ok(())
                } else {
                    run_all(sys, revert)
                }
            }
            (Action::AppxRemove { package }, Snapshot::Appx { was_installed }) => {
                if *was_installed && !sys.appx_installed(package)? {
                    Err(SysError::Unsupported(format!(
                        "{package} was removed and must be reinstalled from Microsoft Store"
                    )))
                } else {
                    Ok(())
                }
            }
            (a, s) => Err(SysError::Other(format!(
                "snapshot {s:?} does not match action {}",
                a.describe()
            ))),
        }
    }

    /// Restores the pre-tweak state from the backup, or resets to Windows
    /// defaults when there is no backup.
    pub fn revert(&mut self, tweak: &Tweak) -> Result<Outcome, EngineError> {
        if tweak.needs_admin() && !self.sys.is_admin() {
            return Err(EngineError::NeedsAdmin);
        }
        let Some(backup) = self.backups.get(&tweak.id).cloned() else {
            return self.reset_default(tweak);
        };
        let mut errors = Vec::new();
        for entry in backup.entries.iter().rev() {
            if let Err(e) = self.restore(&entry.action, &entry.snapshot) {
                errors.push(format!("{}: {e}", entry.action.describe()));
            }
        }
        if errors.is_empty() {
            self.backups.remove(&tweak.id);
            self.backups.save()?;
            Ok(Outcome {
                restart: restart_of(tweak),
                warnings: Vec::new(),
            })
        } else {
            Err(EngineError::Partial(errors))
        }
    }

    /// Writes the stock Windows defaults declared in the catalog.
    pub fn reset_default(&mut self, tweak: &Tweak) -> Result<Outcome, EngineError> {
        if tweak.needs_admin() && !self.sys.is_admin() {
            return Err(EngineError::NeedsAdmin);
        }
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        for action in tweak.actions.iter().rev() {
            if let Err(e) = self.reset_action(action, &mut warnings) {
                errors.push(format!("{}: {e}", action.describe()));
            }
        }
        if errors.is_empty() {
            if self.backups.remove(&tweak.id).is_some() {
                self.backups.save()?;
            }
            Ok(Outcome {
                restart: restart_of(tweak),
                warnings,
            })
        } else {
            Err(EngineError::Partial(errors))
        }
    }

    fn reset_action(&mut self, action: &Action, warnings: &mut Vec<String>) -> Result<(), SysError> {
        let sys = &mut *self.sys;
        match action {
            Action::Reg {
                hive,
                key,
                name,
                default,
                ..
            } => write_or_delete(sys, *hive, key, name, default.as_ref()),
            Action::RegEachSubkey {
                hive,
                key,
                name,
                default,
                ..
            } => {
                for s in sys.reg_subkeys(*hive, key)? {
                    write_or_delete(sys, *hive, &format!(r"{key}\{s}"), name, default.as_ref())?;
                }
                Ok(())
            }
            Action::Service { name, default, .. } => {
                if sys.service_start(name)?.is_some() {
                    sys.set_service_start(name, *default)?;
                }
                Ok(())
            }
            Action::Task { path, default, .. } => {
                if sys.task_enabled(path)?.is_some() {
                    sys.set_task_enabled(path, *default)?;
                }
                Ok(())
            }
            Action::PowerSetting {
                subgroup,
                setting,
                default_ac,
                default_dc,
                ..
            } => {
                let scheme = sys.power_active_scheme()?;
                match sys.power_read(&scheme, subgroup, setting) {
                    Err(SysError::NotFound(_)) => Ok(()),
                    Err(e) => Err(e),
                    Ok(_) => {
                        sys.power_write(&scheme, subgroup, setting, *default_ac, *default_dc)?;
                        sys.power_set_active(&scheme)
                    }
                }
            }
            Action::PowerPlan(plan) => {
                if sys.power_active_scheme()?.eq_ignore_ascii_case(&plan.guid) {
                    sys.power_set_active(&plan.fallback)?;
                }
                if sys.power_scheme_exists(&plan.guid)? {
                    sys.power_delete(&plan.guid)?;
                }
                Ok(())
            }
            Action::Shell { revert, .. } => run_all(sys, revert),
            Action::AppxRemove { package } => {
                if !sys.appx_installed(package)? {
                    warnings.push(format!(
                        "{package}: reinstall it from Microsoft Store if you need it"
                    ));
                }
                Ok(())
            }
        }
    }

    // ------------------------------------------------------------------
    // misc
    // ------------------------------------------------------------------

    pub fn has_backup(&self, id: &str) -> bool {
        self.backups.contains(id)
    }
}

fn bool_state(applied: bool) -> ActionState {
    if applied {
        ActionState::Applied
    } else {
        ActionState::NotApplied
    }
}

fn restart_of(tweak: &Tweak) -> Option<Restart> {
    match tweak.restart {
        Restart::None => None,
        r => Some(r),
    }
}

fn write_or_delete(
    sys: &mut dyn System,
    hive: crate::model::Hive,
    key: &str,
    name: &str,
    value: Option<&RegValue>,
) -> Result<(), SysError> {
    match value {
        Some(v) => sys.reg_write(hive, key, name, v),
        None => {
            if sys.reg_key_exists(hive, key)? {
                sys.reg_delete_value(hive, key, name)
            } else {
                Ok(())
            }
        }
    }
}

fn run_all(sys: &mut dyn System, cmds: &[crate::model::Cmd]) -> Result<(), SysError> {
    for c in cmds {
        let out = sys.exec(c)?;
        if out.code != 0 && !c.allow_fail {
            return Err(SysError::Command {
                cmd: c.to_string(),
                code: out.code,
                stderr: out.stderr.trim().to_owned(),
            });
        }
    }
    Ok(())
}
