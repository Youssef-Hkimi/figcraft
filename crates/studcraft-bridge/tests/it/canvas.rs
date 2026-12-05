//! The bridge drives FigCraft's engine the way the canvas does: what it sends adds up to the
//! renderer's picture, and pointer, key and command input change the design through the engine.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, DRAFT_MS, DRAFT_SHARE, Frame, Input, Keys};

fn ridgeline() -> Bridge {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/ridgeline-app.figcraft");
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.open_path(path).unwrap();
    b
}

/// The held image after drawing `f` onto `held` the way the interface does: shift, then areas.
fn apply(held: &[u8], w: usize, h: usize, f: &Frame) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    if !f.whole {
        let [dx, dy] = f.shift;
        for y in 0..h as i64 {
            for x in 0..w as i64 {
                let (sx, sy) = (x - dx, y - dy);
                if sx >= 0 && sy >= 0 && (sx as usize) < w && (sy as usize) < h {
                    let (d, s) = (((y as usize) * w + x as usize) * 4, ((sy as usize) * w + sx as usize) * 4);
                    out[d..d + 4].copy_from_slice(&held[s..s + 4]);
                }
            }
        }
    }
    let mut at = 0;
    for &[ax, ay, aw, ah] in &f.areas {
        for r in 0..ah as usize {
            let d = ((ay as usize + r) * w + ax as usize) * 4;
            out[d..d + aw as usize * 4].copy_from_slice(&f.rgba[at..at + aw as usize * 4]);
            at += aw as usize * 4;
        }
    }
    out
}

fn top_layer(b: &mut Bridge) -> (String, Value) {
    let id = b.layers(0).first().unwrap().id.clone();
    let node = b.run("node.get", &json!({ "id": id })).unwrap();
    (id, node)
}

#[test]
fn a_pan_sends_only_the_uncovered_strips_and_they_make_the_same_picture() {
    let mut b = ridgeline();
    let first = b.render().unwrap();
    assert!(first.whole && first.rgba.len() == (first.width * first.height * 4) as usize);
    assert!(b.render().is_none(), "nothing changed, nothing sent");

    b.pan(-37.0, 12.0);
    let panned = b.render().unwrap();
    assert!(!panned.whole && panned.shift != [0, 0], "a pan is a shift: {:?}", panned.shift);
    assert!(panned.rgba.len() < first.rgba.len() / 4, "only strips travel");
    let (w, h) = (panned.width as usize, panned.height as usize);
    let after = apply(&first.rgba, w, h, &panned);

    // A fresh bridge at the same view renders the picture whole: the same pixels.
    let mut fresh = ridgeline();
    fresh.pan(-37.0, 12.0);
    let whole = fresh.render().unwrap();
    assert!(whole.whole);
    let differ = after.iter().zip(&whole.rgba).filter(|(a, b)| a != b).count();
    assert!(differ == 0, "{differ} bytes differ from a whole render");
}

#[test]
fn dragging_a_layer_with_pointer_events_moves_it() {
    let mut b = ridgeline();
    let (_, before) = top_layer(&mut b);
    let (x, y) = (before["x"].as_f64().unwrap(), before["y"].as_f64().unwrap());
    let (w, h) = (before["width"].as_f64().unwrap(), before["height"].as_f64().unwrap());
    let [sx, sy] = b.to_screen(x + w / 2.0, y + h / 2.0);
    let none = Keys::default();
    b.pointer("down", sx, sy, none).unwrap();
    for step in 1..=10 {
        b.pointer("move", sx + 4.0 * f64::from(step), sy + 2.0 * f64::from(step), none).unwrap();
    }
    b.pointer("up", sx + 40.0, sy + 20.0, none).unwrap();
    // The press picks what FigCraft picks there (inside a top-level frame: its child); that moved.
    let picked = b.selection();
    assert_eq!(picked.len(), 1, "the press selected one layer");
    let moved = &picked[0];
    let start = {
        let mut fresh = ridgeline();
        fresh.run("node.get", &json!({ "id": moved })).unwrap()
    };
    let after = b.run("node.get", &json!({ "id": moved })).unwrap();
    let (x0, y0) = (start["x"].as_f64().unwrap(), start["y"].as_f64().unwrap());
    assert!(after["x"].as_f64().unwrap() > x0 && after["y"].as_f64().unwrap() > y0, "it moved right and down: {after}");
    assert!(b.overlay().selection.is_some(), "the selection box is there to draw");
}

#[test]
fn a_corner_radius_redraws_only_the_layer() {
    let mut b = ridgeline();
    let first = b.render().unwrap();
    let (id, _) = top_layer(&mut b);
    b.run("node.set", &json!({ "id": id, "cornerRadius": 24 })).unwrap();
    let after = b.run("node.get", &json!({ "id": id })).unwrap();
    assert_eq!(after["cornerRadius"], json!(24.0), "{after}");
    let patch = b.render().unwrap();
    assert!(!patch.whole && patch.shift == [0, 0] && !patch.areas.is_empty(), "drawn again in place");
    assert!(patch.rgba.len() < first.rgba.len(), "less than the whole picture travels");
}

