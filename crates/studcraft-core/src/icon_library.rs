//! StudCraft's built-in icon library: icons shipped with the app (the `icon-library` folder beside
//! it, built by `apps/studcraft/tools/icon-library.mjs`), described by `catalog.json` (id, name,
//! pack, category, tags, size, format per icon). It works offline and can't be deleted. Agents
//! search the catalog by words ([`Library::search`]) and get a short list of names and ids; an
//! icon's file is read only when it is used.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};

use crate::icons::Kind;

/// The library's pack id wherever packs are listed (never a person's pack id: `icons::create`
/// skips it).
pub const ID: &str = "builtin";
/// Its name in the app.
pub const NAME: &str = "StudCraft built-in";
/// The folder it ships in, beside the app.
pub const DIR: &str = "icon-library";
/// The catalog file in that folder.
pub const CATALOG: &str = "catalog.json";

/// One icon of the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// `<pack>/<icon>`: also its file, `<id>.<format>`, in the library folder.
    pub id: String,
    pub name: String,
    /// The pack's display name.
    pub pack: String,
    /// General, Currency, Cursors or Keyboard and controls.
    pub category: String,
    pub tags: Vec<String>,
    /// `"<width>x<height>"` in pixels.
    pub size: Option<String>,
    /// `svg` or `png`.
    pub format: String,
}

/// A pack inside the library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub count: usize,
}

#[derive(Deserialize)]
struct CatalogFile {
    packs: Vec<PackInfo>,
    icons: Vec<Entry>,
}

#[derive(Debug, Clone)]
pub struct Library {
    dir: PathBuf,
    pub packs: Vec<PackInfo>,
    pub icons: Vec<Entry>,
}

/// Words that mean the same in a search (a query word also finds icons tagged with these).
const SYNONYMS: &[(&str, &[&str])] = &[
    ("close", &["x", "cross", "exit"]),
    ("exit", &["x", "close"]),
    ("settings", &["gear", "cog", "options"]),
    ("options", &["settings", "gear"]),
    ("money", &["cash", "coin", "currency", "banknote"]),
    ("currency", &["coin", "cash", "robux"]),
    ("gold", &["golden"]),
    ("shop", &["store", "cart", "bag", "shopping"]),
    ("store", &["shop", "shopping"]),
    ("buy", &["shop", "cart", "shopping"]),
    ("gem", &["diamond", "crystal"]),
    ("health", &["heart"]),
    ("life", &["heart"]),
    ("delete", &["trash"]),
    ("remove", &["trash", "minus"]),
    ("add", &["plus"]),
    ("search", &["magnifying"]),
    ("locked", &["lock"]),
    ("back", &["arrow", "left"]),
    ("level", &["upgrade", "star"]),
    ("reward", &["gift", "chest", "trophy"]),
    ("inventory", &["backpack", "bag"]),
    ("friends", &["friend", "player"]),
    ("check", &["checkmark", "verify"]),
    ("ok", &["checkmark"]),
    ("info", &["information"]),
    ("help", &["question"]),
    ("sound", &["music"]),
    ("mouse", &["click"]),
    ("controller", &["gamepad"]),
];

/// A word as searched: lower case, a plural's last `s` dropped ("coins" finds "coin").
fn norm(word: &str) -> String {
    let w = word.to_lowercase();
    if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") { w[..w.len() - 1].to_owned() } else { w }
}

/// The words of a name or query.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(norm).collect()
}

/// How well one query word matches an icon's words: 3 the same, 2 the start of one, 1 a synonym.
fn word_score(q: &str, icon_words: &[String]) -> u32 {
    if icon_words.iter().any(|w| w == q) {
        return 3;
    }
    if q.len() >= 2 && icon_words.iter().any(|w| w.starts_with(q)) {
        return 2;
    }
    let same = SYNONYMS.iter().filter(|(k, _)| norm(k) == q).flat_map(|(_, v)| v.iter()).map(|s| norm(s));
    if same.into_iter().any(|s| icon_words.contains(&s)) { 1 } else { 0 }
}

