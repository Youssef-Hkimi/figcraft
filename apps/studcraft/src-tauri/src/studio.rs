//! Send to Studio: the screen's Roblox check and export (the bridge's), the plugin's file saved
//! where the person picks in the system's Save dialog, the Luau script copied, and StudCraft's
//! Studio plugin installed into Roblox Studio's plugins folder (the interface asks first).

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use studcraft_bridge::{Clipboard, Report};
use tauri::{AppHandle, Manager, State};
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
    studio_plugins()
}

/// Roblox Studio's own plugins folder on Windows: `%LOCALAPPDATA%\Roblox\Plugins`.
#[cfg(not(target_os = "macos"))]
fn studio_plugins() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("Roblox").join("Plugins"))
}

/// macOS only: Roblox Studio on a Mac reads plugins from `~/Documents/Roblox/Plugins`.
#[cfg(target_os = "macos")]
fn studio_plugins() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join("Documents").join("Roblox").join("Plugins"))
}

/// The Roblox section's report for the selection's screen.
#[tauri::command(async)]
pub fn roblox_report(engine: State<'_, Engine>) -> Result<Option<Report>, String> {
    Ok(engine.lock()?.roblox_report())
}

/// The file "Send automatically" saved last, the only one its Undo may take back.
#[derive(Default)]
pub struct Sent(Mutex<Option<String>>);

#[derive(Serialize)]
pub struct SentFile {
    path: String,
    /// Saved straight into the export folder: Undo can take it back.
    undo: bool,
}

/// Send screen `id` at once (Settings → Agents → Send automatically): saved straight into the
/// export folder chosen in Settings, else where the person picks in the Save dialog. `None`: the
/// dialog was cancelled.
#[tauri::command(async)]
pub fn studio_send(app: AppHandle, engine: State<'_, Engine>, sent: State<'_, Sent>, id: String) -> Result<Option<SentFile>, String> {
    let Some(dir) = crate::export_folder(&app) else {
        return Ok(studio_save(app.clone(), engine, id)?.map(|path| SentFile { path, undo: false }));
    };
    let out = engine.lock()?.studio_export(&id)?;
    let path = free_name(&dir, &out.file_name);
    std::fs::write(&path, out.json).map_err(|e| format!("can't save {}: {e}", path.display()))?;
    let path = path.to_string_lossy().into_owned();
    *sent.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(path.clone());
    Ok(Some(SentFile { path, undo: true }))
}

/// Undo for "Send automatically": delete the file it just saved (no other file).
#[tauri::command(async)]
pub fn studio_unsend(app: AppHandle, path: String) -> Result<(), String> {
    let sent = app.state::<Sent>();
    let mut last = sent.0.lock().unwrap_or_else(PoisonError::into_inner);
    if last.as_deref() != Some(path.as_str()) {
        return Err("only the file Send to Studio just saved can be taken back".into());
    }
    std::fs::remove_file(&path).map_err(|e| format!("can't delete {path}: {e}"))?;
    *last = None;
    Ok(())
}

/// `name` in `dir`, or "name 2.json", "name 3.json"… when it is taken.
fn free_name(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "json"));
    (2..).map(|n| dir.join(format!("{stem} {n}.{ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

/// Save screen `id`'s export as the plugin's file. Returns where (`None`: the dialog was cancelled).
#[tauri::command(async)]
pub fn studio_save(app: AppHandle, engine: State<'_, Engine>, id: String) -> Result<Option<String>, String> {
    let out = engine.lock()?.studio_export(&id)?;
    // The engine stays free while the dialog is open (an agent may be working).
    let mut dialog = app.dialog().file();
    if let Some(dir) = crate::export_folder(&app) {
        dialog = dialog.set_directory(dir);
    }
    let picked = dialog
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
