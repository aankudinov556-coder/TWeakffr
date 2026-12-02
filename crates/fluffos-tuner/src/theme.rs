//! Design tokens taken from Byte's art: blue-black fur, the violet of her
//! visor eyes, ears and straps (#8448D8). Calm and matte — no neon glows.
//! Fonts and egui visuals live here too.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};
use fluff_core::Risk;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    /// Window background.
    pub bg: Color32,
    /// Sidebar.
    pub sidebar: Color32,
    /// Cards.
    pub surface: Color32,
    /// Hovered / raised cards, inputs, tracks.
    pub surface2: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    /// Byte's violet.
    pub accent: Color32,
    /// Lighter violet for text and icons on dark surfaces.
    pub accent_hi: Color32,
    /// Soft lilac, secondary accent (pending changes, second chart line).
    pub lilac: Color32,
    /// Light "paw pad" color (toggle knob).
    pub fur: Color32,
    /// Black fur.
    pub ink: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub shadow: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Palette {
    pub const DARK: Palette = Palette {
        dark: true,
        bg: rgb(0x0E0C13),
        sidebar: rgb(0x110E17),
        surface: rgb(0x16131D),
        surface2: rgb(0x1E1A28),
        border: rgb(0x2A2436),
        text: rgb(0xECE8F4),
        text_dim: rgb(0xA59EB6),
        text_faint: rgb(0x6F6883),
        accent: rgb(0x8448D8),
        accent_hi: rgb(0xA982EC),
        lilac: rgb(0xB7A3E6),
        fur: rgb(0xEDE9F5),
        ink: rgb(0x0B0910),
        success: rgb(0x86C9AD),
        warning: rgb(0xD8AE6C),
        danger: rgb(0xD7697F),
        shadow: Color32::from_rgba_premultiplied(0, 0, 0, 115),
    };

    pub const LIGHT: Palette = Palette {
        dark: false,
        bg: rgb(0xF2EFF7),
        sidebar: rgb(0xE9E4F1),
        surface: rgb(0xFFFFFF),
        surface2: rgb(0xF5F2FA),
        border: rgb(0xDCD4E8),
        text: rgb(0x16131D),
        text_dim: rgb(0x58516A),
        text_faint: rgb(0x938BA5),
        accent: rgb(0x6E35C4),
        accent_hi: rgb(0x7E45D6),
        lilac: rgb(0x9A7DD6),
        fur: rgb(0xFFFFFF),
        ink: rgb(0x16131D),
        success: rgb(0x3B8F6F),
        warning: rgb(0xA8741F),
        danger: rgb(0xBE4560),
        shadow: Color32::from_rgba_premultiplied(22, 14, 38, 30),
    };

    /// Smoothly blends two palettes (used for the animated theme switch).
    pub fn lerp(a: &Palette, b: &Palette, t: f32) -> Palette {
        let l = |x: Color32, y: Color32| lerp_color(x, y, t);
        Palette {
            dark: if t < 0.5 { a.dark } else { b.dark },
            bg: l(a.bg, b.bg),
            sidebar: l(a.sidebar, b.sidebar),
            surface: l(a.surface, b.surface),
            surface2: l(a.surface2, b.surface2),
            border: l(a.border, b.border),
            text: l(a.text, b.text),
            text_dim: l(a.text_dim, b.text_dim),
            text_faint: l(a.text_faint, b.text_faint),
            accent: l(a.accent, b.accent),
            accent_hi: l(a.accent_hi, b.accent_hi),
            lilac: l(a.lilac, b.lilac),
            fur: l(a.fur, b.fur),
            ink: l(a.ink, b.ink),
            success: l(a.success, b.success),
            warning: l(a.warning, b.warning),
            danger: l(a.danger, b.danger),
            shadow: l(a.shadow, b.shadow),
        }
    }

    pub fn risk(&self, risk: Risk) -> Color32 {
        match risk {
            Risk::Safe => self.success,
            Risk::Moderate => self.warning,
            Risk::Dangerous => self.danger,
        }
    }

    /// Violet of Byte's visor eyes (smooth face drawings).
    pub fn eyes(&self) -> Color32 {
        if self.dark { rgb(0x9C5CF0) } else { rgb(0x8448D8) }
    }

    /// Dark glass of the visor.
    pub fn visor(&self) -> Color32 {
        rgb(0x0B0910)
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Color with alpha in 0..=1 (unmultiplied semantics).
pub fn alpha(c: Color32, a: f32) -> Color32 {
    let a = a.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0) as u8)
}

// --------------------------------------------------------------------- fonts

