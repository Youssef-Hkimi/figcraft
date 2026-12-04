//! STUDCRAFT: StudCraft-owned (phase 5). Serves StudCraft's skills and rules as MCP resources, so
//! an agent finds them without knowing the `studcraft.skills.*` commands: `studcraft://skills`
//! (the list, frontmatter only), `studcraft://skill/{name}` and `studcraft://rule/{name}` (one
//! entry with its text). Both go through the backend, so they answer from the open window or the
//! headless session alike. Hooks: `resources.rs` (list, templates, read) and `server.rs`
//! (instructions). See STUDCRAFT.md.

use serde_json::{Value, json};

use crate::backend::Backend;
use crate::resources::ReadError;

pub const SKILLS_URI: &str = "studcraft://skills";
const SKILL_PREFIX: &str = "studcraft://skill/";
const RULE_PREFIX: &str = "studcraft://rule/";

/// A line for the server's instructions.
pub const INSTRUCTIONS: &str = " StudCraft (Roblox GUI): before designing, read studcraft://skills and each skill or rule that \
applies to `gui` (studcraft://skill/{name}, studcraft://rule/{name}); studcraft.home.instructions has the build, check and export loop.";

/// The list resource.
pub fn resources() -> Vec<Value> {
    vec![
        json!({"uri": SKILLS_URI, "name": "studcraft-skills", "title": "StudCraft skills and rules", "description": "The skills and rules StudCraft loaded from Markdown (name, description, kind, applies_to, version, enabled, example); read one with studcraft://skill/{name} or studcraft://rule/{name}.", "mimeType": "application/json"}),
    ]
}

/// The per-entry templates.
pub fn templates() -> Vec<Value> {
    vec![
        json!({"uriTemplate": "studcraft://skill/{name}", "name": "studcraft-skill", "title": "StudCraft skill", "description": "One skill's instructions (Markdown in `text`) and its reference file names.", "mimeType": "application/json"}),
        json!({"uriTemplate": "studcraft://rule/{name}", "name": "studcraft-rule", "title": "StudCraft rule", "description": "One rule's text (Markdown in `text`).", "mimeType": "application/json"}),
    ]
}

fn run(b: &mut dyn Backend, command: &str, params: Value) -> Result<Value, ReadError> {
    b.call("engine.execute", json!({"command": command, "params": params})).map_err(ReadError::Backend)
}

/// Read a StudCraft resource; `None` when `uri` isn't one.
pub fn read(b: &mut dyn Backend, uri: &str) -> Option<Result<Value, ReadError>> {
    if uri == SKILLS_URI {
        return Some(run(b, "studcraft.skills.list", json!({})));
    }
    let (kind, name) = match (uri.strip_prefix(SKILL_PREFIX), uri.strip_prefix(RULE_PREFIX)) {
        (Some(n), _) => ("skill", n),
        (_, Some(n)) => ("rule", n),
        _ => return None,
    };
    Some(match run(b, "studcraft.skills.get", json!({"name": name, "kind": kind})) {
        Err(ReadError::Backend(e)) if e.contains("no skill or rule named") => Err(ReadError::NotFound(uri.into())),
        other => other,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test programs find the repository's `skills/` and `rules/` from `target/` upwards.
    #[test]
    fn skills_list_and_one_skill_read_through_the_headless_backend() {
        let mut b = crate::headless::Headless::new();
        let Some(Ok(list)) = read(&mut b, SKILLS_URI) else { panic!("the list resource answers") };
        let name =
            list["items"].as_array().and_then(|i| i.iter().find(|e| e["kind"] == "skill")).and_then(|e| e["name"].as_str()).map(str::to_string);
        let Some(name) = name else { panic!("the repository ships an example skill: {list}") };
        let Some(Ok(skill)) = read(&mut b, &format!("{SKILL_PREFIX}{name}")) else { panic!("the skill resource answers") };
        assert!(skill["text"].as_str().is_some_and(|t| !t.is_empty()), "the skill's text comes back");
        assert!(matches!(read(&mut b, "studcraft://skill/no-such-skill"), Some(Err(ReadError::NotFound(_)))));
        assert!(read(&mut b, "figcraft://document").is_none(), "FigCraft's own resources aren't StudCraft's");
    }
}
