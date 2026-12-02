//! Calm backdrop: a soft violet wash at the top and a faint watermark of the
//! headphone emblem (triangle in a ring) from Byte's headset.

use crate::theme::{Palette, alpha};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::TAU;

/// Radial gradient blob drawn as a triangle fan (used sparingly and faintly).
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

/// Vertical gradient between two colors.
pub fn vgradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

/// The headphone emblem: a ring with a rounded triangle and its inner stroke.
pub fn emblem(painter: &Painter, center: Pos2, r: f32, stroke: Stroke) {
    painter.circle_stroke(center, r, stroke);
    let tri = r * 0.55;
    let pts: Vec<Pos2> = (0..3)
        .map(|i| {
            let a = -TAU / 4.0 + TAU * i as f32 / 3.0;
            center + vec2(a.cos(), a.sin()) * tri + vec2(0.0, r * 0.08)
        })
        .collect();
    let mut closed = pts.clone();
    closed.push(pts[0]);
    painter.add(Shape::line(closed, stroke));
    // the short inner stroke on the triangle's left side
    let inner = |t: f32| pts[0] + (pts[2] - pts[0]) * t + vec2(r * 0.14, 0.0);
    painter.line_segment([inner(0.35), inner(0.75)], stroke);
}

pub fn paint(painter: &Painter, rect: Rect, p: &Palette) {
    painter.rect_filled(rect, 0.0, p.bg);
    let wash = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + rect.height() * 0.45));
    vgradient(
        painter,
        wash,
        alpha(p.accent, if p.dark { 0.07 } else { 0.06 }),
        alpha(p.accent, 0.0),
    );
    let r = rect.height() * 0.32;
    emblem(
        painter,
        pos2(rect.right() - r * 0.6, rect.bottom() - r * 0.55),
        r,
        Stroke::new(r * 0.04, alpha(p.accent, if p.dark { 0.035 } else { 0.05 })),
    );
}
