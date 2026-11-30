//! Custom widgets: visor toggle, glowing buttons with ripples, chips, cards,
//! LED progress bars, segmented controls and the search box.

use crate::anim;
use crate::icons;
use crate::theme::{self, Palette, alpha, lerp_color};
use egui::{
    Align2, Color32, CornerRadius, Frame, Id, Margin, Pos2, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};

// ---------------------------------------------------------------- toggle

/// Pill switch whose knob is a tiny visor with an LED. `pending` adds a
/// pulsing outline (changed but not applied yet).
pub fn toggle(ui: &mut Ui, on: bool, pending: bool, enabled: bool, p: &Palette, label: &str) -> Response {
    let size = vec2(46.0, 26.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, label));
    if resp.clicked() {
        resp.mark_changed();
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let ctx = ui.ctx();
    let t = ctx.animate_bool_with_time(resp.id, on, 0.22);
    let hover = ctx.animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.12);
    let painter = ui.painter();
    let r = rect.height() / 2.0;
    let off_fill = lerp_color(p.surface2, p.border, 0.5);
    let fill = lerp_color(off_fill, p.accent, t);
    let mut fill = lerp_color(fill, p.accent_hi, hover * 0.25 * t);
    if !enabled {
        fill = alpha(fill, 0.4);
    }
    if t > 0.01 {
        // glow under the track
        for i in 1..=3 {
            painter.rect_filled(
                rect.expand(i as f32 * 2.0),
                r + i as f32 * 2.0,
                alpha(p.accent, 0.06 * t),
            );
        }
    }
    painter.rect(
        rect,
        r,
        fill,
        Stroke::new(1.0, lerp_color(p.border, p.accent_hi, t)),
        StrokeKind::Inside,
    );
    // LED pixels lighting up along the track
    for i in 0..3 {
        let lit = (t * 3.0 - i as f32).clamp(0.0, 1.0);
        let c = pos2(rect.left() + 9.0 + i as f32 * 5.0, rect.center().y);
        painter.rect_filled(
            egui::Rect::from_center_size(c, Vec2::splat(2.6)),
            0.6,
            alpha(p.fur, 0.85 * lit),
        );
    }
    // knob
    let knob_x = egui::lerp((rect.left() + r)..=(rect.right() - r), anim::ease_out_back(t).min(1.08));
    let knob = pos2(knob_x, rect.center().y);
    painter.circle_filled(knob + vec2(0.0, 1.5), r - 3.0, alpha(Color32::BLACK, 0.25));
    painter.circle_filled(
        knob,
        r - 3.0,
        if enabled {
            p.fur
        } else {
            lerp_color(p.fur, p.border, 0.5)
        },
    );
    let visor = egui::Rect::from_center_size(knob, vec2(12.0, 7.0));
    painter.rect_filled(visor, 3.5, p.ink);
    let led = lerp_color(p.text_faint, p.led(), t);
    for dx in [-2.5f32, 2.5] {
        painter.rect_filled(
            egui::Rect::from_center_size(knob + vec2(dx, 0.0), Vec2::splat(2.2)),
            0.5,
            led,
        );
    }
    if pending {
        let pulse = 0.55 + 0.45 * ((ui.input(|i| i.time) * 4.0).sin() as f32);
        painter.rect_stroke(
            rect.expand(3.0),
            r + 3.0,
            Stroke::new(1.6, alpha(p.glow, pulse)),
            StrokeKind::Outside,
        );
        ui.ctx().request_repaint();
    }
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

