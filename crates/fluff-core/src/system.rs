//! Abstraction over the operating system.
//!
//! Everything the engine touches goes through [`System`], so the whole tweak
//! logic is testable with [`crate::mock::MockSystem`] on any OS, while
//! [`crate::windows::WindowsSystem`] talks to the real registry, SCM, task
//! scheduler, `powercfg` and PowerShell.

use crate::model::{Cmd, CmdOutput, Hive, RegValue, StartType};
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SysError {
    #[error("access denied: {0}")]
    AccessDenied(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("command `{cmd}` failed with code {code}: {stderr}")]
    Command {
        cmd: String,
        code: i32,
        stderr: String,
    },
    #[error("unsupported on this system: {0}")]
    Unsupported(String),
    #[error("{0}")]
    Other(String),
}

pub type SysResult<T> = Result<T, SysError>;

/// Basic facts about the running Windows installation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OsInfo {
    pub product: String,
    pub display_version: String,
    pub build: u32,
    pub ubr: u32,
    pub edition: String,
}

impl OsInfo {
    pub fn is_windows_11(&self) -> bool {
        self.build >= 22000
    }

    /// "Windows 11 Pro 24H2 (26100.2605)"
    pub fn pretty(&self) -> String {
        let product = if self.is_windows_11() {
            self.product.replace("Windows 10", "Windows 11")
        } else {
            self.product.clone()
        };
        let mut s = product;
        if !self.display_version.is_empty() {
            s.push(' ');
            s.push_str(&self.display_version);
        }
        if self.build > 0 {
            s.push_str(&format!(" ({}.{})", self.build, self.ubr));
        }
        s
    }
}

pub trait System: Send {
    // ---- registry -------------------------------------------------------
    fn reg_read(&self, hive: Hive, key: &str, name: &str) -> SysResult<Option<RegValue>>;
    /// Writes a value, creating missing keys.
    fn reg_write(&mut self, hive: Hive, key: &str, name: &str, value: &RegValue) -> SysResult<()>;
    /// Deletes a value. Succeeds if it does not exist.
    fn reg_delete_value(&mut self, hive: Hive, key: &str, name: &str) -> SysResult<()>;
    fn reg_key_exists(&self, hive: Hive, key: &str) -> SysResult<bool>;
    /// Deletes `key` only if it has no values and no subkeys. Returns whether
    /// it was deleted.
    fn reg_delete_key_if_empty(&mut self, hive: Hive, key: &str) -> SysResult<bool>;
    fn reg_subkeys(&self, hive: Hive, key: &str) -> SysResult<Vec<String>>;

    // ---- services -------------------------------------------------------
    /// `None` when the service is not installed.
    fn service_start(&self, name: &str) -> SysResult<Option<StartType>> {
        let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
        if !self.reg_key_exists(Hive::Hklm, &key)? {
            return Ok(None);
        }
        match self.reg_read(Hive::Hklm, &key, "Start")? {
            Some(RegValue::Dword(v)) => Ok(StartType::from_dword(v)),
            _ => Ok(None),
        }
    }
    fn set_service_start(&mut self, name: &str, start: StartType) -> SysResult<()>;

    // ---- scheduled tasks ------------------------------------------------
    /// `None` when the task does not exist.
    fn task_enabled(&self, path: &str) -> SysResult<Option<bool>>;
    fn set_task_enabled(&mut self, path: &str, enabled: bool) -> SysResult<()>;

    // ---- power ----------------------------------------------------------
    fn power_active_scheme(&self) -> SysResult<String>;
    fn power_set_active(&mut self, scheme: &str) -> SysResult<()>;
    fn power_scheme_exists(&self, scheme: &str) -> SysResult<bool>;
    fn power_duplicate(&mut self, source: &str, dest: &str, name: &str) -> SysResult<()>;
    fn power_delete(&mut self, scheme: &str) -> SysResult<()>;
    /// Returns `(ac, dc)` indices.
    fn power_read(&self, scheme: &str, subgroup: &str, setting: &str) -> SysResult<(u32, u32)>;
    fn power_write(
        &mut self,
        scheme: &str,
        subgroup: &str,
        setting: &str,
        ac: u32,
        dc: u32,
    ) -> SysResult<()>;

