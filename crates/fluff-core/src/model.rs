//! Declarative data model for tweaks.
//!
//! A [`Tweak`] is a list of [`Action`]s. Every action knows how to detect its
//! state, how to apply itself, how to capture a snapshot of the previous state
//! and what the stock Windows default is. The engine (see `engine.rs`) turns
//! those descriptions into real changes through a [`crate::System`] backend.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Registry root key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Hive {
    /// `HKEY_LOCAL_MACHINE`
    Hklm,
    /// `HKEY_CURRENT_USER`
    Hkcu,
    /// `HKEY_CLASSES_ROOT`
    Hkcr,
    /// `HKEY_USERS`
    Hku,
}

impl Hive {
    pub fn short(self) -> &'static str {
        match self {
            Hive::Hklm => "HKLM",
            Hive::Hkcu => "HKCU",
            Hive::Hkcr => "HKCR",
            Hive::Hku => "HKU",
        }
    }

    /// Writing to this hive requires administrator rights.
    pub fn needs_admin(self) -> bool {
        !matches!(self, Hive::Hkcu)
    }
}

impl fmt::Display for Hive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.short())
    }
}

/// A typed registry value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegValue {
    Dword(u32),
    Qword(u64),
    Sz(String),
    ExpandSz(String),
    MultiSz(Vec<String>),
    Binary(Vec<u8>),
}

impl fmt::Display for RegValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegValue::Dword(v) => write!(f, "REG_DWORD 0x{v:08X} ({v})"),
            RegValue::Qword(v) => write!(f, "REG_QWORD 0x{v:016X}"),
            RegValue::Sz(s) => write!(f, "REG_SZ \"{s}\""),
            RegValue::ExpandSz(s) => write!(f, "REG_EXPAND_SZ \"{s}\""),
            RegValue::MultiSz(v) => write!(f, "REG_MULTI_SZ {v:?}"),
            RegValue::Binary(b) => {
                write!(f, "REG_BINARY ")?;
                for byte in b {
                    write!(f, "{byte:02X}")?;
                }
                Ok(())
            }
        }
    }
}

/// Windows service start type (the `Start` value under the service key).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StartType {
    Boot,
    System,
    Automatic,
    Manual,
    Disabled,
}

impl StartType {
    pub fn as_dword(self) -> u32 {
        match self {
            StartType::Boot => 0,
            StartType::System => 1,
            StartType::Automatic => 2,
            StartType::Manual => 3,
            StartType::Disabled => 4,
        }
    }

    pub fn from_dword(v: u32) -> Option<Self> {
        Some(match v {
            0 => StartType::Boot,
            1 => StartType::System,
            2 => StartType::Automatic,
            3 => StartType::Manual,
            4 => StartType::Disabled,
            _ => return None,
        })
    }

    /// Argument for `sc.exe config <svc> start= <arg>`.
    pub fn sc_arg(self) -> &'static str {
        match self {
            StartType::Boot => "boot",
            StartType::System => "system",
            StartType::Automatic => "auto",
            StartType::Manual => "demand",
            StartType::Disabled => "disabled",
        }
    }
}

/// An external command (program + arguments). `%VAR%` placeholders are
/// expanded by the backend.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cmd {
    pub program: String,
    pub args: Vec<String>,
    /// A non-zero exit code is not treated as an error.
    #[serde(default)]
    pub allow_fail: bool,
}

impl Cmd {
    pub fn new(program: &str, args: &[&str]) -> Self {
        Self {
            program: program.to_owned(),
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            allow_fail: false,
        }
    }

    /// `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command <script>`
    pub fn powershell(script: &str) -> Self {
        Self::new(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ],
        )
    }

    pub fn allow_fail(mut self) -> Self {
        self.allow_fail = true;
        self
    }
}

impl fmt::Display for Cmd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.program)?;
        for a in &self.args {
            if a.contains(' ') {
                write!(f, " \"{a}\"")?;
            } else {
                write!(f, " {a}")?;
            }
        }
        Ok(())
    }
}

/// Output of an executed [`Cmd`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CmdOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    pub fn ok(stdout: impl Into<String>) -> Self {
        Self {
            code: 0,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }
}

/// How the state of a [`Action::Shell`] tweak is detected.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Probe {
    /// Applied when the registry value equals `value`.
    RegEquals {
        hive: Hive,
        key: String,
        name: String,
        value: RegValue,
    },
    /// Applied when some line of the command output starts with `prefix`
    /// (case-insensitive, leading whitespace ignored).
    LineStartsWith { cmd: Cmd, prefix: String },
    /// Applied when the trimmed command output equals `expect`
    /// (case-insensitive).
    OutputEquals { cmd: Cmd, expect: String },
    /// Applied when the path does NOT exist.
    PathAbsent(String),
}

/// A built-in power plan the engine can create and activate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerPlan {
    /// GUID of the hidden source scheme to duplicate (e.g. Ultimate Performance).
    pub source: String,
    /// Fixed GUID of our copy, so detection never depends on localized names.
    pub guid: String,
    /// Friendly name of the copy.
    pub name: String,
    /// Plan to fall back to when resetting without a backup (Balanced).
    pub fallback: String,
}

