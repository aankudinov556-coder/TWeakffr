//! The backdrop is the plain page color: no washes, glows or watermarks.

use crate::theme::Palette;
use egui::{Painter, Rect};

pub fn paint(painter: &Painter, rect: Rect, p: &Palette) {
    painter.rect_filled(rect, 0.0, p.bg);
}
