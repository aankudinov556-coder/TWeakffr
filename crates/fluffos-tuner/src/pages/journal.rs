use super::local_time;
use crate::app::TunerApp;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::worker::Cmd;
use egui::{Id, Ui};
use fluff_core::catalog;
use fluff_core::journal::EntryKind;

pub fn show(app: &mut TunerApp, ui: &mut Ui, _now: f64) {
    let p = app.palette;
    if app.journal.is_empty() {
        ui.add_space(20.0);
        ui.label(
            egui::RichText::new(app.t("journal.empty"))
                .font(theme::body(15.0))
                .color(p.text_dim),
        );
        return;
    }
    ui.horizontal(|ui| {
        if widgets::button(ui, &app.t("journal.clear"), Some("close"), Kind::Ghost, true, &p).clicked() {
            app.worker.send(Cmd::ClearJournal);
        }
    });
    ui.add_space(10.0);
    widgets::card(ui, Id::unique("journal"), &p, false, None, |ui| {
        for e in app.journal.iter().rev().take(300) {
            let (key, color) = match e.kind {
                EntryKind::Applied => ("journal.applied", p.success),
                EntryKind::Reverted => ("journal.reverted", p.accent_hi),
                EntryKind::Reset => ("journal.reset", p.accent_hi),
                EntryKind::Failed => ("journal.failed", p.danger),
                EntryKind::Cleanup => ("journal.cleanup", p.lilac),
                EntryKind::RestorePoint => ("journal.restore_point", p.warning),
                EntryKind::Info => ("journal.info", p.text_dim),
            };
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(local_time(e.ts))
                        .font(theme::mono(11.5))
                        .color(p.text_faint),
                );
                widgets::chip(ui, &app.t(key), color, None);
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
                ui.add(egui::Label::new(egui::RichText::new(text).font(theme::body(13.0)).color(p.text)).truncate());
            });
            ui.add_space(2.0);
        }
    });
}
