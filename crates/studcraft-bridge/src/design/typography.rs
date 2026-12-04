//! The design panel's Typography section, ported from FigCraft's `crates/ui-egui/src/panels/
//! typography.rs` (`typography`, `target_styles`, `path_row`) and `panels/typography/`
//! (`fields.rs`: the font and paragraph rows and the Type settings popover; `spacing.rs`: line
//! height and letter spacing; `picker.rs`: the font picker; `axes.rs`: variable font axes).
//!
//! While a text is typed in with characters selected, the section shows those characters' values
//! and sends character changes to them (FigCraft's `selected_range`, `commit_text`,
//! `text_style_params`); otherwise it edits whole text layers. What the fonts themselves offer (families, styles, OpenType features,
//! variation axes, previews) comes from FigCraft's font set (`figcraft_text`) through [`act`].

mod fonts;
mod rows;
mod settings;
mod spacing;

use std::sync::Arc;

use figcraft_doc::{Document, Node, NodeId, NodeKind, TextStyle};
use serde::Serialize;
use serde_json::Value;

use crate::Bridge;

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Typography {
    /// The text layers of the selection: what the section edits.
    pub ids: Vec<String>,
    /// The variable the text itself is bound to (a row with its chip shows), if any.
    pub text_variable: Option<String>,
    /// The text style chip: the chars link to one text style, or to different ones (Mixed).
    pub text_style: Option<rows::StyleChip>,
    /// Font family, style, size, line height and letter spacing; `None` while a text style
    /// stands for them.
    pub font: Option<rows::FontRows>,
    /// Paragraph spacing, resizing and alignment.
    pub paragraph: rows::Paragraph,
    /// The Type settings popover's values (the parts the fonts don't decide).
    pub settings: settings::Settings,
    /// Text on a path: where it starts and which side it runs on (every text layer is on one).
    pub path: Option<rows::PathRow>,
    /// With one text and one path selected: the selection, for "Put text on path".
    pub put_on_path: Option<Vec<String>>,
    /// A text is being typed in: character changes go to its selected characters, and nothing
    /// offers to follow a variable (a selected range just takes a value).
    pub editing: bool,
}

/// The characters selected in the text being typed in: `(text, start, end)` (FigCraft's
/// `textedit::selected_range`).
pub(crate) type Range = Option<(NodeId, usize, usize)>;

fn range(b: &Bridge) -> Range {
    figcraft_engine::textedit::selected_range(&b.session)
}

/// `text.style` params for `props` on the selected characters of the text being typed in, else on
/// the whole of every layer in `ids` (FigCraft's `text_style_params`).
fn style_params(ids: &Value, range: Range, mut props: Value) -> Value {
    match range {
        Some((id, a, z)) if a != z => {
            props["id"] = serde_json::json!(id);
            props["start"] = serde_json::json!(a);
            props["end"] = serde_json::json!(z);
        }
        _ => props["ids"] = ids.clone(),
    }
    props
}

/// Character props set on the selected characters while typing, else on the whole layers
/// (FigCraft's `commit_text`; paragraph spacing always goes to the whole layer).
pub(crate) fn commit(b: &mut Bridge, ids: &Value, props: Value) -> Result<Value, String> {
    match range(b) {
        r @ Some((_, a, z)) if a != z && props.get("paragraphSpacing").is_none() => b.run("text.style", &style_params(ids, r, props)),
        _ => b.run("node.set", &serde_json::json!({ "ids": ids, "props": props })),
    }
}

/// The command a number field of the section runs while characters are selected in the text
/// being typed in, for the fields FigCraft sends to them (size, line height, letter spacing, the
/// decoration's thickness and offset); `None` for the rest (they stay whole-layer).
// FigCraft: panels/typography/fields.rs `font_rows` (`apply_style`), spacing.rs `commit_spacing`
pub(crate) fn range_command(doc: &Document, range: (NodeId, usize, usize), key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let one = |k: &str, v: Value| {
        let mut m = serde_json::Map::new();
        m.insert(k.to_string(), v);
        Value::Object(m)
    };
    let props = match key {
        "fontSize" => one(key, serde_json::json!(v.clamp(1.0, 5000.0))),
        "lineHeight" | "letterSpacing" => spacing::scrubbed(doc, &ids_in(ids), Some(range), key, v).unwrap_or_else(|| one(key, serde_json::json!(v))),
        "textDecorationThickness" if v <= 0.0 => one(key, serde_json::json!("auto")),
        "textDecorationThickness" | "textDecorationOffset" => one(key, serde_json::json!(v.clamp(-1000.0, 1000.0))),
        _ => return None,
    };
    Some(("text.style".into(), style_params(ids, Some(range), props)))
}

