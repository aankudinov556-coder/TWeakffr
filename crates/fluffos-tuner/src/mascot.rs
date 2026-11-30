//! Byte the mascot: poses, reactions and rendering.
//!
//! Art comes from (first match wins):
//! 1. `<data dir>\mascot\<pose>.png` — drop-in overrides at runtime;
//! 2. `assets/mascot/<pose>.png` embedded at build time (see build.rs);
//! 3. the vector placeholder bust with an animated LED visor.
//!
//! See `docs/MASCOT_POSES.md` for the list of poses and art requirements.

use crate::anim;
use crate::theme::{Palette, alpha};
use crate::visor::{self, Face, VisorFrame};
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

    /// File name stem of the art for this pose.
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

    /// Visor expression used by the placeholder for this pose.
    pub fn face(self) -> Face {
        match self {
            Pose::Idle | Pose::Peek => Face::Neutral,
            Pose::Greet | Pose::Gaming => Face::Happy,
            Pose::Working | Pose::Cleaning => Face::Focus,
            Pose::Success => Face::Love,
            Pose::Error => Face::Error,
            Pose::Warning => Face::Warn,
            Pose::Thinking => Face::Think,
            Pose::Privacy => Face::Star,
            Pose::Sleeping => Face::Sleep,
            Pose::Hot => Face::Dizzy,
            Pose::Reboot => Face::Surprised,
        }
    }

    /// Prop icon floating next to the placeholder (until real art exists).
    pub fn prop(self) -> Option<&'static str> {
        match self {
            Pose::Cleaning => Some("cleanup"),
            Pose::Gaming => Some("gaming"),
            Pose::Privacy => Some("privacy"),
            Pose::Reboot => Some("reboot"),
            Pose::Hot => Some("temp"),
            Pose::Warning => Some("danger"),
            Pose::Success => Some("heart"),
            Pose::Working => Some("settings"),
            _ => None,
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

/// Normalized visor rectangle of the placeholder art (x, y, w, h).
pub const PLACEHOLDER_VISOR: [f32; 4] = [0.274, 0.320, 0.451, 0.238];

pub struct Mascot {
    pub pose: Pose,
    pose_since: f64,
    prev_pose: Pose,
    reaction: Option<(Reaction, f64)>,
    art: HashMap<Pose, TextureHandle>,
    loaded: bool,
    seed: u32,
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
            seed: 11,
        }
    }
}

fn decode_png(bytes: &[u8]) -> Option<ColorImage> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

