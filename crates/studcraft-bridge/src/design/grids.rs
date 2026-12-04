//! The design panel's Layout grid section, ported from FigCraft's `crates/ui-egui/src/panels/right/
//! effects.rs` (`grids`, `grid_label`, `auto_count`, `grids_with`, `grid_settings`): a frame's grid
//! list (the last first) with its applied grid style, each grid's type, visibility and removal, and
//! its settings (size; count, type, width or height, margin or offset and gutter; colour). The panel
//! builds the new list and sets it with `node.set`, as FigCraft's does; adding, removing and moving
//! a grid are the engine's `grid.add`, `grid.remove` and `grid.move`.

use figcraft_doc::{Document, GridAlign, GridKind, LayoutGrid, Node, NodeId};
use figcraft_engine::params::id_of;
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use crate::Bridge;

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grids {
    /// No grid, or the layers' lists differ: the title dims.
    pub empty: bool,
    /// The grid style every layer links to: its name (`None`: none, or they differ).
    pub style: Option<String>,
    /// The layers' common list, in the document's order (the panel lists the last first; `None`:
    /// the lists differ and no rows show).
    pub list: Option<Vec<Grid>>,
}

/// One layout grid's row and settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Grid {
    /// Its name in the row ("Grid (10)", "5 columns", "Auto rows").
    pub label: String,
    pub kind: GridKind,
    pub visible: bool,
    pub align: GridAlign,
    /// Columns and rows: how many (`None`: Auto, as many fixed-size ones as fit).
    pub count: Option<f64>,
    pub size: f64,
    pub gutter: f64,
    pub offset: f64,
    /// The colour as `RRGGBB`, and its alpha in percent.
    pub hex: String,
    pub alpha: f64,
}

/// FigCraft: panels/right/effects.rs `auto_count`: fixed-size columns or rows counted Auto.
fn auto_count(g: &LayoutGrid) -> bool {
    g.count == 0 && g.align != GridAlign::Stretch
}

/// FigCraft: panels/right/effects.rs `grid_label` (English plurals of `{n} columns` and `{n} rows`).
fn grid_label(g: &LayoutGrid) -> String {
    let n = g.count.max(1);
    match g.kind {
        GridKind::Grid => format!("Grid ({})", g.size),
        GridKind::Columns if auto_count(g) => "Auto columns".into(),
        GridKind::Rows if auto_count(g) => "Auto rows".into(),
        GridKind::Columns if n == 1 => "1 column".into(),
        GridKind::Rows if n == 1 => "1 row".into(),
        GridKind::Columns => format!("{n} columns"),
        GridKind::Rows => format!("{n} rows"),
    }
}

fn grid(g: &LayoutGrid) -> Grid {
    Grid {
        label: grid_label(g),
        kind: g.kind,
        visible: g.visible,
        align: g.align,
        // 0 is Auto for fixed-size columns (rows); a stretched grid has at least one.
        count: (!auto_count(g)).then(|| f64::from(g.count.max(1))),
        size: g.size,
        gutter: g.gutter,
        offset: g.offset,
        hex: g.color.to_hex(),
        alpha: (f64::from(g.color.a) * 100.0).round(),
    }
}

