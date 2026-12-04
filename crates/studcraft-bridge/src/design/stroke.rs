//! The design panel's Stroke section, ported from FigCraft's `crates/ui-egui/src/panels/right/
//! paints.rs` (`paints` with `fills: false`: the paint list, then position, weight, individual
//! strokes) and `panels/right/stroke.rs` (`stroke_settings`: dashes, dash cap, width profile,
//! brush, join and miter angle, and the end points of open paths). The paint list and its picker
//! are [`super::paints`]'s.

use figcraft_doc::{Document, Node, NodeId, NodeKind, StrokeAlign, StrokeCap, StrokeJoin, StrokeProps, WidthPoint, WidthPreset};
use figcraft_engine::cmd::props::STROKE_SIDES;
use figcraft_pathops::brush::{BrushKind, PRESETS, preset};
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use super::paints::{self, Paints};
use crate::Bridge;

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stroke {
    /// The stroke paints, as the Fill section's.
    pub paints: Paints,
    /// Position, weight and the advanced settings: they show once there is a stroke.
    pub settings: Option<Settings>,
}

/// The rows under the paints.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub weight: Option<f64>,
    /// "inside", "center" or "outside".
    pub align: Option<&'static str>,
    /// Rectangles and frames: the Individual strokes menu shows.
    pub sided: bool,
    /// Per-side weights [top, right, bottom, left], when the layers share them.
    pub sides: Option<[f64; 4]>,
    pub advanced: Advanced,
}

/// The advanced stroke settings (FigCraft's `stroke_settings`). FigCraft compares the layers' whole
/// stroke settings: when they differ, every row shows its default or Mixed.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Advanced {
    /// The dash pattern (dash, gap, …; empty: a solid stroke).
    pub dashes: Vec<f64>,
    /// The Dashes field's text (`10, 20, 10`) and the first dash and gap.
    pub dash_text: String,
    pub dash: [f64; 2],
    /// The cap of the dashes (shows only for a dashed stroke; `None`: the two ends differ).
    pub dash_cap: Option<&'static str>,
    /// The width profile's name (`None`: Mixed); a custom profile can be flipped.
    pub profile: Option<String>,
    pub can_flip: bool,
    /// The brush's name (`None`: Mixed; "None": a plain stroke) and a scatter brush's fields.
    pub brush: Option<String>,
    pub scatter: Option<Scatter>,
    /// "miter", "bevel" or "round"; the miter angle shows for a miter join.
    pub join: Option<&'static str>,
    pub miter: Option<f64>,
    /// Lines and vectors: their start and end points' caps show.
    pub open_paths: bool,
    pub start_cap: Option<&'static str>,
    pub end_cap: Option<&'static str>,
    /// The menus' choices: [id, label].
    pub caps: Vec<[&'static str; 2]>,
    pub dash_caps: Vec<[&'static str; 2]>,
    pub profiles: Vec<[&'static str; 2]>,
    pub brushes: Vec<[&'static str; 2]>,
}

/// A scatter brush's spacing and scatter (× weight) and jitters (percent).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scatter {
    pub spacing: f64,
    pub scatter: f64,
    pub size_jitter: f64,
    pub rotation_jitter: f64,
}

fn align_id(a: StrokeAlign) -> &'static str {
    match a {
        StrokeAlign::Inside => "inside",
        StrokeAlign::Center => "center",
        StrokeAlign::Outside => "outside",
    }
}

fn cap_id(c: StrokeCap) -> &'static str {
    match c {
        StrokeCap::None => "none",
        StrokeCap::Round => "round",
        StrokeCap::Square => "square",
        StrokeCap::LineArrow => "lineArrow",
        StrokeCap::TriangleArrow => "triangleArrow",
        StrokeCap::ReversedTriangle => "reversedTriangle",
        StrokeCap::CircleFilled => "circleFilled",
        StrokeCap::DiamondFilled => "diamondFilled",
    }
}

fn join_id(j: StrokeJoin) -> &'static str {
    match j {
        StrokeJoin::Miter => "miter",
        StrokeJoin::Bevel => "bevel",
        StrokeJoin::Round => "round",
    }
}

/// The first dash and gap of a pattern (a lone value is both).
fn first_pair(dashes: &[f64]) -> [f64; 2] {
    let dash = dashes.first().copied().unwrap_or(4.0);
    [dash, dashes.get(1).copied().unwrap_or(dash)]
}

/// Dash pattern `dashes` with its first dash (`i` 0) or gap (`i` 1) set to `v`; a lone value is
/// written out as a pair first (FigCraft's `set_dash`).
fn set_dash(dashes: &[f64], i: usize, v: f64) -> Vec<f64> {
    let mut d = if dashes.is_empty() { vec![4.0] } else { dashes.to_vec() };
    if d.len() % 2 == 1 {
        d = d.repeat(2);
    }
    if let Some(x) = d.get_mut(i) {
        *x = v.max(0.0);
    }
    d
}

