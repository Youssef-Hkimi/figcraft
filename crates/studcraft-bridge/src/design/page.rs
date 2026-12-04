//! The page's sections with nothing selected, ported from FigCraft's `crates/ui-egui/src/panels/
//! right.rs` `page_section`: the page's background (swatch, hex, opacity), the file's colour
//! profile, its local variables and local styles, and the page's Export button (that one is
//! `export.rs`'s `plan {page: true}`). The background's swatch opens the colour picker (FigCraft's
//! `PickerTarget::PageBackground`); its number fields are `page.bg.<field>` keys.

use figcraft_color::{Color, Paint, PaintKind};
use figcraft_doc::styles::{Style, StyleKind};
use figcraft_doc::{Document, Node, NodeId, NodeKind};
use figcraft_engine::library;
use serde::Serialize;
use serde_json::{Value, json};

use super::paints::{
    self,
    color::{self as colors, PaintEdit, PaintView},
};
use crate::Bridge;

/// What the page's sections show.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// The open page: the background's field and commands act on it.
    pub id: String,
    /// The background as its field shows it (`RRGGBB`), as its swatch paints it, and its opacity
    /// in percent.
    pub hex: String,
    pub paint: PaintView,
    pub opacity: f64,
    /// The colour variable the background follows in the page's mode, shown in place of the hex.
    pub bound: Option<String>,
    /// The file's colour profile (`srgb`, `displayP3`) and the ones it can take.
    pub profile: &'static str,
    pub profiles: Vec<Profile>,
    /// How many variables are this file's own (not copied from a library).
    pub variables: usize,
    /// This file's own styles: by type (text, colour, effect, grid), then by folder.
    pub styles: Vec<StyleGroup>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: &'static str,
    pub label: &'static str,
    /// sRGB: the canvas shows it as it is (the dialog says so of the others).
    pub srgb: bool,
}

/// One type of style ("Text styles"): its folders, the unnamed one first.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleGroup {
    pub title: &'static str,
    pub folders: Vec<StyleFolder>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleFolder {
    /// "Brand/Blue" (empty: styles in no folder).
    pub name: String,
    pub styles: Vec<StyleRow>,
}

/// One style's row.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleRow {
    pub id: String,
    /// The last part of its name ("Brand/Blue/500" → "500").
    pub name: String,
    /// Its whole name and description, on hover.
    pub tip: String,
    /// `text`, `paint`, `effect` or `grid`: the icon beside a style without a swatch.
    pub kind: &'static str,
    /// A colour style's swatch, as CSS (its top paint; `None` for an image or pattern).
    pub swatch: Option<String>,
    /// A text style's size and line height ("32/Auto").
    pub meta: Option<String>,
}

/// The page's background (FigCraft's default page colour when it has none).
fn background(doc: &Document, page: NodeId) -> Color {
    match doc.node(page).map(|n| &n.kind) {
        Some(NodeKind::Page { background, .. }) => *background,
        _ => Color::DEFAULT_PAGE,
    }
}

/// The page's sections. FigCraft: `right.rs` `page_section`.
pub(crate) fn section(b: &Bridge, doc: &Document, _sel: &[NodeId]) -> Option<Page> {
    let page = b.session.page().ok()?;
    let bg = background(doc, page);
    let p = Paint::solid(bg);
    // FigCraft: `variable_ui::bound_name` (#2343).
    let bound = doc.node(page).and_then(|n| n.bound.get("background")).and_then(|v| doc.variables.get_by_id(v)).map(|v| v.name.clone());
    Some(Page {
        id: page.0.to_string(),
        hex: bg.to_hex(),
        paint: PaintView::of(&p, doc.color_profile),
        opacity: f64::from(p.opacity) * 100.0,
        bound,
        profile: doc.color_profile.id(),
        profiles: figcraft_color::ColorProfile::ALL.iter().map(|p| Profile { id: p.id(), label: p.label(), srgb: p.is_srgb() }).collect(),
        variables: doc.variables.variables.iter().filter(|v| !library::is_remote_variable(doc, &v.id)).count(),
        styles: local_styles(doc),
    })
}

/// The folder part of a style name ("Brand/Blue/500" → "Brand/Blue"). FigCraft: `style_picker.rs`
/// `folder`.
fn folder(name: &str) -> &str {
    name.rsplit_once('/').map_or("", |(f, _)| f.trim())
}

/// FigCraft: `style_picker.rs` `leaf`.
fn leaf(name: &str) -> &str {
    name.rsplit_once('/').map_or(name, |(_, l)| l.trim())
}

/// A paint as a CSS background: a colour, or a gradient's stops left to right.
fn css(p: &Paint) -> Option<String> {
    match &p.kind {
        PaintKind::Solid { .. } => p.solid_color().map(Color::to_css_hex),
        PaintKind::Gradient(g) => {
            let stops: Vec<String> = g
                .stops
                .iter()
                .map(|s| format!("{} {}%", s.color.with_alpha(s.color.a * p.opacity).to_css_hex(), (f64::from(s.position) * 100.0).round()))
                .collect();
            Some(format!("linear-gradient(90deg, {})", stops.join(", ")))
        }
        _ => None,
    }
}

