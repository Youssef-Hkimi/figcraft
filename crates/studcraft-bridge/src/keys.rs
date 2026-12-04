//! Keys on the canvas, ported from FigCraft's `crates/ui-egui/src/shortcuts.rs` (`key_event`,
//! `run_binding`, `enter_text`, `opacity_digit`): vector edit mode and the shape builder take their
//! own keys first, then FigCraft's keymap with the keyboard's twists (Escape steps out before it
//! deselects, Delete ends a pen path, Enter places a shape or edits the selected vector), then the
//! arrows (nudge, resize, rotate, pan, the placement crosshair) and the number keys (opacity).
//! FigCraft's interface-only keys (the pick cursor, the keyboard selection box, crop mode, the
//! colour picker) have no StudCraft part yet and are left out.

use figcraft_engine::catalog::MENU;
use figcraft_engine::keymap::{self, Context, Mods, Platform};
use figcraft_engine::{UiRequest, find_command};
use serde_json::json;
use web_time::Instant;

use crate::{Bridge, Keys, toolbar};

/// How soon a second number key must follow the first to make an exact percentage (FigCraft's
/// `OPACITY_CHAIN_SECS`).
const OPACITY_CHAIN_SECS: f64 = 0.6;

/// The browser's key name in the keymap's spelling.
fn keymap_name(key: &str) -> String {
    match key {
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "Escape" => "Esc".into(),
        "ContextMenu" => "Menu".into(),
        " " => "Space".into(),
        k => k.to_string(),
    }
}

/// The key a key press names, as egui names it: a digit key's own digit when the layout gives a
/// symbol there (Shift+8 is `*` on a US keyboard, a bare digit key `&` on a French one), as egui
/// falls back to the key's place for a symbol it has no key for (`code`: the browser's `Digit8`).
pub(crate) fn physical(key: &str, code: Option<&str>) -> String {
    match code.and_then(|c| c.strip_prefix("Digit")) {
        Some(d) if d.len() == 1 && key.chars().count() == 1 => d.to_string(),
        _ => key.to_string(),
    }
}

/// The browser's key name as FigCraft's tools read it (egui's names: "A", "Escape", "ArrowLeft").
fn tool_name(key: &str) -> String {
    let mut c = key.chars();
    match (c.next(), c.next()) {
        (Some(' '), None) => "Space".into(),
        (Some(ch), None) => ch.to_uppercase().collect(),
        _ => key.to_string(),
    }
}

impl Bridge {
    /// A key on the canvas (`key` as the browser names it: "Delete", "ArrowLeft", "r"…), as
    /// FigCraft's canvas takes it. `repeat`: the key is held and the system repeats it (only undo,
    /// redo, zoom and the arrows go on). Returns the id of the command a binding ran, if one did.
    pub fn key(&mut self, key: &str, keys: Keys, repeat: bool) -> Result<Option<String>, String> {
        // Typing in a text: every key is the editor's (`text_edit`).
        if self.editing_text() {
            return self.text_key(key, &keymap_name(key), keys);
        }
        let cmd = keys.ctrl || keys.meta;
        let none = !keys.shift && !keys.alt && !cmd;
        // Vector edit mode and the shape builder have their own keys (tools, nudging points,
        // delete, join, Enter to finish; Enter ends a pen path); the rest fall through.
        if self.session.tool_key(&tool_name(key), keys.shift, keys.alt, cmd).map_err(|e| e.to_string())? {
            return Ok(None);
        }
        let mods = Mods { shift: keys.shift, alt: keys.alt, cmd, ctrl: keys.ctrl };
        let binding = keymap::lookup(Platform::Other, Context::Canvas, &keymap_name(key), mods)
            .filter(|b| b.id != "board.mindMapAdd" || figcraft_engine::board::mind_node_target(&self.session).is_some());
        if let Some(b) = binding {
            if repeat && !matches!(b.id, "edit.undo" | "edit.redo" | "view.zoomIn" | "view.zoomOut") {
                return Ok(None);
            }
            return self.binding(b.id);
        }
        if let Some((dx, dy)) = arrow(key) {
            self.arrow(dx, dy, keys)?;
            return Ok(None);
        }
        if none && !repeat {
            self.opacity_digit(key)?;
        }
        Ok(None)
    }