/// The Dashes field's text as a pattern: numbers of 0 or more separated by commas.
fn parse_dashes(text: &str) -> Option<Vec<f64>> {
    let number = |s: &str| s.parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0);
    let values = text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(number).collect::<Option<Vec<f64>>>()?;
    (!values.is_empty()).then_some(values)
}

/// FigCraft's `fmt_num`: up to two decimals, no trailing zeros.
fn fmt_num(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if r == 0.0 { "0".into() } else { r.to_string() }
}

fn advanced(doc: &Document, sel: &[NodeId]) -> Advanced {
    let st = common(doc, sel, |n| n.stroke.clone());
    let dashes = st.as_ref().map(|s| s.dashes.clone()).unwrap_or_default();
    let brush = st.as_ref().map(|s| s.brush.as_ref().and_then(|b| preset(&b.preset)).map_or_else(|| "None".to_string(), |p| p.label.to_string()));
    let scatter = st
        .as_ref()
        .and_then(|s| s.brush.as_ref())
        .filter(|b| preset(&b.preset).is_some_and(|p| p.kind == BrushKind::Scatter))
        .map(|b| Scatter { spacing: b.spacing, scatter: b.scatter, size_jitter: b.size_jitter * 100.0, rotation_jitter: b.rotation_jitter * 100.0 });
    let join = st.as_ref().map(|s| s.join);
    Advanced {
        dash_text: dashes.iter().map(|v| fmt_num(*v)).collect::<Vec<_>>().join(", "),
        dash: first_pair(&dashes),
        dash_cap: st.as_ref().and_then(|s| {
            let [a, b] = s.band_caps().map(StrokeCap::shape);
            (a == b).then_some(cap_id(a))
        }),
        dashes,
        profile: st.as_ref().map(|s| s.profile().map_or("Uniform", |p| p.preset().map_or("Custom", WidthPreset::label)).to_string()),
        can_flip: st.as_ref().is_some_and(|s| s.profile().is_some()),
        brush,
        scatter,
        join: join.map(join_id),
        miter: st.as_ref().filter(|s| s.join == StrokeJoin::Miter).map(|s| (s.miter_angle() * 100.0).round() / 100.0),
        open_paths: sel.iter().filter_map(|i| doc.node(*i)).all(|n| matches!(n.kind, NodeKind::Line | NodeKind::Vector { .. })),
        start_cap: st.as_ref().map(|s| cap_id(s.cap_start)),
        end_cap: st.as_ref().map(|s| cap_id(s.cap_end)),
        caps: StrokeCap::ALL.iter().map(|c| [cap_id(*c), c.label()]).collect(),
        dash_caps: StrokeCap::DASH.iter().map(|c| [cap_id(*c), c.label()]).collect(),
        profiles: WidthPreset::ALL.iter().map(|p| [p.id(), p.label()]).collect(),
        brushes: PRESETS.iter().map(|p| [p.id, p.label]).collect(),
    }
}

/// The section for the selection, or `None` when FigCraft shows none.
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Stroke> {
    let list = paints::list(b, doc, sel, false);
    let settings = (!list.empty).then(|| Settings {
        weight: common(doc, sel, |n| n.stroke.weight),
        align: common(doc, sel, |n| align_id(n.stroke.align)),
        sided: sel.iter().filter_map(|i| doc.node(*i)).all(|n| n.kind.is_frame_like() || matches!(n.kind, NodeKind::Rectangle)),
        sides: common(doc, sel, |n| n.stroke.sides).flatten(),
        advanced: advanced(doc, sel),
    });
    Some(Stroke { paints: list, settings })
}

/// The scatter brush field `key` of `b` set to `v` (FigCraft's `brush_row`).
fn with_brush(s: &StrokeProps, key: &str, v: f64) -> Option<Value> {
    let mut nb = s.brush.clone()?;
    match key {
        "brushSpacing" => nb.spacing = v,
        "brushScatter" => nb.scatter = v,
        "brushSizeJitter" => nb.size_jitter = v / 100.0,
        "brushRotationJitter" => nb.rotation_jitter = v / 100.0,
        _ => return None,
    }
    serde_json::to_value(nb.sanitized()).ok()
}

