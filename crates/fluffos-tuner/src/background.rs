//! Animated backdrop: a faint LED dot-matrix, two drifting "visor light"
//! glows and slowly rising sparkles / paw prints.

use crate::anim::hash01;
use crate::theme::{Palette, alpha};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, pos2, vec2};
use std::f32::consts::TAU;

/// Radial gradient blob drawn as a triangle fan.
pub fn glow(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    let n = 48;
    for i in 0..=n {
        let a = TAU * i as f32 / n as f32;
        mesh.colored_vertex(center + vec2(a.cos(), a.sin()) * radius, alpha(color, 0.0));
    }
    for i in 1..=n as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn paint(painter: &Painter, rect: Rect, p: &Palette, time: f64, animate: bool) {
    painter.rect_filled(rect, 0.0, p.bg);
    let t = if animate { time as f32 } else { 0.0 };

    // visor lights
    let a = vec2(
        rect.width() * (0.72 + 0.08 * (t * 0.11).sin()),
        rect.height() * (0.18 + 0.06 * (t * 0.07).cos()),
    );
    glow(
        painter,
        rect.min + a,
        rect.width() * 0.45,
        alpha(p.accent, if p.dark { 0.12 } else { 0.10 }),
    );
    let b = vec2(
        rect.width() * (0.25 + 0.06 * (t * 0.09).cos()),
        rect.height() * (0.92 + 0.04 * (t * 0.13).sin()),
    );
    glow(
        painter,
        rect.min + b,
        rect.width() * 0.35,
        alpha(p.glow, if p.dark { 0.07 } else { 0.06 }),
    );

    // dot matrix
    let step = 24.0;
    let dot = alpha(p.text_faint, if p.dark { 0.10 } else { 0.16 });
    let mut y = rect.top() + step / 2.0;
    while y < rect.bottom() {
        let mut x = rect.left() + step / 2.0;
        while x < rect.right() {
            painter.rect_filled(Rect::from_center_size(pos2(x, y), vec2(1.5, 1.5)), 0.0, dot);
            x += step;
        }
        y += step;
    }

    // rising sparkles
    let n = 16;
    for i in 0..n {
        let seed = i as u32 * 13 + 1;
        let speed = 0.012 + 0.02 * hash01(seed);
        let phase = (hash01(seed + 1) + t * speed).fract();
        let x = rect.left() + rect.width() * hash01(seed + 2) + (t * 0.3 + i as f32).sin() * 12.0;
        let y = rect.bottom() - phase * (rect.height() + 40.0) + 20.0;
        let fade = (phase * 6.0).min(1.0) * ((1.0 - phase) * 4.0).min(1.0);
        let size = 2.0 + 3.0 * hash01(seed + 3);
        let c = alpha(if i % 3 == 0 { p.glow } else { p.accent_hi }, 0.35 * fade);
        if i % 4 == 0 {
            // tiny 4-point sparkle
            painter.line_segment([pos2(x - size, y), pos2(x + size, y)], egui::Stroke::new(1.2, c));
            painter.line_segment([pos2(x, y - size), pos2(x, y + size)], egui::Stroke::new(1.2, c));
        } else {
            painter.rect_filled(Rect::from_center_size(pos2(x, y), vec2(size * 0.7, size * 0.7)), 0.6, c);
        }
    }
}
