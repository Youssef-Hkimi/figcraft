//! Step 5: the design panel's header, section, shape, appearance and variable mode sections follow
//! FigCraft's: what shows for which layers, Mixed across differing layers, and edits that move each
//! layer from its own value in one undo step.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn make(b: &mut Bridge, kind: &str, x: f64, parent: Option<&Value>) -> Value {
    let mut p = json!({ "type": kind, "x": x, "y": 10, "width": 40, "height": 30 });
    if let Some(parent) = parent {
        p["parent"] = parent.clone();
    }
    b.run("node.create", &p).unwrap()["id"].clone()
}

fn select(b: &mut Bridge, ids: &[&Value]) {
    b.run("select.set", &json!({ "ids": ids })).unwrap();
}

fn typed(ids: &[&Value], key: &str, value: Option<f64>, text: &str) -> FieldEdit {
    serde_json::from_value(json!({ "ids": ids, "key": key, "value": value, "how": { "t": "typed", "text": text } })).unwrap()
}

fn undo(b: &mut Bridge) {
    b.run("edit.undo", &json!({})).unwrap();
}

#[test]
fn the_header_names_the_type_or_mixed_and_only_a_lone_frame_gets_its_presets_and_status() {
    let mut b = blank();
    let (r1, r2, e) = (make(&mut b, "rectangle", 0.0, None), make(&mut b, "rectangle", 60.0, None), make(&mut b, "ellipse", 120.0, None));
    select(&mut b, &[&r1]);
    let one = b.design().header.unwrap().label;
    select(&mut b, &[&r1, &r2]);
    let two = b.design().header.unwrap();
    assert!(two.label.starts_with(&one) && two.label != one, "several of one type: its plural");
    assert!(two.create_menu.len() >= 2, "several layers: the component button is a menu");
    select(&mut b, &[&r1, &e]);
    let mixed = b.design().header.unwrap().label;
    assert!(mixed != one && mixed != two.label, "differing types: Mixed");

    let f1 = make(&mut b, "frame", 300.0, None);
    let inner = make(&mut b, "frame", 0.0, Some(&f1));
    select(&mut b, &[&f1]);
    let h = b.design().header.unwrap();
    assert!(h.frame && !h.presets.is_empty() && h.status.is_some(), "a lone top-level frame: presets, swap, fit and status");
    select(&mut b, &[&inner]);
    assert!(b.design().header.unwrap().status.is_none(), "a nested frame carries no status");
    assert!(b.design().section_node.is_none(), "nor the status rows");
    let f2 = make(&mut b, "frame", 500.0, None);
    select(&mut b, &[&f1, &f2]);
    let h = b.design().header.unwrap();
    assert!(!h.frame && h.presets.is_empty(), "two frames: no presets in the header");
    assert!(b.design().section_node.is_some_and(|s| s.status.is_some() && s.resize), "their status and resize move to the rows below");
}

#[test]
fn a_section_shows_its_colours_and_hiding_its_contents_is_one_undo_step() {
    let mut b = blank();
    let s = make(&mut b, "section", 0.0, None);
    select(&mut b, &[&s]);
    let rows = b.design().section_node.unwrap();
    assert!(!rows.colors.is_empty() && rows.hidden == Some(false));
    b.run("section.toggleContents", &json!({ "ids": [s], "hidden": true })).unwrap();
    assert_eq!(b.design().section_node.unwrap().hidden, Some(true));
    undo(&mut b);
    assert_eq!(b.design().section_node.unwrap().hidden, Some(false));
}

#[test]
fn the_arc_shows_for_ellipses_and_the_points_for_polygons_and_stars() {
    let mut b = blank();
    let (e, p, s, r) = (
        make(&mut b, "ellipse", 0.0, None),
        make(&mut b, "polygon", 60.0, None),
        make(&mut b, "star", 120.0, None),
        make(&mut b, "rectangle", 180.0, None),
    );
    select(&mut b, &[&e]);
    let shape = b.design().shape.unwrap();
    assert!(shape.arc.is_some() && shape.points.is_none());
    select(&mut b, &[&p, &s]);
    let pts = b.design().shape.unwrap().points.unwrap();
    assert!(!pts.stars, "a polygon among them: no star ratio");
    select(&mut b, &[&s]);
    assert!(b.design().shape.unwrap().points.unwrap().stars);
    select(&mut b, &[&e, &r]);
    assert!(b.design().shape.is_none(), "not every layer has an arc");
}

