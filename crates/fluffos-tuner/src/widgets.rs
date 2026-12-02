//! Widgets. Quiet chrome: neutral surfaces, hairlines, one accent.
//! The paw-pad toggle knob is the product's single signature detail.

use crate::anim;
use crate::icons;
use crate::theme::{self, Palette, alpha, lerp_color};
use egui::{
    Align2, Color32, CornerRadius, Frame, Id, Margin, Pos2, Rect, Response, Role, Sense, Shadow, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, pos2, vec2,
};

/// Feedback animation length (hover, press, toggles), seconds.
pub const FAST: f32 = 0.16;

fn animate(ui: &Ui, id: Id, on: bool) -> f32 {
    ui.ctx().animate_bool_with_time_and_easing(id, on, FAST, anim::ease)
}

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

/// Switch with a paw-pad knob; the pads turn violet when on. `pending`
/// marks a change that is toggled but not applied yet.
pub fn toggle(ui: &mut Ui, on: bool, pending: bool, enabled: bool, p: &Palette, label: &str) -> Response {
    let size = vec2(44.0, 24.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, on, label));
    if resp.clicked() {
        resp.mark_changed();
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let t = animate(ui, resp.id, on);
    let hover = animate(ui, resp.id.with("h"), resp.hovered() && enabled);
    let painter = ui.painter();
    let r = rect.height() / 2.0;
    let off = lerp_color(p.surface2, p.text, 0.05 * hover);
    let mut fill = lerp_color(off, p.accent, t);
    if !enabled {
        fill = alpha(fill, 0.4);
    }
    painter.rect(rect, r, fill, Stroke::new(1.0, p.border), StrokeKind::Inside);
    if pending {
        painter.rect_stroke(
            rect.expand(2.0),
            r + 2.0,
            Stroke::new(1.5, p.lilac),
            StrokeKind::Outside,
        );
    }
    let knob_r = r - 3.0;
    let x = egui::lerp((rect.left() + r)..=(rect.right() - r), t);
    let knob = pos2(x, rect.center().y);
    let knob_fill = if enabled {
        p.fur
    } else {
        lerp_color(p.fur, p.surface2, 0.5)
    };
    painter.circle_filled(knob, knob_r, knob_fill);
    let pad = lerp_color(alpha(p.text_faint, 0.6), p.accent, t);
    paw_pads(painter, knob, knob_r, pad);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

// ---------------------------------------------------------------- buttons

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Accent fill — one per screen region.
    Primary,
    /// Raised surface with a hairline.
    Ghost,
    /// Destructive, final step (confirmation dialogs).
    Danger,
    /// Destructive entry point: a ghost button with danger text.
    DangerGhost,
    /// Text button.
    Subtle,
}

/// A 36 px button with an optional 16 px icon.
pub fn button(ui: &mut Ui, text: &str, icon: Option<&str>, kind: Kind, enabled: bool, p: &Palette) -> Response {
    button_a11y(ui, text, text, icon, kind, enabled, p)
}

