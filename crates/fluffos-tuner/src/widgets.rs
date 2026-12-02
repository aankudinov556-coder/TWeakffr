//! Widgets of the black-purple design: matte surfaces, no glows.
//! Motifs from Byte: a paw-pad toggle knob, strap-like progress bars with
//! stitching, rounded "visor" pills.

use crate::anim;
use crate::icons;
use crate::theme::{self, Palette, alpha, lerp_color};
use egui::{
    Align2, Color32, CornerRadius, Frame, Id, Margin, Pos2, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};

// ---------------------------------------------------------------- toggle

/// Paw pads (main pad + three toes) centered at `c`, `s` = knob radius.
fn paw_pads(painter: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    painter.add(egui::Shape::ellipse_filled(
        c + vec2(0.0, s * 0.22),
        vec2(s * 0.36, s * 0.28),
        color,
    ));
    for (dx, dy) in [(-0.38, -0.22), (0.0, -0.42), (0.38, -0.22)] {
        painter.circle_filled(c + vec2(dx * s, dy * s), s * 0.15, color);
    }
}

/// Switch with a paw-pad knob: the pads turn violet when on. `pending`
/// marks a change that was toggled but not applied yet.
pub fn toggle(ui: &mut Ui, on: bool, pending: bool, enabled: bool, p: &Palette, label: &str) -> Response {
    let size = vec2(48.0, 26.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, label));
    if resp.clicked() {
        resp.mark_changed();
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let ctx = ui.ctx();
    let t = ctx.animate_bool_with_time(resp.id, on, 0.2);
    let hover = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.12);
    let painter = ui.painter();
    let r = rect.height() / 2.0;
    let mut fill = lerp_color(p.surface2, p.accent, t);
    if hover > 0.0 {
        fill = lerp_color(fill, if t > 0.5 { p.accent_hi } else { p.border }, hover * 0.3);
    }
    if !enabled {
        fill = alpha(fill, 0.45);
    }
    let border = lerp_color(p.border, p.accent, t);
    painter.rect(rect, r, fill, Stroke::new(1.0, border), StrokeKind::Inside);
    if pending {
        painter.rect_stroke(
            rect.expand(3.0),
            r + 3.0,
            Stroke::new(1.5, alpha(p.lilac, 0.85)),
            StrokeKind::Outside,
        );
    }
    let knob_r = r - 3.0;
    let x = egui::lerp((rect.left() + r)..=(rect.right() - r), anim::ease_out_back(t).min(1.06));
    let knob = pos2(x, rect.center().y);
    painter.circle_filled(knob + vec2(0.0, 1.0), knob_r, alpha(Color32::BLACK, 0.18));
    painter.circle_filled(
        knob,
        knob_r,
        if enabled {
            p.fur
        } else {
            lerp_color(p.fur, p.border, 0.5)
        },
    );
    let pad = lerp_color(alpha(p.text_faint, 0.55), p.accent, t);
    paw_pads(painter, knob, knob_r, pad);
    resp
}

// ---------------------------------------------------------------- buttons

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Ghost,
    Danger,
    Subtle,
}

#[derive(Clone, Copy)]
struct Ripple {
    pos: Pos2,
    start: f64,
}

