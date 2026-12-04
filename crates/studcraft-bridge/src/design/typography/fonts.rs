//! What the fonts offer, from FigCraft's font set (`figcraft_text`): the font picker's families
//! (recent, installed, from the font store), their previews, a family's styles, and for Type
//! settings the face's OpenType features and a variable font's axes and named instances.
// FigCraft: panels/typography/picker.rs, axes.rs; fields.rs `variable_face`, `type_settings` (Details);
// widgets/font_preview.rs

use std::sync::Arc;

use base64::Engine as _;
use figcraft_color::{Color, Paint};
use figcraft_doc::{Document, Node, NodeKind, TextData, TextStyle, trim_num};
use figcraft_text::{Axis, Face};
use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{ids_in, range, shown_doc, target_styles, uniform};
use crate::Bridge;
use crate::design::field_math::{eval, stepped};

/// The recent families the picker keeps (FigCraft: picker.rs `remember_family`).
const RECENT: usize = 8;
/// The font size of a family's preview in the picker (FigCraft: picker.rs, `font_preview::family`).
const PREVIEW_SIZE: f64 = 13.0;
/// The most previews one lookup renders (the rows in view ask).
const PREVIEWS: usize = 48;

/// Wide axes (weight, width…) snap to whole numbers, narrow ones to tenths.
// FigCraft: panels/typography/axes.rs `round_axis`
fn round_axis(axis: &Axis, v: f64) -> f64 {
    if axis.max - axis.min > 20.0 { v.round() } else { (v * 10.0).round() / 10.0 }
}

/// The step of an axis's field.
// FigCraft: panels/typography/axes.rs `variable_axes`
fn axis_step(axis: &Axis) -> f64 {
    if axis.max - axis.min > 20.0 { 1.0 } else { 0.1 }
}

/// A row of the font picker's list.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PickRow {
    Header {
        label: &'static str,
    },
    /// `source`: where a family that isn't installed downloads from (font store rows).
    Family {
        family: String,
        source: Option<String>,
    },
}

/// The picker's list for `{query, recent}`: with no search, the recent families (installed ones)
/// then all; a search also lists the font store's families that aren't installed. Empty: "No
/// fonts match".
// FigCraft: panels/typography/picker.rs `font_picker` (the header part)
pub(super) fn list(params: &Value) -> Value {
    let q = params.get("query").and_then(Value::as_str).unwrap_or_default().trim().to_lowercase();
    let all = figcraft_text::family_names();
    let matches: Vec<String> = all.iter().filter(|f| q.is_empty() || f.to_lowercase().contains(&q)).cloned().collect();
    let store = if q.is_empty() { Vec::new() } else { figcraft_engine::fonts::downloadable(&q) };
    let mut rows: Vec<PickRow> = Vec::new();
    if matches.is_empty() && store.is_empty() {
        return json!([]);
    }
    if q.is_empty() {
        let recent: Vec<String> = strings(params.get("recent")).into_iter().filter(|f| all.iter().any(|a| a.eq_ignore_ascii_case(f))).collect();
        if !recent.is_empty() {
            rows.push(PickRow::Header { label: "Recent" });
            rows.extend(recent.into_iter().map(|family| PickRow::Family { family, source: None }));
            rows.push(PickRow::Header { label: "All fonts" });
        }
    }
    rows.extend(matches.into_iter().map(|family| PickRow::Family { family, source: None }));
    if !store.is_empty() {
        rows.push(PickRow::Header { label: "Available to download" });
        rows.extend(store.into_iter().map(|family| {
            let source = Some(figcraft_engine::fonts::source(&family).unwrap_or_default());
            PickRow::Family { family, source }
        }));
    }
    json!(rows)
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default()
}

/// `{families, scale}` → each family's name drawn in its own regular style, as a white PNG
/// (`{src, width, height}` in points) or null where it can't be.
// FigCraft: widgets/font_preview.rs `family`, `texture`
pub(super) fn previews(params: &Value) -> Value {
    let scale = params.get("scale").and_then(Value::as_f64).unwrap_or(1.0).clamp(1.0, 3.0);
    let mut out = Map::new();
    for family in strings(params.get("families")).into_iter().take(PREVIEWS) {
        let shown = preview(&family, scale).unwrap_or(Value::Null);
        out.insert(family, shown);
    }
    Value::Object(out)
}

