//! Home's file browser: the recent files with their last change and the picture the engine saved
//! inside each file (`thumbnail.png`, cached in StudCraft's cache folder), and what a file card's
//! right-click menu does: rename, duplicate, show in folder. Starter templates open as new,
//! unsaved files.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::UNIX_EPOCH;

use base64::Engine as _;
use serde_json::{Value, json};
use studcraft_core::format;
use tauri::{AppHandle, State};

use crate::{Engine, prefs, settings, with};

/// A thumbnail larger than this isn't read (they are small pictures).
const MAX_THUMBNAIL: u64 = 4 * 1024 * 1024;

fn modified(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

/// The recent files with `modified` (seconds since 1970, `null` when missing).
#[tauri::command(async)]
pub fn recent_cards(engine: State<'_, Engine>) -> Result<Value, String> {
    let mut list = engine.lock()?.recent_files()?;
    for f in list["files"].as_array_mut().into_iter().flatten() {
        let path = PathBuf::from(f["path"].as_str().unwrap_or_default());
        f["modified"] = json!(modified(&path));
    }
    Ok(list)
}

/// The picture inside a StudCraft file, as a PNG data URL (`None`: the file has none).
#[tauri::command(async)]
pub fn file_thumbnail(app: AppHandle, path: String) -> Option<String> {
    let path = PathBuf::from(path);
    let meta = std::fs::metadata(&path).ok()?;
    let mut key = DefaultHasher::new();
    (path.to_string_lossy(), meta.len(), modified(&path)).hash(&mut key);
    let cached = settings::cache_dir(&app).map(|d| d.join("thumbnails").join(format!("{:016x}.png", key.finish())));
    let bytes = match cached.as_ref().and_then(|c| std::fs::read(c).ok()) {
        Some(b) => b,
        None => {
            let b = read_thumbnail(&path)?;
            if let Some(c) = &cached {
                let _ = c.parent().map(std::fs::create_dir_all);
                let _ = std::fs::write(c, &b);
            }
            b
        }
    };
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn read_thumbnail(path: &Path) -> Option<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).ok()?).ok()?;
    let entry = archive.by_name("thumbnail.png").ok()?;
    if entry.size() > MAX_THUMBNAIL {
        return None;
    }
    let mut bytes = Vec::new();
    entry.take(MAX_THUMBNAIL).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// A StudCraft file's path, refused for anything else.
fn design_file(path: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(path);
    let ok = p.extension().and_then(|e| e.to_str()).is_some_and(format::is_design_file) && p.is_file();
    if ok { Ok(p) } else { Err("that StudCraft file isn't there any more".into()) }
}

/// Whether `path` is open in the engine now (renaming it would lose where it saves).
fn is_open(engine: &Engine, path: &Path) -> Result<bool, String> {
    let list = engine.lock()?.run("doc.list", &json!({}))?;
    let same = |p: &str| std::fs::canonicalize(p).ok() == std::fs::canonicalize(path).ok();
    Ok(list.as_array().into_iter().flatten().any(|d| d["path"].as_str().is_some_and(same)))
}

/// Swap `old` for `new` in the recent files (the place it had), or put `new` first.
fn remember(b: &mut studcraft_bridge::Bridge, old: Option<&Path>, new: &Path) {
    let new = new.to_string_lossy().into_owned();
    let recent = &mut b.session().prefs.recent_files;
    match old.and_then(|o| recent.iter().position(|r| Path::new(r) == o)) {
        Some(i) => recent[i] = new,
        None => {
            recent.retain(|r| *r != new);
            recent.insert(0, new);
        }
    }
    recent.truncate(figcraft_engine::cmd::file::MAX_RECENT);
}

/// Rename a file on disk (same folder and kind); returns its new path. Refused while it is open.
#[tauri::command(async)]
pub fn file_rename(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, path: String, name: String) -> Result<String, String> {
    let from = design_file(&path)?;
    if is_open(&engine, &from)? {
        return Err("close the file first, then rename it".into());
    }
    let name = name.trim();
    if name.is_empty() || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("a file name can't be empty or use / \\ : * ? \" < > |".into());
    }
    let ext = from.extension().and_then(|e| e.to_str()).unwrap_or(format::EXTENSION);
    let to = from.with_file_name(format!("{name}.{ext}"));
    if to.exists() {
        return Err(format!("there is already a file called {name} there"));
    }
    std::fs::rename(&from, &to).map_err(|e| format!("can't rename it: {e}"))?;
    with(&app, &engine, &kept, |b| {
        remember(b, Some(&from), &to);
        Ok(())
    })?;
    Ok(to.to_string_lossy().into_owned())
}

/// Copy a file next to itself ("name copy", "name copy 2"…) and list it first in the recent files.
#[tauri::command(async)]
pub fn file_duplicate(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, path: String) -> Result<String, String> {
    let from = design_file(&path)?;
    let stem = from.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = from.extension().and_then(|e| e.to_str()).unwrap_or(format::EXTENSION);
    let to = std::iter::once(format!("{stem} copy"))
        .chain((2..).map(|n| format!("{stem} copy {n}")))
        .map(|n| from.with_file_name(format!("{n}.{ext}")))
        .find(|p| !p.exists())
        .ok_or("no free name for the copy")?;
    std::fs::copy(&from, &to).map_err(|e| format!("can't copy it: {e}"))?;
    with(&app, &engine, &kept, |b| {
        remember(b, None, &to);
        Ok(())
    })?;
    Ok(to.to_string_lossy().into_owned())
}

/// Open the file's folder with the file selected.
#[tauri::command(async)]
pub fn file_show(path: String) -> Result<(), String> {
    let p = design_file(&path)?;
    #[cfg(not(target_os = "macos"))]
    let shown = Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
    // macOS only: the Finder shows the file selected in its folder.
    #[cfg(target_os = "macos")]
    let shown = Command::new("open").arg("-R").arg(&p).spawn();
    shown.map(|_| ()).map_err(|e| e.to_string())
}

/// Open a starter template as a new file that isn't saved anywhere yet (Save asks where).
#[tauri::command(async)]
pub fn open_template(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, path: String, name: String) -> Result<Value, String> {
    let bytes = std::fs::read(design_file(&path)?).map_err(|e| format!("can't read the template: {e}"))?;
    with(&app, &engine, &kept, |b| b.open_bytes(&format!("{name}.{}", format::EXTENSION), &bytes))
}
