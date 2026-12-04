//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::{Value, json};

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_core::commands as core;
use studcraft_core::project;
use studcraft_core::roblox::Device;
use studcraft_export::check;
use studcraft_export::commands as export;
use studcraft_skills::commands as skills;

const PROJECT_DEVICES_PARAMS: &str = "{devices?: [pc|phone|console] (at least one)}  the Roblox devices this file designs for, kept in the file. Without devices: which they are. With devices: set them; the device tabs, the checks and the agent instructions follow → {devices: [{id, name}]}";

const FRAME_PARAMS: &str = "{device: pc|phone|console, x?, y?, parent?, name? (default \"<Device> Screen\"), select? (default true)}  a frame the size of a Roblox device's screen (no position: beside the page's right-most layer) → {id}";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        crate::spec!("studcraft.skills.list", "List skills and rules", skills::LIST_PARAMS, false, skills_list),
        crate::spec!("studcraft.skills.get", "Get a skill or rule", skills::GET_PARAMS, false, skills_get),
        crate::spec!("studcraft.skills.reload", "Reload skills and rules", skills::RELOAD_PARAMS, false, skills_reload),
        crate::spec!("studcraft.agent.instructions", "Instructions for agents", skills::INSTRUCTIONS_PARAMS, false, agent_instructions),
        crate::spec!("studcraft.export.roblox", "Export frame to Roblox", export::ROBLOX_PARAMS, false, export_roblox),
        crate::spec!("studcraft.roblox.devices", "List Roblox devices", core::DEVICES_PARAMS, false, roblox_devices),
        crate::spec!("studcraft.roblox.check", "Check frame on Roblox devices", check::CHECK_PARAMS, false, roblox_check),
        crate::spec!("studcraft.roblox.frame", "New Roblox device frame", FRAME_PARAMS, true, roblox_frame),
        crate::spec!("studcraft.project.devices", "Devices for this project", PROJECT_DEVICES_PARAMS, true, project_devices),
        crate::spec!("studcraft.settings.get", "Show StudCraft settings", core::SETTINGS_GET_PARAMS, false, settings_get),
        crate::spec!("studcraft.settings.hide", "Hide or show a feature", core::SETTINGS_HIDE_PARAMS, false, settings_hide),
        crate::spec!("studcraft.settings.reload", "Reload StudCraft settings", core::SETTINGS_RELOAD_PARAMS, false, settings_reload),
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

fn agent_instructions(s: &mut Session, p: &Value) -> Result<Value> {
    let mut out = skills::instructions(p).map_err(|e| crate::bad("studcraft.agent.instructions", e))?;
    // The open file's devices: the agent designs and checks only for those.
    if let Ok(doc) = s.doc() {
        let on = devices_of(doc);
        let names = on.iter().map(|d| d.name).collect::<Vec<_>>().join(", ");
        out["devices"] = json!(on.iter().map(|d| d.id).collect::<Vec<_>>());
        if let Some(text) = out.get("text").and_then(Value::as_str) {
            out["text"] = json!(format!(
                "{text}

This project designs for: {names}. Design and check only for these devices (`studcraft.project.devices` lists them; `studcraft.roblox.check` checks only them unless you name others)."
            ));
        }
    }
    Ok(out)
}

/// The devices the file `doc` designs for (every device when it says nothing).
fn devices_of(doc: &figcraft_doc::Document) -> Vec<&'static Device> {
    project::devices(doc.studcraft.get(project::DEVICES_KEY).map(String::as_str))
}

