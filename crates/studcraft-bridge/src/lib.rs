//! StudCraft's bridge to FigCraft's engine. One engine session and everything a canvas needs from
//! it: open a file, set the viewport, render the view (only the parts the interface doesn't hold),
//! pointer and key input through the engine's own tools, and what to draw on top (selection,
//! handles, hover, marquee, guides, size label). Any engine command runs through [`Bridge::run`].
//!
//! The interface never changes the design itself: every change is an engine command or the engine's
//! pointer tools. Both hosts wrap this one type: the Tauri Rust side (way A) and WebAssembly (way B).

mod actions;
mod clipboard;
mod context_menu;
mod control;
mod design;
mod file;
mod hiding;
mod keys;
mod labels;
mod layers;
mod library;
mod overlay;
mod pixels;
mod roblox;
mod size;
mod text_edit;
mod tick;
mod toolbar;
mod view_mode;

use std::collections::BTreeSet;
use std::sync::Arc;

use base64::Engine as _;
use figcraft_doc::{Document, NodeId};
use figcraft_engine::tools::{PointerEvent, PointerKind};
use figcraft_engine::{Session, UiRequest};
use figcraft_render::{Options, Retained, View, Work};
use serde::Serialize;
use serde_json::{Value, json};
use web_time::Instant;

pub use actions::{ActionRow, ActionSection};
pub use clipboard::{Clipboard, MemoryClipboard};
pub use context_menu::{ContextMenu, MenuEntry, SelectLayerRow};
pub use design::{
    Appearance, Design, Effects, Export, FieldEdit, Grids, Header, How, Layout, Modes, Page, Paints, Points, Position, Scale, SectionNode,
    SelectionColors, Shape, Stroke, Typography,
};
pub use file::FileState;
pub use labels::Label;
pub use layers::{Click, Drop, LayerRow, Rows};
pub use library::{Card, Font, StyleCard, Styles, VariableCard};
pub use overlay::{Dot, Line, Outline, Overlay, Readout};
pub use pixels::{Held, exposed, origin_px};
pub use roblox::{DeviceReport, Marks, Problem, Report, Screen, StudioExport, Tab, TabDot, Tabs, Zone};
pub use studcraft_core::Settings;
pub use text_edit::TextOverlay;
pub use tick::{Input, Reply, pack, to_text};
pub use toolbar::{EditTool, Tool, ToolGroup, Toolbar};

/// While zooming, frames are drawn at this share of the screen's resolution (a quarter of the
/// pixels to draw and send: a whole frame is several MB), until the zoom has rested [`DRAFT_MS`].
pub const DRAFT_SHARE: f64 = 0.5;
/// How long after the last zoom step the sharp frame is drawn, in milliseconds.
pub const DRAFT_MS: u64 = 150;

/// A rendered frame for the interface. `areas` say where `rgba`'s pixels go in an image of
/// `width`×`height` device pixels whose top-left is page point `origin`; with `shift`, first move
/// the held image by that many device pixels (a pan), then draw the areas.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Frame {
    pub origin: [f64; 2],
    /// Device pixels per page unit.
    pub scale: f64,
    /// Image pixels per logical pixel: the screen's pixel ratio, or less for a draft drawn while
    /// zooming ([`DRAFT_SHARE`]), which the interface stretches to the canvas's size.
    pub density: f64,
    pub width: u32,
    pub height: u32,
    /// Where the image's top-left sits relative to the viewport's, in device pixels (≤ 0: views
    /// are snapped outwards to whole pixels).
    pub offset: [f64; 2],
    /// The whole image (`areas` is one area covering it).
    pub whole: bool,
    /// Move the held image by `[dx, dy]` device pixels before drawing `areas`.
    pub shift: [i64; 2],
    pub areas: Vec<[u32; 4]>,
    /// Render time in milliseconds.
    pub ms: f64,
    /// The areas' pixels, straight-alpha sRGB RGBA, area after area, row by row.
    #[serde(skip)]
    pub rgba: Vec<u8>,
}

/// Modifier keys held during an event.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize, Serialize)]
pub struct Keys {
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub meta: bool,
}

