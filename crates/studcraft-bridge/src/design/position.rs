//! The Position section, ported from FigCraft's `panels/right.rs` (`position`, `position_values`,
//! `align_row`, `position_row`, `rotation_row`, `constraints_row`): alignment (and distribute and
//! tidy for three or more layers), X and Y in the layer's frame, absolute position in an auto
//! layout frame, rotation on the page, and constraints in a frame that places by them.

use figcraft_doc::{Document, Node, NodeId};
use figcraft_engine::components::{inside_instance, owning_instance};
use serde::Serialize;

use super::common;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Position {
    /// Layers in an instance take their place from the main component: the section is greyed.
    pub nested: bool,
    /// A selected layer is an instance or in one.
    pub in_instance: bool,
    pub can_align: bool,
    /// Why alignment is off, when it is.
    pub align_why: Option<&'static str>,
    /// Distribute (and tidy up) show from three layers.
    pub distribute: bool,
    pub can_tidy: bool,
    /// `None`: Mixed.
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub rotation: Option<f64>,
    /// Every selected layer is in an auto layout frame: the absolute-position toggle shows.
    pub parent_auto_layout: bool,
    pub absolute: Option<bool>,
    /// Every selected layer is in a frame placing it by constraints: the constraints show.
    pub in_frame: bool,
    /// The horizontal and vertical constraints ("left", "leftRight"…), `None`: Mixed.
    pub horizontal: Option<String>,
    pub vertical: Option<String>,
}

/// What the X field shows of a layer: in its frame's space (groups have none of their own).
pub(crate) fn x_of(doc: &Document, n: &Node) -> f64 {
    (doc.frame_relative(n.id).as_coeffs()[4] * 100.0).round() / 100.0
}

pub(crate) fn y_of(doc: &Document, n: &Node) -> f64 {
    (doc.frame_relative(n.id).as_coeffs()[5] * 100.0).round() / 100.0
}

/// The layer's rotation on the page (its own angle plus its parents').
pub(crate) fn rot_of(doc: &Document, n: &Node) -> f64 {
    (figcraft_geom::rotation_degrees(doc.world_transform(n.id)) * 100.0).round() / 100.0
}

/// A constraint as the engine's `node.set` names it ("LeftRight" → "leftRight").
fn camel(debug: String) -> String {
    let mut c = debug.chars();
    c.next().map(|f| f.to_lowercase().chain(c).collect()).unwrap_or_default()
}

pub(crate) fn section(doc: &Document, sel: &[NodeId]) -> Position {
    let parent = |n: &Node| n.parent.and_then(|p| doc.node(p));
    let can_align = figcraft_engine::cmd::arrange::can_align(doc, sel);
    let blocked = figcraft_engine::cmd::arrange::align_blocked_by_auto_layout(doc, sel);
    let align_why = (!can_align).then_some(if blocked {
        "A layer in an auto layout frame is placed by its frame"
    } else {
        "A layer on its own aligns to its frame: select more layers, or one in a frame"
    });
    let constraints = common(doc, sel, |n| n.constraints);
    Position {
        nested: sel.iter().any(|i| inside_instance(doc, *i)),
        in_instance: sel.iter().any(|i| owning_instance(doc, *i).is_some()),
        can_align,
        align_why,
        distribute: sel.len() > 2,
        can_tidy: sel.len() > 2 && figcraft_engine::tidy::can_tidy(doc, sel),
        x: common(doc, sel, |n| x_of(doc, n)),
        y: common(doc, sel, |n| y_of(doc, n)),
        rotation: common(doc, sel, |n| rot_of(doc, n)),
        parent_auto_layout: sel.iter().all(|i| doc.node(*i).and_then(parent).is_some_and(|p| p.layout.is_some())),
        absolute: common(doc, sel, |n| n.child_layout.absolute),
        in_frame: sel.iter().all(|i| {
            doc.node(*i).is_some_and(|n| parent(n).is_some_and(|p| p.kind.is_frame_like() && (p.layout.is_none() || n.child_layout.absolute)))
        }),
        horizontal: constraints.map(|c| camel(format!("{:?}", c.horizontal))),
        vertical: constraints.map(|c| camel(format!("{:?}", c.vertical))),
    }
}
