//! Loading skills (`skills/<name>/SKILL.md`) and rules (`rules/<name>.md`) from a root folder.
//! Only the frontmatter is kept; the text is read again from disk on request.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::frontmatter::{self, Value};

/// A skill or a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Skill,
    Rule,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "skill" => Some(Self::Skill),
            "rule" => Some(Self::Rule),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Skill => "skill",
            Self::Rule => "rule",
        }
    }
}

/// The frontmatter of one loaded skill or rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    pub description: String,
    pub kind: Kind,
    pub applies_to: Vec<String>,
    pub version: String,
    pub enabled: bool,
    /// Shipped as an example of the format, not real guidance.
    pub example: bool,
    /// Every agent building a GUI gets it, whatever its switch says ([`REQUIRED`]): it can't be
    /// turned off.
    pub required: bool,
    /// The file, relative to the library root (`skills/x/SKILL.md`), with `/` separators.
    pub file: String,
}

/// Everything loaded from one root, plus a warning for each file that was skipped.
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub root: Option<PathBuf>,
    pub entries: Vec<Entry>,
    pub warnings: Vec<String>,
}

/// The skill and rule on the size and position of GUIs: every agent building a GUI gets them.
pub const REQUIRED: &[(&str, Kind)] = &[("gui-position-and-size", Kind::Skill), ("gui-sizing-rules", Kind::Rule)];

const KNOWN_KEYS: &[&str] = &["name", "description", "kind", "applies_to", "version", "enabled", "example"];

impl Library {
    /// Loads `root/skills/*/SKILL.md` and `root/rules/*.md`. A broken file is skipped with a
    /// warning; a missing folder is simply empty.
    pub fn load(root: &Path) -> Self {
        let mut lib = Self { root: Some(root.to_path_buf()), ..Self::default() };
        for dir in sorted_children(&root.join("skills")).into_iter().filter(|p| p.is_dir()) {
            let Some(folder) = dir.file_name().and_then(|s| s.to_str()).map(str::to_string) else { continue };
            let file = dir.join("SKILL.md");
            if !file.is_file() {
                lib.warnings.push(format!("skills/{folder}: no SKILL.md, skipped"));
                continue;
            }
            lib.add(&file, &format!("skills/{folder}/SKILL.md"), Kind::Skill, &folder);
        }
        for file in sorted_children(&root.join("rules")) {
            if !file.is_file() || file.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Some(stem) = file_stem(&file) else { continue };
            lib.add(&file, &format!("rules/{stem}.md"), Kind::Rule, &stem);
        }
        for w in &lib.warnings {
            log::warn!("studcraft-skills: {w}");
        }
        lib
    }

    fn add(&mut self, path: &Path, rel: &str, kind: Kind, expected_name: &str) {
        let parsed = std::fs::read_to_string(path)
            .map_err(|e| format!("can't read it: {e}"))
            .and_then(|text| frontmatter::split(&text).map(|(f, _)| f))
            .and_then(|fields| entry_from(fields, kind, expected_name, rel, &mut self.warnings));
        match parsed {
            Ok(e) if self.find(&e.name, Some(kind)).is_some() => {
                self.warnings.push(format!("{rel}: a {} named `{}` is already loaded, skipped", kind.as_str(), e.name));
            }
            Ok(e) => self.entries.push(e),
            Err(why) => self.warnings.push(format!("{rel}: {why}, skipped")),
        }
    }

    /// The entry named `name` (of `kind`, when given; skills before rules otherwise).
    pub fn find(&self, name: &str, kind: Option<Kind>) -> Option<&Entry> {
        let of = |k: Kind| self.entries.iter().find(|e| e.name == name && e.kind == k);
        match kind {
            Some(k) => of(k),
            None => of(Kind::Skill).or_else(|| of(Kind::Rule)),
        }
    }