/// A single atomic change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Set a registry value. `default: None` means "absent by default".
    Reg {
        hive: Hive,
        key: String,
        name: String,
        value: RegValue,
        default: Option<RegValue>,
    },
    /// Set the same value in every direct subkey of `key` (e.g. every
    /// network interface).
    RegEachSubkey {
        hive: Hive,
        key: String,
        name: String,
        value: RegValue,
        default: Option<RegValue>,
    },
    /// Change a service start type.
    Service {
        name: String,
        start: StartType,
        default: StartType,
    },
    /// Enable/disable a scheduled task (full task path, e.g. `\Microsoft\...`).
    Task {
        path: String,
        enabled: bool,
        default: bool,
    },
    /// Set a power setting index on the active scheme.
    PowerSetting {
        subgroup: String,
        setting: String,
        ac: u32,
        dc: Option<u32>,
        default_ac: u32,
        default_dc: u32,
    },
    /// Create (if needed) and activate a power plan.
    PowerPlan(PowerPlan),
    /// Arbitrary commands with explicit undo and a probe.
    Shell {
        apply: Vec<Cmd>,
        revert: Vec<Cmd>,
        probe: Probe,
    },
    /// Remove a provisioned/installed Store (Appx) package. Irreversible.
    AppxRemove { package: String },
}

impl Action {
    pub fn needs_admin(&self) -> bool {
        match self {
            Action::Reg { hive, .. } | Action::RegEachSubkey { hive, .. } => hive.needs_admin(),
            _ => true,
        }
    }

    pub fn reversible(&self) -> bool {
        !matches!(self, Action::AppxRemove { .. })
    }

    /// Short human readable technical description (shown in "details").
    pub fn describe(&self) -> String {
        match self {
            Action::Reg {
                hive,
                key,
                name,
                value,
                ..
            } => format!("{hive}\\{key} → {} = {value}", display_name(name)),
            Action::RegEachSubkey {
                hive,
                key,
                name,
                value,
                ..
            } => format!("{hive}\\{key}\\* → {} = {value}", display_name(name)),
            Action::Service { name, start, .. } => format!("service {name} → {start:?}"),
            Action::Task { path, enabled, .. } => format!(
                "task {path} → {}",
                if *enabled { "enabled" } else { "disabled" }
            ),
            Action::PowerSetting {
                subgroup,
                setting,
                ac,
                dc,
                ..
            } => match dc {
                Some(dc) => format!("powercfg {subgroup} {setting} → AC {ac}, DC {dc}"),
                None => format!("powercfg {subgroup} {setting} → AC {ac}"),
            },
            Action::PowerPlan(p) => format!("power plan \"{}\" ({})", p.name, p.guid),
            Action::Shell { apply, .. } => apply
                .iter()
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(" && "),
            Action::AppxRemove { package } => format!("Remove-AppxPackage {package}"),
        }
    }
}

fn display_name(name: &str) -> &str {
    if name.is_empty() { "(Default)" } else { name }
}

/// How dangerous a tweak is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Risk {
    /// Cannot break anything; fully reversible.
    Safe,
    /// May disable a feature somebody uses.
    Moderate,
    /// Lowers security or can break updates. Requires explicit confirmation.
    Dangerous,
}

impl Risk {
    pub fn key(self) -> &'static str {
        match self {
            Risk::Safe => "safe",
            Risk::Moderate => "moderate",
            Risk::Dangerous => "dangerous",
        }
    }
}

/// What has to happen for a tweak to take full effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Restart {
    None,
    /// Restart Explorer / sign out.
    Explorer,
    /// Reboot the PC.
    Reboot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Category {
    Performance,
    Gaming,
    Power,
    Privacy,
    Network,
    Interface,
    Services,
    Apps,
    Updates,
    Security,
}

impl Category {
    pub const ALL: [Category; 10] = [
        Category::Performance,
        Category::Gaming,
        Category::Power,
        Category::Privacy,
        Category::Network,
        Category::Interface,
        Category::Services,
        Category::Apps,
        Category::Updates,
        Category::Security,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Category::Performance => "performance",
            Category::Gaming => "gaming",
            Category::Power => "power",
            Category::Privacy => "privacy",
            Category::Network => "network",
            Category::Interface => "interface",
            Category::Services => "services",
            Category::Apps => "apps",
            Category::Updates => "updates",
            Category::Security => "security",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.key() == key)
    }
}

/// A user-facing optimization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tweak {
    /// Stable identifier, `category.name`. Also used for i18n keys
    /// (`tweak.<id>.name` / `tweak.<id>.desc`).
    pub id: String,
    pub category: Category,
    pub risk: Risk,
    pub restart: Restart,
    /// Minimal Windows build number (22000 = Windows 11 21H2).
    pub min_build: u32,
    /// Part of the "recommended" set used by the optimization score.
    pub recommended: bool,
    pub actions: Vec<Action>,
}

impl Tweak {
    pub fn needs_admin(&self) -> bool {
        self.actions.iter().any(Action::needs_admin)
    }

    pub fn reversible(&self) -> bool {
        self.actions.iter().all(Action::reversible)
    }

    pub fn name_key(&self) -> String {
        format!("tweak.{}.name", self.id)
    }

    pub fn desc_key(&self) -> String {
        format!("tweak.{}.desc", self.id)
    }
}

/// Detected state of a tweak on the current machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TweakStatus {
    Applied,
    NotApplied,
    /// Some actions are applied, some are not.
    Partial,
    /// Windows build too old, or nothing to change on this PC
    /// (service/task/app not present).
    Unsupported,
    /// The state could not be read.
    Unknown(String),
}

impl TweakStatus {
    pub fn is_applied(&self) -> bool {
        matches!(self, TweakStatus::Applied)
    }
}