/// A number field's value on one layer (its key without the `stroke.` prefix), for relative edits on
/// a mixed selection.
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let s = &n.stroke;
    let b = s.brush.as_ref();
    Some(match key {
        "weight" => s.weight,
        "dash" => first_pair(&s.dashes)[0],
        "gap" => first_pair(&s.dashes)[1],
        "miter" => (s.miter_angle() * 100.0).round() / 100.0,
        "brushSpacing" => b?.spacing,
        "brushScatter" => b?.scatter,
        "brushSizeJitter" => b?.size_jitter * 100.0,
        "brushRotationJitter" => b?.rotation_jitter * 100.0,
        k => {
            let i: usize = k.strip_prefix("side.")?.parse().ok()?;
            s.sides.map_or(Some(s.weight), |x| x.get(i).copied())?
        }
    })
}

/// The command a number field runs to set `v` (the engine's value) on `ids`; `None`: `node.set`
/// with the key as the property.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let set = |props: Value| Some(("node.set".to_string(), json!({ "ids": ids, "props": props })));
    // Fields that rewrite a list or a brush start from the first layer's, as FigCraft's do from
    // the settings the layers share.
    let first = || ids.as_array()?.first().and_then(figcraft_engine::params::id_of).and_then(|i| doc.node(i));
    match key {
        "weight" => set(json!({ "strokeWeight": v.max(0.0) })),
        "miter" => set(json!({ "miterAngle": v })),
        "dash" | "gap" => set(json!({ "dashes": set_dash(&first()?.stroke.dashes, usize::from(key == "gap"), v) })),
        k if k.starts_with("brush") => set(json!({ "brush": with_brush(&first()?.stroke, k, v)? })),
        k => {
            let i: usize = k.strip_prefix("side.")?.parse().ok()?;
            let mut props = serde_json::Map::new();
            props.insert((*STROKE_SIDES.get(i)?).to_string(), json!(v.max(0.0)));
            set(Value::Object(props))
        }
    }
}

fn ids_of(params: &Value) -> Vec<NodeId> {
    params["ids"].as_array().map(|a| a.iter().filter_map(figcraft_engine::params::id_of).collect()).unwrap_or_default()
}

/// The Individual strokes menu (FigCraft's `paints` strokes row): All, one side at the weight, or
/// Custom (every side at it).
fn sides(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = ids_of(params);
    let w = b.session.doc().ok().and_then(|d| common(d, &ids, |n| n.stroke.weight)).unwrap_or(1.0);
    let v = match params["side"].as_str().unwrap_or_default() {
        "top" => json!([w, 0.0, 0.0, 0.0]),
        "right" => json!([0.0, w, 0.0, 0.0]),
        "bottom" => json!([0.0, 0.0, w, 0.0]),
        "left" => json!([0.0, 0.0, 0.0, w]),
        "custom" => json!([w, w, w, w]),
        _ => Value::Null,
    };
    b.run("node.set", &json!({ "ids": params["ids"], "props": { "strokeSides": v } }))
}

/// The Stroke style menu (FigCraft's `dash_settings`): Solid clears the pattern; Dash sets the first
/// pair (the weight × 4 when there was none); Custom sets it only when the stroke was solid.
fn dash_style(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = ids_of(params);
    let st = b.session.doc().ok().and_then(|d| common(d, &ids, |n| n.stroke.clone()));
    let weight = st.as_ref().map_or(1.0, |s| s.weight).max(1.0);
    let pattern = st.as_ref().map(|s| s.dashes.clone()).filter(|d| !d.is_empty());
    let a_pair = pattern.as_deref().map_or([weight * 4.0; 2], first_pair);
    let dashes = match params["style"].as_str().unwrap_or_default() {
        "solid" => json!([]),
        "dash" => json!(a_pair),
        _ if pattern.is_none() => json!(a_pair),
        _ => return Ok(Value::Null),
    };
    b.run("node.set", &json!({ "ids": params["ids"], "props": { "dashes": dashes } }))
}

/// The Dashes field typed (FigCraft's `dash_settings` Custom list).
fn dashes(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let list = parse_dashes(params["text"].as_str().unwrap_or_default()).ok_or("Dashes take numbers separated by commas")?;
    b.run("node.set", &json!({ "ids": params["ids"], "props": { "dashes": list } }))
}

/// Flip the width profile: it runs from the other end of the path (FigCraft's `width_profile_row`).
fn flip_profile(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = ids_of(params);
    let Some(p) = b.session.doc().ok().and_then(|d| common(d, &ids, |n| n.stroke.profile().cloned())).flatten() else { return Ok(Value::Null) };
    let pts: Vec<Value> = p.points.iter().rev().map(|q| figcraft_engine::cmd::props::width_point_json(&WidthPoint { t: 1.0 - q.t, ..*q })).collect();
    b.run("stroke.widthProfile", &json!({ "ids": params["ids"], "points": pts }))
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "sides" => sides(b, params),
        "dashStyle" => dash_style(b, params),
        "dashes" => dashes(b, params),
        "flipProfile" => flip_profile(b, params),
        _ => Err(format!("stroke: unknown action {name}")),
    }
}
