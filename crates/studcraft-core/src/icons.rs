//! Custom icon packs: folders of SVG and PNG icons the person imported (a folder, a zip or single
//! files), kept in the app's settings folder as `icon-packs/<id>/` with `pack.json` (`{"name"}`).
//! An icon's name is its file name without the extension. Each project turns packs off in its file
//! (the document's `studcraft` map, [`OFF_KEY`]); a pack is on unless turned off. Agents list and
//! place the icons of the packs that are on (`studcraft.icons.*`), so they use real icons.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};

/// The key in the document's `studcraft` map: the packs this project turned off (`"id1,id2"`).
pub const OFF_KEY: &str = "iconPacksOff";
/// The file naming a pack, in its folder.
const META: &str = "pack.json";
/// At most this many icons are copied in one import.
pub const MAX_ICONS: usize = 5000;
/// An icon file larger than this is skipped (icons are small).
pub const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;

static ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Where packs live (the app sets it at start: `<settings folder>/icon-packs`).
pub fn set_root(dir: PathBuf) {
    if let Ok(mut r) = ROOT.write() {
        *r = Some(dir);
    }
}

pub fn root() -> Option<PathBuf> {
    ROOT.read().ok().and_then(|r| r.clone())
}

/// An icon's kind, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Svg,
    Png,
}

impl Kind {
    pub fn of(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        if ext.eq_ignore_ascii_case("svg") {
            Some(Self::Svg)
        } else if ext.eq_ignore_ascii_case("png") {
            Some(Self::Png)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pack {
    pub id: String,
    pub name: String,
    /// Icon names, sorted.
    pub icons: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Meta {
    name: String,
}

/// Every pack under `root`, sorted by name. A folder without a readable `pack.json` is skipped.
pub fn packs(root: &Path) -> Vec<Pack> {
    let Ok(list) = std::fs::read_dir(root) else { return Vec::new() };
    let mut out: Vec<Pack> = list.flatten().filter(|e| e.path().is_dir()).filter_map(|e| read_pack(&e.path())).collect();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.id.cmp(&b.id)));
    out
}

fn read_pack(dir: &Path) -> Option<Pack> {
    let meta: Meta = serde_json::from_str(&std::fs::read_to_string(dir.join(META)).ok()?).ok()?;
    let id = dir.file_name()?.to_str()?.to_owned();
    let mut icons: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| Kind::of(p).is_some())
        .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
        .collect();
    icons.sort_by_key(|n| n.to_lowercase());
    icons.dedup();
    Some(Pack { id, name: meta.name, icons })
}

pub fn pack(root: &Path, id: &str) -> Option<Pack> {
    valid_id(id).then(|| read_pack(&root.join(id))).flatten()
}

/// An id is one folder name of letters, digits and dashes (never a path).
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// A pack's name, tidied: trimmed, at most 60 characters, never empty.
fn tidy_name(name: &str) -> Result<String, String> {
    let name: String = name.trim().chars().take(60).collect();
    if name.is_empty() { Err("give the pack a name".into()) } else { Ok(name) }
}

/// An empty new pack called `name`; its id comes from the name.
pub fn create(root: &Path, name: &str) -> Result<Pack, String> {
    let name = tidy_name(name)?;
    let base: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let base = base.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let base = if base.is_empty() { "pack".to_owned() } else { base.chars().take(40).collect() };
    // The built-in library's id is never a person's pack.
    let free = |id: &String| !root.join(id).exists() && id != crate::icon_library::ID;
    let id = std::iter::once(base.clone()).chain((2..).map(|n| format!("{base}-{n}"))).find(free).unwrap_or(base);
    let dir = root.join(&id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    write_meta(&dir, &name)?;
    Ok(Pack { id, name, icons: Vec::new() })
}

fn write_meta(dir: &Path, name: &str) -> Result<(), String> {
    let text = serde_json::to_string(&Meta { name: name.to_owned() }).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(META), text).map_err(|e| format!("can't write the pack's name: {e}"))
}

/// Add one icon to pack `id` as `file_name` (its stem is the icon's name; a taken name gets " 2").
/// Only SVG and PNG; `false` when the file was skipped.
pub fn add(root: &Path, id: &str, file_name: &str, bytes: &[u8]) -> Result<bool, String> {
    let given = Path::new(file_name);
    let (Some(kind), Some(stem)) = (Kind::of(given), given.file_stem().and_then(|s| s.to_str())) else { return Ok(false) };
    // Mac junk beside the real files (`._coin.png` holds no picture).
    if stem.starts_with("._") || stem.starts_with('.') {
        return Ok(false);
    }
    if bytes.len() as u64 > MAX_ICON_BYTES || !valid_id(id) {
        return Ok(false);
    }
    let stem: String = stem.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')).collect();
    let stem = if stem.trim().is_empty() { "icon".to_owned() } else { stem.trim().to_owned() };
    let ext = match kind {
        Kind::Svg => "svg",
        Kind::Png => "png",
    };
    let dir = root.join(id);
    let taken = |name: &str| ["svg", "png"].iter().any(|e| dir.join(format!("{name}.{e}")).exists());
    let name = std::iter::once(stem.clone()).chain((2..).map(|n| format!("{stem} {n}"))).find(|n| !taken(n)).unwrap_or(stem);
    std::fs::write(dir.join(format!("{name}.{ext}")), bytes).map_err(|e| format!("can't copy {file_name}: {e}"))?;
    Ok(true)
}

/// Import `files` (and the SVG and PNG files inside folders among them, three levels deep) into a
/// new pack called `name`. Refused when nothing could be imported (the pack isn't kept then).
pub fn import(root: &Path, name: &str, files: &[PathBuf]) -> Result<Pack, String> {
    let mut found = Vec::new();
    for f in files {
        collect(f, 0, &mut found);
    }
    let pack = create(root, name)?;
    let mut added = 0;
    for f in found.iter().take(MAX_ICONS) {
        let Ok(bytes) = std::fs::read(f) else { continue };
        let file_name = f.file_name().and_then(|n| n.to_str()).unwrap_or("icon.svg");
        if add(root, &pack.id, file_name, &bytes)? {
            added += 1;
        }
    }
    if added == 0 {
        let _ = std::fs::remove_dir_all(root.join(&pack.id));
        return Err("no SVG or PNG icons were found there".into());
    }
    read_pack(&root.join(&pack.id)).ok_or_else(|| "the pack couldn't be read back".into())
}

fn collect(path: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if out.len() >= MAX_ICONS {
        return;
    }
    if path.is_dir() {
        if depth > 3 {
            return;
        }
        let Ok(list) = std::fs::read_dir(path) else { return };
        let mut entries: Vec<PathBuf> = list.flatten().map(|e| e.path()).collect();
        entries.sort();
        for e in entries {
            collect(&e, depth + 1, out);
        }
    } else if Kind::of(path).is_some() && std::fs::metadata(path).is_ok_and(|m| m.len() <= MAX_ICON_BYTES) {
        out.push(path.to_path_buf());
    }
}

pub fn rename(root: &Path, id: &str, name: &str) -> Result<Pack, String> {
    let dir = root.join(id);
    if !valid_id(id) || read_pack(&dir).is_none() {
        return Err(format!("there is no icon pack `{id}`"));
    }
    write_meta(&dir, &tidy_name(name)?)?;
    read_pack(&dir).ok_or_else(|| "the pack couldn't be read back".into())
}

pub fn delete(root: &Path, id: &str) -> Result<(), String> {
    let dir = root.join(id);
    if !valid_id(id) || read_pack(&dir).is_none() {
        return Err(format!("there is no icon pack `{id}`"));
    }
    std::fs::remove_dir_all(&dir).map_err(|e| format!("can't delete the pack: {e}"))
}

/// The file of icon `name` in pack `id`.
pub fn file(root: &Path, id: &str, name: &str) -> Result<(PathBuf, Kind), String> {
    if !valid_id(id) || name.contains(['/', '\\']) || name.contains("..") {
        return Err(format!("there is no icon `{name}` in `{id}`"));
    }
    ["svg", "png"]
        .iter()
        .map(|e| root.join(id).join(format!("{name}.{e}")))
        .find(|p| p.is_file())
        .and_then(|p| Kind::of(&p).map(|k| (p, k)))
        .ok_or_else(|| format!("there is no icon `{name}` in `{id}`"))
}

/// Icons whose name contains every word of `query` (any case), from `packs`, at most `limit`.
pub fn search<'a>(packs: &'a [Pack], query: &str, limit: usize) -> Vec<(&'a Pack, &'a str)> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    packs
        .iter()
        .flat_map(|p| p.icons.iter().map(move |i| (p, i.as_str())))
        .filter(|(_, name)| {
            let name = name.to_lowercase().replace(['-', '_'], " ");
            words.iter().all(|w| name.contains(w.as_str()))
        })
        .take(limit)
        .collect()
}

