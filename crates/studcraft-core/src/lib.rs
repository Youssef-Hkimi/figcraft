//! StudCraft core: the feature registry and the `studcraft.toml` settings.
//!
//! Everything StudCraft adds to FigCraft is a feature: one module plus one line in
//! [`features::REGISTRY`]. Settings, not code, decide what is hidden: `studcraft.toml` lists the
//! FigCraft features and StudCraft features to hide, and FigCraft code is never deleted.

pub mod features;
pub mod settings;

use std::sync::OnceLock;

pub use features::{Feature, REGISTRY};
pub use settings::Settings;

static SETTINGS: OnceLock<Settings> = OnceLock::new();

/// Starts StudCraft: loads `studcraft.toml` once (see [`settings::find_file`]) and logs the
/// registered features. Safe to call more than once; later calls return the first result.
pub fn init() -> &'static Settings {
    SETTINGS.get_or_init(|| {
        let s = settings::find_file().map(|p| Settings::load(&p)).unwrap_or_default();
        let shown = REGISTRY.iter().filter(|f| s.is_enabled(f.id)).count();
        log::info!("studcraft: {} feature(s) registered, {shown} shown, {} id(s) hidden", REGISTRY.len(), s.hidden.len());
        s
    })
}

/// The settings [`init`] loaded (loading them now if nothing called it yet).
pub fn settings() -> &'static Settings {
    init()
}
