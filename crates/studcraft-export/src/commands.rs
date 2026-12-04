//! What the `studcraft.export.roblox` command does, as JSON in and out. The engine registers it
//! (`crates/engine/src/studcraft.rs`) and picks the layer (`id`, else the selection).

use figcraft_doc::{Document, NodeId};
use serde_json::{Value, json};

use crate::{Options, export, json as json_out, luau};

/// Params doc of `studcraft.export.roblox`.
pub const ROBLOX_PARAMS: &str = "{id? (a frame; default the selection), format?: luau|json|both (default both), assets?: {imageHash: \"rbxassetid://N\" or N} (Roblox ids for image fills), gui? (ScreenGui name, default the frame's name + Gui)}  the frame as Roblox GUI objects: `code` is a Luau script that builds it in StarterGui (Studio command bar or the Roblox Studio MCP execute_luau), `json` is the file the StudCraft Studio plugin imports → {gui, objects, code?, json?, warnings}";

/// Run the export of layer `id` with the command's params (everything but `id`).
pub fn roblox(doc: &Document, id: NodeId, params: &Value) -> Result<Value, String> {
    let p = match params {
        Value::Null => serde_json::Map::new(),
        Value::Object(m) => m.clone(),
        _ => return Err("params must be an object".into()),
    };
    for key in p.keys() {
        if !matches!(key.as_str(), "id" | "ids" | "format" | "assets" | "gui") {
            return Err(format!("unknown parameter `{key}`"));
        }
    }
    let (want_luau, want_json) = match p.get("format").and_then(Value::as_str) {
        None | Some("both") => (true, true),
        Some("luau") => (true, false),
        Some("json") => (false, true),
        Some(other) => return Err(format!("format: luau|json|both, not `{other}`")),
    };
    if p.get("format").is_some_and(|f| !f.is_string()) {
        return Err("format: luau|json|both".into());
    }
    let mut opts = Options::default();
    match p.get("assets") {
        None | Some(Value::Null) => {}
        Some(Value::Object(m)) => {
            for (hash, v) in m {
                let id = match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => return Err(format!("assets.{hash}: an asset id (\"rbxassetid://N\" or a number)")),
                };
                opts.assets.insert(hash.clone(), id);
            }
        }
        Some(_) => return Err("assets: an object {imageHash: assetId}".into()),
    }
    match p.get("gui") {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) if !s.trim().is_empty() => opts.gui_name = Some(s.trim().to_string()),
        Some(_) => return Err("gui: a ScreenGui name".into()),
    }
    let out = export(doc, id, &opts)?;
    let objects = out.gui.walk().len();
    let mut result = json!({"gui": out.gui.name, "objects": objects, "warnings": out.warnings});
    if want_luau {
        let mut header = vec![
            format!("StudCraft export: {} (built from a StudCraft design; change the design, not this file)", out.gui.name),
            "Run in Roblox Studio (command bar, or the Roblox Studio MCP execute_luau). Replaces StarterGui.".to_string() + &out.gui.name,
        ];
        header.extend(out.warnings.iter().map(|w| format!("warning: {w}")));
        result["code"] = Value::String(luau::script(&out.gui, &header));
    }
    if want_json {
        result["json"] = json_out::document(&out.gui, &out.warnings);
    }
    Ok(result)
}