fn style_row(s: &Style) -> StyleRow {
    let (kind, swatch, meta) = match &s.kind {
        StyleKind::Paint { paints } => ("paint", paints.last().and_then(css), None),
        StyleKind::Text { style, .. } => {
            ("text", None, Some(format!("{}/{}", figcraft_doc::text::trim_num(style.font_size), style.line_height.label())))
        }
        StyleKind::Effect { .. } => ("effect", None, None),
        _ => ("grid", None, None),
    };
    let tip = if s.description.is_empty() { s.name.clone() } else { format!("{}\n{}", s.name, s.description) };
    StyleRow { id: s.id.clone(), name: leaf(&s.name).to_string(), tip, kind, swatch, meta }
}

/// This file's styles by type, then by folder (the unnamed folder first). FigCraft:
/// `style_picker.rs` `local_styles`, `by_folder`.
fn local_styles(doc: &Document) -> Vec<StyleGroup> {
    /// Whether a style is of the type.
    type Holds = fn(&StyleKind) -> bool;
    let types: [(&str, Holds); 4] = [
        ("Text styles", |k| matches!(k, StyleKind::Text { .. })),
        ("Color styles", |k| matches!(k, StyleKind::Paint { .. })),
        ("Effect styles", |k| matches!(k, StyleKind::Effect { .. })),
        ("Grid styles", |k| matches!(k, StyleKind::Grid { .. })),
    ];
    types
        .iter()
        .filter_map(|(title, holds)| {
            let mut folders: Vec<StyleFolder> = Vec::new();
            for s in library::local_styles(doc).filter(|s| holds(&s.kind)) {
                let f = folder(&s.name);
                match folders.iter_mut().find(|g| g.name == f) {
                    Some(g) => g.styles.push(style_row(s)),
                    None => folders.push(StyleFolder { name: f.to_string(), styles: vec![style_row(s)] }),
                }
            }
            folders.sort_by_key(|g| !g.name.is_empty());
            (!folders.is_empty()).then_some(StyleGroup { title, folders })
        })
        .collect()
}

/// The opacity field's value on the page (its background's alpha), or a picker field's
/// (`bg.rgb.0`…`bg.alpha`).
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let NodeKind::Page { background, .. } = &n.kind else { return None };
    match key {
        "opacity" => Some(f64::from(background.a)),
        k => colors::field_value(*background, k.strip_prefix("bg.")?),
    }
}

/// `opacity`: the background with alpha `v` (0 to 1). FigCraft: `page_section`'s opacity field.
/// `bg.<field>`: the picker's fields (FigCraft's `model_fields` on `PickerTarget::PageBackground`).
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let page = ids.as_array().and_then(|a| a.first()).and_then(figcraft_engine::params::id_of)?;
    let bg = background(doc, page);
    let c = match key {
        "opacity" => bg.with_alpha(v.clamp(0.0, 1.0) as f32),
        k => colors::with_field(bg, k.strip_prefix("bg.")?, v)?,
    };
    Some(("page.setBackground".into(), json!({"id": page.0, "color": c.to_css_hex()})))
}

/// A picker edit `{edit, phase}` of the background (a plain colour: colour edits only), live while
/// a drag goes on and one undo step when it ends. Returns the colour's key after it. FigCraft:
/// `colorpicker::write` for `PickerTarget::PageBackground`.
fn edit(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let e: PaintEdit = serde_json::from_value(p["edit"].clone()).map_err(|e| e.to_string())?;
    let PaintEdit::Color { color, .. } = e else { return Ok(Value::Null) };
    let page = b.session.page().map_err(|e| e.to_string())?;
    let bg = background(b.session.doc().map_err(|e| e.to_string())?, page);
    let c = color.apply(bg).ok_or("not a colour")?;
    let live = p["phase"].as_str() == Some("live");
    paints::write_color(b, "page.setBackground", &json!({"id": page.0, "color": c.to_css_hex()}), Some(c), live)?;
    Ok(json!({ "key": colors::key_of(c) }))
}

/// `background {text}`: a typed colour (hex or a name). It keeps the page's opacity unless it
/// carries one: 4 or 8 hex digits (`FF000080`; `FF0000FF` asks for opaque). FigCraft:
/// `page_section`'s hex field. `picker`, `edit {edit, phase}`, `close`: the swatch's colour picker.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        // The swatch's colour picker: its lookup, its edits, and its closing (a held drag lands).
        "picker" => {
            let page = b.session.page().map_err(|e| e.to_string())?;
            let bg = background(b.session.doc().map_err(|e| e.to_string())?, page);
            Ok(serde_json::to_value(paints::color_picker(b, &Paint::solid(bg), "page.bg".into())).unwrap_or_default())
        }
        "edit" => edit(b, params),
        "close" => {
            paints::finish(b);
            Ok(Value::Null)
        }
        "background" => {
            let h = params["text"].as_str().unwrap_or_default();
            let Some(c) = Color::from_hex_or_name(h) else { return Ok(Value::Null) };
            let page = b.session.page().map_err(|e| e.to_string())?;
            let bg = background(b.session.doc().map_err(|e| e.to_string())?, page);
            let digits = h.trim().trim_start_matches('#');
            let carries_alpha = matches!(digits.len(), 4 | 8) && digits.chars().all(|ch| ch.is_ascii_hexdigit());
            let c = if carries_alpha { c } else { c.with_alpha(bg.a) };
            b.run("page.setBackground", &json!({"id": page.0, "color": c.to_css_hex()}))
        }
        _ => Err(format!("page: unknown action {name}")),
    }
}
