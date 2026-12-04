//! Step 5: the Effects, Selection colors and page background sections follow FigCraft's: a mixed
//! effect list shows no rows and each type shows its own settings; an effect field's scrub and an
//! effect colour's picker drag each land as one undo step; the selection's colours show from two
//! on, an edit of one changes every paint that uses it, and its picker keeps to those paints once
//! they match another colour; the page background's picker edits it live as one undo step.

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

fn node(b: &mut Bridge, id: &Value) -> Value {
    b.run("node.get", &json!({ "id": id })).unwrap()
}

fn fill(b: &mut Bridge, id: &Value) -> String {
    serde_json::to_string(&node(b, id)["fills"][0]).unwrap()
}

fn shadowed(b: &mut Bridge) -> Value {
    let a = rect(b, "#FF0000");
    b.run("effect.add", &json!({ "ids": [a], "type": "dropShadow" })).unwrap();
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    a
}

#[test]
fn a_mixed_effect_list_shows_no_rows_and_each_type_its_own_settings() {
    let mut b = blank();
    let a = shadowed(&mut b);
    let c = rect(&mut b, "#0000FF");
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    let fx = b.design().effects.unwrap();
    assert!(fx.rows.is_none() && fx.empty, "Mixed: no rows, the title dim");
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let checks = |b: &Bridge| {
        let fx = serde_json::to_value(b.design().effects.unwrap()).unwrap();
        fx["rows"][0]["settings"].as_array().unwrap().iter().filter(|s| s["t"] == "check").count()
    };
    assert_eq!(checks(&b), 1, "a drop shadow shows behind transparent areas or not");
    b.design_act("effects", "type", &json!({ "ids": [a], "index": 0, "value": "innerShadow" })).unwrap();
    assert_eq!(b.design().effects.unwrap().rows.unwrap()[0].kind, "innerShadow");
    assert_eq!(checks(&b), 0, "an inner shadow has no such setting");
}

#[test]
fn an_effect_field_scrub_lands_as_one_undo_step() {
    let mut b = blank();
    let a = shadowed(&mut b);
    let before = node(&mut b, &a)["effects"][0]["radius"].as_f64().unwrap();
    for (dx, done) in [(10.0, false), (10.0, true)] {
        let e: FieldEdit = serde_json::from_value(
            json!({ "ids": [a], "key": "effects.0.radius", "value": before, "how": { "t": "scrub", "dx": dx, "rise": 0.0, "done": done } }),
        )
        .unwrap();
        b.field(&e).unwrap();
    }
    assert!(node(&mut b, &a)["effects"][0]["radius"].as_f64().unwrap() > before, "dragging right grows the blur");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(node(&mut b, &a)["effects"][0]["radius"].as_f64().unwrap(), before, "one undo puts it back");
}

#[test]
fn an_effect_colour_drag_lands_as_one_undo_step() {
    let mut b = blank();
    let a = shadowed(&mut b);
    let target = json!({ "ids": [a], "index": 0, "secondary": false });
    assert!(b.design_act("effects", "picker", &json!({ "target": target })).unwrap()["key"].is_string());
    let before = node(&mut b, &a)["effects"][0].clone();
    for (s, phase) in [(0.3, "live"), (0.6, "live"), (0.9, "done")] {
        let edit = json!({ "t": "color", "color": { "hsb": [120.0, s, 0.8] } });
        b.design_act("effects", "edit", &json!({ "target": target, "edit": edit, "phase": phase })).unwrap();
    }
    assert_ne!(node(&mut b, &a)["effects"][0], before, "the shadow's colour follows the drag");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(node(&mut b, &a)["effects"][0], before, "the whole drag undoes in one step");
    b.run("select.set", &json!({ "ids": [] })).unwrap();
    assert!(b.design_act("effects", "picker", &json!({ "target": target })).unwrap().is_null(), "it closes once its layers aren't selected");
}

