//! The app shell's engine side: saving goes through FigCraft's commands and asks the interface for
//! a Save as dialog when a file has no place yet; the layers panel's rules (ported from FigCraft's
//! panel) list, select, reveal and drop as FigCraft's does.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Click, Drop, Keys};

fn temp_file(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("studcraft-bridge-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}.studcraft")).to_string_lossy().into_owned()
}

fn asked(b: &mut Bridge, kind: &str) -> bool {
    b.take_ui_requests().iter().any(|r| r.kind == kind)
}

#[test]
fn saving_a_new_file_asks_for_a_place_then_saves_there_and_opens_again() {
    let mut b = Bridge::new();
    b.run("file.new", &json!({})).unwrap();
    let f = b.file().unwrap();
    assert!(!f.saved && !f.unsaved, "a new file has no place yet and nothing to save");

    assert!(b.run("file.save", &json!({})).is_err(), "no place to save to yet");
    assert!(asked(&mut b, "dialog.saveAs"), "Save asks the interface for a Save as dialog");

    b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 40 })).unwrap();
    assert!(b.file().unwrap().unsaved, "an edit is an unsaved change");
    let path = temp_file("save");
    b.run("file.saveAs", &json!({ "path": path })).unwrap();
    let f = b.file().unwrap();
    assert!(f.saved && !f.unsaved, "saved: {f:?}");

    // Ctrl+S after an edit saves to the same place without asking.
    b.run("node.create", &json!({ "type": "ellipse", "x": 60, "y": 0, "width": 40, "height": 40 })).unwrap();
    assert!(b.file().unwrap().unsaved);
    b.key("s", Keys { ctrl: true, ..Keys::default() }, false).unwrap();
    assert!(!b.file().unwrap().unsaved, "Ctrl+S saved");
    assert!(!asked(&mut b, "dialog.saveAs"), "and asked nothing");

    let layers = b.layers(0).len();
    let open = b.file().unwrap().count;
    b.run("file.close", &json!({})).unwrap();
    assert_eq!(b.file().map_or(0, |f| f.count), open - 1, "closed");
    b.open_path(&path).unwrap();
    assert_eq!(b.layers(0).len(), layers, "the saved layers come back");
}

#[test]
fn closing_a_file_with_unsaved_changes_asks_first() {
    let mut b = Bridge::new();
    b.run("file.new", &json!({})).unwrap();
    b.run("node.create", &json!({ "type": "rectangle", "width": 40, "height": 40 })).unwrap();
    assert!(b.any_unsaved());
    assert!(b.run("file.close", &json!({})).is_err(), "not closed");
    assert!(asked(&mut b, "dialog.unsaved"));
    b.run("file.close", &json!({ "force": true })).unwrap();
    assert!(!b.any_unsaved());
}

/// Frame A (Rect 1, Rect 2) and Frame B (Rect 3, Rect 4) on a new file's page.
fn two_frames(b: &mut Bridge) -> Value {
    b.run("file.new", &json!({})).unwrap();
    let frame = |name: &str, x: f64, kids: [&str; 2]| {
        json!({ "type": "frame", "name": name, "x": x, "y": 0, "width": 200, "height": 200, "children": [
            { "type": "rectangle", "name": kids[0], "x": 10, "y": 10, "width": 40, "height": 40 },
            { "type": "rectangle", "name": kids[1], "x": 60, "y": 10, "width": 40, "height": 40 },
        ]})
    };
    let a = b.run("node.create", &frame("Frame A", 0.0, ["Rect 1", "Rect 2"])).unwrap();
    let c = b.run("node.create", &frame("Frame B", 300.0, ["Rect 3", "Rect 4"])).unwrap();
    b.run("select.none", &json!({})).unwrap();
    json!({ "a": a, "b": c })
}

fn id_of(b: &mut Bridge, name: &str) -> String {
    b.run("node.find", &json!({ "name": name })).unwrap()["ids"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|v| {
            let id = v.as_u64().map(|n| n.to_string()).or_else(|| v.as_str().map(str::to_string))?;
            (b.layers(9).iter().any(|l| l.id == id && l.name == name)).then_some(id)
        })
        .unwrap()
}

fn selected_names(b: &mut Bridge) -> Vec<String> {
    let sel = b.selection();
    b.layers(9).into_iter().filter(|l| sel.contains(&l.id)).map(|l| l.name).collect()
}

