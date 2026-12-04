//! What the interface draws on top of the picture, ported from FigCraft's canvas overlay
//! (`crates/ui-egui/src/canvas/overlays.rs`, `outline.rs` and `measure_overlay.rs`, the spec). The
//! rules for what shows and when live here; the interface only draws the shapes, in screen pixels
//! (logical pixels from the viewport's top-left), and places the guide labels (it measures text).

use std::ops::Not;
use std::sync::Arc;

use figcraft_doc::{Document, HConstraint, NodeId, NodeKind, VConstraint};
use figcraft_engine::arc_handles::ArcHandle;
use figcraft_engine::shape_handles::ShapeHandle;
use figcraft_engine::tools::{SMALL_BOX_PX, ToolId, box_sides_px, locked_in, scale_anchor_point, selection_box, selection_frame};
use figcraft_engine::{DocState, Session, ViewState};
use figcraft_geom::kurbo::{BezPath, PathEl};
use figcraft_geom::{Affine, Point};
use serde::Serialize;
use serde_json::Value;

use crate::labels::{self, Label};
use crate::{Bridge, size};

/// A point in screen pixels.
pub type Pt = [f64; 2];

/// What the interface draws on top of the picture. Colours: `component` picks the component
/// purple over the page's accent green (FigCraft's `outline_colour`).
#[derive(Clone, Debug, Default, Serialize)]
pub struct Overlay {
    /// The hovered layer's outline (1.5 px).
    pub hover: Option<Outline>,
    /// Each selected layer's outline (1 px), as SVG path data.
    pub outlines: Vec<String>,
    /// The selection is in a component: its outlines, box, handles and size label are purple.
    pub component: bool,
    /// Operands of the boolean group the selection is in (1 px, faded).
    pub operands: Vec<Outline>,
    /// The transform box's corners (top-left, top-right, bottom-right, bottom-left, turned with
    /// the layer); drawn as a line only when several layers are selected (`boxed`).
    pub selection: Option<[Pt; 4]>,
    pub boxed: bool,
    /// How many of the box's corners get a square handle (0, 2 for a line, 4).
    pub handles: u8,
    /// The size label under the box ("120 × 48", "Hug × 48", "· 2x" while scaling).
    pub size_text: Option<String>,
    /// Edge handles (a code block's left and right edges): the edge's two ends.
    pub edges: Vec<[Pt; 2]>,
    /// Round handles: shape and arc handles, the Scale tool's pivot, a connector's ends.
    pub dots: Vec<Dot>,
    /// The rotation origin while it shows (a ring with a cross).
    pub origin: Option<Pt>,
    /// A dragged shape or arc handle's value beside it.
    pub readout: Option<Readout>,
    /// How a selected layer is pinned in its frame (dashed lines, solid centre marks).
    pub constraints: Vec<Line>,
    /// Where a drag drops: the frame (purple for a slot), an auto layout insert line, a grid cell.
    pub drop_target: Option<Outline>,
    pub insert_line: Option<[Pt; 2]>,
    pub drop_cell: Option<[f64; 4]>,
    /// Measuring (Alt): the box measured to, outlined in the guide red.
    pub measure_box: Option<[f64; 4]>,
    /// Smart guides and measurements: a line (dashed: an extension line), a point snapped onto
    /// (both ends the same), with a distance label to place.
    pub guides: Vec<Line>,
    pub marquee: Option<[f64; 4]>,
    /// The engine's cursor hint.
    pub cursor: Value,
    /// Name labels of top-level frames and sections.
    pub labels: Vec<Label>,
}

