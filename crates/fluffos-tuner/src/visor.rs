//! Byte's LED visor: dot-matrix expressions drawn pixel by pixel with glow,
//! blinking, scanline shimmer and small per-expression animations.

use crate::anim;
use crate::theme::{Palette, alpha};
use egui::{Color32, Painter, Pos2, Rect, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Neutral,
    Happy,
    Love,
    Star,
    Focus,
    Think,
    Surprised,
    Error,
    Warn,
    Sad,
    Dizzy,
    Sleep,
}

/// 7×7 eye bitmaps. `#` = lit pixel.
fn eye(face: Face, right: bool) -> [&'static str; 7] {
    match face {
        Face::Neutral => [
            ".......", "..###..", ".#####.", ".#####.", ".#####.", "..###..", ".......",
        ],
        Face::Happy => [
            ".......", ".......", "...#...", "..#.#..", ".#...#.", "#.....#", ".......",
        ],
        Face::Love => [
            ".##.##.", "#######", "#######", ".#####.", "..###..", "...#...", ".......",
        ],
        Face::Star => [
            "...#...", "...#...", "..###..", "#######", "..###..", "...#...", "...#...",
        ],
        Face::Focus => [
            ".......", ".......", "#######", "#######", ".......", ".......", ".......",
        ],
        Face::Think => [
            "..###..", ".#####.", ".#####.", "..###..", ".......", ".......", ".......",
        ],
        Face::Surprised => [
            "..###..", ".#...#.", "#.....#", "#.....#", "#.....#", ".#...#.", "..###..",
        ],
        Face::Error => {
            if right {
                [
                    ".....#.", "...##..", ".##....", "#......", ".##....", "...##..", ".....#.",
                ]
            } else {
                [
                    ".#.....", "..##...", "....##.", "......#", "....##.", "..##...", ".#.....",
                ]
            }
        }
        Face::Warn => [
            "...#...", "..###..", "..###..", "...#...", "...#...", ".......", "...#...",
        ],
        Face::Sad => [
            ".......", ".......", "#.....#", ".#...#.", "..#.#..", "...#...", ".......",
        ],
        Face::Dizzy => [
            ".#####.", "#.....#", "#.###.#", "#.#.#.#", "#.##..#", "#.....#", ".#####.",
        ],
        Face::Sleep => [
            ".......", ".......", ".......", ".......", "#######", ".......", ".......",
        ],
    }
}

/// Mouth bitmaps (variable size).
fn mouth(face: Face) -> &'static [&'static str] {
    match face {
        Face::Happy | Face::Love | Face::Star => &["#..#..#", ".##.##."],
        Face::Neutral | Face::Think | Face::Focus => &[".#...#.", "..###.."],
        Face::Surprised => &[".###.", "#...#", ".###."],
        Face::Error | Face::Sad => &["..###..", ".#...#.", "#.....#"],
        Face::Warn => &["#######"],
        Face::Dizzy => &["#.#.#.#", ".#.#.#."],
        Face::Sleep => &["..###.."],
    }
}

fn blushes(face: Face) -> bool {
    matches!(face, Face::Happy | Face::Love)
}

/// Draws a lit LED pixel with a soft halo.
fn led(painter: &Painter, center: Pos2, size: f32, color: Color32, glow: f32) {
    if glow > 0.0 {
        painter.rect_filled(
            Rect::from_center_size(center, Vec2::splat(size * 2.1)),
            size * 0.7,
            alpha(color, 0.16 * glow),
        );
    }
    painter.rect_filled(
        Rect::from_center_size(center, Vec2::splat(size * 0.86)),
        size * 0.22,
        color,
    );
}

// a private paint helper; bundling these into a struct would only add noise
#[allow(clippy::too_many_arguments)]
fn draw_bitmap(
    painter: &Painter,
    rows: &[&str],
    center: Pos2,
    cell: f32,
    color: Color32,
    glow: f32,
    squash: f32,
    flicker: impl Fn(usize, usize) -> f32,
) {
    let h = rows.len() as f32;
    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as f32;
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            if ch != b'#' {
                continue;
            }
            let px = center.x + (x as f32 - (w - 1.0) / 2.0) * cell;
            let py = center.y + (y as f32 - (h - 1.0) / 2.0) * cell * squash;
            let a = flicker(x, y);
            led(painter, pos2(px, py), cell, alpha(color, a), glow);
        }
    }
}

