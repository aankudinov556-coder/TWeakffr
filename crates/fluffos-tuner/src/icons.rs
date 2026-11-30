//! The generated SVG icon set (see `tools/gen_icons.py`), embedded into the
//! binary and registered with egui's image loaders.

use egui::{Color32, ImageSource, Rect};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        /// (name, svg bytes)
        pub const ICONS: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../../../assets/icons/", $name, ".svg")))),*
        ];
    };
}

icons!(
    "visor",
    "sparkle",
    "bolt",
    "gaming",
    "power",
    "battery",
    "privacy",
    "network",
    "interface",
    "services",
    "apps",
    "updates",
    "danger",
    "cleanup",
    "backups",
    "journal",
    "settings",
    "paw",
    "check",
    "close",
    "alert",
    "info",
    "reboot",
    "admin",
    "search",
    "revert",
    "reset",
    "chevron_down",
    "chevron_right",
    "globe",
    "export",
    "import",
    "heart",
    "sun",
    "moon",
    "cpu",
    "ram",
    "disk",
    "gpu",
    "clock",
    "folder",
    "flag",
    "lock",
    "temp",
    "eye",
    "plus",
    "minus",
    "layers",
);

pub const LOGO: &[u8] = include_bytes!("../../../assets/icons/logo.svg");
pub const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo-256.png");
pub const MASCOT_PLACEHOLDER: &[u8] = include_bytes!("../../../assets/mascot/placeholder.svg");

fn uri(name: &str) -> String {
    format!("bytes://icons/{name}.svg")
}

/// Registers every icon with egui. Icons use `currentColor`, which we turn
/// into white so they can be tinted freely at paint time.
pub fn install(ctx: &egui::Context) {
    egui_extras::install_image_loaders(ctx);
    for (name, bytes) in ICONS {
        let svg = String::from_utf8_lossy(bytes).replace("currentColor", "#ffffff");
        ctx.include_bytes(uri(name), svg.into_bytes());
    }
    ctx.include_bytes("bytes://logo.svg", LOGO);
    ctx.include_bytes("bytes://mascot/placeholder.svg", MASCOT_PLACEHOLDER);
}

pub fn exists(name: &str) -> bool {
    ICONS.iter().any(|(n, _)| *n == name)
}

pub fn source(name: &str) -> ImageSource<'static> {
    debug_assert!(exists(name), "unknown icon {name}");
    ImageSource::Uri(uri(name).into())
}

/// Paints icon `name` into `rect`, tinted with `color`.
pub fn paint(ui: &egui::Ui, name: &str, rect: Rect, color: Color32) {
    egui::Image::new(source(name))
        .tint(color)
        .fit_to_exact_size(rect.size())
        .paint_at(ui, rect);
}

/// Icon for a tweak category.
pub fn category(cat: fluff_core::Category) -> &'static str {
    use fluff_core::Category::*;
    match cat {
        Performance => "bolt",
        Gaming => "gaming",
        Power => "power",
        Privacy => "privacy",
        Network => "network",
        Interface => "interface",
        Services => "services",
        Apps => "apps",
        Updates => "updates",
        Security => "danger",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_valid_svg_with_current_color() {
        for (name, bytes) in ICONS {
            let s = std::str::from_utf8(bytes).unwrap();
            assert!(s.starts_with("<svg"), "{name}");
            assert!(s.contains("viewBox=\"0 0 24 24\""), "{name}");
            assert!(s.contains("currentColor"), "{name}");
            assert!(s.trim_end().ends_with("</svg>"), "{name}");
        }
    }

    #[test]
    fn categories_and_profiles_have_icons() {
        for c in fluff_core::Category::ALL {
            assert!(exists(category(c)));
        }
        for p in fluff_core::profiles::ProfileId::ALL {
            assert!(exists(p.icon()), "{}", p.icon());
        }
    }
}
