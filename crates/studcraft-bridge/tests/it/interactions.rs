//! Step 3: what the canvas draws on top follows FigCraft's rules (outlines, handles, hover,
//! measuring), and input reaches the engine as FigCraft's canvas sends it (modifier changes
//! mid-gesture, frame labels, the edge pan).

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Keys, LabelBox};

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

/// A layer of `kind` at page (`x`, `y`), 100 by 100, with `props`.
fn make(b: &mut Bridge, kind: &str, x: f64, y: f64, extra: Value) -> String {
    let mut p = json!({ "type": kind, "x": x, "y": y, "width": 100, "height": 100 });
    if let (Some(p), Some(e)) = (p.as_object_mut(), extra.as_object()) {
        p.extend(e.clone());
    }
    id(&b.run("node.create", &p).unwrap())
}

fn select(b: &mut Bridge, ids: &[&str]) {
    b.run("select.set", &json!({ "ids": ids })).unwrap();
}

fn xy(b: &mut Bridge, id: &str) -> (f64, f64) {
    let n = b.run("node.get", &json!({ "id": id })).unwrap();
    (n["x"].as_f64().unwrap(), n["y"].as_f64().unwrap())
}

const NONE: Keys = Keys { shift: false, alt: false, ctrl: false, meta: false };

#[test]
fn outlines_follow_the_shape_and_a_multi_selection_gets_a_box() {
    let mut b = blank();
    let rect = make(&mut b, "rectangle", 0.0, 0.0, json!({}));
    let ellipse = make(&mut b, "ellipse", 200.0, 0.0, json!({}));
    let rounded = make(&mut b, "rectangle", 400.0, 0.0, json!({ "props": { "cornerRadius": 16 } }));
    let curved = |d: &str| d.contains('C') || d.contains('Q');

    select(&mut b, &[&rect]);
    let o = b.overlay();
    assert!(o.outlines.len() == 1 && !curved(&o.outlines[0]), "a rectangle's outline is its box: {:?}", o.outlines);
    assert!(!o.boxed && o.handles == 4 && o.size_text.is_some());

    select(&mut b, &[&ellipse]);
    assert!(curved(&b.overlay().outlines[0]), "an ellipse's outline is a curve");
    select(&mut b, &[&rounded]);
    assert!(curved(&b.overlay().outlines[0]), "rounded corners are curved");

    select(&mut b, &[&rect, &ellipse]);
    let o = b.overlay();
    assert_eq!(o.outlines.len(), 2, "one outline per selected layer");
    assert!(o.boxed && o.selection.is_some(), "and the box around both");
}

#[test]
fn a_layer_in_a_locked_frame_has_no_handles() {
    let mut b = blank();
    let frame = make(&mut b, "frame", 0.0, 0.0, json!({ "width": 300, "height": 300 }));
    let child = make(&mut b, "rectangle", 20.0, 20.0, json!({ "parent": frame }));
    select(&mut b, &[&child]);
    assert_eq!(b.overlay().handles, 4);
    b.run("node.set", &json!({ "id": frame, "locked": true })).unwrap();
    select(&mut b, &[&child]);
    let o = b.overlay();
    assert!(o.selection.is_some() && o.handles == 0, "locked by its frame: outline, no handles");
}

#[test]
fn hover_outlines_only_what_is_not_selected() {
    let mut b = blank();
    let a = make(&mut b, "rectangle", 0.0, 0.0, json!({}));
    let c = make(&mut b, "rectangle", 200.0, 0.0, json!({}));
    select(&mut b, &[&a]);
    let [x, y] = b.to_screen(250.0, 50.0);
    b.pointer("hover", x, y, NONE).unwrap();
    assert!(b.overlay().hover.is_some(), "the other layer is outlined");
    let [x, y] = b.to_screen(50.0, 50.0);
    b.pointer("hover", x, y, NONE).unwrap();
    assert!(b.overlay().hover.is_none(), "the selected layer isn't outlined twice");
    let _ = c;
}

#[test]
fn holding_alt_over_another_layer_measures_instead_of_showing_handles() {
    let mut b = blank();
    let a = make(&mut b, "rectangle", 0.0, 0.0, json!({}));
    make(&mut b, "rectangle", 200.0, 0.0, json!({}));
    select(&mut b, &[&a]);
    let [x, y] = b.to_screen(250.0, 50.0);
    b.pointer("hover", x, y, NONE).unwrap();
    assert!(b.overlay().measure_box.is_none());
    // Alt pressed with the pointer still: the measurement shows at once.
    b.modifiers(Keys { alt: true, ..NONE }).unwrap();
    let o = b.overlay();
    assert!(o.measure_box.is_some(), "the layer measured to is boxed");
    assert!(o.guides.iter().any(|g| g.label.is_some()), "with a distance on a guide");
    assert!(o.handles == 0 && o.size_text.is_none() && o.hover.is_none(), "no handles, size label or hover while measuring");
    b.modifiers(NONE).unwrap();
    assert!(b.overlay().measure_box.is_none(), "letting go of Alt ends it");
}

