//! Byte the mascot: poses, reactions and rendering of the character art.
//!
//! Every app state ([`Pose`]) maps to a list of art files; the first one
//! that exists wins. Sources, in priority order:
//! 1. `<data dir>\mascot\<name>.png` — drop-in overrides at runtime;
//! 2. `assets/mascot/<name>.png` embedded at build time (see build.rs).
//!
//! The current art sheet has four poses (`wave`, `angry`, `shy`, `sit`);
//! an artist can add a dedicated `<pose>.png` (e.g. `sleeping.png`) at any
//! time and it takes precedence. See `docs/MASCOT_POSES.md`.

use crate::anim;
use crate::theme::{Palette, alpha};
use crate::visor::{self, Expr};
use egui::{Color32, ColorImage, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use std::collections::HashMap;
use std::path::Path;

include!(concat!(env!("OUT_DIR"), "/mascot_assets.rs"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    Idle,
    Greet,
    Working,
    Success,
    Error,
    Warning,
    Thinking,
    Cleaning,
    Gaming,
    Privacy,
    Sleeping,
    Hot,
    Peek,
    Reboot,
}

/// Art files of the current character sheet.
pub const SHEET: [&str; 4] = ["wave", "angry", "shy", "sit"];

impl Pose {
    pub const ALL: [Pose; 14] = [
        Pose::Idle,
        Pose::Greet,
        Pose::Working,
        Pose::Success,
        Pose::Error,
        Pose::Warning,
        Pose::Thinking,
        Pose::Cleaning,
        Pose::Gaming,
        Pose::Privacy,
        Pose::Sleeping,
        Pose::Hot,
        Pose::Peek,
        Pose::Reboot,
    ];

    /// Dedicated file name for this pose (optional art).
    pub fn file(self) -> &'static str {
        match self {
            Pose::Idle => "idle",
            Pose::Greet => "greet",
            Pose::Working => "working",
            Pose::Success => "success",
            Pose::Error => "error",
            Pose::Warning => "warning",
            Pose::Thinking => "thinking",
            Pose::Cleaning => "cleaning",
            Pose::Gaming => "gaming",
            Pose::Privacy => "privacy",
            Pose::Sleeping => "sleeping",
            Pose::Hot => "hot",
            Pose::Peek => "peek",
            Pose::Reboot => "reboot",
        }
    }

    /// Pose of the sheet used when there is no dedicated file.
    pub fn sheet_art(self) -> &'static str {
        match self {
            Pose::Greet | Pose::Cleaning | Pose::Gaming | Pose::Peek | Pose::Reboot => "wave",
            Pose::Error | Pose::Warning | Pose::Hot => "angry",
            Pose::Idle | Pose::Success => "shy",
            Pose::Working | Pose::Thinking | Pose::Privacy | Pose::Sleeping => "sit",
        }
    }

    /// Art candidates, best first.
    pub fn art(self) -> [&'static str; 2] {
        [self.file(), self.sheet_art()]
    }

    /// Expression for the small visor avatar.
    pub fn expr(self) -> Expr {
        match self {
            Pose::Greet | Pose::Cleaning | Pose::Gaming | Pose::Peek => Expr::Happy,
            Pose::Success | Pose::Privacy => Expr::Shy,
            Pose::Error | Pose::Warning | Pose::Hot => Expr::Angry,
            Pose::Sleeping => Expr::Sleep,
            Pose::Idle | Pose::Working | Pose::Thinking | Pose::Reboot => Expr::Neutral,
        }
    }
}

/// One-shot body animation layered on top of the pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Bounce,
    Shake,
    Hop,
}

struct Art {
    tex: TextureHandle,
    /// Soft blurred silhouette used as a backlight.
    aura: TextureHandle,
    /// How much bigger the aura canvas is than the art (fraction per side).
    aura_margin: f32,
}

pub struct Mascot {
    pub pose: Pose,
    pose_since: f64,
    prev_pose: Pose,
    reaction: Option<(Reaction, f64)>,
    art: HashMap<String, Art>,
    loaded: bool,
}

impl Default for Mascot {
    fn default() -> Self {
        Self {
            pose: Pose::Greet,
            pose_since: 0.0,
            prev_pose: Pose::Greet,
            reaction: None,
            art: HashMap::new(),
            loaded: false,
        }
    }
}

