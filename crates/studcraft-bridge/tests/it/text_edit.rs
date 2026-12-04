//! Step 7: typing in a text on the canvas as in FigCraft: keys go to the editor while a text is
//! edited (with FigCraft's shortcuts live), copy and paste keep or match formatting, an IME
//! composition shows before it is committed, the caret and selection are drawn, and the design
//! panel's Typography acts on the selected characters.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use studcraft_bridge::{Bridge, FieldEdit, How, Input, Keys, MemoryClipboard};

const NONE: Keys = Keys { shift: false, alt: false, ctrl: false, meta: false };
const CTRL: Keys = Keys { ctrl: true, ..NONE };
const SHIFT: Keys = Keys { shift: true, ..NONE };
const CTRL_SHIFT: Keys = Keys { ctrl: true, shift: true, ..NONE };

fn blank() -> (Bridge, Arc<Mutex<MemoryClipboard>>) {
    let mut b = Bridge::new();
    b.resize(800.0, 600.0, 1.0);
    b.run("file.new", &json!({})).unwrap();
    let clip = Arc::new(Mutex::new(MemoryClipboard::default()));
    b.set_clipboard(Box::new(clip.clone()));
    (b, clip)
}

fn text(b: &mut Bridge, s: &str) -> Value {
    b.run("text.create", &json!({ "text": s, "x": 100, "y": 100, "props": { "fontSize": 24 } })).unwrap()["id"].clone()
}

fn chars(b: &mut Bridge, id: &Value) -> String {
    b.run("node.get", &json!({ "id": id })).unwrap()["characters"].as_str().unwrap_or_default().to_string()
}

/// Start typing in `id` with the caret at `caret`.
fn edit_at(b: &mut Bridge, id: &Value, caret: usize) {
    b.run("text.edit.begin", &json!({ "id": id, "caret": caret })).unwrap();
}

/// Select characters `a..z` of the text being typed in.
fn select(b: &mut Bridge, a: usize, z: usize) {
    b.run("text.edit.caret", &json!({ "index": a })).unwrap();
    b.run("text.edit.caret", &json!({ "index": z, "extend": true })).unwrap();
}

fn typed(b: &mut Bridge, s: &str) {
    b.tick(&[Input::Text { text: s.into() }]);
}

fn key(b: &mut Bridge, k: &str, keys: Keys) {
    b.key(k, keys, false).unwrap();
}

/// The font style the Typography section shows for what is selected now.
fn style_shown(b: &Bridge) -> Option<String> {
    b.design().typography.and_then(|t| t.font).and_then(|f| f.style)
}

fn caret_x(b: &mut Bridge) -> f64 {
    b.overlay().text.unwrap().caret[0][0]
}

#[test]
fn enter_starts_typing_and_the_keys_edit_the_text_until_escape() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hello");
    b.run("select.set", &json!({ "ids": [id] })).unwrap();
    key(&mut b, "Enter", NONE);
    assert!(b.editing_text(), "Enter on a text starts typing");
    typed(&mut b, "Hi");
    assert_eq!(chars(&mut b, &id), "Hi", "all of it was selected: typing replaces it");
    key(&mut b, "Backspace", NONE);
    key(&mut b, "ArrowLeft", NONE);
    typed(&mut b, "A");
    assert_eq!(chars(&mut b, &id), "AH", "Backspace, then the caret one to the left");
    key(&mut b, "z", NONE);
    assert_eq!(chars(&mut b, &id), "AH", "a letter key types only through the typed text, never as a tool key");
    key(&mut b, "Escape", NONE);
    assert!(!b.editing_text(), "Escape ends typing");
    assert_eq!(chars(&mut b, &id), "AH");
}

