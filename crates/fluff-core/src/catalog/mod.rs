//! The built-in tweak catalog.
//!
//! Every tweak declares the exact registry values / services / tasks / power
//! settings it changes **and** the stock Windows default for each of them, so
//! it can always be reset even without a backup.

mod apps;
mod gaming;
mod interface;
mod network;
mod performance;
mod power;
mod privacy;
mod security;
mod services;
mod updates;

use crate::model::{
    Action, Category, Cmd, Hive, PowerPlan, Probe, RegValue, Restart, Risk, StartType, Tweak,
};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Well-known power plan GUIDs.
pub mod power_consts {
    pub use super::power::{BALANCED, FLUFF_ULTIMATE, ULTIMATE_SOURCE};
}

pub struct Catalog {
    pub tweaks: Vec<Tweak>,
    index: HashMap<String, usize>,
}

impl Catalog {
    pub fn build() -> Self {
        let mut tweaks = Vec::new();
        tweaks.extend(performance::tweaks());
        tweaks.extend(gaming::tweaks());
        tweaks.extend(power::tweaks());
        tweaks.extend(privacy::tweaks());
        tweaks.extend(network::tweaks());
        tweaks.extend(interface::tweaks());
        tweaks.extend(services::tweaks());
        tweaks.extend(apps::tweaks());
        tweaks.extend(updates::tweaks());
        tweaks.extend(security::tweaks());
        let index = tweaks
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.clone(), i))
            .collect();
        Self { tweaks, index }
    }

    pub fn get(&self, id: &str) -> Option<&Tweak> {
        self.index.get(id).map(|&i| &self.tweaks[i])
    }

    pub fn by_category(&self, cat: Category) -> impl Iterator<Item = &Tweak> {
        self.tweaks.iter().filter(move |t| t.category == cat)
    }

    pub fn len(&self) -> usize {
        self.tweaks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tweaks.is_empty()
    }
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(Catalog::build);

/// The global catalog instance.
pub fn catalog() -> &'static Catalog {
    &CATALOG
}

// ---------------------------------------------------------------------------
// builder helpers used by the category modules
// ---------------------------------------------------------------------------

pub(crate) const CU: Hive = Hive::Hkcu;
pub(crate) const LM: Hive = Hive::Hklm;

pub(crate) const ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
pub(crate) const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
pub(crate) const SYSTEM_PROFILE: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
pub(crate) const MEMORY_MANAGEMENT: &str =
    r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";

/// Windows 11 21H2
pub(crate) const WIN11: u32 = 22000;
/// Windows 11 22H2
pub(crate) const WIN11_22H2: u32 = 22621;
/// Windows 11 23H2
pub(crate) const WIN11_23H2: u32 = 22631;
/// Windows 11 24H2
pub(crate) const WIN11_24H2: u32 = 26100;

pub(crate) struct B(Tweak);

pub(crate) fn tw(category: Category, name: &str, risk: Risk) -> B {
    B(Tweak {
        id: format!("{}.{name}", category.key()),
        category,
        risk,
        restart: Restart::None,
        min_build: WIN11,
        recommended: false,
        actions: Vec::new(),
    })
}

impl B {
    pub fn reboot(mut self) -> Self {
        self.0.restart = Restart::Reboot;
        self
    }

    pub fn explorer(mut self) -> Self {
        self.0.restart = Restart::Explorer;
        self
    }

    pub fn min_build(mut self, build: u32) -> Self {
        self.0.min_build = build;
        self
    }

    /// Mark as part of the recommended (safe) set.
    pub fn rec(mut self) -> Self {
        self.0.recommended = true;
        self
    }

    pub fn reg(mut self, hive: Hive, key: &str, name: &str, value: RegValue, default: Option<RegValue>) -> Self {
        self.0.actions.push(Action::Reg {
            hive,
            key: key.into(),
            name: name.into(),
            value,
            default,
        });
        self
    }

    pub fn dw(self, hive: Hive, key: &str, name: &str, value: u32, default: Option<u32>) -> Self {
        self.reg(hive, key, name, RegValue::Dword(value), default.map(RegValue::Dword))
    }

    pub fn sz(self, hive: Hive, key: &str, name: &str, value: &str, default: Option<&str>) -> Self {
        self.reg(
            hive,
            key,
            name,
            RegValue::Sz(value.into()),
            default.map(|d| RegValue::Sz(d.into())),
        )
    }

    pub fn each_subkey_dw(mut self, hive: Hive, key: &str, name: &str, value: u32, default: Option<u32>) -> Self {
        self.0.actions.push(Action::RegEachSubkey {
            hive,
            key: key.into(),
            name: name.into(),
            value: RegValue::Dword(value),
            default: default.map(RegValue::Dword),
        });
        self
    }

    pub fn svc(mut self, name: &str, start: StartType, default: StartType) -> Self {
        self.0.actions.push(Action::Service {
            name: name.into(),
            start,
            default,
        });
        self
    }

    /// Disable a scheduled task (enabled by default).
    pub fn task_off(mut self, path: &str) -> Self {
        self.0.actions.push(Action::Task {
            path: path.into(),
            enabled: false,
            default: true,
        });
        self
    }

    /// Set a power setting for AC (and optionally DC) on the active plan.
    pub fn power(
        mut self,
        subgroup: &str,
        setting: &str,
        ac: u32,
        dc: Option<u32>,
        defaults: (u32, u32),
    ) -> Self {
        self.0.actions.push(Action::PowerSetting {
            subgroup: subgroup.into(),
            setting: setting.into(),
            ac,
            dc,
            default_ac: defaults.0,
            default_dc: defaults.1,
        });
        self
    }

    pub fn plan(mut self, plan: PowerPlan) -> Self {
        self.0.actions.push(Action::PowerPlan(plan));
        self
    }

    pub fn shell(mut self, apply: Vec<Cmd>, revert: Vec<Cmd>, probe: Probe) -> Self {
        self.0.actions.push(Action::Shell {
            apply,
            revert,
            probe,
        });
        self
    }

    pub fn appx(mut self, package: &str) -> Self {
        self.0.actions.push(Action::AppxRemove {
            package: package.into(),
        });
        self
    }

    pub fn done(self) -> Tweak {
        self.0
    }
}
