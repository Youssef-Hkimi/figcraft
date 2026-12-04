//! The system clipboard as FigCraft's app uses it, ported from `crates/ui-egui/src/menus/clipboard.rs`
//! (`paste`, `paste_replace`, `paste_text`, `clipboard_pixels`, `text_layers_text`,
//! `figcraft_svg_export`) and `menus.rs` (`invoke`'s Copy, Cut, Copy as and Copy link): Copy keeps
//! the layers in the engine and puts their text (text layers) or SVG on the system clipboard for
//! other apps; Paste takes what another app copied (design layers, an image, SVG, text) when it is
//! newer than our own copy, else our copied layers. The app hands the bridge the system clipboard
//! ([`Bridge::set_clipboard`]); until then, and in tests, it is one kept in memory.

use std::sync::{Arc, Mutex};

use base64::Engine as _;
use figcraft_doc::{Document, ExportFormat, NodeId};
use figcraft_engine::cmd::create::{PLACED_IMAGE_MAX_SIDE, accepts_image_fill};
use figcraft_engine::codegen::{CodeLang, code_for};
use serde_json::{Value, json};

use crate::Bridge;

/// What StudCraft puts on the system clipboard for copied layers with no text or SVG to offer
/// (FigCraft's marker, in StudCraft's name).
const MARKER: &str = "studcraft://clipboard/";

/// Pasted pictures bigger than this many pixels are refused (FigCraft's `MAX_PASTED_IMAGE_PIXELS`).
const MAX_PASTED_IMAGE_PIXELS: u64 = 100_000_000;

/// The Copy as items the interface side does (FigCraft's `UI_COMMANDS` that StudCraft has).
pub(crate) const COPY_AS: &[&str] = &["edit.copyAsText", "edit.copyAsCss", "edit.copyAsSvg", "edit.copyAsPng", "edit.copyLink"];

/// The system clipboard (FigCraft's `Services` clipboard calls).
pub trait Clipboard: Send {
    fn set_text(&mut self, text: &str);
    /// The clipboard's text: `Ok(None)` when it holds none, `Err` when it couldn't be read.
    fn text(&mut self) -> Result<Option<String>, String>;
    /// HTML another app put there (design apps carry their layers in it).
    fn html(&mut self) -> Option<String>;
    fn set_image(&mut self, width: u32, height: u32, rgba: &[u8]);
    /// The clipboard's picture as RGBA pixels.
    fn image(&mut self) -> Option<(u32, u32, Vec<u8>)>;
}

/// A clipboard kept in memory (until the app gives the system's, and in tests).
#[derive(Clone, Debug, Default)]
pub struct MemoryClipboard {
    pub text: Option<String>,
    pub html: Option<String>,
    pub image: Option<(u32, u32, Vec<u8>)>,
}

impl Clipboard for MemoryClipboard {
    fn set_text(&mut self, text: &str) {
        (self.text, self.html, self.image) = (Some(text.to_owned()), None, None);
    }
    fn text(&mut self) -> Result<Option<String>, String> {
        Ok(self.text.clone())
    }
    fn html(&mut self) -> Option<String> {
        self.html.clone()
    }
    fn set_image(&mut self, width: u32, height: u32, rgba: &[u8]) {
        (self.text, self.html, self.image) = (None, None, Some((width, height, rgba.to_vec())));
    }
    fn image(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.image.clone()
    }
}

/// A shared memory clipboard: a test keeps one handle and reads what the bridge put there.
impl Clipboard for Arc<Mutex<MemoryClipboard>> {
    fn set_text(&mut self, text: &str) {
        if let Ok(mut c) = self.lock() {
            c.set_text(text);
        }
    }
    fn text(&mut self) -> Result<Option<String>, String> {
        self.lock().map_err(|e| e.to_string())?.text()
    }
    fn html(&mut self) -> Option<String> {
        self.lock().ok()?.html()
    }
    fn set_image(&mut self, width: u32, height: u32, rgba: &[u8]) {
        if let Ok(mut c) = self.lock() {
            c.set_image(width, height, rgba);
        }
    }
    fn image(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.lock().ok()?.image()
    }
}