/// A layer's outline as SVG path data.
#[derive(Clone, Debug, Serialize)]
pub struct Outline {
    pub d: String,
    pub component: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Line {
    pub a: Pt,
    pub b: Pt,
    #[serde(skip_serializing_if = "Not::not")]
    pub dashed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A round handle of radius `r`: white with a ring of the outline colour `ring` wide, or with
/// `solid` the colour ringed in white; `centre` adds a 1.5 px dot of the colour.
#[derive(Clone, Debug, Serialize)]
pub struct Dot {
    pub at: Pt,
    pub r: f64,
    pub ring: f64,
    #[serde(skip_serializing_if = "Not::not")]
    pub solid: bool,
    #[serde(skip_serializing_if = "Not::not")]
    pub centre: bool,
}

/// A value pill: its top-left at `at` (`centred`: its top centre).
#[derive(Clone, Debug, Serialize)]
pub struct Readout {
    pub at: Pt,
    pub text: String,
    #[serde(skip_serializing_if = "Not::not")]
    pub centred: bool,
}

/// The selection outlines last built, kept while nothing they depend on changes.
pub(crate) struct OutlineCache {
    doc: Arc<Document>,
    sel: Vec<NodeId>,
    view: [u64; 3],
    outlines: Vec<String>,
}

/// Page to screen for the view as an affine map.
fn view_affine(v: &ViewState) -> Affine {
    let (ox, oy) = v.origin();
    Affine::new([v.zoom, 0.0, 0.0, v.zoom, -ox * v.zoom, -oy * v.zoom])
}

fn screen(v: &ViewState, p: Point) -> Pt {
    let (x, y) = v.page_to_screen(p.x, p.y);
    [x, y]
}

/// Two decimals are plenty for screen pixels (and keep the reply small).
fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// `path` as SVG path data.
fn svg(path: &BezPath) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for el in path.elements() {
        let _ = match el {
            PathEl::MoveTo(p) => write!(s, "M{} {}", r2(p.x), r2(p.y)),
            PathEl::LineTo(p) => write!(s, "L{} {}", r2(p.x), r2(p.y)),
            PathEl::QuadTo(a, p) => write!(s, "Q{} {} {} {}", r2(a.x), r2(a.y), r2(p.x), r2(p.y)),
            PathEl::CurveTo(a, b, p) => write!(s, "C{} {} {} {} {} {}", r2(a.x), r2(a.y), r2(b.x), r2(b.y), r2(p.x), r2(p.y)),
            PathEl::ClosePath => write!(s, "Z"),
        };
    }
    s
}

fn quad_svg(q: [Pt; 4]) -> String {
    let [a, b, c, d] = q.map(|p| [r2(p[0]), r2(p[1])]);
    format!("M{} {}L{} {}L{} {}L{} {}Z", a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1])
}

/// A layer's box on screen, turned with it (FigCraft's `node_quad`).
fn node_quad(doc: &Document, v: &ViewState, id: NodeId) -> Option<[Pt; 4]> {
    let n = doc.node(id)?;
    let w = doc.world_transform(id);
    let corners = [Point::new(0.0, 0.0), Point::new(n.width, 0.0), Point::new(n.width, n.height), Point::new(0.0, n.height)];
    Some(corners.map(|c| screen(v, w * c)))
}

/// The path a layer's outline follows when that isn't just its box: the shape of ellipses,
/// vectors, polygons, stars and boolean groups, and of rectangles and frames with rounded corners
/// (FigCraft's `outline_path`).
fn outline_path(doc: &Document, n: &figcraft_doc::Node) -> Option<BezPath> {
    let shaped = match n.kind {
        NodeKind::Ellipse { .. } | NodeKind::Vector { .. } | NodeKind::Polygon { .. } | NodeKind::Star { .. } | NodeKind::BooleanOp { .. } => true,
        NodeKind::Rectangle
        | NodeKind::Frame
        | NodeKind::Component { .. }
        | NodeKind::ComponentSet { .. }
        | NodeKind::Instance { .. }
        | NodeKind::Section { .. } => n.corners.radii.iter().any(|r| *r > 0.0),
        _ => false,
    };
    if !shaped {
        return None;
    }
    figcraft_render::node_outline(doc, n).map(|(p, _)| p)
}

/// A layer's outline on screen: its shape where it has one, its box otherwise.
pub(crate) fn outline(doc: &Document, v: &ViewState, id: NodeId) -> Option<String> {
    let n = doc.node(id)?;
    match outline_path(doc, n) {
        Some(mut p) => {
            p.apply_affine(view_affine(v) * doc.world_transform(id));
            Some(svg(&p))
        }
        None => node_quad(doc, v, id).map(quad_svg),
    }
}

/// Purple for component sets and every layer in a component or instance (FigCraft's
/// `outline_colour`).
fn purple(doc: &Document, id: NodeId) -> bool {
    use figcraft_engine::components::{owning_component, owning_instance};
    matches!(doc.node(id).map(|n| &n.kind), Some(NodeKind::ComponentSet { .. }))
        || owning_component(doc, id).is_some()
        || owning_instance(doc, id).is_some()
}