impl Mascot {
    /// Loads embedded + user override art (once).
    pub fn load_art(&mut self, ctx: &egui::Context, user_dir: &Path) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        for pose in Pose::ALL {
            let user = user_dir.join(format!("{}.png", pose.file()));
            let bytes: Option<Vec<u8>> = std::fs::read(&user).ok().or_else(|| {
                EMBEDDED_MASCOT
                    .iter()
                    .find(|(n, _)| *n == pose.file())
                    .map(|(_, b)| b.to_vec())
            });
            if let Some(img) = bytes.as_deref().and_then(decode_png) {
                let tex = ctx.load_texture(format!("mascot/{}", pose.file()), img, TextureOptions::LINEAR);
                self.art.insert(pose, tex);
            }
        }
    }

    pub fn has_art(&self, pose: Pose) -> bool {
        self.art.contains_key(&pose)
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

    /// Draws Byte into `rect`. `big` enables the floating prop and shadow.
    pub fn paint(&mut self, ui: &Ui, rect: Rect, p: &Palette, animate: bool, big: bool) {
        let now = ui.input(|i| i.time);
        let t = if animate { now as f32 } else { 0.0 };
        let painter = ui.painter();

        // body motion --------------------------------------------------------
        let breathe = if animate { (t * 2.1).sin() * 0.012 } else { 0.0 };
        let float = if animate {
            (t * 1.3).sin() * rect.height() * 0.012
        } else {
            0.0
        };
        let mut dx = 0.0;
        let mut dy = float;
        let mut squash = 1.0 + breathe;
        if let Some((r, start)) = self.reaction {
            let age = (now - start) as f32;
            match r {
                Reaction::Bounce => {
                    dy -= anim::wobble(age, 1.6, 4.0).abs() * rect.height() * 0.08;
                    squash += anim::wobble(age, 3.2, 5.0) * 0.04;
                }
                Reaction::Shake => dx += anim::wobble(age, 7.0, 5.0) * rect.width() * 0.04,
                Reaction::Hop => dy -= anim::wobble(age, 1.2, 3.0).abs() * rect.height() * 0.05,
            }
            if age > 1.6 {
                self.reaction = None;
            } else {
                ui.ctx().request_repaint();
            }
        }
        // pose cross-fade
        let fade = anim::progress(now, self.pose_since, 0.25);

        // ground shadow
        if big {
            let w = rect.width() * (0.5 - (-dy / rect.height()) * 0.6);
            painter.add(egui::Shape::ellipse_filled(
                pos2(rect.center().x, rect.bottom() - rect.height() * 0.015),
                vec2(w * 0.5, rect.height() * 0.025),
                alpha(Color32::BLACK, if p.dark { 0.35 } else { 0.12 }),
            ));
        }

        let h = rect.height() * squash;
        let w = rect.width() * (2.0 - squash);
        let body = Rect::from_min_size(pos2(rect.center().x - w / 2.0 + dx, rect.bottom() - h + dy), vec2(w, h));

        // aura
        if big {
            crate::background::glow(
                painter,
                body.center(),
                rect.width() * 0.55,
                alpha(p.accent, if p.dark { 0.18 } else { 0.12 }),
            );
        }

        let pose = self.pose;
        if let Some(tex) = self.art.get(&pose) {
            if fade < 1.0
                && let Some(prev) = self.art.get(&self.prev_pose)
            {
                paint_texture(painter, prev, body, 1.0 - fade);
            }
            paint_texture(painter, tex, body, fade);
            return;
        }

        // placeholder: vector bust + animated LED visor ----------------------
        egui::Image::new(egui::ImageSource::Uri("bytes://mascot/placeholder.svg".into()))
            .fit_to_exact_size(body.size())
            .paint_at(ui, body);
        let [vx, vy, vw, vh] = PLACEHOLDER_VISOR;
        let visor = Rect::from_min_size(
            body.min + vec2(vx * body.width(), vy * body.height()),
            vec2(vw * body.width(), vh * body.height()),
        );
        let blink = if animate {
            visor::blink_amount(now, self.seed)
        } else {
            0.0
        };
        let look = if animate {
            ((t * 0.35).sin() * 1.4).clamp(-1.0, 1.0) * 0.6
        } else {
            0.0
        };
        visor::draw(
            painter,
            visor,
            p,
            &VisorFrame {
                face: pose.face(),
                time: now,
                blink,
                look,
                animate,
            },
        );
        if big && let Some(prop) = pose.prop() {
            let s = rect.width() * 0.2;
            let bob = if animate { (t * 2.4).sin() * 4.0 } else { 0.0 };
            let c = pos2(body.right() - s * 0.55, body.top() + body.height() * 0.62 + bob);
            let r = Rect::from_center_size(c, vec2(s, s));
            painter.circle_filled(c, s * 0.62, alpha(p.surface, 0.92));
            painter.circle_stroke(c, s * 0.62, egui::Stroke::new(1.5, alpha(p.accent, 0.6)));
            crate::icons::paint(ui, prop, r.shrink(s * 0.22), p.accent_hi);
        }
        if animate {
            ui.ctx().request_repaint();
        }
    }
}

fn paint_texture(painter: &egui::Painter, tex: &TextureHandle, rect: Rect, opacity: f32) {
    // keep aspect ratio, anchor to the bottom center
    let size = tex.size_vec2();
    let scale = (rect.width() / size.x).min(rect.height() / size.y);
    let s = size * scale;
    let r = Rect::from_min_size(pos2(rect.center().x - s.x / 2.0, rect.bottom() - s.y), s);
    painter.image(
        tex.id(),
        r,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        alpha(Color32::WHITE, opacity),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_files_are_unique_and_documented() {
        let doc = include_str!("../../../docs/MASCOT_POSES.md");
        let mut seen = std::collections::HashSet::new();
        for p in Pose::ALL {
            assert!(seen.insert(p.file()));
            assert!(
                doc.contains(&format!("`{}.png`", p.file())),
                "{} missing in MASCOT_POSES.md",
                p.file()
            );
        }
    }

    #[test]
    fn placeholder_visor_inside_unit_square() {
        let [x, y, w, h] = PLACEHOLDER_VISOR;
        assert!(x >= 0.0 && y >= 0.0 && x + w <= 1.0 && y + h <= 1.0);
    }

    #[test]
    fn png_decoding() {
        let png = include_bytes!("../../../assets/logo-256.png");
        let img = decode_png(png).expect("decodes");
        assert_eq!(img.size, [256, 256]);
        assert!(decode_png(b"not a png").is_none());
    }
}
