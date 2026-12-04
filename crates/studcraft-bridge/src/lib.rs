//! StudCraft's bridge to FigCraft's engine. One engine session and everything a canvas needs from
//! it: open a file, set the viewport, render the view (only the parts the interface doesn't hold),
//! pointer and key input through the engine's own tools, and what to draw on top (selection,
//! handles, hover, marquee, guides, size label). Any engine command runs through [`Bridge::run`].
//!
//! The interface never changes the design itself: every change is an engine command or the engine's
//! pointer tools. Both hosts wrap this one type: the Tauri Rust side (way A) and WebAssembly (way B).

mod pixels;

use std::sync::Arc;

use base64::Engine as _;
use figcraft_doc::{Document, NodeId};
use figcraft_engine::keymap::{Context, Mods, Platform};
use figcraft_engine::tools::{PointerEvent, PointerKind, selection_box, selection_frame};
use figcraft_engine::{Session, find_command};
use figcraft_render::{Options, Retained, View, Work};
use serde::Serialize;
use serde_json::{Value, json};
use web_time::Instant;

pub use pixels::{Held, exposed, origin_px};

/// A rendered frame for the interface. `areas` say where `rgba`'s pixels go in an image of
/// `width`Ã—`height` device pixels whose top-left is page point `origin`; with `shift`, first move
/// the held image by that many device pixels (a pan), then draw the areas.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Frame {
    pub origin: [f64; 2],
    /// Device pixels per page unit.
    pub scale: f64,
    pub width: u32,
    pub height: u32,
    /// Where the image's top-left sits relative to the viewport's, in device pixels (â‰¤ 0: views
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
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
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
    /// The selection's size in page units (the size label).
    pub size: Option<[f64; 2]>,
    pub hover: Option<[[f64; 2]; 4]>,
    pub marquee: Option<[f64; 4]>,
    /// Snapping guides `[x0, y0, x1, y1]`.
    pub guides: Vec<[f64; 4]>,
    /// The engine's cursor hint.
    pub cursor: Value,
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
    dpr: f64,
    dark: bool,
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new()
    }
}

impl Bridge {
    pub fn new() -> Self {
        Self { session: Session::new(), retained: Retained::default(), held: None, dpr: 1.0, dark: true }
    }

    /// The engine session (for hosts that also serve it to agents).
    pub fn session(&mut self) -> &mut Session {
        &mut self.session
    }

    /// Run any engine command; the interface's only way to change the design.
    pub fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
        let out = self.session.execute(id, params).map_err(|e| e.to_string());
        self.session.ui_requests.clear();
        out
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
        let out = self.run("file.open", params)?;
        let (vw, vh) = self.session.ds().map(|d| (d.view.vw, d.view.vh)).unwrap_or((1200.0, 800.0));
        self.resize(vw, vh, self.dpr);
        let _ = self.run("view.zoomFit", &json!({}));
        self.retained.clear();
        self.held = None;
        Ok(json!({ "result": out, "ms": t0.elapsed().as_secs_f64() * 1000.0, "background": self.background() }))
    }

    /// The page's background colour as `#rrggbb` (the renderer leaves it transparent).
    pub fn background(&self) -> String {
        let Ok(ds) = self.session.ds() else { return "#1e1e1e".into() };
        ds.doc.node(ds.page).and_then(page_color).unwrap_or_else(|| "#1e1e1e".into())
    }

    /// The viewport's size in logical pixels and the device pixel ratio.
    pub fn resize(&mut self, width: f64, height: f64, dpr: f64) {
        self.dpr = if dpr.is_finite() && dpr > 0.0 { dpr } else { 1.0 };
        if let Ok(ds) = self.session.ds_mut() {
            ds.view.vw = width.max(1.0);
            ds.view.vh = height.max(1.0);
        }
    }

    /// Sections drawn in dark tones (the interface is dark).
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
    }

    /// Pan by `dx`, `dy` logical pixels (the content follows the pointer).
    pub fn pan(&mut self, dx: f64, dy: f64) {
        if let Ok(ds) = self.session.ds_mut() {
            let z = ds.view.zoom.max(1e-9);
            ds.view.cx -= dx / z;
            ds.view.cy -= dy / z;
        }
    }

    /// Zoom by `factor`, keeping the page point under (`x`, `y`) (logical pixels) in place.
    pub fn zoom_at(&mut self, factor: f64, x: f64, y: f64) {
        if let Ok(ds) = self.session.ds_mut() {
            let z = ds.view.zoom * factor;
            ds.view.set_zoom_at(z, (x, y));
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
        self.session.ui_requests.clear();
        match out {
            Err(e) if e == figcraft_engine::EngineError::NoGesture.to_string() => Ok(()),
            other => other,
        }
    }

    /// A key on the canvas (`key` as the browser names it: "Delete", "ArrowLeft", "r"â€¦): the
    /// command FigCraft's keymap binds to it, when that is an engine command. Returns its id, or
    /// `None` for keys bound to nothing or to the interface.
    pub fn key(&mut self, key: &str, keys: Keys) -> Result<Option<String>, String> {
        let mods = Mods { shift: keys.shift, alt: keys.alt, cmd: keys.ctrl || keys.meta, ctrl: keys.ctrl };
        let name = browser_key(key);
        let Some(binding) = figcraft_engine::keymap::lookup(Platform::Other, Context::Canvas, &name, mods) else { return Ok(None) };
        if find_command(binding.id).is_none() {
            return Ok(None);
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
        let selection = if editing { None } else { selection_box(&ds.doc, &ds.selection).map(to_screen) };
        let size = selection_frame(&ds.doc, &ds.selection).map(|(_, w, h)| [w, h]);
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
        Overlay { selection, resizable, size, hover, marquee, guides, cursor: serde_json::to_value(tool.overlay.cursor).unwrap_or(Value::Null) }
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