    /// The text after the frontmatter of `entry`, read from disk now.
    pub fn body(&self, entry: &Entry) -> Result<String, String> {
        let text = std::fs::read_to_string(self.path_of(&entry.file)?).map_err(|e| format!("can't read {}: {e}", entry.file))?;
        let (_, body) = frontmatter::split(&text).map_err(|e| format!("{}: {e}", entry.file))?;
        Ok(body.trim_start_matches(['\r', '\n']).to_string())
    }

    /// The names of a skill's optional `references/*.md` files (none for a rule).
    pub fn references(&self, entry: &Entry) -> Vec<String> {
        let Ok(dir) = self.references_dir(entry) else { return Vec::new() };
        sorted_children(&dir)
            .into_iter()
            .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md"))
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
            .collect()
    }

    /// The text of one of a skill's reference files, by file name (`notes.md`).
    pub fn reference(&self, entry: &Entry, name: &str) -> Result<String, String> {
        if !self.references(entry).iter().any(|r| r == name) {
            return Err(format!("`{}` has no reference `{name}`", entry.name));
        }
        std::fs::read_to_string(self.references_dir(entry)?.join(name)).map_err(|e| format!("can't read {name}: {e}"))
    }

    fn references_dir(&self, entry: &Entry) -> Result<PathBuf, String> {
        if entry.kind != Kind::Skill {
            return Err(format!("`{}` is a rule; rules have no references", entry.name));
        }
        self.path_of(&format!("skills/{}/references", entry.name))
    }

    fn path_of(&self, rel: &str) -> Result<PathBuf, String> {
        self.root.as_ref().map(|r| r.join(rel)).ok_or_else(|| "no skills folder was found".to_string())
    }
}

fn entry_from(fields: frontmatter::Fields, kind: Kind, expected_name: &str, rel: &str, warnings: &mut Vec<String>) -> Result<Entry, String> {
    let get = |k: &str| fields.iter().find(|(key, _)| key == k).map(|(_, v)| v);
    let text = |k: &str| match get(k) {
        Some(Value::Str(s)) if !s.trim().is_empty() => Ok(s.trim().to_string()),
        Some(_) => Err(format!("`{k}` must be text")),
        None => Err(format!("`{k}` is missing")),
    };
    let flag = |k: &str, default: bool| match get(k) {
        Some(Value::Bool(b)) => Ok(*b),
        None => Ok(default),
        Some(_) => Err(format!("`{k}` must be true or false")),
    };
    let name = text("name")?;
    if name != expected_name {
        return Err(format!("`name: {name}` must match its file or folder name `{expected_name}`"));
    }
    if !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') || name.len() > 64 {
        return Err(format!("`name: {name}` may use only a-z, 0-9 and `-` (64 at most)"));
    }
    let declared = text("kind")?;
    if Kind::parse(&declared) != Some(kind) {
        return Err(format!("`kind: {declared}` must be `{}` here", kind.as_str()));
    }
    let applies_to = match get("applies_to") {
        Some(Value::List(l)) => l.clone(),
        Some(Value::Str(s)) => vec![s.clone()],
        Some(Value::Bool(_)) => return Err("`applies_to` must be a list".into()),
        None => Vec::new(),
    };
    for (k, _) in &fields {
        if !KNOWN_KEYS.contains(&k.as_str()) {
            warnings.push(format!("{rel}: unknown field `{k}` ignored"));
        }
    }
    let required = REQUIRED.iter().any(|(n, k)| *n == name && *k == kind);
    Ok(Entry {
        description: text("description")?,
        version: text("version")?,
        // A required one is always on (its file may say otherwise from before).
        enabled: required || flag("enabled", true)?,
        example: flag("example", false)?,
        required,
        name,
        kind,
        applies_to,
        file: rel.to_string(),
    })
}

fn sorted_children(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect()).unwrap_or_default();
    v.sort();
    v
}

fn file_stem(p: &Path) -> Option<String> {
    p.file_stem().and_then(|s| s.to_str()).map(str::to_string)
}
