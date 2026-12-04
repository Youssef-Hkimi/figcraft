//! The control-channel methods agents use most (`docs/control-protocol.md`), answered on the
//! bridge's own session the way FigCraft's headless backend answers them (`crates/mcp/src/
//! headless.rs`, `dispatch`). Way B needs this: FigCraft's agent server crate does not build for
//! WebAssembly. Way A answers with the headless backend itself.

use serde_json::{Value, json};

use crate::Bridge;

impl Bridge {
    /// `engine.execute`, `engine.commands`, `document.inspect`, `node.get` or `studcraft.view.set`
    /// `{cx, cy, zoom}`; any other method is an error that says so.
    pub fn control(&mut self, method: &str, p: &Value) -> Result<Value, String> {
        match method {
            "engine.execute" => {
                let cmd = p.get("command").and_then(Value::as_str).ok_or("`command` required")?.to_owned();
                let params = match p.get("params") {
                    None | Some(Value::Null) => json!({}),
                    Some(v) => v.clone(),
                };
                let agent = p.get("agent").and_then(Value::as_str);
                let out = self.session.execute_as(agent, &cmd, &params).map_err(|e| e.to_string());
                self.session.ui_requests.clear();
                out
            }
            "engine.commands" => Ok(Value::Array(
                figcraft_engine::all_commands()
                    .iter()
                    .map(|c| json!({"id": c.id, "label": c.label, "params": c.params, "menu": c.menu(), "shortcut": c.shortcut(), "undoable": c.history}))
                    .collect(),
            )),
            "document.inspect" => {
                let depth = p.get("depth").and_then(Value::as_u64).unwrap_or(8).min(64) as usize;
                let options = figcraft_engine::inspect::InspectOptions::parse(p)?;
                let all = figcraft_engine::params::boolean(p, "allPages").unwrap_or(false);
                Ok(figcraft_engine::inspect::document_with_options(&self.session, depth, all, &options))
            }
            "node.get" => {
                let id = p.get("id").and_then(figcraft_engine::params::id_of).ok_or("`id` required (a node id)")?;
                let depth = p.get("depth").and_then(Value::as_u64).unwrap_or(1).min(64) as usize;
                let doc = self.session.doc().map_err(|e| e.to_string())?;
                if !doc.contains(id) {
                    return Err(format!("no such node {id}"));
                }
                let options = figcraft_engine::inspect::InspectOptions::parse(p)?;
                Ok(figcraft_engine::inspect::node_json_with_options(doc, id, depth, &options))
            }
            // Step 1 test only: show the page at FigCraft's exact view, for side-by-side screenshots.
            "studcraft.view.set" => {
                let num = |k: &str| p.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).ok_or(format!("`{k}` required (a number)"));
                let (cx, cy, zoom) = (num("cx")?, num("cy")?, num("zoom")?);
                let ds = self.session.ds_mut().map_err(|e| e.to_string())?;
                ds.view.cx = cx;
                ds.view.cy = cy;
                ds.view.set_zoom_at(zoom, (cx, cy));
                Ok(json!({ "cx": ds.view.cx, "cy": ds.view.cy, "zoom": ds.view.zoom }))
            }
            other => Err(format!("`{other}` is not available in way B of the step 1 test (only engine.execute, engine.commands, document.inspect, node.get)")),
        }
    }
}