    /// Run what a key is bound to, with FigCraft's twists (its `run_binding`).
    fn binding(&mut self, id: &str) -> Result<Option<String>, String> {
        let tool = self.session.tool.tool;
        match id {
            // Escape: cancel a gesture, finish a pen path, leave vector editing, then deselect.
            "select.none" => {
                self.session.escape().map_err(|e| e.to_string())?;
                return Ok(Some(id.into()));
            }
            "edit.delete" if self.session.tool.pen.is_some() => {
                self.session.pen_finish().map_err(|e| e.to_string())?;
                return Ok(Some(id.into()));
            }
            // Enter with a shape or frame tool chosen places one in the middle of the view.
            "select.children" if tool.draws_shape() => {
                self.run("tool.place", &json!({}))?;
                return Ok(Some("tool.place".into()));
            }
            "select.children" if self.enter_selection()? => return Ok(Some(id.into())),
            _ => {}
        }
        self.invoke(id)
    }

    /// Run a command as FigCraft's menus do (its `menus::invoke`), for a key or the Actions
    /// palette: an interface part's id goes to the interface, a tool StudCraft can't finish yet is
    /// refused with the reason, Open asks for the file first; the rest run in the engine.
    pub(crate) fn invoke(&mut self, id: &str) -> Result<Option<String>, String> {
        // The system clipboard's part of Copy, Cut, Paste and Copy as (`clipboard.rs`).
        let clipboard = match id {
            "edit.copy" | "edit.cut" => Some(self.copy(id)),
            "edit.paste" => Some(self.paste(None)),
            "edit.pasteReplace" => Some(self.paste_replace()),
            _ if crate::clipboard::COPY_AS.contains(&id) => Some(self.copy_as(id)),
            _ => None,
        };
        if let Some(done) = clipboard {
            done?;
            return Ok(Some(id.into()));
        }
        // A view StudCraft doesn't draw yet (rulers, the pixel grid, the hidden interface) or a mode
        // it can't show (cropping): said, not toggled unseen.
        if let Some(why) = crate::context_menu::not_in_studcraft(id) {
            self.note(why);
            return Ok(None);
        }
        // A feature StudCraft hides (`studcraft.toml`): said, not run.
        if !self.shown(id) {
            let label = MENU.iter().find(|m| m.id == id).map_or(id, |m| m.label.trim_end_matches(['…', '.']));
            self.note(&format!("{} is turned off in StudCraft", studcraft_core::brand::text(label)));
            return Ok(None);
        }
        // A key for the interface's own part (Actions, a panel, a dialog): the interface does it,
        // or says it isn't in StudCraft yet.
        if find_command(id).is_none() {
            // Its menu name, so the interface can say what isn't there yet.
            let label = MENU.iter().find(|m| m.id == id).map(|m| studcraft_core::brand::text(m.label.trim_end_matches(['…', '.'])));
            self.ui.push(UiRequest { kind: id.into(), data: json!({ "label": label }) });
            return Ok(Some(id.into()));
        }
        // A tool StudCraft can't finish yet is refused with the reason, as on the toolbar.
        if let Some(why) = id.strip_prefix("tool.").and_then(figcraft_engine::ToolId::from_id).and_then(toolbar::not_yet) {
            self.note(why);
            return Ok(None);
        }
        // Open and Import need a file chosen first: the interface shows its dialog, as FigCraft's does.
        if let Some(dialog) = match id {
            "file.open" => Some("dialog.open"),
            "file.import" => Some("dialog.import"),
            _ => None,
        } {
            self.ui.push(UiRequest { kind: dialog.into(), data: json!({}) });
            return Ok(Some(id.into()));
        }
        self.run(id, &json!({}))?;
        Ok(Some(id.into()))
    }