/// Rounded button with optional icon and a soft click ripple.
pub fn button(ui: &mut Ui, text: &str, icon: Option<&str>, kind: Kind, enabled: bool, p: &Palette) -> Response {
    let font = theme::bold(14.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() { 22.0 } else { 0.0 };
    let size = vec2(galley.size().x + icon_w + 30.0, 36.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    let id = resp.id;
    let now = ui.input(|i| i.time);
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        ui.ctx()
            .data_mut(|d| d.insert_temp(id.with("ripple"), Ripple { pos, start: now }));
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("h"), resp.hovered() && enabled, 0.14);
    let pressed = resp.is_pointer_button_down_on();
    let painter = ui.painter();
    let (mut fill, fg, stroke) = match kind {
        Kind::Primary => (
            lerp_color(p.accent, p.accent_hi, hover * 0.3),
            Color32::WHITE,
            Stroke::NONE,
        ),
        Kind::Danger => (lerp_color(p.danger, p.text, hover * 0.1), Color32::WHITE, Stroke::NONE),
        Kind::Ghost => (
            lerp_color(p.surface2, alpha(p.accent, 0.18), hover),
            p.text,
            Stroke::new(1.0, lerp_color(p.border, p.accent, hover)),
        ),
        Kind::Subtle => (alpha(p.accent, 0.10 + 0.10 * hover), p.accent_hi, Stroke::NONE),
    };
    if pressed {
        fill = lerp_color(fill, Color32::BLACK, 0.12);
    }
    let fill = if enabled { fill } else { alpha(fill, 0.4) };
    let fg = if enabled { fg } else { alpha(fg, 0.5) };
    let radius = 10.0;
    painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
    if matches!(kind, Kind::Primary | Kind::Danger) && enabled {
        painter.hline(
            rect.x_range().shrink(radius),
            rect.top() + 1.0,
            Stroke::new(1.0, alpha(Color32::WHITE, 0.14)),
        );
    }
    if let Some(r) = ui.ctx().data(|d| d.get_temp::<Ripple>(id.with("ripple"))) {
        let age = (now - r.start) as f32;
        if age < 0.5 {
            let k = anim::ease_out(age / 0.5);
            painter.with_clip_rect(rect).circle_filled(
                r.pos,
                k * rect.width(),
                alpha(Color32::WHITE, 0.14 * (1.0 - k)),
            );
            ui.ctx().request_repaint();
        }
    }
    let mut x = rect.center().x - (galley.size().x + icon_w) / 2.0;
    if let Some(icon) = icon {
        icons::paint(
            ui,
            icon,
            Rect::from_min_size(pos2(x, rect.center().y - 9.0), Vec2::splat(18.0)),
            fg,
        );
        x += icon_w;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, fg);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Small square icon button (theme switch, language...).
pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str, p: &Palette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    ui.painter().rect(
        rect,
        10.0,
        alpha(p.surface2, h),
        Stroke::new(1.0, alpha(p.border, h)),
        StrokeKind::Inside,
    );
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
        lerp_color(p.text_dim, p.accent_hi, h),
    );
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------- chips & markers

/// Small tinted pill.
pub fn chip(ui: &mut Ui, text: &str, color: Color32, icon: Option<&str>) -> Response {
    let font = theme::bold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let icon_w = if icon.is_some() { 15.0 } else { 0.0 };
    let size = vec2(galley.size().x + 16.0 + icon_w, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    let painter = ui.painter();
    painter.rect(
        rect,
        7.0,
        alpha(color, 0.12),
        Stroke::new(1.0, alpha(color, 0.28)),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + 8.0;
    if let Some(icon) = icon {
        icons::paint(
            ui,
            icon,
            Rect::from_min_size(pos2(x - 1.0, rect.center().y - 6.5), Vec2::splat(13.0)),
            color,
        );
        x += icon_w;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
    resp
}

/// Small icon with a tooltip (reboot / admin / irreversible markers).
pub fn marker(ui: &mut Ui, icon: &str, color: Color32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, tooltip));
    ui.painter().rect_filled(rect, 6.0, alpha(color, 0.10));
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(14.0)),
        color,
    );
    resp.on_hover_text(tooltip)
}

/// Status dot: filled violet when applied, a hollow ring otherwise.
pub fn status_dot(painter: &egui::Painter, center: Pos2, color: Color32, filled: bool) {
    if filled {
        painter.circle_filled(center, 4.5, color);
    } else {
        painter.circle_stroke(center, 4.0, Stroke::new(1.5, alpha(color, 0.7)));
    }
}

// ---------------------------------------------------------------- cards

pub struct CardResponse<R> {
    pub inner: R,
    pub response: Response,
    pub hovered: f32,
}

/// Matte rounded surface. When `clickable`, the card itself is a click
/// target *behind* its content (child widgets keep their clicks).
/// `accent` paints a strap on the left edge.
pub fn card<R>(
    ui: &mut Ui,
    id: Id,
    p: &Palette,
    clickable: bool,
    accent: Option<Color32>,
    add: impl FnOnce(&mut Ui) -> R,
) -> CardResponse<R> {
    let ctx = ui.ctx().clone();
    let prev_rect: Option<Rect> = ctx.data(|d| d.get_temp(id.with("rect")));
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let resp_bg = prev_rect.map(|r| ui.interact(r, id, sense));
    let hovered_now = prev_rect.is_some_and(|r| ui.rect_contains_pointer(r));
    let h = ctx.animate_bool_with_time(id.with("hover"), hovered_now && clickable, 0.15);
    let frame = Frame::new()
        .fill(lerp_color(p.surface, p.surface2, h * 0.6))
        .stroke(Stroke::new(1.0, lerp_color(p.border, alpha(p.accent, 0.55), h)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 10,
            spread: 0,
            color: alpha(Color32::BLACK, if p.dark { 0.28 } else { 0.05 }),
        });
    let mut prepared = frame.begin(ui);
    let inner = add(&mut prepared.content_ui);
    prepared.paint(ui);
    let space = prepared.allocate_space(ui);
    ctx.data_mut(|d| d.insert_temp(id.with("rect"), space.rect));
    if let Some(c) = accent {
        let r = space.rect;
        let strap = Rect::from_min_max(
            pos2(r.left() + 1.0, r.top() + 12.0),
            pos2(r.left() + 4.0, r.bottom() - 12.0),
        );
        ui.painter().rect_filled(strap, 2.0, c);
    }
    let response = match resp_bg {
        Some(r) if clickable => r.on_hover_cursor(egui::CursorIcon::PointingHand),
        Some(r) => r,
        None => space,
    };
    CardResponse {
        inner,
        response,
        hovered: h,
    }
}