/// Options for one frame of the visor.
pub struct VisorFrame {
    pub face: Face,
    pub time: f64,
    /// 0 = open, 1 = closed (blink).
    pub blink: f32,
    /// Extra horizontal gaze offset in cells (-1..1).
    pub look: f32,
    pub animate: bool,
}

/// Paints a face into `visor` (the dark glass area).
pub fn draw(painter: &Painter, visor: Rect, p: &Palette, f: &VisorFrame) {
    let t = f.time as f32;
    let cell = (visor.height() / 11.5).min(visor.width() / 22.0);
    let led_color = p.led();
    let glow = if p.dark { 1.0 } else { 0.6 };

    // eyes ---------------------------------------------------------------
    let eye_y = visor.top() + visor.height() * 0.42;
    let dx = visor.width() * 0.22;
    let look = f.look * cell;
    let squash = if matches!(f.face, Face::Sleep) {
        1.0
    } else {
        (1.0 - f.blink).max(0.08)
    };
    let bob = if f.animate {
        match f.face {
            Face::Happy | Face::Love | Face::Star => (t * 3.2).sin() * cell * 0.25,
            _ => 0.0,
        }
    } else {
        0.0
    };
    let pulse = if f.animate && f.face == Face::Love {
        1.0 + 0.08 * (t * 6.0).sin().max(0.0)
    } else {
        1.0
    };
    for (i, right) in [(0, false), (1, true)] {
        let cx = visor.center().x + if i == 0 { -dx } else { dx } + look;
        let blinking = f.blink > 0.5 && !matches!(f.face, Face::Sleep | Face::Happy);
        let rows: [&str; 7] = if blinking {
            eye(Face::Sleep, right)
        } else {
            eye(f.face, right)
        };
        let spin = matches!(f.face, Face::Dizzy) && f.animate;
        draw_bitmap(
            painter,
            &rows,
            pos2(cx, eye_y + bob),
            cell * pulse,
            led_color,
            glow,
            if blinking { 1.0 } else { squash },
            |x, y| {
                if spin {
                    // rotating highlight around the spiral
                    let a = ((x as f32 - 3.0).atan2(y as f32 - 3.0) + t * 5.0).sin();
                    0.55 + 0.45 * a
                } else {
                    1.0
                }
            },
        );
    }

    // mouth ----------------------------------------------------------------
    let mouth_rows = mouth(f.face);
    let mouth_y = visor.top() + visor.height() * 0.78;
    let mcell = cell * 0.62;
    let talk = if f.animate && matches!(f.face, Face::Focus) {
        0.6 + 0.4 * (t * 9.0).sin().abs()
    } else {
        1.0
    };
    draw_bitmap(
        painter,
        mouth_rows,
        pos2(visor.center().x + look * 0.5, mouth_y),
        mcell,
        p.glow,
        glow,
        talk,
        |_, _| 1.0,
    );

    // blush ----------------------------------------------------------------
    if blushes(f.face) {
        for s in [-1.0, 1.0] {
            let c = pos2(visor.center().x + s * dx * 1.32, eye_y + cell * 3.6);
            for k in 0..3 {
                led(
                    painter,
                    pos2(c.x + (k as f32 - 1.0) * mcell * 1.1, c.y),
                    mcell * 0.8,
                    alpha(p.glow, 0.75),
                    0.0,
                );
            }
        }
    }

    // floating extras ------------------------------------------------------
    if f.animate {
        match f.face {
            Face::Sleep => {
                for k in 0..3 {
                    let phase = (t * 0.6 + k as f32 / 3.0).fract();
                    let pos = pos2(
                        visor.right() - visor.width() * 0.12 + phase * cell * 3.0,
                        visor.top() + visor.height() * (0.35 - phase * 0.45),
                    );
                    draw_bitmap(
                        painter,
                        &["###", "..#", ".#.", "###"],
                        pos,
                        cell * (0.35 + phase * 0.25),
                        alpha(led_color, 1.0 - phase),
                        0.0,
                        1.0,
                        |_, _| 1.0,
                    );
                }
            }
            Face::Think => {
                for k in 0..3 {
                    let on = ((t * 2.5) as i32).rem_euclid(4) > k;
                    if on {
                        led(
                            painter,
                            pos2(visor.right() - cell * (4.6 - k as f32 * 1.4), visor.top() + cell * 1.6),
                            cell * 0.7,
                            led_color,
                            glow,
                        );
                    }
                }
            }
            Face::Focus => {
                // scanning bar sweeping across the visor
                let phase = ((t * 0.9).fract() * 2.0 - 0.5).clamp(-0.2, 1.2);
                let x = visor.left() + visor.width() * phase;
                painter.rect_filled(
                    Rect::from_center_size(pos2(x, visor.center().y), vec2(cell * 1.2, visor.height() * 0.8)),
                    cell * 0.5,
                    alpha(led_color, 0.12),
                );
            }
            _ => {}
        }
    }

    // scanlines / shimmer --------------------------------------------------
    let lines = (visor.height() / (cell * 0.9)) as i32;
    for i in 0..lines {
        let y = visor.top() + i as f32 * cell * 0.9;
        painter.hline(
            visor.x_range().shrink(cell),
            y,
            egui::Stroke::new(1.0, alpha(Color32::BLACK, if p.dark { 0.16 } else { 0.08 })),
        );
    }
    if f.animate {
        let sweep = ((t * 0.25).fract() * 1.6 - 0.3) * visor.width();
        let x = visor.left() + sweep;
        if x > visor.left() && x < visor.right() {
            painter.line_segment(
                [
                    pos2(x, visor.top() + cell),
                    pos2(x - visor.height() * 0.4, visor.bottom() - cell),
                ],
                egui::Stroke::new(cell * 0.9, alpha(Color32::WHITE, 0.05)),
            );
        }
    }
}