/// A frame name label as drawn: its layer and its four corners (logical pixels).
#[derive(Clone, Debug, serde::Deserialize)]
pub struct LabelBox {
    pub id: String,
    pub q: [[f64; 2]; 4],
}

/// One row of the layers list.
#[derive(Clone, Debug, Serialize)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub kind: &'static str,
    pub depth: usize,
    pub selected: bool,
    pub visible: bool,
    pub locked: bool,
}

pub struct Bridge {
    session: Session,
    retained: Retained,
    held: Option<(Held, usize)>,
    /// The viewport in logical pixels, kept here so a file opened later fits the real canvas.
    size: (f64, f64),
    dpr: f64,
    dark: bool,
    /// The engine's requests to the interface (a Save as dialog, unsaved changes), kept until the
    /// next tick hands them over. FigCraft's app answers them with its dialogs; so does ours.
    ui: Vec<UiRequest>,
    /// The documents the canvas has shown (by uid), so a document opened anywhere (a recent file,
    /// an agent) takes the canvas's size and fits once, and a switch back keeps its view.
    seen: BTreeSet<u64>,
    shown: Option<u64>,
    /// The layers panel's own state per document (open rows, range anchor), as FigCraft's panel.
    layers: layers::Panels,
    /// The selection outlines last sent, kept while nothing they depend on changes.
    outlines: Option<overlay::OutlineCache>,
    /// Where the pointer last was on the canvas (logical pixels) with the keys held, and whether
    /// its button is down: a modifier key pressed or let go counts there at once, and a drag held
    /// at the edge pans.
    last_pointer: Option<(f64, f64, Keys)>,
    pressed: bool,
    /// When the edge pan last moved the view (it goes on while the pointer stays in the zone).
    autopan_at: Option<Instant>,
    /// Until when frames are drafts (a zoom is going on), see [`DRAFT_SHARE`].
    draft_until: Option<Instant>,
    /// The toolbar's own state (each group's last tool, Draw mode).
    toolbar: toolbar::State,
    /// The first of two number keys typed for an exact opacity, and when.
    opacity_digit: Option<(u32, Instant)>,
    /// A design panel field being scrubbed (where it began, how far it moved).
    scrub: Option<design::Scrub>,
    /// The system clipboard (the app's; one in memory until it gives it).
    clipboard: Box<dyn Clipboard>,
    /// What Copy last put on the system clipboard, and the engine copy it stood for: a paste
    /// takes our copied layers only while the clipboard still holds it (FigCraft's `last_copy`).
    last_copy: Option<String>,
    last_copy_generation: u64,
    /// The formatting of the characters (or whole text layers) last copied: a paste of the same
    /// characters into a text keeps it (FigCraft's `text_copy`).
    text_copy: Option<figcraft_engine::textedit::RichText>,
    /// The document with the IME's composition in it, while one is typed (`text_edit`).
    composed: Option<text_edit::Composed>,
    /// The settings a test set (`None`: the app's `studcraft.toml`; see `hiding.rs`).
    settings: Option<studcraft_core::Settings>,
    /// Roblox mode's device tabs and their checks (`roblox/`).
    roblox: roblox::State,
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

/// StudCraft's files are its own (`studcraft_core::format`): saved as `.studcraft` with its header;
/// `.figcraft` files from before still open. Done once per process (the engine keeps the first).
pub fn register_file_format() {
    use studcraft_core::format;
    figcraft_format::app_format::register(figcraft_format::app_format::AppFormat {
        extension: format::EXTENSION,
        header_member: format::HEADER_MEMBER,
        header: format::header(),
    });
}

impl Bridge {
    pub fn new() -> Self {
        register_file_format();
        let mut session = Session::new();
        // The interface is dark: new files get FigCraft's dark page, as in its dark theme.
        session.set_ui_dark(true);
        Self {
            session,
            retained: Retained::default(),
            held: None,
            size: (1200.0, 800.0),
            dpr: 1.0,
            dark: true,
            ui: Vec::new(),
            seen: BTreeSet::new(),
            shown: None,
            layers: layers::Panels::default(),
            outlines: None,
            last_pointer: None,
            pressed: false,
            autopan_at: None,
            draft_until: None,
            toolbar: toolbar::State::default(),
            opacity_digit: None,
            scrub: None,
            clipboard: Box::new(MemoryClipboard::default()),
            last_copy: None,
            last_copy_generation: 0,
            text_copy: None,
            composed: None,
            settings: None,
            roblox: roblox::State::default(),
        }
    }

