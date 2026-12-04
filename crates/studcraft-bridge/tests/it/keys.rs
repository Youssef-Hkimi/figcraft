//! Keys on the canvas follow FigCraft's canvas: Escape ends a pen path and steps out of editing
//! before it deselects, Enter places a shape with a shape tool, the arrows nudge, number keys set
//! the opacity, and a held key doesn't run its command again.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Keys, Toolbar};

const NONE: Keys = Keys { shift: false, alt: false, ctrl: false, meta: false };

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn rect(b: &mut Bridge) -> Value {
    let r = b.run("node.create", &json!({ "type": "rectangle", "x": 100, "y": 100, "width": 80, "height": 60 })).unwrap();
    b.run("select.set", &json!({ "ids": [r["id"]] })).unwrap();
    r["id"].clone()
}

fn get(b: &mut Bridge, id: &Value, key: &str) -> f64 {
    b.run("node.get", &json!({ "id": id })).unwrap()[key].as_f64().unwrap()
}

fn key(b: &mut Bridge, k: &str, keys: Keys) -> Option<String> {
    b.key(k, keys, false).unwrap()
}

#[test]
fn escape_ends_a_pen_path_then_leaves_editing_then_deselects() {
    let mut b = blank();
    b.choose_tool("pen", Some("pen")).unwrap();
    for (x, y) in [(100.0, 100.0), (200.0, 80.0), (220.0, 200.0)] {
        b.pointer("down", x, y, NONE).unwrap();
        b.pointer("up", x, y, NONE).unwrap();
    }
    key(&mut b, "Escape", NONE);
    assert!(matches!(b.toolbar(), Toolbar::Edit { .. }), "the path is kept and edited");
    let path = b.selection();
    assert_eq!(path.len(), 1);
    key(&mut b, "Escape", NONE);
    assert!(matches!(b.toolbar(), Toolbar::Main { .. }), "out of editing");
    assert_eq!(b.selection(), path, "still selected");
    key(&mut b, "Escape", NONE);
    assert!(b.selection().is_empty(), "then Escape deselects");
}

#[test]
fn enter_places_a_shape_with_a_shape_tool_and_edits_a_selected_one() {
    let mut b = blank();
    b.choose_tool("ellipse", Some("shape")).unwrap();
    let before = b.layers(0).len();
    key(&mut b, "Enter", NONE);
    assert!(b.layers(0).len() > before, "an ellipse is placed in the middle of the view");
    b.choose_tool("move", None).unwrap();
    rect(&mut b);
    key(&mut b, "Enter", NONE);
    assert!(matches!(b.toolbar(), Toolbar::Edit { .. }), "the rectangle is edited as a vector");
}

#[test]
fn arrows_nudge_and_resize_the_selection() {
    let mut b = blank();
    let r = rect(&mut b);
    let (x, w) = (get(&mut b, &r, "x"), get(&mut b, &r, "width"));
    key(&mut b, "ArrowRight", NONE);
    let small = get(&mut b, &r, "x") - x;
    assert!(small > 0.0, "nudged right");
    key(&mut b, "ArrowRight", Keys { shift: true, ..NONE });
    assert!(get(&mut b, &r, "x") - x - small > small, "Shift nudges further");
    key(&mut b, "ArrowRight", Keys { ctrl: true, ..NONE });
    assert!(get(&mut b, &r, "width") > w, "Ctrl+arrow resizes");
}

#[test]
fn number_keys_set_the_opacity() {
    let mut b = blank();
    let r = rect(&mut b);
    key(&mut b, "5", NONE);
    let half = get(&mut b, &r, "opacity");
    assert!(half < 1.0, "one key sets tens of percent: {half}");
}

#[test]
fn a_held_key_runs_its_command_once() {
    let mut b = blank();
    rect(&mut b);
    let ctrl = Keys { ctrl: true, ..NONE };
    assert!(key(&mut b, "d", ctrl).is_some(), "Ctrl+D duplicates");
    let after = b.layers(0).len();
    assert_eq!(b.key("d", ctrl, true).unwrap(), None, "the repeat is ignored");
    assert_eq!(b.layers(0).len(), after);
}