/// The text of a selection made only of text layers, one layer per line (None for any other
/// selection, or when there is no text).
fn text_layers_text(doc: &Document, ids: &[NodeId]) -> Option<String> {
    let texts: Option<Vec<&str>> = ids.iter().map(|i| doc.node(*i).and_then(|n| n.kind.text()).map(|t| t.characters.as_str())).collect();
    texts.map(|t| t.join("\n")).filter(|t| !t.is_empty())
}

/// The layers as SVG text for other apps (None when the export fails).
fn svg_text(doc: &Document, ids: &[NodeId]) -> Option<String> {
    let bytes = figcraft_engine::cmd::file::export_bytes(doc, ids, ExportFormat::Svg, 1.0).ok()?;
    String::from_utf8(bytes).ok()
}

/// Our own marker for copied layers (FigCraft's too, for a clipboard it filled).
fn is_marker(text: &str) -> bool {
    text.starts_with(MARKER) || text.starts_with("figcraft://clipboard/")
}

/// An encoded picture and its size in pixels, when it decodes and isn't absurdly big.
fn with_pixel_size(png: Vec<u8>) -> Option<(Vec<u8>, (u32, u32))> {
    use image::ImageDecoder as _;
    let decoder = image::ImageReader::new(std::io::Cursor::new(&png)).with_guessed_format().ok()?.into_decoder().ok()?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_PASTED_IMAGE_PIXELS {
        return None;
    }
    image::DynamicImage::from_decoder(decoder).ok()?;
    Some((png, (w, h)))
}