/// A rounded button with optional icon, hover glow and a click ripple.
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
    let press = if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    let rect = rect.shrink(press);
    let painter = ui.painter();
    let (fill, fg, stroke) = match kind {
        Kind::Primary => (
            lerp_color(p.accent, p.accent_hi, hover * 0.35),
            Color32::WHITE,
            Stroke::NONE,
        ),
        Kind::Danger => (
            lerp_color(p.danger, Color32::WHITE, hover * 0.12),
            Color32::WHITE,
            Stroke::NONE,
        ),
        Kind::Ghost => (
            lerp_color(p.surface2, alpha(p.accent, 0.25), hover),
            p.text,
            Stroke::new(1.0, lerp_color(p.border, p.accent, hover)),
        ),
        Kind::Subtle => (alpha(p.accent, 0.08 + 0.12 * hover), p.accent_hi, Stroke::NONE),
    };
    let fill = if enabled { fill } else { alpha(fill, 0.45) };
    let fg = if enabled { fg } else { alpha(fg, 0.55) };
    let radius = 11.0;
    if matches!(kind, Kind::Primary | Kind::Danger) && enabled {
        let glow = if kind == Kind::Primary { p.accent } else { p.danger };
        for i in 1..=4 {
            let a = (0.05 + 0.06 * hover) * (1.0 - i as f32 / 5.0);
            painter.rect_filled(
                rect.expand(i as f32 * 2.2).translate(vec2(0.0, 2.0)),
                radius + i as f32 * 2.0,
                alpha(glow, a),
            );
        }
    }
    painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
    if matches!(kind, Kind::Primary | Kind::Danger) {
        // glossy top highlight like the visor glass
        let top = egui::Rect::from_min_max(rect.min + vec2(6.0, 3.0), pos2(rect.max.x - 6.0, rect.min.y + 5.0));
        painter.rect_filled(top, 2.0, alpha(Color32::WHITE, 0.16));
    }
    // ripple
    if let Some(r) = ui.ctx().data(|d| d.get_temp::<Ripple>(id.with("ripple"))) {
        let age = (now - r.start) as f32;
        if age < 0.55 {
            let k = anim::ease_out(age / 0.55);
            painter.with_clip_rect(rect).circle_filled(
                r.pos,
                k * rect.width(),
                alpha(Color32::WHITE, 0.25 * (1.0 - k)),
            );
            ui.ctx().request_repaint();
        }
    }
    let mut x = rect.center().x - (galley.size().x + icon_w) / 2.0;
    if let Some(icon) = icon {
        icons::paint(
            ui,
            icon,
            egui::Rect::from_min_size(pos2(x, rect.center().y - 9.0), Vec2::splat(18.0)),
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

/// Small square icon button (theme switch, close...).
pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str, p: &Palette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    let h = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
    ui.painter().rect(
        rect,
        10.0,
        lerp_color(alpha(p.surface2, 0.0), p.surface2, h),
        Stroke::new(1.0, lerp_color(alpha(p.border, 0.0), p.accent, h * 0.8)),
        StrokeKind::Inside,
    );
    icons::paint(
        ui,
        icon,
        egui::Rect::from_center_size(rect.center(), Vec2::splat(18.0)),
        lerp_color(p.text_dim, p.accent_hi, h),
    );
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------- chips & badges

/// Small colored pill. Returns its rect.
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
        11.0,
        alpha(color, 0.13),
        Stroke::new(1.0, alpha(color, 0.35)),
        StrokeKind::Inside,
    );
    let mut x = rect.left() + 8.0;
    if let Some(icon) = icon {
        icons::paint(
            ui,
            icon,
            egui::Rect::from_min_size(pos2(x - 1.0, rect.center().y - 6.5), Vec2::splat(13.0)),
            color,
        );
        x += icon_w;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
    resp
}

/// A small icon with a tooltip (reboot / admin / irreversible markers).
pub fn marker(ui: &mut Ui, icon: &str, color: Color32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, tooltip));
    ui.painter().rect_filled(rect, 7.0, alpha(color, 0.12));
    icons::paint(
        ui,
        icon,
        egui::Rect::from_center_size(rect.center(), Vec2::splat(14.0)),
        color,
    );
    resp.on_hover_text(tooltip)
}

/// Status LED dot with a halo.
pub fn status_led(painter: &egui::Painter, center: Pos2, color: Color32, lit: bool, time: f64) {
    if lit {
        let pulse = 0.6 + 0.4 * ((time * 2.0).sin() as f32 * 0.5 + 0.5);
        painter.circle_filled(center, 7.0, alpha(color, 0.18 * pulse));
        painter.circle_filled(center, 4.0, color);
        painter.circle_filled(center + vec2(-1.2, -1.2), 1.3, alpha(Color32::WHITE, 0.6));
    } else {
        painter.circle_stroke(center, 3.8, Stroke::new(1.4, alpha(color, 0.6)));
    }
}

