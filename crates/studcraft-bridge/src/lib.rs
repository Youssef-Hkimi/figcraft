//! StudCraft's bridge to FigCraft's engine. One engine session and everything a canvas needs from
//! it: open a file, set the viewport, render the view (only the parts the interface doesn't hold),
//! pointer and key input through the engine's own tools, and what to draw on top (selection,
//! handles, hover, marquee, guides, size label). Any engine command runs through [`Bridge::run`].
//!
//! The interface never changes the design itself: every change is an engine command or the engine's
//! pointer tools. Both hosts wrap this one type: the Tauri Rust side (way A) and WebAssembly (way B).

mod control;
mod file;
mod labels;
mod layers;
mod pixels;
mod size;
mod tick;

use std::collections::BTreeSet;
use std::sync::Arc;

use base64::Engine as _;
use figcraft_doc::{Document, NodeId};
use figcraft_engine::keymap::{Context, Mods, Platform};
use figcraft_engine::tools::{PointerEvent, PointerKind, selection_box, selection_frame};
use figcraft_engine::{Session, UiRequest, find_command};
use figcraft_render::{Options, Retained, View, Work};
use serde::Serialize;
use serde_json::{Value, json};
use web_time::Instant;

pub use file::FileState;
pub use labels::Label;
pub use layers::{Click, Drop, LayerRow, Rows};
pub use pixels::{Held, exposed, origin_px};
pub use tick::{Input, Reply, pack, to_text};

/// A rendered frame for the interface. `areas` say where `rgba`'s pixels go in an image of
/// `width`×`height` device pixels whose top-left is page point `origin`; with `shift`, first move
/// the held image by that many device pixels (a pan), then draw the areas.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Frame {
    pub origin: [f64; 2],
    /// Device pixels per page unit.
    pub scale: f64,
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

/// What the interface draws on top of the picture, in logical pixels from the viewport's top-left.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Overlay {
    /// The selection's box (4 corners, rotated with it) and whether it can be resized.
    pub selection: Option<[[f64; 2]; 4]>,
    pub resizable: bool,
    /// Corner handles to draw (FigCraft's rule): 4, 2 on a line, 0 when locked, in Dev Mode or
    /// when the box is smaller than its handles on screen.
    pub handles: u8,
    /// The size label's text, FigCraft's wording ("120 × 48", "Hug × 48", a line's length).
    pub size_text: Option<String>,
    /// The selection's size in page units (the size label).
    pub size: Option<[f64; 2]>,
    pub hover: Option<[[f64; 2]; 4]>,
    /// Outlines in the component purple instead of the green: the selection, the hovered layer
    /// (component sets and layers in a component or instance, FigCraft's `outline_colour`).
    pub selection_component: bool,
    pub hover_component: bool,
    pub marquee: Option<[f64; 4]>,
    /// Snapping guides `[x0, y0, x1, y1]`.
    pub guides: Vec<[f64; 4]>,
    /// The engine's cursor hint.
    pub cursor: Value,
    /// Name labels of top-level frames and sections.
    pub labels: Vec<Label>,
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
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

