//! The design panel's Appearance section: show or hide, how a mask masks, opacity, corner radius
//! (one for all corners, or per corner with the corner style and smoothing) and the blend mode.
//! Ported from FigCraft's `crates/ui-egui/src/panels/right/paints.rs` (`appearance`); the bound
//! variable a field shows is `panels/variable_ui.rs` `bound_name`.

use figcraft_color::BlendMode;
use figcraft_doc::geom::CornerStyle;
use figcraft_doc::{Document, MaskType, Node, NodeId};
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use super::section_node::Choice;
use crate::Bridge;

/// The variable a field is bound to (on every selected layer).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bound {
    /// Its whole name ("size/card"), for the hover.
    pub name: String,
    /// The last part of a grouped name ("card"), as the field shows it.
    pub short: String,
}

/// The variable `field` of `ids` is bound to, if every one is bound to the same one.
// FigCraft: panels/variable_ui.rs bound_name, bound_id; widgets.rs bound_field (the short name)
pub(crate) fn bound(doc: &Document, ids: &[NodeId], field: &str) -> Option<Bound> {
    let mut it = ids.iter().map(|i| doc.node(*i).and_then(|n| n.bound.get(field)).cloned());
    let first = it.next().flatten()?;
    if !it.all(|v| v.as_ref() == Some(&first)) {
        return None;
    }
    let name = doc.variables.get_by_id(&first)?.name.clone();
    let short = name.rsplit('/').next().unwrap_or(&name).to_string();
    Some(Bound { name, short })
}

/// A dropdown: the value every layer has (`None`: Mixed), the label it shows and the choices.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pick {
    pub current: Option<&'static str>,
    pub label: String,
    pub options: Vec<Choice>,
}

/// One corner's field.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Corner {
    /// Its `node.set` property ("topLeftRadius"…), also its field key (`appearance.<key>`).
    pub key: &'static str,
    /// "Top left radius"…
    pub label: &'static str,
    /// "topLeft", "topRight", "bottomLeft", "bottomRight" (its icon).
    pub corner: &'static str,
    pub value: Option<f64>,
    pub bound: Option<Bound>,
}

/// The corner radius rows (`None` values: Mixed).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Radius {
    pub value: Option<f64>,
    pub bound: Option<Bound>,
    /// The corners button shows (layers drawn with corner smoothing), with this tip: "Individual
    /// corners", or "Corner smoothing" for layers with one radius (polygons, stars, booleans).
    pub more: Option<&'static str>,
    /// Rectangles and frames: the corner style and a field per corner, in the order they sit
    /// (top left, top right, bottom left, bottom right).
    pub style: Option<Pick>,
    pub corners: Vec<Corner>,
    /// Every layer's corners are round: the smoothing row shows.
    pub round: bool,
    /// Corner smoothing in percent.
    pub smoothing: Option<f64>,
}

/// A blend mode menu row: `value` is what `node.set`'s `blend` takes; a separator follows `sep`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Blend {
    pub value: &'static str,
    pub sep: bool,
}

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Appearance {
    /// Every layer shows (Mixed counts as shown, as FigCraft's eye does).
    pub visible: bool,
    /// The Show/Hide key ("Ctrl+Shift+H").
    pub visible_keys: String,
    /// The boolean variable visibility is bound to: its row shows.
    pub visible_bound: Option<Bound>,
    /// Every layer is a mask: how they mask.
    pub mask: Option<Pick>,
    /// Percent, rounded.
    pub opacity: Option<f64>,
    pub opacity_bound: Option<Bound>,
    /// Every layer has a corner radius.
    pub radius: Option<Radius>,
    /// The blend mode's label (`None`: Mixed).
    pub blend: Option<&'static str>,
    /// The blend mode is one other than Normal or Pass through: its row shows without opening it.
    pub blend_set: bool,
    pub blends: Vec<Blend>,
}

fn every(doc: &Document, sel: &[NodeId], f: impl Fn(&Node) -> bool) -> bool {
    sel.iter().all(|i| doc.node(*i).is_some_and(&f))
}

/// The radius the field shows of a layer: a layer with one radius (polygon, star, boolean group,
/// vector) draws its first one; a rectangle or frame shows one only when its four corners agree.
fn radius_shown(n: &Node) -> Option<f64> {
    if n.kind.has_independent_corners() { n.corners.uniform() } else { n.corners.radii.first().copied() }
}

fn style_label(style: CornerStyle) -> &'static str {
    match style {
        CornerStyle::Round => "Round",
        CornerStyle::Chamfer => "Chamfered",
        CornerStyle::Concave => "Concave",
        CornerStyle::Notch => "Notched",
    }
}

fn style_id(style: CornerStyle) -> &'static str {
    match style {
        CornerStyle::Round => "round",
        CornerStyle::Chamfer => "chamfer",
        CornerStyle::Concave => "concave",
        CornerStyle::Notch => "notch",
    }
}

const STYLES: [CornerStyle; 4] = [CornerStyle::Round, CornerStyle::Chamfer, CornerStyle::Concave, CornerStyle::Notch];

/// The per-corner fields: `k` indexes `radii` ([top left, top right, bottom right, bottom left]);
/// the fields sit where their corners are.
const CORNERS: [(&str, &str, &str, usize); 4] = [
    ("topLeftRadius", "Top left radius", "topLeft", 0),
    ("topRightRadius", "Top right radius", "topRight", 1),
    ("bottomLeftRadius", "Bottom left radius", "bottomLeft", 3),
    ("bottomRightRadius", "Bottom right radius", "bottomRight", 2),
];