// ---------------------------------------------------------------- cards

pub struct CardResponse<R> {
    pub inner: R,
    pub response: Response,
    pub hovered: f32,
}

/// Rounded surface with hover lift. When `clickable`, the card itself is a
/// click target *behind* its content (child widgets keep their clicks).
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
    let h = ctx.animate_bool_with_time(id.with("hover"), hovered_now, 0.16);
    let edge = accent.unwrap_or(p.accent);
    let frame = Frame::new()
        .fill(lerp_color(p.surface, p.surface2, h * 0.7))
        .stroke(Stroke::new(1.0, lerp_color(p.border, alpha(edge, 0.7), h)))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(16))
        .shadow(Shadow {
            offset: [0, (3.0 + 5.0 * h) as i8],
            blur: (10.0 + 14.0 * h) as u8,
            spread: 0,
            color: alpha(
                if p.dark { Color32::BLACK } else { p.accent },
                if p.dark { 0.35 } else { 0.06 + 0.06 * h },
            ),
        });
    let mut prepared = frame.begin(ui);
    let inner = add(&mut prepared.content_ui);
    prepared.paint(ui);
    let space = prepared.allocate_space(ui);
    ctx.data_mut(|d| d.insert_temp(id.with("rect"), space.rect));
    if accent.is_some() {
        // colored LED strip on the left edge
        let r = space.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(pos2(r.left(), r.top() + 14.0), pos2(r.left() + 3.0, r.bottom() - 14.0)),
            2.0,
            alpha(edge, 0.55 + 0.45 * h),
        );
    }
    let response = match resp_bg {
        Some(r) => {
            if clickable {
                r.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                r
            }
        }
        None => space,
    };
    CardResponse {
        inner,
        response,
        hovered: h,
    }
}

// ---------------------------------------------------------------- progress

/// Segmented LED progress bar. `indeterminate` runs a moving highlight.
pub fn led_bar(painter: &egui::Painter, rect: Rect, frac: f32, indeterminate: bool, p: &Palette, time: f64) {
    let seg_w = 7.0;
    let gap = 3.0;
    let n = ((rect.width() + gap) / (seg_w + gap)).floor().max(1.0) as usize;
    let lit = (frac.clamp(0.0, 1.0) * n as f32).round() as usize;
    let head = ((time * 18.0) as usize) % (n + 8);
    for i in 0..n {
        let x = rect.left() + i as f32 * (seg_w + gap);
        let r = egui::Rect::from_min_size(pos2(x, rect.top()), vec2(seg_w, rect.height()));
        let on = if indeterminate {
            let d = head as isize - i as isize;
            (0..6).contains(&d)
        } else {
            i < lit
        };
        let t = i as f32 / n as f32;
        let c = lerp_color(p.accent, p.glow, t);
        if on {
            painter.rect_filled(r.expand(2.0), 3.0, alpha(c, 0.18));
            painter.rect_filled(r, 2.0, c);
        } else {
            painter.rect_filled(r, 2.0, alpha(p.text_faint, 0.18));
        }
    }
}

/// Thin rounded progress line (category coverage etc.).
pub fn thin_progress(painter: &egui::Painter, rect: Rect, frac: f32, color: Color32, p: &Palette) {
    painter.rect_filled(rect, rect.height() / 2.0, alpha(p.text_faint, 0.18));
    if frac > 0.0 {
        let w = (rect.width() * frac.clamp(0.0, 1.0)).max(rect.height());
        let fill = egui::Rect::from_min_size(rect.min, vec2(w, rect.height()));
        painter.rect_filled(fill.expand(1.5), rect.height(), alpha(color, 0.2));
        painter.rect_filled(fill, rect.height() / 2.0, color);
    }
}

// ---------------------------------------------------------------- segmented

