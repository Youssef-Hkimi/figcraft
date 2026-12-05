//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::{Value, json};

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_core::commands as core;
use studcraft_core::icons;
use studcraft_core::project;
use studcraft_core::roblox::Device;
use studcraft_export::check;
use studcraft_export::commands as export;
use studcraft_skills::commands as skills;

const PROJECT_DEVICES_PARAMS: &str = "{devices?: [pc|phone|console] (at least one)}  the Roblox devices this file designs for, kept in the file. Without devices: which they are. With devices: set them; the device tabs, the checks and the agent instructions follow → {devices: [{id, name}]}";

const PROJECT_GAME_TYPE_PARAMS: &str = "{gameType? (a few words: simulator, obby, tycoon…; empty clears it)}  the kind of game this file is for, kept in it; agents match the style to it → {gameType: string|null}";

const ICONS_LIST_PARAMS: &str = "{query? (words in the icon's name), pack? (a pack id), limit? (default 200)}  the icons of the person's icon packs this project uses (names only; studcraft.icons.get gives a file). Use real icons from here instead of emoji → {packs: [{id, name, count}], icons: [{pack, name}], more}";
const ICONS_GET_PARAMS: &str = "{pack, name}  one icon's file → {pack, name, kind: svg|png, svg? (the SVG text), data (base64)}";
const ICONS_PLACE_PARAMS: &str = "{pack, name, x?, y?, parent? (a frame), width?, height?}  put an icon on the page (SVG: an editable frame; PNG: an image layer) → what file.import returns";
const PROJECT_ICON_PACKS_PARAMS: &str = "{pack?, on?}  the icon packs this file uses (kept in it; a pack is on unless turned off). With pack and on: turn it on or off → {packs: [{id, name, count, on}]}";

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
        crate::spec!("studcraft.project.gameType", "Game type for this project", PROJECT_GAME_TYPE_PARAMS, true, project_game_type),
        crate::spec!("studcraft.project.iconPacks", "Icon packs for this project", PROJECT_ICON_PACKS_PARAMS, true, project_icon_packs),
        crate::spec!("studcraft.icons.list", "List icons", ICONS_LIST_PARAMS, false, icons_list),
        crate::spec!("studcraft.icons.get", "Get an icon", ICONS_GET_PARAMS, false, icons_get),
        crate::spec!("studcraft.icons.place", "Place an icon", ICONS_PLACE_PARAMS, true, icons_place),
        crate::spec!("studcraft.settings.get", "Show StudCraft settings", core::SETTINGS_GET_PARAMS, false, settings_get),
        crate::spec!("studcraft.settings.hide", "Hide or show a feature", core::SETTINGS_HIDE_PARAMS, false, settings_hide),
        crate::spec!("studcraft.settings.reload", "Reload StudCraft settings", core::SETTINGS_RELOAD_PARAMS, false, settings_reload),
        crate::spec!("studcraft.view.fitOpened", "Fit an opened file or page", "{}", false, view_fit_opened),
    ]
}

/// Screen margins (pixels) around content fitted when a file or page opens: room for the device
/// tabs above and the tool bar below, and some air at the sides.
pub const FIT_MARGINS: (f64, f64, f64, f64) = (64.0, 88.0, 64.0, 96.0);

/// Fit the page's content when a file or page opens: never above 100%, clear of the canvas bars
/// (`FIT_MARGINS`: left, top, right, bottom). An empty page shows the origin at 100%.
fn view_fit_opened(s: &mut Session, _: &Value) -> Result<Value> {
    let ds = s.ds_mut()?;
    let Some(r) = ds.doc.page_content_bounds(ds.page).filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()) else {
        ds.zoom_to_fit();
        return Ok(json!({"zoom": ds.view.zoom}));
    };
    let v = &mut ds.view;
    let (left, top, right, bottom) = FIT_MARGINS;
    let (aw, ah) = ((v.vw - left - right).max(50.0), (v.vh - top - bottom).max(50.0));
    v.zoom = (aw / r.width().max(1e-6)).min(ah / r.height().max(1e-6)).clamp(crate::ViewState::MIN_ZOOM, 1.0);
    // The content's centre goes to the middle of the area between the margins.
    let (mx, my) = (left + aw / 2.0 - v.vw / 2.0, top + ah / 2.0 - v.vh / 2.0);
    v.cx = r.center().x - mx / v.zoom;
    v.cy = r.center().y - my / v.zoom;
    Ok(json!({"zoom": v.zoom}))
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
        if let Some(kind) = doc.studcraft.get(GAME_TYPE_KEY)
            && let Some(text) = out.get("text").and_then(Value::as_str)
        {
            out["text"] = json!(format!(
                "{text}

This project is for a {kind} game: match the look to it."
            ));
        }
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
    // The person's icon packs this file uses: real icons instead of emoji.
    if let Some(root) = icons::root() {
        let off = packs_off(s);
        let packs: Vec<icons::Pack> = icons::packs(&root).into_iter().filter(|k| !off.contains(&k.id)).collect();
        let count: usize = packs.iter().map(|k| k.icons.len()).sum();
        if count > 0
            && let Some(text) = out.get("text").and_then(Value::as_str)
        {
            let names = packs.iter().map(|k| k.name.as_str()).collect::<Vec<_>>().join(", ");
            out["text"] = json!(format!(
                "{text}

Icons: {count} icons in the person's icon packs ({names}). Use them instead of emoji: `studcraft.icons.list` finds them by name, `studcraft.icons.place` puts one on the page."
            ));
        }
    }
    Ok(out)
}

