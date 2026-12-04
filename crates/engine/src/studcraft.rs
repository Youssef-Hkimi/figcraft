//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::Value;

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_skills::commands as skills;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        crate::spec!("studcraft.skills.list", "List skills and rules", skills::LIST_PARAMS, false, skills_list),
        crate::spec!("studcraft.skills.get", "Get a skill or rule", skills::GET_PARAMS, false, skills_get),
        crate::spec!("studcraft.skills.reload", "Reload skills and rules", skills::RELOAD_PARAMS, false, skills_reload),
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
