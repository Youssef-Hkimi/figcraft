//! Step 5: the Fill and Stroke sections and the colour picker follow FigCraft's: a mixed paint list
//! shows as Mixed, a picker drag lands as one undo step, a picker field and a hex edit go through the
//! bridge's colour maths, and stroke settings show only once there is a stroke.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn rect(b: &mut Bridge, fill: &str) -> Value {
    let id = b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 30 })).unwrap()["id"].clone();
    b.run("fill.set", &json!({ "ids": [id], "index": 0, "color": fill })).unwrap();
    id
}

fn fill_hex(b: &mut Bridge, id: &Value) -> String {
    let fill = &b.run("node.get", &json!({ "id": id })).unwrap()["fills"][0];
    serde_json::to_string(fill).unwrap()
}

fn target(id: &Value) -> Value {
    json!({ "t": "paint", "fills": true, "index": 0, "ids": [id] })
}

#[test]
fn layers_with_different_fill_lists_show_mixed_and_a_shared_list_shows_its_rows() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, "#FF0000"), rect(&mut b, "#0000FF"));
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    let fill = b.design().fill.unwrap();
    assert!(fill.rows.is_none() && fill.empty, "Mixed: no rows, the title dim");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let fill = b.design().fill.unwrap();
    let rows = fill.rows.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].paint.label, "FF0000");
}

#[test]
fn a_picker_drag_changes_the_colour_live_and_lands_as_one_undo_step() {
    let mut b = blank();
    let a = rect(&mut b, "#FF0000");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let before = fill_hex(&mut b, &a);
    for s in [0.2, 0.4, 0.6] {
        let edit = json!({ "t": "color", "color": { "hsb": [200.0, s, 0.8] } });
        b.design_act("paints", "edit", &json!({ "target": target(&a), "edit": edit, "phase": "live" })).unwrap();
    }
    let during = fill_hex(&mut b, &a);
    assert_ne!(during, before, "the colour follows the drag");
    let edit = json!({ "t": "color", "color": { "hsb": [200.0, 0.7, 0.8] } });
    let out = b.design_act("paints", "edit", &json!({ "target": target(&a), "edit": edit, "phase": "done" })).unwrap();
    assert!(out["key"].is_string(), "the edited colour's key comes back");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(fill_hex(&mut b, &a), before, "one undo puts the first colour back");
}

#[test]
fn the_picker_shows_the_paint_and_closes_once_its_layers_are_not_selected() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, "#336699"), rect(&mut b, "#336699"));
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let p = b.design_act("paints", "picker", &json!({ "target": target(&a) })).unwrap();
    assert_eq!(p["paint"]["color"]["hex"], "336699");
    assert!(p["contrast"].is_object(), "one layer's own solid fill shows its contrast");
    b.run("select.set", &json!({ "ids": [c] })).unwrap();
    assert!(b.design_act("paints", "picker", &json!({ "target": target(&a) })).unwrap().is_null());
}

#[test]
fn a_picker_field_and_a_row_hex_set_the_colour_through_the_bridge() {
    let mut b = blank();
    let a = rect(&mut b, "#000000");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    // The RGB model's red field typed.
    let e: FieldEdit =
        serde_json::from_value(json!({ "ids": [a], "key": "paints.fill.0.rgb.0", "value": 0.0, "how": { "t": "typed", "text": "255" } })).unwrap();
    b.field(&e).unwrap();
    let rows = b.design().fill.unwrap().rows.unwrap();
    assert_eq!(rows[0].paint.label, "FF0000");
    // A typed hex keeps working with names and short forms, as FigCraft's field does.
    b.design_act("paints", "hex", &json!({ "fills": true, "ids": [a], "index": 0, "text": "0f0" })).unwrap();
    assert_eq!(b.design().fill.unwrap().rows.unwrap()[0].paint.label, "00FF00");
}

#[test]
fn a_hue_typed_on_a_grey_stays_for_the_saturation_typed_next() {
    let mut b = blank();
    let a = rect(&mut b, "#6B6B6B");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let typed = |b: &mut Bridge, key: &str, text: &str| {
        let e: FieldEdit = serde_json::from_value(json!({ "ids": [a], "key": key, "value": 0.0, "how": { "t": "typed", "text": text } })).unwrap();
        b.field(&e).unwrap();
    };
    // A grey has no hue of its own: the one typed shows while the colour stays that grey.
    typed(&mut b, "paints.fill.0.hsl.0", "200");
    let picker = b.design_act("paints", "picker", &json!({ "target": target(&a) })).unwrap();
    assert!((picker["paint"]["color"]["hsl"][0].as_f64().unwrap() - 200.0).abs() < 1.0, "the typed hue shows");
    // Saturation then colours it with that hue (200: more blue than red), as FigCraft's picker does.
    typed(&mut b, "paints.fill.0.hsl.1", "60");
    let hex = b.design().fill.unwrap().rows.unwrap()[0].paint.label.clone();
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    assert!(byte(4) > byte(0), "{hex} keeps the typed hue");
}

#[test]
fn stroke_settings_show_once_there_is_a_stroke_and_sides_only_for_rectangles_and_frames() {
    let mut b = blank();
    let a = rect(&mut b, "#FFFFFF");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    assert!(b.design().stroke.unwrap().settings.is_none());
    b.run("stroke.add", &json!({ "ids": [a] })).unwrap();
    let s = b.design().stroke.unwrap().settings.unwrap();
    assert!(s.sided && s.weight.is_some());
    b.design_act("stroke", "sides", &json!({ "ids": [a], "side": "top" })).unwrap();
    let sides = b.design().stroke.unwrap().settings.unwrap().sides.unwrap();
    assert!(sides[0] > 0.0 && sides[2] == 0.0, "only the top keeps a weight");
    let line = b.run("node.create", &json!({ "type": "line", "x": 0, "y": 80, "width": 40, "height": 0 })).unwrap()["id"].clone();
    b.run("stroke.add", &json!({ "ids": [line] })).unwrap();
    b.run("select.set", &json!({ "ids": [line] })).unwrap();
    let s = b.design().stroke.unwrap().settings.unwrap();
    assert!(!s.sided && s.advanced.open_paths, "a line has end points, not sides");
}
