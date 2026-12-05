//! What the `studcraft.skills.*` commands do, as JSON in and out. The engine registers them
//! (`crates/engine/src/studcraft.rs`); the `*_in` forms take a library, for tests.

use serde_json::{Value, json};

use crate::{Kind, Library, with_library};

/// Params doc of `studcraft.skills.list`.
pub const LIST_PARAMS: &str = "{kind? (skill|rule), applies_to?, include_disabled?}  the skills and rules the app loaded, frontmatter only (studcraft.skills.get gives the text) → {root, items: [{name, description, kind, applies_to, version, enabled, example, file}], warnings}";
/// Params doc of `studcraft.skills.get`.
pub const GET_PARAMS: &str = "{name, kind? (skill|rule), reference?}  one skill or rule with its full text and the names of its reference files; with `reference` (a file name from `references`), that file's text instead → {name, kind, ..., text, references}";
/// Params doc of `studcraft.skills.reload`.
pub const RELOAD_PARAMS: &str = "{}  read the skills/ and rules/ folders again (after adding or changing a file) → {loaded, warnings}";
/// Params doc of `studcraft.agent.instructions`.
pub const INSTRUCTIONS_PARAMS: &str = "{}  how to work in StudCraft (call it once, first): the build, check and export loop, and the full text of every skill and rule for Roblox GUI → {text (Markdown), skills: [name], rules: [name]}";

/// What an agent reads first: the build, check and export loop.
pub const INSTRUCTIONS: &str = include_str!("instructions.md");

pub fn list(params: &Value) -> Result<Value, String> {
    with_library(|lib| list_in(lib, params))
}

pub fn get(params: &Value) -> Result<Value, String> {
    with_library(|lib| get_in(lib, params))
}

pub fn reload(params: &Value) -> Result<Value, String> {
    no_params(params)?;
    crate::init();
    with_library(|lib| Ok(json!({ "loaded": lib.entries.len(), "warnings": lib.warnings })))
}

pub fn instructions(params: &Value) -> Result<Value, String> {
    with_library(|lib| instructions_in(lib, params))
}

/// [`INSTRUCTIONS`], then the full text of every skill and rule on for `gui` (examples left out),
/// each once and the required sizing ones (`library::REQUIRED`) first: one call gives an agent
/// everything, instead of a read per file.
pub fn instructions_in(lib: &Library, params: &Value) -> Result<Value, String> {
    no_params(params)?;
    let gui = |k: Kind| -> Vec<&crate::Entry> {
        lib.entries.iter().filter(|e| e.enabled && !e.example && e.kind == k && e.applies_to.iter().any(|a| a == "gui")).collect()
    };
    let names = |k: Kind| -> Vec<&str> { gui(k).iter().map(|e| e.name.as_str()).collect() };
    let mut text = format!(
        "{INSTRUCTIONS}
## Skills and rules for Roblox GUI: follow all of them
"
    );
    let mut copied: Vec<(&str, Kind)> = Vec::new();
    for (name, kind) in crate::library::REQUIRED {
        match lib.find(name, Some(*kind)).map(|e| lib.body(e)) {
            Some(Ok(body)) => {
                text.push_str(&section(name, *kind, &body));
                copied.push((name, *kind));
            }
            _ => text.push_str(&format!(
                "
`{name}` is missing from the {} folder: size panels with Scale, a maximum size and an aspect-ratio lock, and run studcraft.roblox.check.
",
                if *kind == Kind::Skill { "skills" } else { "rules" }
            )),
        }
    }
    for e in gui(Kind::Rule).into_iter().chain(gui(Kind::Skill)) {
        if copied.iter().any(|(n, k)| *n == e.name && *k == e.kind) {
            continue;
        }
        if let Ok(body) = lib.body(e) {
            text.push_str(&section(&e.name, e.kind, &body));
        }
    }
    Ok(json!({ "text": text, "skills": names(Kind::Skill), "rules": names(Kind::Rule) }))
}

fn section(name: &str, kind: Kind, body: &str) -> String {
    format!(
        "
### {} `{name}`

{}
",
        if kind == Kind::Skill { "Skill" } else { "Rule" },
        body.trim()
    )
}

pub fn list_in(lib: &Library, params: &Value) -> Result<Value, String> {
    let p = object(params)?;
    let kind = kind_param(&p)?;
    let applies_to = match p.get("applies_to") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.as_str()),
        Some(_) => return Err("`applies_to` must be text (`gui`)".into()),
    };
    let include_disabled = match p.get("include_disabled") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("`include_disabled` must be true or false".into()),
    };
    let items: Vec<&crate::Entry> = lib
        .entries
        .iter()
        .filter(|e| include_disabled || e.enabled)
        .filter(|e| kind.is_none_or(|k| e.kind == k))
        .filter(|e| applies_to.is_none_or(|a| e.applies_to.iter().any(|x| x == a)))
        .collect();
    let root = lib.root.as_ref().map(|r| r.display().to_string());
    Ok(json!({ "root": root, "items": items, "warnings": lib.warnings }))
}

pub fn get_in(lib: &Library, params: &Value) -> Result<Value, String> {
    let p = object(params)?;
    let Some(name) = p.get("name").and_then(Value::as_str) else {
        return Err("`name` is required (from studcraft.skills.list)".into());
    };
    let kind = kind_param(&p)?;
    let Some(entry) = lib.find(name, kind) else {
        return Err(format!("no skill or rule named `{name}` (see studcraft.skills.list)"));
    };
    match p.get("reference") {
        None | Some(Value::Null) => {}
        Some(Value::String(r)) => {
            let text = lib.reference(entry, r)?;
            return Ok(json!({ "name": entry.name, "kind": entry.kind, "reference": r, "text": text }));
        }
        Some(_) => return Err("`reference` must be a file name".into()),
    }
    let mut out = serde_json::to_value(entry).map_err(|e| e.to_string())?;
    if let Some(o) = out.as_object_mut() {
        o.insert("text".into(), Value::String(lib.body(entry)?));
        o.insert("references".into(), json!(lib.references(entry)));
    }
    Ok(out)
}

fn object(params: &Value) -> Result<serde_json::Map<String, Value>, String> {
    match params {
        Value::Null => Ok(serde_json::Map::new()),
        Value::Object(o) => Ok(o.clone()),
        _ => Err("params must be an object".into()),
    }
}

fn no_params(params: &Value) -> Result<(), String> {
    if object(params)?.is_empty() { Ok(()) } else { Err("takes no parameters".into()) }
}

fn kind_param(p: &serde_json::Map<String, Value>) -> Result<Option<Kind>, String> {
    match p.get("kind") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Kind::parse(s).map(Some).ok_or_else(|| format!("`kind` must be skill or rule, not `{s}`")),
        Some(_) => Err("`kind` must be skill or rule".into()),
    }
}