    /// Enter on the selection (FigCraft's `enter_text`): a board object types in its text, a text
    /// layer starts typing, shapes are edited as vectors (several at once when they can be).
    fn enter_selection(&mut self) -> Result<bool, String> {
        let sel = self.session.selection();
        if sel.len() > 1 {
            let Ok(doc) = self.session.doc() else { return Ok(false) };
            let Some(ids) = figcraft_engine::vectoredit::enter_targets(doc, &sel) else { return Ok(false) };
            self.run("vector.edit.begin", &json!({ "ids": ids }))?;
            return Ok(true);
        }
        let Some(first) = sel.first().copied() else { return Ok(false) };
        // A board object (a sticky, a shape with text, a label): type in its text.
        match figcraft_engine::board::edit_text(&mut self.session, first) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(e) => {
                self.note(&e.to_string());
                return Ok(true);
            }
        }
        let Ok(doc) = self.session.doc() else { return Ok(false) };
        let Some(n) = doc.node(first) else { return Ok(false) };
        let (id, text, shape) = (n.id, matches!(n.kind, figcraft_doc::NodeKind::Text(_)), n.kind.is_shape());
        if text {
            figcraft_engine::textedit::begin(&mut self.session, id, None, false).map_err(|e| e.to_string())?;
            return Ok(true);
        }
        if shape {
            self.run("vector.edit.begin", &json!({ "id": id }))?;
            return Ok(true);
        }
        Ok(false)
    }

    /// The arrows: with nothing selected they move the placement crosshair (a shape or frame tool
    /// chosen) or pan the view; otherwise they nudge the selection (Shift: the big nudge),
    /// Ctrl+arrows resize it and Ctrl+Alt+arrows turn it a degree (Shift: 15).
    fn arrow(&mut self, dx: f64, dy: f64, keys: Keys) -> Result<(), String> {
        let cmd = keys.ctrl || keys.meta;
        let big = keys.shift;
        let empty = self.session.selection().is_empty();
        let shape_tool = self.session.tool.tool.draws_shape() && !self.session.tool.dev_mode;
        let out = if empty && shape_tool && !cmd && !keys.alt {
            self.run("tool.crosshair", &json!({ "dx": dx, "dy": dy, "big": big }))
        } else if empty {
            self.run("view.pan", &json!({ "dx": dx, "dy": dy, "big": big }))
        } else if cmd && keys.alt {
            // Not while points are being edited: the layer must not turn under the editor. About
            // the selection's rotation origin, so repeated turns stay put.
            if self.session.ds().is_ok_and(|d| d.vector_edit.is_some()) {
                return Ok(());
            }
            let step = if big { 15.0 } else { 1.0 };
            let origin = self.session.ds().ok().and_then(|d| d.origin_point());
            self.run(
                "transform.rotate",
                &json!({ "degrees": if dx + dy < 0.0 { -step } else { step }, "cx": origin.map(|o| o.x), "cy": origin.map(|o| o.y) }),
            )
        } else if cmd {
            self.run("transform.nudgeSize", &json!({ "dw": dx, "dh": dy, "big": big }))
        } else {
            self.run("transform.nudge", &json!({ "dx": dx, "dy": dy, "big": big }))
        };
        out.map(|_| ())
    }

    /// Number keys set the selection's opacity: one digit is tens of percent (0: 100%), a second
    /// digit typed soon after makes the exact percentage.
    fn opacity_digit(&mut self, key: &str) -> Result<(), String> {
        let mut c = key.chars();
        let (Some(d), None) = (c.next().and_then(|ch| ch.to_digit(10)), c.next()) else { return Ok(()) };
        if !self.session.prefs.number_keys_opacity || self.session.selection().is_empty() {
            return Ok(());
        }
        let now = Instant::now();
        let first = self.opacity_digit.take().filter(|(_, t)| now.duration_since(*t).as_secs_f64() <= OPACITY_CHAIN_SECS).map(|(d, _)| d);
        let digits = match first {
            Some(f) => format!("{f}{d}"),
            None => {
                self.opacity_digit = Some((d, now));
                d.to_string()
            }
        };
        self.run("object.opacityKeys", &json!({ "digits": digits })).map(|_| ())
    }
}

/// An arrow key's direction.
fn arrow(key: &str) -> Option<(f64, f64)> {
    match key {
        "ArrowLeft" => Some((-1.0, 0.0)),
        "ArrowRight" => Some((1.0, 0.0)),
        "ArrowUp" => Some((0.0, -1.0)),
        "ArrowDown" => Some((0.0, 1.0)),
        _ => None,
    }
}
