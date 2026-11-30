//! Notifications rendered as Byte's speech bubbles in the bottom-right
//! corner. They slide in with a spring and shrink a timer bar.

use crate::anim;
use crate::icons;
use crate::theme::{self, Palette, alpha, lerp_color};
use egui::{Align2, Color32, Id, Rect, Sense, Stroke, StrokeKind, pos2, vec2};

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
        self.items.retain(|t| now - t.created < lifetime(t) + 0.4);
        let mut clicked = None;
        let mut y = anchor.y;
        let mut dismissed = None;
        for t in self.items.iter().rev() {
            let age = (now - t.created) as f32;
            let life = lifetime(t) as f32;
            let enter = anim::ease_out_back((age / 0.35).min(1.0));
            let leave = ((age - life) / 0.4).clamp(0.0, 1.0);
            let opacity = (1.0 - leave) * (age / 0.15).min(1.0);
            let color = match t.kind {
                ToastKind::Success => p.success,
                ToastKind::Error => p.danger,
                ToastKind::Warn => p.warning,
                ToastKind::Info => p.accent_hi,
            };
            let icon = match t.kind {
                ToastKind::Success => "check",
                ToastKind::Error => "alert",
                ToastKind::Warn => "danger",
                ToastKind::Info => "sparkle",
            };
            let width = 320.0;
            let galley = ctx.fonts_mut(|f| f.layout(t.text.clone(), theme::body(13.5), p.text, width - 60.0));
            let h = galley.size().y + 28.0 + if t.action.is_some() { 34.0 } else { 0.0 };
            let x = anchor.x - width + (1.0 - enter) * 60.0 + leave * 40.0;
            let rect = Rect::from_min_size(pos2(x, y - h), vec2(width, h));
            y -= h + 10.0;
            let area = egui::Area::new(Id::unique(("toast", t.id)))
                .order(egui::Order::Foreground)
                .fixed_pos(rect.min)
                .interactable(true);
            area.show(ctx, |ui| {
                ui.set_opacity(opacity);
                let (r, resp) = ui.allocate_exact_size(rect.size(), Sense::click());
                let painter = ui.painter();
                painter.rect_filled(
                    r.translate(vec2(0.0, 6.0)),
                    16.0,
                    alpha(Color32::BLACK, if p.dark { 0.35 } else { 0.08 }),
                );
                painter.rect(
                    r,
                    16.0,
                    p.surface,
                    Stroke::new(1.0, lerp_color(p.border, color, 0.5)),
                    StrokeKind::Inside,
                );
                // bubble tail pointing at Byte
                let tail = vec![
                    pos2(r.right() - 34.0, r.bottom() - 1.0),
                    pos2(r.right() - 14.0, r.bottom() + 12.0),
                    pos2(r.right() - 18.0, r.bottom() - 1.0),
                ];
                painter.add(egui::Shape::convex_polygon(tail, p.surface, Stroke::NONE));
                let ic = Rect::from_min_size(r.min + vec2(14.0, 14.0), vec2(22.0, 22.0));
                painter.rect_filled(ic.expand(3.0), 8.0, alpha(color, 0.15));
                icons::paint(ui, icon, ic.shrink(2.0), color);
                painter.galley(r.min + vec2(46.0, 14.0), galley.clone(), p.text);
                // timer bar
                let left = 1.0 - (age / life).clamp(0.0, 1.0);
                let bar = Rect::from_min_size(
                    pos2(r.left() + 16.0, r.bottom() - 6.0),
                    vec2((r.width() - 32.0) * left, 2.0),
                );
                painter.rect_filled(bar, 1.0, alpha(color, 0.6));
                if let Some((label, action)) = &t.action {
                    let br = Rect::from_min_size(pos2(r.left() + 46.0, r.bottom() - 40.0), vec2(180.0, 26.0));
                    let b = ui.interact(br, Id::unique(("toast_action", t.id)), Sense::click());
                    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                    painter.rect_filled(br, 9.0, alpha(p.accent, if b.hovered() { 0.35 } else { 0.2 }));
                    painter.text(
                        br.center(),
                        Align2::CENTER_CENTER,
                        label,
                        theme::bold(12.5),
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
