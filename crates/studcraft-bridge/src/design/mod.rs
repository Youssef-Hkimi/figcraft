//! The design panel's model, ported from FigCraft's Design panel (`crates/ui-egui/src/panels/
//! right.rs` `design` and the section modules it calls): which sections show for the selection, in
//! FigCraft's order, with the values they show ("Mixed" as `None`) and what is greyed and why. The
//! interface asks for it when the selection or the document changes and draws it; edits go back
//! as engine commands (`node.set` and the rest FigCraft's panel runs) or number field edits
//! ([`field`]).

mod field;
mod field_math;
pub(crate) mod position;

// One module per section, each owning its model, its number fields' keys (`<module>.<key>`) and
// its actions; the dispatch below is the only shared part.
mod appearance;
mod effects;
mod export;
mod grids;
mod header;
mod layout;
mod modes;
mod page;
mod paints;
mod points;
mod scale;
mod section_node;
mod selection_colors;
mod shape;
mod stroke;
mod typography;

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde::Serialize;
use serde_json::Value;

pub use appearance::Appearance;
pub use effects::Effects;
pub use export::Export;
pub(crate) use field::Scrub;
pub use field::{FieldEdit, How};
pub use grids::Grids;
pub use header::Header;
pub use layout::Layout;
pub use modes::Modes;
pub use page::Page;
pub use paints::Paints;
pub use points::Points;
pub use position::Position;
pub use scale::Scale;
pub use section_node::SectionNode;
pub use selection_colors::SelectionColors;
pub use shape::Shape;
pub use stroke::Stroke;
pub use typography::Typography;

use crate::Bridge;

/// Common value of `f` across `ids` (None when mixed or empty).
pub(crate) fn common<T: PartialEq>(doc: &Document, ids: &[NodeId], f: impl Fn(&Node) -> T) -> Option<T> {
    let mut it = ids.iter().filter_map(|i| doc.node(*i));
    let first = f(it.next()?);
    if it.all(|n| f(n) == first) { Some(first) } else { None }
}

/// What the design panel shows, in FigCraft's order (`None`: the section doesn't show).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Design {
    /// The layers shown (empty: nothing selected, the page's section shows).
    pub ids: Vec<String>,
    pub page: Option<page::Page>,
    pub header: Option<header::Header>,
    pub section_node: Option<section_node::SectionNode>,
    pub scale: Option<scale::Scale>,
    pub points: Option<points::Points>,
    pub layout: Option<layout::Layout>,
    pub shape: Option<shape::Shape>,
    pub appearance: Option<appearance::Appearance>,
    pub modes: Option<modes::Modes>,
    pub typography: Option<typography::Typography>,
    pub fill: Option<paints::Paints>,
    pub stroke: Option<stroke::Stroke>,
    pub effects: Option<effects::Effects>,
    pub selection_colors: Option<selection_colors::SelectionColors>,
    pub grids: Option<grids::Grids>,
    pub export: Option<export::Export>,
    pub position: Option<Position>,
    /// The Prototype tab shows (greyed: prototyping isn't in StudCraft yet); StudCraft can hide it.
    pub prototype: bool,
}

/// Calls `$f` of the module a `<module>.<key>` names.
macro_rules! by_section {
    ($sec:expr, $f:ident ($($arg:expr),*), $none:expr) => {
        match $sec {
            "appearance" => appearance::$f($($arg),*),
            "effects" => effects::$f($($arg),*),
            "export" => export::$f($($arg),*),
            "grids" => grids::$f($($arg),*),
            "header" => header::$f($($arg),*),
            "layout" => layout::$f($($arg),*),
            "modes" => modes::$f($($arg),*),
            "page" => page::$f($($arg),*),
            "paints" => paints::$f($($arg),*),
            "points" => points::$f($($arg),*),
            "scale" => scale::$f($($arg),*),
            "section_node" => section_node::$f($($arg),*),
            "selection_colors" => selection_colors::$f($($arg),*),
            "shape" => shape::$f($($arg),*),
            "stroke" => stroke::$f($($arg),*),
            "typography" => typography::$f($($arg),*),
            _ => $none,
        }
    };
}

/// A section's number field value on one layer (`key`: `<module>.<key>`).
pub(crate) fn shown_in(doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let (sec, k) = key.split_once('.')?;
    by_section!(sec, shown(doc, n, k), None)
}

/// The command a section's number field runs (`key`: `<module>.<key>`), if it has its own.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let (sec, k) = key.split_once('.')?;
    by_section!(sec, command(doc, k, ids, v), None)
}

impl Bridge {
    /// The design panel for the current selection, as FigCraft's `design` lays it out.
    pub fn design(&self) -> Design {
        let Ok(ds) = self.session.ds() else { return Design::default() };
        // The panel shows the document itself, not a live text preview over it.
        let doc = ds.text_preview.clone().unwrap_or_else(|| ds.doc.clone());
        let doc: &Document = &doc;
        let sel: Vec<NodeId> = ds.selection.iter().copied().filter(|i| doc.node(*i).is_some()).collect();
        let scale_tool = self.session.tool.tool == figcraft_engine::ToolId::Scale;
        let mut d = Design { ids: sel.iter().map(|i| i.0.to_string()).collect(), prototype: self.shown("proto"), ..Design::default() };
        if sel.is_empty() {
            if scale_tool {
                d.scale = scale::section(self, doc, &sel);
            }
            d.page = page::section(self, doc, &sel);
            return d;
        }
        let nodes = || sel.iter().filter_map(|i| doc.node(*i));
        d.header = header::section(self, doc, &sel);
        // Editing a vector with points selected, the points' fields stand in for the layer's
        // position and dimensions.
        let points_selected = ds.vector_edit.as_ref().is_some_and(|ve| !ve.vertices.is_empty() || !ve.segments.is_empty());
        if ds.vector_edit.is_some() {
            d.points = points::section(self, doc, &sel);
        } else {
            d.section_node = section_node::section(self, doc, &sel);
            if scale_tool {
                d.scale = scale::section(self, doc, &sel);
            }
            d.position = Some(position::section(doc, &sel));
        }
        if !points_selected {
            d.layout = layout::section(self, doc, &sel);
        }
        d.shape = shape::section(self, doc, &sel);
        d.appearance = appearance::section(self, doc, &sel);
        d.modes = modes::section(self, doc, &sel);
        if nodes().any(|n| matches!(n.kind, NodeKind::Text(_))) {
            d.typography = typography::section(self, doc, &sel);
        }
        d.fill = paints::section(self, doc, &sel);
        d.stroke = stroke::section(self, doc, &sel);
        d.effects = effects::section(self, doc, &sel);
        d.selection_colors = selection_colors::section(self, doc, &sel);
        if nodes().all(|n| n.kind.is_frame_like()) {
            d.grids = grids::section(self, doc, &sel);
        }
        d.export = export::section(self, doc, &sel);
        // What StudCraft hides (`studcraft.toml`) isn't offered: effect types, blend modes.
        let s = self.settings();
        if let Some(fx) = &mut d.effects {
            fx.types.retain(|[t, _]| s.is_enabled(&format!("effect.{t}")));
        }
        if let Some(a) = &mut d.appearance
            && !s.is_enabled("layer.blend")
        {
            a.blends.clear();
        }
        d
    }

    /// A design panel section's action (`section`: its module's name, as `<module>.<key>` fields
    /// use): a button, menu or other edit FigCraft's panel makes, or a lookup the section needs.
    pub fn design_act(&mut self, section: &str, name: &str, params: &Value) -> Result<Value, String> {
        by_section!(section, act(self, name, params), Err(format!("no design section {section}")))
    }
}