#[test]
fn keys_go_through_figcrafts_keymap() {
    let mut b = ridgeline();
    let (id, _) = top_layer(&mut b);
    b.run("select.none", &json!({})).unwrap();
    b.run("select.add", &json!({ "ids": [id] })).unwrap();
    let before = b.layers(0).len();
    let ran = b.key("Delete", Keys::default(), false).unwrap();
    assert!(ran.is_some(), "Delete is bound to an engine command");
    assert!(b.layers(0).len() < before, "the layer is gone");
    assert_eq!(b.key("F13", Keys::default(), false).unwrap(), None, "an unbound key does nothing");
}

#[test]
fn zooming_keeps_the_point_under_the_pointer_in_place() {
    let mut b = ridgeline();
    let (_, before) = top_layer(&mut b);
    let at = b.to_screen(before["x"].as_f64().unwrap(), before["y"].as_f64().unwrap());
    // Zoom in around the layer's corner: the corner stays under the pointer.
    b.zoom_at(2.0, at[0], at[1]);
    let after = b.to_screen(before["x"].as_f64().unwrap(), before["y"].as_f64().unwrap());
    assert!((after[0] - at[0]).abs() < 1e-6 && (after[1] - at[1]).abs() < 1e-6, "{at:?} -> {after:?}");
}

#[test]
fn a_zoom_sends_small_drafts_then_one_sharp_frame_once_it_rests() {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 2.0);
    b.open_path(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/ridgeline-app.figcraft")).unwrap();
    let sharp = b.render().unwrap();
    // Views snap outwards to whole pixels: a pixel more than the canvas at most.
    let about = |w: u32, want: u32| w == want || w == want + 1;
    assert!(about(sharp.width, 1600) && sharp.density == 2.0);
    let zoomed = b.tick(&[Input::Zoom { f: 1.25, x: 400.0, y: 300.0 }]);
    let draft = zoomed.frame.expect("a draft");
    assert!(
        draft.whole && draft.density == 2.0 * DRAFT_SHARE && about(draft.width, 800),
        "a quarter of the pixels: {}x{}",
        draft.width,
        draft.height
    );
    assert_eq!(draft.rgba.len(), (draft.width * draft.height * 4) as usize);
    assert!(zoomed.again, "the interface ticks on until the sharp frame comes");
    std::thread::sleep(std::time::Duration::from_millis(DRAFT_MS + 50));
    let rested = b.tick(&[]);
    let after = rested.frame.expect("the sharp frame");
    assert!(after.whole && after.density == 2.0 && about(after.width, 1600));
    assert!(!rested.again);
    assert!(b.tick(&[]).frame.is_none(), "nothing more to send");
}

#[test]
fn top_level_frames_get_name_labels_above_them() {
    let mut b = ridgeline();
    let labels = b.overlay().labels;
    assert!(!labels.is_empty());
    // A top-level frame's label starts at its top-left corner, on screen at the frame's position.
    let top: Vec<String> = b.layers(0).into_iter().map(|l| l.id).collect();
    let l = labels.iter().find(|l| l.kind == "frame" && top.contains(&l.id)).unwrap();
    let n = b.run("node.get", &json!({"id": l.id})).unwrap();
    let corner = b.to_screen(n["x"].as_f64().unwrap(), n["y"].as_f64().unwrap());
    assert!((corner[0] - l.corner[0]).abs() < 1e-6 && (corner[1] - l.corner[1]).abs() < 1e-6, "{corner:?} vs {:?} ({n})", l.corner);
}

#[test]
fn a_file_opened_before_any_document_fits_the_canvas_size_given_first() {
    // The interface sends its size before the first file exists; the fit must use it.
    let mut b = Bridge::new();
    b.resize(500.0, 300.0, 1.0);
    b.open_path(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/ridgeline-app.figcraft")).unwrap();
    let f = b.render().unwrap();
    // The picture covers the canvas (snapped outwards to whole pixels).
    assert!((500..=502).contains(&f.width) && (300..=302).contains(&f.height), "{}x{}", f.width, f.height);
    // Everything fits: the top-level layers' corners are on screen.
    for l in b.layers(0) {
        let n = b.run("node.get", &json!({ "id": l.id })).unwrap();
        let p = b.to_screen(n["x"].as_f64().unwrap(), n["y"].as_f64().unwrap());
        assert!(p[0] >= -1.0 && p[0] <= 501.0 && p[1] >= -1.0 && p[1] <= 301.0, "{} at {p:?}", l.name);
    }
}
