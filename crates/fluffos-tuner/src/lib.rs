//! FluffOS Tuner GUI (egui). The binary is in `main.rs`; everything lives in
//! the library so UI tests can drive it with `egui_kittest`.

pub mod anim;
pub mod app;
pub mod background;
pub mod charts;
pub mod icons;
pub mod mascot;
pub mod monitor;
pub mod pages;
pub mod platform;
pub mod theme;
pub mod toast;
pub mod visor;
pub mod widgets;
pub mod worker;

pub use app::TunerApp;

use fluff_core::settings::{AppPaths, Settings};

/// Builds an app for UI tests: simulated Windows 11, synchronous worker,
/// fake monitor, nothing persisted outside `dir`.
pub fn test_app(dir: &std::path::Path, settings: Settings) -> TunerApp {
    let paths = AppPaths::at(dir);
    let worker = worker::Worker::inline(&paths, true);
    TunerApp::new(settings, paths, worker, monitor::Monitor::fake(), false)
}
