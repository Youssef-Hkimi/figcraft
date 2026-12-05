//! StudCraft skills and rules: Markdown files with frontmatter that agents read through the
//! `studcraft.skills.*` commands. Adding one needs no code change:
//!
//! ```text
//! skills/<name>/SKILL.md        frontmatter + instructions
//! skills/<name>/references/     optional extra .md, read only on request
//! rules/<name>.md               frontmatter + rule text
//! ```
//!
//! The library loads at startup ([`init`]); a changed file is picked up by
//! `studcraft.skills.reload` (phase 1 has no file watcher). A broken file warns and is skipped.

pub mod commands;
pub mod frontmatter;
pub mod library;

use std::path::PathBuf;
use std::sync::{PoisonError, RwLock};

pub use library::{Entry, Kind, Library};

/// Environment variable naming the folder that holds `skills/` and `rules/`.
pub const ENV_VAR: &str = "STUDCRAFT_SKILLS_ROOT";

static LIBRARY: RwLock<Option<Library>> = RwLock::new(None);

/// The folder holding `skills/` and `rules/`: `$STUDCRAFT_SKILLS_ROOT`, else the first of
/// StudCraft's search roots (the current directory, then the executable's folder and its
/// parents) that has either.
pub fn find_root() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(ENV_VAR) {
        return Some(PathBuf::from(p));
    }
    studcraft_core::settings::search_roots().into_iter().find(|d| d.join("skills").is_dir() || d.join("rules").is_dir())
}

/// Loads the library from [`find_root`] (again, if it was loaded) and returns how many entries
/// and warnings it has.
pub fn init() -> (usize, usize) {
    let lib = find_root().map(|r| Library::load(&r)).unwrap_or_else(|| {
        log::info!("studcraft-skills: no skills/ or rules/ folder found");
        Library::default()
    });
    let counts = (lib.entries.len(), lib.warnings.len());
    log::info!("studcraft-skills: {} skill(s) and rule(s) loaded, {} warning(s)", counts.0, counts.1);
    *LIBRARY.write().unwrap_or_else(PoisonError::into_inner) = Some(lib);
    counts
}

/// Runs `f` on the loaded library, loading it first if [`init`] hasn't run (headless use).
pub fn with_library<T>(f: impl FnOnce(&Library) -> T) -> T {
    let loaded = LIBRARY.read().unwrap_or_else(PoisonError::into_inner).is_some();
    if !loaded {
        init();
    }
    let guard = LIBRARY.read().unwrap_or_else(PoisonError::into_inner);
    match guard.as_ref() {
        Some(lib) => f(lib),
        None => f(&Library::default()),
    }
}

/// Turn the skill or rule `name` (of `kind`, when two share a name) on or off: its file's
/// frontmatter gets `enabled: true|false`, then the library loads again.
pub fn set_enabled(name: &str, kind: Option<library::Kind>, on: bool) -> Result<(), String> {
    let path = with_library(|lib| {
        let entry = lib.find(name, kind).ok_or_else(|| format!("there is no skill or rule `{name}`"))?;
        if entry.required && !on {
            return Err(format!("`{name}` is always on: every agent building a GUI needs it"));
        }
        let root = lib.root.clone().ok_or("no skills folder is loaded")?;
        Ok::<_, String>(root.join(&entry.file))
    })?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    let next = frontmatter::with_field(&text, "enabled", if on { "true" } else { "false" })?;
    std::fs::write(&path, next).map_err(|e| format!("can't write {}: {e}", path.display()))?;
    init();
    Ok(())
}
