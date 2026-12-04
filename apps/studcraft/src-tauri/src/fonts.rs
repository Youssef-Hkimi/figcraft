//! Fonts installed on this computer (the shop's text uses one, Fredoka). Way A's engine scans
//! them itself at start-up, as FigCraft's app does. Way B's engine runs in the interface and can't
//! read the disk, so the interface gets their names here and each file when its text needs it.

use std::sync::OnceLock;

use figcraft_text::fontdb::InstalledFace;
use serde_json::{Value, json};
use tauri::State;
use tauri::ipc::Response;

/// The installed fonts, listed on first use; a font's `id` is its place in the list.
#[derive(Default)]
pub struct Fonts(OnceLock<Vec<InstalledFace>>);

impl Fonts {
    fn list(&self) -> &[InstalledFace] {
        self.0.get_or_init(figcraft_text::fontdb::installed_faces)
    }
}

/// Way A: scan the installed fonts in the background; text drawn meanwhile falls back and is laid
/// out again when they arrive (the canvas redraws on its next refresh).
pub fn scan_for_way_a() {
    std::thread::spawn(figcraft_text::scan_system_fonts);
}

/// Way B: every installed font by name, `[{id, family, style, postscript}]`.
#[tauri::command(async)]
pub fn installed_fonts(fonts: State<'_, Fonts>) -> Vec<Value> {
    fonts.list().iter().enumerate().map(|(id, f)| json!({ "id": id, "family": f.family, "style": f.style, "postscript": f.postscript })).collect()
}

/// Way B: installed font `id`'s file.
#[tauri::command(async)]
pub fn font_file(fonts: State<'_, Fonts>, id: usize) -> Result<Response, String> {
    let face = fonts.list().get(id).ok_or_else(|| format!("no installed font {id}"))?;
    std::fs::read(&face.path).map(Response::new).map_err(|e| format!("could not read {}: {e}", face.path.display()))
}