/// RGBA pixels as PNG.
fn encode_png(w: u32, h: u32, rgba: Vec<u8>) -> Option<Vec<u8>> {
    let img = image::RgbaImage::from_raw(w, h, rgba)?;
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

impl Bridge {
    /// Use `clipboard` as the system clipboard (the app's; tests keep one in memory).
    pub fn set_clipboard(&mut self, clipboard: Box<dyn Clipboard>) {
        self.clipboard = clipboard;
    }

    /// Whether `text` is what we mirrored to the system clipboard for the engine's current copy.
    fn our_copy(&self, text: &str) -> bool {
        self.last_copy.as_deref() == Some(text) && self.last_copy_generation == self.session.clipboard.layers_generation
    }

    /// Copy or Cut (`id`): the engine keeps the layers; the system clipboard gets text layers'
    /// text, else the layers as SVG, else a marker, taken before a cut removes them. Points or
    /// segments picked in vector edit mode copy just those, as SVG.
    pub(crate) fn copy(&mut self, id: &str) -> Result<(), String> {
        let ids = self.session.selection();
        let partial = self
            .session
            .ds()
            .ok()
            .and_then(|d| d.vector_edit.as_ref())
            .is_some_and(|ve| ve.parts().iter().any(|p| !p.vertices.is_empty() || !p.segments.is_empty()));
        let mirror = if partial { None } else { self.session.doc().ok().and_then(|d| text_layers_text(d, &ids).or_else(|| svg_text(d, &ids))) };
        // Whole text layers' formatting, for a paste of their text into a text being typed in.
        let rich = if partial { None } else { self.session.doc().ok().and_then(|d| figcraft_engine::textedit::layers_rich_text(d, &ids)) };
        let ran = self.run(id, &json!({}));
        // STUDCRAFT: a copy that copied nothing (it failed, or nothing was selected) leaves the
        // system clipboard as it was; FigCraft's put its marker there.
        if ran.is_ok() && (partial || !ids.is_empty()) {
            let mirror = if partial { figcraft_engine::cmd::edit::clipboard_svg(&self.session) } else { mirror };
            let text = mirror.unwrap_or_else(|| format!("{MARKER}{}", ids.len()));
            self.clipboard.set_text(&text);
            self.last_copy = Some(text);
            self.last_copy_generation = self.session.clipboard.layers_generation;
            self.text_copy = rich;
        }
        ran.map(|_| ())
    }

    /// Paste: design layers another app put on the clipboard, else (when the clipboard holds
    /// something newer than our own copy) a picture or text from another app, else our copied
    /// layers. `at`: the page point to paste at (Paste here); `None` pastes in the middle of the
    /// view, and a picture onto one selected layer that takes fills becomes its fill.
    pub(crate) fn paste(&mut self, at: Option<(f64, f64)>) -> Result<(), String> {
        if let Some(html) = self.clipboard.html().filter(|h| figcraft_engine::cmd::edit::design_clipboard_buffer(h).is_some()) {
            return self.paste_design(html, at);
        }
        let sys_text = self.clipboard.text().ok().flatten().filter(|t| !t.is_empty());
        let ours = sys_text.as_deref().is_some_and(|t| self.our_copy(t));
        let (cx, cy) = at.or_else(|| self.session.ds().ok().map(|d| (d.view.cx, d.view.cy))).unwrap_or((0.0, 0.0));
        if !ours {
            if let Some((bytes, (w, h))) = self.clipboard_pixels() {
                return self.paste_image(bytes, (w, h), (cx, cy), at.is_some());
            }
            // Any other text is newer (another app's text, SVG): it wins over our copied layers.
            if let Some(text) = sys_text.filter(|t| !is_marker(t)) {
                return self.paste_text(&text, (cx, cy), at.is_none());
            }
        }
        self.run("edit.paste", &at.map_or(json!({}), |(x, y)| json!({"x": x, "y": y}))).map(|_| ())
    }

    /// Design layers from another design app's HTML: what was left out is said.
    fn paste_design(&mut self, html: String, at: Option<(f64, f64)>) -> Result<(), String> {
        let mut params = json!({"html": html});
        if let Some((x, y)) = at {
            (params["x"], params["y"]) = (json!(x), json!(y));
        }
        let r = self.run("edit.pasteDesignLayers", &params)?;
        // The pasted layers are now our copy: text another app puts on the clipboard later is newer.
        self.last_copy = Some(self.clipboard.text().ok().flatten().unwrap_or_default());
        self.last_copy_generation = self.session.clipboard.layers_generation;
        let missing: Vec<&str> = r["missingImages"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let left_out = r["warnings"].as_array().map_or(0, Vec::len);
        if !missing.is_empty() {
            self.note(&format!("Pasted design layers; the clipboard didn't carry the images of: {}", missing.join(", ")));
        } else if left_out == 1 {
            self.note("Pasted design layers; 1 kind of content was left out");
        } else if left_out > 1 {
            self.note(&format!("Pasted design layers; {left_out} kinds of content were left out"));
        }
        Ok(())
    }

    /// The clipboard's picture, encoded, with its size in pixels.
    fn clipboard_pixels(&mut self) -> Option<(Vec<u8>, (u32, u32))> {
        let (w, h, rgba) = self.clipboard.image()?;
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_PASTED_IMAGE_PIXELS || rgba.len() as u64 != u64::from(w) * u64::from(h) * 4 {
            return None;
        }
        with_pixel_size(encode_png(w, h, rgba)?)
    }

    /// A picture from another app: onto one selected layer that takes fills (a plain paste), else a
    /// new image layer centred in the view (Paste here: its top-left at the point).
    fn paste_image(&mut self, bytes: Vec<u8>, (w, h): (u32, u32), (cx, cy): (f64, f64), here: bool) -> Result<(), String> {
        let density = figcraft_format::pixel_density(&bytes);
        let (w, h) = figcraft_format::placed_size(w, h, density, PLACED_IMAGE_MAX_SIDE);
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        let sel = self.session.selection();
        if let [target] = sel[..]
            && !here
            && self.session.doc().ok().and_then(|d| d.node(target)).is_some_and(|n| accepts_image_fill(&n.kind))
        {
            return self.run("image.place", &json!({"data": b64, "target": target})).map(|_| ());
        }
        let (x, y) = if here { (cx, cy) } else { ((cx - w / 2.0).round(), (cy - h / 2.0).round()) };
        self.run("file.import", &json!({"data": b64, "name": "Pasted image.png", "x": x, "y": y})).map(|_| ())
    }

    /// Text from another app at `(cx, cy)` (`center`: centred there): a comment's link opens its
    /// thread, a prototype's link presents it, spreadsheet cells on a board make a table, a web
    /// address on a board makes a link card, SVG imports, anything else becomes a text layer.
    fn paste_text(&mut self, text: &str, (cx, cy): (f64, f64), center: bool) -> Result<(), String> {
        let board = self.session.doc().is_ok_and(figcraft_engine::board::is_board);
        let link = text.trim();
        let at = |mut params: Value| {
            if !center {
                (params["x"], params["y"]) = (json!(cx), json!(cy));
            }
            params
        };
        if link.starts_with("figcraft://comment/") {
            self.run("comment.open", &json!({"link": link}))?;
        } else if link.starts_with(figcraft_engine::cmd::proto::PRESENT_LINK) {
            self.run("proto.present", &json!({"link": link}))?;
        } else if let Some((cells, more)) = board.then(|| figcraft_engine::board_table::spreadsheet_cells(text)).flatten() {
            self.run("board.table", &at(json!({"cells": cells})))?;
            if more {
                let (rows, columns) = (figcraft_engine::board_table::MAX_ROWS, figcraft_engine::board_table::MAX_COLUMNS);
                self.note(&format!("A table takes at most {rows} rows and {columns} columns: the rest wasn't pasted"));
            }
        } else if let Some(url) = board.then(|| figcraft_engine::board::web_address(text)).flatten() {
            // A card at once, its preview when the page answers.
            let card = self.run("board.link", &at(json!({"url": url})))?;
            if let Err(e) = self.session.start_background("board.linkPreview", json!({"id": card["id"]})) {
                self.note(&e.to_string());
            }
        } else if figcraft_engine::looks_like_svg(text) {
            let b64 = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
            self.run("file.import", &json!({"data": b64, "name": "Pasted SVG.svg", "x": cx, "y": cy, "center": center}))?;
        } else {
            self.run("text.create", &json!({"text": text, "x": cx, "y": cy}))?;
        }
        Ok(())
    }

    /// Paste to replace: SVG another app put on the clipboard replaces the selection; otherwise our
    /// copied layers do. A clipboard that can't be read replaces nothing (our copy may be older
    /// than what was meant).
    pub(crate) fn paste_replace(&mut self) -> Result<(), String> {
        let ids = self.session.selection();
        let text = match self.clipboard.text() {
            Ok(t) => t.unwrap_or_default(),
            Err(_) => {
                self.note("Couldn't read the clipboard, so nothing was replaced.");
                return Ok(());
            }
        };
        let mut params = json!({"ids": ids});
        if !self.our_copy(&text) && figcraft_engine::looks_like_svg(&text) {
            params["svg"] = json!(text);
        }
        self.run("edit.pasteReplace", &params).map(|_| ())
    }

    /// Copy as text, CSS, SVG or PNG, or Copy link (`id`): onto the system clipboard, said.
    pub(crate) fn copy_as(&mut self, id: &str) -> Result<(), String> {
        let ids = self.session.selection();
        let Ok(doc) = self.session.doc() else { return Ok(()) };
        match id {
            "edit.copyAsCss" => {
                if let Some(first) = ids.first() {
                    let css = code_for(doc, *first, CodeLang::Css);
                    self.clipboard.set_text(&css);
                    self.note("Copied as CSS");
                }
            }
            "edit.copyAsSvg" => {
                if let Some(svg) = svg_text(doc, &ids) {
                    self.clipboard.set_text(&svg);
                    self.note("Copied as SVG");
                }
            }
            "edit.copyAsPng" => {
                let profile = doc.color_profile;
                if let Some(mut pix) = figcraft_engine::cmd::file::copy_png(doc, &ids) {
                    // Clipboard pictures are read as sRGB.
                    figcraft_render::to_srgb(&mut pix, profile);
                    let rgba = figcraft_render::to_rgba8(&pix);
                    self.clipboard.set_image(pix.width(), pix.height(), &rgba);
                    self.note("Copied as PNG");
                }
            }
            "edit.copyAsText" => {
                let text: Vec<String> = ids.iter().filter_map(|i| doc.node(*i).and_then(|n| n.kind.text().map(|t| t.characters.clone()))).collect();
                self.clipboard.set_text(&text.join("\n"));
                self.note("Copied as text");
            }
            "edit.copyLink" => {
                // The selected layer's link, else the page's.
                if let Some(link) = ids.first().copied().or_else(|| self.session.page().ok()).map(NodeId::link) {
                    self.clipboard.set_text(&link);
                    self.note("Link copied");
                }
            }
            other => return Err(format!("not a Copy as item: {other}")),
        }
        Ok(())
    }
}