fn project_devices(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.devices";
    if let Some(list) = p.get("devices") {
        let ids = list
            .as_array()
            .ok_or_else(|| crate::bad(cmd, "devices: a list of pc|phone|console"))?
            .iter()
            .map(|v| v.as_str().ok_or_else(|| crate::bad(cmd, "devices: a list of pc|phone|console")))
            .collect::<Result<Vec<_>>>()?;
        let stored = project::store(&ids).map_err(|e| crate::bad(cmd, e))?;
        // Only an actual change touches the file (and becomes an undo step).
        if s.doc()?.studcraft.get(project::DEVICES_KEY) != stored.as_ref() {
            let doc = s.doc_mut()?;
            match stored {
                Some(text) => doc.studcraft.insert(project::DEVICES_KEY.into(), text),
                None => doc.studcraft.remove(project::DEVICES_KEY),
            };
        }
    }
    let on = devices_of(s.doc()?);
    Ok(json!({ "devices": on.iter().map(|d| json!({ "id": d.id, "name": d.name })).collect::<Vec<_>>() }))
}

fn export_roblox(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.export.roblox";
    let id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    export::roblox(s.doc()?, id, p).map_err(|e| crate::bad(cmd, e))
}

fn roblox_devices(_: &mut Session, p: &Value) -> Result<Value> {
    core::devices(p).map_err(|e| crate::bad("studcraft.roblox.devices", e))
}

fn roblox_check(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.roblox.check";
    let given = p.get("id").is_some() || p.get("ids").is_some();
    let mut id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    // From the selection: the screen it is in, as the Design panel's Roblox section shows.
    if !given {
        id = check::screen_of(s.doc()?, id).ok_or_else(|| crate::bad(cmd, "select a frame on the page or a layer in one"))?;
    }
    // No devices named: the ones this project designs for.
    let mut p = p.clone();
    if let Value::Object(m) = &mut p
        && !m.contains_key("devices")
    {
        m.insert("devices".into(), json!(devices_of(s.doc()?).iter().map(|d| d.id).collect::<Vec<_>>()));
    }
    check::run(s.doc()?, id, &p).map_err(|e| crate::bad(cmd, e))
}

fn roblox_frame(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.roblox.frame";
    let mut q = match p {
        Value::Object(m) => m.clone(),
        _ => return Err(crate::bad(cmd, "params must be an object")),
    };
    let name = q.remove("device").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let d = studcraft_core::roblox::device(&name).ok_or_else(|| crate::bad(cmd, "device: pc|phone|console"))?;
    q.insert("type".into(), json!("frame"));
    q.insert("width".into(), json!(d.width));
    q.insert("height".into(), json!(d.height));
    q.entry("name").or_insert(json!(format!("{} Screen", d.name)));
    // No position on the page: beside the right-most top-level layer, as frame presets land.
    if !q.contains_key("x") && !q.contains_key("y") && !q.contains_key("parent") {
        let (x, y) = free_spot(s, d.width, d.height)?;
        q.insert("x".into(), json!(x));
        q.insert("y".into(), json!(y));
    }
    crate::cmd::create::create(s, &Value::Object(q))
}