// ---------------------------------------------------------------- progress

/// Strap-like progress bar: a dark rounded track, a violet fill with light
/// stitching. `indeterminate` slides a segment back and forth.
pub fn strap_bar(painter: &egui::Painter, rect: Rect, frac: f32, indeterminate: bool, p: &Palette, time: f64) {
    let r = rect.height() / 2.0;
    painter.rect(rect, r, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let inner = rect.shrink(2.0);
    let fill = if indeterminate {
        let w = inner.width() * 0.3;
        let k = anim::ease_in_out(((time * 0.7).sin() as f32) * 0.5 + 0.5);
        Rect::from_min_size(
            pos2(inner.left() + (inner.width() - w) * k, inner.top()),
            vec2(w, inner.height()),
        )
    } else {
        let w = (inner.width() * frac.clamp(0.0, 1.0)).max(if frac > 0.0 { inner.height() } else { 0.0 });
        Rect::from_min_size(inner.min, vec2(w, inner.height()))
    };
    if fill.width() <= 0.0 {
        return;
    }
    painter.rect_filled(fill, inner.height() / 2.0, p.accent);
    // stitching
    if inner.height() >= 6.0 {
        let y = fill.center().y;
        let mut x = fill.left() + 6.0;
        let stitch = Stroke::new(1.0, alpha(Color32::WHITE, 0.22));
        while x + 4.0 < fill.right() - 4.0 {
            painter.line_segment([pos2(x, y), pos2(x + 4.0, y)], stitch);
            x += 9.0;
        }
    }
}

/// Thin rounded progress line (category coverage etc.).
pub fn thin_progress(painter: &egui::Painter, rect: Rect, frac: f32, color: Color32, p: &Palette) {
    painter.rect_filled(rect, rect.height() / 2.0, p.surface2);
    if frac > 0.0 {
        let w = (rect.width() * frac.clamp(0.0, 1.0)).max(rect.height());
        painter.rect_filled(
            Rect::from_min_size(rect.min, vec2(w, rect.height())),
            rect.height() / 2.0,
            color,
        );
    }
}

// ---------------------------------------------------------------- segmented

/// Segmented control with a sliding selection pill.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: Id,
    options: &[(T, String)],
    current: &mut T,
    p: &Palette,
) -> bool {
    let font = theme::bold(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, s)| ui.painter().layout_no_wrap(s.clone(), font.clone(), p.text).size().x + 26.0)
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 34.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect(rect, 11.0, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let sel_idx = options.iter().position(|(v, _)| v == current).unwrap_or(0);
    let sel_x: f32 = rect.left() + 3.0 + widths[..sel_idx].iter().sum::<f32>();
    let anim_x = ui.ctx().animate_value_with_time(id.with("x"), sel_x, 0.2);
    let anim_w = ui.ctx().animate_value_with_time(id.with("w"), widths[sel_idx], 0.2);
    let sel = Rect::from_min_size(pos2(anim_x, rect.top() + 3.0), vec2(anim_w, rect.height() - 6.0));
    painter.rect_filled(sel, 8.0, p.accent);
    let mut changed = false;
    let mut x = rect.left() + 3.0;
    for (i, (value, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(widths[i], rect.height() - 6.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, value == current, label));
        if resp.clicked() && value != current {
            *current = *value;
            changed = true;
        }
        let color = if value == current {
            Color32::WHITE
        } else if resp.hovered() {
            p.text
        } else {
            p.text_dim
        };
        painter.text(r.center(), Align2::CENTER_CENTER, label, font.clone(), color);
        x += widths[i];
    }
    changed
}

