//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::{Value, json};

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_core::commands as core;
use studcraft_export::check;
use studcraft_export::commands as export;
use studcraft_sections::{self as sections, connections, gallery, home, style};
use studcraft_skills::commands as skills;

const FRAME_PARAMS: &str = "{device: pc|phone|console, x?, y?, parent?, name? (default \"<Device> Screen\"), select? (default true)}  a frame the size of a Roblox device's screen (no position: beside the page's right-most layer) → {id}";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        crate::spec!("studcraft.skills.list", "List skills and rules", skills::LIST_PARAMS, false, skills_list),
        crate::spec!("studcraft.skills.get", "Get a skill or rule", skills::GET_PARAMS, false, skills_get),
        crate::spec!("studcraft.skills.reload", "Reload skills and rules", skills::RELOAD_PARAMS, false, skills_reload),
        crate::spec!("studcraft.export.roblox", "Export frame to Roblox", export::ROBLOX_PARAMS, false, export_roblox),
        crate::spec!("studcraft.roblox.devices", "List Roblox devices", core::DEVICES_PARAMS, false, roblox_devices),
        crate::spec!("studcraft.roblox.check", "Check frame on Roblox devices", check::CHECK_PARAMS, false, roblox_check),
        crate::spec!("studcraft.roblox.frame", "New Roblox device frame", FRAME_PARAMS, true, roblox_frame),
        crate::spec!("studcraft.settings.get", "Show StudCraft settings", core::SETTINGS_GET_PARAMS, false, settings_get),
        crate::spec!("studcraft.settings.hide", "Hide or show a feature", core::SETTINGS_HIDE_PARAMS, false, settings_hide),
        crate::spec!("studcraft.settings.reload", "Reload StudCraft settings", core::SETTINGS_RELOAD_PARAMS, false, settings_reload),
        // Phase 5: the start screen's sections.
        crate::spec!("studcraft.home.open", "Show StudCraft Home", sections::OPEN_PARAMS, false, |s, _| open_section(s, "home")),
        crate::spec!("studcraft.gallery.open", "Show Gallery", sections::OPEN_PARAMS, false, |s, _| open_section(s, "gallery")),
        crate::spec!("studcraft.style.open", "Show Style", sections::OPEN_PARAMS, false, |s, _| open_section(s, "style")),
        crate::spec!("studcraft.connections.open", "Show Connections", sections::OPEN_PARAMS, false, |s, _| open_section(s, "connections")),
        crate::spec!("studcraft.home.summary", "Project summary", home::SUMMARY_PARAMS, false, |s, _| Ok(home::summary(s.doc().ok()))),
        crate::spec!("studcraft.home.instructions", "Instructions for my agent", home::INSTRUCTIONS_PARAMS, false, |_, _| {
            Ok(json!({"text": home::instructions()}))
        }),
        crate::spec!("studcraft.gallery.list", "List screens and pieces", gallery::LIST_PARAMS, false, |s, p| {
            gallery::list(s.doc()?, p).map_err(|e| crate::bad("studcraft.gallery.list", e))
        }),
        crate::spec!("studcraft.gallery.show", "Show on canvas", gallery::SHOW_PARAMS, false, gallery_show),
        crate::spec!("studcraft.style.get", "Show the file's style", style::GET_PARAMS, false, |s, _| Ok(style::get(s.doc()?))),
        crate::spec!("studcraft.style.describe", "Describe the style for an agent", style::DESCRIBE_PARAMS, false, |s, _| {
            Ok(json!({"text": style::describe(s.doc()?)}))
        }),
        crate::spec!("studcraft.connections.get", "Show connections", connections::GET_PARAMS, false, |_, p| Ok(connections::get(p))),
        crate::spec!("studcraft.connections.agents", "Let AI agents use StudCraft", connections::AGENTS_PARAMS, false, |_, p| {
            connections::agents(p).map_err(|e| crate::bad("studcraft.connections.agents", e))
        }),
        crate::spec!("studcraft.connections.installPlugin", "Install the Studio plugin", connections::INSTALL_PLUGIN_PARAMS, false, |_, p| {
            connections::install_plugin(p).map_err(|e| crate::bad("studcraft.connections.installPlugin", e))
        }),
    ]
}

