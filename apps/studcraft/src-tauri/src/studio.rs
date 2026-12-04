//! Send to Studio: the screen's Roblox check and export (the bridge's), the plugin's file saved
//! where the person picks in the system's Save dialog, the Luau script copied, and StudCraft's
//! Studio plugin installed into Roblox Studio's plugins folder (the interface asks first).

use std::path::PathBuf;

use serde::Serialize;
use studcraft_bridge::{Clipboard, Report};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Engine, path_of};

/// The plugin (`studio-plugin/`), shipped inside the app.
const PLUGIN: &str = include_str!("../../../../studio-plugin/StudCraftImport.server.luau");
/// Its file name in Studio's plugins folder.
const PLUGIN_FILE: &str = "StudCraftImport.lua";

/// Roblox Studio's plugins folder (`STUDCRAFT_STUDIO_PLUGINS` names another, for tests).
fn plugins_folder() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("STUDCRAFT_STUDIO_PLUGINS").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("Roblox").join("Plugins"))
}

/// The Roblox section's report for the selection's screen.
#[tauri::command(async)]
pub fn roblox_report(engine: State<'_, Engine>) -> Result<Option<Report>, String> {
    Ok(engine.lock()?.roblox_report())
}

/// Save screen `id`'s export as the plugin's file. Returns where (`None`: the dialog was cancelled).
#[tauri::command(async)]
pub fn studio_save(app: AppHandle, engine: State<'_, Engine>, id: String) -> Result<Option<String>, String> {
    let out = engine.lock()?.studio_export(&id)?;
    // The engine stays free while the dialog is open (an agent may be working).
    let picked = app
        .dialog()
        .file()
        .set_title("Save for Roblox Studio")
        .set_file_name(&out.file_name)
        .add_filter("StudCraft GUI for Studio", &["json"])
        .blocking_save_file()
        .and_then(path_of);
    let Some(path) = picked else { return Ok(None) };
    std::fs::write(&path, out.json).map_err(|e| format!("can't save {path}: {e}"))?;
    Ok(Some(path))
}

/// Copy screen `id`'s Luau script (it builds the GUI from Studio's command bar).
#[tauri::command(async)]
pub fn studio_copy_luau(engine: State<'_, Engine>, id: String) -> Result<(), String> {
    let out = engine.lock()?.studio_export(&id)?;
    crate::clipboard::System.set_text(&out.luau);
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plugin {
    /// Studio's plugins folder.
    pub folder: Option<String>,
    /// StudCraft's plugin is there.
    pub installed: bool,
    /// And it is this version of it.
    pub current: bool,
}

fn plugin_state() -> Plugin {
    let folder = plugins_folder();
    let held = folder.as_ref().and_then(|f| std::fs::read_to_string(f.join(PLUGIN_FILE)).ok());
    Plugin {
        folder: folder.map(|f| f.to_string_lossy().into_owned()),
        installed: held.is_some(),
        current: held.is_some_and(|h| h.replace("\r\n", "\n") == PLUGIN.replace("\r\n", "\n")),
    }
}

/// Whether StudCraft's plugin is in Studio's plugins folder.
#[tauri::command(async)]
pub fn studio_plugin() -> Plugin {
    plugin_state()
}

/// Copy StudCraft's plugin into Studio's plugins folder (Studio loads it at its next start).
#[tauri::command(async)]
pub fn studio_install_plugin() -> Result<Plugin, String> {
    let folder = plugins_folder().ok_or("no folder for Roblox Studio's plugins on this computer")?;
    std::fs::create_dir_all(&folder).map_err(|e| format!("can't make {}: {e}", folder.display()))?;
    let file = folder.join(PLUGIN_FILE);
    std::fs::write(&file, PLUGIN).map_err(|e| format!("can't write {}: {e}", file.display()))?;
    Ok(plugin_state())
}