/// Like [`button`] with a more descriptive accessible label
/// (several "Apply" buttons on one screen).
pub fn button_a11y(
    ui: &mut Ui,
    text: &str,
    a11y: &str,
    icon: Option<&str>,
    kind: Kind,
    enabled: bool,
    p: &Palette,
) -> Response {
    let font = theme::medium(14.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() { 24.0 } else { 0.0 };
    let pad = if kind == Kind::Subtle { 12.0 } else { 16.0 };
    let size = vec2(galley.size().x + icon_w + pad * 2.0, 36.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, a11y));
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let hover = animate(ui, resp.id.with("h"), resp.hovered() && enabled);
    let pressed = resp.is_pointer_button_down_on();
    let painter = ui.painter();
    let (fill, fg, stroke) = match kind {
        Kind::Primary => (
            lerp_color(p.accent, Color32::WHITE, 0.08 * hover),
            Color32::WHITE,
            Stroke::NONE,
        ),
        Kind::Danger => (
            lerp_color(p.danger, Color32::WHITE, 0.08 * hover),
            Color32::WHITE,
            Stroke::NONE,
        ),
        Kind::Ghost => (
            lerp_color(p.surface2, p.text, 0.06 * hover),
            p.text,
            Stroke::new(1.0, p.border),
        ),
        Kind::DangerGhost => (
            lerp_color(p.surface2, p.danger, 0.08 * hover),
            p.danger,
            Stroke::new(1.0, p.border),
        ),
        Kind::Subtle => (alpha(p.surface2, hover), p.accent_hi, Stroke::NONE),
    };
    let fill = if pressed {
        lerp_color(fill, Color32::BLACK, 0.1)
    } else {
        fill
    };
    let (fill, fg) = if enabled {
        (fill, fg)
    } else {
        (alpha(fill, 0.4), alpha(fg, 0.5))
    };
    painter.rect(rect, 8.0, fill, stroke, StrokeKind::Inside);
    if matches!(kind, Kind::Primary | Kind::Danger) && enabled {
        // soft top highlight instead of a glow
        painter.hline(
            rect.x_range().shrink(8.0),
            rect.top() + 1.0,
            Stroke::new(1.0, alpha(Color32::WHITE, 0.12)),
        );
    }
    let mut x = rect.left() + pad;
    if let Some(icon) = icon {
        icons::paint(
            ui,
            icon,
            Rect::from_min_size(pos2(x, rect.center().y - 8.0), Vec2::splat(16.0)),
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

/// 32 px square icon button (theme, language).
pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str, p: &Palette) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, tooltip));
    let h = animate(ui, resp.id, resp.hovered());
    ui.painter().rect_filled(rect, 8.0, alpha(p.surface2, h));
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        lerp_color(p.text_faint, p.text, h),
    );
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------------------------------------------------------------- quiet meta

/// Quiet meta label: a small colored dot (or 12 px icon) and secondary text.
/// The dot carries the meaning, the words stay calm.
pub fn chip(ui: &mut Ui, p: &Palette, text: &str, color: Color32, icon: Option<&str>) -> Response {
    let font = theme::body(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, p.text_dim);
    let lead = if icon.is_some() { 16.0 } else { 12.0 };
    let size = vec2(galley.size().x + lead, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    match icon {
        Some(icon) => icons::paint(
            ui,
            icon,
            Rect::from_min_size(rect.left_center() - vec2(0.0, 6.0), Vec2::splat(12.0)),
            color,
        ),
        None => {
            ui.painter()
                .circle_filled(rect.left_center() + vec2(3.0, 0.0), 3.0, color);
        }
    }
    ui.painter().galley(
        pos2(rect.left() + lead, rect.center().y - galley.size().y / 2.0),
        galley,
        p.text_dim,
    );
    resp
}

/// A muted 16 px icon with a tooltip (reboot / admin / irreversible).
pub fn marker(ui: &mut Ui, icon: &str, color: Color32, tooltip: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Image, true, tooltip));
    icons::paint(
        ui,
        icon,
        Rect::from_center_size(rect.center(), Vec2::splat(16.0)),
        color,
    );
    resp.on_hover_text(tooltip)
}

/// Status dot: filled when applied, a hollow ring otherwise.
pub fn status_dot(painter: &egui::Painter, center: Pos2, color: Color32, filled: bool) {
    if filled {
        painter.circle_filled(center, 4.0, color);
    } else {
        painter.circle_stroke(center, 3.5, Stroke::new(1.5, color));
    }
}

// ---------------------------------------------------------------- surfaces

pub struct CardResponse<R> {
    pub inner: R,
    pub response: Response,
    pub hovered: f32,
}

/// Card: surface + hairline, radius 12, padding 20. When `clickable`, the
/// card itself is a click target *behind* its content. `accent` draws a
/// thin bar on the left edge (pending / dangerous).
pub fn card<R>(
    ui: &mut Ui,
    id: Id,
    p: &Palette,
    clickable: bool,
    accent: Option<Color32>,
    add: impl FnOnce(&mut Ui) -> R,
) -> CardResponse<R> {
    surface(ui, id, p, clickable, accent, Margin::same(20), add)
}

