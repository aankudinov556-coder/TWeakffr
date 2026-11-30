//! Live charts: smooth scrolling area graph with gradient fill, and the
//! LED-segmented score ring.

use crate::theme::{Palette, alpha, lerp_color};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2};
use std::f32::consts::{PI, TAU};

/// Area chart of `values` (0..=1). `scroll` (0..1) shifts the graph left by
/// a fraction of one sample so new data slides in smoothly.
pub fn area(painter: &Painter, rect: Rect, values: &[f32], capacity: usize, scroll: f32, color: Color32) {
    if values.len() < 2 || capacity < 2 {
        return;
    }
    let step = rect.width() / (capacity - 2) as f32;
    let offset = (capacity - values.len()) as f32;
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + (i as f32 + offset - scroll) * step;
            let y = rect.bottom() - v.clamp(0.0, 1.0) * rect.height();
            pos2(x, y)
        })
        .collect();
    let clip = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
    // gradient fill: one quad per segment, opaque at the line → clear at the bottom
    let mut mesh = Mesh::default();
    let top = alpha(color, 0.32);
    let bottom = alpha(color, 0.0);
    for w in pts.windows(2) {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(w[0], top);
        mesh.colored_vertex(w[1], top);
        mesh.colored_vertex(pos2(w[1].x, rect.bottom()), bottom);
        mesh.colored_vertex(pos2(w[0].x, rect.bottom()), bottom);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    clip.add(Shape::mesh(mesh));
    clip.add(Shape::line(pts.clone(), Stroke::new(4.0, alpha(color, 0.18))));
    clip.add(Shape::line(pts.clone(), Stroke::new(1.8, color)));
    if let Some(last) = pts.last() {
        clip.circle_filled(*last, 5.0, alpha(color, 0.25));
        clip.circle_filled(*last, 2.6, color);
    }
}

/// Dotted baseline grid behind charts.
pub fn grid(painter: &Painter, rect: Rect, p: &Palette) {
    for i in 1..4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        let mut x = rect.left();
        while x < rect.right() {
            painter.rect_filled(
                Rect::from_center_size(pos2(x, y), egui::vec2(1.6, 1.6)),
                0.0,
                alpha(p.text_faint, 0.35),
            );
            x += 8.0;
        }
    }
}

/// Ring made of LED segments; `frac` of them are lit with an accent→glow
/// gradient. A bright "head" segment pulses at the end of the lit arc.
pub fn led_ring(painter: &Painter, center: Pos2, radius: f32, frac: f32, p: &Palette, time: f64) {
    let segments = 48;
    let lit = (frac.clamp(0.0, 1.0) * segments as f32).round() as usize;
    let start = -PI / 2.0;
    let gap = 0.035;
    for i in 0..segments {
        let a0 = start + TAU * i as f32 / segments as f32 + gap;
        let a1 = start + TAU * (i + 1) as f32 / segments as f32 - gap;
        let on = i < lit;
        let c = if on {
            lerp_color(p.accent, p.glow, i as f32 / segments.max(1) as f32)
        } else {
            alpha(p.text_faint, 0.22)
        };
        let width = if on { 9.0 } else { 7.0 };
        let pts: Vec<Pos2> = (0..=4)
            .map(|k| {
                let a = a0 + (a1 - a0) * k as f32 / 4.0;
                center + egui::vec2(a.cos(), a.sin()) * radius
            })
            .collect();
        if on {
            painter.add(Shape::line(pts.clone(), Stroke::new(width + 6.0, alpha(c, 0.12))));
        }
        painter.add(Shape::line(pts, Stroke::new(width, c)));
        if on && i + 1 == lit {
            let a = (a0 + a1) / 2.0;
            let pulse = 0.5 + 0.5 * (time * 3.0).sin() as f32;
            painter.circle_filled(
                center + egui::vec2(a.cos(), a.sin()) * radius,
                6.0 + 2.0 * pulse,
                alpha(p.glow, 0.25),
            );
        }
    }
}

/// Formats bytes per second.
pub fn rate(bytes_per_sec: f64) -> String {
    let kb = bytes_per_sec / 1024.0;
    if kb < 1000.0 {
        format!("{kb:.0} KB/s")
    } else {
        format!("{:.1} MB/s", kb / 1024.0)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn rate_formatting() {
        assert_eq!(super::rate(0.0), "0 KB/s");
        assert_eq!(super::rate(512.0 * 1024.0), "512 KB/s");
        assert_eq!(super::rate(3.5 * 1024.0 * 1024.0), "3.5 MB/s");
    }
}
