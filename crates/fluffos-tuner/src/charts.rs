//! Charts: one smooth scrolling area graph with a quiet grid.

use crate::theme::{Palette, alpha};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2};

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
    let top = alpha(color, 0.16);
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
    clip.add(Shape::line(pts.clone(), Stroke::new(1.5, color)));
    if let Some(last) = pts.last() {
        clip.circle_filled(*last, 3.0, color);
    }
}

/// Hairline guides at 0, 50 and 100% behind the chart.
pub fn grid(painter: &Painter, rect: Rect, p: &Palette) {
    for k in [0.0, 0.5, 1.0] {
        let y = (rect.top() + rect.height() * k).round() + 0.5;
        painter.hline(rect.x_range(), y, Stroke::new(1.0, p.border));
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