// ---------------------------------------------------------------- misc

/// Checkbox with a rounded violet box.
pub fn check(ui: &mut Ui, checked: &mut bool, label: &str, p: &Palette) -> Response {
    let font = theme::body(14.0);
    let galley = ui
        .painter()
        .layout(label.to_owned(), font, p.text, ui.available_width() - 34.0);
    let size = vec2(26.0 + galley.size().x, galley.size().y.max(20.0));
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *checked, label));
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *checked, 0.15);
    let b = Rect::from_min_size(
        pos2(rect.left(), rect.top() + (rect.height() - 18.0) / 2.0),
        Vec2::splat(18.0),
    );
    let painter = ui.painter();
    let border = lerp_color(p.border, p.accent, t.max(if resp.hovered() { 0.6 } else { 0.0 }));
    painter.rect(
        b,
        5.0,
        lerp_color(p.surface2, p.accent, t),
        Stroke::new(1.2, border),
        StrokeKind::Inside,
    );
    if t > 0.05 {
        icons::paint(ui, "check", b.shrink(2.0), alpha(Color32::WHITE, t));
    }
    painter.galley(pos2(rect.left() + 26.0, rect.top()), galley, p.text);
    resp
}

/// Search field with a magnifier icon.
pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str, width: f32, p: &Palette, focus: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let id = Id::unique("search_box");
    let has_focus = ui.ctx().memory(|m| m.has_focus(id));
    let f = ui.ctx().animate_bool_with_time(id.with("f"), has_focus, 0.15);
    let painter = ui.painter();
    painter.rect(
        rect,
        10.0,
        p.surface,
        Stroke::new(1.0, lerp_color(p.border, p.accent, f)),
        StrokeKind::Inside,
    );
    icons::paint(
        ui,
        "search",
        Rect::from_min_size(rect.left_center() + vec2(11.0, -9.0), Vec2::splat(18.0)),
        lerp_color(p.text_faint, p.accent_hi, f),
    );
    let edit_rect = Rect::from_min_max(rect.min + vec2(36.0, 4.0), rect.max - vec2(30.0, 4.0));
    let resp = ui.put(
        edit_rect,
        egui::TextEdit::singleline(text)
            .id(id)
            .hint_text(egui::RichText::new(hint).color(p.text_faint))
            .frame(Frame::NONE)
            .font(theme::body(14.0))
            .text_color(p.text)
            .align(Align2::LEFT_CENTER),
    );
    if focus {
        resp.request_focus();
    }
    if !text.is_empty() {
        let x_rect = Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), Vec2::splat(20.0));
        let x = ui.interact(x_rect, id.with("clear"), Sense::click());
        x.widget_info(|| WidgetInfo::labeled(Role::Button, true, "clear search"));
        icons::paint(
            ui,
            "close",
            x_rect.shrink(3.0),
            if x.hovered() { p.text } else { p.text_faint },
        );
        if x.clicked() {
            text.clear();
        }
    }
    resp
}

/// Section heading with a short strap underline and a stud.
pub fn heading(ui: &mut Ui, text: &str, p: &Palette) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::display(17.0), p.text);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(0.0, 8.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.painter().galley(rect.min, galley, p.text);
    let y = rect.bottom() - 2.0;
    ui.painter().rect_filled(
        Rect::from_min_size(pos2(rect.left(), y - 1.5), vec2(18.0, 3.0)),
        1.5,
        p.accent,
    );
    ui.painter()
        .circle_filled(pos2(rect.left() + 24.0, y), 1.6, alpha(p.lilac, 0.8));
}

/// Wrapping label with explicit font/color.
pub fn text(ui: &mut Ui, s: &str, font: egui::FontId, color: Color32) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(s).font(font).color(color)).wrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widgets_draw_in_both_themes() {
        for p in [Palette::DARK, Palette::LIGHT] {
            let ctx = egui::Context::default();
            ctx.set_fonts(theme::fonts());
            let mut out = ctx.run_ui(Default::default(), |ui| {
                toggle(ui, true, true, true, &p, "a");
                toggle(ui, false, false, false, &p, "b");
                for k in [Kind::Primary, Kind::Ghost, Kind::Danger, Kind::Subtle] {
                    button(ui, "x", Some("check"), k, true, &p);
                }
                let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 10.0));
                strap_bar(ui.painter(), r, 0.5, false, &p, 0.0);
                strap_bar(ui.painter(), r, 0.0, true, &p, 1.3);
                heading(ui, "Heading", &p);
            });
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty());
        }
    }
}
