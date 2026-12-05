//! Icon packs for the Settings window: import (a folder, a zip, or SVG and PNG files), rename,
//! delete, previews and search. The packs live in `<settings folder>/icon-packs`
//! (`studcraft_core::icons`); StudCraft's built-in library (`studcraft_core::icon_library`, shipped
//! beside the app) shows as one more pack that can't be renamed or deleted. Each project turns packs
//! on or off through the engine (`studcraft.project.iconPacks`, `.iconSource`), and agents reach
//! them through `studcraft.icons.*`.

use std::io::Read;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde::Serialize;
use studcraft_core::icon_library::{self, Library};
use studcraft_core::icons::{self, Kind, MAX_ICON_BYTES, MAX_ICONS, Pack};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;

/// How many icons a pack's card shows.
const PREVIEW: usize = 24;

/// Tell `studcraft-core` where the packs live (at start).
pub fn init(app: &AppHandle) {
    if let Ok(dir) = app.path().app_config_dir() {
        icons::set_root(dir.join("icon-packs"));
    }
}

fn root() -> Result<PathBuf, String> {
    let dir = icons::root().ok_or("this computer has no settings folder for StudCraft")?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    Ok(dir)
}

#[derive(Serialize)]
pub struct Icon {
    pack: String,
    /// The icon's name in its pack (the built-in library: its catalog id).
    name: String,
    /// What the person reads.
    title: String,
    /// A data URL the interface shows as a picture.
    url: String,
}

/// One pack inside the built-in library.
#[derive(Serialize)]
pub struct Part {
    name: String,
    category: String,
    count: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackCard {
    id: String,
    name: String,
    count: usize,
    preview: Vec<Icon>,
    /// StudCraft's own library: always there, can't be renamed or deleted.
    built_in: bool,
    parts: Vec<Part>,
}

fn data_url(path: &Path, kind: Kind) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let mime = match kind {
        Kind::Svg => "image/svg+xml",
        Kind::Png => "image/png",
    };
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn icon(root: &Path, pack: &str, name: &str) -> Option<Icon> {
    let (path, kind) = icons::file(root, pack, name).ok()?;
    Some(Icon { pack: pack.to_owned(), name: name.to_owned(), title: name.to_owned(), url: data_url(&path, kind)? })
}

fn builtin_icon(lib: &Library, e: &icon_library::Entry) -> Option<Icon> {
    let (path, kind) = lib.file(&e.id)?;
    Some(Icon { pack: icon_library::ID.to_owned(), name: e.id.clone(), title: e.name.clone(), url: data_url(&path, kind)? })
}

fn card(root: &Path, p: &Pack) -> PackCard {
    let preview = p.icons.iter().take(PREVIEW).filter_map(|n| icon(root, &p.id, n)).collect();
    PackCard { id: p.id.clone(), name: p.name.clone(), count: p.icons.len(), preview, built_in: false, parts: Vec::new() }
}

/// The built-in library as a pack: a few icons of each of its packs.
fn builtin_card(lib: &Library) -> PackCard {
    let per = PREVIEW.div_ceil(lib.packs.len().max(1));
    let preview = lib.sample(per, PREVIEW).into_iter().filter_map(|e| builtin_icon(lib, e)).collect();
    let parts = lib.packs.iter().map(|p| Part { name: p.name.clone(), category: p.category.clone(), count: p.count }).collect();
    PackCard { id: icon_library::ID.to_owned(), name: icon_library::NAME.to_owned(), count: lib.icons.len(), preview, built_in: true, parts }
}

/// The built-in library first, then the person's packs.
#[tauri::command(async)]
pub fn icon_packs() -> Result<Vec<PackCard>, String> {
    let root = root()?;
    let mut cards: Vec<PackCard> = icon_library::library().iter().map(|lib| builtin_card(lib)).collect();
    cards.extend(icons::packs(&root).iter().map(|p| card(&root, p)));
    Ok(cards)
}

/// Import a pack: `how` is `folder`, `zip` or `files` (the system's picker opens). Refused unless
/// the person said they have the rights to the icons. `None`: nothing was picked.
#[tauri::command(async)]
pub fn icon_import(app: AppHandle, how: String, name: Option<String>, rights: bool) -> Result<Option<PackCard>, String> {
    if !rights {
        return Err("tick \"I have the rights to use these icons\" first".into());
    }
    let root = root()?;
    let dialog = app.dialog().file();
    let named = |fallback: &Path| {
        name.clone().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| fallback.file_stem().and_then(|s| s.to_str()).unwrap_or("Icons").to_owned())
    };
    let pack = match how.as_str() {
        "folder" => {
            let Some(dir) = dialog.set_title("Import an icon folder").blocking_pick_folder().and_then(|p| p.into_path().ok()) else {
                return Ok(None);
            };
            icons::import(&root, &named(&dir), std::slice::from_ref(&dir))?
        }
        "files" => {
            let Some(files) = dialog.set_title("Import icons").add_filter("Icons", &["svg", "png"]).blocking_pick_files() else { return Ok(None) };
            let files: Vec<PathBuf> = files.into_iter().filter_map(|p| p.into_path().ok()).collect();
            let first = files.first().cloned().unwrap_or_default();
            let fallback = if files.len() == 1 { first } else { PathBuf::from("Icons") };
            icons::import(&root, &named(&fallback), &files)?
        }
        "zip" => {
            let Some(zip) =
                dialog.set_title("Import an icon zip").add_filter("Zip archive", &["zip"]).blocking_pick_file().and_then(|p| p.into_path().ok())
            else {
                return Ok(None);
            };
            import_zip(&root, &named(&zip), &zip)?
        }
        other => return Err(format!("no import `{other}`")),
    };
    Ok(Some(card(&root, &pack)))
}