/// Pill-shaped segmented control with a sliding selection.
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
    painter.rect(rect, 17.0, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let sel_idx = options.iter().position(|(v, _)| v == current).unwrap_or(0);
    let sel_x: f32 = rect.left() + 3.0 + widths[..sel_idx].iter().sum::<f32>();
    let anim_x = ui.ctx().animate_value_with_time(id.with("x"), sel_x, 0.2);
    let anim_w = ui.ctx().animate_value_with_time(id.with("w"), widths[sel_idx], 0.2);
    let sel_rect = egui::Rect::from_min_size(pos2(anim_x, rect.top() + 3.0), vec2(anim_w, rect.height() - 6.0));
    painter.rect_filled(sel_rect.expand(2.0), 16.0, alpha(p.accent, 0.15));
    painter.rect_filled(sel_rect, 14.0, p.accent);
    let mut changed = false;
    let mut x = rect.left() + 3.0;
    for (i, (value, label)) in options.iter().enumerate() {
        let r = egui::Rect::from_min_size(pos2(x, rect.top() + 3.0), vec2(widths[i], rect.height() - 6.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, value == current, label));
        if resp.clicked() && value != current {
            *current = *value;
            changed = true;
        }
        let selected = value == current;
        let color = if selected {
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

/// A checkbox drawn as an LED square.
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
    let b = egui::Rect::from_min_size(
        pos2(rect.left(), rect.top() + (rect.height() - 18.0) / 2.0),
        Vec2::splat(18.0),
    );
    let painter = ui.painter();
    painter.rect(
        b,
        5.0,
        lerp_color(p.surface2, p.accent, t),
        Stroke::new(
            1.2,
            lerp_color(p.border, p.accent_hi, t.max(if resp.hovered() { 0.6 } else { 0.0 })),
        ),
        StrokeKind::Inside,
    );
    if t > 0.05 {
        icons::paint(ui, "check", b.shrink(2.0), alpha(Color32::WHITE, t));
    }
    painter.galley(pos2(rect.left() + 26.0, rect.top()), galley, p.text);
    resp
}

/// Search field with a magnifier icon and LED focus ring.
pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str, width: f32, p: &Palette, focus: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let id = Id::unique("search_box");
    let has_focus = ui.ctx().memory(|m| m.has_focus(id));
    let f = ui.ctx().animate_bool_with_time(id.with("f"), has_focus, 0.15);
    let painter = ui.painter();
    if f > 0.0 {
        painter.rect_filled(rect.expand(3.0), 15.0, alpha(p.accent, 0.12 * f));
    }
    painter.rect(
        rect,
        12.0,
        p.surface2,
        Stroke::new(1.0, lerp_color(p.border, p.accent, f)),
        StrokeKind::Inside,
    );
    icons::paint(
        ui,
        "search",
        egui::Rect::from_min_size(rect.left_center() + vec2(11.0, -9.0), Vec2::splat(18.0)),
        lerp_color(p.text_faint, p.accent_hi, f),
    );
    let edit_rect = egui::Rect::from_min_max(rect.min + vec2(36.0, 4.0), rect.max - vec2(30.0, 4.0));
    let resp = ui.put(
        edit_rect,
        egui::TextEdit::singleline(text)
            .id(id)
            .hint_text(egui::RichText::new(hint).color(p.text_faint))
            .frame(egui::Frame::NONE)
            .font(theme::body(14.0))
            .text_color(p.text)
            .align(egui::Align2::LEFT_CENTER),
    );
    if focus {
        resp.request_focus();
    }
    if !text.is_empty() {
        let x_rect = egui::Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), Vec2::splat(20.0));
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

/// Section heading in the display font with a little LED underline.
pub fn heading(ui: &mut Ui, text: &str, p: &Palette) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::display(17.0), p.text);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(0.0, 8.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.painter().galley(rect.min, galley, p.text);
    for i in 0..4 {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(pos2(rect.left() + i as f32 * 6.0, rect.bottom() - 3.0), vec2(4.0, 3.0)),
            1.0,
            alpha(lerp_color(p.accent, p.glow, i as f32 / 3.0), 0.9 - i as f32 * 0.18),
        );
    }
}

/// Label helper with explicit font/color that wraps.
pub fn text(ui: &mut Ui, s: &str, font: egui::FontId, color: Color32) -> Response {
    ui.add(egui::Label::new(egui::RichText::new(s).font(font).color(color)).wrap())
}