/// Where a new top-level frame of `w` x `h` goes: 100 px right of the right-most layer on the
/// page, else centred in the view.
fn free_spot(s: &Session, w: f64, h: f64) -> Result<(f64, f64)> {
    let ds = s.ds()?;
    let doc = &ds.doc;
    let right_most = doc
        .node(ds.page)
        .map(|pg| pg.children.iter().filter_map(|c| doc.world_bounds(*c)).filter(|b| b.x1.is_finite() && b.y0.is_finite()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .max_by(|a, b| a.x1.total_cmp(&b.x1));
    Ok(match right_most {
        Some(b) => ((b.x1 + 100.0).round(), b.y0.round()),
        None => ((ds.view.cx - w / 2.0).round(), (ds.view.cy - h / 2.0).round()),
    })
}

fn settings_get(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_get(p).map_err(|e| crate::bad("studcraft.settings.get", e))
}

fn settings_hide(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_hide(p).map_err(|e| crate::bad("studcraft.settings.hide", e))
}

fn settings_reload(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_reload(p).map_err(|e| crate::bad("studcraft.settings.reload", e))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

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

    #[test]
    fn a_device_frame_is_checked_and_a_small_button_fails_only_on_the_phone() {
        let mut s = Session::new();
        let screen = s.execute("studcraft.roblox.frame", &json!({"device": "pc"})).expect("frame")["id"].clone();
        let pc = studcraft_core::roblox::device("pc").map(|d| (d.width, d.height));
        let node = figcraft_doc::NodeId(screen.as_u64().expect("numeric id"));
        assert_eq!(s.doc().expect("doc").node(node).map(|n| (n.width, n.height)), pc, "the frame is the device's screen");
        s.execute("frame.create", &json!({"parent": screen, "x": 860, "y": 500, "width": 200, "height": 80, "name": "PlayButton"})).expect("button");
        let out = s.execute("studcraft.roblox.check", &json!({"id": screen})).expect("check");
        let failed = |dev: &str| out["devices"].as_array().into_iter().flatten().find(|d| d["id"] == dev).is_some_and(|d| d["passed"] == false);
        assert!(failed("phone"), "200x80 at 1080p shrinks below a finger on a phone");
        assert!(!failed("pc") && !failed("console"));
        assert!(s.execute("studcraft.roblox.frame", &json!({"device": "watch"})).is_err());
        // From a selected button: the screen it is in is checked, as in the Design panel.
        let button = s
            .execute("frame.create", &json!({"parent": screen, "x": 10, "y": 10, "width": 300, "height": 300, "name": "BigButton"}))
            .expect("big")["id"]
            .clone();
        s.execute("select.set", &json!({"ids": [button]})).expect("select");
        assert_eq!(s.execute("studcraft.roblox.check", &json!({})).expect("from selection")["design"]["width"], json!(1920.0));
    }

    #[test]
    fn a_projects_devices_are_kept_in_the_file_and_steer_checks_and_agents() {
        let mut s = Session::new();
        let count = |s: &mut Session| s.execute("studcraft.project.devices", &json!({})).expect("get")["devices"].as_array().map(Vec::len);
        assert_eq!(count(&mut s), Some(3), "a new file designs for every device");
        s.execute("studcraft.project.devices", &json!({"devices": ["console", "pc"]})).expect("set");
        assert_eq!(count(&mut s), Some(2));
        let screen = s.execute("studcraft.roblox.frame", &json!({"device": "pc"})).expect("frame")["id"].clone();
        let out = s.execute("studcraft.roblox.check", &json!({"id": screen})).expect("check");
        let checked: Vec<Value> = out["devices"].as_array().into_iter().flatten().map(|d| d["id"].clone()).collect();
        assert_eq!(checked, [json!("pc"), json!("console")], "the phone is off: not checked");
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert_eq!(told["devices"], json!(["pc", "console"]));
        assert!(told["text"].as_str().is_some_and(|t| t.contains("PC, Console")), "the agent reads which devices are on");
        assert!(s.execute("studcraft.project.devices", &json!({"devices": []})).is_err(), "at least one device stays on");
        assert!(s.execute("studcraft.project.devices", &json!({"devices": ["tablet"]})).is_err());
        s.execute("edit.undo", &json!({})).expect("undo the frame");
        s.execute("edit.undo", &json!({})).expect("undo the devices");
        assert_eq!(count(&mut s), Some(3), "choosing devices is one undo step");
    }

    #[test]
    fn a_projects_devices_survive_saving_and_opening_the_file() {
        let path = std::env::temp_dir().join(format!("studcraft-devices-{}.studcraft", std::process::id()));
        let mut s = Session::new();
        s.execute("studcraft.project.devices", &json!({"devices": ["phone"]})).expect("set");
        s.execute("file.saveAs", &json!({"path": path})).expect("save");
        let mut again = Session::new();
        again.execute("file.open", &json!({"path": path})).expect("open");
        let on = again.execute("studcraft.project.devices", &json!({})).expect("get");
        let _ = std::fs::remove_file(&path);
        assert_eq!(on["devices"], json!([{"id": "phone", "name": "Phone"}]));
    }
}