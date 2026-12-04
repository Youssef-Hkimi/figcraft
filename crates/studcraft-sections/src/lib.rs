//! StudCraft's start-screen sections (phase 5): Home, Gallery, Style and Connections. Each is a
//! feature in [`studcraft_core::REGISTRY`] (`studcraft.<section>`), so `studcraft.toml` can hide it,
//! and each module returns the JSON its `studcraft.*` commands return. The UI
//! (`crates/studcraft-ui/src/sections`) draws from that same JSON, so agents and people see one
//! thing. [`connections`] also holds StudCraft's own "let AI agents use StudCraft" switch.

pub mod connections;
pub mod gallery;
pub mod home;
pub mod style;

use serde_json::{Value, json};

/// The sections in sidebar order: (id, English name).
pub const SECTIONS: [(&str, &str); 4] = [("home", "Home"), ("gallery", "Gallery"), ("style", "Style"), ("connections", "Connections")];

/// Params doc of `studcraft.<section>.open`.
pub const OPEN_PARAMS: &str = "{}  show this StudCraft section on the start screen (Roblox mode only; refused while studcraft.toml hides it) → {section}";

/// The feature id `studcraft.toml` hides a section by.
pub fn feature_id(section: &str) -> String {
    format!("studcraft.{section}")
}

/// Whether the section shows: Roblox mode is on (`roblox = true`) and `studcraft.toml` doesn't hide it.
pub fn shown(section: &str) -> bool {
    studcraft_core::roblox_mode() && studcraft_core::is_shown(&feature_id(section))
}

/// Check that `section` can be opened now; the engine then asks the window to show it.
pub fn open(section: &str) -> Result<Value, String> {
    if !SECTIONS.iter().any(|(id, _)| *id == section) {
        return Err(format!("no section `{section}` (home, gallery, style, connections)"));
    }
    if !studcraft_core::roblox_mode() {
        return Err("StudCraft's sections show in Roblox mode: set `roblox = true` in studcraft.toml".into());
    }
    if !studcraft_core::is_shown(&feature_id(section)) {
        return Err(format!("the {section} section is hidden in studcraft.toml (`{}`)", feature_id(section)));
    }
    Ok(json!({"section": section}))
}

/// Every section and whether it shows.
pub fn list() -> Value {
    Value::Array(SECTIONS.iter().map(|(id, name)| json!({"id": id, "name": name, "shown": shown(id)})).collect())
}
