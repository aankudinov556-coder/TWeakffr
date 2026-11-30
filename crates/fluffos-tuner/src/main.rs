#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use fluff_core::settings::{AppPaths, Settings};
use fluffos_tuner::{TunerApp, icons, monitor::Monitor, worker::Worker};

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let demo = args.iter().any(|a| a == "--demo");
    let paths = AppPaths::detect();
    let settings = Settings::load(&paths.settings());

    let icon = image::load_from_memory(icons::LOGO_PNG).ok().map(|img| {
        let img = img.to_rgba8();
        egui::IconData {
            width: img.width(),
            height: img.height(),
            rgba: img.into_raw(),
        }
    });
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FluffOS Tuner")
        .with_app_id("fluffos-tuner")
        .with_inner_size([1320.0, 860.0])
        .with_min_inner_size([1080.0, 700.0]);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "FluffOS Tuner",
        options,
        Box::new(move |cc| {
            let worker = Worker::spawn(cc.egui_ctx.clone(), demo, paths.clone());
            let monitor = Monitor::spawn(cc.egui_ctx.clone());
            let mut app = TunerApp::new(settings, paths, worker, monitor, true);
            if !app.settings.first_run {
                app.mascot.pose = fluffos_tuner::mascot::Pose::Idle;
            }
            app.settings.first_run = false;
            Ok(Box::new(app))
        }),
    )
}