/// The section for the selection, or `None` when FigCraft shows none.
// FigCraft: panels/typography.rs `typography`
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Typography> {
    let ids = text_ids(doc, sel);
    if ids.is_empty() {
        return None;
    }
    // While editing a range, character values are its own.
    let range = range(b);
    let styles = target_styles(doc, &ids, range);
    let link = rows::text_link(&styles);
    Some(Typography {
        ids: ids.iter().map(|i| i.0.to_string()).collect(),
        text_variable: bound_name(doc, &ids, "characters"),
        text_style: rows::style_chip(doc, &ids, range, link.as_ref()),
        // A text style's chip stands for the font rows (they show again when the chars differ).
        font: (!matches!(link, Some(Some(_)))).then(|| rows::font_rows(doc, &ids, &styles)),
        paragraph: rows::paragraph(doc, &ids),
        settings: settings::settings(doc, &ids, &styles, range),
        path: rows::path_row(doc, &ids),
        put_on_path: rows::put_on_path(doc, sel, &ids),
        editing: range.is_some(),
    })
}

/// A number field's value on one layer (its key without the `typography.` prefix), for relative edits on
/// a mixed selection.
pub(crate) fn shown(doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let t = n.kind.text()?;
    let styles = target_styles(doc, &[n.id], None);
    match key {
        "fontSize" => uniform(&styles, |s| s.font_size),
        "lineHeight" => uniform(&styles, |s| s.line_height).and_then(spacing::line_height_number),
        "letterSpacing" => uniform(&styles, |s| s.letter_spacing).map(spacing::letter_spacing_number),
        "paragraphSpacing" => Some(t.paragraph_spacing),
        "listSpacing" => Some(t.list_spacing),
        "paragraphIndent" => Some(t.paragraph_indent),
        "maxLines" => Some(f64::from(t.max_lines)),
        "textDecorationThickness" => uniform(&styles, |s| s.look().thickness).and_then(spacing::pixels),
        "textDecorationOffset" => uniform(&styles, |s| s.look().offset).and_then(spacing::pixels),
        "pathStart" => t.path.as_ref().map(|p| p.start()),
        _ => None,
    }
}