impl Bridge {
    /// What to draw on top of the picture.
    pub fn overlay(&mut self) -> Overlay {
        build(&self.session, &mut self.outlines)
    }
}

fn build(s: &Session, cache: &mut Option<OutlineCache>) -> Overlay {
    let Ok(ds) = s.ds() else { return Overlay::default() };
    let (v, doc, sel) = (&ds.view, &ds.doc, &ds.selection);
    let tool = &s.tool;
    let ov = &tool.overlay;
    let mut o = Overlay { cursor: serde_json::to_value(ov.cursor).unwrap_or(Value::Null), ..Default::default() };

    // The focus view labels no frame (its bar names the frame).
    if ds.focused().is_none() {
        o.labels = labels::labels(doc, ds.page, sel, ds.hover, [v.vw, v.vh], |x, y| screen(v, Point::new(x, y)));
    }
    // Hover (measuring outlines the measured box in red instead).
    if let Some(h) = ds.hover
        && !sel.contains(&h)
        && matches!(tool.tool, ToolId::Move | ToolId::Scale)
        && s.prefs.highlight_on_hover
        && ov.measure_box.is_none()
    {
        o.hover = outline(doc, v, h).map(|d| Outline { d, component: purple(doc, h) });
    }
    // Inside a boolean group: every operand's outline, so the shapes making the result show.
    let editing = ds.vector_edit.as_ref().map(|ve| ve.id);
    o.operands = figcraft_engine::booleans::outlined_operands(doc, sel, editing)
        .into_iter()
        .filter(|i| !sel.contains(i))
        .filter_map(|i| outline(doc, v, i).map(|d| Outline { d, component: purple(doc, i) }))
        .collect();
    // Where a drag drops.
    if let Some(d) = ov.drop_target {
        o.drop_target = node_quad(doc, v, d).map(|q| Outline { d: quad_svg(q), component: figcraft_engine::components::is_slot(doc, d) });
    }
    o.insert_line = ov.insert_line.map(|[x0, y0, x1, y1]| [screen(v, Point::new(x0, y0)), screen(v, Point::new(x1, y1))]);
    o.drop_cell = ov.drop_cell.map(|r| rect(v, r));
    // The selection, unless text or a vector is being edited (they draw their own).
    if !sel.is_empty() && ds.text_edit.is_none() && ds.vector_edit.is_none() {
        o.outlines = selection_outlines(ds, cache);
        selection_overlay(s, ds, &mut o);
    }
    // Smart guides and measurements.
    o.measure_box = ov.measure_box.map(|r| rect(v, r));
    o.guides = ov
        .guides
        .iter()
        .map(|g| Line { a: screen(v, Point::new(g.x0, g.y0)), b: screen(v, Point::new(g.x1, g.y1)), dashed: g.dashed, label: g.label.clone() })
        .collect();
    o.marquee = ov.marquee.map(|r| rect(v, r));
    o
}

/// Every selected layer's outline, built again only when the document, the selection or the view
/// changed.
fn selection_outlines(ds: &DocState, cache: &mut Option<OutlineCache>) -> Vec<String> {
    let v = &ds.view;
    let (ox, oy) = v.origin();
    let key = [ox.to_bits(), oy.to_bits(), v.zoom.to_bits()];
    if let Some(c) = cache.as_ref()
        && Arc::ptr_eq(&c.doc, &ds.doc)
        && c.sel == ds.selection
        && c.view == key
    {
        return c.outlines.clone();
    }
    let outlines: Vec<String> = ds.selection.iter().filter_map(|i| outline(&ds.doc, v, *i)).collect();
    *cache = Some(OutlineCache { doc: ds.doc.clone(), sel: ds.selection.clone(), view: key, outlines: outlines.clone() });
    outlines
}

