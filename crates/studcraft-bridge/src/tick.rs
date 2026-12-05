//! One round trip per screen refresh: the interface sends the input it collected since the last
//! frame, gets back the picture's changed parts and what to draw on top, packed in one buffer.
//!
//! Packed reply: 4 bytes (little-endian length `n`), `n` bytes of JSON [`Reply`], then the frame's
//! pixels (`Frame::rgba`). Both hosts hand these bytes over as they are.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Bridge, FileState, Frame, Keys, LabelBox, Overlay, Toolbar};
use figcraft_engine::UiRequest;

/// One input event, in the order it happened.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Input {
    /// The viewport's size (logical pixels) and device pixel ratio.
    Resize { w: f64, h: f64, dpr: f64 },
    /// Pan by logical pixels.
    Pan { dx: f64, dy: f64 },
    /// Zoom by a factor around a point.
    Zoom { f: f64, x: f64, y: f64 },
    /// `kind`: down, move, up, hover, double, triple, leave.
    Pointer {
        kind: String,
        x: f64,
        y: f64,
        #[serde(default)]
        keys: Keys,
    },
    Key {
        key: String,
        /// Where the key is on the keyboard (the browser's `code`: `KeyA`, `Digit8`).
        #[serde(default)]
        code: Option<String>,
        #[serde(default)]
        keys: Keys,
        /// The key is held and the system repeats it.
        #[serde(default)]
        repeat: bool,
    },
    /// The modifier keys changed (with the pointer still).
    Mods { keys: Keys },
    /// The frame name labels as drawn.
    Labels { boxes: Vec<LabelBox> },
    /// The interface lost its image: send the next one whole (and the toolbar).
    Reset,
    /// A tool picked on the toolbar; `group`: from that group's flyout, which remembers it.
    Tool {
        tool: String,
        #[serde(default)]
        group: Option<String>,
    },
    /// The toolbar's mode switcher: "draw" or "design".
    Mode { mode: String },
    /// Fit the content in the view as a file or page opens (`studcraft.view.fitOpened`: up to 100%,
    /// clear of the canvas bars), after the inputs before it (a new canvas's size).
    Fit,
    /// Text typed into the text being edited.
    Text { text: String },
    /// The IME's composition so far and its cursor in it (chars).
    Preedit {
        text: String,
        #[serde(default)]
        cursor: Option<usize>,
    },
    /// The IME's composition committed.
    Commit { text: String },
    /// StudCraft's View mode on or off (`view_mode.rs`).
    View { on: bool },
    /// Roblox mode's device tab (`roblox/`): `pc`, `phone` or `console`.
    Device { id: String },
}

/// What a tick tells the interface besides the pixels.
#[derive(Debug, Default, Serialize)]
pub struct Reply {
    pub frame: Option<Frame>,
    pub overlay: Overlay,
    pub zoom: f64,
    /// The document's revision: when it changes, the layers list may have.
    pub revision: u64,
    /// The page's colour behind the picture and the overlay green for it (they change with the
    /// page or file, also when an agent switches them).
    pub background: String,
    pub accent: &'static str,
    pub selection: Vec<String>,
    /// The active file (`None` when none is open).
    pub file: Option<FileState>,
    /// The engine asks the interface for a dialog (`dialog.saveAs`, `dialog.unsaved`,
    /// `dialog.open`) or another of its parts (`layers.rename`).
    pub ui: Vec<UiRequest>,
    /// Commands the keys ran.
    pub ran: Vec<String>,
    pub errors: Vec<String>,
    /// Time spent in the bridge, in milliseconds (input and render).
    pub ms: f64,
    /// Tick again at the next screen refresh even with no input (a drag held at the canvas's edge
    /// keeps panning).
    pub again: bool,
    /// The toolbar, when it changed since the last tick.
    pub toolbar: Option<Toolbar>,
    /// StudCraft's View mode is on: the person's edits are refused.
    pub view: bool,
    /// Roblox mode's device tabs, when they changed since the last tick.
    pub devices: Option<crate::Tabs>,
    /// The chosen device drawn over the screen the selection is in.
    pub marks: Option<crate::Marks>,
}

