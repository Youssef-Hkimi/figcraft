//! Home: where the project stands (the open file, its screens and pieces, skills and rules,
//! whether agents may use the window) and the instructions to hand an agent. v4's activity
//! timeline isn't built: FigCraft keeps no per-file log of what agents did (the UI says so).

use figcraft_doc::Document;
use serde_json::{Value, json};

use crate::{connections, gallery};

pub const SUMMARY_PARAMS: &str = "{}  where the project stands → {document: {name, pages, screens, components} | null, roblox, agents: {allowed}, skills: {skills, rules, examples, warnings, root}, sections: [{id, name, shown}]}";
pub const INSTRUCTIONS_PARAMS: &str = "{}  Markdown to paste into an agent's chat: how to connect to StudCraft over MCP, which skills and rules to read, and the build, check and export loop → {text}";

/// `studcraft.home.summary`; `doc` is the open file, if any.
pub fn summary(doc: Option<&Document>) -> Value {
    let document = doc.map(|d| {
        let (screens, components) = gallery::counts(d);
        let pages = d.pages.iter().filter(|p| !d.is_divider(**p)).count();
        json!({"name": d.name, "pages": pages, "screens": screens, "components": components})
    });
    let skills = studcraft_skills::with_library(|l| {
        let n = |k: studcraft_skills::Kind| l.entries.iter().filter(|e| e.kind == k && e.enabled).count();
        json!({
            "skills": n(studcraft_skills::Kind::Skill),
            "rules": n(studcraft_skills::Kind::Rule),
            "examples": l.entries.iter().filter(|e| e.example).count(),
            "warnings": l.warnings.len(),
            "root": l.root.as_ref().map(|r| r.display().to_string()),
        })
    });
    json!({
        "document": document,
        "roblox": studcraft_core::roblox_mode(),
        "agents": {"allowed": connections::agents_on()},
        "skills": skills,
        "sections": crate::list(),
    })
}

/// `studcraft.home.instructions`: what an agent needs to work in StudCraft.
pub fn instructions() -> String {
    let cli = connections::cli_path();
    let connect = cli.as_deref().map(connections::claude_command).unwrap_or_else(|| "claude mcp add studcraft -- <path to figcraft-cli.exe> mcp".into());
    let mut out = String::from(
        "# Working in StudCraft Beta\n\nStudCraft Beta is a Roblox GUI design app open on this PC. Design Roblox screens in it through its MCP server.\n\n## Connect\n",
    );
    out.push_str(&format!(
        "1. In StudCraft: Home sidebar > Connections > turn on \"Let AI agents use StudCraft\".\n2. Add the MCP server once: `{connect}`\n3. Check: the `agent_folders` tool answers, and `run_command` `studcraft.home.summary` names the open file.\n"
    ));
    out.push_str("\n## Read first\nList skills and rules (resource `studcraft://skills`, or `run_command` `studcraft.skills.list`) and read each one that applies to `gui` (`studcraft://skill/<name>`, `studcraft://rule/<name>`). Entries marked `example` show the format only.\n");
    let entries = studcraft_skills::with_library(|l| l.entries.iter().filter(|e| e.enabled && !e.example).map(|e| format!("- {} `{}`: {}", e.kind.as_str(), e.name, e.description)).collect::<Vec<_>>());
    if entries.is_empty() {
        out.push_str("(No skills or rules besides the examples are loaded yet.)\n");
    } else {
        out.push_str(&entries.join("\n"));
        out.push('\n');
    }
    out.push_str(
        "\n## Build, check, export\n1. One frame per screen and device: `studcraft.roblox.frame {device: pc|phone|console}`.\n2. Use the file's style (`studcraft.style.describe`).\n3. Check: `studcraft.roblox.check {id}`; fix every finding until `passed` is true.\n4. Export: `studcraft.export.roblox {id}` gives a Luau build script (`code`) and plugin JSON (`json`).\n",
    );
    out
}
