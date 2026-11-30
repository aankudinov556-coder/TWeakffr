//! In-memory implementation of [`System`] used by tests, the CLI `--demo`
//! mode and the GUI when running on non-Windows hosts.
//!
//! The mock models the registry case-insensitively (like Windows), keeps
//! services in the registry, and lets tests attach command handlers that
//! simulate the side effects of `powercfg`, `bcdedit`, PowerShell, etc.

use crate::model::{Action, Cmd, CmdOutput, Hive, Probe, RegValue, StartType, Tweak};
use crate::system::{SysError, SysResult, System, expand_env_with};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MockKey {
    /// lowercase name -> (original name, value)
    pub values: BTreeMap<String, (String, RegValue)>,
}

/// Observable machine state. Two states compare equal when the machine
/// looks identical to Windows (used by round-trip tests).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MockState {
    /// (hive, lowercase path) -> key
    pub keys: BTreeMap<(Hive, String), MockKey>,
    /// lowercase task path -> enabled
    pub tasks: BTreeMap<String, bool>,
    pub active_scheme: String,
    /// scheme guid -> (subgroup, setting) -> (ac, dc)
    pub schemes: BTreeMap<String, BTreeMap<(String, String), (u32, u32)>>,
    pub scheme_names: BTreeMap<String, String>,
    pub appx: BTreeSet<String>,
    /// lowercase paths that exist
    pub paths: BTreeSet<String>,
    /// generic on/off switches used by simulated commands
    pub flags: BTreeMap<String, bool>,
    pub restore_points: Vec<String>,
}

fn norm(s: &str) -> String {
    s.trim_matches('\\').to_ascii_lowercase()
}

impl MockState {
    pub fn reg_get(&self, hive: Hive, key: &str, name: &str) -> Option<&RegValue> {
        self.keys
            .get(&(hive, norm(key)))
            .and_then(|k| k.values.get(&name.to_ascii_lowercase()))
            .map(|(_, v)| v)
    }

    pub fn reg_set(&mut self, hive: Hive, key: &str, name: &str, value: RegValue) {
        // create all ancestors
        let key = key.trim_matches('\\');
        let mut cur = String::new();
        for part in key.split('\\') {
            if !cur.is_empty() {
                cur.push('\\');
            }
            cur.push_str(part);
            self.keys.entry((hive, cur.to_ascii_lowercase())).or_default();
        }
        self.keys
            .get_mut(&(hive, norm(key)))
            .expect("created above")
            .values
            .insert(name.to_ascii_lowercase(), (name.to_owned(), value));
    }

    pub fn reg_remove(&mut self, hive: Hive, key: &str, name: &str) {
        if let Some(k) = self.keys.get_mut(&(hive, norm(key))) {
            k.values.remove(&name.to_ascii_lowercase());
        }
    }

    pub fn ensure_key(&mut self, hive: Hive, key: &str) {
        let key = key.trim_matches('\\');
        let mut cur = String::new();
        for part in key.split('\\') {
            if !cur.is_empty() {
                cur.push('\\');
            }
            cur.push_str(part);
            self.keys.entry((hive, cur.to_ascii_lowercase())).or_default();
        }
    }

    fn has_subkeys(&self, hive: Hive, key: &str) -> bool {
        let prefix = format!("{}\\", norm(key));
        self.keys
            .range((hive, prefix.clone())..)
            .next()
            .is_some_and(|((h, k), _)| *h == hive && k.starts_with(&prefix))
    }

    pub fn add_service(&mut self, name: &str, start: StartType) {
        self.reg_set(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Services\{name}"),
            "Start",
            RegValue::Dword(start.as_dword()),
        );
    }

    pub fn flag(&self, name: &str) -> bool {
        self.flags.get(name).copied().unwrap_or(false)
    }
}

type ExecHandler = Arc<dyn Fn(&mut MockState) -> CmdOutput + Send + Sync>;
type ProbeHandler = Arc<dyn Fn(&MockState) -> CmdOutput + Send + Sync>;

