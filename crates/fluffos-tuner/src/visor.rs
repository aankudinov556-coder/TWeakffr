//! Byte's visor face drawn with smooth vector strokes — the same language
//! as the character art: closed `^ ^` arcs, a `w` mouth, an angry squint
//! with a cross "vein" mark, blush. Used for small avatars (toasts, busy
//! card) where the full character art would be too small.

use crate::theme::{Palette, alpha};
use egui::{Color32, Painter, Pos2, Shape, Stroke, pos2, vec2};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Expr {
    /// Closed happy arcs `^ ^` and a `w` mouth.
    Happy,
    /// Happy + blush (success).
    Shy,
    /// Slanted squint, cross mark (error / warning).
    Angry,
    /// Open round eyes (info, neutral).
    Neutral,
    /// Flat closed eyes (idle, sleeping).
    Sleep,
}

impl Expr {
    pub const ALL: [Expr; 5] = [Expr::Happy, Expr::Shy, Expr::Angry, Expr::Neutral, Expr::Sleep];
}

/// Points of a circular arc.
fn arc(center: Pos2, r: f32, from: f32, to: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let a = from + (to - from) * i as f32 / n as f32;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect()
}

/// `w` / `:3` mouth.
fn mouth_w(center: Pos2, w: f32) -> Vec<Pos2> {
    let h = w * 0.32;
    vec![
        center + vec2(-w, -h * 0.4),
        center + vec2(-w * 0.5, h * 0.6),
        center + vec2(0.0, -h * 0.2),
        center + vec2(w * 0.5, h * 0.6),
        center + vec2(w, -h * 0.4),
    ]
}

/// Draws a round visor head of `radius` at `center`.
/// `blink` (0..1) closes open eyes; `time` drives tiny idle motions.
pub fn draw(painter: &Painter, center: Pos2, radius: f32, p: &Palette, expr: Expr, blink: f32) {
    let r = radius;
    // glass
    painter.circle_filled(center, r, p.visor());
    painter.circle_stroke(center, r, Stroke::new((r * 0.06).max(1.0), alpha(p.accent, 0.55)));
    // gloss: a soft arc on the upper left
    painter.add(Shape::line(
        arc(center, r * 0.78, PI * 1.12, PI * 1.42, 10),
        Stroke::new(r * 0.07, alpha(Color32::WHITE, 0.10)),
    ));

    let eye = p.eyes();
    let sw = (r * 0.11).max(1.2);
    let stroke = Stroke::new(sw, eye);
    let ex = r * 0.38;
    let ey = center.y - r * 0.06;
    match expr {
        Expr::Happy | Expr::Shy => {
            for s in [-1.0, 1.0] {
                let c = pos2(center.x + s * ex, ey + r * 0.1);
                painter.add(Shape::line(arc(c, r * 0.2, PI * 1.1, PI * 1.9, 12), stroke));
            }
        }
        Expr::Angry => {
            for s in [-1.0f32, 1.0] {
                let inner = pos2(center.x + s * ex * 0.55, ey + r * 0.08);
                let outer = pos2(center.x + s * ex * 1.45, ey - r * 0.12);
                let low = pos2(center.x + s * ex * 1.1, ey + r * 0.16);
                painter.add(Shape::convex_polygon(
                    if s < 0.0 {
                        vec![outer, inner, low]
                    } else {
                        vec![inner, outer, low]
                    },
                    eye,
                    Stroke::NONE,
                ));
            }
            // cross "vein" mark, top right of the visor
            let m = pos2(center.x + r * 0.42, center.y - r * 0.5);
            let k = r * 0.12;
            let vs = Stroke::new(sw * 0.8, eye);
            for (a, b) in [
                (vec2(-k, -k), vec2(-k * 0.35, -k * 0.35)),
                (vec2(k, -k), vec2(k * 0.35, -k * 0.35)),
            ] {
                painter.line_segment([m + a, m + b], vs);
                painter.line_segment([m + vec2(a.x, -a.y), m + vec2(b.x, -b.y)], vs);
            }
        }
        Expr::Neutral => {
            let h = (1.0 - blink).max(0.12);
            for s in [-1.0, 1.0] {
                let c = pos2(center.x + s * ex, ey);
                painter.add(Shape::ellipse_filled(c, vec2(r * 0.1, r * 0.17 * h), eye));
            }
        }
        Expr::Sleep => {
            for s in [-1.0, 1.0] {
                let c = pos2(center.x + s * ex, ey + r * 0.05);
                painter.line_segment([c - vec2(r * 0.16, 0.0), c + vec2(r * 0.16, 0.0)], stroke);
            }
        }
    }
    // mouth
    let mc = pos2(center.x, center.y + r * 0.36);
    match expr {
        Expr::Angry => painter.add(Shape::line(mouth_w(mc, r * 0.13), Stroke::new(sw * 0.8, eye))),
        Expr::Sleep => painter.add(Shape::line(
            arc(mc, r * 0.07, 0.0, PI * 2.0, 12),
            Stroke::new(sw * 0.7, eye),
        )),
        _ => painter.add(Shape::line(mouth_w(mc, r * 0.15), Stroke::new(sw * 0.8, eye))),
    };
    if expr == Expr::Shy {
        for s in [-1.0, 1.0] {
            let c = pos2(center.x + s * ex * 1.35, ey + r * 0.32);
            for k in 0..3 {
                let x = c.x + (k as f32 - 1.0) * r * 0.07;
                painter.line_segment(
                    [pos2(x + r * 0.02, c.y - r * 0.04), pos2(x - r * 0.02, c.y + r * 0.04)],
                    Stroke::new(sw * 0.55, alpha(p.lilac, 0.8)),
                );
            }
        }
    }
}

