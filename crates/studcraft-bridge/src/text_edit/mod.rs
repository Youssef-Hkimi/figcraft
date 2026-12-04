//! Typing in a text layer on the canvas, ported from FigCraft's `crates/ui-egui/src/shortcuts.rs`
//! (`text_keys`, `text_key_event`, `text_key_name`, `insert_text`, `paste_text`, `copy_or_cut`,
//! `ime_event`, `triple_click_line`, `enter_text`) and `canvas.rs` (the composition shown in the
//! picture). The engine edits the text (`figcraft_engine::textedit`); this decides what each key and
//! each piece of typed text does while a text is edited, as FigCraft's canvas does. The interface
//! sends the keys ([`Bridge::key`]), the typed text and the IME's composition and commit (the
//! tick's `text`, `preedit` and `commit` inputs).

mod overlay;

use std::sync::Arc;

use figcraft_doc::Document;
use figcraft_engine::keymap::{self, Context, Mods, Platform};
use figcraft_engine::textedit;
use figcraft_engine::{Preedit, Session};
use serde_json::json;

pub use overlay::TextOverlay;

use crate::{Bridge, Keys};

/// The document with an IME composition put in at the caret, kept while the composition, the
/// document and the caret stay the same (FigCraft's `PreeditView`): the picture and the overlay
/// show it, the document gets it on commit.
pub(crate) struct Composed {
    key: (Arc<Document>, Preedit, usize),
    pub(crate) doc: Arc<Document>,
    /// The composition's char range and the IME's cursor in `doc`'s edited text.
    pub(crate) range: (usize, usize),
    pub(crate) cursor: usize,
}

/// What a clipboard chord asks for while typing (egui's Copy, Cut and Paste events on Windows:
/// Ctrl+C or Ctrl+Insert, Ctrl+X or Shift+Delete, Ctrl+V or Shift+Insert), and FigCraft's Paste and
/// match style chord (Ctrl+Shift+V, Ctrl+Alt+V).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Chord {
    Copy,
    Cut,
    Paste,
    PastePlain,
}

fn chord(key: &str, k: Keys) -> Option<Chord> {
    let cmd = k.ctrl || k.meta;
    let only_cmd = cmd && !k.shift && !k.alt;
    let letter = (key.chars().count() == 1).then(|| key.to_ascii_lowercase());
    match (letter.as_deref(), key) {
        (Some("c"), _) if only_cmd => Some(Chord::Copy),
        (Some("x"), _) if only_cmd => Some(Chord::Cut),
        (Some("v"), _) if only_cmd => Some(Chord::Paste),
        (Some("v"), _) if cmd && (k.alt || k.shift) => Some(Chord::PastePlain),
        (_, "Insert") if k.ctrl => Some(Chord::Copy),
        (_, "Delete") if k.shift && !cmd && !k.alt => Some(Chord::Cut),
        (_, "Insert") if k.shift => Some(Chord::Paste),
        _ => None,
    }
}

/// The editor's name for a key the browser names `key`, if typing does something with it
/// (FigCraft's `text_key_name`).
fn text_key_name(key: &str, cmd: bool) -> Option<&'static str> {
    Some(match key {
        "Backspace" => "Backspace",
        "Delete" => "Delete",
        "ArrowLeft" => "Left",
        "ArrowRight" => "Right",
        "ArrowUp" => "Up",
        "ArrowDown" => "Down",
        "Home" => "Home",
        "End" => "End",
        "Enter" => "Enter",
        "Escape" => "Escape",
        "Tab" => "Tab",
        "a" | "A" if cmd => "SelectAll",
        _ => return None,
    })
}

fn composing(s: &Session) -> bool {
    s.ds().is_ok_and(|d| d.text_edit.as_ref().is_some_and(|te| te.preedit.is_some()))
}

impl Bridge {
    /// Whether a text is being typed in.
    pub fn editing_text(&self) -> bool {
        self.session.ds().is_ok_and(|d| d.text_edit.is_some())
    }