#[test]
fn a_shift_range_across_frames_keeps_a_frame_and_not_its_children() {
    let mut b = Bridge::new();
    two_frames(&mut b);
    let (fa, fb) = (id_of(&mut b, "Frame A"), id_of(&mut b, "Frame B"));
    b.layer_open(&fa, true, false).unwrap();
    b.layer_open(&fb, true, false).unwrap();
    let names: Vec<String> = b.layer_rows("").rows.into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["Frame B", "Rect 4", "Rect 3", "Frame A", "Rect 2", "Rect 1"], "the top of the stack first");

    let r4 = id_of(&mut b, "Rect 4");
    let r2 = id_of(&mut b, "Rect 2");
    b.layer_click(&Click { id: r4, ..Click::default() }).unwrap();
    b.layer_click(&Click { id: r2, shift: true, ..Click::default() }).unwrap();
    let sel = selected_names(&mut b);
    assert!(sel.contains(&"Rect 4".into()) && sel.contains(&"Frame A".into()), "the range: {sel:?}");
    assert!(!sel.contains(&"Rect 2".into()), "Rect 2 is covered by Frame A: {sel:?}");

    // Ctrl toggles a row out of the selection and back.
    let r3 = id_of(&mut b, "Rect 3");
    b.layer_click(&Click { id: r3.clone(), toggle: true, ..Click::default() }).unwrap();
    assert!(!selected_names(&mut b).contains(&"Rect 3".into()));
    b.layer_click(&Click { id: r3, toggle: true, ..Click::default() }).unwrap();
    assert!(selected_names(&mut b).contains(&"Rect 3".into()));
}

#[test]
fn a_canvas_selection_opens_the_rows_above_it_once() {
    let mut b = Bridge::new();
    two_frames(&mut b);
    let rows = b.layer_rows("");
    assert_eq!(rows.rows.len(), 2, "closed frames list only themselves");
    let r1 = id_of(&mut b, "Rect 1");
    b.run("select.set", &json!({ "ids": [r1] })).unwrap();
    let rows = b.layer_rows("");
    assert!(rows.rows.iter().any(|r| r.id == r1 && r.selected), "Rect 1 is listed, selected");
    assert_eq!(rows.reveal.as_deref(), Some(r1.as_str()), "and scrolled to");
    assert!(b.layer_rows("").reveal.is_none(), "only once");

    // Closing its frame again is the user's choice: the same selection doesn't reopen it.
    let fa = id_of(&mut b, "Frame A");
    b.layer_open(&fa, false, false).unwrap();
    assert!(!b.layer_rows("").rows.iter().any(|r| r.id == r1));
}

#[test]
fn a_name_filter_lists_matching_layers_flat() {
    let mut b = Bridge::new();
    two_frames(&mut b);
    let rows = b.layer_rows("rect");
    assert_eq!(rows.rows.len(), 4);
    assert!(rows.rows.iter().all(|r| r.depth == 0));
}

#[test]
fn dropping_rows_into_a_frame_keeps_their_order() {
    let mut b = Bridge::new();
    two_frames(&mut b);
    let (fa, fb) = (id_of(&mut b, "Frame A"), id_of(&mut b, "Frame B"));
    b.layer_open(&fa, true, false).unwrap();
    b.layer_open(&fb, true, false).unwrap();
    let (r3, r4) = (id_of(&mut b, "Rect 3"), id_of(&mut b, "Rect 4"));
    b.layer_drop(&Drop { ids: vec![r3.clone(), r4.clone()], target: fa.clone(), zone: 0, filter: String::new() }).unwrap();
    let names: Vec<String> = b.layer_rows("").rows.into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["Frame B", "Frame A", "Rect 4", "Rect 3", "Rect 2", "Rect 1"], "moved in, on top, in the same order");

    // Below Rect 1: the bottom of Frame A's stack.
    let r1 = id_of(&mut b, "Rect 1");
    b.layer_drop(&Drop { ids: vec![r4], target: r1, zone: 1, filter: String::new() }).unwrap();
    let names: Vec<String> = b.layer_rows("").rows.into_iter().map(|r| r.name).collect();
    assert_eq!(names.last().map(String::as_str), Some("Rect 4"));
}

#[test]
fn arrow_keys_walk_the_rows_and_open_them() {
    let mut b = Bridge::new();
    two_frames(&mut b);
    assert!(b.layer_key("ArrowDown", false, "").unwrap());
    assert_eq!(selected_names(&mut b), ["Frame B"], "Down starts at the top");
    b.layer_key("ArrowRight", false, "").unwrap();
    assert!(b.layer_rows("").rows.iter().any(|r| r.name == "Rect 4"), "Right opens the row");
    b.layer_key("ArrowRight", false, "").unwrap();
    assert_eq!(selected_names(&mut b), ["Rect 4"], "then goes to its first child");
    b.layer_key("ArrowDown", true, "").unwrap();
    assert_eq!(selected_names(&mut b).len(), 2, "Shift+Down extends");
    b.layer_key("ArrowLeft", false, "").unwrap();
    assert_eq!(selected_names(&mut b), ["Frame B"], "Left goes to the parent");
}