/// Ask the window to show a section (refused in plain FigCraft and when the section is hidden).
fn open_section(s: &mut Session, section: &str) -> Result<Value> {
    let out = sections::open(section).map_err(|e| crate::bad(&format!("studcraft.{section}.open"), e))?;
    s.request_ui("studcraft.section", json!({"id": section}));
    Ok(out)
}

/// Go to a screen or piece: its page, selected, zoomed to; the window leaves the start screen.
fn gallery_show(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.gallery.show";
    let id = p.get("id").and_then(crate::params::id_of).ok_or_else(|| crate::bad(cmd, "`id`: a screen or piece from studcraft.gallery.list"))?;
    let page = s.doc()?.page_of(id).filter(|pg| *pg != id).ok_or_else(|| crate::bad(cmd, format!("no layer {}", id.0)))?;
    s.execute("page.select", &json!({"id": page.0}))?;
    s.execute("select.set", &json!({"ids": [id.0]}))?;
    s.execute("view.zoomSelection", &json!({}))?;
    s.request_ui("studcraft.canvas", json!({}));
    Ok(json!({"id": id.0, "page": page.0}))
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
    check::run(s.doc()?, id, p).map_err(|e| crate::bad(cmd, e))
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
    fn gallery_lists_screens_and_pieces_with_their_uses_and_style_reads_the_file() {
        let mut s = Session::new();
        let screen = s.execute("studcraft.roblox.frame", &json!({"device": "phone"})).expect("frame")["id"].clone();
        let card = s.execute("frame.create", &json!({"x": 0, "y": 900, "width": 120, "height": 60, "name": "Card"})).expect("card")["id"].clone();
        s.execute("node.set", &json!({"ids": [card], "props": {"fills": [{"type": "solid", "color": "#FF0000"}]}})).expect("fill");
        s.execute("select.set", &json!({"ids": [card]})).expect("select");
        let piece = s.execute("component.create", &json!({})).expect("component");
        let piece = piece.get("id").cloned().unwrap_or(card);
        s.execute("instance.place", &json!({"component": piece, "parent": screen, "x": 10, "y": 10})).ok();
        let all = s.execute("studcraft.gallery.list", &json!({"check": true})).expect("list");
        let items = all["items"].as_array().cloned().unwrap_or_default();
        let phone = items.iter().find(|i| i["id"] == screen).expect("the device frame is a screen");
        assert_eq!(phone["device"], "phone");
        assert!(phone["check"]["devices"].as_array().is_some_and(|d| !d.is_empty()), "checked on the devices");
        assert!(items.iter().any(|i| i["kind"] == "component"), "the component is a reusable piece");
        let only = s.execute("studcraft.gallery.list", &json!({"kind": "screens", "query": "PHONE"})).expect("filtered");
        assert!(only["items"].as_array().is_some_and(|i| i.len() == 1 && i[0]["kind"] == "screen"));
        assert!(s.execute("studcraft.gallery.list", &json!({"kind": "boards"})).is_err());
        let style = s.execute("studcraft.style.get", &json!({})).expect("style");
        assert!(style["used"].as_array().into_iter().flatten().any(|u| u["hex"] == "#FF0000"), "the red fill counts as used");
        let text = s.execute("studcraft.style.describe", &json!({})).expect("describe")["text"].as_str().unwrap_or_default().to_string();
        assert!(text.contains("#FF0000"));
        s.execute("studcraft.gallery.show", &json!({"id": screen})).expect("show");
        assert!(s.ui_requests.iter().any(|r| r.kind == "studcraft.canvas"), "the window leaves the start screen");
    }

    #[test]
    fn sections_open_only_in_roblox_mode() {
        // Test programs never read the repository's studcraft.toml: plain FigCraft, no sections.
        let mut s = Session::new();
        assert!(s.execute("studcraft.gallery.open", &json!({})).is_err());
        assert!(s.execute("studcraft.home.summary", &json!({})).expect("summary")["document"].is_object());
    }
}
