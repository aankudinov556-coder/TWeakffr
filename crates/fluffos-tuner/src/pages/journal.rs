//! The journal as a quiet log: time, what happened, to what. Only failures
//! get a color; everything else stays in the text roles.

use super::local_time;
use crate::app::TunerApp;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Frame, Id, Margin, Sense, Ui, vec2};
use fluff_core::catalog;
use fluff_core::journal::EntryKind;

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    if app.journal.is_empty() {
        ui.add_space(16.0);
        widgets::text(ui, &app.t("journal.empty"), theme::body(14.0), p.text_dim);
        return;
    }
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.ta("journal.count", &[("n", &app.journal.len().to_string())]))
                .font(theme::body(14.0))
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, &app.t("journal.clear"), None, Kind::Subtle, true, &p).clicked() {
                app.worker.send(Cmd::ClearJournal);
            }
        });
    });
    ui.add_space(12.0);
    widgets::panel(ui, Id::unique("journal"), &p, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, e) in app.journal.iter().rev().take(300).enumerate() {
            if i > 0 {
                widgets::separator(ui, &p);
            }
            let (key, color, filled) = match e.kind {
                EntryKind::Applied => ("journal.applied", p.accent, true),
                EntryKind::Reverted => ("journal.reverted", p.text_faint, false),
                EntryKind::Reset => ("journal.reset", p.text_faint, false),
                EntryKind::Failed => ("journal.failed", p.danger, true),
                EntryKind::Cleanup => ("journal.cleanup", p.text_faint, true),
                EntryKind::RestorePoint => ("journal.restore_point", p.text_faint, true),
                EntryKind::Info => ("journal.info", p.text_faint, false),
            };
            let what = e
                .tweak
                .as_deref()
                .and_then(|id| catalog().get(id))
                .map(|t| app.t(&t.name_key()))
                .unwrap_or_default();
            let text = match (what.is_empty(), e.message.is_empty()) {
                (false, false) => format!("{what} — {}", e.message),
                (false, true) => what,
                (true, _) => e.message.clone(),
            };
            Frame::new().inner_margin(Margin::symmetric(20, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.add_sized(
                        vec2(128.0, 20.0),
                        egui::Label::new(
                            egui::RichText::new(local_time(e.ts))
                                .font(theme::mono(12.0))
                                .color(p.text_faint),
                        ),
                    );
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 20.0), Sense::hover());
                    widgets::status_dot(ui.painter(), dot.center(), color, filled);
                    ui.add_sized(
                        vec2(120.0, 20.0),
                        egui::Label::new(
                            egui::RichText::new(app.t(key))
                                .font(theme::body(13.0))
                                .color(p.text_dim),
                        )
                        .truncate(),
                    );
                    ui.add(
                        egui::Label::new(egui::RichText::new(text).font(theme::body(13.0)).color(p.text)).truncate(),
                    );
                });
            });
        }
    });
}
