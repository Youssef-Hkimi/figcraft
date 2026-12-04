//! Step 4: the drawing tools' previews reach the overlay as FigCraft's canvas shows them (the
//! pen's path, the pencil's line, vector edit points, the shape builder's regions).

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Keys, Overlay};

type Pt = [f64; 2];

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

/// A rectangle at page (`x`, `y`), 100 by 100.
fn rect(b: &mut Bridge, x: f64, y: f64) -> String {
    id(&b.run("node.create", &json!({ "type": "rectangle", "x": x, "y": y, "width": 100, "height": 100 })).unwrap())
}

fn tool(b: &mut Bridge, t: &str) {
    b.run("tool.set", &json!({ "tool": t })).unwrap();
}

fn near(a: Pt, b: Pt) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1.0
}

const NONE: Keys = Keys { shift: false, alt: false, ctrl: false, meta: false };

#[test]
fn the_pen_shows_its_anchors_and_the_segment_to_the_pointer() {
    let mut b = blank();
    tool(&mut b, "pen");
    b.pointer("hover", 100.0, 100.0, NONE).unwrap();
    assert!(b.overlay().pen.is_none(), "nothing before the first point");
    for (x, y) in [(100.0, 100.0), (300.0, 100.0)] {
        b.pointer("down", x, y, NONE).unwrap();
        b.pointer("up", x, y, NONE).unwrap();
    }
    b.pointer("hover", 230.0, 260.0, NONE).unwrap();
    let pen = b.overlay().pen.expect("the path in progress shows");
    assert_eq!(pen.anchors.len(), 2, "a dot on each placed point");
    let [a, .., end] = pen.rubber.expect("and the segment a click would make");
    let last = pen.anchors[1].at;
    assert!(near(a, last), "it leaves the last point: {a:?} vs {last:?}");
    assert!(near(end, [230.0, 260.0]), "and ends at the pointer: {end:?}");
}

#[test]
fn the_pencil_shows_its_line_while_it_draws() {
    let mut b = blank();
    tool(&mut b, "pencil");
    b.pointer("down", 100.0, 100.0, NONE).unwrap();
    for i in 1..=6 {
        b.pointer("move", 100.0 + 20.0 * f64::from(i), 100.0 + 8.0 * f64::from(i), NONE).unwrap();
    }
    let o = b.overlay();
    let ink = o.ink.expect("the stroke shows while drawn");
    assert!(ink.points.len() > 1 && ink.width > 0.0, "a visible line: {ink:?}");
    assert!(o.pen.is_none(), "a line, not pen anchors");
    b.pointer("up", 220.0, 148.0, NONE).unwrap();
    assert!(b.overlay().ink.is_none(), "gone once the stroke is made");
}

#[test]
fn a_double_click_on_a_rectangle_shows_its_points_instead_of_the_box() {
    let mut b = blank();
    let r = rect(&mut b, 0.0, 0.0);
    b.run("select.set", &json!({ "ids": [r] })).unwrap();
    assert!(b.overlay().vector.is_empty(), "no points outside vector edit");
    let [x, y] = b.to_screen(50.0, 50.0);
    b.pointer("double", x, y, NONE).unwrap();
    let o = b.overlay();
    let layer = o.vector.last().expect("the edited layer shows");
    for (cx, cy) in [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)] {
        let c = b.to_screen(cx, cy);
        assert!(layer.knots.iter().any(|k| near(k.at, c)), "a point on the corner at {c:?}");
    }
    assert!(!layer.segments.is_empty(), "and the segments between them");
    assert!(o.outlines.is_empty() && o.handles == 0, "the selection's outline and handles give way");

    // Every point selected: the box around them, without corner handles, and the points filled.
    b.run("vector.edit.selectAll", &json!({})).unwrap();
    let o = b.overlay();
    assert!(o.selection.is_some() && o.boxed && o.handles == 0, "a box around the points, no handles");
    let filled = |o: &Overlay| o.vector.last().unwrap().knots.iter().filter(|k| json!(k.fill) == json!("accent")).count();
    assert!(filled(&o) >= 4, "selected points are filled");
}

#[test]
fn the_shape_builder_shows_the_regions_and_hatches_the_one_under_the_pointer() {
    let mut b = blank();
    let a = rect(&mut b, 0.0, 0.0);
    let c = rect(&mut b, 50.0, 50.0);
    b.run("select.set", &json!({ "ids": [a, c] })).unwrap();
    tool(&mut b, "shapeBuilder");
    let [x, y] = b.to_screen(75.0, 75.0);
    b.pointer("hover", x, y, NONE).unwrap();
    let builder = b.overlay().builder.expect("the regions show");
    assert!(builder.edges.len() > 2, "two overlapping squares make more regions than shapes: {}", builder.edges.len());
    let [hatch] = builder.hatch.as_slice() else { panic!("one region under the pointer: {:?}", builder.hatch.len()) };
    assert!(!hatch.lines.is_empty(), "hatched");
    let (lo, hi) = (b.to_screen(50.0, 50.0), b.to_screen(100.0, 100.0));
    let inside = |p: &Pt| p[0] > lo[0] - 1.0 && p[0] < hi[0] + 1.0 && p[1] > lo[1] - 1.0 && p[1] < hi[1] + 1.0;
    assert!(hatch.lines.iter().flatten().all(inside), "only the overlap is hatched");
}
