//! The person's own settings (the Settings window): one JSON file in the app's settings folder,
//! written as soon as a setting changes. A missing file gives the defaults; a broken one logs a
//! warning and gives the defaults too, so it never stops the app. Newer keys a later version wrote
//! are ignored, missing ones take their default, so files move between versions both ways.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The settings file's name, in the app's settings folder.
pub const FILE_NAME: &str = "settings.json";

/// The interface's colours.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Dark,
    Light,
    /// Follow Windows.
    System,
}

/// What Send to Studio does with a finished screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SendMode {
    /// Show the report and let the person send it.
    #[default]
    Review,
    /// Send at once, with Undo for a few seconds.
    Auto,
}

/// Everything the Settings window keeps. `camelCase` keys, as the interface names them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UserSettings {
    /// General: open StudCraft when Windows starts.
    pub start_with_windows: bool,
    pub theme: Theme,
    /// Files and storage: where exports go first (`None`: the system's choice).
    pub export_folder: Option<String>,
    /// The folder agents open and save files in (`None`: Documents\StudCraft\Agents).
    pub agents_folder: Option<String>,
    /// Save a file that has a place on disk by itself, a short while after each change.
    pub autosave: bool,
    /// Agents: Send to Studio at once (with Undo) or after a review.
    pub send_mode: SendMode,
    /// Updates: install updates by themselves.
    pub auto_update: bool,
    /// The welcome tour was finished or skipped.
    pub onboarding_done: bool,
    /// The first-time tips already shown (`canvas`, `gallery`, `style`, `connections`).
    pub tips_seen: Vec<String>,
    /// Home: files pinned at the top (paths).
    pub pinned: Vec<String>,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            theme: Theme::Dark,
            export_folder: None,
            agents_folder: None,
            autosave: false,
            send_mode: SendMode::Review,
            auto_update: true,
            onboarding_done: false,
            tips_seen: Vec::new(),
            pinned: Vec::new(),
        }
    }
}

impl UserSettings {
    /// Reads `path`; missing or broken gives the defaults (a broken file logs why).
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("studcraft: {} is not valid settings, using defaults: {e}", path.display());
            Self::default()
        })
    }

    /// Writes `path` whole (a temporary file, then a rename, so a crash never leaves half a file).
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).and_then(|()| std::fs::rename(&tmp, path)).map_err(|e| format!("can't write {}: {e}", path.display()))
    }

    /// Applies `patch` (`{"theme": "light", …}`): only known keys, each with a value of its kind.
    /// On any error nothing changes and the error names the key.
    pub fn patch(&mut self, patch: &Value) -> Result<(), String> {
        let Value::Object(changes) = patch else { return Err("settings changes must be an object".into()) };
        let mut merged = serde_json::to_value(&*self).map_err(|e| e.to_string())?;
        let Value::Object(fields) = &mut merged else { return Err("settings are not an object".into()) };
        for (key, value) in changes {
            let Some(field) = fields.get_mut(key) else { return Err(format!("there is no setting `{key}`")) };
            *field = value.clone();
        }
        let next: Self = serde_json::from_value(merged).map_err(|e| format!("a setting has the wrong kind of value: {e}"))?;
        *self = next;
        Ok(())
    }
}