#[test]
fn a_character_key_that_reaches_the_canvas_as_typing_starts_is_typed() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hello");
    b.run("select.set", &json!({ "ids": [id] })).unwrap();
    let press = |key: &str, code: &str, keys: Keys| Input::Key { key: key.into(), code: Some(code.into()), keys, repeat: false };
    // Enter, then keys before the interface's typing box has the keyboard.
    b.tick(&[press("Enter", "Enter", NONE), press("H", "KeyH", SHIFT), press("*", "Digit8", SHIFT)]);
    assert_eq!(chars(&mut b, &id), "H*", "typed as shown on the key, not as the key's place");
}

#[test]
fn ctrl_b_bolds_only_the_selected_characters() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hello World");
    edit_at(&mut b, &id, 6);
    key(&mut b, "End", SHIFT);
    let before = style_shown(&b);
    key(&mut b, "b", CTRL);
    let world = style_shown(&b);
    assert_ne!(world, before, "the selected word's style changed");
    select(&mut b, 0, 5);
    assert_eq!(style_shown(&b), before, "the rest kept its style");
}

#[test]
fn ctrl_z_ends_typing_and_undoes_it() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hello");
    edit_at(&mut b, &id, 5);
    typed(&mut b, " there");
    assert_eq!(chars(&mut b, &id), "Hello there");
    key(&mut b, "z", CTRL);
    assert!(!b.editing_text(), "undo ends typing first");
    assert_eq!(chars(&mut b, &id), "Hello", "and takes the typing back");
}

#[test]
fn a_paste_keeps_the_copied_formatting_and_ctrl_shift_v_takes_the_carets() {
    let (mut b, clip) = blank();
    let id = text(&mut b, "Hello World");
    edit_at(&mut b, &id, 6);
    key(&mut b, "End", SHIFT);
    key(&mut b, "b", CTRL);
    let bold = style_shown(&b);
    key(&mut b, "c", CTRL);
    assert_eq!(clip.lock().unwrap().text.as_deref(), Some("World"), "the characters' text went to the clipboard");
    // Pasted at the start: bold, as copied.
    b.run("text.edit.caret", &json!({ "index": 0 })).unwrap();
    key(&mut b, "v", CTRL);
    assert_eq!(chars(&mut b, &id), "WorldHello World");
    select(&mut b, 0, 5);
    assert_eq!(style_shown(&b), bold, "a paste of what was copied keeps its formatting");
    // Pasted after "Hello" with Ctrl+Shift+V: in the style there.
    select(&mut b, 5, 10);
    let regular = style_shown(&b);
    assert_ne!(regular, bold);
    b.run("text.edit.caret", &json!({ "index": 10 })).unwrap();
    key(&mut b, "V", CTRL_SHIFT);
    assert_eq!(chars(&mut b, &id), "WorldHelloWorld World");
    select(&mut b, 10, 15);
    assert_eq!(style_shown(&b), regular, "Paste and match style takes the style at the caret");
}

#[test]
fn a_composition_shows_at_the_caret_but_joins_the_text_only_when_committed() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hi");
    edit_at(&mut b, &id, 2);
    let x0 = caret_x(&mut b);
    b.tick(&[Input::Preedit { text: "ka".into(), cursor: Some(2) }]);
    assert_eq!(chars(&mut b, &id), "Hi", "the composition isn't in the text yet");
    let shown = b.overlay().text.unwrap();
    assert!(!shown.underline.is_empty(), "it is underlined");
    assert!(shown.caret[0][0] > x0, "and the caret sits after it");
    b.tick(&[Input::Commit { text: "か".into() }]);
    assert_eq!(chars(&mut b, &id), "Hiか", "committed, it joins the text");
    assert!(b.overlay().text.unwrap().underline.is_empty());
}

#[test]
fn the_caret_moves_right_as_text_is_typed_and_selected_characters_are_highlighted() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hi");
    edit_at(&mut b, &id, 2);
    let o = b.overlay();
    assert!(o.outlines.is_empty() && o.selection.is_none(), "the selection's box gives way to the text's own outline");
    let t = o.text.unwrap();
    assert!(t.outline.is_some() && t.selection.is_empty() && !t.steady, "a blinking caret, nothing highlighted");
    let x0 = t.caret[0][0];
    typed(&mut b, "there");
    assert!(caret_x(&mut b) > x0, "the caret moved right");
    key(&mut b, "ArrowLeft", SHIFT);
    let t = b.overlay().text.unwrap();
    assert_eq!(t.selection.len(), 1, "one line of selected characters");
    assert!(t.steady, "with a selection the caret stays on");
}

