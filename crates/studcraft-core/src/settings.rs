//! `studcraft.toml`: which FigCraft and StudCraft features are hidden, and later switches.
//! A missing file means defaults (nothing hidden); a broken file warns and uses the defaults,
//! it never stops the app.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The file name looked up by [`find_file`].
pub const FILE_NAME: &str = "studcraft.toml";
/// Environment variable naming the settings file explicitly.
pub const ENV_VAR: &str = "STUDCRAFT_TOML";

/// Parsed `studcraft.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Feature or command ids to hide (`hidden = ["board", "proto"]`). Hidden, never deleted.
    #[serde(default)]
    pub hidden: Vec<String>,
    /// Roblox mode: the Design panel's device check and the Frame tool's Roblox devices. Off
    /// without a settings file, so FigCraft (and its own tests) stays as it is.
    #[serde(default)]
    pub roblox: bool,
}

impl Settings {
    /// Parses settings text; an error names what is wrong.
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// Loads `path`; a missing or broken file logs a warning and gives the defaults.
    pub fn load(path: &Path) -> Self {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                log::warn!("studcraft: can't read {}: {e}; using defaults", path.display());
                return Self::default();
            }
        };
        Self::parse(&text).unwrap_or_else(|e| {
            log::warn!("studcraft: {} is invalid, using defaults: {e}", path.display());
            Self::default()
        })
    }

    /// Whether the feature or command `id` is shown. An entry hides the id itself and every id
    /// under it (`"board"` hides `board.grid`).
    pub fn is_enabled(&self, id: &str) -> bool {
        !self.hidden.iter().any(|h| id == h || id.strip_prefix(h.as_str()).is_some_and(|rest| rest.starts_with('.')))
    }

    /// Hide `id` (adds it once) or show it again (removes the entry itself; a broader entry that
    /// hides it stays, so showing `board.grid` while `board` is hidden changes nothing).
    pub fn set_hidden(&mut self, id: &str, hidden: bool) {
        let id = id.trim();
        if id.is_empty() {
            return;
        }
        if hidden {
            if !self.hidden.iter().any(|h| h == id) {
                self.hidden.push(id.to_string());
            }
        } else {
            self.hidden.retain(|h| h != id);
        }
    }
}

/// Where `studcraft.toml` is: `$STUDCRAFT_TOML`, else the first `studcraft.toml` in the current
/// directory or in the executable's directory and its parents (a dev build in `target/release`
/// finds the repository's copy). `None` when there is none.
pub fn find_file() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(ENV_VAR) {
        return Some(PathBuf::from(p));
    }
    // A test program (`target/<profile>/deps/`, or `…/build/<crate>/<hash>/out/` with cargo's
    // newer layout) tests FigCraft as it is: the repository's Roblox mode would hide what
    // FigCraft's own UI tests click. `$STUDCRAFT_TOML` still applies.
    if std::env::current_exe().ok().and_then(|e| e.parent().and_then(|d| d.file_name()).map(|n| n == "deps" || n == "out")).unwrap_or(false) {
        return None;
    }
    search_roots().into_iter().map(|d| d.join(FILE_NAME)).find(|p| p.is_file())
}

/// The folders StudCraft looks in for its files (settings, `skills/`, `rules/`): the current
/// directory, then the executable's directory and its ancestors.
pub fn search_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        // macOS only: a Mac app keeps its files in `Contents/Resources`, beside the program's
        // `Contents/MacOS` folder.
        #[cfg(target_os = "macos")]
        roots.extend(mac_resources(&exe));
        roots.extend(exe.ancestors().skip(1).map(Path::to_path_buf));
    }
    roots
}

/// macOS only: the app's `Contents/Resources` folder, for a program in `Contents/MacOS`.
#[cfg(target_os = "macos")]
fn mac_resources(exe: &Path) -> Option<PathBuf> {
    let contents = exe.parent().filter(|d| d.file_name().is_some_and(|n| n == "MacOS"))?.parent()?;
    Some(contents.join("Resources"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// macOS only: the app's files are found in `Contents/Resources`, and only for a program
    /// inside an app's `Contents/MacOS`.
    #[cfg(target_os = "macos")]
    #[test]
    fn mac_app_files_are_in_resources() {
        let exe = Path::new("/Applications/StudCraft Beta.app/Contents/MacOS/StudCraft");
        assert_eq!(mac_resources(exe), Some(PathBuf::from("/Applications/StudCraft Beta.app/Contents/Resources")));
        assert_eq!(mac_resources(Path::new("/repo/target/release/studcraft-app")), None);
    }

    #[test]
    fn hidden_entry_hides_itself_and_children_only() {
        let s = Settings::parse(r#"hidden = ["board"]"#).unwrap();
        assert!(!s.is_enabled("board"));
        assert!(!s.is_enabled("board.grid"));
        assert!(s.is_enabled("boardroom"));
        assert!(s.is_enabled("layout.grid"));
    }

    #[test]
    fn empty_file_hides_nothing() {
        let s = Settings::parse("").unwrap();
        assert!(s.hidden.is_empty());
        assert!(s.is_enabled("anything"));
    }

    #[test]
    fn broken_file_is_an_error_not_a_crash() {
        assert!(Settings::parse("hidden = [unclosed").is_err());
        assert!(Settings::parse("hiden = []").is_err(), "a misspelt key is refused");
    }

    #[test]
    fn missing_file_loads_defaults() {
        let s = Settings::load(Path::new("this/file/does/not/exist/studcraft.toml"));
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn repository_settings_file_parses() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(FILE_NAME);
        let text = std::fs::read_to_string(path).unwrap();
        assert!(Settings::parse(&text).is_ok());
    }
}
