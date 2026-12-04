//! Step 5: the design panel's model and fields follow FigCraft's: a relative edit typed on a mixed
//! selection moves each layer from its own value, a scrub lands as one undo step, and the Position
//! section shows Mixed and its frame-only rows as FigCraft's does.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit, How};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn rect(b: &mut Bridge, x: f64, parent: Option<&Value>) -> Value {
    let mut p = json!({ "type": "rectangle", "x": x, "y": 10, "width": 40, "height": 30 });
    if let Some(parent) = parent {
        p["parent"] = parent.clone();
    }
    b.run("node.create", &p).unwrap()["id"].clone()
}

fn x(b: &mut Bridge, id: &Value) -> f64 {
    b.run("node.get", &json!({ "id": id })).unwrap()["x"].as_f64().unwrap()
}

fn edit(ids: &[&Value], key: &str, value: Option<f64>, how: How) -> FieldEdit {
    serde_json::from_value(json!({ "ids": ids, "key": key, "value": value, "how": { "t": "step", "steps": 0, "big": false } }))
        .map(|mut e: FieldEdit| {
            e.how = how;
            e
        })
        .unwrap()
}

#[test]
fn a_relative_edit_on_mixed_values_moves_each_layer_from_its_own_in_one_undo_step() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, 0.0, None), rect(&mut b, 100.0, None));
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    assert_eq!(b.design().position.unwrap().x, None, "Mixed");
    b.field(&edit(&[&a, &c], "x", None, How::Typed { text: "+10".into() })).unwrap();
    assert_eq!((x(&mut b, &a), x(&mut b, &c)), (10.0, 110.0));
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!((x(&mut b, &a), x(&mut b, &c)), (0.0, 100.0), "one undo puts both back");
}

#[test]
fn typed_maths_and_steps_set_the_value() {
    let mut b = blank();
    let a = rect(&mut b, 0.0, None);
    b.field(&edit(&[&a], "x", Some(0.0), How::Typed { text: "10*3+2".into() })).unwrap();
    assert_eq!(x(&mut b, &a), 32.0);
    b.field(&edit(&[&a], "x", Some(32.0), How::Step { steps: 1.0, big: true })).unwrap();
    assert!(x(&mut b, &a) > 32.0, "Shift+Up steps further");
}

#[test]
fn a_scrub_changes_the_value_live_and_lands_as_one_undo_step() {
    let mut b = blank();
    let a = rect(&mut b, 0.0, None);
    for _ in 0..5 {
        let now = x(&mut b, &a);
        b.field(&edit(&[&a], "x", Some(now), How::Scrub { dx: 4.0, rise: 0.0, shift: false, alt: false, done: false })).unwrap();
    }
    let moved = x(&mut b, &a);
    assert!(moved > 0.0, "it moved while dragging");
    b.field(&edit(&[&a], "x", Some(moved), How::Scrub { dx: 0.0, rise: 0.0, shift: false, alt: false, done: true })).unwrap();
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(x(&mut b, &a), 0.0, "one undo undoes the whole scrub");
}

#[test]
fn constraints_show_only_for_layers_in_a_frame() {
    let mut b = blank();
    let frame = b.run("node.create", &json!({ "type": "frame", "x": 0, "y": 0, "width": 200, "height": 200 })).unwrap()["id"].clone();
    let inside = rect(&mut b, 10.0, Some(&frame));
    let outside = rect(&mut b, 300.0, None);
    b.run("select.set", &json!({ "ids": [inside] })).unwrap();
    let p = b.design().position.unwrap();
    assert!(p.in_frame && p.horizontal.is_some());
    b.run("select.set", &json!({ "ids": [outside] })).unwrap();
    assert!(!b.design().position.unwrap().in_frame);
}
