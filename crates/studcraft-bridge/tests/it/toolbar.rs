//! Step 4: the toolbar follows FigCraft's rules (the tool a group shows, Draw mode, the pills for
//! vector edit and the shape builder), keys for the interface's own parts reach it, tools StudCraft
//! can't finish yet are refused with the reason, and the Actions palette runs and remembers.

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, Input, Keys, ToolGroup, Toolbar};

fn blank() -> Bridge {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    b
}

fn groups(b: &mut Bridge) -> Vec<ToolGroup> {
    match b.toolbar() {
        Toolbar::Main { groups, .. } => groups,
        other => panic!("expected the main pill, got {other:?}"),
    }
}

fn group(b: &mut Bridge, key: &str) -> ToolGroup {
    groups(b).into_iter().find(|g| g.key == key).unwrap()
}

fn id(v: &Value) -> Value {
    v["id"].clone()
}

const NONE: Keys = Keys { shift: false, alt: false, ctrl: false, meta: false };

#[test]
fn a_group_shows_the_tool_last_picked_from_its_flyout() {
    let mut b = blank();
    assert_eq!(group(&mut b, "shape").shown.id, "rectangle", "the first tool at first");
    b.choose_tool("ellipse", Some("shape")).unwrap();
    let g = group(&mut b, "shape");
    assert!(g.active && g.shown.id == "ellipse");
    b.choose_tool("move", None).unwrap();
    let g = group(&mut b, "shape");
    assert!(!g.active && g.shown.id == "ellipse", "remembered once another tool is on");
    // A tool picked by its key shows while it is on, but isn't remembered.
    b.tick(&[Input::Key { key: "l".into(), code: None, keys: NONE, repeat: false }]);
    assert_eq!(group(&mut b, "shape").shown.id, "line");
    b.choose_tool("move", None).unwrap();
    assert_eq!(group(&mut b, "shape").shown.id, "ellipse");
}

#[test]
fn draw_mode_puts_the_pen_and_pencil_first_and_picks_the_pencil() {
    let mut b = blank();
    b.set_mode("draw").unwrap();
    let Toolbar::Main { groups, tool, mode, .. } = b.toolbar() else { panic!() };
    assert_eq!((tool, mode), ("pencil", "draw"));
    let keys: Vec<&str> = groups.iter().map(|g| g.key).collect();
    assert!(keys.iter().position(|k| *k == "draw_pencil") < keys.iter().position(|k| *k == "frame"), "{keys:?}");
    b.set_mode("design").unwrap();
    let Toolbar::Main { groups, tool, .. } = b.toolbar() else { panic!() };
    assert_eq!(tool, "move", "Design leaves the pencil");
    assert!(groups.iter().all(|g| !g.key.starts_with("draw_")));
}

#[test]
fn vector_edit_and_the_shape_builder_swap_the_pill() {
    let mut b = blank();
    let r = b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 100 })).unwrap();
    let s = b.run("node.create", &json!({ "type": "rectangle", "x": 50, "y": 50, "width": 100, "height": 100 })).unwrap();
    b.run("vector.edit.begin", &json!({ "id": id(&r) })).unwrap();
    let Toolbar::Edit { tools, .. } = b.toolbar() else { panic!("vector edit shows its tools") };
    assert!(tools.iter().any(|t| t.active), "one of them is on");
    b.run("vector.edit.end", &json!({})).unwrap();
    b.run("select.set", &json!({ "ids": [id(&r), id(&s)] })).unwrap();
    b.choose_tool("shapeBuilder", Some("pen")).unwrap();
    let Toolbar::Builder { hint, .. } = b.toolbar() else { panic!("the shape builder shows its modes") };
    assert!(hint.contains("merge"), "{hint}");
}

#[test]
fn a_tool_studcraft_cant_finish_yet_is_refused_with_the_reason() {
    let mut b = blank();
    let t = group(&mut b, "comment");
    assert!(t.shown.off.is_some(), "greyed with why");
    b.choose_tool("comment", Some("comment")).unwrap();
    assert!(!group(&mut b, "comment").active, "not picked");
    let reply = b.tick(&[Input::Key { key: "c".into(), code: None, keys: NONE, repeat: false }]);
    assert!(!group(&mut b, "comment").active, "its key doesn't pick it either");
    assert!(reply.ui.iter().any(|r| r.kind == "note"), "and says why");
}

#[test]
fn ctrl_k_asks_the_interface_for_the_actions_palette() {
    let mut b = blank();
    let reply = b.tick(&[Input::Key { key: "k".into(), code: None, keys: Keys { ctrl: true, ..NONE }, repeat: false }]);
    assert!(reply.ui.iter().any(|r| r.kind == "palette.actions"), "{:?}", reply.ui);
}

#[test]
fn the_toolbar_is_sent_only_when_it_changed() {
    let mut b = blank();
    assert!(b.tick(&[]).toolbar.is_some(), "the first tick sends it");
    assert!(b.tick(&[]).toolbar.is_none());
    assert!(b.tick(&[Input::Tool { tool: "frame".into(), group: Some("frame".into()) }]).toolbar.is_some());
    assert!(b.tick(&[Input::Reset]).toolbar.is_some(), "a new interface gets it again");
}

#[test]
fn actions_search_runs_and_the_action_comes_back_first_under_recents() {
    let mut b = blank();
    let a = b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 10, "height": 10 })).unwrap();
    let c = b.run("node.create", &json!({ "type": "rectangle", "x": 20, "y": 0, "width": 10, "height": 10 })).unwrap();
    b.run("select.set", &json!({ "ids": [id(&a), id(&c)] })).unwrap();
    let found = b.actions("group sel", "all");
    let row = found.iter().flat_map(|s| &s.rows).find(|r| r.key == "command:object.group").expect("Group selection is found");
    assert!(!row.hint.is_empty(), "with its shortcut");
    b.run_action(&row.key.clone()).unwrap();
    let sel = b.selection();
    assert!(sel.len() == 1 && json!(sel[0]) != id(&a) && json!(sel[0]) != id(&c), "the layers were grouped: {sel:?}");
    let all = b.actions("", "all");
    assert_eq!(all.first().map(|s| s.name.as_str()), Some("Recents"));
    assert_eq!(all[0].rows[0].key, "command:object.group");
    assert!(b.actions("plugins.", "all").iter().flat_map(|s| &s.rows).all(|r| !r.key.contains("plugin")), "no plugin commands");
}

#[test]
fn the_assets_tab_lists_the_files_components_and_places_one() {
    let mut b = blank();
    let r = b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 40, "name": "Badge" })).unwrap();
    b.run("select.set", &json!({ "ids": [id(&r)] })).unwrap();
    b.run("component.create", &json!({})).unwrap();
    let rows: Vec<_> = b.actions("bad", "assets").into_iter().flat_map(|s| s.rows).collect();
    let row = rows.iter().find(|r| r.key.starts_with("component:")).expect("the component is listed");
    assert!(b.actions("", "plugins").is_empty(), "no plugins in StudCraft");
    let before = b.layers(0).len();
    b.run_action(&row.key.clone()).unwrap();
    assert!(b.layers(0).len() > before, "an instance is placed");
}
