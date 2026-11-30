pub mod about;
pub mod backups;
pub mod cleanup;
pub mod dashboard;
pub mod journal;
pub mod profiles;
pub mod settings;
pub mod tweaks;

use egui::Ui;

/// Splits the available width into `n` equal columns with spacing.
pub fn columns<R>(ui: &mut Ui, n: usize, gap: f32, mut f: impl FnMut(usize, &mut Ui) -> R) -> Vec<R> {
    let w = ((ui.available_width() - gap * (n as f32 - 1.0)) / n as f32).floor();
    let mut out = Vec::with_capacity(n);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for i in 0..n {
            ui.vertical(|ui| {
                ui.set_width(w);
                out.push(f(i, ui));
            });
        }
    });
    out
}

/// Number of grid columns that fit `min_w` wide cards.
pub fn fit_columns(ui: &Ui, min_w: f32, max: usize) -> usize {
    ((ui.available_width() / min_w).floor() as usize).clamp(1, max)
}

pub fn local_time(ts: u64) -> String {
    use chrono::TimeZone;
    chrono::Local
        .timestamp_opt(ts as i64, 0)
        .single()
        .map(|d| d.format("%d.%m.%Y %H:%M").to_string())
        .unwrap_or_default()
}
