//! The open file as the interface shows it: its name, whether it has unsaved changes and a place on
//! disk, and how many files are open. Saving, opening and closing are engine commands
//! (`file.save`, `file.saveAs`, `file.open`, `file.close`); this only reports.

use serde::Serialize;

use crate::Bridge;

/// The active document, for the title, the unsaved dot and the files list.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct FileState {
    /// The document's id while the app runs (FigCraft's `uid`).
    pub uid: u64,
    pub name: String,
    /// Unsaved changes.
    pub unsaved: bool,
    /// Saved to disk before: Save writes there without asking.
    pub saved: bool,
    /// Its place among the open files, and how many there are.
    pub index: usize,
    pub count: usize,
    /// The page shown (its id).
    pub page: String,
}

impl Bridge {
    /// The active document, or `None` when no file is open.
    pub fn file(&self) -> Option<FileState> {
        let ds = self.session.ds().ok()?;
        Some(FileState {
            uid: ds.uid,
            name: ds.doc.name.clone(),
            unsaved: self.session.docs.iter().any(|d| d.uid == ds.uid && d.is_dirty()),
            saved: ds.path.is_some(),
            index: self.session.active,
            count: self.session.docs.len(),
            page: ds.page.to_string(),
        })
    }

    /// Whether any open file has unsaved changes (closing the app asks first).
    pub fn any_unsaved(&self) -> bool {
        self.session.docs.iter().any(|d| d.branch_of.is_none() && d.is_dirty())
    }

    /// The recent files (`file.openRecent`), newest first, `{files: [{path, name, exists}]}`, each
    /// named as StudCraft shows it: a StudCraft file by its name alone (`Shop`, not
    /// `Shop.studcraft`; files from before StudCraft had its own extension too). A file from before
    /// that was saved as a StudCraft file beside it is listed once, as the new file.
    pub fn recent_files(&mut self) -> Result<serde_json::Value, String> {
        use studcraft_core::format;
        let mut out = self.run("file.openRecent", &serde_json::json!({}))?;
        if let Some(files) = out["files"].as_array_mut() {
            let paths: std::collections::HashSet<String> = files.iter().filter_map(|f| f["path"].as_str().map(str::to_owned)).collect();
            files.retain(|f| {
                let path = std::path::Path::new(f["path"].as_str().unwrap_or_default());
                let old = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(format::OLD_EXTENSION));
                !(old && paths.contains(path.with_extension(format::EXTENSION).to_string_lossy().as_ref()))
            });
        }
        for f in out["files"].as_array_mut().into_iter().flatten() {
            let path = std::path::PathBuf::from(f["path"].as_str().unwrap_or_default());
            if path.extension().and_then(|e| e.to_str()).is_some_and(studcraft_core::format::is_design_file)
                && let Some(stem) = path.file_stem()
            {
                f["name"] = serde_json::json!(stem.to_string_lossy());
            }
        }
        Ok(out)
    }

    /// The active document's name as a StudCraft file (`<name>.studcraft`), for a Save as dialog.
    pub fn save_name(&self) -> String {
        let name = self.session.ds().map(|d| d.doc.name.trim().to_string()).unwrap_or_default();
        let name: String = name.chars().map(|c| if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') { '-' } else { c }).collect();
        format!("{}.{}", if name.is_empty() { "Untitled" } else { &name }, studcraft_core::format::EXTENSION)
    }
}
