//! Step 6: the right-click menu holds what FigCraft's does for what is under the pointer (the pick,
//! the items added or swapped, Select layer), and its clipboard items use the system clipboard as
//! FigCraft's app does.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Click, ContextMenu, Keys, MemoryClipboard, MenuEntry};

const CTRL: Keys = Keys { shift: false, alt: false, ctrl: true, meta: false };

fn blank() -> (Bridge, Arc<Mutex<MemoryClipboard>>) {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    let clip = Arc::new(Mutex::new(MemoryClipboard::default()));
    b.set_clipboard(Box::new(clip.clone()));
    (b, clip)
}

fn id(v: &Value) -> String {
    match &v["id"] {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// A layer of `kind` at page (`x`, `y`), 100 by 100.
fn make(b: &mut Bridge, kind: &str, x: f64, y: f64) -> String {
    id(&b.run("node.create", &json!({ "type": kind, "x": x, "y": y, "width": 100, "height": 100 })).unwrap())
}

fn node(b: &mut Bridge, id: &str) -> Value {
    b.run("node.get", &json!({ "id": id })).unwrap()
}

/// Every item (submenus' too) as (id, enabled, why).
fn items(m: &ContextMenu) -> Vec<(String, bool, Option<String>)> {
    fn walk(entries: &[MenuEntry], out: &mut Vec<(String, bool, Option<String>)>) {
        for e in entries {
            match e {
                MenuEntry::Item { id, enabled, why, .. } => out.push((id.clone(), *enabled, why.clone())),
                MenuEntry::Submenu { items, .. } => walk(items, out),
                MenuEntry::Separator => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&m.items, &mut out);
    out
}

fn ids(m: &ContextMenu) -> Vec<String> {
    items(m).into_iter().map(|(id, ..)| id).collect()
}

fn at(b: &Bridge, x: f64, y: f64) -> [f64; 2] {
    b.to_screen(x, y)
}

#[test]
fn a_right_click_on_a_locked_layer_picks_it_and_lock_unlock_unlocks_it() {
    let (mut b, _) = blank();
    let lower = make(&mut b, "rectangle", 100.0, 100.0);
    let upper = make(&mut b, "rectangle", 150.0, 150.0);
    b.run("object.toggleLock", &json!({ "ids": [upper] })).unwrap();
    assert_eq!(node(&mut b, &upper)["locked"], json!(true));
    b.run("select.none", &json!({})).unwrap();
    let [x, y] = at(&b, 200.0, 200.0);
    let m = b.context_menu_canvas(x, y, false);
    assert_eq!(b.selection(), vec![upper.clone()], "the locked layer under the pointer is picked");
    assert!(ids(&m).contains(&"object.toggleLock".to_string()));
    b.context_menu_run("object.toggleLock", m.at).unwrap();
    assert_ne!(node(&mut b, &upper)["locked"], json!(true), "Lock/Unlock unlocked it");
    assert_ne!(node(&mut b, &lower)["locked"], json!(true), "the other layer is untouched");
}

#[test]
fn a_right_click_on_a_selected_layer_keeps_the_whole_selection() {
    let (mut b, _) = blank();
    let a = make(&mut b, "rectangle", 100.0, 100.0);
    let c = make(&mut b, "rectangle", 300.0, 100.0);
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    let [x, y] = at(&b, 150.0, 150.0);
    b.context_menu_canvas(x, y, false);
    assert_eq!(b.selection().len(), 2, "both stay selected");
}

#[test]
fn select_layer_lists_the_layers_under_the_pointer_only_when_there_are_two() {
    let (mut b, _) = blank();
    let lower = make(&mut b, "rectangle", 100.0, 100.0);
    let [x, y] = at(&b, 120.0, 120.0);
    assert!(b.context_menu_canvas(x, y, false).select_layer.is_empty(), "one layer: no Select layer");
    let upper = make(&mut b, "rectangle", 110.0, 110.0);
    b.run("object.toggleLock", &json!({ "ids": [upper] })).unwrap();
    b.run("select.set", &json!({ "ids": [lower] })).unwrap();
    let m = b.context_menu_canvas(x, y, false);
    assert_eq!(b.selection(), vec![upper.clone()], "the right-click picked the top one");
    let rows: Vec<&str> = m.select_layer.iter().map(|r| r.id.as_str()).collect();
    assert!(rows.contains(&lower.as_str()) && rows.contains(&upper.as_str()), "both layers are listed");
    let row = |id: &str| m.select_layer.iter().find(|r| r.id == id).unwrap();
    assert!(row(&upper).locked && !row(&lower).locked, "the locked one is marked");
    assert!(row(&upper).checked && !row(&lower).checked, "the selected one is checked");
    b.context_menu_select(&lower).unwrap();
    assert_eq!(b.selection(), vec![lower], "picking a row selects it");
}

#[test]
fn an_instance_offers_go_to_main_component_instead_of_create_component() {
    let (mut b, _) = blank();
    let r = make(&mut b, "rectangle", 100.0, 100.0);
    let main = id(&b.run("component.create", &json!({ "ids": [r] })).unwrap());
    let main = if main == "null" { b.selection()[0].clone() } else { main };
    let inst = id(&b.run("instance.place", &json!({ "component": main.parse::<u64>().unwrap(), "x": 500, "y": 400 })).unwrap());
    // Its layer row (on the canvas a top-level instance is a board: a click picks what it holds).
    let m = b.context_menu_layer(&Click { id: inst, shift: false, toggle: false, filter: String::new() }, -100.0, 50.0).unwrap();
    assert!(ids(&m).contains(&"component.goToMain".to_string()), "an instance reaches its main");
    assert!(!ids(&m).contains(&"component.create".to_string()), "not offered for an instance");
}

#[test]
fn a_frame_on_the_page_offers_convert_to_section_after_wrap_in_section() {
    let (mut b, _) = blank();
    make(&mut b, "frame", 100.0, 100.0);
    let [x, y] = at(&b, 150.0, 150.0);
    let m = b.context_menu_canvas(x, y, false);
    let list = ids(&m);
    let wrap = list.iter().position(|i| i == "object.wrapInSection").unwrap();
    assert_eq!(list.get(wrap + 1).map(String::as_str), Some("object.convertToSection"));
}

#[test]
fn the_empty_canvas_gives_the_canvas_items_with_what_studcraft_lacks_greyed() {
    let (mut b, _) = blank();
    make(&mut b, "rectangle", 100.0, 100.0);
    b.run("select.none", &json!({})).unwrap();
    let [x, y] = at(&b, 600.0, 500.0);
    let m = b.context_menu_canvas(x, y, false);
    assert!(b.selection().is_empty(), "nothing is picked on the empty canvas");
    let all = items(&m);
    assert_eq!(all.first().map(|i| i.0.as_str()), Some("edit.paste"), "Paste here comes first");
    assert!(all.iter().any(|i| i.0 == "select.all" && i.1), "Select all runs");
    assert!(!all.iter().any(|i| i.0 == "edit.copy"), "no Copy without a selection");
    let rulers = all.iter().find(|i| i.0 == "view.rulers").unwrap();
    assert!(!rulers.1 && rulers.2.is_some(), "Rulers is greyed with the reason");
}

#[test]
fn a_layer_row_selects_its_layer_and_the_menu_acts_on_it() {
    let (mut b, _) = blank();
    let a = make(&mut b, "rectangle", 100.0, 100.0);
    let c = make(&mut b, "rectangle", 300.0, 100.0);
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let m = b.context_menu_layer(&Click { id: c.clone(), shift: false, toggle: false, filter: String::new() }, -100.0, 50.0).unwrap();
    assert_eq!(b.selection(), vec![c], "the row's layer is selected alone");
    assert!(m.select_layer.is_empty(), "no Select layer off the canvas");
    assert!(ids(&m).contains(&"edit.delete".to_string()));
}

#[test]
fn the_keyboard_opens_the_menu_below_the_selection() {
    let (mut b, _) = blank();
    make(&mut b, "rectangle", 100.0, 100.0);
    let bottom = at(&b, 100.0, 200.0)[1];
    let m = b.context_menu_keyboard(None);
    assert!(m.at[1] > bottom, "below the selection");
    b.run("select.none", &json!({})).unwrap();
    let m = b.context_menu_keyboard(None);
    assert_eq!(m.at, [400.0, 300.0], "nothing selected: the canvas's middle");
}

#[test]
fn copy_link_puts_the_layers_link_on_the_clipboard() {
    let (mut b, clip) = blank();
    let r = make(&mut b, "rectangle", 100.0, 100.0);
    b.context_menu_run("edit.copyLink", [0.0, 0.0]).unwrap();
    let text = clip.lock().unwrap().text.clone().unwrap();
    assert!(text.ends_with(&format!("/{r}")), "the link names the layer: {text}");
}

#[test]
fn paste_here_puts_our_copy_at_the_point() {
    let (mut b, _) = blank();
    let r = make(&mut b, "rectangle", 100.0, 100.0);
    b.key("c", CTRL, false).unwrap();
    b.run("select.none", &json!({})).unwrap();
    let [x, y] = at(&b, 500.0, 300.0);
    let m = b.context_menu_canvas(x, y, false);
    assert!(b.selection().is_empty(), "the empty canvas was right-clicked");
    b.context_menu_run("edit.paste", m.at).unwrap();
    let pasted = b.selection();
    assert_eq!(pasted.len(), 1);
    assert_ne!(pasted[0], r, "a new layer");
    let n = node(&mut b, &pasted[0]);
    assert_eq!(n["type"], node(&mut b, &r)["type"], "our layer, not its SVG");
    let (px, py) = (n["x"].as_f64().unwrap(), n["y"].as_f64().unwrap());
    assert!((px - 500.0).abs() < 1.0 && (py - 300.0).abs() < 1.0, "its top-left at the point: {px},{py}");
}

#[test]
fn copy_mirrors_text_layers_text_and_another_apps_text_pastes_as_text() {
    let (mut b, clip) = blank();
    let t = id(&b.run("text.create", &json!({ "text": "Hello", "x": 100, "y": 100 })).unwrap());
    b.run("select.set", &json!({ "ids": [t] })).unwrap();
    b.key("c", CTRL, false).unwrap();
    assert_eq!(clip.lock().unwrap().text.as_deref(), Some("Hello"), "other apps get the text");
    clip.lock().unwrap().text = Some("From another app".into());
    b.key("v", CTRL, false).unwrap();
    let pasted = b.selection();
    assert_eq!(pasted.len(), 1);
    assert_ne!(pasted[0], t);
    let n = node(&mut b, &pasted[0]);
    assert_eq!(n["type"].as_str().map(str::to_lowercase).as_deref(), Some("text"));
    assert!(n.to_string().contains("From another app"), "the other app's text became a text layer");
}