pub fn decode_png(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

/// Builds a soft silhouette: alpha downsampled by `step`, dilated and blurred,
/// with a transparent margin of `margin` cells. Returns (image, margin cells).
pub fn aura_image(src: &ColorImage, step: usize, margin: usize) -> ColorImage {
    let [w, h] = src.size;
    let (sw, sh) = (w.div_ceil(step), h.div_ceil(step));
    let (aw, ah) = (sw + 2 * margin, sh + 2 * margin);
    let mut a = vec![0f32; aw * ah];
    for y in 0..h {
        for x in 0..w {
            let v = src.pixels[y * w + x].a() as f32 / 255.0;
            let i = (y / step + margin) * aw + x / step + margin;
            a[i] = a[i].max(v);
        }
    }
    // two box blur passes (horizontal + vertical each)
    let radius = margin.max(1) as isize / 2;
    for _ in 0..2 {
        for horizontal in [true, false] {
            let mut out = vec![0f32; aw * ah];
            for y in 0..ah as isize {
                for x in 0..aw as isize {
                    let mut sum = 0.0;
                    let mut n = 0.0;
                    for d in -radius..=radius {
                        let (xx, yy) = if horizontal { (x + d, y) } else { (x, y + d) };
                        if xx >= 0 && yy >= 0 && (xx as usize) < aw && (yy as usize) < ah {
                            sum += a[yy as usize * aw + xx as usize];
                            n += 1.0;
                        }
                    }
                    out[y as usize * aw + x as usize] = sum / n;
                }
            }
            a = out;
        }
    }
    let pixels = a
        .iter()
        .map(|v| Color32::from_rgba_unmultiplied(255, 255, 255, (v.clamp(0.0, 1.0) * 255.0) as u8))
        .collect();
    ColorImage::new([aw, ah], pixels)
}

impl Mascot {
    /// Loads embedded + user override art (once).
    pub fn load_art(&mut self, ctx: &egui::Context, user_dir: &Path) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        let mut names: Vec<&str> = SHEET.to_vec();
        names.extend(Pose::ALL.iter().map(|p| p.file()));
        names.extend(EMBEDDED_MASCOT.iter().map(|(n, _)| *n));
        names.sort_unstable();
        names.dedup();
        for name in names {
            let bytes: Option<Vec<u8>> = std::fs::read(user_dir.join(format!("{name}.png"))).ok().or_else(|| {
                EMBEDDED_MASCOT
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, b)| b.to_vec())
            });
            let Some(img) = bytes.as_deref().and_then(decode_png) else {
                continue;
            };
            let step = 4;
            let margin = 8;
            let aura_img = aura_image(&img, step, margin);
            let aura_margin = (margin * step) as f32 / img.size[0] as f32;
            let tex = ctx.load_texture(format!("mascot/{name}"), img, TextureOptions::LINEAR);
            let aura = ctx.load_texture(format!("mascot/{name}/aura"), aura_img, TextureOptions::LINEAR);
            self.art.insert(name.to_owned(), Art { tex, aura, aura_margin });
        }
    }

    fn art_for(&self, pose: Pose) -> Option<&Art> {
        pose.art().iter().find_map(|n| self.art.get(*n))
    }

    pub fn has_art(&self, pose: Pose) -> bool {
        self.art_for(pose).is_some()
    }

    pub fn set_pose(&mut self, pose: Pose, now: f64) {
        if pose != self.pose {
            self.prev_pose = self.pose;
            self.pose = pose;
            self.pose_since = now;
        }
    }

    pub fn react(&mut self, r: Reaction, now: f64) {
        self.reaction = Some((r, now));
    }

    /// Draws Byte into `rect` (bottom-center anchored). `big` adds the
    /// ground shadow and a soft spotlight.
    pub fn paint(&mut self, ui: &Ui, rect: Rect, p: &Palette, animate: bool, big: bool) {
        let now = ui.input(|i| i.time);
        let t = if animate { now as f32 } else { 0.0 };
        let painter = ui.painter();

        // body motion: slow breathing + one-shot reactions
        let mut dx = 0.0;
        let mut dy = 0.0;
        let mut squash = 1.0 + if animate { (t * 1.8).sin() * 0.008 } else { 0.0 };
        if let Some((r, start)) = self.reaction {
            let age = (now - start) as f32;
            match r {
                Reaction::Bounce => {
                    dy -= anim::wobble(age, 1.5, 4.0).abs() * rect.height() * 0.06;
                    squash += anim::wobble(age, 3.0, 5.0) * 0.03;
                }
                Reaction::Shake => dx += anim::wobble(age, 6.0, 5.0) * rect.width() * 0.03,
                Reaction::Hop => dy -= anim::wobble(age, 1.2, 3.0).abs() * rect.height() * 0.04,
            }
            if age > 1.6 || !animate {
                self.reaction = None;
            } else {
                ui.ctx().request_repaint();
            }
        }
        let fade = if animate {
            anim::progress(now, self.pose_since, 0.3)
        } else {
            1.0
        };

        if big {
            crate::background::glow(
                painter,
                pos2(rect.center().x, rect.center().y + rect.height() * 0.08),
                rect.width() * 0.62,
                alpha(p.accent, if p.dark { 0.10 } else { 0.08 }),
            );
            let lift = (-dy / rect.height()).max(0.0);
            painter.add(egui::Shape::ellipse_filled(
                pos2(rect.center().x, rect.bottom() - rect.height() * 0.02),
                vec2(rect.width() * (0.3 - lift), rect.height() * 0.022),
                alpha(Color32::BLACK, if p.dark { 0.45 } else { 0.14 }),
            ));
        }

        let paint_art = |art: &Art, opacity: f32| {
            let size = art.tex.size_vec2();
            let scale = (rect.width() / size.x).min(rect.height() / size.y);
            let s = vec2(size.x * scale * (2.0 - squash), size.y * scale * squash);
            let r = Rect::from_min_size(pos2(rect.center().x - s.x / 2.0 + dx, rect.bottom() - s.y + dy), s);
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            // backlight so black fur separates from dark surfaces
            let m = art.aura_margin * r.width();
            let aura_alpha = if p.dark { 0.32 } else { 0.12 } * opacity;
            painter.image(art.aura.id(), r.expand(m), uv, alpha(p.lilac, aura_alpha));
            painter.image(art.tex.id(), r, uv, alpha(Color32::WHITE, opacity));
        };

        match (self.art_for(self.pose), self.art_for(self.prev_pose)) {
            (Some(cur), prev) => {
                // poses that share one drawing do not cross-fade
                let same = prev.is_some_and(|pr| std::ptr::eq(pr, cur));
                if fade < 1.0 && !same {
                    if let Some(prev) = prev {
                        paint_art(prev, 1.0 - fade);
                    }
                    paint_art(cur, fade);
                } else {
                    paint_art(cur, 1.0);
                }
            }
            (None, _) => {
                // no art at all: a simple visor head so the UI never looks empty
                let r = rect.width().min(rect.height()) * 0.3;
                let c = pos2(rect.center().x + dx, rect.bottom() - r * 1.4 + dy);
                visor::draw(painter, c, r, p, self.pose.expr(), visor::blink_amount(now, 7));
            }
        }
        if fade < 1.0 {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pose_has_embedded_art() {
        for p in Pose::ALL {
            assert!(
                p.art().iter().any(|n| EMBEDDED_MASCOT.iter().any(|(e, _)| e == n)),
                "{p:?} has no art"
            );
        }
        for name in SHEET {
            assert!(EMBEDDED_MASCOT.iter().any(|(e, _)| *e == name), "{name}.png missing");
        }
    }

    #[test]
    fn sheet_art_is_bottom_aligned_and_same_size() {
        let sizes: Vec<[usize; 2]> = SHEET
            .iter()
            .map(|n| {
                let bytes = EMBEDDED_MASCOT.iter().find(|(e, _)| e == n).unwrap().1;
                decode_png(bytes).unwrap().size
            })
            .collect();
        assert!(sizes.windows(2).all(|w| w[0] == w[1]), "{sizes:?}");
    }

    #[test]
    fn docs_cover_every_pose_and_art_file() {
        let doc = include_str!("../../../docs/MASCOT_POSES.md");
        let mut seen = std::collections::HashSet::new();
        for p in Pose::ALL {
            assert!(seen.insert(p.file()));
            assert!(doc.contains(&format!("`{}.png`", p.file())), "{} missing", p.file());
        }
        for name in SHEET {
            assert!(doc.contains(&format!("`{name}.png`")), "{name} missing");
        }
    }

    #[test]
    fn aura_is_soft_and_padded() {
        let mut img = ColorImage::new([40, 40], vec![Color32::TRANSPARENT; 1600]);
        for y in 10..30 {
            for x in 10..30 {
                img.pixels[y * 40 + x] = Color32::BLACK;
            }
        }
        let aura = aura_image(&img, 4, 4);
        assert_eq!(aura.size, [18, 18]);
        let center = aura.pixels[9 * 18 + 9].a();
        let corner = aura.pixels[0].a();
        assert!(center > 150, "center {center}");
        assert!(corner < 10, "corner {corner}");
        // blurred edge: somewhere strictly between
        assert!(aura.pixels.iter().any(|p| p.a() > 30 && p.a() < 200));
    }

    #[test]
    fn png_decoding() {
        let png = include_bytes!("../../../assets/logo-256.png");
        assert_eq!(decode_png(png).expect("decodes").size, [256, 256]);
        assert!(decode_png(b"not a png").is_none());
    }
}