/// The command a number field runs to set `v` (the engine's value) on `ids`; `None`: `node.set`
/// with the key as the property.
// FigCraft: panels/typography/fields.rs `font_rows`, `paragraph_rows`, `type_settings`,
// `decoration_details`; panels/typography.rs `path_row` (each field's clamp and command)
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let set = |props: Value| Some(("node.set".to_string(), serde_json::json!({ "ids": ids, "props": props })));
    match key {
        "fontSize" => set(serde_json::json!({ "fontSize": v.clamp(1.0, 5000.0) })),
        // A dragged line height or letter spacing keeps the unit it has (FigCraft parses the
        // scrubbed number as if it was typed).
        "lineHeight" | "letterSpacing" => {
            let mut props = serde_json::Map::new();
            props.insert(key.to_string(), serde_json::json!(v));
            set(spacing::scrubbed(doc, &ids_in(ids), None, key, v).unwrap_or(Value::Object(props)))
        }
        "paragraphSpacing" | "listSpacing" | "paragraphIndent" => {
            let mut props = serde_json::Map::new();
            props.insert(key.to_string(), serde_json::json!(v.clamp(0.0, 10_000.0)));
            set(Value::Object(props))
        }
        "maxLines" => Some(("text.maxLines".into(), serde_json::json!({ "ids": ids, "lines": v.round().clamp(0.0, 10_000.0) }))),
        // A thickness of 0 or less goes back to the font's.
        "textDecorationThickness" if v <= 0.0 => set(serde_json::json!({ "textDecorationThickness": "auto" })),
        "textDecorationThickness" | "textDecorationOffset" => {
            let mut props = serde_json::Map::new();
            props.insert(key.to_string(), serde_json::json!(v.clamp(-1000.0, 1000.0)));
            set(Value::Object(props))
        }
        "pathStart" => Some(("text.pathOptions".into(), serde_json::json!({ "ids": ids, "start": v.clamp(0.0, 1.0) }))),
        _ => None,
    }
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        // The font picker and the style menu (FigCraft: panels/typography/picker.rs).
        "fonts" => Ok(fonts::list(params)),
        "previews" => Ok(fonts::previews(params)),
        "styles" => Ok(fonts::styles(params)),
        "pick" => fonts::pick(b, params),
        // A character change from a menu, a segment or a switch: to the selected characters
        // while typing, else to the whole layers (FigCraft's `apply_style`); its live preview.
        "style" => commit(b, params.get("ids").unwrap_or(&Value::Null), params.get("props").cloned().unwrap_or_else(|| serde_json::json!({}))),
        "preview" => {
            let props = params.get("props").cloned().unwrap_or_else(|| serde_json::json!({}));
            let style = style_params(params.get("ids").unwrap_or(&Value::Null), range(b), props);
            b.run("text.preview", &serde_json::json!({ "command": "text.style", "params": style }))
        }
        // Type settings ▸ Details and Variable (FigCraft: panels/typography/axes.rs).
        "face" => Ok(fonts::face(b, params)),
        "axis" => fonts::axis(b, params),
        // Typed line height and letter spacing (FigCraft: panels/typography/spacing.rs).
        "spacing" => spacing::act(b, params),
        // Type settings ▸ Basics and Details (FigCraft: panels/typography/fields.rs).
        "decorationColor" => settings::decoration_color(b, params),
        "feature" => settings::feature(b, params),
        "truncate" => settings::truncate(b, params),
        _ => Err(format!("typography: unknown action {name}")),
    }
}

/// The text layers of `sel`, in its order.
fn text_ids(doc: &Document, sel: &[NodeId]) -> Vec<NodeId> {
    sel.iter().copied().filter(|i| matches!(doc.node(*i).map(|n| &n.kind), Some(NodeKind::Text(_)))).collect()
}

/// The layers a params value names (`ids`: an array of ids).
fn ids_in(v: &Value) -> Vec<NodeId> {
    v.as_array().map(|a| a.iter().filter_map(figcraft_engine::params::id_of).collect()).unwrap_or_default()
}

/// The document the panel shows: the document itself, not a live text preview over it.
fn shown_doc(b: &Bridge) -> Option<Arc<Document>> {
    let ds = b.session.ds().ok()?;
    Some(ds.text_preview.clone().unwrap_or_else(|| ds.doc.clone()))
}

/// The value shared by every style, or None when they differ.
// FigCraft: panels/typography.rs `uniform`
fn uniform<T: PartialEq + Clone>(styles: &[TextStyle], f: impl Fn(&TextStyle) -> T) -> Option<T> {
    let mut it = styles.iter();
    let first = f(it.next()?);
    if it.all(|s| f(s) == first) { Some(first) } else { None }
}

/// The character styles the panel shows: the selected characters' in the text being typed in
/// (`range`), every span of every other text layer in `ids`.
// FigCraft: panels/typography.rs `target_styles`
fn target_styles(doc: &Document, ids: &[NodeId], range: Range) -> Vec<TextStyle> {
    let mut out: Vec<TextStyle> = Vec::new();
    for id in ids {
        let Some(t) = doc.node(*id).and_then(|n| n.kind.text()) else { continue };
        for (s, e, st) in t.spans() {
            let inside = match range {
                Some((rid, a, z)) if rid == *id && a < z => s < z && e > a,
                _ => true,
            };
            if inside && !out.contains(st) {
                out.push(st.clone());
            }
        }
    }
    out
}

/// The name of the variable `field` is bound to on every one of `ids`, if they agree.
// FigCraft: panels/variable_ui.rs `bound_name`
fn bound_name(doc: &Document, ids: &[NodeId], field: &str) -> Option<String> {
    let mut it = ids.iter().map(|i| doc.node(*i).and_then(|n| n.bound.get(field)).cloned());
    let first = it.next().flatten()?;
    if !it.all(|v| v.as_ref() == Some(&first)) {
        return None;
    }
    doc.variables.get_by_id(&first).map(|v| v.name.clone())
}
