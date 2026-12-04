//! Step 5: the design panel's Layout and Layout grid sections follow FigCraft's: rows show for the
//! layers they apply to, a grid frame's tracks read as the engine lays them out,
//! and edits (a locked width, the alignment picker's double-click, a grid's settings) land as one
//! undo step.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn frame(b: &mut Bridge, x: f64, props: Value) -> Value {
    b.run("frame.create", &json!({ "x": x, "y": 0, "width": 320, "height": 200, "props": props })).unwrap()["id"].clone()
}

fn node(b: &mut Bridge, id: &Value) -> Value {
    b.run("node.get", &json!({ "id": id })).unwrap()
}

fn typed(ids: &[&Value], key: &str, value: Option<f64>, text: &str) -> FieldEdit {
    serde_json::from_value(json!({ "ids": ids, "key": key, "value": value, "how": { "t": "typed", "text": text } })).unwrap()
}

#[test]
fn auto_layout_rows_show_once_a_frame_has_it_and_clip_only_for_frames() {
    let mut b = blank();
    let f = frame(&mut b, 0.0, json!({}));
    b.run("select.set", &json!({ "ids": [f] })).unwrap();
    let plain = b.design().layout.unwrap();
    assert!(plain.button.as_ref().is_some_and(|x| x.add), "a plain frame offers Add auto layout");
    assert!(plain.auto.is_none() && plain.dimensions.sizing.is_none(), "no sizing row without auto layout");
    assert!(plain.clip.is_some());
    b.run("layout.add", &json!({ "ids": [f] })).unwrap();
    let l = b.design().layout.unwrap();
    assert!(l.button.as_ref().is_some_and(|x| !x.add), "then it offers to remove it");
    assert!(l.auto.is_some() && l.dimensions.sizing.is_some());
    assert_ne!(l.title, plain.title, "the title says it is auto layout");
    let r = b.run("shape.rectangle", &json!({ "x": 400, "y": 0, "width": 20, "height": 20 })).unwrap()["id"].clone();
    b.run("select.set", &json!({ "ids": [r] })).unwrap();
    assert!(b.design().layout.unwrap().clip.is_none(), "a rectangle has no Clip content row");
}

#[test]
fn a_typed_width_keeps_locked_proportions_in_one_undo_step() {
    let mut b = blank();
    let f = frame(&mut b, 0.0, json!({ "constrainProportions": true }));
    let (w0, h0) = (node(&mut b, &f)["width"].as_f64().unwrap(), node(&mut b, &f)["height"].as_f64().unwrap());
    b.field(&typed(&[&f], "layout.width", Some(w0), "*2")).unwrap();
    let n = node(&mut b, &f);
    let (w, h) = (n["width"].as_f64().unwrap(), n["height"].as_f64().unwrap());
    assert!(w > w0 && h > h0, "the height follows the width");
    assert!((w / h - w0 / h0).abs() < 1e-6, "in proportion");
    b.run("edit.undo", &json!({})).unwrap();
    let n = node(&mut b, &f);
    assert_eq!((n["width"].as_f64().unwrap(), n["height"].as_f64().unwrap()), (w0, h0), "one undo puts both back");
}

#[test]
fn a_double_click_on_the_alignment_picker_switches_to_an_auto_gap_in_one_undo_step() {
    let mut b = blank();
    let f = frame(&mut b, 0.0, json!({ "layout": "horizontal" }));
    b.run("select.set", &json!({ "ids": [f] })).unwrap();
    let before = b.design().layout.unwrap().auto.unwrap();
    assert!(before.gap.is_some(), "a fixed gap to start with");
    let cell = |double: bool| json!({ "ids": [f], "x": 2, "y": 1, "double": double });
    b.design_act("layout", "alignCell", &cell(false)).unwrap();
    let clicked = b.design().layout.unwrap().auto.unwrap();
    assert_ne!(clicked.cells, before.cells, "a click aligns at the cell");
    b.design_act("layout", "alignCell", &cell(true)).unwrap();
    assert!(b.design().layout.unwrap().auto.unwrap().gap.is_none(), "the double-click makes the gap Auto");
    b.run("edit.undo", &json!({})).unwrap();
    let undone = b.design().layout.unwrap().auto.unwrap();
    assert_eq!((undone.cells, undone.gap), (before.cells, before.gap), "one undo takes back the whole double-click");
}

#[test]
fn a_grid_frames_tracks_show_fractions_for_fill_and_laid_out_sizes_for_the_rest() {
    let mut b = blank();
    let f = frame(&mut b, 0.0, json!({ "layout": "grid", "gridColumns": 3, "columnGap": 10, "rowGap": 10 }));
    for _ in 0..4 {
        b.run("shape.rectangle", &json!({ "x": 0, "y": 0, "width": 20, "height": 20, "parent": f })).unwrap();
    }
    b.run("node.set", &json!({ "id": f, "props": { "columnTracks": [100, "1fr", "auto"] } })).unwrap();
    b.run("select.set", &json!({ "ids": [f] })).unwrap();
    let tracks = b.design().layout.unwrap().auto.unwrap().tracks.unwrap();
    let cols: Vec<(bool, f64)> = tracks.columns.iter().map(|t| (t.fr, t.value)).collect();
    assert_eq!(cols, vec![(false, 100.0), (true, 1.0), (false, 20.0)], "fixed as set, Fill in fractions, Hug as wide as its content");
    assert_eq!(tracks.rows.len(), 2, "four children in three columns take two rows");
}

#[test]
fn grid_rows_show_for_a_shared_list_and_a_settings_edit_is_one_undo_step() {
    let mut b = blank();
    let (f, g) = (frame(&mut b, 0.0, json!({})), frame(&mut b, 400.0, json!({})));
    b.run("grid.add", &json!({ "ids": [f] })).unwrap();
    b.run("select.set", &json!({ "ids": [f, g] })).unwrap();
    let grids = b.design().grids.unwrap();
    assert!(grids.list.is_none() && grids.empty, "lists that differ show no rows");
    b.run("grid.add", &json!({ "ids": [g] })).unwrap();
    b.design_act("grids", "kind", &json!({ "ids": [f, g], "index": 0, "kind": "columns" })).unwrap();
    let count = b.design().grids.unwrap().list.unwrap()[0].count.unwrap();
    b.field(&typed(&[&f, &g], "grids.0.count", Some(count), "+2")).unwrap();
    let after = b.design().grids.unwrap().list.unwrap()[0].clone();
    assert!(after.count.unwrap() > count && after.label.contains("columns"));
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(b.design().grids.unwrap().list.unwrap()[0].count, Some(count), "one undo puts the count back on both");
}

#[test]
fn a_multiplied_auto_gap_stays_as_it_is() {
    let mut b = blank();
    let f = frame(&mut b, 0.0, json!({ "layout": "horizontal", "gap": 10, "mainAlign": "spaceBetween" }));
    b.run("select.set", &json!({ "ids": [f] })).unwrap();
    let before = b.design().layout.unwrap().auto.unwrap();
    assert!(before.gap.is_none(), "an auto gap shows Auto");
    b.field(&typed(&[&f], "layout.gap", None, "*2")).unwrap();
    let after = b.design().layout.unwrap().auto.unwrap();
    assert_eq!((after.gap, after.column_gap), (before.gap, before.column_gap), "nothing to multiply: nothing changes");
}