/// Mock operating system.
#[derive(Clone, Default)]
pub struct MockSystem {
    pub state: MockState,
    pub admin: bool,
    /// Every executed (mutating) command, as displayed text.
    pub exec_log: Vec<String>,
    exec_handlers: HashMap<String, ExecHandler>,
    probe_handlers: HashMap<String, ProbeHandler>,
    /// Any write whose target contains this (lowercase) substring fails.
    pub fail_writes_containing: Option<String>,
    pub env: BTreeMap<String, String>,
}

impl std::fmt::Debug for MockSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockSystem")
            .field("admin", &self.admin)
            .field("exec_log", &self.exec_log)
            .finish_non_exhaustive()
    }
}

pub const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const HIGH_PERFORMANCE: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const POWER_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";
pub const ULTIMATE_SOURCE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

impl MockSystem {
    /// Completely empty machine.
    pub fn new() -> Self {
        Self {
            admin: true,
            ..Default::default()
        }
    }

    /// A machine that looks like a fresh Windows 11 24H2 install with the
    /// Windows defaults of every action in `tweaks`, so that every tweak is
    /// "not applied" and fully round-trippable.
    pub fn fresh_windows11(tweaks: &[Tweak]) -> Self {
        let mut m = Self::new();
        let s = &mut m.state;
        let nt = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        s.reg_set(Hive::Hklm, nt, "ProductName", RegValue::Sz("Windows 10 Pro".into()));
        s.reg_set(Hive::Hklm, nt, "DisplayVersion", RegValue::Sz("24H2".into()));
        s.reg_set(Hive::Hklm, nt, "CurrentBuildNumber", RegValue::Sz("26100".into()));
        s.reg_set(Hive::Hklm, nt, "UBR", RegValue::Dword(2605));
        s.reg_set(Hive::Hklm, nt, "EditionID", RegValue::Sz("Professional".into()));
        s.reg_set(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\Power",
            "HibernateEnabled",
            RegValue::Dword(1),
        );
        let gpu = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000";
        s.reg_set(
            Hive::Hklm,
            gpu,
            "DriverDesc",
            RegValue::Sz("NVIDIA GeForce RTX 4070".into()),
        );
        for iface in [
            "{2b3c1f0e-1111-4c2a-9f00-a1b2c3d4e5f6}",
            "{7d8e9f00-2222-4b1c-8e11-0f1e2d3c4b5a}",
        ] {
            s.ensure_key(
                Hive::Hklm,
                &format!(r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{iface}"),
            );
        }
        for (guid, name) in [
            (BALANCED, "Balanced"),
            (HIGH_PERFORMANCE, "High performance"),
            (POWER_SAVER, "Power saver"),
            (ULTIMATE_SOURCE, "Ultimate Performance"),
        ] {
            s.schemes.insert(guid.into(), BTreeMap::new());
            s.scheme_names.insert(guid.into(), name.into());
        }
        s.active_scheme = BALANCED.into();
        for env in [
            ("SystemRoot", r"C:\Windows"),
            ("SystemDrive", "C:"),
            ("LOCALAPPDATA", r"C:\Users\byte\AppData\Local"),
            ("APPDATA", r"C:\Users\byte\AppData\Roaming"),
            ("TEMP", r"C:\Users\byte\AppData\Local\Temp"),
            ("ProgramData", r"C:\ProgramData"),
            ("USERPROFILE", r"C:\Users\byte"),
        ] {
            m.env.insert(env.0.to_ascii_uppercase(), env.1.into());
        }
        for t in tweaks {
            m.seed_defaults(t);
        }
        m
    }

    /// Puts the Windows defaults of every action of `tweak` into the state and
    /// installs command simulators for its shell actions.
    pub fn seed_defaults(&mut self, tweak: &Tweak) {
        for action in &tweak.actions {
            match action {
                Action::Reg {
                    hive,
                    key,
                    name,
                    default,
                    ..
                } => {
                    if let Some(d) = default {
                        self.state.reg_set(*hive, key, name, d.clone());
                    }
                }
                Action::RegEachSubkey {
                    hive,
                    key,
                    name,
                    default,
                    ..
                } => {
                    if let Some(d) = default {
                        for sub in self.reg_subkeys(*hive, key).unwrap_or_default() {
                            self.state
                                .reg_set(*hive, &format!(r"{key}\{sub}"), name, d.clone());
                        }
                    }
                }
                Action::Service { name, default, .. } => self.state.add_service(name, *default),
                Action::Task { path, default, .. } => {
                    self.state.tasks.insert(path.to_ascii_lowercase(), *default);
                }
                Action::PowerSetting {
                    subgroup,
                    setting,
                    default_ac,
                    default_dc,
                    ..
                } => {
                    for scheme in self.state.schemes.values_mut() {
                        scheme.insert(
                            (subgroup.to_ascii_lowercase(), setting.to_ascii_lowercase()),
                            (*default_ac, *default_dc),
                        );
                    }
                }
                Action::PowerPlan(_) => {}
                Action::AppxRemove { package } => {
                    self.state.appx.insert(package.to_ascii_lowercase());
                }
                Action::Shell {
                    apply,
                    revert,
                    probe,
                } => self.simulate_shell(&tweak.id, apply, revert, probe),
            }
        }
    }

    /// Installs handlers so that running `apply` makes `probe` report
    /// "applied" and running `revert` makes it report "not applied".
    pub fn simulate_shell(&mut self, id: &str, apply: &[Cmd], revert: &[Cmd], probe: &Probe) {
        let flag = format!("shell:{id}");
        match probe {
            Probe::RegEquals {
                hive,
                key,
                name,
                value,
            } => {
                let original = self.state.reg_get(*hive, key, name).cloned();
                let (h, k, n, v) = (*hive, key.clone(), name.clone(), value.clone());
                if let Some(first) = apply.first() {
                    let (k2, n2) = (k.clone(), n.clone());
                    self.on_exec(first, move |st| {
                        st.reg_set(h, &k2, &n2, v.clone());
                        CmdOutput::ok("")
                    });
                }
                if let Some(first) = revert.first() {
                    self.on_exec(first, move |st| {
                        match &original {
                            Some(o) => st.reg_set(h, &k, &n, o.clone()),
                            None => st.reg_remove(h, &k, &n),
                        }
                        CmdOutput::ok("")
                    });
                }
            }
            Probe::LineStartsWith { cmd, prefix } => {
                let f = flag.clone();
                let prefix = prefix.clone();
                self.on_probe(cmd, move |st| {
                    if st.flag(&f) {
                        CmdOutput::ok(format!("identifier {{current}}\n{prefix}      Yes\n"))
                    } else {
                        CmdOutput::ok("identifier {current}\n")
                    }
                });
                self.flag_handlers(&flag, apply, revert);
            }
            Probe::OutputEquals { cmd, expect } => {
                let f = flag.clone();
                let expect = expect.clone();
                self.on_probe(cmd, move |st| {
                    if st.flag(&f) {
                        CmdOutput::ok(format!("{expect}\r\n"))
                    } else {
                        CmdOutput::ok("<other>\r\n")
                    }
                });
                self.flag_handlers(&flag, apply, revert);
            }
            Probe::PathAbsent(path) => {
                let p = self.expand_env(path).to_ascii_lowercase();
                self.state.paths.insert(p.clone());
                if let Some(last) = apply.last() {
                    let p2 = p.clone();
                    self.on_exec(last, move |st| {
                        st.paths.remove(&p2);
                        CmdOutput::ok("")
                    });
                }
                if let Some(first) = revert.first() {
                    self.on_exec(first, move |st| {
                        st.paths.insert(p.clone());
                        CmdOutput::ok("")
                    });
                }
            }
        }
    }

    fn flag_handlers(&mut self, flag: &str, apply: &[Cmd], revert: &[Cmd]) {
        if let Some(first) = apply.first() {
            let f = flag.to_owned();
            self.on_exec(first, move |st| {
                st.flags.insert(f.clone(), true);
                CmdOutput::ok("")
            });
        }
        if let Some(first) = revert.first() {
            let f = flag.to_owned();
            self.on_exec(first, move |st| {
                // absent == off, so a revert restores the pristine state
                st.flags.remove(&f);
                CmdOutput::ok("")
            });
        }
    }

    pub fn on_exec(
        &mut self,
        cmd: &Cmd,
        f: impl Fn(&mut MockState) -> CmdOutput + Send + Sync + 'static,
    ) {
        self.exec_handlers.insert(cmd_key(cmd), Arc::new(f));
    }

    pub fn on_probe(
        &mut self,
        cmd: &Cmd,
        f: impl Fn(&MockState) -> CmdOutput + Send + Sync + 'static,
    ) {
        self.probe_handlers.insert(cmd_key(cmd), Arc::new(f));
    }

    fn check_write(&self, target: &str) -> SysResult<()> {
        if let Some(pat) = &self.fail_writes_containing {
            if target.to_ascii_lowercase().contains(pat.as_str()) {
                return Err(SysError::AccessDenied(target.to_owned()));
            }
        }
        Ok(())
    }
}

fn cmd_key(cmd: &Cmd) -> String {
    cmd.to_string().to_ascii_lowercase()
}

impl System for MockSystem {
    fn reg_read(&self, hive: Hive, key: &str, name: &str) -> SysResult<Option<RegValue>> {
        Ok(self.state.reg_get(hive, key, name).cloned())
    }

