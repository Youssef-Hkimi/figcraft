//! What the `studcraft.settings.*` and `studcraft.roblox.devices` commands do, as JSON in and out.
//! The engine registers them (`crates/engine/src/studcraft.rs`).

use serde_json::{Value, json};

use crate::roblox::{self, DEVICES, MAX_TEXT, MIN_TAP, PANEL_MAX_SHARE, PANEL_MAX_SIZE};

pub const SETTINGS_GET_PARAMS: &str = "{ids?: [id]}  the studcraft.toml in use → {file, roblox (Roblox mode on), hidden, shown?: {id: bool}} (an entry hides the id and every id under it)";
pub const SETTINGS_HIDE_PARAMS: &str = "{id, hidden?: bool (default true)}  hide or show a FigCraft or StudCraft feature until the app closes (studcraft.toml is not changed) → {hidden}";
pub const SETTINGS_RELOAD_PARAMS: &str = "{}  read studcraft.toml again (drops runtime changes) → {file, hidden}";
pub const DEVICES_PARAMS: &str = "{}  Roblox mode's device frames and limits → {devices: [{id, name, kind, width, height, top_inset, side_inset, bottom_inset, tv_safe, touch, min_text, controls, sizes: [the screen sizes it is checked at]}], limits}";

fn object(p: &Value) -> Result<serde_json::Map<String, Value>, String> {
    match p {
        Value::Null => Ok(serde_json::Map::new()),
        Value::Object(m) => Ok(m.clone()),
        _ => Err("params must be an object".into()),
    }
}

fn only(p: &serde_json::Map<String, Value>, keys: &[&str]) -> Result<(), String> {
    match p.keys().find(|k| !keys.contains(&k.as_str())) {
        Some(k) => Err(format!("unknown parameter `{k}`")),
        None => Ok(()),
    }
}

fn file_json() -> Value {
    crate::settings_file().map_or(Value::Null, |p| Value::String(p.display().to_string()))
}

pub fn settings_get(p: &Value) -> Result<Value, String> {
    let p = object(p)?;
    only(&p, &["ids"])?;
    let s = crate::settings();
    let mut out = json!({"file": file_json(), "roblox": s.roblox, "hidden": s.hidden});
    match p.get("ids") {
        None | Some(Value::Null) => {}
        Some(Value::Array(ids)) => {
            let mut shown = serde_json::Map::new();
            for id in ids {
                let id = id.as_str().ok_or("ids: a list of ids")?;
                shown.insert(id.to_string(), Value::Bool(s.is_enabled(id)));
            }
            out["shown"] = Value::Object(shown);
        }
        Some(_) => return Err("ids: a list of ids".into()),
    }
    Ok(out)
}

pub fn settings_hide(p: &Value) -> Result<Value, String> {
    let p = object(p)?;
    only(&p, &["id", "hidden"])?;
    let id = p.get("id").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).ok_or("id: the feature or command id to hide")?;
    let hidden = match p.get("hidden") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("hidden: true or false".into()),
    };
    crate::set_hidden(id, hidden);
    Ok(json!({"hidden": crate::settings().hidden}))
}

pub fn settings_reload(p: &Value) -> Result<Value, String> {
    only(&object(p)?, &[])?;
    let s = crate::reload()?;
    Ok(json!({"file": file_json(), "hidden": s.hidden}))
}

pub fn devices(p: &Value) -> Result<Value, String> {
    only(&object(p)?, &[])?;
    let list: Vec<Value> = DEVICES
        .iter()
        .map(|d| {
            let mut v = serde_json::to_value(d).unwrap_or(Value::Null);
            v["controls"] = serde_json::to_value(roblox::controls(d)).unwrap_or(Value::Null);
            v["sizes"] = serde_json::to_value(roblox::sizes_of(d.id)).unwrap_or(Value::Null);
            v
        })
        .collect();
    Ok(json!({
        "devices": list,
        "limits": {"min_tap": MIN_TAP, "max_text": MAX_TEXT, "panel_max_share": [PANEL_MAX_SHARE.0, PANEL_MAX_SHARE.1], "panel_max_size": [PANEL_MAX_SIZE.0, PANEL_MAX_SIZE.1]},
    }))
}
