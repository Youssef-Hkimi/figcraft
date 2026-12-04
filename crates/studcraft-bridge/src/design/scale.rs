//! The Scale tool's section (K), ported from FigCraft's `crates/ui-egui/src/panels/scale_panel.rs`:
//! scale the selection by a factor or to a width or height, around an anchor point (the engine's
//! `tool.scaleAnchor`, which the canvas handles scale about too). Every edit is `transform.scale`,
//! so strokes, effects, corner radii and text scale with the layers.

use figcraft_doc::{Document, Node, NodeId};
use figcraft_geom::Rect;
use serde::Serialize;
use serde_json::{Value, json};

use crate::Bridge;

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scale {
    /// The section shows: the selection has a size. False while the tool is on with nothing
    /// selected (FigCraft's `note_no_selection`): nothing shows, and a selection made after that
    /// isn't the tool being chosen, so the factor field doesn't take the keyboard then.
    pub shown: bool,
    /// The selection's width and height on the page.
    pub width: f64,
    pub height: f64,
    /// The point that stays put (`tl`, `t`, `tr`, `l`, `c`, `r`, `bl`, `b`, `br`). The fields'
    /// keys carry it: `scale.w.<anchor>`, `scale.h.<anchor>`, `scale.k.<anchor>`.
    pub anchor: &'static str,
}

/// FigCraft: `scale_panel.rs` `section` (and `note_no_selection` when nothing has a size).
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Scale> {
    let anchor = figcraft_engine::tools::anchor_name(b.session.tool.scale_anchor);
    let round = |v: f64| (v * 100.0).round() / 100.0;
    Some(match doc.bounds_of(sel) {
        Some(r) => Scale { shown: true, width: round(r.width()), height: round(r.height()), anchor },
        None => Scale { anchor, ..Scale::default() },
    })
}

/// The factor (clamped to 0.01–100) and pivot for scaling `b` by `k` around `anchor`; `None` when
/// nothing would change or `k` isn't a usable number. FigCraft: `scale_about`.
fn scale_about(b: Rect, anchor: (u8, u8), k: f64) -> Option<(f64, f64, f64)> {
    let k = Some(k).filter(|k| k.is_finite() && *k > 0.0 && (*k - 1.0).abs() > 1e-9)?.clamp(0.01, 100.0);
    let (ax, ay) = (f64::from(anchor.0.min(2)) / 2.0, f64::from(anchor.1.min(2)) / 2.0);
    Some((k, b.x0 + b.width() * ax, b.y0 + b.height() * ay))
}

/// The section's fields are never Mixed: they show the selection as one.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// W and H (`w.<anchor>`, `h.<anchor>`): scale so the selection is `v` wide or high; the factor
/// (`k.<anchor>`, which always shows 1): scale by `v`. Around the anchor, from the layers as they
/// are now, so a scrub of W or H scales live. When nothing would change, a command that changes
/// nothing (reading the anchor). FigCraft: `section`'s fields and `transform.scale` run.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let sel: Vec<NodeId> = ids.as_array().map_or(&[][..], Vec::as_slice).iter().filter_map(figcraft_engine::params::id_of).collect();
    let (field, anchor) = key.split_once('.').unwrap_or((key, "c"));
    let anchor = figcraft_engine::tools::anchor_of(anchor).unwrap_or((1, 1));
    let scale = doc.bounds_of(&sel).and_then(|b| {
        let k = match field {
            "w" if b.width() > 1e-9 => v / b.width(),
            "h" if b.height() > 1e-9 => v / b.height(),
            "k" => v,
            _ => return None,
        };
        scale_about(b, anchor, k)
    });
    Some(match scale {
        Some((k, cx, cy)) => ("transform.scale".into(), json!({"ids": ids, "factor": k, "cx": cx, "cy": cy})),
        None => ("tool.scaleAnchor".into(), json!({})),
    })
}

/// The anchor and leaving the tool are engine commands the interface runs itself
/// (`tool.scaleAnchor`, `tool.set`).
pub(crate) fn act(_b: &mut Bridge, name: &str, _params: &Value) -> Result<Value, String> {
    Err(format!("scale: unknown action {name}"))
}
