//! Step 5: the design panel's Export, page, Scale tool and vector points sections follow FigCraft's:
//! the Export section's plus button replaces a mixed selection's settings in one step, the Export
//! button writes one file or a folder of them and says so, the Scale tool's W keeps the anchor put,
//! a relative edit of Mixed point X moves each point from its own, and a typed page colour keeps
//! the page's opacity.

use figcraft_engine::vectoredit;
use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn rect(b: &mut Bridge, name: &str, x: f64) -> Value {
    let id = b.run("node.create", &json!({ "type": "rectangle", "x": x, "y": 10, "width": 40, "height": 30 })).unwrap()["id"].clone();
    b.run("node.set", &json!({ "ids": [id], "props": { "name": name } })).unwrap();
    id
}

fn typed(ids: &[&Value], key: &str, value: f64, scale: f64, text: &str) -> FieldEdit {
    serde_json::from_value(json!({ "ids": ids, "key": key, "value": value, "scale": scale, "how": { "t": "typed", "text": text } })).unwrap()
}

fn bounds(b: &mut Bridge, id: &Value) -> (f64, f64, f64, f64) {
    let n = b.run("node.get", &json!({ "id": id })).unwrap();
    let f = |k: &str| n[k].as_f64().unwrap();
    (f("x"), f("y"), f("width"), f("height"))
}

#[test]
fn plus_replaces_mixed_export_settings_with_one_in_one_undo_step() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, "A", 0.0), rect(&mut b, "C", 100.0));
    b.run("export.add", &json!({ "ids": [a] })).unwrap();
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    let e = b.design().export.unwrap();
    assert!(e.mixed && e.rows.is_empty(), "differing settings show as mixed, with no rows");
    b.design_act("export", "add", &json!({ "ids": [a, c] })).unwrap();
    let e = b.design().export.unwrap();
    assert!(!e.mixed && e.rows.len() == 1, "both layers now share one setting");
    b.run("edit.undo", &json!({})).unwrap();
    assert!(b.design().export.unwrap().mixed, "one undo puts the mixed settings back");
}

#[test]
fn the_export_button_writes_one_file_or_a_folder_and_says_what_it_wrote() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, "Card", 0.0), rect(&mut b, "Icon", 100.0));
    b.run("export.add", &json!({ "ids": [a, c] })).unwrap();
    let dir = std::env::temp_dir().join(format!("studcraft-export-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    // One layer with one setting: one file through a Save dialog, named after the layer.
    let one = b.design_act("export", "plan", &json!({ "ids": [a] })).unwrap();
    assert_eq!(one["kind"], "file");
    let name = one["name"].as_str().unwrap().to_string();
    assert!(name.starts_with("Card"), "{name}");
    let path = dir.join(&name);
    let said = b.design_act("export", "save", &json!({ "params": one["params"], "path": path.to_string_lossy() })).unwrap();
    assert!(path.is_file(), "the file was written");
    assert!(said.as_str().unwrap().contains(&name), "{said}");

    // Several files: into a folder, counted.
    let many = b.design_act("export", "plan", &json!({ "ids": [a, c] })).unwrap();
    assert_eq!(many["kind"], "folder");
    let sub = dir.join("many");
    let said = b.design_act("export", "write", &json!({ "params": many["params"], "dir": sub.to_string_lossy() })).unwrap();
    let written = std::fs::read_dir(&sub).unwrap().count();
    assert!(written > 1 && said.as_str().unwrap().contains(&written.to_string()), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_scale_tools_width_keeps_the_anchor_put_in_one_undo_step() {
    let mut b = blank();
    let a = rect(&mut b, "A", 0.0);
    b.run("select.set", &json!({ "ids": [] })).unwrap();
    b.run("tool.set", &json!({ "tool": "scale" })).unwrap();
    assert!(!b.design().scale.unwrap().shown, "nothing selected: no section");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    b.run("tool.scaleAnchor", &json!({ "anchor": "br" })).unwrap();
    let s = b.design().scale.unwrap();
    assert!(s.shown);
    let (x0, y0, w0, h0) = bounds(&mut b, &a);
    b.field(&typed(&[&a], &format!("scale.w.{}", s.anchor), s.width, 1.0, "80")).unwrap();
    let (x, y, w, h) = bounds(&mut b, &a);
    assert!(w > w0 && h > h0, "both sides scale");
    assert!(((x + w) - (x0 + w0)).abs() < 1e-6 && ((y + h) - (y0 + h0)).abs() < 1e-6, "the bottom-right corner stays put");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(bounds(&mut b, &a), (x0, y0, w0, h0), "one undo puts it back");
}

#[test]
fn a_relative_edit_of_mixed_point_x_moves_each_point_from_its_own() {
    let mut b = blank();
    let a = rect(&mut b, "A", 0.0);
    b.run("vector.edit.begin", &json!({ "id": a })).unwrap();
    b.run("vector.edit.selectAll", &json!({})).unwrap();
    let xs = |b: &mut Bridge| {
        let ds = b.session().ds().unwrap();
        let ve = ds.vector_edit.clone().unwrap();
        vectoredit::selected_parent_points(&ds.doc, &ve).iter().map(|p| p.x).collect::<Vec<_>>()
    };
    assert_eq!(b.design().points.unwrap().x, None, "the corners' X differ: Mixed");
    let before = xs(&mut b);
    b.design_act("points", "position", &json!({ "axis": "x", "text": "+10" })).unwrap();
    let after = xs(&mut b);
    assert!(before.iter().zip(&after).all(|(p, q)| (q - p - 10.0).abs() < 1e-6), "{before:?} → {after:?}");
    b.design_act("points", "position", &json!({ "axis": "x", "text": "100" })).unwrap();
    assert_eq!(b.design().points.unwrap().x, Some(100.0), "a value sets every point's own");
}

#[test]
fn a_typed_page_colour_keeps_the_page_opacity_unless_it_carries_one() {
    let mut b = blank();
    let page = b.design().page.unwrap();
    let id = json!(page.id);
    b.field(&typed(&[&id], "page.opacity", page.opacity, 100.0, "50")).unwrap();
    let half = b.design().page.unwrap().opacity;
    assert!(half < page.opacity, "the opacity field made it see-through");
    b.design_act("page", "background", &json!({ "text": "FF0000" })).unwrap();
    let p = b.design().page.unwrap();
    assert_eq!((p.hex.as_str(), p.opacity), ("FF0000", half), "a plain colour keeps the opacity");
    b.design_act("page", "background", &json!({ "text": "00FF00FF" })).unwrap();
    assert!(b.design().page.unwrap().opacity > half, "eight digits carry their own alpha");
    b.run("edit.undo", &json!({})).unwrap();
    b.run("edit.undo", &json!({})).unwrap();
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(b.design().page.unwrap().opacity, page.opacity, "each edit is one undo step");
}