    // ---- Store apps -----------------------------------------------------
    fn appx_installed(&self, package: &str) -> SysResult<bool>;
    fn appx_remove(&mut self, package: &str) -> SysResult<()>;

    // ---- processes & files ---------------------------------------------
    fn exec(&mut self, cmd: &Cmd) -> SysResult<CmdOutput>;
    /// Like `exec` but for read-only probes.
    fn exec_probe(&self, cmd: &Cmd) -> SysResult<CmdOutput>;
    fn expand_env(&self, s: &str) -> String;
    fn path_exists(&self, path: &str) -> bool;

    // ---- misc -----------------------------------------------------------
    fn is_admin(&self) -> bool;
    fn create_restore_point(&mut self, description: &str) -> SysResult<()>;
    fn restart_explorer(&mut self) -> SysResult<()>;
    fn empty_recycle_bin(&mut self) -> SysResult<()>;

    /// Downcast hook for the simulated backend (demo mode, tests).
    fn as_mock(&self) -> Option<&crate::mock::MockSystem> {
        None
    }

    /// Information about the OS, read from the registry.
    fn os_info(&self) -> OsInfo {
        let key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
        let s = |name: &str| match self.reg_read(Hive::Hklm, key, name) {
            Ok(Some(RegValue::Sz(s))) | Ok(Some(RegValue::ExpandSz(s))) => s,
            _ => String::new(),
        };
        let build = s("CurrentBuildNumber").parse().unwrap_or(0);
        let ubr = match self.reg_read(Hive::Hklm, key, "UBR") {
            Ok(Some(RegValue::Dword(v))) => v,
            _ => 0,
        };
        OsInfo {
            product: s("ProductName"),
            display_version: s("DisplayVersion"),
            build,
            ubr,
            edition: s("EditionID"),
        }
    }

    /// Names of the installed display adapters.
    fn gpu_names(&self) -> Vec<String> {
        let class = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        let mut out = Vec::new();
        for sub in self.reg_subkeys(Hive::Hklm, class).unwrap_or_default() {
            if !sub.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(Some(RegValue::Sz(name))) =
                self.reg_read(Hive::Hklm, &format!(r"{class}\{sub}"), "DriverDesc")
            {
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
        out
    }
}

/// Splits `a\b\c` into its parent `a\b`, or `None` for a top-level key.
pub fn parent_key(key: &str) -> Option<&str> {
    key.rfind('\\').map(|i| &key[..i])
}

/// Expands `%VAR%` placeholders using `lookup`. Unknown variables are kept
/// verbatim (like `cmd.exe` does). Variable names are case-insensitive on
/// Windows, so `lookup` receives the name as written.
pub fn expand_env_with(s: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match lookup(name) {
                    Some(v) => out.push_str(&v),
                    None => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_env_basic() {
        let lookup = |n: &str| match n.to_ascii_uppercase().as_str() {
            "SYSTEMROOT" => Some(r"C:\Windows".to_string()),
            "TEMP" => Some(r"C:\Users\u\AppData\Local\Temp".to_string()),
            _ => None,
        };
        assert_eq!(
            expand_env_with(r"%SystemRoot%\Temp", lookup),
            r"C:\Windows\Temp"
        );
        assert_eq!(expand_env_with("%TEMP%", lookup), r"C:\Users\u\AppData\Local\Temp");
        assert_eq!(expand_env_with("%NOPE%\\x", lookup), "%NOPE%\\x");
        assert_eq!(expand_env_with("100%", lookup), "100%");
        assert_eq!(expand_env_with("%%", lookup), "%%");
        assert_eq!(expand_env_with("a%b", lookup), "a%b");
        assert_eq!(expand_env_with("", lookup), "");
    }

    #[test]
    fn parent_key_works() {
        assert_eq!(parent_key(r"A\B\C"), Some(r"A\B"));
        assert_eq!(parent_key("A"), None);
    }

    #[test]
    fn os_pretty_rewrites_product() {
        let info = OsInfo {
            product: "Windows 10 Pro".into(),
            display_version: "24H2".into(),
            build: 26100,
            ubr: 2605,
            edition: "Professional".into(),
        };
        assert!(info.is_windows_11());
        assert_eq!(info.pretty(), "Windows 11 Pro 24H2 (26100.2605)");
    }
}