    /// The engine session (for hosts that also serve it to agents).
    pub fn session(&mut self) -> &mut Session {
        &mut self.session
    }

    /// Run any engine command; the interface's only way to change the design.
    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        // The engine's messages in StudCraft's words (`studcraft_core::brand`).
        let out = self.session.execute(id, params).map_err(|e| studcraft_core::brand::text(&e.to_string()));
        self.keep_ui_requests();
        self.follow_document();
        out
    }

    /// Move the engine's UI requests to the interface's queue. The layers panel's own ones are
    /// answered here, where its state lives.
    fn keep_ui_requests(&mut self) {
        for r in std::mem::take(&mut self.session.ui_requests) {
            match r.kind.as_str() {
                "layers.collapseAll" => self.collapse_layers(),
                "layers.rename" => {
                    self.open_rows_above(&r.data);
                    self.ui.push(r);
                }
                _ => self.ui.push(r),
            }
        }
    }

    /// Remove the first waiting request of `kind` (the host answers it itself); whether there was one.
    pub fn take_ui_request(&mut self, kind: &str) -> bool {
        self.keep_ui_requests();
        match self.ui.iter().position(|r| r.kind == kind) {
            Some(i) => {
                self.ui.remove(i);
                true
            }
            None => false,
        }
    }

    /// Tell the person something short (the interface shows it as a note).
    pub fn note(&mut self, text: &str) {
        self.ui.push(UiRequest { kind: "note".into(), data: json!({ "text": text }) });
    }

    /// The engine's requests since the last call (oldest first).
    pub fn take_ui_requests(&mut self) -> Vec<UiRequest> {
        self.keep_ui_requests();
        std::mem::take(&mut self.ui)
    }

    /// A document the canvas hasn't shown yet (opened, made new, or by an agent) takes the
    /// canvas's size and, when it has something to show, fits it; one shown before keeps its view.
    fn follow_document(&mut self) {
        let Ok(uid) = self.session.ds().map(|d| d.uid) else {
            self.shown = None;
            return;
        };
        if self.shown == Some(uid) {
            return;
        }
        self.shown = Some(uid);
        self.forget_closed_layers();
        let (vw, vh) = self.size;
        self.resize(vw, vh, self.dpr);
        if self.seen.insert(uid) {
            let _ = self.session.execute("view.zoomFit", &json!({}));
            // The fit's own requests are dropped; StudCraft's (an agent's first GUI in this new file
            // asking about icons) stay for the interface.
            self.session.ui_requests.retain(|r| r.kind.starts_with("studcraft."));
        }
        self.retained.clear();
        self.held = None;
    }

    /// Open a file from disk (way A).
    pub fn open_path(&mut self, path: &str) -> Result<Value, String> {
        self.open_with(&json!({ "path": path }))
    }

    /// Open a file from its bytes; `name` tells the format (way B, which has no file system).
    pub fn open_bytes(&mut self, name: &str, bytes: &[u8]) -> Result<Value, String> {
        let data = base64::engine::general_purpose::STANDARD.encode(bytes);
        self.open_with(&json!({ "name": name, "data": data }))
    }

    fn open_with(&mut self, params: &Value) -> Result<Value, String> {
        let t0 = Instant::now();
        // A new document takes the canvas's size and fits its content (`follow_document`).
        let out = self.run("file.open", params)?;
        Ok(json!({ "result": out, "ms": t0.elapsed().as_secs_f64() * 1000.0, "background": self.background(), "accent": self.accent() }))
    }

    /// The page's background colour as `#rrggbb` (the renderer leaves it transparent).
    pub fn background(&self) -> String {
        let Ok(ds) = self.session.ds() else { return "#1e1e1e".into() };
        ds.doc.node(ds.page).and_then(page_color).unwrap_or_else(|| "#1e1e1e".into())
    }