/// The key of the game type in the document's `studcraft` map.
const GAME_TYPE_KEY: &str = "gameType";

fn project_game_type(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.gameType";
    if let Some(v) = p.get("gameType") {
        let given = v.as_str().ok_or_else(|| crate::bad(cmd, "gameType: a few words"))?;
        let text: String = given.trim().chars().take(40).collect();
        let next = (!text.is_empty()).then_some(text);
        if s.doc()?.studcraft.get(GAME_TYPE_KEY) != next.as_ref() {
            let doc = s.doc_mut()?;
            match next {
                Some(t) => doc.studcraft.insert(GAME_TYPE_KEY.into(), t),
                None => doc.studcraft.remove(GAME_TYPE_KEY),
            };
        }
    }
    Ok(json!({ "gameType": s.doc()?.studcraft.get(GAME_TYPE_KEY) }))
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

/// The packs folder, or an error saying there is none (the app sets it at start).
fn icon_root(cmd: &str) -> Result<std::path::PathBuf> {
    icons::root().ok_or_else(|| crate::bad(cmd, "this app keeps no icon packs"))
}

/// The packs this file turned off.
fn packs_off(s: &Session) -> Vec<String> {
    s.doc().map(|d| icons::off(d.studcraft.get(icons::OFF_KEY).map(String::as_str))).unwrap_or_default()
}

fn project_icon_packs(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.iconPacks";
    let root = icon_root(cmd)?;
    if let Some(id) = p.get("pack").and_then(Value::as_str) {
        let on = p.get("on").and_then(Value::as_bool).ok_or_else(|| crate::bad(cmd, "on: true or false"))?;
        icons::pack(&root, id).ok_or_else(|| crate::bad(cmd, format!("there is no icon pack `{id}`")))?;
        let stored = s.doc()?.studcraft.get(icons::OFF_KEY).cloned();
        let next = icons::store_off(stored.as_deref(), id, on);
        if next != stored {
            let doc = s.doc_mut()?;
            match next {
                Some(text) => doc.studcraft.insert(icons::OFF_KEY.into(), text),
                None => doc.studcraft.remove(icons::OFF_KEY),
            };
        }
    }
    let off = packs_off(s);
    let packs: Vec<Value> =
        icons::packs(&root).iter().map(|k| json!({ "id": k.id, "name": k.name, "count": k.icons.len(), "on": !off.contains(&k.id) })).collect();
    Ok(json!({ "packs": packs }))
}

fn icons_list(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.icons.list";
    let root = icon_root(cmd)?;
    let off = packs_off(s);
    let wanted = p.get("pack").and_then(Value::as_str);
    let packs: Vec<icons::Pack> = icons::packs(&root).into_iter().filter(|k| !off.contains(&k.id) && wanted.is_none_or(|w| w == k.id)).collect();
    let limit = p.get("limit").and_then(Value::as_u64).map_or(200, |n| n.clamp(1, 2000) as usize);
    let query = p.get("query").and_then(Value::as_str).unwrap_or("");
    let found = icons::search(&packs, query, limit + 1);
    let more = found.len() > limit;
    let list: Vec<Value> = found.into_iter().take(limit).map(|(k, name)| json!({ "pack": k.id, "name": name })).collect();
    let summary: Vec<Value> = packs.iter().map(|k| json!({ "id": k.id, "name": k.name, "count": k.icons.len() })).collect();
    Ok(json!({ "packs": summary, "icons": list, "more": more }))
}

/// An icon of a pack this file uses: its bytes and kind.
fn icon_bytes(s: &Session, cmd: &str, p: &Value) -> Result<(String, String, icons::Kind, Vec<u8>)> {
    let root = icon_root(cmd)?;
    let pack = p.get("pack").and_then(Value::as_str).ok_or_else(|| crate::bad(cmd, "pack: a pack id"))?;
    let name = p.get("name").and_then(Value::as_str).ok_or_else(|| crate::bad(cmd, "name: an icon name"))?;
    if packs_off(s).iter().any(|o| o == pack) {
        return Err(crate::bad(cmd, format!("the icon pack `{pack}` is turned off for this project")));
    }
    let (path, kind) = icons::file(&root, pack, name).map_err(|e| crate::bad(cmd, e))?;
    let bytes = std::fs::read(&path).map_err(|e| crate::bad(cmd, format!("can't read the icon: {e}")))?;
    Ok((pack.to_owned(), name.to_owned(), kind, bytes))
}

fn icons_get(s: &mut Session, p: &Value) -> Result<Value> {
    use base64::Engine as _;
    let (pack, name, kind, bytes) = icon_bytes(s, "studcraft.icons.get", p)?;
    let mut out = json!({ "pack": pack, "name": name, "kind": kind, "data": base64::engine::general_purpose::STANDARD.encode(&bytes) });
    if kind == icons::Kind::Svg {
        out["svg"] = json!(String::from_utf8_lossy(&bytes));
    }
    Ok(out)
}

fn icons_place(s: &mut Session, p: &Value) -> Result<Value> {
    use base64::Engine as _;
    let cmd = "studcraft.icons.place";
    let (_, name, kind, bytes) = icon_bytes(s, cmd, p)?;
    let ext = if kind == icons::Kind::Svg { "svg" } else { "png" };
    let mut q = json!({ "data": base64::engine::general_purpose::STANDARD.encode(&bytes), "name": format!("{name}.{ext}") });
    for key in ["x", "y", "parent", "width", "height"] {
        if let Some(v) = p.get(key) {
            q[key] = v.clone();
        }
    }
    let import = crate::find_command("file.import").ok_or_else(|| crate::bad(cmd, "this engine can't import files"))?;
    (import.run)(s, &q)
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
    fn an_opened_file_fits_at_most_at_100_percent_and_clear_of_the_canvas_bars() {
        let mut s = Session::new();
        let size = |s: &mut Session| {
            let v = &mut s.ds_mut().expect("doc").view;
            (v.vw, v.vh) = (1000.0, 700.0);
        };
        size(&mut s);
        assert_eq!(s.execute("studcraft.view.fitOpened", &json!({})).expect("empty")["zoom"], json!(1.0), "an empty page shows 100%");
        s.execute("frame.create", &json!({"x": 400, "y": 300, "width": 200, "height": 120})).expect("small");
        assert_eq!(s.execute("studcraft.view.fitOpened", &json!({})).expect("small")["zoom"], json!(1.0), "a small frame isn't blown up");
        s.execute("frame.create", &json!({"x": -2000, "y": -1500, "width": 4000, "height": 3000})).expect("large");
        let z = s.execute("studcraft.view.fitOpened", &json!({})).expect("large")["zoom"].as_f64().expect("zoom");
        assert!(z < 1.0, "a large frame is zoomed out");
        let v = s.ds().expect("doc").view.clone();
        let (ox, oy) = v.origin();
        let (left, top, right, bottom) = super::FIT_MARGINS;
        let (x0, y0, x1, y1) = ((-2000.0 - ox) * z, (-1500.0 - oy) * z, (2000.0 - ox) * z, (1500.0 - oy) * z);
        assert!(
            x0 >= left - 0.5 && y0 >= top - 0.5 && x1 <= v.vw - right + 0.5 && y1 <= v.vh - bottom + 0.5,
            "inside the margins: {x0} {y0} {x1} {y1}"
        );
    }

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
        s.execute("studcraft.project.gameType", &json!({"gameType": " Tycoon "})).expect("game type");
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert!(told["text"].as_str().is_some_and(|t| t.contains("Tycoon game")));
        s.execute("edit.undo", &json!({})).expect("undo the game type");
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

    #[test]
    fn agents_list_and_place_icons_from_the_packs_this_project_uses() {
        let root = std::env::temp_dir().join(format!("studcraft-engine-icons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="24" height="24"/></svg>"#;
        let pack = studcraft_core::icons::create(&root, "Shop").expect("pack");
        studcraft_core::icons::add(&root, &pack.id, "coin.svg", svg).expect("icon");
        studcraft_core::icons::set_root(root.clone());
        let mut s = Session::new();
        let listed = s.execute("studcraft.icons.list", &json!({"query": "coin"})).expect("list");
        assert_eq!(listed["icons"], json!([{"pack": pack.id, "name": "coin"}]));
        assert!(
            s.execute("studcraft.icons.get", &json!({"pack": pack.id, "name": "coin"})).expect("get")["svg"]
                .as_str()
                .is_some_and(|t| t.contains("<svg"))
        );
        let placed = s.execute("studcraft.icons.place", &json!({"pack": pack.id, "name": "coin", "x": 10, "y": 10})).expect("place");
        assert!(placed.get("id").is_some() || placed.get("ids").is_some(), "a layer on the page: {placed}");
        s.execute("studcraft.project.iconPacks", &json!({"pack": pack.id, "on": false})).expect("off");
        assert_eq!(s.execute("studcraft.icons.list", &json!({})).expect("list")["icons"], json!([]), "a pack turned off isn't offered");
        assert!(s.execute("studcraft.icons.place", &json!({"pack": pack.id, "name": "coin"})).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