    /// A key while a text is edited (`key` as the browser names it, `keymap_name` the keymap's
    /// spelling of it), as FigCraft's `text_key_event` takes it after egui turned the clipboard
    /// chords into Copy, Cut and Paste. Returns the id of the command a shortcut ran.
    pub(crate) fn text_key(&mut self, key: &str, keymap_name: &str, k: Keys) -> Result<Option<String>, String> {
        // Keys during a composition are the IME's (Enter picks a candidate, Escape cancels).
        if composing(&self.session) {
            return Ok(None);
        }
        match chord(key, k) {
            Some(Chord::Copy) => return self.copy_chars(false).map(|()| Some("edit.copy".into())),
            Some(Chord::Cut) => return self.copy_chars(true).map(|()| Some("edit.cut".into())),
            Some(Chord::Paste) => return self.paste_chars(false).map(|()| Some("edit.paste".into())),
            Some(Chord::PastePlain) => return self.paste_chars(true).map(|()| Some("edit.paste".into())),
            None => {}
        }
        let cmd = k.ctrl || k.meta;
        let mods = Mods { shift: k.shift, alt: k.alt, cmd, ctrl: k.ctrl };
        // Shortcuts live while typing (Bold, lists, alignment, size and spacing steps, Save…).
        if cmd || k.alt {
            let binding = keymap::lookup(Platform::Other, Context::Text, keymap_name, mods)
                .filter(|b| b.id != "board.mindMapAdd" || figcraft_engine::board::mind_node_target(&self.session).is_some());
            if let Some(b) = binding {
                return self.invoke(b.id);
            }
        }
        // Undo and redo end the typing first.
        if cmd && key.eq_ignore_ascii_case("z") {
            textedit::end(&mut self.session).map_err(|e| e.to_string())?;
            let id = if k.shift { "edit.redo" } else { "edit.undo" };
            self.run(id, &json!({}))?;
            return Ok(Some(id.into()));
        }
        let Some(name) = text_key_name(key, cmd) else { return Ok(None) };
        // Ctrl+Enter ends the typing.
        if name == "Enter" && cmd {
            textedit::end(&mut self.session).map_err(|e| e.to_string())?;
            return Ok(None);
        }
        let (word, line) = keymap::text_motion(Platform::Other, name, mods);
        textedit::key(&mut self.session, name, k.shift, word, line).map_err(|e| e.to_string())?;
        Ok(None)
    }

    /// Typed text (the engine evens out line endings and drops control characters).
    pub fn type_text(&mut self, text: &str) -> Result<(), String> {
        if !self.editing_text() {
            return Ok(());
        }
        textedit::insert(&mut self.session, text).map_err(|e| e.to_string())
    }

    /// The IME's composition so far, shown at the caret; `cursor`: the IME's cursor in it (chars).
    pub fn preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<(), String> {
        if !self.editing_text() {
            return Ok(());
        }
        textedit::preedit(&mut self.session, text, cursor).map_err(|e| e.to_string())
    }

    /// The IME's composition committed: it goes into the text.
    pub fn commit_text(&mut self, text: &str) -> Result<(), String> {
        if !self.editing_text() {
            return Ok(());
        }
        textedit::insert_ime_commit(&mut self.session, text).map(|_| ()).map_err(|e| e.to_string())
    }

    /// Copy (or cut) the selected characters: their text to the clipboard, their formatting kept
    /// for a paste back into a text (FigCraft's `copy_or_cut`).
    fn copy_chars(&mut self, cut: bool) -> Result<(), String> {
        let selected = textedit::selected_text(&self.session).filter(|t| !t.is_empty());
        if let Some(text) = &selected {
            self.clipboard.set_text(text);
            self.text_copy = textedit::selected_rich_text(&self.session);
        }
        if cut && selected.is_some() {
            textedit::key(&mut self.session, "Delete", false, false, false).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Paste the clipboard's text at the caret: with the formatting it was copied with when it is
    /// what StudCraft last copied, otherwise (or with `plain`) in the style at the caret (FigCraft's
    /// `paste_text` and its Paste and match style chord).
    fn paste_chars(&mut self, plain: bool) -> Result<(), String> {
        let Some(text) = self.clipboard.text()?.filter(|t| !t.is_empty()) else { return Ok(()) };
        let pasted = text.replace("\r\n", "\n").replace('\r', "\n");
        match self.text_copy.clone().filter(|c| !plain && c.text == pasted) {
            Some(rich) => textedit::insert_rich(&mut self.session, &rich),
            None => textedit::insert(&mut self.session, &text),
        }
        .map_err(|e| e.to_string())
    }

    /// A third quick click while typing selects the line under the pointer (screen point `x`,
    /// `y`), when it is on the text (FigCraft's `triple_click_line`; the engine takes the double).
    pub(crate) fn triple_click_line(&mut self, x: f64, y: f64) -> Result<(), String> {
        let Ok(ds) = self.session.ds() else { return Ok(()) };
        let Some(id) = ds.text_edit.as_ref().map(|te| te.id) else { return Ok(()) };
        let (px, py) = ds.view.screen_to_page(x, y);
        let p = figcraft_geom::Point::new(px, py);
        let inside = ds.doc.world_bounds(id).is_some_and(|b| b.contains(p));
        if !inside {
            return Ok(());
        }
        let Ok(index) = self.session.text_index_at(id, p) else { return Ok(()) };
        self.run("text.edit.selectLine", &json!({ "index": index })).map(|_| ())
    }

    /// The document with the IME's composition in it, while there is one (built again only when
    /// the document, the composition or the caret changed).
    pub(crate) fn composed(&mut self) -> Option<&Composed> {
        let key = {
            let ds = self.session.ds().ok()?;
            let te = ds.text_edit.as_ref()?;
            te.preedit.clone().map(|p| (ds.doc.clone(), p, te.caret))
        };
        let Some(key) = key else {
            self.composed = None;
            return None;
        };
        let same = self.composed.as_ref().is_some_and(|c| Arc::ptr_eq(&c.key.0, &key.0) && c.key.1 == key.1 && c.key.2 == key.2);
        if !same {
            self.composed = textedit::preedit_doc(&self.session).map(|(doc, range, cursor)| Composed { key, doc: Arc::new(doc), range, cursor });
        }
        self.composed.as_ref()
    }
}
