//! Notifications in the bottom-right corner: a plain surface with one
//! status icon, the message and an optional action. They fade in rising
//! 8px with the app's single easing curve and fade out the same way.

use crate::anim;
use crate::icons;
use crate::theme::{self, Palette};
use egui::{Align2, Id, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
    Warn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastAction {
    RestartExplorer,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub kind: ToastKind,
    pub created: f64,
    pub action: Option<(String, ToastAction)>,
}

#[derive(Default)]
pub struct Toasts {
    pub items: Vec<Toast>,
    next: u64,
}

pub const LIFETIME: f64 = 5.0;
const ENTER: f32 = 0.24;
const LEAVE: f32 = 0.2;

impl Toasts {
    pub fn push(&mut self, kind: ToastKind, text: impl Into<String>, now: f64) -> u64 {
        self.next += 1;
        self.items.push(Toast {
            id: self.next,
            text: text.into(),
            kind,
            created: now,
            action: None,
        });
        while self.items.len() > 4 {
            self.items.remove(0);
        }
        self.next
    }

    pub fn push_action(&mut self, kind: ToastKind, text: impl Into<String>, action: (String, ToastAction), now: f64) {
        let id = self.push(kind, text, now);
        if let Some(t) = self.items.iter_mut().find(|t| t.id == id) {
            t.action = Some(action);
        }
    }

    /// Paints toasts stacked upwards from `anchor` (bottom-right point).
    /// Returns an action the user clicked.
    pub fn show(&mut self, ctx: &egui::Context, anchor: egui::Pos2, p: &Palette, now: f64) -> Option<ToastAction> {
        let lifetime = |t: &Toast| if t.action.is_some() { LIFETIME * 2.0 } else { LIFETIME };
        self.items.retain(|t| now - t.created < lifetime(t) + LEAVE as f64);
        let mut clicked = None;
        let mut y = anchor.y;
        let mut dismissed = None;
        for t in self.items.iter().rev() {
            let age = (now - t.created) as f32;
            let life = lifetime(t) as f32;
            // the app's one entrance: fade in while rising 8px, same curve out
            let enter = anim::ease((age / ENTER).min(1.0));
            let leave = anim::ease(((age - life) / LEAVE).clamp(0.0, 1.0));
            let opacity = enter * (1.0 - leave);
            let mark = match t.kind {
                ToastKind::Success => Some(("check", p.success)),
                ToastKind::Error => Some(("alert", p.danger)),
                ToastKind::Warn => Some(("alert", p.warning)),
                ToastKind::Info => None,
            };
            let width = 320.0;
            let text_x = if mark.is_some() { 44.0 } else { 16.0 };
            let galley = ctx.fonts_mut(|f| f.layout(t.text.clone(), theme::body(14.0), p.text, width - text_x - 16.0));
            let h = (galley.size().y + 24.0).max(44.0) + if t.action.is_some() { 40.0 } else { 0.0 };
            let rise = (1.0 - enter) * 8.0;
            let rect = Rect::from_min_size(pos2(anchor.x - width, y - h + rise), vec2(width, h));
            y -= h + 8.0;
            let area = egui::Area::new(Id::unique(("toast", t.id)))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.min)
                .interactable(true);
            area.show(ctx, |ui| {
                ui.set_opacity(opacity);
                let (r, resp) = ui.allocate_exact_size(rect.size(), Sense::click());
                let painter = ui.painter();
                // one soft drop shadow, no colored border
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: p.shadow,
                    }
                    .as_shape(r, 12.0),
                );
                painter.rect(r, 12.0, p.surface, Stroke::new(1.0, p.border), StrokeKind::Inside);
                if let Some((icon, color)) = mark {
                    icons::paint(
                        ui,
                        icon,
                        Rect::from_min_size(r.min + vec2(16.0, 14.0), Vec2::splat(16.0)),
                        color,
                    );
                }
                ui.painter().galley(r.min + vec2(text_x, 12.0), galley.clone(), p.text);
                if let Some((label, action)) = &t.action {
                    let br = Rect::from_min_size(pos2(r.left() + text_x - 8.0, r.bottom() - 40.0), vec2(176.0, 28.0));
                    let b = ui.interact(br, Id::unique(("toast_action", t.id)), Sense::click());
                    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    if b.hovered() {
                        ui.painter().rect_filled(br, 6.0, p.surface2);
                    }
                    ui.painter().text(
                        br.left_center() + vec2(8.0, 0.0),
                        Align2::LEFT_CENTER,
                        label,
                        theme::medium(13.0),
                        p.accent_hi,
                    );
                    if b.clicked() {
                        clicked = Some(*action);
                        dismissed = Some(t.id);
                    }
                } else if resp.clicked() {
                    dismissed = Some(t.id);
                }
            });
        }
        if let Some(id) = dismissed {
            self.items.retain(|t| t.id != id);
        }
        if !self.items.is_empty() {
            ctx.request_repaint();
        }
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_at_most_four() {
        let mut t = Toasts::default();
        for i in 0..10 {
            t.push(ToastKind::Info, format!("{i}"), 0.0);
        }
        assert_eq!(t.items.len(), 4);
        assert_eq!(t.items.last().unwrap().text, "9");
    }

    #[test]
    fn expire_after_lifetime() {
        let mut t = Toasts::default();
        t.push(ToastKind::Info, "x", 0.0);
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| {
            t.show(ui.ctx(), pos2(800.0, 600.0), &Palette::DARK, 1.0);
        });
        out.textures_delta.clear();
        assert_eq!(t.items.len(), 1);
        let mut out = ctx.run_ui(Default::default(), |ui| {
            t.show(ui.ctx(), pos2(800.0, 600.0), &Palette::DARK, LIFETIME + 1.0);
        });
        out.textures_delta.clear();
        assert!(t.items.is_empty());
    }
}
