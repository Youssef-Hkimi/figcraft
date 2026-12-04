//! Step 5: the design panel's Typography section follows FigCraft's: it shows for text layers
//! only, with Mixed where they differ; a dragged font size lands as one undo step; typed line
//! heights keep their unit; Type settings toggles go back to the font's own value; and the font
//! picker applies a family and puts it first among the recent ones.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit, How};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn text(b: &mut Bridge, s: &str, size: f64) -> Value {
    b.run("text.create", &json!({ "text": s, "x": 0, "y": 0, "props": { "fontSize": size } })).unwrap()["id"].clone()
}

fn get(b: &mut Bridge, id: &Value) -> Value {
    b.run("node.get", &json!({ "id": id })).unwrap()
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
fn the_section_shows_for_text_layers_with_mixed_where_they_differ() {
    let mut b = blank();
    let (a, c) = (text(&mut b, "One", 12.0), text(&mut b, "Two", 24.0));
    let rect = b.run("node.create", &json!({ "type": "rectangle", "x": 100, "y": 0, "width": 40, "height": 30 })).unwrap()["id"].clone();
    b.run("select.set", &json!({ "ids": [rect] })).unwrap();
    assert!(b.design().typography.is_none(), "a rectangle has no Typography");
    b.run("select.set", &json!({ "ids": [a, c, rect] })).unwrap();
    let t = b.design().typography.unwrap();
    assert_eq!(t.ids.len(), 2, "only the text layers are edited");
    let font = t.font.unwrap();
    assert_eq!(font.size, None, "different sizes show Mixed");
    assert!(font.family.is_some(), "the same family shows");
    assert!(t.settings.features.iter().all(|f| f.on.is_some()), "untouched features aren't Mixed");
}

#[test]
fn a_dragged_font_size_lands_as_one_undo_step_and_typed_maths_is_relative_on_mixed() {
    let mut b = blank();
    let (a, c) = (text(&mut b, "One", 12.0), text(&mut b, "Two", 20.0));
    b.field(&edit(&[&a, &c], "typography.fontSize", None, How::Typed { text: "+4".into() })).unwrap();
    let size = |b: &mut Bridge, id: &Value| get(b, id)["fontSize"].as_f64().unwrap();
    assert_eq!((size(&mut b, &a), size(&mut b, &c)), (16.0, 24.0), "each from its own size");
    for _ in 0..4 {
        let now = size(&mut b, &a);
        b.field(&edit(&[&a], "typography.fontSize", Some(now), How::Scrub { dx: 6.0, rise: 0.0, shift: false, alt: false, done: false })).unwrap();
    }
    let dragged = size(&mut b, &a);
    assert!(dragged > 16.0, "it grew while dragging");
    b.field(&edit(&[&a], "typography.fontSize", Some(dragged), How::Scrub { dx: 0.0, rise: 0.0, shift: false, alt: false, done: true })).unwrap();
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(size(&mut b, &a), 16.0, "one undo undoes the whole drag");
}

#[test]
fn typed_and_dragged_line_heights_keep_their_unit() {
    let mut b = blank();
    let a = text(&mut b, "One", 12.0);
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let lh = |b: &Bridge| b.design().typography.unwrap().font.unwrap().line_height.unwrap();
    b.design_act("typography", "spacing", &json!({ "ids": [a], "field": "lineHeight", "text": "150%" })).unwrap();
    assert!(lh(&b).ends_with('%'));
    b.design_act("typography", "spacing", &json!({ "ids": [a], "field": "lineHeight", "text": "130" })).unwrap();
    assert_eq!(lh(&b), "130%", "a bare number keeps the percent");
    b.field(&edit(&[&a], "typography.lineHeight", Some(130.0), How::Scrub { dx: 8.0, rise: 0.0, shift: false, alt: false, done: true })).unwrap();
    let dragged = lh(&b);
    assert!(dragged.ends_with('%') && dragged != "130%", "a drag moves it in percent: {dragged}");
    b.design_act("typography", "spacing", &json!({ "ids": [a], "field": "lineHeight", "text": "auto" })).unwrap();
    assert_eq!(lh(&b), "Auto");
}

#[test]
fn a_feature_toggled_twice_goes_back_to_the_fonts_default() {
    let mut b = blank();
    let a = text(&mut b, "office", 12.0);
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let liga = |b: &Bridge| b.design().typography.unwrap().settings.features.into_iter().find(|f| f.tag == "liga").unwrap().on;
    let stored = |b: &mut Bridge| get(b, &a)["features"].get("liga").cloned();
    assert_eq!(liga(&b), Some(true), "ligatures are on by default");
    b.design_act("typography", "feature", &json!({ "ids": [a], "tag": "liga" })).unwrap();
    assert_eq!(liga(&b), Some(false));
    b.design_act("typography", "feature", &json!({ "ids": [a], "tag": "liga" })).unwrap();
    assert_eq!(liga(&b), Some(true));
    assert!(stored(&mut b).is_none_or(|v| v.is_null()), "back on clears the override rather than storing the default");
}

#[test]
fn the_picker_applies_a_family_and_puts_it_first_among_the_recent_ones() {
    let mut b = blank();
    let a = text(&mut b, "One", 12.0);
    b.run("select.set", &json!({ "ids": [a] })).unwrap();
    let rows = b.design_act("typography", "fonts", &json!({ "query": "", "recent": [] })).unwrap();
    let families: Vec<String> = rows.as_array().unwrap().iter().filter_map(|r| r["family"].as_str().map(String::from)).collect();
    let current = b.design().typography.unwrap().font.unwrap().family.unwrap();
    let Some(other) = families.iter().find(|f| !f.eq_ignore_ascii_case(&current)).cloned() else {
        eprintln!("fewer than two font families; skipping");
        return;
    };
    let picked = b.design_act("typography", "pick", &json!({ "ids": [a], "family": other, "recent": ["Old", other.to_uppercase()] })).unwrap();
    assert_eq!(b.design().typography.unwrap().font.unwrap().family.as_deref(), Some(other.as_str()));
    let recent: Vec<String> = serde_json::from_value(picked["recent"].clone()).unwrap();
    assert_eq!(recent, [other.clone(), "Old".to_string()], "first, without its earlier entry");
    let listed = b.design_act("typography", "fonts", &json!({ "query": "", "recent": recent })).unwrap();
    assert_eq!(listed[0]["label"], "Recent", "with no search the recent families come first");
    b.run("edit.undo", &json!({})).unwrap();
    assert_eq!(b.design().typography.unwrap().font.unwrap().family, Some(current), "one undo step");
}

#[test]
fn the_picker_draws_installed_families_in_their_own_font() {
    let mut b = blank();
    let rows = b.design_act("typography", "fonts", &json!({ "query": "", "recent": [] })).unwrap();
    let families: Vec<Value> = rows.as_array().unwrap().iter().filter(|r| r["kind"] == "family").map(|r| r["family"].clone()).take(8).collect();
    if families.is_empty() {
        eprintln!("no font families; skipping");
        return;
    }
    let drawn = b.design_act("typography", "previews", &json!({ "families": families, "scale": 2 })).unwrap();
    let images: Vec<&Value> = drawn.as_object().unwrap().values().filter(|p| !p.is_null()).collect();
    assert!(!images.is_empty(), "some family draws itself: {drawn}");
    for p in images {
        assert!(p["src"].as_str().unwrap().starts_with("data:image/png;base64,"));
        let (w, h) = (p["width"].as_f64().unwrap(), p["height"].as_f64().unwrap());
        assert!(w > h && h > 0.0 && w <= 400.0, "one line of text, in points: {w}×{h}");
    }
}
