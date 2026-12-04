//! The design panel's Selection colors section, ported from FigCraft's `crates/ui-egui/src/panels/
//! selection_colors.rs` (`section`, `toggle`) and its colour picker for `PickerTarget::
//! SelectionColor`: the colours the selection and what it contains use, one row each (swatch,
//! hex or the linked style's or variable's name, opacity, Styles, Detach, select the layers), each
//! changing every paint that uses it at once (`selection.setPaint`). A row names its paint slots
//! (`slots`, as [`encode`] writes them) and every edit sends them back, so an edit goes to those
//! slots even when another colour becomes the same meanwhile (FigCraft's frozen targets). Its
//! number fields are `selection_colors.<slots>.<field>` keys.

use std::fmt::Write as _;

use figcraft_color::{Color, Paint, PaintKind};
use figcraft_doc::{Document, Node, NodeId};
use figcraft_engine::selection_colors::{PaintTarget, SelectionColor, collect};
use serde::Serialize;
use serde_json::{Value, json};

use super::paints::{
    self,
    color::{self as colors, PaintEdit, PaintView},
};
use crate::Bridge;

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionColors {
    pub rows: Vec<ColorRow>,
}

/// One colour of the selection.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorRow {
    /// The paint slots that use it, written out (`12f0_14s1`); edits send it back.
    pub slots: String,
    pub paint: PaintView,
    /// What shows in place of the hex: the linked style's or variable's name, or "Gradient".
    pub name: Option<String>,
    /// The Detach button's tip ("Detach style", "Detach variable") when the row is linked.
    pub detach: Option<&'static str>,
}

/// Paint slots as one key part: `<id><f|s><index>` (a text range adds `r<start>-<end>`), joined
/// by `_`.
fn encode(targets: &[PaintTarget]) -> String {
    let mut out = String::new();
    for (k, t) in targets.iter().enumerate() {
        if k > 0 {
            out.push('_');
        }
        let _ = write!(out, "{}{}{}", t.id.0, if t.fills { 'f' } else { 's' }, t.index);
        if let Some((a, z)) = t.range {
            let _ = write!(out, "r{a}-{z}");
        }
    }
    out
}

/// The paint slots [`encode`] wrote (`None` when it doesn't read).
fn decode(code: &str) -> Option<Vec<PaintTarget>> {
    code.split('_')
        .map(|t| {
            let at = t.find(['f', 's'])?;
            let id: u64 = t.get(..at)?.parse().ok()?;
            let fills = t.get(at..)?.starts_with('f');
            let rest = t.get(at + 1..)?;
            let (index, range) = match rest.split_once('r') {
                Some((i, r)) => {
                    let (a, z) = r.split_once('-')?;
                    (i.parse().ok()?, Some((a.parse().ok()?, z.parse().ok()?)))
                }
                None => (rest.parse().ok()?, None),
            };
            Some(PaintTarget { id: NodeId(id), fills, index, range })
        })
        .collect()
}