#[test]
fn a_triple_click_while_typing_selects_the_line_under_the_pointer() {
    let (mut b, _) = blank();
    let id = text(&mut b, "One\nTwo");
    edit_at(&mut b, &id, 0);
    // A point on the second line: the caret's middle there.
    b.run("text.edit.caret", &json!({ "index": 5 })).unwrap();
    let [top, bottom] = b.overlay().text.unwrap().caret;
    b.run("text.edit.caret", &json!({ "index": 0 })).unwrap();
    b.pointer("triple", top[0], (top[1] + bottom[1]) / 2.0, NONE).unwrap();
    let sel = b.run("text.edit.selection", &json!({})).unwrap();
    assert_eq!(sel["text"].as_str().map(str::trim_end), Some("Two"), "{sel}");
}

#[test]
fn ctrl_shift_8_makes_a_bulleted_list_by_the_keys_place() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Item");
    edit_at(&mut b, &id, 0);
    // A US keyboard names Shift+8 `*`.
    b.tick(&[Input::Key { key: "*".into(), code: Some("Digit8".into()), keys: CTRL_SHIFT, repeat: false }]);
    let list = b.design().typography.unwrap().settings.list;
    assert_eq!(serde_json::to_value(list).unwrap(), json!("bulleted"));
}

#[test]
fn a_size_typed_with_characters_selected_changes_only_them() {
    let (mut b, _) = blank();
    let id = text(&mut b, "Hello World");
    edit_at(&mut b, &id, 0);
    select(&mut b, 6, 11);
    let e: FieldEdit =
        serde_json::from_value(json!({ "ids": [id], "key": "typography.fontSize", "value": 24, "how": { "t": "typed", "text": "40" } })).unwrap();
    b.field(&e).unwrap();
    let size = |b: &Bridge| b.design().typography.and_then(|t| t.font).and_then(|f| f.size);
    assert_eq!(size(&b), Some(40.0), "the selected characters took it");
    assert!(b.editing_text(), "typing goes on");
    select(&mut b, 0, 5);
    assert_eq!(size(&b), Some(24.0), "the others kept theirs");
    let e = FieldEdit { how: How::Typed { text: "+2".into() }, value: Some(24.0), ..e };
    b.field(&e).unwrap();
    assert_eq!(size(&b), Some(26.0), "typed maths works from the value shown");
    assert!(b.editing_text());
}

#[test]
fn the_text_tool_starts_a_new_text_and_an_empty_one_goes_away() {
    let (mut b, _) = blank();
    // The page's layers (all are texts here).
    let count = |b: &mut Bridge| {
        b.run("select.all", &json!({})).unwrap();
        let n = b.selection().len();
        b.run("select.set", &json!({ "ids": [] })).unwrap();
        n
    };
    b.choose_tool("text", Some("text")).unwrap();
    b.pointer("down", 200.0, 200.0, NONE).unwrap();
    b.pointer("up", 200.0, 200.0, NONE).unwrap();
    assert!(b.editing_text(), "a click with the Text tool starts typing");
    key(&mut b, "Escape", NONE);
    assert_eq!(count(&mut b), 0, "left empty, the new text is removed");
    b.choose_tool("text", Some("text")).unwrap();
    b.pointer("down", 200.0, 200.0, NONE).unwrap();
    b.pointer("up", 200.0, 200.0, NONE).unwrap();
    typed(&mut b, "Yo");
    key(&mut b, "Escape", NONE);
    assert_eq!(count(&mut b), 1, "with text in it, it stays");
}
