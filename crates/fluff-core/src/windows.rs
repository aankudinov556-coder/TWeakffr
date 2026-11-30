//! Real Windows backend.

use crate::model::{Cmd, CmdOutput, Hive, RegValue, StartType};
use crate::parse;
use crate::system::{SysError, SysResult, System, expand_env_with};
use std::cell::RefCell;
use std::collections::HashSet;
use std::io;
use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::RegKey;
use winreg::enums::*;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Default)]
pub struct WindowsSystem {
    appx_cache: RefCell<Option<HashSet<String>>>,
}

// RefCell is only used from the owning worker thread.
unsafe impl Send for WindowsSystem {}

impl WindowsSystem {
    pub fn new() -> Self {
        Self::default()
    }

    fn root(hive: Hive) -> RegKey {
        RegKey::predef(match hive {
            Hive::Hklm => HKEY_LOCAL_MACHINE,
            Hive::Hkcu => HKEY_CURRENT_USER,
            Hive::Hkcr => HKEY_CLASSES_ROOT,
            Hive::Hku => HKEY_USERS,
        })
    }

    fn open(hive: Hive, key: &str, write: bool) -> io::Result<RegKey> {
        let access = if write {
            KEY_READ | KEY_WRITE | KEY_WOW64_64KEY
        } else {
            KEY_READ | KEY_WOW64_64KEY
        };
        Self::root(hive).open_subkey_with_flags(key, access)
    }

    fn run(&self, cmd: &Cmd) -> SysResult<CmdOutput> {
        let program = self.expand_env(&cmd.program);
        let args: Vec<String> = cmd.args.iter().map(|a| self.expand_env(a)).collect();
        let out = Command::new(&program)
            .args(&args)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| map_io(e, &program))?;
        Ok(CmdOutput {
            code: out.status.code().unwrap_or(-1),
            stdout: parse::decode_text(&out.stdout),
            stderr: parse::decode_text(&out.stderr),
        })
    }

    fn run_ok(&self, cmd: &Cmd) -> SysResult<CmdOutput> {
        let out = self.run(cmd)?;
        if out.code != 0 {
            return Err(SysError::Command {
                cmd: cmd.to_string(),
                code: out.code,
                stderr: if out.stderr.trim().is_empty() {
                    out.stdout.trim().to_owned()
                } else {
                    out.stderr.trim().to_owned()
                },
            });
        }
        Ok(out)
    }

    fn appx_list(&self) -> SysResult<HashSet<String>> {
        if let Some(c) = &*self.appx_cache.borrow() {
            return Ok(c.clone());
        }
        let mut out = self.run(&Cmd::powershell(
            "Get-AppxPackage -AllUsers | Select-Object -ExpandProperty Name",
        ))?;
        if out.code != 0 {
            out = self.run_ok(&Cmd::powershell("Get-AppxPackage | Select-Object -ExpandProperty Name"))?;
        }
        let set: HashSet<String> = out
            .stdout
            .lines()
            .map(|l| l.trim().to_ascii_lowercase())
            .filter(|l| !l.is_empty())
            .collect();
        *self.appx_cache.borrow_mut() = Some(set.clone());
        Ok(set)
    }
}

fn map_io(e: io::Error, what: &str) -> SysError {
    match e.kind() {
        io::ErrorKind::PermissionDenied => SysError::AccessDenied(what.to_owned()),
        io::ErrorKind::NotFound => SysError::NotFound(what.to_owned()),
        _ => SysError::Other(format!("{what}: {e}")),
    }
}

