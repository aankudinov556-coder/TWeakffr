//! Presets: curated sets of tweaks. Dangerous tweaks are never part of a
//! preset – they must always be enabled one by one with confirmation.

use crate::catalog::Catalog;
use crate::model::{Category, Risk, Tweak};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProfileId {
    Recommended,
    Gaming,
    Privacy,
    Laptop,
    Debloat,
    Maximum,
}

impl ProfileId {
    pub const ALL: [ProfileId; 6] = [
        ProfileId::Recommended,
        ProfileId::Gaming,
        ProfileId::Privacy,
        ProfileId::Laptop,
        ProfileId::Debloat,
        ProfileId::Maximum,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ProfileId::Recommended => "recommended",
            ProfileId::Gaming => "gaming",
            ProfileId::Privacy => "privacy",
            ProfileId::Laptop => "laptop",
            ProfileId::Debloat => "debloat",
            ProfileId::Maximum => "maximum",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    /// Icon name (see `assets/icons`).
    pub fn icon(self) -> &'static str {
        match self {
            ProfileId::Recommended => "sparkle",
            ProfileId::Gaming => "gaming",
            ProfileId::Privacy => "privacy",
            ProfileId::Laptop => "battery",
            ProfileId::Debloat => "apps",
            ProfileId::Maximum => "bolt",
        }
    }
}

const GAMING_EXTRA: &[&str] = &[
    "gaming.gamebar_tips_off",
    "gaming.hags",
    "gaming.fse_off",
    "gaming.windowed_optimizations",
    "gaming.dynamic_tick_off",
    "gaming.global_timer_resolution",
    "performance.reduce_animations",
    "performance.memory_compression_off",
    "performance.background_apps_off",
    "power.ultimate_plan",
    "power.throttling_off",
    "power.pcie_aspm_off",
    "power.cpu_min_100",
    "power.core_parking_off",
    "network.nagle_off",
    "network.ndu_off",
];

const LAPTOP_EXCLUDE: &[&str] = &["power.disk_never_sleep", "power.usb_suspend_off"];

const LAPTOP_EXTRA: &[&str] = &[
    "performance.reduce_animations",
    "performance.background_apps_off",
    "interface.transparency_off",
];

const DEBLOAT_EXTRA: &[&str] = &[
    "privacy.suggestions_off",
    "privacy.copilot_off",
    "interface.widgets_off",
    "interface.chat_icon_off",
    "interface.lockscreen_tips_off",
    "interface.start_recommendations_off",
];

/// Resolves a profile to the list of tweak ids it enables, in catalog order.
pub fn profile_tweaks(catalog: &Catalog, profile: ProfileId) -> Vec<String> {
    let pick = |f: &dyn Fn(&Tweak) -> bool| -> Vec<String> {
        catalog
            .tweaks
            .iter()
            .filter(|t| t.risk != Risk::Dangerous && f(t))
            .map(|t| t.id.clone())
            .collect()
    };
    match profile {
        ProfileId::Recommended => pick(&|t| t.recommended),
        ProfileId::Gaming => pick(&|t| t.recommended || GAMING_EXTRA.contains(&t.id.as_str())),
        ProfileId::Privacy => pick(&|t| {
            t.recommended
                || (t.category == Category::Privacy && t.reversible())
                || t.id == "network.delivery_p2p_off"
                || t.id == "network.llmnr_off"
                || t.id == "services.geolocation"
        }),
        ProfileId::Laptop => pick(&|t| {
            (t.recommended && !LAPTOP_EXCLUDE.contains(&t.id.as_str())) || LAPTOP_EXTRA.contains(&t.id.as_str())
        }),
        ProfileId::Debloat => {
            pick(&|t| (t.category == Category::Apps && t.risk == Risk::Safe) || DEBLOAT_EXTRA.contains(&t.id.as_str()))
        }
        ProfileId::Maximum => pick(&|t| t.reversible()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;

    #[test]
    fn all_profile_ids_exist_in_catalog() {
        let c = catalog();
        for list in [GAMING_EXTRA, LAPTOP_EXCLUDE, LAPTOP_EXTRA, DEBLOAT_EXTRA] {
            for id in list {
                assert!(c.get(id).is_some(), "unknown tweak id in profile: {id}");
            }
        }
    }

    #[test]
    fn profiles_never_contain_dangerous_tweaks() {
        let c = catalog();
        for p in ProfileId::ALL {
            let ids = profile_tweaks(c, p);
            assert!(!ids.is_empty(), "profile {p:?} is empty");
            for id in ids {
                assert_ne!(c.get(&id).unwrap().risk, Risk::Dangerous, "{p:?} contains {id}");
            }
        }
    }

    #[test]
    fn only_debloat_removes_apps() {
        let c = catalog();
        for p in ProfileId::ALL {
            if p == ProfileId::Debloat {
                continue;
            }
            for id in profile_tweaks(c, p) {
                assert!(c.get(&id).unwrap().reversible(), "{p:?} contains irreversible {id}");
            }
        }
    }

    #[test]
    fn profile_keys_roundtrip() {
        for p in ProfileId::ALL {
            assert_eq!(ProfileId::from_key(p.key()), Some(p));
        }
        assert_eq!(ProfileId::from_key("nope"), None);
    }

    #[test]
    fn laptop_has_no_power_hungry_tweaks() {
        let ids = profile_tweaks(catalog(), ProfileId::Laptop);
        for bad in [
            "power.ultimate_plan",
            "power.cpu_min_100",
            "power.core_parking_off",
            "power.throttling_off",
        ] {
            assert!(!ids.iter().any(|i| i == bad), "laptop contains {bad}");
        }
    }
}
