//! The design panel's shape section: the selected ellipses' arc (start, sweep and ratio, the same
//! values the canvas arc handles drag) or the selected polygons' and stars' point count and the
//! stars' ratio. Ported from FigCraft's `crates/ui-egui/src/panels/right.rs` (`arc_section`,
//! `points_section`).

use std::f64::consts::TAU;

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde::Serialize;
use serde_json::{Value, json};

use super::appearance::{Bound, bound};
use crate::Bridge;

/// The arc rows (`None` values: Mixed).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Arc {
    /// Degrees, 0 to 360.
    pub start: Option<f64>,
    /// A share of a full turn in percent (negative: the other way).
    pub sweep: Option<f64>,
    /// The inner radius in percent.
    pub ratio: Option<f64>,
    /// The number variables the fields are bound to.
    pub start_bound: Option<Bound>,
    pub sweep_bound: Option<Bound>,
    pub ratio_bound: Option<Bound>,
}

/// The point rows (`None` values: Mixed).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Points {
    /// "Star" when every layer is a star, else "Polygon".
    pub title: &'static str,
    pub count: Option<f64>,
    /// Every layer is a star: the ratio (the inner radius as a share of the outer one, percent).
    pub stars: bool,
    pub ratio: Option<f64>,
}

/// What the section shows: the arc or the points (never both).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    pub arc: Option<Arc>,
    pub points: Option<Points>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// An ellipse's arc as its fields show it: start (degrees), sweep and ratio (percent).
fn arc_of(n: &Node) -> Option<[f64; 3]> {
    match n.kind {
        NodeKind::Ellipse { start, sweep, inner } => {
            Some([round2(start.to_degrees().rem_euclid(360.0)), round2(sweep / TAU * 100.0), round2(inner * 100.0)])
        }
        _ => None,
    }
}

/// A polygon's or star's count and (a star's) ratio in percent.
fn points_of(n: &Node) -> Option<(f64, Option<f64>)> {
    match n.kind {
        NodeKind::Polygon { count } => Some((f64::from(count), None)),
        NodeKind::Star { count, inner_ratio } => Some((f64::from(count), Some((inner_ratio * 1000.0).round() / 10.0))),
        _ => None,
    }
}

/// The value every one of `values` has, if they agree.
fn same(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    let mut it = values.into_iter();
    let first = it.next()?;
    it.all(|v| (v - first).abs() < 1e-9).then_some(first)
}

// FigCraft: panels/right.rs arc_section
fn arc(doc: &Document, sel: &[NodeId]) -> Option<Arc> {
    let arcs: Vec<[f64; 3]> = sel.iter().filter_map(|i| doc.node(*i).and_then(arc_of)).collect();
    if arcs.is_empty() || arcs.len() != sel.len() {
        return None;
    }
    Some(Arc {
        start: same(arcs.iter().map(|a| a[0])),
        sweep: same(arcs.iter().map(|a| a[1])),
        ratio: same(arcs.iter().map(|a| a[2])),
        start_bound: bound(doc, sel, "arcStart"),
        sweep_bound: bound(doc, sel, "arcSweep"),
        ratio_bound: bound(doc, sel, "arcInner"),
    })
}

// FigCraft: panels/right.rs points_section
fn points(doc: &Document, sel: &[NodeId]) -> Option<Points> {
    let shapes: Vec<(f64, Option<f64>)> = sel.iter().filter_map(|i| doc.node(*i).and_then(points_of)).collect();
    if shapes.is_empty() || shapes.len() != sel.len() {
        return None;
    }
    let stars: Vec<f64> = shapes.iter().filter_map(|s| s.1).collect();
    let all_stars = stars.len() == shapes.len();
    Some(Points { title: if all_stars { "Star" } else { "Polygon" }, count: same(shapes.iter().map(|s| s.0)), stars: all_stars, ratio: same(stars) })
}

/// The section for the selection, or `None` when FigCraft shows none. The arc shows only while
/// no vector is being edited (FigCraft's `design`: `vector_edit_none && arc_section(..) ||
/// points_section(..)`).
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Shape> {
    let editing = b.session.ds().is_ok_and(|ds| ds.vector_edit.is_some());
    if !editing && let Some(a) = arc(doc, sel) {
        return Some(Shape { arc: Some(a), points: None });
    }
    points(doc, sel).map(|p| Shape { arc: None, points: Some(p) })
}

/// A number field's value on one layer, as the field shows it.
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    match key {
        "arcStart" => arc_of(n).map(|a| a[0]),
        "arcSweep" => arc_of(n).map(|a| a[1]),
        "arcInner" => arc_of(n).map(|a| a[2]),
        "pointCount" => points_of(n).map(|p| p.0),
        "innerRadius" => points_of(n).and_then(|p| p.1),
        _ => None,
    }
}

/// The `node.set` setting `v` (as the field shows it) on `ids`, with FigCraft's limits.
// FigCraft: panels/right.rs arc_section, points_section (the `app.field` maps)
pub(crate) fn command(_doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let value = match key {
        "arcStart" => v,
        "arcSweep" => v.clamp(-100.0, 100.0) * 3.6,
        "arcInner" => (v / 100.0).clamp(0.0, 0.99),
        "pointCount" => v.round().clamp(3.0, 120.0),
        "innerRadius" => (v / 100.0).clamp(0.001, 1.0),
        _ => return None,
    };
    let mut props = serde_json::Map::new();
    props.insert(key.to_string(), json!(value));
    Some(("node.set".into(), json!({ "ids": ids, "props": Value::Object(props) })))
}

/// No actions of its own (the fields are number fields).
pub(crate) fn act(_b: &mut Bridge, name: &str, _params: &Value) -> Result<Value, String> {
    Err(format!("shape: unknown action {name}"))
}
