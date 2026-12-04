//! The selected points' section while a vector is edited, ported from FigCraft's `crates/ui-egui/
//! src/panels/vector_panel.rs` `points`: alignment, the points' position and dimensions (their
//! box), corner radius, handle mirroring and the stroke's cap and join at them; or, with the
//! Variable width tool, the selected width point (in place of the layer's position and dimensions).
//! Every edit is a `vector.edit.*` command on the selected points.

use figcraft_doc::{Document, HandleMirroring, Node, NodeId, StrokeCap, StrokeJoin};
use figcraft_engine::vectoredit::{self, VTool, VectorEdit};
use serde::Serialize;
use serde_json::{Value, json};

use super::field_math::{self, Rel, Typed};
use crate::Bridge;

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Points {
    /// "Point", "Points" or, with the Variable width tool, "Width point".
    pub title: &'static str,
    /// The Variable width tool is on: `width` shows in place of the points' fields.
    pub width_tool: bool,
    /// The selected width point (`None` with the tool on: "Drag the stroke to add a width point").
    pub width: Option<WidthPoint>,
    /// Points selected in every edited layer (the engine's count): alignment shows from one point,
    /// distribute from three.
    pub count: usize,
    /// No point of the edited layer is selected: a note shows in place of the fields.
    pub empty: bool,
    /// The selected points' position in the layer's parent (`None`: Mixed).
    pub x: Option<f64>,
    pub y: Option<f64>,
    /// The selected points' box, from two points of the edited layer.
    pub size: Option<Size>,
    pub radius: Option<f64>,
    /// `none`, `angle` or `angleAndLength` (`None`: Mixed).
    pub mirroring: Option<&'static str>,
    /// The points' own stroke cap and join: a key from `caps` and `joins`, `layer` for the layer's
    /// own ("Same as layer"); `None`: Mixed.
    pub cap: Option<String>,
    pub join: Option<String>,
    /// The menus, as `[key, label]`.
    pub mirrorings: Vec<(&'static str, &'static str)>,
    pub caps: Vec<(String, &'static str)>,
    pub joins: Vec<(String, &'static str)>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// The Variable width tool's selected width point. Its fields' keys carry its index:
/// `points.t.<index>` (where it is along the path, in percent), `points.width.<index>`,
/// `points.left.<index>`, `points.right.<index>` (each side's reach from the centre line).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WidthPoint {
    pub index: usize,
    pub t: f64,
    pub width: f64,
    pub left: f64,
    pub right: f64,
}

fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// The value every item shares, if they all share one. FigCraft: `same`.
fn same<T: PartialEq>(mut it: impl Iterator<Item = T>) -> Option<T> {
    let first = it.next()?;
    it.all(|x| x == first).then_some(first)
}

/// The engine's name of a value (`lineArrow`, `miter`).
fn key_of<T: Serialize>(v: T) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default()
}

fn mirroring_label(m: HandleMirroring) -> &'static str {
    match m {
        HandleMirroring::None => "No mirroring",
        HandleMirroring::Angle => "Mirror angle",
        HandleMirroring::AngleAndLength => "Mirror angle and length",
    }
}

/// FigCraft: `stroke.rs` `join_label`.
fn join_label(j: StrokeJoin) -> &'static str {
    match j {
        StrokeJoin::Miter => "Miter",
        StrokeJoin::Bevel => "Bevel",
        StrokeJoin::Round => "Round",
    }
}