#[test]
fn shift_pressed_mid_drag_keeps_the_move_on_one_axis() {
    let mut b = blank();
    let a = make(&mut b, "rectangle", 0.0, 0.0, json!({}));
    let start = xy(&mut b, &a);
    let [x, y] = b.to_screen(50.0, 50.0);
    b.pointer("down", x, y, NONE).unwrap();
    for i in 1..=8 {
        b.pointer("move", x + 10.0 * f64::from(i), y + 3.0 * f64::from(i), NONE).unwrap();
    }
    let free = xy(&mut b, &a);
    assert!(free.0 > start.0 && free.1 > start.1, "a free drag moves both ways: {free:?}");
    b.modifiers(Keys { shift: true, ..NONE }).unwrap();
    let held = xy(&mut b, &a);
    assert!(held.0 > start.0 && (held.1 - start.1).abs() < 1e-6, "Shift keeps it level, without moving the mouse: {held:?}");
    b.pointer("up", x + 80.0, y + 24.0, Keys { shift: true, ..NONE }).unwrap();
}

#[test]
fn a_drag_held_past_the_edge_pans_and_the_layer_keeps_up() {
    let mut b = blank();
    let a = make(&mut b, "rectangle", 0.0, 0.0, json!({}));
    let [x, y] = b.to_screen(50.0, 50.0);
    b.pointer("down", x, y, NONE).unwrap();
    b.pointer("move", x + 20.0, y, NONE).unwrap();
    b.pointer("move", 820.0, y, NONE).unwrap();
    let mut errors = Vec::new();
    let before = (b.to_screen(0.0, 0.0), xy(&mut b, &a));
    let mut again = false;
    for _ in 0..5 {
        again = b.autopan(&mut errors);
    }
    let after = (b.to_screen(0.0, 0.0), xy(&mut b, &a));
    assert!(errors.is_empty(), "{errors:?}");
    assert!(again, "it goes on while the pointer stays there");
    assert!(after.0[0] < before.0[0], "the view panned right: {before:?} -> {after:?}");
    assert!(after.1.0 > before.1.0, "the layer went with the pointer");
    b.pointer("up", 820.0, y, NONE).unwrap();
    assert!(!b.autopan(&mut errors), "no pan once let go");
}

#[test]
fn a_press_on_a_frames_name_label_selects_the_frame() {
    let mut b = blank();
    let frame = make(&mut b, "frame", 0.0, 0.0, json!({ "width": 300, "height": 200 }));
    b.run("select.none", &json!({})).unwrap();
    let label = b.overlay().labels.into_iter().find(|l| l.id == frame).unwrap();
    // The label as the interface draws it: upright, just above the frame's top-left corner.
    let [cx, cy] = label.corner;
    let q = [[cx, cy - 18.0], [cx + 60.0, cy - 18.0], [cx + 60.0, cy - 4.0], [cx, cy - 4.0]];
    b.set_labels(&[LabelBox { id: frame.clone(), q }]);
    b.pointer("down", cx + 20.0, cy - 10.0, NONE).unwrap();
    b.pointer("up", cx + 20.0, cy - 10.0, NONE).unwrap();
    assert_eq!(b.selection(), vec![frame], "the press on its label picked the frame");
}

#[test]
fn moving_a_layer_near_anothers_edge_shows_a_snapping_guide() {
    let mut b = blank();
    make(&mut b, "rectangle", 300.0, 0.0, json!({}));
    let a = make(&mut b, "rectangle", 0.0, 200.0, json!({}));
    select(&mut b, &[&a]);
    let [x, y] = b.to_screen(50.0, 250.0);
    b.pointer("down", x, y, NONE).unwrap();
    // Its left edge comes to 3 points short of the other's left edge: it snaps there.
    let [tx, _] = b.to_screen(347.0, 250.0);
    for i in 1..=10 {
        b.pointer("move", x + (tx - x) * f64::from(i) / 10.0, y, NONE).unwrap();
    }
    let o = b.overlay();
    assert!((xy(&mut b, &a).0 - 300.0).abs() < 1e-6, "snapped: {:?}", xy(&mut b, &a));
    assert!(!o.guides.is_empty(), "a guide shows where it snapped");
    b.pointer("up", tx, y, NONE).unwrap();
}