/// The transform box, handles, size label, constraint lines, shape and arc handles, the Scale pivot
/// and the rotation origin (FigCraft's `selection_overlay`).
fn selection_overlay(s: &Session, ds: &DocState, o: &mut Overlay) {
    let (doc, sel, v) = (&ds.doc, &ds.selection, &ds.view);
    let tool = &s.tool;
    let ov = &tool.overlay;
    let zoom = v.zoom;
    o.component = sel.iter().any(|i| purple(doc, *i));
    let measuring = ov.measure_box.is_some();
    // Constraint lines belong to the normal selection overlay: not while the Shape Builder
    // reshapes by regions, nor while measuring (Alt), whose lines take over.
    if tool.tool != ToolId::ShapeBuilder && !measuring {
        o.constraints = constraint_lines(doc, v, sel);
    }
    // The Shape Builder reshapes by regions: no transform box.
    if tool.tool == ToolId::ShapeBuilder {
        return;
    }
    let (Some(b), Some((_, w, h))) = (selection_box(doc, sel), selection_frame(doc, sel)) else { return };
    let is_line = matches!(sel.as_slice(), [id] if doc.node(*id).is_some_and(|n| matches!(n.kind, NodeKind::Line)));
    // A selected connector's handles are its two ends.
    let connector = figcraft_engine::board::selected_connector_ends(doc, sel).map(|(_, ends)| ends);
    let mut label = if is_line { size::fmt(w) } else { size::dimensions(doc, sel, w, h) };
    if let Some(hint) = ov.scale {
        label = format!("{label} · {}x", size::fmt(hint.factor.abs()));
    }
    // A layer smaller than its handles on screen shows just its outline.
    let tiny = box_sides_px(&b, zoom).1 < SMALL_BOX_PX;
    let locked = sel.iter().any(|i| locked_in(doc, *i));
    // A code block keeps only its width: handles on its left and right edges.
    let width_only = figcraft_engine::board::is_one_code_block(doc, sel);
    let no_handles = measuring || tool.dev_mode || locked;
    o.handles = match () {
        _ if no_handles || connector.is_some() => 0,
        _ if is_line => 2,
        _ if tiny || width_only => 0,
        _ => 4,
    };
    let q = b.map(|p| screen(v, p));
    o.selection = Some(q);
    o.boxed = sel.len() > 1;
    o.size_text = (!measuring && connector.is_none() && s.prefs.show_dimensions).then_some(label);
    if width_only && !no_handles {
        // Edges run top, right, bottom, left from the corners tl, tr, br, bl.
        o.edges = vec![[q[1], q[2]], [q[3], q[0]]];
    }
    if !tool.dev_mode {
        for (_, at) in figcraft_engine::board::selected_connector_handles(doc, sel, zoom) {
            o.dots.push(Dot { at: screen(v, at), r: 3.5, ring: 1.0, solid: true, centre: false });
        }
        for end in connector.into_iter().flatten() {
            o.dots.push(Dot { at: screen(v, end), r: 5.0, ring: 1.5, solid: false, centre: false });
        }
    }
    if !measuring {
        arc_handles(s, v, o);
        shape_handles(s, v, o);
    }
    if tool.tool == ToolId::Scale {
        // The point that stays put: the dragged pivot, else the anchor.
        let pivot = ov.scale.map(|h| Point::new(h.pivot[0], h.pivot[1])).or_else(|| scale_anchor_point(doc, sel, tool.scale_anchor));
        if let Some(p) = pivot {
            o.dots.push(Dot { at: screen(v, p), r: 4.0, ring: 1.5, solid: false, centre: true });
        }
    }
    o.origin = ds.origin_handle().map(|p| screen(v, p));
}

/// The selected ellipse's arc handles (the hovered or dragged one larger, Start with a dot) and,
/// while one is dragged, its readout.
fn arc_handles(s: &Session, v: &ViewState, o: &mut Overlay) {
    let Some(hs) = s.arc_handles() else { return };
    let ov = &s.tool.overlay;
    for h in [ArcHandle::Ratio, ArcHandle::Start, ArcHandle::Sweep] {
        let Some([x, y]) = hs.at(h) else { continue };
        let r = if ov.arc_hover == Some(h) { 5.0 } else { 4.0 };
        o.dots.push(Dot { at: screen(v, Point::new(x, y)), r, ring: 1.0, solid: false, centre: h == ArcHandle::Start });
    }
    if let Some(hint) = &ov.arc {
        let [x, y] = screen(v, Point::new(hint.at[0], hint.at[1]));
        o.readout = Some(Readout { at: [x + 12.0, y + 12.0], text: hint.label.clone(), centred: false });
    }
}

