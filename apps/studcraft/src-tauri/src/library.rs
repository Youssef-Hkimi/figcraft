//! The Gallery and Style pages: the open file's screens, components, styles and variables (the
//! bridge's `library.rs`), pictures of them, and the style description saved as Markdown.

use studcraft_bridge::{Card, Styles};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::{Engine, path_of};

#[tauri::command(async)]
pub fn gallery(engine: State<'_, Engine>) -> Result<Vec<Card>, String> {
    Ok(engine.lock()?.gallery())
}

/// A picture of layer `id`, `width` pixels wide (a PNG data URL).
#[tauri::command(async)]
pub fn thumbnail(engine: State<'_, Engine>, id: String, width: u32) -> Result<String, String> {
    engine.lock()?.thumbnail(&id, width)
}

/// Show layer `id` on the canvas (its page, selected, zoomed to).
#[tauri::command(async)]
pub fn reveal(engine: State<'_, Engine>, id: String) -> Result<(), String> {
    engine.lock()?.reveal(&id)
}

#[tauri::command(async)]
pub fn styles(engine: State<'_, Engine>) -> Result<Styles, String> {
    Ok(engine.lock()?.styles())
}

/// The style description as Markdown (Copy for my agent).
#[tauri::command(async)]
pub fn style_description(engine: State<'_, Engine>) -> Result<String, String> {
    Ok(engine.lock()?.style_description())
}

/// Save the style description through the system's Save dialog; where it went (`None`: cancelled).
#[tauri::command(async)]
pub fn style_save(app: AppHandle, engine: State<'_, Engine>) -> Result<Option<String>, String> {
    let (text, name) = {
        let b = engine.lock()?;
        (b.style_description(), b.save_name())
    };
    let stem = name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s).to_owned();
    // The engine stays free while the dialog is open (an agent may be working).
    let picked = app
        .dialog()
        .file()
        .set_title("Export style description")
        .set_file_name(format!("{stem} style.md"))
        .add_filter("Markdown", &["md"])
        .blocking_save_file()
        .and_then(path_of);
    let Some(path) = picked else { return Ok(None) };
    std::fs::write(&path, text).map_err(|e| format!("can't save {path}: {e}"))?;
    Ok(Some(path))
}