    /// The green for overlays on this page, as FigCraft's canvas picks it (`ui-egui` theme.rs,
    /// `set_canvas_page`): whichever of its two greens contrasts more with the page.
    pub fn accent(&self) -> &'static str {
        let (bright, dark) = (figcraft_color::Color::new(0.008, 0.855, 0.588, 1.0), figcraft_color::Color::new(0.0, 0.529, 0.373, 1.0));
        let page = self.session.ds().ok().and_then(|ds| match &ds.doc.node(ds.page)?.kind {
            figcraft_doc::NodeKind::Page { background, .. } => Some(*background),
            _ => None,
        });
        match page {
            Some(p) if bright.contrast(p) > dark.contrast(p) => "#02da96",
            _ => "#00875f",
        }
    }

    /// The viewport's size in logical pixels and the device pixel ratio.
    pub fn resize(&mut self, width: f64, height: f64, dpr: f64) {
        self.dpr = if dpr.is_finite() && dpr > 0.0 { dpr } else { 1.0 };
        self.size = (if width.is_finite() { width.max(1.0) } else { 1.0 }, if height.is_finite() { height.max(1.0) } else { 1.0 });
        if let Ok(ds) = self.session.ds_mut() {
            ds.view.vw = self.size.0;
            ds.view.vh = self.size.1;
        }
    }

    /// Sections drawn in dark tones (the interface is dark).
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
    }

    /// Pan by `dx`, `dy` logical pixels (the content follows the pointer).
    pub fn pan(&mut self, dx: f64, dy: f64) {
        if let Ok(ds) = self.session.ds_mut() {
            ds.view.scroll(dx, dy, false);
        }
    }

    /// Zoom by `factor`, keeping the page point under (`x`, `y`) (logical pixels) in place.
    pub fn zoom_at(&mut self, factor: f64, x: f64, y: f64) {
        self.draft_until = Some(Instant::now() + std::time::Duration::from_millis(DRAFT_MS));
        if let Ok(ds) = self.session.ds_mut() {
            let z = ds.view.zoom * factor;
            let anchor = ds.view.screen_to_page(x, y);
            ds.view.set_zoom_at(z, anchor);
        }
    }

    /// A zoom is going on: frames are drafts, and the interface should tick again until the sharp
    /// frame is drawn.
    pub fn drafting(&self) -> bool {
        self.draft_until.is_some()
    }

    /// Image pixels per logical pixel for the next frame: a draft's while a zoom goes on.
    fn density(&mut self) -> f64 {
        match self.draft_until {
            Some(until) if Instant::now() < until => (self.dpr * DRAFT_SHARE).max(0.5),
            _ => {
                self.draft_until = None;
                self.dpr
            }
        }
    }

    /// Zoom in percent.
    pub fn zoom(&self) -> f64 {
        self.session.ds().map(|d| d.view.zoom).unwrap_or(1.0)
    }

    /// Render the view. Only what changed since the last frame comes back: nothing at all (`None`)
    /// when the picture is the same.
    pub fn render(&mut self) -> Option<Frame> {
        let t0 = Instant::now();
        // While the IME composes, the picture shows the composition at the caret (FigCraft's
        // `canvas_document`).
        let composed = self.composed().map(|c| c.doc.clone());
        let density = self.density();
        let ds = self.session.ds().ok()?;
        let doc: Arc<Document> = composed.unwrap_or_else(|| ds.doc.clone());
        let page = ds.page;
        let profile = doc.color_profile;
        let origin = ds.view.origin();
        let scale = ds.view.zoom * density;
        let width = (ds.view.vw * density).ceil().max(1.0) as u32;
        let height = (ds.view.vh * density).ceil().max(1.0) as u32;
        let opts =
            Options { outline_mode: ds.view.outlines, lod: true, magnified_image_pixels: true, dark_sections: self.dark, ..Default::default() };
        let view = View { origin, scale, width, height };
        let (snapped, work) = {
            let (v, _, w) = self.retained.render(&doc, page, &view, &opts)?;
            (v, w)
        };
        let doc_key = Arc::as_ptr(&doc) as usize;
        let now = Held { px: origin_px(&snapped), view: snapped.clone() };
        let same_frame = |h: &Held| h.view.scale == snapped.scale && h.view.width == snapped.width && h.view.height == snapped.height;
        let prev = self.held.clone().filter(|(h, _)| same_frame(h));
        let (whole, shift, areas) = match (&work, prev, self.retained.patched()) {
            (Work::Reused, Some((h, _)), _) if h.px == now.px => return None,
            (_, Some((h, _)), Some(patched)) if h.px == now.px => (false, [0, 0], patched.to_vec()),
            (Work::Partial { .. }, Some((h, key)), None) if key == doc_key => match exposed(h.px, now.px, snapped.width, snapped.height) {
                Some(strips) => (false, [h.px.0 - now.px.0, h.px.1 - now.px.1], strips),
                None => (true, [0, 0], vec![[0, 0, snapped.width, snapped.height]]),
            },
            _ => (true, [0, 0], vec![[0, 0, snapped.width, snapped.height]]),
        };
        let pix = self.retained.image()?;
        let (areas, rgba) = pixels::extract(pix, &areas, profile);
        self.held = Some((now, doc_key));
        Some(Frame {
            origin: [snapped.origin.0, snapped.origin.1],
            scale: snapped.scale,
            density,
            width: snapped.width,
            height: snapped.height,
            offset: [(snapped.origin.0 - origin.0) * scale, (snapped.origin.1 - origin.1) * scale],
            whole,
            shift,
            areas,
            ms: t0.elapsed().as_secs_f64() * 1000.0,
            rgba,
        })
    }

    /// Forget the held image: the next render is whole (the interface lost its canvas).
    pub fn reset_image(&mut self) {
        self.held = None;
    }

    /// A pointer event at (`x`, `y`) logical pixels from the viewport's top-left, handed to the
    /// engine's pointer tools. `kind`: down, move, up, hover, double, triple, leave.
    pub fn pointer(&mut self, kind: &str, x: f64, y: f64, keys: Keys) -> Result<(), String> {
        let kind = match kind {
            "down" => PointerKind::Down,
            "move" => PointerKind::Move,
            "up" => PointerKind::Up,
            "hover" => PointerKind::Hover,
            "double" => PointerKind::DoubleClick,
            // A third quick click means what a double does (edit, enter, open), except while text
            // or a vector is edited, where a triple has its own meaning (FigCraft's `input.rs`).
            "triple" => {
                // Typing: the line under the pointer is selected.
                if self.editing_text() {
                    return self.triple_click_line(x, y);
                }
                if self.session.ds().is_ok_and(|d| d.vector_edit.is_some()) {
                    return Ok(());
                }
                PointerKind::DoubleClick
            }
            "leave" => {
                self.last_pointer = None;
                self.session.pointer_left();
                return Ok(());
            }
            other => return Err(format!("unknown pointer kind `{other}`")),
        };
        match kind {
            PointerKind::Down => self.pressed = true,
            PointerKind::Up | PointerKind::DoubleClick => self.pressed = false,
            _ => {}
        }
        self.last_pointer = Some((x, y, keys));
        self.send_pointer(kind, x, y, keys)
    }

    fn send_pointer(&mut self, kind: PointerKind, x: f64, y: f64, keys: Keys) -> Result<(), String> {
        let (px, py, zoom) = {
            let ds = self.session.ds().map_err(|e| e.to_string())?;
            let (px, py) = ds.view.screen_to_page(x, y);
            (px, py, ds.view.zoom)
        };
        let ev = PointerEvent {
            kind,
            x: px,
            y: py,
            sx: x,
            sy: y,
            shift: keys.shift,
            alt: keys.alt,
            cmd: keys.ctrl || keys.meta,
            ctrl: keys.ctrl,
            zoom,
            pressure: None,
        };
        let out = self.session.pointer(&ev).map_err(|e| e.to_string());
        self.keep_ui_requests();
        match out {
            Err(e) if e == figcraft_engine::EngineError::NoGesture.to_string() => Ok(()),
            other => other,
        }
    }

    /// The modifier keys changed with the pointer still: the tools see the new keys where it is
    /// at once (Shift keeps a drag on one axis, Alt measures), as FigCraft's canvas passes the keys
    /// held with every frame's pointer.
    pub fn modifiers(&mut self, keys: Keys) -> Result<(), String> {
        let Some((x, y, _)) = self.last_pointer else { return Ok(()) };
        self.last_pointer = Some((x, y, keys));
        let kind = if self.pressed { PointerKind::Move } else { PointerKind::Hover };
        self.send_pointer(kind, x, y, keys)
    }

    /// The frame name labels as the interface drew them (each label's corners, logical pixels):
    /// a press or hover on one is on its frame, as on FigCraft's canvas.
    pub fn set_labels(&mut self, boxes: &[LabelBox]) {
        let Ok(ds) = self.session.ds() else { return };
        let v = &ds.view;
        let page = |[x, y]: [f64; 2]| {
            let (a, b) = v.screen_to_page(x, y);
            figcraft_geom::Point::new(a, b)
        };
        let labels = boxes.iter().filter_map(|b| b.id.parse::<NodeId>().ok().map(|id| (id, b.q.map(page)))).collect();
        self.session.tool.labels = labels;
    }

    /// A drag held near the canvas's edge, or past it, pans toward it (FigCraft's `autopan.rs`,
    /// the rule in [`figcraft_engine::ViewState::autopan_velocity`]), and the dragged layer or box
    /// follows the page point now under the pointer. Once a tick; true while the pointer is in the
    /// zone, so the interface ticks again next frame and the pan goes on with the pointer still.
    /// A tool's error goes to `errors`.
    pub fn autopan(&mut self, errors: &mut Vec<String>) -> bool {
        /// The longest step the pan counts, so a stall doesn't jump the view.
        const MAX_DT: f64 = 0.1;
        let Some((x, y, keys)) = self.last_pointer.filter(|_| self.pressed) else {
            self.autopan_at = None;
            return false;
        };
        let wanted = self.session.ds().is_ok_and(|ds| ds.text_edit.is_none() && ds.vector_edit.is_none() && self.session.tool.autopans(ds.view.zoom));
        let Ok(ds) = self.session.ds_mut() else { return false };
        let (vx, vy) = figcraft_engine::ViewState::autopan_velocity(x, y, ds.view.vw, ds.view.vh);
        if !wanted || (vx == 0.0 && vy == 0.0) {
            self.autopan_at = None;
            return false;
        }
        let now = Instant::now();
        let dt = self.autopan_at.map_or(1.0 / 60.0, |t| now.duration_since(t).as_secs_f64()).clamp(0.0, MAX_DT);
        self.autopan_at = Some(now);
        if ds.view.autopan(x, y, dt) {
            ds.revision += 1;
            if let Err(e) = self.send_pointer(PointerKind::Move, x, y, keys) {
                errors.push(e);
            }
        }
        true
    }

    /// The current page's layers, depth-first, down to `max_depth` levels (0: top level only).
    pub fn layers(&self, max_depth: usize) -> Vec<Layer> {
        let Ok(ds) = self.session.ds() else { return vec![] };
        let mut out = Vec::new();
        if let Some(page) = ds.doc.node(ds.page) {
            for id in page.children.iter().rev() {
                walk(&ds.doc, *id, 0, max_depth, &ds.selection, &mut out);
            }
        }
        out
    }

    /// Page point (`x`, `y`) in logical pixels from the viewport's top-left.
    pub fn to_screen(&self, x: f64, y: f64) -> [f64; 2] {
        self.session.ds().map(|d| d.view.page_to_screen(x, y)).map(|(a, b)| [a, b]).unwrap_or([x, y])
    }

    /// The selected layers' ids.
    pub fn selection(&self) -> Vec<String> {
        self.session.selection().iter().map(|i| i.to_string()).collect()
    }
}

fn walk(doc: &Document, id: NodeId, depth: usize, max: usize, sel: &[NodeId], out: &mut Vec<Layer>) {
    let Some(n) = doc.node(id) else { return };
    out.push(Layer {
        id: id.to_string(),
        name: n.name.clone(),
        kind: n.kind.type_name(),
        depth,
        selected: sel.contains(&id),
        visible: n.visible,
        locked: n.locked,
    });
    if depth < max {
        for c in n.children.iter().rev() {
            walk(doc, *c, depth + 1, max, sel, out);
        }
    }
}

fn page_color(page: &figcraft_doc::Node) -> Option<String> {
    match &page.kind {
        figcraft_doc::NodeKind::Page { background, .. } => Some(background.to_hex()),
        _ => None,
    }
}