#[test]
fn a_relative_sweep_on_mixed_ellipses_moves_each_from_its_own_in_one_undo_step() {
    let mut b = blank();
    let (e1, e2) = (make(&mut b, "ellipse", 0.0, None), make(&mut b, "ellipse", 60.0, None));
    b.run("node.set", &json!({ "ids": [e1], "props": { "arcSweep": 180 } })).unwrap();
    let sweep = |b: &mut Bridge, id: &Value| {
        select(b, &[id]);
        b.design().shape.unwrap().arc.unwrap().sweep.unwrap()
    };
    let (a, c) = (sweep(&mut b, &e1), sweep(&mut b, &e2));
    select(&mut b, &[&e1, &e2]);
    assert_eq!(b.design().shape.unwrap().arc.unwrap().sweep, None, "Mixed");
    b.field(&typed(&[&e1, &e2], "shape.arcSweep", None, "*0.5")).unwrap();
    let (a2, c2) = (sweep(&mut b, &e1), sweep(&mut b, &e2));
    assert!(a2 < a && c2 < c && a2 < c2, "each halved from its own sweep");
    undo(&mut b);
    assert_eq!((sweep(&mut b, &e1), sweep(&mut b, &e2)), (a, c), "one undo puts both back");
}

#[test]
fn corner_radius_shows_only_for_layers_with_corners_and_opacity_shows_what_its_field_sets() {
    let mut b = blank();
    let (r1, r2, e) = (make(&mut b, "rectangle", 0.0, None), make(&mut b, "rectangle", 60.0, None), make(&mut b, "ellipse", 120.0, None));
    select(&mut b, &[&r1, &e]);
    assert!(b.design().appearance.unwrap().radius.is_none(), "an ellipse has no corner radius");
    b.run("node.set", &json!({ "ids": [r1], "props": { "cornerRadius": 4 } })).unwrap();
    let radius = |b: &mut Bridge, id: &Value| {
        select(b, &[id]);
        b.design().appearance.unwrap().radius.unwrap().value.unwrap()
    };
    let (a, c) = (radius(&mut b, &r1), radius(&mut b, &r2));
    select(&mut b, &[&r1, &r2]);
    let r = b.design().appearance.unwrap().radius.unwrap();
    assert!(r.value.is_none() && r.corners.len() == 4, "Mixed, with a field per corner");
    b.field(&typed(&[&r1, &r2], "appearance.cornerRadius", None, "+5")).unwrap();
    assert_eq!((radius(&mut b, &r1), radius(&mut b, &r2)), (a + 5.0, c + 5.0));
    undo(&mut b);
    assert_eq!((radius(&mut b, &r1), radius(&mut b, &r2)), (a, c), "one undo step");

    // The Appearance field sends opacity as a percentage (scale 100); the panel shows the same.
    let e: FieldEdit = serde_json::from_value(
        json!({ "ids": [r1], "key": "opacity", "value": 100, "scale": 100, "percent": true, "how": { "t": "typed", "text": "40" } }),
    )
    .unwrap();
    b.field(&e).unwrap();
    select(&mut b, &[&r1]);
    assert_eq!(b.design().appearance.unwrap().opacity, Some(40.0));
}

#[test]
fn variable_modes_show_for_frames_once_a_collection_has_two_modes_and_a_pick_is_one_undo_step() {
    let mut b = blank();
    let (f, r) = (make(&mut b, "frame", 0.0, None), make(&mut b, "rectangle", 300.0, None));
    select(&mut b, &[&f]);
    assert!(b.design().modes.is_none(), "no collections: no section");
    b.run("variable.createCollection", &json!({ "name": "Theme", "modes": ["Light", "Dark"] })).unwrap();
    let row = b.design().modes.unwrap().rows.remove(0);
    assert!(row.is_auto && row.modes.len() == 2);
    let dark = row.modes[1].id.clone();
    let p = json!({ "ids": [f], "libraryId": row.library_id, "key": row.key, "local": row.local, "mode": dark });
    b.design_act("modes", "set", &p).unwrap();
    let picked = b.design().modes.unwrap().rows.remove(0);
    assert!(!picked.is_auto && picked.mode.as_deref() == Some(dark.as_str()) && picked.label != row.label);
    undo(&mut b);
    assert!(b.design().modes.unwrap().rows[0].is_auto, "one undo goes back to Auto");
    select(&mut b, &[&r]);
    assert!(b.design().modes.is_none(), "only frames pick modes");
}