/// The corner radius rows, when every layer has a corner radius.
// FigCraft: panels/right/paints.rs appearance (radius_ok, indep_ok, smooth_ok and what they show)
fn radius(doc: &Document, sel: &[NodeId]) -> Option<Radius> {
    if !every(doc, sel, |n| n.kind.has_corner_radius()) {
        return None;
    }
    // Only rectangles and frames round each corner on its own.
    let indep = every(doc, sel, |n| n.kind.has_independent_corners());
    let smooth = every(doc, sel, |n| n.kind.has_corner_smoothing());
    let radii = common(doc, sel, |n| n.corners.radii);
    let style = common(doc, sel, |n| n.corners.style);
    Some(Radius {
        value: common(doc, sel, |n| radius_shown(n).map(|r| (r * 100.0).round() / 100.0)).flatten(),
        bound: bound(doc, sel, "cornerRadius"),
        more: smooth.then_some(if indep { "Individual corners" } else { "Corner smoothing" }),
        style: indep.then(|| Pick {
            current: style.map(style_id),
            label: style.map_or("Mixed", style_label).to_string(),
            options: STYLES.into_iter().map(|s| Choice { value: style_id(s), label: style_label(s) }).collect(),
        }),
        corners: if indep {
            CORNERS
                .into_iter()
                .map(|(key, label, corner, k)| Corner { key, label, corner, value: radii.map(|r| r[k]), bound: bound(doc, sel, key) })
                .collect()
        } else {
            Vec::new()
        },
        round: every(doc, sel, |n| n.corners.style.is_round()),
        smoothing: common(doc, sel, |n| n.corners.smoothing * 100.0),
    })
}

/// How the selected masks mask, when every layer is one.
fn mask(doc: &Document, sel: &[NodeId]) -> Option<Pick> {
    if !every(doc, sel, |n| n.is_mask) {
        return None;
    }
    let mt = common(doc, sel, |n| n.mask_type);
    Some(Pick {
        current: mt.map(MaskType::id),
        label: mt.map_or("Mixed", MaskType::label).to_string(),
        options: MaskType::ALL.into_iter().map(|m| Choice { value: m.id(), label: m.label() }).collect(),
    })
}

/// The blend mode menu, in FigCraft's order with its separators (pass through included).
// FigCraft: panels/right/menu.rs blend_menu
fn blends() -> Vec<Blend> {
    BlendMode::ALL
        .into_iter()
        .map(|b| Blend {
            value: b.label(),
            sep: matches!(b, BlendMode::Normal | BlendMode::ColorBurn | BlendMode::ColorDodge | BlendMode::HardLight | BlendMode::Exclusion),
        })
        .collect()
}

/// The section for the selection (FigCraft always shows it for a selection).
// FigCraft: panels/right/paints.rs appearance
pub(crate) fn section(_b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Appearance> {
    let blend = common(doc, sel, |n| n.blend);
    Some(Appearance {
        visible: common(doc, sel, |n| n.visible).unwrap_or(true),
        visible_keys: figcraft_engine::keymap::primary("object.toggleVisible", figcraft_engine::keymap::Platform::current())
            .map(crate::toolbar::pretty)
            .unwrap_or_default(),
        visible_bound: bound(doc, sel, "visible"),
        mask: mask(doc, sel),
        opacity: common(doc, sel, |n| (f64::from(n.opacity) * 100.0).round()),
        opacity_bound: bound(doc, sel, "opacity"),
        radius: radius(doc, sel),
        blend: blend.map(BlendMode::label),
        blend_set: blend.is_some_and(|b| !matches!(b, BlendMode::Normal | BlendMode::PassThrough)),
        blends: blends(),
    })
}

/// A number field's value on one layer, as the field shows it (a relative edit of a mixed
/// selection starts from it).
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    match key {
        // A rectangle with differing corners starts from its largest.
        "cornerRadius" => Some(radius_shown(n).unwrap_or_else(|| n.corners.radii.iter().copied().fold(0.0, f64::max))),
        "cornerSmoothing" => Some(n.corners.smoothing * 100.0),
        _ => CORNERS.iter().find(|c| c.0 == key).and_then(|c| n.corners.radii.get(c.3).copied()),
    }
}

/// The `node.set` setting `v` (as the field shows it) on `ids`, with FigCraft's limits.
// FigCraft: panels/right/paints.rs appearance (the `app.field` / `field_of` maps)
pub(crate) fn command(_doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let value = match key {
        "cornerSmoothing" => (v / 100.0).clamp(0.0, 1.0),
        "cornerRadius" => v.max(0.0),
        _ if CORNERS.iter().any(|c| c.0 == key) => v.max(0.0),
        _ => return None,
    };
    let mut props = serde_json::Map::new();
    props.insert(key.to_string(), json!(value));
    Some(("node.set".into(), json!({ "ids": ids, "props": Value::Object(props) })))
}

/// No actions of its own: its edits are engine commands the interface runs.
pub(crate) fn act(_b: &mut Bridge, name: &str, _params: &Value) -> Result<Value, String> {
    Err(format!("appearance: unknown action {name}"))
}