/// Natural blink: returns 0..1 closedness for time `t`, blinking roughly
/// every 3–6 seconds with an occasional double blink.
pub fn blink_amount(t: f64, seed: u32) -> f32 {
    let mut start = 0.0f64;
    let mut i = 0u32;
    loop {
        let gap = 3.0 + 3.0 * anim::hash01(seed.wrapping_add(i)) as f64;
        if start + gap > t {
            break;
        }
        start += gap;
        i += 1;
        if i > 100_000 {
            break;
        }
    }
    let since = (t - start) as f32;
    let one = |s: f32| {
        if (0.0..0.16).contains(&s) {
            1.0 - ((s / 0.16) * 2.0 - 1.0).abs()
        } else {
            0.0
        }
    };
    let double = anim::hash01(seed.wrapping_add(i).wrapping_mul(7)) > 0.8;
    one(since).max(if double { one(since - 0.25) } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Face; 12] = [
        Face::Neutral,
        Face::Happy,
        Face::Love,
        Face::Star,
        Face::Focus,
        Face::Think,
        Face::Surprised,
        Face::Error,
        Face::Warn,
        Face::Sad,
        Face::Dizzy,
        Face::Sleep,
    ];

    #[test]
    fn bitmaps_are_well_formed() {
        for f in ALL {
            for right in [false, true] {
                let e = eye(f, right);
                assert!(e.iter().all(|r| r.len() == 7), "{f:?} eye width");
                assert!(e.iter().any(|r| r.contains('#')), "{f:?} eye empty");
            }
            let m = mouth(f);
            let w = m[0].len();
            assert!(m.iter().all(|r| r.len() == w), "{f:?} mouth ragged");
        }
    }

    #[test]
    fn error_eyes_are_mirrored() {
        let l = eye(Face::Error, false);
        let r = eye(Face::Error, true);
        for (a, b) in l.iter().zip(r.iter()) {
            let rev: String = a.chars().rev().collect();
            assert_eq!(&rev, b);
        }
    }

    #[test]
    fn blinks_happen_but_rarely() {
        let samples: Vec<f32> = (0..6000).map(|i| blink_amount(i as f64 * 0.01, 3)).collect();
        let closed = samples.iter().filter(|v| **v > 0.5).count();
        assert!(closed > 0, "never blinks");
        assert!(closed < 200, "blinks too much: {closed}");
        assert!(samples.iter().all(|v| (0.0..=1.0).contains(v)));
    }
}