/// The SVG and PNG files inside a zip, into a new pack (sizes checked before reading).
fn import_zip(root: &Path, name: &str, zip: &Path) -> Result<Pack, String> {
    let file = std::fs::File::open(zip).map_err(|e| format!("can't open the zip: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("this isn't a zip file StudCraft can read: {e}"))?;
    let pack = icons::create(root, name)?;
    let mut added = 0;
    for i in 0..archive.len() {
        if added >= MAX_ICONS {
            break;
        }
        let Ok(entry) = archive.by_index(i) else { continue };
        let Ok(inner) = entry.name().map(|n| n.replace('\\', "/")) else { continue };
        let file_name = inner.rsplit('/').next().unwrap_or_default().to_owned();
        if entry.is_dir()
            || inner.starts_with("__MACOSX/")
            || file_name.starts_with("._")
            || Kind::of(Path::new(&file_name)).is_none()
            || entry.size() > MAX_ICON_BYTES
        {
            continue;
        }
        let mut bytes = Vec::new();
        if entry.take(MAX_ICON_BYTES + 1).read_to_end(&mut bytes).is_err() || bytes.len() as u64 > MAX_ICON_BYTES {
            continue;
        }
        if icons::add(root, &pack.id, &file_name, &bytes)? {
            added += 1;
        }
    }
    if added == 0 {
        let _ = icons::delete(root, &pack.id);
        return Err("no SVG or PNG icons were found in the zip".into());
    }
    icons::pack(root, &pack.id).ok_or_else(|| "the pack couldn't be read back".into())
}

/// The built-in library stays as it is.
fn not_builtin(id: &str) -> Result<(), String> {
    if id == icon_library::ID {
        Err("StudCraft's built-in icons can't be renamed or deleted; turn them off for a project instead".into())
    } else {
        Ok(())
    }
}

#[tauri::command(async)]
pub fn icon_rename(id: String, name: String) -> Result<PackCard, String> {
    not_builtin(&id)?;
    let root = root()?;
    let pack = icons::rename(&root, &id, &name)?;
    Ok(card(&root, &pack))
}

#[tauri::command(async)]
pub fn icon_delete(id: String) -> Result<(), String> {
    not_builtin(&id)?;
    icons::delete(&root()?, &id)
}

/// Icons whose names match `query` (every word), in every pack or in `pack` (`builtin`: the
/// built-in library, searched by name and tags), the person's packs first, at most `limit`.
#[tauri::command(async)]
pub fn icon_search(query: String, pack: Option<String>, limit: Option<usize>) -> Result<Vec<Icon>, String> {
    let root = root()?;
    let packs: Vec<Pack> = icons::packs(&root).into_iter().filter(|p| pack.as_ref().is_none_or(|id| *id == p.id)).collect();
    let limit = limit.unwrap_or(120).clamp(1, 600);
    let mut out: Vec<Icon> = icons::search(&packs, &query, limit).into_iter().filter_map(|(p, n)| icon(&root, &p.id, n)).collect();
    if pack.as_deref().is_none_or(|id| id == icon_library::ID)
        && let Some(lib) = icon_library::library()
    {
        let left = limit.saturating_sub(out.len());
        out.extend(lib.search(&query, left).0.into_iter().filter_map(|e| builtin_icon(&lib, e)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn a_zip_import_keeps_its_icons_only() {
        let dir = std::env::temp_dir().join(format!("studcraft-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("pack.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        for (name, body) in [("icons/coin.svg", "<svg/>"), ("icons/readme.txt", "x"), ("__MACOSX/icons/._coin.svg", "junk"), ("gem.png", "png")] {
            z.start_file(name, opts).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let root = dir.join("packs");
        let pack = import_zip(&root, "Shop", &path).unwrap();
        assert_eq!(pack.icons, ["coin", "gem"]);
        let empty = dir.join("empty.zip");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&empty).unwrap());
        z.start_file("notes.txt", opts).unwrap();
        z.finish().unwrap();
        assert!(import_zip(&root, "Nothing", &empty).is_err());
        assert_eq!(icons::packs(&root).len(), 1, "no empty pack is left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_builtin_library_shows_as_a_pack_that_stays() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../icon-library");
        let lib = Library::load(&dir).unwrap();
        let card = builtin_card(&lib);
        assert!(card.built_in && card.id == icon_library::ID && card.name == "StudCraft built-in");
        assert_eq!(card.count, lib.icons.len());
        assert_eq!(card.preview.len(), PREVIEW, "a full preview grid");
        assert!(card.preview.iter().all(|i| i.url.starts_with("data:image/")));
        let mut packs: Vec<&str> = card.preview.iter().filter_map(|i| lib.get(&i.name)).map(|e| e.pack.as_str()).collect();
        packs.dedup();
        assert_eq!(packs.len(), lib.packs.len(), "the preview shows every pack of the library");
        assert!(icon_rename(icon_library::ID.into(), "Mine".into()).is_err());
        assert!(icon_delete(icon_library::ID.into()).is_err());
    }
}