/// FigCraft: panels/right/effects.rs `grids` (shown when every layer is a frame).
pub(crate) fn section(_b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Grids> {
    let list = common(doc, sel, |n| n.grids.clone());
    let style = common(doc, sel, |n| n.styles.grid.clone())
        .flatten()
        .map(|id| doc.style(&id).map_or_else(|| "Missing style".to_string(), |st| st.name.clone()));
    Some(Grids { empty: list.as_ref().is_none_or(Vec::is_empty), style, list: list.map(|l| l.iter().map(grid).collect()) })
}

/// FigCraft: panels/right/effects.rs `grids_with`: `list` with grid `i` changed by `f`.
fn grids_with(list: &[LayoutGrid], i: usize, f: impl FnOnce(&mut LayoutGrid)) -> Vec<LayoutGrid> {
    let mut gs = list.to_vec();
    if let Some(g) = gs.get_mut(i) {
        f(g);
    }
    gs
}

fn ids_of(v: &Value) -> Vec<NodeId> {
    v.as_array().map(|a| a.iter().filter_map(id_of).collect()).unwrap_or_default()
}

/// `node.set` of the layers' common list with grid `i` changed by `f`; `None` when the layers'
/// lists differ (the panel shows no rows then).
fn set_with(doc: &Document, ids: &Value, i: usize, f: impl FnOnce(&mut LayoutGrid)) -> Option<Value> {
    let list = common(doc, &ids_of(ids), |n| n.grids.clone())?;
    let grids = serde_json::to_value(grids_with(&list, i, f)).ok()?;
    Some(json!({ "ids": ids, "props": { "grids": grids } }))
}

/// A number field's key (without the `grids.` prefix): `<index>.<size|count|gutter|offset|alpha>`.
fn field_of(key: &str) -> Option<(usize, &str)> {
    let (i, name) = key.split_once('.')?;
    Some((i.parse().ok()?, name))
}

/// A number field's value on one layer (its key without the `grids.` prefix), for relative edits on
/// a mixed selection: none, as FigCraft's grid fields are settled ones (`Edit::settled`); the list
/// is common to every layer, so a field only lacks a value when it shows Auto.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// The command a number field runs to set `v` (the engine's value) on `ids`: FigCraft's
/// `grid_settings` fields, each a new list through `node.set`.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let (i, name) = field_of(key)?;
    let params = match name {
        "size" => set_with(doc, ids, i, |x| x.size = v.max(1.0)),
        "offset" => set_with(doc, ids, i, |x| x.offset = v.max(0.0)),
        "gutter" => set_with(doc, ids, i, |x| x.gutter = v.max(0.0)),
        // A stretched grid has at least one band, so 0 (Auto) isn't a count it can take.
        "count" => set_with(doc, ids, i, |x| {
            let (lo, hi) = if x.align == GridAlign::Stretch { (1.0, 1000.0) } else { (0.0, 1000.0) };
            x.count = v.round().clamp(lo, hi) as u32;
        }),
        "alpha" => set_with(doc, ids, i, |x| x.color = x.color.with_alpha(v.clamp(0.0, 1.0) as f32)),
        _ => None,
    };
    // Lists that differ have no rows to edit: nothing changes.
    Some(("node.set".into(), params.unwrap_or_else(|| json!({ "ids": ids, "props": {} }))))
}

/// A button, menu or other edit the section ports from FigCraft's panel (`{ids, index, …}`):
/// `kind` (a fresh grid of a type), `toggle` (show or hide), `align` (the bands' type) and `hex`
/// (the colour, keeping its alpha).
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let i = params.get("index").and_then(Value::as_u64).map(|i| i as usize).ok_or("grids: `index` must be a number")?;
    let text = |k: &str| params.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    let set = match name {
        "kind" => {
            let fresh = match text("kind").as_str() {
                "grid" => LayoutGrid::default(),
                "columns" => LayoutGrid::columns(),
                "rows" => LayoutGrid::rows(),
                k => return Err(format!("grids: unknown kind {k}")),
            };
            set_with(doc, &ids, i, |x| *x = fresh)
        }
        "toggle" => set_with(doc, &ids, i, |x| x.visible = !x.visible),
        "align" => {
            let a = match text("align").as_str() {
                "stretch" => GridAlign::Stretch,
                "min" => GridAlign::Min,
                "center" => GridAlign::Center,
                "max" => GridAlign::Max,
                a => return Err(format!("grids: unknown alignment {a}")),
            };
            set_with(doc, &ids, i, |x| {
                x.align = a;
                // Fixed-size columns need a size of their own.
                if a != GridAlign::Stretch && !(x.size.is_finite() && x.size > 0.0) {
                    x.size = 60.0;
                }
                if a == GridAlign::Stretch {
                    x.count = x.count.max(1);
                }
            })
        }
        "hex" => {
            // A hex or colour name that doesn't read as a colour changes nothing.
            let Some(c) = figcraft_color::Color::from_hex_or_name(text("hex").trim()) else { return Ok(Value::Null) };
            set_with(doc, &ids, i, |x| x.color = c.with_alpha(x.color.a))
        }
        _ => return Err(format!("grids: unknown action {name}")),
    };
    match set {
        Some(p) => b.run("node.set", &p),
        None => Ok(Value::Null),
    }
}
