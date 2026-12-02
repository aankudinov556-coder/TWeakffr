//! Charts: a smooth scrolling area graph and the "headphone" score ring.

use crate::background::emblem;
use crate::theme::{Palette, alpha};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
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
    let mut mesh = Mesh::default();
    let top = alpha(color, 0.20);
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
    clip.add(Shape::line(pts.clone(), Stroke::new(1.6, color)));
    if let Some(last) = pts.last() {
        clip.circle_filled(*last, 2.8, color);
    }
}

/// Faint horizontal guide lines behind charts.
pub fn grid(painter: &Painter, rect: Rect, p: &Palette) {
    for i in 1..4 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.hline(rect.x_range(), y, Stroke::new(1.0, alpha(p.border, 0.6)));
    }
}

/// Score ring styled after Byte's headphone cup: a soft cushion ring, the
/// violet progress arc with round ends and the triangle emblem inside.
pub fn headphone_ring(painter: &Painter, center: Pos2, radius: f32, frac: f32, p: &Palette) {
    let w = radius * 0.2;
    painter.circle_stroke(center, radius, Stroke::new(w, p.surface2));
    painter.circle_stroke(center, radius + w * 0.5, Stroke::new(1.0, p.border));
    painter.circle_stroke(center, radius - w * 0.5, Stroke::new(1.0, p.border));
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.002 {
        let n = (96.0 * frac).ceil().max(2.0) as usize;
        let start = -PI / 2.0;
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = start + TAU * frac * i as f32 / n as f32;
                center + vec2(a.cos(), a.sin()) * radius
            })
            .collect();
        let ends = [pts[0], *pts.last().expect("n >= 2")];
        painter.add(Shape::line(pts, Stroke::new(w * 0.62, p.accent)));
        for e in ends {
            painter.circle_filled(e, w * 0.31, p.accent);
        }
    }
    emblem(
        painter,
        center - vec2(0.0, radius * 0.02),
        radius * 0.62,
        Stroke::new(radius * 0.035, alpha(p.accent, 0.14)),
    );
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