/// A family's name in its own regular style; None when the family doesn't draw itself (a symbol
/// font, or it resolves to another family) or is a browser-named local font read only when text
/// uses it.
// FigCraft: widgets/font_preview.rs `family`
fn preview(family: &str, scale: f64) -> Option<Value> {
    if figcraft_text::local_only(family) {
        return None;
    }
    let styles = figcraft_text::family_styles(family);
    let style = styles.iter().find(|s| s.eq_ignore_ascii_case("Regular")).or(styles.first())?.clone();
    let face = figcraft_text::find_face(family, &style)?;
    if !face.family.eq_ignore_ascii_case(family) || !family.chars().all(|c| c == ' ' || face.has_char(c)) {
        return None;
    }
    let st = TextStyle { font_family: family.to_string(), font_style: style, font_size: PREVIEW_SIZE, ..TextStyle::default() };
    let pix = render(&st, family, scale)?;
    let png = figcraft_render::encode_png(&pix).ok()?;
    Some(json!({
        "src": format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)),
        "width": f64::from(pix.width()) / scale,
        "height": f64::from(pix.height()) / scale,
    }))
}

/// `text` on one line in `style`, white, at most 400 × 60 points.
// FigCraft: widgets/font_preview.rs `render`
fn render(style: &TextStyle, text: &str, scale: f64) -> Option<figcraft_render::Pixmap> {
    let mut doc = Document::new("preview");
    let page = doc.first_page()?;
    let id = doc.alloc_id();
    let mut td = TextData::new(text);
    td.style = TextStyle { fills: None, link: None, style_id: None, ..style.clone() };
    let mut n = Node::new(id, NodeKind::Text(td.into()), "preview", 1.0, 1.0);
    n.fills = vec![Paint::solid(Color::WHITE)];
    let (w, h) = figcraft_text::auto_size(&n)?;
    n.width = w.min(400.0);
    n.height = h.min(60.0);
    doc.insert(n, page, None).ok()?;
    figcraft_render::render_node(&doc, id, scale)
}

/// `{family}` → its styles (empty: the font isn't installed).
// FigCraft: panels/typography/fields.rs `font_rows` (the style menu)
pub(super) fn styles(params: &Value) -> Value {
    let family = params.get("family").and_then(Value::as_str).unwrap_or_default();
    json!(figcraft_text::family_styles(family))
}

/// A family picked: `{ids, family, recent}` sets it on the layers (one undo step) and returns the
/// recent families with it first. A font store family that isn't installed would download.
// FigCraft: panels/typography/fields.rs `family_row`, picker.rs `remember_family`,
// dialogs/missing_fonts.rs `fetch`
pub(super) fn pick(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let family = params.get("family").and_then(Value::as_str).unwrap_or_default().to_string();
    if family.is_empty() {
        return Ok(Value::Null);
    }
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    super::commit(b, &ids, json!({ "fontFamily": family }))?;
    let mut recent = strings(params.get("recent"));
    recent.retain(|f| !f.eq_ignore_ascii_case(&family));
    recent.insert(0, family.clone());
    recent.truncate(RECENT);
    if !figcraft_text::has_family(&family) && figcraft_engine::fonts::source(&family).is_some() {
        b.note(&format!("{family} isn't installed: downloading fonts is not in StudCraft yet"));
    }
    Ok(json!({ "recent": recent }))
}