pub const DISPLAY: &str = "display";
pub const BOLD: &str = "bold";

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn fonts() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let add = |defs: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        defs.font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        &mut defs,
        "Comfortaa",
        include_bytes!("../../../assets/fonts/Comfortaa-Bold.ttf"),
    );
    add(
        &mut defs,
        "Manrope",
        include_bytes!("../../../assets/fonts/Manrope-Medium.ttf"),
    );
    add(
        &mut defs,
        "ManropeBold",
        include_bytes!("../../../assets/fonts/Manrope-Bold.ttf"),
    );
    add(
        &mut defs,
        "JetBrainsMono",
        include_bytes!("../../../assets/fonts/JetBrainsMono-Medium.ttf"),
    );

    // keep egui's built-in fonts as fallbacks (emoji, symbols)
    let fallbacks: Vec<String> = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let family = |first: &[&str]| -> Vec<String> {
        first
            .iter()
            .map(|s| (*s).to_owned())
            .chain(fallbacks.iter().cloned())
            .collect()
    };
    defs.families.insert(FontFamily::Proportional, family(&["Manrope"]));
    defs.families
        .insert(FontFamily::Name(BOLD.into()), family(&["ManropeBold"]));
    defs.families
        .insert(FontFamily::Name(DISPLAY.into()), family(&["Comfortaa", "ManropeBold"]));
    let mut mono = vec!["JetBrainsMono".to_owned()];
    mono.extend(fallbacks.iter().cloned());
    defs.families.insert(FontFamily::Monospace, mono);
    defs
}

// --------------------------------------------------------------------- visuals

pub fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.surface2;
    v.faint_bg_color = p.surface2;
    v.code_bg_color = p.surface2;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent_hi;
    v.selection.bg_fill = alpha(p.accent, 0.35);
    v.selection.stroke = Stroke::new(1.0, p.accent_hi);
    v.window_corner_radius = 18.into();
    v.menu_corner_radius = 12.into();
    v.window_shadow = egui::Shadow {
        offset: [0, 10],
        blur: 32,
        spread: 0,
        color: p.shadow,
    };
    v.popup_shadow = v.window_shadow;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = 10.into();
        w.fg_stroke.color = p.text;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.inactive.bg_fill = p.surface2;
    v.widgets.inactive.weak_bg_fill = p.surface2;
    v.widgets.hovered.bg_fill = lerp_color(p.surface2, p.accent, 0.18);
    v.widgets.hovered.weak_bg_fill = lerp_color(p.surface2, p.accent, 0.18);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
    v.widgets.active.bg_fill = lerp_color(p.surface2, p.accent, 0.3);
    v.widgets.active.weak_bg_fill = lerp_color(p.surface2, p.accent, 0.3);
    v.slider_trailing_fill = true;
    v
}

pub fn style(ctx: &egui::Context, p: &Palette) {
    ctx.global_style_mut(|s| {
        s.visuals = visuals(p);
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(14.0, 7.0);
        s.spacing.interact_size.y = 30.0;
        s.text_styles.insert(egui::TextStyle::Body, body(14.5));
        s.text_styles.insert(egui::TextStyle::Button, body(14.5));
        s.text_styles.insert(egui::TextStyle::Small, body(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, display(24.0));
        s.text_styles.insert(egui::TextStyle::Monospace, mono(12.5));
        s.interaction.selectable_labels = false;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_endpoints() {
        let a = Palette::DARK;
        let b = Palette::LIGHT;
        assert_eq!(Palette::lerp(&a, &b, 0.0), a);
        assert_eq!(Palette::lerp(&a, &b, 1.0), b);
        let mid = Palette::lerp(&a, &b, 0.5);
        assert_ne!(mid.bg, a.bg);
        assert_ne!(mid.bg, b.bg);
    }

    /// WCAG-ish contrast check of body text on cards for both themes.
    #[test]
    fn text_contrast_is_readable() {
        fn lum(c: Color32) -> f32 {
            let ch = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
        }
        fn contrast(a: Color32, b: Color32) -> f32 {
            let (x, y) = (lum(a), lum(b));
            (x.max(y) + 0.05) / (x.min(y) + 0.05)
        }
        for p in [Palette::DARK, Palette::LIGHT] {
            assert!(contrast(p.text, p.surface) >= 7.0, "text on surface");
            assert!(contrast(p.text_dim, p.surface) >= 4.5, "dim text on surface");
            assert!(contrast(p.text, p.bg) >= 7.0, "text on bg");
            assert!(contrast(p.accent, p.surface) >= 3.0, "accent on surface");
        }
    }

    /// Every character of every localized string (plus symbols used in code)
    /// must exist in the bundled fonts — otherwise users would see tofu.
    #[test]
    fn bundled_fonts_cover_all_ui_text() {
        use fluff_core::i18n::{Lang, table};
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts());
        let mut out = ctx.run_ui(Default::default(), |_| {});
        out.textures_delta.clear();
        let mut missing = std::collections::BTreeSet::new();
        let extra = "·↓↑›—–…«»“”%/×0123456789";
        ctx.fonts_mut(|f| {
            for lang in Lang::ALL {
                for text in table(lang).values().map(String::as_str).chain([extra]) {
                    for c in text.chars().filter(|c| !c.is_whitespace()) {
                        for font in [body(14.0), bold(14.0), display(14.0), mono(14.0)] {
                            if !f.has_glyph(&font, c) {
                                missing.insert(format!("{c:?} in {:?}", font.family));
                            }
                        }
                    }
                }
            }
        });
        assert!(missing.is_empty(), "missing glyphs: {missing:?}");
    }

    #[test]
    fn font_families_registered() {
        let f = fonts();
        assert!(f.families.contains_key(&FontFamily::Name(DISPLAY.into())));
        assert!(f.families.contains_key(&FontFamily::Name(BOLD.into())));
        assert_eq!(f.families[&FontFamily::Proportional][0], "Manrope");
    }
}
