//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::Value;

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_export::commands as export;
use studcraft_skills::commands as skills;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        crate::spec!("studcraft.skills.list", "List skills and rules", skills::LIST_PARAMS, false, skills_list),
        crate::spec!("studcraft.skills.get", "Get a skill or rule", skills::GET_PARAMS, false, skills_get),
        crate::spec!("studcraft.skills.reload", "Reload skills and rules", skills::RELOAD_PARAMS, false, skills_reload),
        crate::spec!("studcraft.export.roblox", "Export frame to Roblox", export::ROBLOX_PARAMS, false, export_roblox),
    ]
}

fn skills_list(_: &mut Session, p: &Value) -> Result<Value> {
    skills::list(p).map_err(|e| crate::bad("studcraft.skills.list", e))
}

fn skills_get(_: &mut Session, p: &Value) -> Result<Value> {
    skills::get(p).map_err(|e| crate::bad("studcraft.skills.get", e))
}

fn skills_reload(_: &mut Session, p: &Value) -> Result<Value> {
    skills::reload(p).map_err(|e| crate::bad("studcraft.skills.reload", e))
}

fn export_roblox(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.export.roblox";
    let id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    export::roblox(s.doc()?, id, p).map_err(|e| crate::bad(cmd, e))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    #[test]
    fn export_reads_a_frame_built_by_commands_and_falls_back_to_the_selection() {
        let mut s = Session::new();
        let shop = s.execute("frame.create", &json!({"x": 0, "y": 0, "width": 600, "height": 400, "name": "Shop"})).expect("frame")["id"].clone();
        s.execute("frame.create", &json!({"parent": shop, "x": 20, "y": 300, "width": 200, "height": 60, "name": "BuyButton"})).expect("button");
        let out = s.execute("studcraft.export.roblox", &json!({"id": shop})).expect("export");
        assert_eq!(out["gui"], "ShopGui");
        assert!(out["code"].as_str().is_some_and(|c| c.contains("\"TextButton\"")), "the button is clickable in Roblox");
        s.execute("select.set", &json!({"ids": [shop]})).expect("select");
        assert_eq!(s.execute("studcraft.export.roblox", &json!({"format": "json"})).expect("selection")["json"]["gui"]["class"], "ScreenGui");
        assert!(s.execute("studcraft.export.roblox", &json!({"id": shop, "format": "rbxl"})).is_err());
    }
}