/// Panel for lists: like a card but without inner padding, rows draw their own.
pub fn panel<R>(ui: &mut Ui, id: Id, p: &Palette, add: impl FnOnce(&mut Ui) -> R) -> R {
    surface(ui, id, p, false, None, Margin::same(0), add).inner
}

fn surface<R>(
    ui: &mut Ui,
    id: Id,
    p: &Palette,
    clickable: bool,
    accent: Option<Color32>,
    margin: Margin,
    add: impl FnOnce(&mut Ui) -> R,
) -> CardResponse<R> {
    let ctx = ui.ctx().clone();
    let prev_rect: Option<Rect> = ctx.data(|d| d.get_temp(id.with("rect")));
    let sense = if clickable { Sense::click() } else { Sense::hover() };
    let resp_bg = prev_rect.map(|r| ui.interact(r, id, sense));
    let hovered_now = prev_rect.is_some_and(|r| ui.rect_contains_pointer(r));
    let h = ctx.animate_bool_with_time_and_easing(id.with("hover"), hovered_now && clickable, FAST, anim::ease);
    let frame = Frame::new()
        .fill(lerp_color(p.surface, p.surface2, h * 0.5))
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(margin)
        .shadow(if p.dark {
            Shadow::NONE
        } else {
            Shadow {
                offset: [0, 1],
                blur: 2,
                spread: 0,
                color: alpha(Color32::BLACK, 0.05),
            }
        });
    let mut prepared = frame.begin(ui);
    let inner = add(&mut prepared.content_ui);
    prepared.paint(ui);
    let space = prepared.allocate_space(ui);
    ctx.data_mut(|d| d.insert_temp(id.with("rect"), space.rect));
    if let Some(c) = accent {
        let r = space.rect;
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(r.left(), r.top() + 12.0), pos2(r.left() + 2.0, r.bottom() - 12.0)),
            1.0,
            c,
        );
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

/// Hairline between rows of a panel.
pub fn separator(ui: &mut Ui, p: &Palette) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.center().y, Stroke::new(1.0, p.border));
}

// ---------------------------------------------------------------- progress

/// Progress bar: raised track, accent fill. `indeterminate` slides a
/// segment back and forth.
pub fn progress(painter: &egui::Painter, rect: Rect, frac: f32, indeterminate: bool, p: &Palette, time: f64) {
    let r = rect.height() / 2.0;
    painter.rect_filled(rect, r, p.surface2);
    let fill = if indeterminate {
        let w = rect.width() * 0.3;
        let k = ((time * 0.8).sin() as f32) * 0.5 + 0.5;
        Rect::from_min_size(
            pos2(rect.left() + (rect.width() - w) * k, rect.top()),
            vec2(w, rect.height()),
        )
    } else {
        let f = frac.clamp(0.0, 1.0);
        let w = if f > 0.0 {
            (rect.width() * f).max(rect.height())
        } else {
            0.0
        };
        Rect::from_min_size(rect.min, vec2(w, rect.height()))
    };
    if fill.width() > 0.0 {
        painter.rect_filled(fill, r, p.accent);
    }
}

/// Thin bar for ranked lists; `color` is neutral except for the leading item.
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

// ---------------------------------------------------------------- inputs

