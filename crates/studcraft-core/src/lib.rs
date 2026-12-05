//! StudCraft core: the feature registry, the `studcraft.toml` settings, Roblox mode's devices,
//! limits and checks, StudCraft's file format and its wording for engine text.
//!
//! Everything StudCraft adds to FigCraft is a feature: one module plus one line in
//! [`features::REGISTRY`]. Settings, not code, decide what is hidden: `studcraft.toml` lists the
//! FigCraft features and StudCraft features to hide, and FigCraft code is never deleted.

pub mod brand;
pub mod commands;
pub mod features;
pub mod format;
pub mod icon_library;
pub mod icons;
pub mod project;
pub mod roblox;
pub mod settings;
pub mod user;

use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

pub use features::{Feature, REGISTRY};
pub use settings::Settings;
pub use user::UserSettings;

/// The settings in use and the file they came from.
#[derive(Debug, Clone, Default)]
struct State {
    settings: Settings,
    file: Option<PathBuf>,
}

static STATE: OnceLock<RwLock<State>> = OnceLock::new();

fn state() -> &'static RwLock<State> {
    STATE.get_or_init(|| {
        let file = settings::find_file();
        let s = file.as_deref().map(Settings::load).unwrap_or_default();
        let shown = REGISTRY.iter().filter(|f| s.is_enabled(f.id)).count();
        log::info!("studcraft: {} feature(s) registered, {shown} shown, {} id(s) hidden", REGISTRY.len(), s.hidden.len());
        RwLock::new(State { settings: s, file })
    })
}

/// Starts StudCraft: loads `studcraft.toml` once (see [`settings::find_file`]) and logs the
/// registered features. Safe to call more than once.
pub fn init() -> Settings {
    settings()
}

/// A copy of the settings in use (loading them now if nothing called [`init`] yet).
pub fn settings() -> Settings {
    state().read().unwrap_or_else(std::sync::PoisonError::into_inner).settings.clone()
}

/// The settings file in use, if one was found.
pub fn settings_file() -> Option<PathBuf> {
    state().read().unwrap_or_else(std::sync::PoisonError::into_inner).file.clone()
}

/// Whether the feature, command or UI id is shown (see [`Settings::is_enabled`]).
pub fn is_shown(id: &str) -> bool {
    state().read().unwrap_or_else(std::sync::PoisonError::into_inner).settings.is_enabled(id)
}

/// Whether Roblox mode's panels show (`roblox = true` in `studcraft.toml`).
pub fn roblox_mode() -> bool {
    state().read().unwrap_or_else(std::sync::PoisonError::into_inner).settings.roblox
}

/// Hide or show `id` until the app closes (the file is not changed).
pub fn set_hidden(id: &str, hidden: bool) {
    let mut st = state().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    st.settings.set_hidden(id, hidden);
}

/// Read the settings file again; runtime changes are dropped. Errors name what is wrong (the
/// settings in use stay as they were).
pub fn reload() -> Result<Settings, String> {
    let file = settings::find_file();
    let s = match &file {
        Some(p) => Settings::parse(&std::fs::read_to_string(p).map_err(|e| format!("can't read {}: {e}", p.display()))?)
            .map_err(|e| format!("{} is invalid: {e}", p.display()))?,
        None => Settings::default(),
    };
    let mut st = state().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    *st = State { settings: s.clone(), file };
    Ok(s)
}