#[test]
fn selection_colors_show_from_two_and_an_edit_changes_every_use_at_once() {
    let mut b = blank();
    let (a, c, e) = (rect(&mut b, "#FF0000"), rect(&mut b, "#0000FF"), rect(&mut b, "#FF0000"));
    b.run("select.set", &json!({ "ids": [a, c, e] })).unwrap();
    let rows = b.design().selection_colors.unwrap().rows;
    assert_eq!(rows.len(), 2, "one row per colour");
    let red = rows.iter().find(|r| r.paint.label == "FF0000").unwrap().slots.clone();
    let (before_red, before_blue) = (fill(&mut b, &a), fill(&mut b, &c));
    b.design_act("selection_colors", "hex", &json!({ "slots": red, "text": "00FF00" })).unwrap();
    assert_eq!(fill(&mut b, &a), fill(&mut b, &e), "both uses changed together");
    assert_ne!(fill(&mut b, &a), before_red);
    assert_eq!(fill(&mut b, &c), before_blue, "the other colour stays");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!((fill(&mut b, &a), fill(&mut b, &e)), (before_red.clone(), before_red), "one undo step");
    b.run("select.set", &json!({ "ids": [a, e] })).unwrap();
    assert!(b.design().selection_colors.is_none(), "one colour with no children shows no section");
}

#[test]
fn a_selection_colour_picker_keeps_to_its_paints_once_they_match_another() {
    let mut b = blank();
    let (a, c) = (rect(&mut b, "#FF0000"), rect(&mut b, "#0000FF"));
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    let rows = b.design().selection_colors.unwrap().rows;
    let blue = rows.iter().find(|r| r.paint.label == "0000FF").unwrap().paint.color.clone().unwrap().key;
    let red = rows.iter().find(|r| r.paint.label == "FF0000").unwrap().slots.clone();
    let params = |edit: Value| json!({ "slots": red, "selection": [a, c], "edit": edit, "phase": "done" });
    assert!(!b.design_act("selection_colors", "picker", &json!({ "slots": red, "selection": [a, c] })).unwrap().is_null());
    b.design_act("selection_colors", "edit", &params(json!({ "t": "color", "color": { "color": blue } }))).unwrap();
    assert_eq!(fill(&mut b, &a), fill(&mut b, &c), "the red paints took the blue");
    let blue_fill = fill(&mut b, &c);
    b.design_act("selection_colors", "edit", &params(json!({ "t": "color", "color": { "hex": "00FF00" } }))).unwrap();
    assert_ne!(fill(&mut b, &a), blue_fill, "the picker still edits its own paints");
    assert_eq!(fill(&mut b, &c), blue_fill, "not the ones it came to match");
}

#[test]
fn the_page_background_picker_edits_it_live_as_one_undo_step() {
    let mut b = blank();
    let page = b.design().page.unwrap();
    let picker = b.design_act("page", "picker", &json!({})).unwrap();
    assert!(picker["key"].as_str().unwrap().starts_with("page."), "its fields are the page's");
    for (s, phase) in [(0.4, "live"), (0.8, "done")] {
        let edit = json!({ "t": "color", "color": { "hsb": [30.0, s, 0.9] } });
        b.design_act("page", "edit", &json!({ "edit": edit, "phase": phase })).unwrap();
    }
    assert_ne!(b.design().page.unwrap().hex, page.hex, "the background follows the drag");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(b.design().page.unwrap().hex, page.hex, "the whole drag undoes in one step");
    let key = format!("{}.rgb.0", picker["key"].as_str().unwrap());
    let e: FieldEdit = serde_json::from_value(json!({ "ids": [page.id], "key": key, "value": 0.0, "how": { "t": "typed", "text": "17" } })).unwrap();
    b.field(&e).unwrap();
    assert_ne!(b.design().page.unwrap().hex, page.hex, "a picker field sets the background");
}