/// The selected shape's corner radius, star ratio or text size handles and, while one is dragged,
/// its value.
fn shape_handles(s: &Session, v: &ViewState, o: &mut Overlay) {
    let ov = &s.tool.overlay;
    for (h, [x, y]) in s.shape_handles() {
        let r = if ov.shape_hover == Some(h) { 4.5 } else { 3.5 };
        o.dots.push(Dot { at: screen(v, Point::new(x, y)), r, ring: 1.0, solid: false, centre: false });
    }
    if let Some(hint) = &ov.shape {
        let [x, y] = screen(v, Point::new(hint.at[0], hint.at[1]));
        let text = match hint.handle {
            ShapeHandle::Radius { .. } => format!("Radius {}", hint.value),
            ShapeHandle::Ratio => format!("Ratio {}%", hint.value),
            ShapeHandle::Count => format!("Count {}", hint.value),
            ShapeHandle::FontSize => format!("Font size {}", hint.value),
        };
        // The text size handle sits on the bottom edge, over the size label: read out below it.
        o.readout = Some(if hint.handle == ShapeHandle::FontSize {
            Readout { at: [x, y + 30.0], text, centred: true }
        } else {
            Readout { at: [x + 12.0, y + 12.0], text, centred: false }
        });
    }
}

/// Page rectangle `[x0, y0, x1, y1]` on screen.
fn rect(v: &ViewState, [x0, y0, x1, y1]: [f64; 4]) -> [f64; 4] {
    let [a, b] = screen(v, Point::new(x0, y0));
    let [c, d] = screen(v, Point::new(x1, y1));
    [a, b, c, d]
}

/// Dashed lines showing how each selected layer is pinned within its frame, and a short solid bar
/// through its middle on a centred axis (FigCraft's `constraint_lines`). Only for a frame without
/// auto layout, or a layer that ignores its frame's auto layout.
fn constraint_lines(doc: &Document, v: &ViewState, sel: &[NodeId]) -> Vec<Line> {
    let binds = |n: &figcraft_doc::Node, p: &figcraft_doc::Node| p.kind.is_frame_like() && (p.layout.is_none() || n.child_layout.absolute);
    let mut out = Vec::new();
    let dash = |a: Pt, b: Pt| Line { a, b, dashed: true, label: None };
    let solid = |a: Pt, b: Pt| Line { a, b, dashed: false, label: None };
    for &id in sel {
        let Some(n) = doc.node(id) else { continue };
        let Some(pid) = n.parent else { continue };
        let Some(p) = doc.node(pid) else { continue };
        if !binds(n, p) {
            continue;
        }
        let nw = doc.world_transform(id);
        let pw = doc.world_transform(pid);
        let sp = |q: Point| screen(v, q);
        let (w, h) = (n.width, n.height);
        let left = sp(nw * Point::new(0.0, h / 2.0));
        let right = sp(nw * Point::new(w, h / 2.0));
        let top = sp(nw * Point::new(w / 2.0, 0.0));
        let bottom = sp(nw * Point::new(w / 2.0, h));
        let c = sp(nw * Point::new(w / 2.0, h / 2.0));
        // The frame's edges (axis-aligned, as FigCraft draws them).
        let p_left = sp(pw * Point::new(0.0, 0.0))[0];
        let p_right = sp(pw * Point::new(p.width, 0.0))[0];
        let p_top = sp(pw * Point::new(0.0, 0.0))[1];
        let p_bottom = sp(pw * Point::new(0.0, p.height))[1];
        let hz = n.constraints.horizontal;
        if matches!(hz, HConstraint::Left | HConstraint::LeftRight) {
            out.push(dash(left, [p_left, left[1]]));
        }
        if matches!(hz, HConstraint::Right | HConstraint::LeftRight) {
            out.push(dash(right, [p_right, right[1]]));
        }
        let vt = n.constraints.vertical;
        if matches!(vt, VConstraint::Top | VConstraint::TopBottom) {
            out.push(dash(top, [top[0], p_top]));
        }
        if matches!(vt, VConstraint::Bottom | VConstraint::TopBottom) {
            out.push(dash(bottom, [bottom[0], p_bottom]));
        }
        if matches!(hz, HConstraint::Center) {
            out.push(solid([c[0] - 8.0, c[1]], [c[0] + 8.0, c[1]]));
        }
        if matches!(vt, VConstraint::Center) {
            out.push(solid([c[0], c[1] - 8.0], [c[0], c[1] + 8.0]));
        }
    }
    out
}