impl Bridge {
    pub fn new() -> Self {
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
        }
    }

    /// The engine session (for hosts that also serve it to agents).
    pub fn session(&mut self) -> &mut Session {
        &mut self.session
    }

    /// Run any engine command; the interface's only way to change the design.
    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        let out = self.session.execute(id, params).map_err(|e| e.to_string());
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
            self.session.ui_requests.clear();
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
        if let Ok(ds) = self.session.ds_mut() {
            let z = ds.view.zoom * factor;
            let anchor = ds.view.screen_to_page(x, y);
            ds.view.set_zoom_at(z, anchor);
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
        let ds = self.session.ds().ok()?;
        let doc: Arc<Document> = ds.doc.clone();
        let page = ds.page;
        let profile = doc.color_profile;
        let origin = ds.view.origin();
        let scale = ds.view.zoom * self.dpr;
        let width = (ds.view.vw * self.dpr).ceil().max(1.0) as u32;
        let height = (ds.view.vh * self.dpr).ceil().max(1.0) as u32;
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
    /// engine's pointer tools. `kind`: down, move, up, hover, double, leave.
    pub fn pointer(&mut self, kind: &str, x: f64, y: f64, keys: Keys) -> Result<(), String> {
        let kind = match kind {
            "down" => PointerKind::Down,
            "move" => PointerKind::Move,
            "up" => PointerKind::Up,
            "hover" => PointerKind::Hover,
            "double" => PointerKind::DoubleClick,
            "leave" => {
                self.session.pointer_left();
                return Ok(());
            }
            other => return Err(format!("unknown pointer kind `{other}`")),
        };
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

    /// A key on the canvas (`key` as the browser names it: "Delete", "ArrowLeft", "r"…): the
    /// command FigCraft's keymap binds to it, when that is an engine command. Returns its id, or
    /// `None` for keys bound to nothing or to the interface.
    pub fn key(&mut self, key: &str, keys: Keys) -> Result<Option<String>, String> {
        let mods = Mods { shift: keys.shift, alt: keys.alt, cmd: keys.ctrl || keys.meta, ctrl: keys.ctrl };
        let name = browser_key(key);
        let Some(binding) = figcraft_engine::keymap::lookup(Platform::Other, Context::Canvas, &name, mods) else { return Ok(None) };
        if find_command(binding.id).is_none() {
            return Ok(None);
        }
        // Open needs a file chosen first: the interface shows its dialog, as FigCraft's does.
        if binding.id == "file.open" {
            self.ui.push(UiRequest { kind: "dialog.open".into(), data: json!({}) });
            return Ok(Some(binding.id.to_string()));
        }
        self.run(binding.id, &json!({}))?;
        Ok(Some(binding.id.to_string()))
    }

    /// What to draw on top of the picture.
    pub fn overlay(&self) -> Overlay {
        let Ok(ds) = self.session.ds() else { return Overlay::default() };
        let v = &ds.view;
        let to_screen = |c: [figcraft_geom::Point; 4]| {
            c.map(|p| {
                let (x, y) = v.page_to_screen(p.x, p.y);
                [x, y]
            })
        };
        let tool = &self.session.tool;
        let editing = ds.text_edit.is_some() || ds.vector_edit.is_some();
        let page_box = if editing { None } else { selection_box(&ds.doc, &ds.selection) };
        let selection = page_box.map(to_screen);
        let size = selection_frame(&ds.doc, &ds.selection).map(|(_, w, h)| [w, h]);
        let is_line = matches!(ds.selection.as_slice(), [id] if ds.doc.node(*id).is_some_and(|n| matches!(n.kind, figcraft_doc::NodeKind::Line)));
        let size_text = size.map(|[w, h]| if is_line { size::fmt(w) } else { size::dimensions(&ds.doc, &ds.selection, w, h) });
        let hover = ds.hover.filter(|h| !ds.selection.contains(h)).and_then(|h| selection_box(&ds.doc, &[h])).map(to_screen);
        let marquee = tool.overlay.marquee.map(|[x0, y0, x1, y1]| {
            let (a, b) = v.page_to_screen(x0, y0);
            let (c, d) = v.page_to_screen(x1, y1);
            [a, b, c, d]
        });
        let guides = tool
            .overlay
            .guides
            .iter()
            .map(|g| {
                let (a, b) = v.page_to_screen(g.x0, g.y0);
                let (c, d) = v.page_to_screen(g.x1, g.y1);
                [a, b, c, d]
            })
            .collect();
        let resizable = selection.is_some() && !ds.selection.iter().any(|i| ds.doc.node(*i).is_some_and(|n| n.locked));
        let tiny = page_box.is_some_and(|b| figcraft_engine::tools::box_sides_px(&b, v.zoom).1 < figcraft_engine::tools::SMALL_BOX_PX);
        let handles = match () {
            _ if !resizable || tool.dev_mode => 0,
            _ if is_line => 2,
            _ if tiny => 0,
            _ => 4,
        };
        // The focus view labels no frame (its bar names the frame).
        let labels = if ds.focused().is_some() {
            Vec::new()
        } else {
            labels::labels(&ds.doc, ds.page, &ds.selection, ds.hover, [v.vw, v.vh], |x, y| {
                let (a, b) = v.page_to_screen(x, y);
                [a, b]
            })
        };
        let cursor = serde_json::to_value(tool.overlay.cursor).unwrap_or(Value::Null);
        let purple = |id: &NodeId| {
            use figcraft_engine::components::{owning_component, owning_instance};
            matches!(ds.doc.node(*id).map(|n| &n.kind), Some(figcraft_doc::NodeKind::ComponentSet { .. }))
                || owning_component(&ds.doc, *id).is_some()
                || owning_instance(&ds.doc, *id).is_some()
        };
        let selection_component = ds.selection.iter().any(purple);
        let hover_component = ds.hover.as_ref().is_some_and(purple);
        Overlay { selection, resizable, handles, size_text, size, hover, selection_component, hover_component, marquee, guides, cursor, labels }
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

/// The browser's key name in the keymap's spelling.
fn browser_key(key: &str) -> String {
    match key {
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "Escape" => "Esc".into(),
        " " => "Space".into(),
        k => k.to_string(),
    }
}