/// The section, when FigCraft shows it: two colours or more, or one when a selected layer has
/// children (measured in the reference tool). FigCraft: `selection_colors::section`.
pub(crate) fn section(_b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<SelectionColors> {
    let colors = collect(doc, sel);
    let has_children = sel.iter().any(|id| doc.node(*id).is_some_and(|n| !n.children.is_empty()));
    if colors.len() < 2 && !(colors.len() == 1 && has_children) {
        return None;
    }
    Some(SelectionColors { rows: colors.iter().map(|c| row(doc, c)).collect() })
}

/// A paint's name where no hex shows. FigCraft: `widgets::paint_name`.
fn paint_name(p: &Paint) -> Option<String> {
    match &p.kind {
        PaintKind::Solid { .. } => None,
        PaintKind::Gradient(_) => Some("Gradient".into()),
        PaintKind::Image(_) => Some("Image".into()),
        PaintKind::Pattern(_) => Some("Pattern".into()),
    }
}

fn row(doc: &Document, c: &SelectionColor) -> ColorRow {
    let linked = c
        .style
        .as_ref()
        .and_then(|id| doc.style(id).map(|s| s.name.clone()))
        .or_else(|| c.variable.as_ref().and_then(|id| doc.variables.get_by_id(id).map(|v| v.name.clone())));
    let detach = linked.is_some().then_some(if c.style.is_some() { "Detach style" } else { "Detach variable" });
    ColorRow { slots: encode(&c.targets), paint: PaintView::of(&c.paint, doc.color_profile), name: linked.or_else(|| paint_name(&c.paint)), detach }
}

/// A field key without its `selection_colors.` prefix: the slots, a gradient stop and the field
/// (`opacity`, `rgb.0`…`alpha`, `patternScale`…).
fn parse_key(key: &str) -> Option<(Vec<PaintTarget>, Option<usize>, &str)> {
    let (slots, field) = key.split_once('.')?;
    let targets = decode(slots)?;
    match field.strip_prefix("stop.") {
        Some(rest) => {
            let (n, f) = rest.split_once('.')?;
            Some((targets, Some(n.parse().ok()?), f))
        }
        None => Some((targets, None, field)),
    }
}

/// A number field's value (the same on every layer: it is the row's paint).
pub(crate) fn shown(doc: &Document, _n: &Node, key: &str) -> Option<f64> {
    let (targets, stop, f) = parse_key(key)?;
    let p = targets.first()?.paint(doc)?;
    match f {
        "opacity" => Some(f64::from(p.opacity) * 100.0),
        f if f.starts_with("pattern") => colors::pattern_value(&p, f),
        f => colors::field_value(colors::edited_color(&p, stop)?, f),
    }
}

/// `selection.setPaint` of the row's paint with the field at `v`: the row's opacity (FigCraft's
/// `paint_field` opacity) or one of its picker's fields.
pub(crate) fn command(doc: &Document, key: &str, _ids: &Value, v: f64) -> Option<(String, Value)> {
    let (targets, stop, f) = parse_key(key)?;
    let p = targets.first()?.paint(doc)?;
    let np = match f {
        "opacity" => Paint { opacity: (v / 100.0).clamp(0.0, 1.0) as f32, ..p },
        f if f.starts_with("pattern") => colors::with_pattern(&p, f, v)?,
        f => colors::with_color(&p, colors::with_field(colors::edited_color(&p, stop)?, f, v)?, stop),
    };
    Some(("selection.setPaint".into(), json!({ "targets": targets, "paint": np })))
}

/// The slots an action names (`slots`).
fn slots(p: &Value) -> Result<Vec<PaintTarget>, String> {
    p["slots"].as_str().and_then(decode).ok_or_else(|| "no colour slots".to_string())
}

/// The row's paint as the picker edits it, while the selection it opened on (`selection`) stays;
/// `None` closes the picker. FigCraft: `colorpicker::current_paint` for `SelectionColor`.
fn current(b: &Bridge, p: &Value) -> Option<(Vec<PaintTarget>, Paint)> {
    let targets = slots(p).ok()?;
    let opened: Vec<NodeId> = p["selection"].as_array()?.iter().filter_map(figcraft_engine::params::id_of).collect();
    let sel = b.session.selection();
    if opened.len() != sel.len() || !opened.iter().all(|i| sel.contains(i)) {
        return None;
    }
    let paint = targets.first()?.paint(b.session.doc().ok()?)?;
    Some((targets, paint))
}

/// The picker's lookup: a paint's picker (type and blend rows on; no contrast row) for the row.
fn picker(b: &Bridge, p: &Value) -> Option<Value> {
    let (targets, paint) = current(b, p)?;
    let doc = b.session.doc().ok()?;
    let mut pk = paints::color_picker(b, &paint, format!("selection_colors.{}", encode(&targets)));
    pk.types = true;
    pk.source_name = match &paint.kind {
        PaintKind::Pattern(pt) => Some(doc.node(NodeId(pt.source)).map_or_else(|| "Missing layer".to_string(), |n| n.name.clone())),
        _ => None,
    };
    pk.sources = super::paints::pattern_sources_of(b, &targets.iter().map(|t| t.id).collect::<Vec<_>>())
        .into_iter()
        .map(|(id, name)| [id.0.to_string(), name])
        .collect();
    serde_json::to_value(pk).ok()
}

/// A picker edit `{slots, selection, edit, phase}`: the paint every slot gets (FigCraft's `write`
/// with `selection.setPaint`). Returns the edited colour's key after it.
fn edit(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let e: PaintEdit = serde_json::from_value(p["edit"].clone()).map_err(|e| e.to_string())?;
    let live = p["phase"].as_str() == Some("live");
    let Some((targets, paint)) = current(b, p) else { return Ok(Value::Null) };
    let pattern = match &e {
        PaintEdit::Kind { kind } if kind == "pattern" => {
            super::paints::pattern_sources_of(b, &targets.iter().map(|t| t.id).collect::<Vec<_>>()).first().map(|(id, _)| id.0)
        }
        _ => None,
    };
    let np = colors::apply(&paint, &e, pattern)?;
    paints::write_color(b, "selection.setPaint", &json!({ "targets": targets, "paint": np }), np.solid_color(), live)?;
    let stop = match &e {
        PaintEdit::Color { stop, .. } => *stop,
        _ => None,
    };
    Ok(json!({ "key": colors::edited_color(&np, stop).map(colors::key_of) }))
}

/// The row's typed hex (or colour name): a solid of it, its alpha as the opacity when it has one.
/// FigCraft: the hex field of `selection_colors::section`.
fn hex(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let targets = slots(p)?;
    let paint = b.session.doc().ok().and_then(|d| targets.first()?.paint(d)).ok_or("this colour is gone")?;
    let c = Color::from_hex_or_name(p["text"].as_str().unwrap_or_default()).ok_or("Invalid color")?;
    let mut np = Paint { kind: PaintKind::Solid { color: c.with_alpha(1.0) }, ..paint };
    if c.a < 1.0 {
        np.opacity = c.a;
    }
    b.run("selection.setPaint", &json!({ "targets": targets, "paint": np }))
}

/// The next free "Color <n>" name. FigCraft: `style_picker::next_name`.
fn next_name(doc: &Document) -> String {
    (1..).map(|n| format!("Color {n}")).find(|n| doc.styles.iter().all(|s| &s.name != n)).unwrap_or_else(|| "Color".to_string())
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
/// Each names its row's `slots`.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "picker" => Ok(picker(b, params).unwrap_or(Value::Null)),
        "edit" => edit(b, params),
        // The picker closed: a colour drag it held open lands.
        "close" => {
            paints::finish(b);
            Ok(Value::Null)
        }
        "hex" => hex(b, params),
        // The row's buttons and its Color styles list (FigCraft's `open_for_colors`: the style
        // picked, Detach and + act on the row's paints).
        "select" => b.run("selection.selectColor", &json!({ "targets": slots(params)? })),
        "detach" => b.run("selection.detachColor", &json!({ "targets": slots(params)? })),
        "applyStyle" => b.run("selection.applyColorStyle", &json!({ "targets": slots(params)?, "style": params["style"] })),
        "createStyle" => {
            let name = b.session.doc().map(next_name).map_err(|e| e.to_string())?;
            b.run("selection.createColorStyle", &json!({ "targets": slots(params)?, "name": name }))
        }
        _ => Err(format!("selection_colors: unknown action {name}")),
    }
}