/// The packs a project turned off, from its stored text.
pub fn off(stored: Option<&str>) -> Vec<String> {
    stored.map(|t| t.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect()).unwrap_or_default()
}

/// What to store after turning pack `id` on or off; `None`: nothing is off.
pub fn store_off(stored: Option<&str>, id: &str, on: bool) -> Option<String> {
    let mut list = off(stored);
    list.retain(|x| x != id);
    if !on {
        list.push(id.to_owned());
    }
    list.sort();
    (!list.is_empty()).then(|| list.join(","))
}

/// The key in the document's `studcraft` map: where this project's icons come from ([`Source`]).
/// Missing: nobody chose yet (agents then ask the person, see [`ASK`]).
pub const SOURCE_KEY: &str = "iconSource";

/// What agents ask the person the first time they build a GUI in a project without a choice.
pub const ASK: &str = "Do you have your own icon pack for this game? Uploading it is recommended so the GUI matches your game. Otherwise I'll use StudCraft's built-in icons.";

/// Where a project's icons come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The person's own icon packs only.
    Mine,
    /// StudCraft's built-in library only.
    Builtin,
    /// The person's packs first, the built-in library when nothing fits.
    Both,
}

impl Source {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "mine" => Some(Self::Mine),
            "builtin" => Some(Self::Builtin),
            "both" => Some(Self::Both),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Builtin => "builtin",
            Self::Both => "both",
        }
    }

    pub fn uses_mine(self) -> bool {
        matches!(self, Self::Mine | Self::Both)
    }

    pub fn uses_builtin(self) -> bool {
        matches!(self, Self::Builtin | Self::Both)
    }

    /// The source chosen in a project's stored text (`None`: not chosen yet).
    pub fn stored(stored: Option<&str>) -> Option<Self> {
        stored.and_then(Self::parse)
    }

    /// The source in use: the chosen one, or both until someone chooses.
    pub fn in_use(stored: Option<&str>) -> Self {
        Self::stored(stored).unwrap_or(Self::Both)
    }

    /// After turning the built-in library on or off (the person's packs stay as they were).
    pub fn with_builtin(self, on: bool) -> Self {
        match (on, self.uses_mine()) {
            (true, true) => Self::Both,
            (true, false) => Self::Builtin,
            (false, _) => Self::Mine,
        }
    }

    /// After turning one of the person's packs on: they are used again.
    pub fn with_mine(self) -> Self {
        if self.uses_builtin() { Self::Both } else { Self::Mine }
    }
}
