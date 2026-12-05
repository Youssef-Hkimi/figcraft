//! Step 8: StudCraft's own features: the hidden list (`studcraft.toml`) applied wherever FigCraft's
//! commands are listed, Roblox's devices and checks, View mode, and what agents are told.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, ContextMenu, Keys, MenuEntry, Settings};

const CTRL: Keys = Keys { shift: false, alt: false, ctrl: true, meta: false };

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn id(v: &Value) -> String {
    match &v["id"] {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// A layer of `kind` at page (`x`, `y`), `w` by `h`.
fn make(b: &mut Bridge, kind: &str, x: f64, y: f64, w: f64, h: f64) -> String {
    id(&b.run("node.create", &json!({ "type": kind, "x": x, "y": y, "width": w, "height": h })).unwrap())
}

fn hiding(ids: &[&str]) -> Settings {
    Settings { hidden: ids.iter().map(|s| (*s).to_string()).collect(), roblox: true }
}

/// Every item id of a menu (submenus' too).
fn menu_ids(m: &ContextMenu) -> Vec<String> {
    fn walk(entries: &[MenuEntry], out: &mut Vec<String>) {
        for e in entries {
            match e {
                MenuEntry::Item { id, .. } => out.push(id.clone()),
                MenuEntry::Submenu { items, .. } => walk(items, out),
                MenuEntry::Separator => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&m.items, &mut out);
    out
}

#[test]
fn a_hidden_command_is_left_out_of_the_palette_and_menu_and_its_key_says_why() {
    let mut b = blank();
    let r = make(&mut b, "rectangle", 0.0, 0.0, 100.0, 100.0);
    let select = |b: &mut Bridge| b.run("select.set", &json!({ "ids": [r] })).unwrap();
    let in_palette = |b: &Bridge| b.actions("group sel", "all").iter().flat_map(|s| &s.rows).any(|r| r.key == "command:object.group");
    select(&mut b);
    assert!(in_palette(&b) && menu_ids(&b.context_menu_keyboard(None)).contains(&"object.group".into()), "nothing hidden: offered");
    b.set_settings(Some(hiding(&["object.group"])));
    assert!(!in_palette(&b), "hidden: not in the palette");
    let menu = b.context_menu_keyboard(None);
    assert!(!menu_ids(&menu).contains(&"object.group".into()), "nor the menu");
    let seps = menu.items.windows(2).filter(|w| matches!(w, [MenuEntry::Separator, MenuEntry::Separator])).count();
    assert_eq!(seps, 0, "no separators left doubled");
    b.take_ui_requests();
    select(&mut b);
    b.key("g", CTRL, false).unwrap();
    assert_eq!(b.selection(), vec![r.clone()], "its key doesn't run it");
    assert!(
        b.take_ui_requests().iter().any(|r| r.kind == "note" && r.data["text"].as_str().is_some_and(|t| t.contains("turned off"))),
        "it says why"
    );
}

#[test]
fn hidden_effect_types_blend_modes_and_prototyping_leave_the_design_panel() {
    let mut b = blank();
    let r = make(&mut b, "rectangle", 0.0, 0.0, 100.0, 100.0);
    b.run("select.set", &json!({ "ids": [r] })).unwrap();
    b.run("effect.add", &json!({ "type": "dropShadow" })).unwrap();
    let d = b.design();
    let types = |d: &studcraft_bridge::Design| d.effects.as_ref().unwrap().types.iter().map(|t| t[0]).collect::<Vec<_>>();
    assert!(types(&d).contains(&"layerBlur") && !d.appearance.as_ref().unwrap().blends.is_empty() && d.prototype);
    b.set_settings(Some(hiding(&["effect.layerBlur", "layer.blend", "proto"])));
    let d = b.design();
    assert!(!types(&d).contains(&"layerBlur") && types(&d).contains(&"dropShadow"), "the hidden type only");
    assert!(d.appearance.as_ref().unwrap().blends.is_empty(), "no blend modes");
    assert!(!d.prototype, "no Prototype tab");
}

#[test]
fn the_frame_tool_offers_robloxs_devices_first_and_one_makes_that_screen() {
    let mut b = blank();
    b.set_settings(Some(hiding(&["frame.figcraftPresets"])));
    let tool = b.design_act("header", "frameTool", &json!({})).unwrap();
    let presets = tool["presets"].as_array().unwrap();
    assert!(!presets.is_empty() && presets.iter().all(|p| p["category"] == "Roblox"), "only Roblox's devices: {presets:?}");
    let phone = presets.iter().find(|p| p["device"] == "phone").unwrap().clone();
    b.design_act("header", "preset", &json!({ "name": phone["name"], "device": "phone" })).unwrap();
    let sel = b.selection();
    let n = b.run("node.get", &json!({ "id": sel[0] })).unwrap();
    assert_eq!((n["width"].as_f64(), n["height"].as_f64()), (phone["width"].as_f64(), phone["height"].as_f64()), "the phone's screen");
    b.set_settings(Some(Settings { hidden: Vec::new(), roblox: false }));
    let tool = b.design_act("header", "frameTool", &json!({})).unwrap();
    assert!(tool["presets"].as_array().unwrap().iter().all(|p| p["device"].is_null()), "without Roblox mode: FigCraft's sizes");
}

fn x_of(b: &mut Bridge, id: &str) -> f64 {
    b.run("node.get", &json!({ "id": id })).unwrap()["x"].as_f64().unwrap()
}

#[test]
fn view_mode_selects_but_refuses_edits_and_an_agent_still_works() {
    let mut b = blank();
    let r = make(&mut b, "rectangle", 0.0, 0.0, 100.0, 100.0);
    b.run("select.set", &json!({ "ids": [] })).unwrap();
    b.tick(&[studcraft_bridge::Input::View { on: true }]);
    assert!(b.view_mode());
    let [x, y] = b.to_screen(50.0, 50.0);
    let none = Keys { ctrl: false, ..CTRL };
    let press = |kind: &str, x: f64| studcraft_bridge::Input::Pointer { kind: kind.into(), x, y, keys: none };
    let reply = b.tick(&[press("down", x), press("move", x + 40.0), press("up", x + 40.0)]);
    assert_eq!(b.selection(), vec![r.clone()], "a click still selects");
    assert!(reply.errors.is_empty(), "without an error each time: {:?}", reply.errors);
    assert_eq!(x_of(&mut b, &r), 0.0, "a drag moves nothing");
    let refused = b.run("node.set", &json!({ "ids": [r], "props": { "x": 30 } }));
    assert!(refused.is_err_and(|e| e.contains("View mode")), "a command is refused, saying why");
    assert!(matches!(b.toolbar(), studcraft_bridge::Toolbar::View { .. }), "the toolbar keeps Move and Hand");
    b.for_agent(|b| b.run("node.set", &json!({ "ids": [r], "props": { "x": 30 } }))).unwrap();
    assert_eq!(x_of(&mut b, &r), 30.0, "an agent's command goes through");
    assert!(b.view_mode(), "and View mode stays on");
    b.set_view(false).unwrap();
    let [x, y] = b.to_screen(80.0, 50.0);
    b.pointer("down", x, y, none).unwrap();
    b.pointer("move", x + 40.0, y, none).unwrap();
    b.pointer("up", x + 40.0, y, none).unwrap();
    assert!(x_of(&mut b, &r) > 30.0, "in Edit a drag moves it");
}

/// The phone's tab and marks for a button in a phone screen, after one tick.
fn phone_tick(b: &mut Bridge) -> studcraft_bridge::Reply {
    b.tick(&[studcraft_bridge::Input::Device { id: "phone".into() }])
}

#[test]
fn a_too_small_button_fails_on_the_phone_and_is_marked_and_the_dots_follow() {
    let mut b = blank();
    b.set_settings(Some(hiding(&[])));
    let screen = id(&b.run("studcraft.roblox.frame", &json!({ "device": "phone", "x": 0, "y": 0 })).unwrap());
    let button = id(&b
        .run("node.create", &json!({ "type": "frame", "x": 400, "y": 180, "width": 20, "height": 20, "parent": screen, "name": "BuyButton" }))
        .unwrap());
    // Sized for every screen (Scale, square kept square): only its size is wrong.
    let scale = json!({ "ids": [button], "props": { "constraints": { "horizontal": "scale", "vertical": "scale" }, "constrainProportions": true } });
    b.run("node.set", &scale).unwrap();
    b.run("select.set", &json!({ "ids": [button] })).unwrap();
    let reply = phone_tick(&mut b);
    let tabs = reply.devices.expect("the tabs, sent the first time");
    assert_eq!(tabs.device, "phone");
    assert_eq!(tabs.screen.as_ref().map(|s| s.id.as_str()), Some(screen.as_str()), "the screen the selection is in");
    let tab = |t: &studcraft_bridge::Tabs, d: &str| t.tabs.iter().find(|x| x.id == d).cloned().unwrap();
    assert!(tab(&tabs, "phone").dot == studcraft_bridge::TabDot::Fail && tab(&tabs, "phone").problems > 0, "too small to tap on a phone");
    assert_eq!(tab(&tabs, "pc").dot, studcraft_bridge::TabDot::Pass, "no tapping on a PC");

    let marks = reply.marks.expect("the phone over its screen");
    let inside = |outer: [f64; 4], inner: [f64; 4]| {
        inner[0] >= outer[0] && inner[1] >= outer[1] && inner[0] + inner[2] <= outer[0] + outer[2] && inner[1] + inner[3] <= outer[1] + outer[3]
    };
    let marked = marks.problems.iter().find(|p| p.fail).expect("the button is marked");
    assert!(marked.fix.contains("44"), "with its fix in plain words: {}", marked.fix);
    assert!(inside(marks.screen, marked.rect) && inside(marks.screen, marks.safe), "{marks:?}");
    assert!(marks.controls.len() == 2 && marks.controls.iter().all(|z| inside(marks.screen, z.rect)), "thumbstick and jump button");
    assert!(!marks.covered.is_empty(), "the top bar at least");
    assert!(phone_tick(&mut b).devices.is_none(), "unchanged tabs aren't sent again");

    b.run("node.set", &json!({ "ids": [button], "props": { "width": 120, "height": 120 } })).unwrap();
    let tabs = phone_tick(&mut b).devices.expect("the dots follow the edit");
    assert_eq!(tab(&tabs, "phone").dot, studcraft_bridge::TabDot::Pass);
    assert!(phone_tick(&mut b).marks.is_some_and(|m| m.problems.iter().all(|p| !p.fail)), "no longer marked");
    let report = b.roblox_report().expect("the Design panel's section");
    assert!(report.devices.iter().all(|d| d.passed));

    b.run("select.set", &json!({ "ids": [] })).unwrap();
    let tabs = phone_tick(&mut b).devices.expect("nothing selected");
    assert!(tabs.screen.is_none() && tabs.tabs.iter().all(|t| t.dot == studcraft_bridge::TabDot::None));
    b.set_settings(Some(Settings { hidden: Vec::new(), roblox: false }));
    assert!(phone_tick(&mut b).devices.is_none() && b.device_tabs().is_none(), "no tabs out of Roblox mode");
}

#[test]
fn send_to_studio_saves_the_plugins_file_under_a_safe_name() {
    let mut b = blank();
    let screen = id(&b.run("studcraft.roblox.frame", &json!({ "device": "pc", "x": 0, "y": 0, "name": "Shop: main/v2" })).unwrap());
    make(&mut b, "rectangle", 100.0, 100.0, 200.0, 80.0);
    let out = b.studio_export(&screen).unwrap();
    assert!(out.file_name.ends_with(".json") && !out.file_name.contains(['/', ':', '\\']), "{}", out.file_name);
    assert!(out.file_name.starts_with("Shop"), "named after the screen: {}", out.file_name);
    let file: Value = serde_json::from_str(&out.json).unwrap();
    assert_eq!(file["format"], "studcraft.roblox-gui", "the plugin's format");
    assert_eq!(file["version"], 1);
    assert_eq!(file["gui"]["class"], "ScreenGui");
    assert!(out.luau.contains(&out.gui), "the script builds the same GUI");
    assert!(b.studio_export("999999").is_err(), "no such layer");
}

#[test]
fn the_gallery_lists_screens_and_components_and_opens_one_on_its_page() {
    let mut b = blank();
    b.set_settings(Some(hiding(&[])));
    let screen = id(&b.run("studcraft.roblox.frame", &json!({ "device": "phone", "x": 0, "y": 0, "name": "Shop" })).unwrap());
    let card = make(&mut b, "frame", 1200.0, 0.0, 120.0, 80.0);
    b.run("component.create", &json!({ "ids": [card] })).unwrap();
    b.run("page.add", &json!({ "name": "Other" })).unwrap();
    b.run("page.select", &json!({ "index": 1 })).unwrap();
    let other = b.file().unwrap().page;

    let cards = b.gallery();
    let screens: Vec<_> = cards.iter().filter(|c| c.kind == "screen").collect();
    assert_eq!(screens.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), [screen.as_str()], "the component is no screen");
    assert!(screens[0].dot.is_some(), "in Roblox mode a screen shows its check");
    assert_eq!(cards.iter().filter(|c| c.kind == "component").count(), 1);
    assert!(cards.iter().all(|c| c.page != "Other"), "both are on the first page");

    b.reveal(&screen).unwrap();
    assert_eq!(b.selection(), std::slice::from_ref(&screen), "selected");
    assert_ne!(b.file().unwrap().page, other, "on its own page");
    let picture = b.thumbnail(&screen, 160).unwrap();
    assert!(picture.starts_with("data:image/png;base64,") && picture.len() > 200);
    assert!(b.reveal("999999").is_err());
}

#[test]
fn the_style_page_lists_styles_and_variables_and_describes_them_all() {
    let mut b = blank();
    let r = make(&mut b, "rectangle", 0.0, 0.0, 50.0, 50.0);
    b.run("style.create", &json!({ "type": "paint", "name": "Brand/Primary", "from": r })).unwrap();
    b.run("variable.createCollection", &json!({ "name": "Theme" })).unwrap();
    b.run("variable.create", &json!({ "collection": "Theme", "name": "accent", "type": "color", "value": "#ff8800" })).unwrap();
    let s = b.styles();
    let paint = s.styles.iter().find(|c| c.name == "Brand/Primary").expect("the paint style");
    assert!(paint.kind == "paint" && !paint.swatches.is_empty());
    let accent = s.variables.iter().find(|v| v.name == "accent").expect("the variable");
    assert!(accent.kind == "color" && accent.value.starts_with('#') && accent.collection == "Theme", "{accent:?}");
    let md = b.style_description();
    assert!(md.contains("Brand/Primary") && md.contains("accent") && md.contains(&accent.value), "{md}");
}

#[test]
fn a_device_turned_off_for_the_project_loses_its_tab_and_its_checks() {
    let mut b = blank();
    b.set_settings(Some(hiding(&[])));
    let screen = id(&b.run("studcraft.roblox.frame", &json!({ "device": "phone", "x": 0, "y": 0 })).unwrap());
    let button = id(&b
        .run("node.create", &json!({ "type": "frame", "x": 400, "y": 180, "width": 20, "height": 20, "parent": screen, "name": "BuyButton" }))
        .unwrap());
    b.run("select.set", &json!({ "ids": [button] })).unwrap();
    b.set_device("phone").unwrap();
    b.run("studcraft.project.devices", &json!({ "devices": ["pc", "console"] })).unwrap();
    let tabs = b.device_tabs().expect("Roblox mode");
    let ids: Vec<&str> = tabs.tabs.iter().map(|t| t.id).collect();
    assert_eq!(ids, ["pc", "console"], "no Phone tab");
    assert_ne!(tabs.device, "phone", "the chosen tab moves to a device that is on");
    assert!(b.set_device("phone").is_err(), "a device turned off can't be chosen");
    let report = b.roblox_report().expect("the Design panel's section");
    assert!(report.devices.iter().all(|d| d.id != "phone"), "the phone isn't checked: its too-small button doesn't count");
    b.run("studcraft.project.devices", &json!({ "devices": ["pc", "phone", "console"] })).unwrap();
    assert_eq!(b.device_tabs().map(|t| t.tabs.len()), Some(3), "turned back on");
}

#[test]
fn an_agents_first_gui_in_a_new_file_asks_about_icons_in_the_window() {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    // An agent makes a file and its first screen before the window has shown the file.
    b.run("file.new", &json!({})).unwrap();
    b.run("studcraft.agent.instructions", &json!({})).unwrap();
    let reply = b.tick(&[]);
    assert!(reply.ui.iter().any(|r| r.kind == "studcraft.iconChoice"), "the window gets the icon question");
    b.run("studcraft.project.iconSource", &json!({"source": "builtin"})).unwrap();
    b.run("studcraft.agent.instructions", &json!({})).unwrap();
    assert!(!b.tick(&[]).ui.iter().any(|r| r.kind == "studcraft.iconChoice"), "asked once: the choice is saved");
}