    fn reg_write(&mut self, hive: Hive, key: &str, name: &str, value: &RegValue) -> SysResult<()> {
        self.check_write(&format!(r"{hive}\{key}\{name}"))?;
        self.state.reg_set(hive, key, name, value.clone());
        Ok(())
    }

    fn reg_delete_value(&mut self, hive: Hive, key: &str, name: &str) -> SysResult<()> {
        self.check_write(&format!(r"{hive}\{key}\{name}"))?;
        self.state.reg_remove(hive, key, name);
        Ok(())
    }

    fn reg_key_exists(&self, hive: Hive, key: &str) -> SysResult<bool> {
        Ok(self.state.keys.contains_key(&(hive, norm(key))))
    }

    fn reg_delete_key_if_empty(&mut self, hive: Hive, key: &str) -> SysResult<bool> {
        let k = (hive, norm(key));
        match self.state.keys.get(&k) {
            Some(data) if data.values.is_empty() && !self.state.has_subkeys(hive, key) => {
                self.state.keys.remove(&k);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn reg_subkeys(&self, hive: Hive, key: &str) -> SysResult<Vec<String>> {
        let prefix = format!("{}\\", norm(key));
        let mut out = Vec::new();
        for ((h, k), _) in self.state.keys.range((hive, prefix.clone())..) {
            if *h != hive || !k.starts_with(&prefix) {
                break;
            }
            let rest = &k[prefix.len()..];
            if !rest.contains('\\') {
                out.push(rest.to_owned());
            }
        }
        Ok(out)
    }

    fn set_service_start(&mut self, name: &str, start: StartType) -> SysResult<()> {
        let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
        if !self.reg_key_exists(Hive::Hklm, &key)? {
            return Err(SysError::NotFound(format!("service {name}")));
        }
        self.check_write(&format!("service {name}"))?;
        self.state
            .reg_set(Hive::Hklm, &key, "Start", RegValue::Dword(start.as_dword()));
        Ok(())
    }

    fn task_enabled(&self, path: &str) -> SysResult<Option<bool>> {
        Ok(self.state.tasks.get(&path.to_ascii_lowercase()).copied())
    }

    fn set_task_enabled(&mut self, path: &str, enabled: bool) -> SysResult<()> {
        self.check_write(&format!("task {path}"))?;
        match self.state.tasks.get_mut(&path.to_ascii_lowercase()) {
            Some(v) => {
                *v = enabled;
                Ok(())
            }
            None => Err(SysError::NotFound(format!("task {path}"))),
        }
    }

    fn power_active_scheme(&self) -> SysResult<String> {
        Ok(self.state.active_scheme.clone())
    }

    fn power_set_active(&mut self, scheme: &str) -> SysResult<()> {
        let s = scheme.to_ascii_lowercase();
        if !self.state.schemes.contains_key(&s) {
            return Err(SysError::NotFound(format!("power scheme {scheme}")));
        }
        self.state.active_scheme = s;
        Ok(())
    }

    fn power_scheme_exists(&self, scheme: &str) -> SysResult<bool> {
        Ok(self.state.schemes.contains_key(&scheme.to_ascii_lowercase()))
    }

    fn power_duplicate(&mut self, source: &str, dest: &str, name: &str) -> SysResult<()> {
        self.check_write(&format!("power {dest}"))?;
        let src = self
            .state
            .schemes
            .get(&source.to_ascii_lowercase())
            .cloned()
            .ok_or_else(|| SysError::NotFound(format!("power scheme {source}")))?;
        self.state.schemes.insert(dest.to_ascii_lowercase(), src);
        self.state
            .scheme_names
            .insert(dest.to_ascii_lowercase(), name.to_owned());
        Ok(())
    }

    fn power_delete(&mut self, scheme: &str) -> SysResult<()> {
        let s = scheme.to_ascii_lowercase();
        if self.state.active_scheme == s {
            return Err(SysError::Other("cannot delete the active scheme".into()));
        }
        self.state.schemes.remove(&s);
        self.state.scheme_names.remove(&s);
        Ok(())
    }

    fn power_read(&self, scheme: &str, subgroup: &str, setting: &str) -> SysResult<(u32, u32)> {
        self.state
            .schemes
            .get(&scheme.to_ascii_lowercase())
            .and_then(|s| {
                s.get(&(subgroup.to_ascii_lowercase(), setting.to_ascii_lowercase()))
            })
            .copied()
            .ok_or_else(|| SysError::NotFound(format!("power setting {setting}")))
    }

    fn power_write(
        &mut self,
        scheme: &str,
        subgroup: &str,
        setting: &str,
        ac: u32,
        dc: u32,
    ) -> SysResult<()> {
        self.check_write(&format!("power setting {setting}"))?;
        let s = self
            .state
            .schemes
            .get_mut(&scheme.to_ascii_lowercase())
            .ok_or_else(|| SysError::NotFound(format!("power scheme {scheme}")))?;
        s.insert(
            (subgroup.to_ascii_lowercase(), setting.to_ascii_lowercase()),
            (ac, dc),
        );
        Ok(())
    }

    fn appx_installed(&self, package: &str) -> SysResult<bool> {
        Ok(self.state.appx.contains(&package.to_ascii_lowercase()))
    }

    fn appx_remove(&mut self, package: &str) -> SysResult<()> {
        self.check_write(&format!("appx {package}"))?;
        self.state.appx.remove(&package.to_ascii_lowercase());
        Ok(())
    }

    fn exec(&mut self, cmd: &Cmd) -> SysResult<CmdOutput> {
        let display = cmd.to_string();
        self.check_write(&display)?;
        self.exec_log.push(display);
        match self.exec_handlers.get(&cmd_key(cmd)).cloned() {
            Some(h) => Ok(h(&mut self.state)),
            None => Ok(CmdOutput::ok("")),
        }
    }

    fn exec_probe(&self, cmd: &Cmd) -> SysResult<CmdOutput> {
        match self.probe_handlers.get(&cmd_key(cmd)) {
            Some(h) => Ok(h(&self.state)),
            None => Ok(CmdOutput::ok("")),
        }
    }

    fn expand_env(&self, s: &str) -> String {
        expand_env_with(s, |name| self.env.get(&name.to_ascii_uppercase()).cloned())
    }

    fn path_exists(&self, path: &str) -> bool {
        self.state
            .paths
            .contains(&self.expand_env(path).to_ascii_lowercase())
    }

    fn is_admin(&self) -> bool {
        self.admin
    }

    fn create_restore_point(&mut self, description: &str) -> SysResult<()> {
        self.check_write("restore point")?;
        self.state.restore_points.push(description.to_owned());
        Ok(())
    }

    fn restart_explorer(&mut self) -> SysResult<()> {
        self.exec_log.push("restart explorer".into());
        Ok(())
    }

    fn empty_recycle_bin(&mut self) -> SysResult<()> {
        self.exec_log.push("empty recycle bin".into());
        Ok(())
    }

    fn as_mock(&self) -> Option<&MockSystem> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_case_insensitive_and_creates_parents() {
        let mut m = MockSystem::new();
        m.reg_write(Hive::Hkcu, r"Software\A\B", "Val", &RegValue::Dword(1))
            .unwrap();
        assert_eq!(
            m.reg_read(Hive::Hkcu, r"SOFTWARE\a\b", "VAL").unwrap(),
            Some(RegValue::Dword(1))
        );
        assert!(m.reg_key_exists(Hive::Hkcu, r"software\a").unwrap());
        assert_eq!(m.reg_subkeys(Hive::Hkcu, "Software").unwrap(), vec!["a"]);
        assert!(!m.reg_key_exists(Hive::Hklm, r"software\a").unwrap());
    }

    #[test]
    fn delete_key_only_when_empty() {
        let mut m = MockSystem::new();
        m.reg_write(Hive::Hkcu, r"A\B\C", "x", &RegValue::Dword(1))
            .unwrap();
        assert!(!m.reg_delete_key_if_empty(Hive::Hkcu, r"A\B").unwrap());
        assert!(!m.reg_delete_key_if_empty(Hive::Hkcu, r"A\B\C").unwrap());
        m.reg_delete_value(Hive::Hkcu, r"A\B\C", "x").unwrap();
        assert!(m.reg_delete_key_if_empty(Hive::Hkcu, r"A\B\C").unwrap());
        assert!(m.reg_delete_key_if_empty(Hive::Hkcu, r"A\B").unwrap());
        assert!(m.reg_key_exists(Hive::Hkcu, "A").unwrap());
    }

    #[test]
    fn subkeys_do_not_leak_siblings_with_common_prefix() {
        let mut m = MockSystem::new();
        m.state.ensure_key(Hive::Hklm, r"X\Interfaces\one");
        m.state.ensure_key(Hive::Hklm, r"X\Interfaces\two\deep");
        m.state.ensure_key(Hive::Hklm, r"X\InterfacesOther\three");
        let mut subs = m.reg_subkeys(Hive::Hklm, r"X\Interfaces").unwrap();
        subs.sort();
        assert_eq!(subs, vec!["one", "two"]);
    }

    #[test]
    fn services_via_registry() {
        let mut m = MockSystem::new();
        assert_eq!(m.service_start("SysMain").unwrap(), None);
        m.state.add_service("SysMain", StartType::Automatic);
        assert_eq!(
            m.service_start("sysmain").unwrap(),
            Some(StartType::Automatic)
        );
        m.set_service_start("SysMain", StartType::Disabled).unwrap();
        assert_eq!(
            m.service_start("SysMain").unwrap(),
            Some(StartType::Disabled)
        );
        assert!(m.set_service_start("Nope", StartType::Disabled).is_err());
    }

    #[test]
    fn failure_injection() {
        let mut m = MockSystem::new();
        m.fail_writes_containing = Some("policies".into());
        assert!(matches!(
            m.reg_write(Hive::Hklm, r"SOFTWARE\Policies\X", "a", &RegValue::Dword(1)),
            Err(SysError::AccessDenied(_))
        ));
        assert!(
            m.reg_write(Hive::Hklm, r"SOFTWARE\Other", "a", &RegValue::Dword(1))
                .is_ok()
        );
    }
}
