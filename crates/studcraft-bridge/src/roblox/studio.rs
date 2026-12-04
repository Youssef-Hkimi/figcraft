//! Send to Studio: the screen's export as the file the StudCraft Studio plugin imports (and the
//! Luau script that builds the same GUI), through `studcraft.export.roblox`. Where the file goes
//! is the app's (the system's Save dialog).

use serde::Serialize;
use serde_json::{Value, json};

use crate::Bridge;

#[derive(Clone, Debug, Serialize)]
pub struct StudioExport {
    /// The ScreenGui's name.
    pub gui: String,
    /// A file name for the plugin's file: the GUI's name, safe on every system, and `.json`.
    pub file_name: String,
    /// The plugin's file.
    pub json: String,
    /// A script that builds the same GUI (Studio's command bar).
    pub luau: String,
    /// What could not be converted exactly.
    pub warnings: Vec<String>,
}

/// `name` with the characters a file name can't hold (and control characters) as `-`.
fn file_safe(name: &str) -> String {
    let safe: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '-' } else { c }).collect();
    let safe = safe.trim().trim_matches('.').trim();
    if safe.is_empty() { "StudCraftGui".to_owned() } else { safe.chars().take(120).collect() }
}

impl Bridge {
    /// Export layer `id` (a screen) for Roblox Studio.
    pub fn studio_export(&mut self, id: &str) -> Result<StudioExport, String> {
        let out = self.run("studcraft.export.roblox", &json!({ "id": id, "format": "both" }))?;
        let gui = out["gui"].as_str().unwrap_or_default().to_owned();
        let json = serde_json::to_string_pretty(&out["json"]).map_err(|e| e.to_string())?;
        let warnings = out["warnings"].as_array().map(|w| w.iter().filter_map(Value::as_str).map(str::to_owned).collect()).unwrap_or_default();
        Ok(StudioExport {
            file_name: format!("{}.json", file_safe(&gui)),
            luau: out["code"].as_str().unwrap_or_default().to_owned(),
            json,
            gui,
            warnings,
        })
    }
}