fn to_win(v: &RegValue) -> winreg::RegValue<'static> {
    fn wide(s: &str) -> Vec<u8> {
        s.encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect()
    }
    let (bytes, vtype) = match v {
        RegValue::Dword(d) => (d.to_le_bytes().to_vec(), REG_DWORD),
        RegValue::Qword(q) => (q.to_le_bytes().to_vec(), REG_QWORD),
        RegValue::Sz(s) => (wide(s), REG_SZ),
        RegValue::ExpandSz(s) => (wide(s), REG_EXPAND_SZ),
        RegValue::MultiSz(list) => {
            let mut b: Vec<u8> = list.iter().flat_map(|s| wide(s)).collect();
            b.extend_from_slice(&[0, 0]);
            (b, REG_MULTI_SZ)
        }
        RegValue::Binary(b) => (b.clone(), REG_BINARY),
    };
    winreg::RegValue {
        bytes: bytes.into(),
        vtype,
    }
}

fn from_win(v: &winreg::RegValue) -> Option<RegValue> {
    let units = |b: &[u8]| -> Vec<u16> { b.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect() };
    let string = |b: &[u8]| {
        let u = units(b);
        let end = u.iter().position(|&c| c == 0).unwrap_or(u.len());
        String::from_utf16_lossy(&u[..end])
    };
    Some(match v.vtype {
        REG_DWORD if v.bytes.len() >= 4 => RegValue::Dword(u32::from_le_bytes(v.bytes[..4].try_into().ok()?)),
        REG_QWORD if v.bytes.len() >= 8 => RegValue::Qword(u64::from_le_bytes(v.bytes[..8].try_into().ok()?)),
        REG_SZ => RegValue::Sz(string(&v.bytes)),
        REG_EXPAND_SZ => RegValue::ExpandSz(string(&v.bytes)),
        REG_MULTI_SZ => RegValue::MultiSz(
            String::from_utf16_lossy(&units(&v.bytes))
                .split('\0')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
        ),
        _ => RegValue::Binary(v.bytes.to_vec()),
    })
}

impl System for WindowsSystem {
    fn reg_read(&self, hive: Hive, key: &str, name: &str) -> SysResult<Option<RegValue>> {
        let k = match Self::open(hive, key, false) {
            Ok(k) => k,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(map_io(e, key)),
        };
        match k.get_raw_value(name) {
            Ok(v) => Ok(from_win(&v)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(map_io(e, &format!(r"{key}\{name}"))),
        }
    }

    fn reg_write(&mut self, hive: Hive, key: &str, name: &str, value: &RegValue) -> SysResult<()> {
        let (k, _) = Self::root(hive)
            .create_subkey_with_flags(key, KEY_READ | KEY_WRITE | KEY_WOW64_64KEY)
            .map_err(|e| map_io(e, key))?;
        k.set_raw_value(name, &to_win(value))
            .map_err(|e| map_io(e, &format!(r"{key}\{name}")))
    }

    fn reg_delete_value(&mut self, hive: Hive, key: &str, name: &str) -> SysResult<()> {
        let k = match Self::open(hive, key, true) {
            Ok(k) => k,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(map_io(e, key)),
        };
        match k.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(map_io(e, &format!(r"{key}\{name}"))),
        }
    }