/// Byte's head mark: cat ears with violet insides, black fur, the visor
/// face and a headphone cup. Readable from ~24 px (logo, avatars).
pub fn head(painter: &Painter, center: Pos2, r: f32, p: &Palette, expr: Expr, blink: f32) {
    let fur = p.ink;
    let edge = Stroke::new((r * 0.06).max(1.0), alpha(p.accent, 0.55));
    for s in [-1.0f32, 1.0] {
        let base_in = center + vec2(s * r * 0.18, -r * 0.88);
        let base_out = center + vec2(s * r * 0.86, -r * 0.42);
        let tip = center + vec2(s * r * 0.86, -r * 1.38);
        painter.add(Shape::convex_polygon(
            if s < 0.0 {
                vec![tip, base_in, base_out]
            } else {
                vec![base_in, tip, base_out]
            },
            fur,
            edge,
        ));
        let k = 0.55;
        let c = (base_in + base_out.to_vec2() + tip.to_vec2()) / 3.0;
        let inner = [base_in, tip, base_out].map(|q| c + (q - c) * k + vec2(0.0, r * 0.06));
        painter.add(Shape::convex_polygon(
            if s < 0.0 {
                vec![inner[1], inner[0], inner[2]]
            } else {
                inner.to_vec()
            },
            alpha(p.accent, 0.85),
            Stroke::NONE,
        ));
    }
    painter.circle_filled(center, r, fur);
    painter.circle_stroke(center, r, edge);
    // headphone cup on the left
    let cup = center + vec2(-r * 0.95, r * 0.08);
    painter.circle_filled(cup, r * 0.3, fur);
    painter.circle_stroke(cup, r * 0.3, Stroke::new((r * 0.07).max(1.0), p.accent));
    draw(painter, center + vec2(r * 0.06, r * 0.06), r * 0.74, p, expr, blink);
}

/// Natural blink: 0..1 closedness at time `t`, roughly every 3–6 s.
pub fn blink_amount(t: f64, seed: u32) -> f32 {
    let mut start = 0.0f64;
    let mut i = 0u32;
    loop {
        let gap = 3.0 + 3.0 * crate::anim::hash01(seed.wrapping_add(i)) as f64;
        if start + gap > t || i > 100_000 {
            break;
        }
        start += gap;
        i += 1;
    }
    let since = (t - start) as f32;
    if (0.0..0.16).contains(&since) {
        1.0 - ((since / 0.16) * 2.0 - 1.0).abs()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_expression_draws_without_panicking() {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            for (i, e) in Expr::ALL.into_iter().enumerate() {
                for p in [Palette::DARK, Palette::LIGHT] {
                    head(ui.painter(), pos2(40.0 + i as f32 * 60.0, 200.0), 20.0, &p, e, 0.0);
                    draw(ui.painter(), pos2(40.0 + i as f32 * 60.0, 40.0), 24.0, &p, e, 0.0);
                    draw(ui.painter(), pos2(40.0 + i as f32 * 60.0, 120.0), 6.0, &p, e, 1.0);
                }
            }
        });
        out.textures_delta.clear();
        assert!(!out.shapes.is_empty());
    }

    #[test]
    fn mouth_is_symmetric() {
        let m = mouth_w(pos2(0.0, 0.0), 10.0);
        for (a, b) in m.iter().zip(m.iter().rev()) {
            assert!((a.x + b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4);
        }
    }

    #[test]
    fn blinks_happen_but_rarely() {
        let v: Vec<f32> = (0..6000).map(|i| blink_amount(i as f64 * 0.01, 3)).collect();
        let closed = v.iter().filter(|x| **x > 0.5).count();
        assert!(closed > 0 && closed < 200, "{closed}");
    }
}