/// Segmented control; the selection is a raised surface step.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: Id,
    options: &[(T, String)],
    current: &mut T,
    p: &Palette,
) -> bool {
    let font = theme::medium(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, s)| ui.painter().layout_no_wrap(s.clone(), font.clone(), p.text).size().x + 24.0)
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 8.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 36.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect(rect, 8.0, p.surface2, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let sel_idx = options.iter().position(|(v, _)| v == current).unwrap_or(0);
    let sel_x: f32 = rect.left() + 4.0 + widths[..sel_idx].iter().sum::<f32>();
    let anim_x = ui.ctx().animate_value_with_time(id.with("x"), sel_x, FAST);
    let anim_w = ui.ctx().animate_value_with_time(id.with("w"), widths[sel_idx], FAST);
    let sel = Rect::from_min_size(pos2(anim_x, rect.top() + 4.0), vec2(anim_w, rect.height() - 8.0));
    painter.rect(sel, 4.0, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
    let mut changed = false;
    let mut x = rect.left() + 4.0;
    for (i, (value, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(widths[i], rect.height() - 8.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, value == current, label));
        if resp.clicked() && value != current {
            *current = *value;
            changed = true;
        }
        let color = if value == current || resp.hovered() {
            p.text
        } else {
            p.text_dim
        };
        painter.text(r.center(), Align2::CENTER_CENTER, label, font.clone(), color);
        x += widths[i];
    }
    changed
}

/// Checkbox: 16 px box, accent when checked.
pub fn check(ui: &mut Ui, checked: &mut bool, label: &str, p: &Palette) -> Response {
    let font = theme::body(14.0);
    let galley = ui
        .painter()
        .layout(label.to_owned(), font, p.text, ui.available_width() - 28.0);
    let size = vec2(24.0 + galley.size().x, galley.size().y.max(20.0));
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, *checked, label));
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let t = animate(ui, resp.id, *checked);
    let b = Rect::from_min_size(
        pos2(rect.left(), rect.top() + (rect.height() - 16.0) / 2.0),
        Vec2::splat(16.0),
    );
    let painter = ui.painter();
    let border = if resp.hovered() {
        alpha(p.text, 0.3)
    } else {
        alpha(p.text, 0.18)
    };
    painter.rect(
        b,
        4.0,
        lerp_color(p.surface, p.accent, t),
        Stroke::new(1.0, lerp_color(border, p.accent, t)),
        StrokeKind::Inside,
    );
    if t > 0.05 {
        icons::paint(ui, "check", b.shrink(1.0), alpha(Color32::WHITE, t));
    }
    painter.galley(pos2(rect.left() + 24.0, rect.top()), galley, p.text);
    resp
}

/// Search field.
pub fn search_box(ui: &mut Ui, text: &mut String, hint: &str, width: f32, p: &Palette, focus: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    let id = Id::unique("search_box");
    let has_focus = ui.ctx().memory(|m| m.has_focus(id));
    let f = animate(ui, id.with("f"), has_focus);
    let painter = ui.painter();
    painter.rect(
        rect,
        8.0,
        p.surface,
        Stroke::new(1.0, lerp_color(p.border, p.accent, f)),
        StrokeKind::Inside,
    );
    icons::paint(
        ui,
        "search",
        Rect::from_min_size(rect.left_center() + vec2(12.0, -8.0), Vec2::splat(16.0)),
        p.text_faint,
    );
    let edit_rect = Rect::from_min_max(rect.min + vec2(36.0, 4.0), rect.max - vec2(32.0, 4.0));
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
            x_rect.shrink(2.0),
            if x.hovered() { p.text } else { p.text_faint },
        );
        if x.clicked() {
            text.clear();
        }
    }
    resp
}

/// Section heading: 18 px, weight 500, primary color.
pub fn heading(ui: &mut Ui, text: &str, p: &Palette) {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::medium(18.0), p.text);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(Role::Heading, true, text));
    ui.painter().galley(rect.min, galley, p.text);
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
                for k in [
                    Kind::Primary,
                    Kind::Ghost,
                    Kind::Danger,
                    Kind::DangerGhost,
                    Kind::Subtle,
                ] {
                    button(ui, "x", Some("check"), k, true, &p);
                }
                let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 8.0));
                progress(ui.painter(), r, 0.5, false, &p, 0.0);
                progress(ui.painter(), r, 0.0, true, &p, 1.3);
                heading(ui, "Heading", &p);
                chip(ui, &p, "Safe", p.success, None);
                separator(ui, &p);
            });
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty());
        }
    }
}