/// Type settings ▸ Details and Variable for the layers `{ids}`.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct FaceInfo {
    /// The face the styles use ("Inter Regular"), or "Mixed fonts".
    name: String,
    /// The face's OpenType features; `None`: mixed fonts, every feature offered.
    features: Option<Vec<String>>,
    /// The variable font the styles use (the Variable tab shows), if any.
    variable: Option<VariableFace>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct VariableFace {
    family: String,
    /// The named instance the text shows, "Custom" once an axis moved; `None`: Mixed.
    instance: Option<String>,
    instances: Vec<String>,
    axes: Vec<AxisRow>,
    /// Some chars have their own axis values (Reset to style shows).
    custom: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct AxisRow {
    tag: String,
    name: String,
    min: f64,
    max: f64,
    default: f64,
    step: f64,
    /// `None`: the styles differ.
    value: Option<f64>,
    tip: String,
}

// FigCraft: panels/typography/fields.rs `type_settings` (Details), axes.rs `variable_axes`
pub(super) fn face(b: &Bridge, params: &Value) -> Value {
    let Some(doc) = shown_doc(b) else { return Value::Null };
    let styles = target_styles(&doc, &ids_in(params.get("ids").unwrap_or(&Value::Null)), range(b));
    // Which features the font has (the shown style's face).
    let face = uniform(&styles, |s| (s.font_family.clone(), s.font_style.clone())).and_then(|(f, s)| figcraft_text::find_face(&f, &s));
    let info = FaceInfo {
        name: face.as_ref().map_or_else(|| "Mixed fonts".to_string(), |f| format!("{} {}", f.family, f.style)),
        features: face.as_ref().map(|f| f.feature_tags()),
        variable: variable_face(&styles).map(|(face, values)| variable_rows(&face, &styles, &values)),
    };
    json!(info)
}

/// Each shown style's axis values (`None`: another face draws it).
type PerStyle = Vec<Option<Vec<f64>>>;

/// The variable font the styles use (one family, one variable face) and each style's axis values
/// (`None` for a style another face draws, a separate italic file say).
// FigCraft: panels/typography/fields.rs `variable_face`, axes.rs `variable_axes` (`per_style`)
fn variable_face(styles: &[TextStyle]) -> Option<(Arc<Face>, PerStyle)> {
    let family = uniform(styles, |s| s.font_family.clone())?;
    let face = figcraft_text::find_face(&family, &styles.first()?.font_style)?;
    if !face.is_variable() || !face.family.eq_ignore_ascii_case(&family) {
        return None;
    }
    let per_style = styles
        .iter()
        .map(|s| figcraft_text::find_face(&s.font_family, &s.font_style).filter(|f| f.id == face.id).map(|_| face.axis_values(s)))
        .collect();
    Some((face, per_style))
}

fn variable_rows(face: &Face, styles: &[TextStyle], per_style: &[Option<Vec<f64>>]) -> VariableFace {
    // FigCraft: axes.rs `named_instances`
    let instance = match uniform(styles, |s| (s.variations.is_empty(), s.font_style.clone())) {
        Some((true, st)) if face.instance(&st).is_some() => Some(st),
        Some(_) => Some("Custom".to_string()),
        None => None,
    };
    let axes = face
        .axes
        .iter()
        .enumerate()
        .filter(|(_, a)| !a.hidden)
        .map(|(i, a)| AxisRow {
            tag: a.tag.clone(),
            name: a.name.clone(),
            min: a.min,
            max: a.max,
            default: a.default,
            step: axis_step(a),
            value: common_value(per_style, i).map(|v| round_axis(a, v)),
            tip: format!(
                "{} ({}): {} – {}, default {}. Double-click the slider to go back to the style's value; Escape while dragging cancels.",
                a.name,
                a.tag,
                trim_num(a.min),
                trim_num(a.max),
                trim_num(a.default)
            ),
        })
        .collect();
    VariableFace {
        family: face.family.clone(),
        instance,
        instances: face.instances.iter().map(|i| i.name.clone()).collect(),
        axes,
        custom: styles.iter().any(|s| !s.variations.is_empty()),
    }
}

/// Axis `i`'s value when every style has the same.
// FigCraft: axes.rs `variable_axes`
fn common_value(per_style: &[Option<Vec<f64>>], i: usize) -> Option<f64> {
    let v0 = per_style.first().cloned().flatten().and_then(|v| v.get(i).copied())?;
    per_style.iter().all(|vs| vs.as_ref().and_then(|v| v.get(i)).is_some_and(|v| (v - v0).abs() < 1e-9)).then_some(v0)
}

/// An axis set: `{ids, tag}` with `value` (a slider let go; null: back to the style's value),
/// `text` (typed in its field) or `steps` and `big` (arrow keys). One undo step.
// FigCraft: panels/typography/axes.rs `variable_axes`
pub(super) fn axis(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let tag = params.get("tag").and_then(Value::as_str).unwrap_or_default().to_string();
    let Some(doc) = shown_doc(b) else { return Ok(Value::Null) };
    let styles = target_styles(&doc, &ids_in(&ids), range(b));
    let Some((face, per_style)) = variable_face(&styles) else { return Ok(Value::Null) };
    let Some((i, a)) = face.axes.iter().enumerate().find(|(_, a)| a.tag == tag) else { return Ok(Value::Null) };
    let shown = common_value(&per_style, i).map(|v| round_axis(a, v));
    let v = if let Some(v) = params.get("value") {
        // A slider: in range already; null goes back to the style's value.
        v.as_f64().map_or(Value::Null, |v| json!(round_axis(a, v)))
    } else if let Some(text) = params.get("text").and_then(Value::as_str) {
        let Some(v) = eval(text, shown) else { return Ok(Value::Null) };
        json!(a.clamp(round_axis(a, v)))
    } else {
        let steps = params.get("steps").and_then(Value::as_f64).unwrap_or(0.0);
        let big = params.get("big").and_then(Value::as_bool).unwrap_or(false);
        let Some(from) = shown else { return Ok(Value::Null) };
        let step = if big { axis_step(a) * 10.0 } else { axis_step(a) };
        json!(a.clamp(round_axis(a, stepped(from, steps, step))))
    };
    b.run("text.setVariations", &json!({ "ids": ids, "variations": { tag: v } }))
}