    fn reg_key_exists(&self, hive: Hive, key: &str) -> SysResult<bool> {
        match Self::open(hive, key, false) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(map_io(e, key)),
        }
    }

    fn reg_delete_key_if_empty(&mut self, hive: Hive, key: &str) -> SysResult<bool> {
        let k = match Self::open(hive, key, false) {
            Ok(k) => k,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(map_io(e, key)),
        };
        let info = k.query_info().map_err(|e| map_io(e, key))?;
        if info.sub_keys > 0 || info.values > 0 {
            return Ok(false);
        }
        drop(k);
        let (parent, leaf) = match key.rfind('\\') {
            Some(i) => (&key[..i], &key[i + 1..]),
            None => ("", key),
        };
        let p = if parent.is_empty() {
            Self::root(hive)
        } else {
            Self::open(hive, parent, true).map_err(|e| map_io(e, parent))?
        };
        p.delete_subkey_with_flags(leaf, KEY_WOW64_64KEY)
            .map_err(|e| map_io(e, key))?;
        Ok(true)
    }

    fn reg_subkeys(&self, hive: Hive, key: &str) -> SysResult<Vec<String>> {
        match Self::open(hive, key, false) {
            Ok(k) => Ok(k.enum_keys().filter_map(Result::ok).collect()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(map_io(e, key)),
        }
    }

    fn set_service_start(&mut self, name: &str, start: StartType) -> SysResult<()> {
        let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
        if !self.reg_key_exists(Hive::Hklm, &key)? {
            return Err(SysError::NotFound(format!("service {name}")));
        }
        let delayed = matches!(
            self.reg_read(Hive::Hklm, &key, "DelayedAutostart")?,
            Some(RegValue::Dword(1))
        );
        let arg = if start == StartType::Automatic && delayed {
            "delayed-auto"
        } else {
            start.sc_arg()
        };
        let out = self.run(&Cmd::new("sc.exe", &["config", name, "start=", arg]))?;
        if out.code != 0 {
            // protected services refuse SCM changes: fall back to the registry
            self.reg_write(Hive::Hklm, &key, "Start", &RegValue::Dword(start.as_dword()))?;
        }
        if start == StartType::Disabled {
            let _ = self.run(&Cmd::new("sc.exe", &["stop", name]));
        }
        Ok(())
    }

    fn task_enabled(&self, path: &str) -> SysResult<Option<bool>> {
        let rel = parse::task_file_rel(path).ok_or_else(|| SysError::Other(format!("bad task path {path}")))?;
        let file = format!(r"{}\System32\Tasks\{rel}", self.expand_env("%SystemRoot%"));
        match std::fs::read(&file) {
            Ok(bytes) => Ok(Some(parse::task_xml_enabled(&parse::decode_text(&bytes)))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(map_io(e, &file)),
        }
    }

    fn set_task_enabled(&mut self, path: &str, enabled: bool) -> SysResult<()> {
        let flag = if enabled { "/Enable" } else { "/Disable" };
        self.run_ok(&Cmd::new("schtasks.exe", &["/Change", "/TN", path, flag]))
            .map(|_| ())
    }

    fn power_active_scheme(&self) -> SysResult<String> {
        let out = self.run_ok(&Cmd::new("powercfg.exe", &["/getactivescheme"]))?;
        parse::find_guid(&out.stdout).ok_or_else(|| SysError::Other("cannot parse powercfg /getactivescheme".into()))
    }

    fn power_set_active(&mut self, scheme: &str) -> SysResult<()> {
        self.run_ok(&Cmd::new("powercfg.exe", &["/setactive", scheme]))
            .map(|_| ())
    }

    fn power_scheme_exists(&self, scheme: &str) -> SysResult<bool> {
        let out = self.run_ok(&Cmd::new("powercfg.exe", &["/list"]))?;
        let s = scheme.to_ascii_lowercase();
        Ok(parse::all_guids(&out.stdout).contains(&s))
    }

    fn power_duplicate(&mut self, source: &str, dest: &str, name: &str) -> SysResult<()> {
        self.run_ok(&Cmd::new("powercfg.exe", &["/duplicatescheme", source, dest]))?;
        let _ = self.run(&Cmd::new("powercfg.exe", &["/changename", dest, name]));
        Ok(())
    }

    fn power_delete(&mut self, scheme: &str) -> SysResult<()> {
        self.run_ok(&Cmd::new("powercfg.exe", &["/delete", scheme])).map(|_| ())
    }

    fn power_read(&self, scheme: &str, subgroup: &str, setting: &str) -> SysResult<(u32, u32)> {
        let out = self.run(&Cmd::new("powercfg.exe", &["/qh", scheme, subgroup, setting]))?;
        if out.code != 0 {
            return Err(SysError::NotFound(format!("power setting {setting}")));
        }
        parse::power_query_values(&out.stdout).ok_or_else(|| SysError::NotFound(format!("power setting {setting}")))
    }

    fn power_write(&mut self, scheme: &str, subgroup: &str, setting: &str, ac: u32, dc: u32) -> SysResult<()> {
        self.run_ok(&Cmd::new(
            "powercfg.exe",
            &["/setacvalueindex", scheme, subgroup, setting, &ac.to_string()],
        ))?;
        self.run_ok(&Cmd::new(
            "powercfg.exe",
            &["/setdcvalueindex", scheme, subgroup, setting, &dc.to_string()],
        ))?;
        Ok(())
    }

    fn appx_installed(&self, package: &str) -> SysResult<bool> {
        Ok(self.appx_list()?.contains(&package.to_ascii_lowercase()))
    }

    fn appx_remove(&mut self, package: &str) -> SysResult<()> {
        if !parse::valid_package_name(package) {
            return Err(SysError::Other(format!("invalid package name {package}")));
        }
        let script = format!(
            "$n='{package}'; \
             Get-AppxPackage -AllUsers -Name $n | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; \
             Get-AppxPackage -Name $n | Remove-AppxPackage -ErrorAction SilentlyContinue; \
             Get-AppxProvisionedPackage -Online | Where-Object DisplayName -eq $n | \
             Remove-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Out-Null"
        );
        self.run(&Cmd::powershell(&script))?;
        *self.appx_cache.borrow_mut() = None;
        if self.appx_installed(package)? {
            return Err(SysError::Other(format!("{package} is still installed")));
        }
        Ok(())
    }

    fn exec(&mut self, cmd: &Cmd) -> SysResult<CmdOutput> {
        self.run(cmd)
    }

    fn exec_probe(&self, cmd: &Cmd) -> SysResult<CmdOutput> {
        self.run(cmd)
    }

    fn expand_env(&self, s: &str) -> String {
        expand_env_with(s, |name| std::env::var(name).ok())
    }

    fn path_exists(&self, path: &str) -> bool {
        std::path::Path::new(&self.expand_env(path)).exists()
    }

    fn is_admin(&self) -> bool {
        // SAFETY: plain Win32 call without arguments.
        unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
    }

    fn create_restore_point(&mut self, description: &str) -> SysResult<()> {
        let desc: String = description
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
            .collect();
        let script = format!(
            "Enable-ComputerRestore -Drive \"$env:SystemDrive\\\" -ErrorAction SilentlyContinue; \
             New-ItemProperty -Path 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\SystemRestore' \
             -Name SystemRestorePointCreationFrequency -Value 0 -PropertyType DWord -Force | Out-Null; \
             Checkpoint-Computer -Description '{desc}' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop"
        );
        self.run_ok(&Cmd::powershell(&script)).map(|_| ())
    }

    fn restart_explorer(&mut self) -> SysResult<()> {
        let _ = self.run(&Cmd::new("taskkill.exe", &["/f", "/im", "explorer.exe"]));
        Command::new(self.expand_env(r"%SystemRoot%\explorer.exe"))
            .spawn()
            .map_err(|e| map_io(e, "explorer.exe"))?;
        Ok(())
    }

    fn empty_recycle_bin(&mut self) -> SysResult<()> {
        use windows_sys::Win32::UI::Shell::{
            SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW,
        };
        // SAFETY: null window/root are documented as valid (all drives).
        unsafe {
            SHEmptyRecycleBinW(
                std::ptr::null_mut(),
                std::ptr::null(),
                SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    //! These run on Windows (and under Wine): they exercise the real
    //! registry under a private HKCU test key.
    use super::*;

    // Each test owns its key: tests run in parallel threads and must not
    // delete each other's data.
    fn cleanup(key: &str) {
        let root = WindowsSystem::root(Hive::Hkcu);
        let _ = root.delete_subkey_all(key);
        // the shared parent goes away once the last test is done (fails while not empty)
        let _ = root.delete_subkey(r"Software\FluffOSTunerTest");
    }

    #[test]
    fn registry_roundtrip_all_types() {
        const TEST_KEY: &str = r"Software\FluffOSTunerTest\Types";
        cleanup(TEST_KEY);
        let mut sys = WindowsSystem::new();
        let key = format!(r"{TEST_KEY}\A\B");
        let values = [
            ("dw", RegValue::Dword(0xDEAD_BEEF)),
            ("qw", RegValue::Qword(0x0123_4567_89AB_CDEF)),
            ("sz", RegValue::Sz("Привет, Byte!".into())),
            ("esz", RegValue::ExpandSz("%SystemRoot%\\x".into())),
            ("msz", RegValue::MultiSz(vec!["a".into(), "бв".into()])),
            ("bin", RegValue::Binary(vec![1, 2, 3, 255])),
            ("", RegValue::Sz(String::new())),
        ];
        for (n, v) in &values {
            sys.reg_write(Hive::Hkcu, &key, n, v).unwrap();
        }
        for (n, v) in &values {
            assert_eq!(sys.reg_read(Hive::Hkcu, &key, n).unwrap().as_ref(), Some(v), "{n}");
        }
        assert!(sys.reg_key_exists(Hive::Hkcu, &key).unwrap());
        assert_eq!(sys.reg_subkeys(Hive::Hkcu, TEST_KEY).unwrap(), vec!["A"]);
        assert!(!sys.reg_delete_key_if_empty(Hive::Hkcu, &key).unwrap());
        for (n, _) in &values {
            sys.reg_delete_value(Hive::Hkcu, &key, n).unwrap();
        }
        sys.reg_delete_value(Hive::Hkcu, &key, "absent").unwrap();
        assert!(sys.reg_delete_key_if_empty(Hive::Hkcu, &key).unwrap());
        assert!(!sys.reg_key_exists(Hive::Hkcu, &key).unwrap());
        assert_eq!(sys.reg_read(Hive::Hkcu, &key, "dw").unwrap(), None);
        cleanup(TEST_KEY);
    }

    #[test]
    fn engine_roundtrip_on_real_registry() {
        const TEST_KEY: &str = r"Software\FluffOSTunerTest\Engine";
        use crate::backup::BackupStore;
        use crate::engine::Engine;
        use crate::model::{Action, Category, Restart, Risk, Tweak, TweakStatus};
        cleanup(TEST_KEY);
        let tweak = Tweak {
            id: "test.real".into(),
            category: Category::Interface,
            risk: Risk::Safe,
            restart: Restart::None,
            min_build: 0,
            recommended: false,
            actions: vec![
                Action::Reg {
                    hive: Hive::Hkcu,
                    key: format!(r"{TEST_KEY}\New\Deep"),
                    name: "Value".into(),
                    value: RegValue::Dword(1),
                    default: None,
                },
                Action::Reg {
                    hive: Hive::Hkcu,
                    key: TEST_KEY.into(),
                    name: "Existing".into(),
                    value: RegValue::Sz("0".into()),
                    default: Some(RegValue::Sz("400".into())),
                },
            ],
        };
        let mut sys = WindowsSystem::new();
        sys.reg_write(Hive::Hkcu, TEST_KEY, "Existing", &RegValue::Sz("400".into()))
            .unwrap();
        let mut engine = Engine::new(Box::new(sys), BackupStore::memory());
        assert_eq!(engine.status(&tweak), TweakStatus::NotApplied);
        engine.apply(&tweak).unwrap();
        assert_eq!(engine.status(&tweak), TweakStatus::Applied);
        engine.revert(&tweak).unwrap();
        assert_eq!(engine.status(&tweak), TweakStatus::NotApplied);
        assert!(
            !engine
                .sys
                .reg_key_exists(Hive::Hkcu, &format!(r"{TEST_KEY}\New"))
                .unwrap(),
            "created keys must be removed on revert"
        );
        assert_eq!(
            engine.sys.reg_read(Hive::Hkcu, TEST_KEY, "Existing").unwrap(),
            Some(RegValue::Sz("400".into()))
        );
        cleanup(TEST_KEY);
    }

    #[test]
    fn env_expansion_uses_process_env() {
        let sys = WindowsSystem::new();
        let root = sys.expand_env("%SystemRoot%");
        assert!(!root.contains('%'), "SystemRoot not expanded: {root}");
    }
}