impl Library {
    /// Read `dir/catalog.json`. Icons whose id isn't a plain `<pack>/<icon>` are left out.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(dir.join(CATALOG)).map_err(|e| format!("can't read the built-in icon catalog: {e}"))?;
        let file: CatalogFile = serde_json::from_str(&text).map_err(|e| format!("the built-in icon catalog is damaged: {e}"))?;
        let icons = file.icons.into_iter().filter(|e| valid_id(&e.id) && Kind::of(Path::new(&format!("x.{}", e.format))).is_some()).collect();
        Ok(Self { dir: dir.to_path_buf(), packs: file.packs, icons })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.icons.iter().find(|e| e.id == id)
    }

    /// The file of icon `id` (only ids in the catalog, so never a path from outside).
    pub fn file(&self, id: &str) -> Option<(PathBuf, Kind)> {
        let e = self.get(id)?;
        let path = self.dir.join(format!("{}.{}", e.id, e.format));
        Kind::of(&path).map(|k| (path, k))
    }

    /// Icons matching every word of `query` (name, tags and category; a plural, the start of
    /// a word or a common synonym counts), best first, at most `limit`; and how many matched.
    /// An empty query matches nothing (the library is too large to list).
    pub fn search(&self, query: &str, limit: usize) -> (Vec<&Entry>, usize) {
        let q = words(query);
        if q.is_empty() {
            return (Vec::new(), 0);
        }
        let mut hits: Vec<(u32, &Entry)> = self
            .icons
            .iter()
            .filter_map(|e| {
                let mut all = words(&e.name);
                all.extend(e.tags.iter().flat_map(|t| words(t)));
                all.extend(words(&e.category));
                let name = words(&e.name);
                let mut total = 0;
                for w in &q {
                    let s = word_score(w, &all);
                    if s == 0 {
                        return None;
                    }
                    // A word of the icon's own name counts more than a folder's or a pack's.
                    total += s + u32::from(name.contains(w));
                }
                Some((total, e))
            })
            .collect();
        let count = hits.len();
        hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.name.len().cmp(&b.1.name.len())).then(a.1.name.cmp(&b.1.name)));
        (hits.into_iter().take(limit).map(|(_, e)| e).collect(), count)
    }

    /// A few icons of every pack, for a preview grid (`per` each, at most `max`).
    pub fn sample(&self, per: usize, max: usize) -> Vec<&Entry> {
        let mut out = Vec::new();
        for p in &self.packs {
            out.extend(self.icons.iter().filter(|e| e.pack == p.name).step_by((p.count / per.max(1)).max(1)).take(per));
        }
        out.truncate(max);
        out
    }
}

/// `<pack>/<icon>`, both of lower-case letters, digits and dashes.
fn valid_id(id: &str) -> bool {
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    matches!(id.split_once('/'), Some((a, b)) if ok(a) && ok(b))
}

static LIBRARY: RwLock<Option<Arc<Library>>> = RwLock::new(None);

/// Use the library in `dir` (the app sets nothing: [`library`] looks beside it).
pub fn set_dir(dir: &Path) -> Result<Arc<Library>, String> {
    let lib = Arc::new(Library::load(dir)?);
    if let Ok(mut l) = LIBRARY.write() {
        *l = Some(lib.clone());
    }
    Ok(lib)
}

/// The built-in library: loaded once from the first `icon-library` folder found beside the app
/// (the install folder, or a parent folder of the program while developing).
pub fn library() -> Option<Arc<Library>> {
    if let Some(lib) = LIBRARY.read().ok().and_then(|l| l.clone()) {
        return Some(lib);
    }
    let dir = crate::settings::search_roots().into_iter().map(|r| r.join(DIR)).find(|d| d.join(CATALOG).is_file())?;
    match set_dir(&dir) {
        Ok(lib) => Some(lib),
        Err(e) => {
            log::warn!("studcraft: {e}");
            None
        }
    }
}