/// FigCraft: `vector_panel.rs` `points` (and `width_point` with the Variable width tool).
pub(crate) fn section(b: &Bridge, doc: &Document, _sel: &[NodeId]) -> Option<Points> {
    let ve = b.session.ds().ok()?.vector_edit.as_ref()?;
    if ve.tool == VTool::Width {
        return Some(Points { title: "Width point", width_tool: true, width: width_point(doc, ve), ..Points::default() });
    }
    let net = vectoredit::network(doc, ve.id)?;
    let pts = vectoredit::selected_points(net, ve);
    let mut p = Points {
        title: if pts.len() > 1 { "Points" } else { "Point" },
        count: vectoredit::transform::edit_point_count(doc, ve),
        empty: pts.is_empty(),
        ..Points::default()
    };
    if pts.is_empty() {
        return Some(p);
    }
    // The value the selected points share (within 1e-6), or none: Mixed.
    let parent_pts = vectoredit::selected_parent_points(doc, ve);
    let shared = |axis: fn(&figcraft_geom::Point) -> f64| {
        let first = parent_pts.first().map(axis)?;
        parent_pts.iter().all(|p| (axis(p) - first).abs() < 1e-6).then(|| round(first))
    };
    p.x = shared(|p| p.x);
    p.y = shared(|p| p.y);
    p.size =
        vectoredit::transform::point_box(doc, ve).filter(|b| b.points.len() > 1).map(|b| Size { width: round(b.width), height: round(b.height) });
    let vertex = |v: &usize| net.vertices.get(*v).copied();
    p.radius = same(pts.iter().map(|v| vertex(v).map(|x| x.radius))).flatten().map(round);
    p.mirroring = same(pts.iter().map(|v| net.mirroring(*v))).map(HandleMirroring::id);
    // A point's own cap and join (`Some(None)`: the layer's; `None`: mixed).
    let own = |set: Option<Option<String>>| set.map(|o| o.unwrap_or_else(|| "layer".to_string()));
    p.cap = own(same(pts.iter().map(|v| vertex(v).map(|x| x.cap))).flatten().map(|c| c.map(key_of)));
    p.join = own(same(pts.iter().map(|v| vertex(v).map(|x| x.join))).flatten().map(|j| j.map(key_of)));
    p.mirrorings =
        [HandleMirroring::None, HandleMirroring::Angle, HandleMirroring::AngleAndLength].into_iter().map(|m| (m.id(), mirroring_label(m))).collect();
    let layer = ("layer".to_string(), "Same as layer");
    p.caps = std::iter::once(layer.clone()).chain(StrokeCap::ALL.into_iter().map(|c| (key_of(c), c.label()))).collect();
    p.joins = std::iter::once(layer).chain(StrokeJoin::ALL.into_iter().map(|j| (key_of(j), join_label(j)))).collect();
    Some(p)
}

/// The Variable width tool's selected width point: where it is along the path and its width.
/// FigCraft: `width_point`.
fn width_point(doc: &Document, ve: &VectorEdit) -> Option<WidthPoint> {
    let stroke = doc.node(ve.id).map(|n| &n.stroke)?;
    let i = ve.width_point?;
    let p = *stroke.profile()?.points.get(i)?;
    let weight = stroke.weight;
    let (l, r) = p.sides();
    Some(WidthPoint {
        index: i,
        t: round(p.t * 100.0),
        width: round(p.scale * weight),
        left: round(l * weight / 2.0),
        right: round(r * weight / 2.0),
    })
}

/// Points' fields aren't per layer: a relative edit of Mixed X or Y goes through `act`.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// The command a points' field runs to set `v`. FigCraft: `points`' and `width_point`'s
/// `point_field` calls.
pub(crate) fn command(_doc: &Document, key: &str, _ids: &Value, v: f64) -> Option<(String, Value)> {
    let (field, index) = key.split_once('.').map_or((key, None), |(f, i)| (f, i.parse::<usize>().ok()));
    let (cmd, params) = match (field, index) {
        ("x" | "y", _) => ("vector.edit.position", json!({ field: v })),
        ("w", _) => ("vector.edit.resize", json!({"width": v.max(0.0)})),
        ("h", _) => ("vector.edit.resize", json!({"height": v.max(0.0)})),
        ("radius", _) => ("vector.edit.cornerRadius", json!({"radius": v.max(0.0)})),
        ("t", Some(i)) => ("vector.edit.widthPoint", json!({"index": i, "t": v})),
        ("width", Some(i)) => ("vector.edit.widthPoint", json!({"index": i, "width": v.max(0.0)})),
        ("left" | "right", Some(i)) => ("vector.edit.widthPoint", json!({"index": i, "side": field, "width": v.max(0.0)})),
        // Not a field of this section (the engine refuses it as an unknown property).
        _ => return None,
    };
    Some((cmd.to_string(), params))
}

/// `position {axis, text}` or `position {axis, steps, big}`: X or Y edited while they show Mixed.
/// A value sets every selected point's own coordinate; a relative edit (`+10`, `*2`, an arrow
/// key's step) applies to each point's own. FigCraft: `point_edit`.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    if name != "position" {
        return Err(format!("points: unknown action {name}"));
    }
    let axis = match params["axis"].as_str() {
        Some(a @ ("x" | "y")) => a,
        _ => return Err("points: axis is x or y".into()),
    };
    let typed = match (params["text"].as_str(), params["steps"].as_f64()) {
        (Some(text), _) => field_math::parse(text, false),
        (None, Some(steps)) => Some(Typed::Rel(Rel::Add(steps * if params["big"].as_bool() == Some(true) { 10.0 } else { 1.0 }))),
        (None, None) => None,
    };
    let edit = match typed {
        None => return Ok(Value::Null),
        Some(Typed::Value(v)) => json!(v),
        Some(Typed::Rel(Rel::Add(n))) => json!({"add": n}),
        Some(Typed::Rel(Rel::Mul(n))) => json!({"mul": n}),
        Some(Typed::Rel(Rel::Div(n))) => json!({"div": n}),
    };
    b.run("vector.edit.position", &json!({ axis: edit }))
}
