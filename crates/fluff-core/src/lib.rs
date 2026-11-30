//! # fluff-core
//!
//! Tweak engine of **FluffOS Tuner**: the catalog of Windows 11
//! optimizations, a backend-agnostic engine with atomic apply / exact revert,
//! backups, presets, disk cleanup and localization.

pub mod backup;
pub mod catalog;
pub mod cleaner;
pub mod engine;
pub mod i18n;
pub mod journal;
pub mod mock;
pub mod model;
pub mod parse;
pub mod profiles;
pub mod settings;
pub mod system;
#[cfg(windows)]
pub mod windows;

pub use catalog::{Catalog, catalog};
pub use engine::{Engine, EngineError, Outcome};
pub use model::*;
pub use system::{OsInfo, SysError, System};

/// The backend for the current platform. On Windows this is the real
/// system; elsewhere (or with `demo = true`) a simulated fresh Windows 11.
pub fn platform_system(demo: bool) -> Box<dyn System> {
    #[cfg(windows)]
    if !demo {
        return Box::new(windows::WindowsSystem::new());
    }
    let _ = demo;
    Box::new(mock::MockSystem::fresh_windows11(&catalog().tweaks))
}

/// True when [`platform_system`] returns the simulated backend.
pub fn is_simulated(demo: bool) -> bool {
    demo || !cfg!(windows)
}

#[cfg(test)]
mod catalog_tests;