impl Bridge {
    /// Apply `inputs` and render.
    pub fn tick(&mut self, inputs: &[Input]) -> Reply {
        let t0 = web_time::Instant::now();
        let mut reply = Reply::default();
        // A file opened or closed elsewhere (an agent) takes the canvas's size first.
        self.follow_document();
        for input in inputs {
            let out = match input {
                Input::Resize { w, h, dpr } => {
                    self.resize(*w, *h, *dpr);
                    Ok(())
                }
                Input::Pan { dx, dy } => {
                    self.pan(*dx, *dy);
                    Ok(())
                }
                Input::Zoom { f, x, y } => {
                    self.zoom_at(*f, *x, *y);
                    Ok(())
                }
                // In View mode a press selects; that its drag can't move anything goes unsaid (the
                // toolbar says View mode).
                Input::Pointer { kind, x, y, keys } => match self.pointer(kind, *x, *y, *keys) {
                    Err(e) if self.view_mode() && e.contains(figcraft_engine::live::STUDCRAFT_VIEW) => Ok(()),
                    out => out,
                },
                // A character's key that reached the canvas before the typing box took the keyboard
                // (typing has just started) is typed, as FigCraft types it.
                Input::Key { key, keys, .. }
                    if self.editing_text()
                        && !(keys.ctrl || keys.alt || keys.meta)
                        && key.chars().count() == 1
                        && !key.chars().any(char::is_control) =>
                {
                    self.type_text(key)
                }
                Input::Key { key, code, keys, repeat } => {
                    self.key(&crate::keys::physical(key, code.as_deref()), *keys, *repeat).map(|ran| reply.ran.extend(ran))
                }
                Input::Mods { keys } => self.modifiers(*keys),
                Input::Labels { boxes } => {
                    self.set_labels(boxes);
                    Ok(())
                }
                Input::Reset => {
                    self.reset_image();
                    self.resend_toolbar();
                    self.resend_device_tabs();
                    Ok(())
                }
                Input::Tool { tool, group } => self.choose_tool(tool, group.as_deref()),
                Input::Mode { mode } => self.set_mode(mode),
                Input::Fit => self.run("studcraft.view.fitOpened", &serde_json::json!({})).map(|_| ()),
                Input::Text { text } => self.type_text(text),
                Input::Preedit { text, cursor } => self.preedit(text, *cursor),
                Input::Commit { text } => self.commit_text(text),
                Input::View { on } => self.set_view(*on),
                Input::Device { id } => self.set_device(id),
            };
            if let Err(e) = out {
                reply.errors.push(e);
            }
        }
        reply.again = self.autopan(&mut reply.errors);
        reply.frame = self.render();
        // A zoom draft is replaced by the sharp frame once the zoom rests: tick until then.
        reply.again |= self.drafting();
        reply.overlay = self.overlay();
        reply.zoom = self.zoom();
        reply.revision = self.revision();
        reply.background = self.background();
        reply.accent = self.accent();
        reply.selection = self.selection();
        reply.file = self.file();
        reply.toolbar = self.toolbar_changed();
        reply.view = self.view_mode();
        reply.devices = self.device_tabs_changed();
        reply.marks = self.device_marks();
        reply.ui = self.take_ui_requests();
        reply.ms = t0.elapsed().as_secs_f64() * 1000.0;
        reply
    }

    /// [`Self::tick`] from JSON input, packed for the interface (see the module notes).
    pub fn tick_packed(&mut self, inputs_json: &str) -> Vec<u8> {
        let inputs: Vec<Input> = match serde_json::from_str(inputs_json) {
            Ok(v) => v,
            Err(e) => {
                let reply = Reply { errors: vec![format!("bad input: {e}")], ..Default::default() };
                return pack(&reply, &[]);
            }
        };
        let mut reply = self.tick(&inputs);
        let rgba = reply.frame.as_mut().map(|f| std::mem::take(&mut f.rgba)).unwrap_or_default();
        pack(&reply, &rgba)
    }

    /// The document's revision (changes with every edit).
    pub fn revision(&self) -> u64 {
        self.session.ds().map(|d| d.revision).unwrap_or(0)
    }
}

/// `reply` as JSON after its length, then `rgba`.
pub fn pack(reply: &Reply, rgba: &[u8]) -> Vec<u8> {
    let head = serde_json::to_vec(reply).unwrap_or_else(|_| b"{}".to_vec());
    let mut out = Vec::with_capacity(4 + head.len() + rgba.len());
    out.extend_from_slice(&(head.len() as u32).to_le_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(rgba);
    out
}

/// A JSON value as text, for hosts that hand results over as strings.
pub fn to_text(v: &Value) -> String {
    v.to_string()
}
