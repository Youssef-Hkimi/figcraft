//! What the interface draws on top of the picture, ported from FigCraft's canvas overlay
//! (`crates/ui-egui/src/canvas/overlays.rs`, `builder.rs`, `outline.rs` and `measure_overlay.rs`,
//! the spec). The rules for what shows and when live here; the interface only draws the shapes, in
//! screen pixels (logical pixels from the viewport's top-left), and places the guide labels (it
//! measures text).

use std::ops::Not;
use std::sync::Arc;

use figcraft_doc::{Document, HConstraint, NodeId, NodeKind, VConstraint};
use figcraft_engine::arc_handles::ArcHandle;
use figcraft_engine::shape_handles::ShapeHandle;
use figcraft_engine::tools::{PENCIL_STROKE, SMALL_BOX_PX, ToolId, box_sides_px, locked_in, scale_anchor_point, selection_box, selection_frame};
use figcraft_engine::vectoredit::{EditOverlay, VHit, VTool, VectorEdit};
use figcraft_engine::{DocState, Session, ViewState};
use figcraft_geom::kurbo::{BezPath, PathEl};
use figcraft_geom::{Affine, Point, Rect};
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
    /// The connector tool's attach points on the object under the pointer (the one its end is at
    /// larger and see-through).
    pub attach: Vec<Knot>,
    /// Vector edit mode: each edited layer, the other layers first, the active one last. Several
    /// selected points get the transform box in `selection` (no handles, the size label).
    pub vector: Vec<VectorLayer>,
    /// Vector edit mode, Variable width tool: the width points (and a faint one where a drag
    /// would add one).
    pub width: Vec<WidthMark>,
    /// Shape builder: every region's edges and the hovered or collected regions.
    pub builder: Option<Builder>,
    /// Pen: the path in progress.
    pub pen: Option<PenPreview>,
    /// Pencil (and marker): the stroke being drawn, in its colour and weight.
    pub ink: Option<Ink>,
    /// A straight 1.5 px band: a selected connector's end being dragged, from its other end to
    /// the pointer (also the vector pen's band, over its dashed one, as FigCraft draws it).
    pub band: Option<[Pt; 2]>,
    /// The placement crosshair: where Enter puts the next shape or frame.
    pub crosshair: Option<Pt>,
    /// Vector edit mode: the eraser brush under the pointer.
    pub brush: Option<Circle>,
    /// Vector edit mode: the lasso being drawn (closed back to its start, dashed).
    pub lasso: Vec<Pt>,
    /// The text being typed in: its outline, selected characters, caret and composition.
    pub text: Option<crate::TextOverlay>,
}

/// One of the two paints the tools' previews use: white, or the overlay's accent green.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    White,
    Accent,
}

fn opaque(a: &f64) -> bool {
    *a >= 1.0
}

/// A round marker of the tools' previews: a circle of radius `r` filled with `fill` (none: a ring
/// only), ringed `ring` wide (centred on `r`) in `edge`; `fill_alpha` and `edge_alpha` fade them
/// (1 when left out).
#[derive(Clone, Debug, Serialize)]
pub struct Knot {
    pub at: Pt,
    pub r: f64,
    pub ring: f64,
    pub fill: Option<Tone>,
    pub edge: Tone,
    #[serde(skip_serializing_if = "opaque")]
    pub fill_alpha: f64,
    #[serde(skip_serializing_if = "opaque")]
    pub edge_alpha: f64,
}

impl Knot {
    /// A point or handle end: white (the accent when `on`, selected), ringed 1 px in the accent.
    fn point(at: Pt, r: f64, on: bool) -> Self {
        Knot { at, r, ring: 1.0, fill: Some(if on { Tone::Accent } else { Tone::White }), edge: Tone::Accent, fill_alpha: 1.0, edge_alpha: 1.0 }
    }
}

/// A Bezier handle: a 1 px accent line from its point `from` to its end, and the end's knot
/// (FigCraft's `bezier_handle`).
#[derive(Clone, Debug, Serialize)]
pub struct BezHandle {
    pub from: Pt,
    pub end: Knot,
}

/// A cubic segment (start, two controls, end) drawn `w` wide.
#[derive(Clone, Debug, Serialize)]
pub struct Segment {
    pub c: [Pt; 4],
    pub w: f64,
}

/// Polygons hatched and outlined: an area about to be filled, merged or removed (FigCraft's
/// `hatched`). `lines`: 45° lines 6 px apart inside the polygons (even-odd), drawn 1.25 px on a
/// 3 px white halo; the polygons' outlines 2 px on a 4 px halo; `danger`: in the danger colour
/// (releasing removes them) instead of the accent.
#[derive(Clone, Debug, Serialize)]
pub struct Hatch {
    pub lines: Vec<[Pt; 2]>,
    pub polys: Vec<Vec<Pt>>,
    pub danger: bool,
}

/// One layer in vector edit mode (FigCraft's `vector_overlay`), drawn in this order.
#[derive(Clone, Debug, Default, Serialize)]
pub struct VectorLayer {
    /// The closed area under the paint bucket (the active layer only).
    pub face: Option<Hatch>,
    /// The selected regions and the hovered one: hatch lines (1.4 px accent; the active layer).
    pub regions: Vec<[Pt; 2]>,
    /// The segments: 1.5 px, 2.5 hovered, 3 selected.
    pub segments: Vec<Segment>,
    pub handles: Vec<BezHandle>,
    /// The points (the pen's anchor ringed), then the point a press would add to the outline.
    pub knots: Vec<Knot>,
    /// The band a cut or the pen draws (dashed, 1 px; the active layer).
    pub rubber: Option<[Pt; 2]>,
}

/// A width point (FigCraft's `width_overlay`): the bar across the stroke (1 px accent at `alpha`
/// on a 3 px white halo), its two handles and the point on the path.
#[derive(Clone, Debug, Serialize)]
pub struct WidthMark {
    pub bar: [Pt; 2],
    pub alpha: f64,
    pub knots: Vec<Knot>,
}

/// The shape builder's regions (FigCraft's `builder_overlay`): every region's edges (1 px accent
/// on a 2.5 px white halo), then the hovered or collected regions hatched, one per region.
#[derive(Clone, Debug, Serialize)]
pub struct Builder {
    pub edges: Vec<Vec<Pt>>,
    pub hatch: Vec<Hatch>,
}

/// The Pen's path in progress (FigCraft's `pen_overlay`), drawn in this order: the handles shaping
/// the segments at the pen, the placed anchors, and the segment a click would make (1 px; a cubic,
/// straight when its controls sit on its ends).
#[derive(Clone, Debug, Serialize)]
pub struct PenPreview {
    pub handles: Vec<BezHandle>,
    pub anchors: Vec<Knot>,
    pub rubber: Option<[Pt; 4]>,
}

/// A stroke being drawn: its points, colour (`#RRGGBB` or `#RRGGBBAA`, the document's) and width.
#[derive(Clone, Debug, Serialize)]
pub struct Ink {
    pub points: Vec<Pt>,
    pub color: String,
    pub width: f64,
}

/// A circle (the eraser brush: a 1.5 px accent ring on a 3 px white one).
#[derive(Clone, Debug, Serialize)]
pub struct Circle {
    pub at: Pt,
    pub r: f64,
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

fn round([x, y]: Pt) -> Pt {
    [r2(x), r2(y)]
}

/// Page point `[x, y]` on screen, rounded (the previews can send many points).
pub(crate) fn at(v: &ViewState, [x, y]: [f64; 2]) -> Pt {
    round(screen(v, Point::new(x, y)))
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
pub(crate) fn node_quad(doc: &Document, v: &ViewState, id: NodeId) -> Option<[Pt; 4]> {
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
        let mut o = build(&self.session, &mut self.outlines);
        o.text = self.text_overlay();
        o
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
    // The connector tool's attach points; the one its end is at is a larger see-through ring, so
    // the end's cap shows inside it.
    o.attach = ov
        .attach
        .iter()
        .map(|&(p, on)| {
            let k = Knot { ring: 1.5, ..Knot::point(at(v, p), 4.0, false) };
            if on { Knot { r: 7.0, fill: Some(Tone::Accent), fill_alpha: 0.25, ..k } } else { k }
        })
        .collect();
    vector_edit(s, ds, &mut o);
    // The selection, unless text or a vector is being edited (they draw their own).
    if !sel.is_empty() && ds.text_edit.is_none() && ds.vector_edit.is_none() {
        o.outlines = selection_outlines(ds, cache);
        selection_overlay(s, ds, &mut o);
    }
    o.builder = builder(s, v);
    pen(s, v, &mut o);
    o.crosshair = s.crosshair().filter(|_| tool.tool.draws_shape()).map(|p| at(v, [p.x, p.y]));
    o.brush = ov.brush.map(|[x, y, r]| Circle { at: at(v, [x, y]), r: r2(r * v.zoom) });
    if ov.lasso.len() > 1 {
        o.lasso = ov.lasso.iter().map(|p| at(v, *p)).collect();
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

/// Vector edit mode: each edited layer's segments, handles and points (the other layers first, the
/// hover only on its own layer), then the Variable width tool's marks or the transform box around
/// several selected points (FigCraft's `overlays`, its vector edit block).
fn vector_edit(s: &Session, ds: &DocState, o: &mut Overlay) {
    let Some(ve) = ds.vector_edit.as_ref() else { return };
    let (doc, v) = (&ds.doc, &ds.view);
    let Some(active) = figcraft_engine::vectoredit::overlay(doc, ve) else { return };
    let ov = &s.tool.overlay;
    // The Variable width tool shows width points in place of the path's points.
    let width_tool = ve.tool == VTool::Width;
    let hover_on = |id| ov.vector_hover.filter(|_| ov.vector_hover_on.unwrap_or(ve.id) == id);
    for part in &ve.others {
        if let Some(po) = figcraft_engine::vectoredit::overlay(doc, &ve.view(part)) {
            o.vector.push(vector_layer(s, v, &po, !width_tool, hover_on(part.id), false));
        }
    }
    o.vector.push(vector_layer(s, v, &active, !width_tool, hover_on(ve.id), true));
    if width_tool {
        o.width = width_marks(s, ds, ve);
    } else if let Some(c) = s.vector_edit_box() {
        // The box around several selected points draws no corner handles: they would read as
        // points. Its corners and edges still scale the points when dragged.
        o.selection = Some(c.map(|p| screen(v, p)));
        o.boxed = true;
        o.handles = 0;
        let label = format!("{} × {}", size::fmt((c[1] - c[0]).hypot()), size::fmt((c[3] - c[0]).hypot()));
        o.size_text = s.prefs.show_dimensions.then_some(label);
    }
}

/// One layer in vector edit mode: its segments, and with `points` its handles and points with the
/// `hover`ed part; for the `active` layer also the paint bucket's area, the hatched regions, the
/// point a press would add and the dashed band (FigCraft's `vector_overlay`).
fn vector_layer(s: &Session, v: &ViewState, eo: &EditOverlay, points: bool, hover: Option<VHit>, active: bool) -> VectorLayer {
    let ov = &s.tool.overlay;
    let sp = |p: &[f64; 2]| at(v, *p);
    let mut l = VectorLayer::default();
    if active {
        // Paint bucket target: hatched like a fill to come.
        if !ov.face.is_empty() {
            l.face = Some(hatched(ov.face.iter().map(|poly| poly.iter().map(sp).collect()).collect(), false));
        }
        let clip = Rect::new(0.0, 0.0, v.vw, v.vh);
        l.regions = s.vector_region_hatch(view_affine(v), Some(clip)).into_iter().map(|[a, b]| [round([a.x, a.y]), round([b.x, b.y])]).collect();
    }
    let hover_seg = match hover {
        Some(VHit::Segment { seg, .. }) => Some(seg),
        _ => None,
    };
    l.segments = eo
        .segments
        .iter()
        .enumerate()
        .map(|(i, seg)| {
            let w = if eo.selected_segments.contains(&i) {
                3.0
            } else if hover_seg == Some(i) {
                2.5
            } else {
                1.5
            };
            Segment { c: seg.map(|p| sp(&p)), w }
        })
        .collect();
    if !points {
        return l;
    }
    for h in &eo.handles {
        let hovered = hover == Some(VHit::Handle { seg: h.seg, start: h.start });
        let on = eo.selected_handles.contains(&(h.seg, h.start));
        l.handles.push(BezHandle { from: sp(&h.vertex), end: Knot::point(sp(&h.handle), if hovered { 4.5 } else { 3.5 }, on) });
    }
    for (i, p) in eo.vertices.iter().enumerate() {
        let c = sp(p);
        let hovered = matches!(hover, Some(VHit::Vertex { index }) if index == i);
        // A 7 px square (9 hovered) rounded into a circle, its 1 px ring inside it.
        l.knots.push(Knot::point(c, if hovered { 4.0 } else { 3.0 }, eo.selected_vertices.contains(&i)));
        if eo.anchor == Some(i) {
            l.knots.push(Knot { fill: None, ..Knot::point(c, 7.5, false) });
        }
    }
    // The point a press would add to the outline: the pen's ghost anchor where it is over a
    // segment, or a segment's midpoint under the Move tool (which grows and fills once the pointer
    // is on it, when a press adds it).
    if let Some(a) = ov.vector_add.filter(|_| active) {
        let c = at(v, a.at);
        l.knots.push(match (a.midpoint, a.on) {
            (true, true) => Knot { at: c, r: 5.5, ring: 1.2, fill: Some(Tone::Accent), edge: Tone::White, fill_alpha: 1.0, edge_alpha: 1.0 },
            (true, false) => {
                Knot { at: c, r: 3.5, ring: 1.2, fill: Some(Tone::White), edge: Tone::Accent, fill_alpha: 190.0 / 255.0, edge_alpha: 0.7 }
            }
            (false, _) => Knot { fill_alpha: 160.0 / 255.0, edge_alpha: 0.8, ..Knot::point(c, 3.0, false) },
        });
    }
    l.rubber = ov.rubber.filter(|_| active).map(|[x0, y0, x1, y1]| [at(v, [x0, y0]), at(v, [x1, y1])]);
    l
}

/// Variable width tool: each width point on the path with a bar across the stroke to its two
/// width handles (the selected point filled), and a faint preview where a drag would add one
/// (FigCraft's `width_overlay`).
fn width_marks(s: &Session, ds: &DocState, ve: &VectorEdit) -> Vec<WidthMark> {
    use figcraft_doc::WidthSide;
    use figcraft_engine::vectoredit::{WHit, WidthHandle, width_handles, width_preview};
    let (doc, v) = (&ds.doc, &ds.view);
    let hover = s.tool.overlay.width_hover;
    let mark = |h: &WidthHandle, ghost: bool| {
        let alpha = if ghost { 0.5 } else { 1.0 };
        let (c, a, b) = (at(v, h.at), at(v, h.sides[0]), at(v, h.sides[1]));
        let mut knots = Vec::with_capacity(3);
        for (e, side) in [(a, WidthSide::Right), (b, WidthSide::Left)] {
            let grab = !ghost && hover == Some(WHit::Handle { index: h.index, side });
            knots.push(Knot { edge_alpha: alpha, ..Knot::point(e, if grab { 4.5 } else { 3.5 }, false) });
        }
        let on = !ghost && ve.width_point == Some(h.index);
        let hovered = !ghost && hover == Some(WHit::Point { index: h.index });
        knots.push(Knot { edge_alpha: alpha, ..Knot::point(c, if hovered { 5.0 } else { 4.0 }, on) });
        WidthMark { bar: [a, b], alpha, knots }
    };
    let mut out: Vec<WidthMark> = width_handles(doc, ve, v.zoom).iter().map(|h| mark(h, false)).collect();
    if let Some(WHit::Path { t, .. }) = hover {
        out.extend(width_preview(doc, ve, t, v.zoom).iter().map(|h| mark(h, true)));
    }
    out
}

/// Shape builder: every region's edges, and the hovered or collected regions hatched (in the
/// danger colour when releasing removes them) (FigCraft's `builder_overlay`).
fn builder(s: &Session, v: &ViewState) -> Option<Builder> {
    if s.tool.tool != ToolId::ShapeBuilder {
        return None;
    }
    let arr = figcraft_engine::shapebuilder::current(s)?;
    let ov = &s.tool.overlay;
    let polys = |r: &figcraft_engine::shapebuilder::Region| -> Vec<Vec<Pt>> {
        r.polys.iter().filter_map(|poly| clean_poly(poly.iter().map(|p| screen(v, *p)))).map(|p| p.into_iter().map(round).collect()).collect()
    };
    let edges = arr.regions.iter().flat_map(polys).collect();
    let hatch = ov.builder_regions.iter().filter_map(|i| arr.regions.get(*i)).map(|r| hatched(polys(r), ov.builder_remove)).collect();
    Some(Builder { edges, hatch })
}

/// The Pen's path in progress, or the stroke the Pencil (or marker) is drawing, or a connector
/// end's band (FigCraft's `pen_overlay`).
fn pen(s: &Session, v: &ViewState, o: &mut Overlay) {
    let tool = &s.tool;
    let ov = &tool.overlay;
    let band = |[x0, y0, x1, y1]: [f64; 4]| [at(v, [x0, y0]), at(v, [x1, y1])];
    if ov.pen.is_empty() {
        // A selected connector's end being dragged: from its other end to the pointer (one being
        // drawn shows itself, previewed in the document).
        o.band = ov.rubber.map(band);
        return;
    }
    let points: Vec<Pt> = ov.pen.iter().map(|p| at(v, *p)).collect();
    let ink = match tool.tool {
        // The stroke it will make, in its colour and weight: white over a dark page or frame, as
        // the stroke will be, or the ink chosen.
        ToolId::Pencil => Some((ov.pen_color.unwrap_or(PENCIL_STROKE.0), tool.pencil_ink.weight)),
        ToolId::Marker => {
            let (color, weight, opacity) = tool.board.ink_style(false);
            Some((color.with_alpha(color.a * opacity), weight))
        }
        _ => None,
    };
    if let Some((color, weight)) = ink {
        let width = weight * v.zoom;
        // The pencil's line is at least a point when zoomed out.
        let width = if tool.tool == ToolId::Pencil { width.max(1.0) } else { width };
        o.ink = Some(Ink { points, color: color.to_css_hex(), width: r2(width) });
        return;
    }
    let handles =
        ov.pen_handles.iter().map(|&[x0, y0, x1, y1]| BezHandle { from: at(v, [x0, y0]), end: Knot::point(at(v, [x1, y1]), 3.5, false) }).collect();
    let anchors = points.into_iter().map(|p| Knot::point(p, 3.5, false)).collect();
    // The segment a click would make: along the last anchor's out handle, if it has one.
    let rubber = ov.rubber.map(band).map(|[a, b]| [a, ov.rubber_handle.map_or(a, |h| at(v, h)), b, b]);
    o.pen = Some(PenPreview { handles, anchors, rubber });
}

/// Polygons (screen) hatched and outlined: an area about to be filled, merged or removed.
fn hatched(polys: Vec<Vec<Pt>>, danger: bool) -> Hatch {
    Hatch { lines: hatch(&polys, 6.0), polys, danger }
}

/// 45° hatch lines `gap` apart inside polygons (even-odd), in screen space (FigCraft's `hatch`).
fn hatch(polys: &[Vec<Pt>], gap: f64) -> Vec<[Pt; 2]> {
    use std::f64::consts::FRAC_1_SQRT_2 as K;
    // Rotate so the hatch is horizontal, scan, rotate back.
    let rot = |p: &Pt| [(p[0] + p[1]) * K, (p[1] - p[0]) * K];
    let back = |x: f64, y: f64| round([(x - y) * K, (x + y) * K]);
    let edges: Vec<(Pt, Pt)> = polys
        .iter()
        .flat_map(|poly| {
            let pts: Vec<Pt> = poly.iter().map(rot).collect();
            let n = pts.len();
            (0..n).filter_map(move |k| Some((*pts.get(k)?, *pts.get((k + 1) % n)?)))
        })
        .collect();
    let (y0, y1) = edges.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| (lo.min(a[1]).min(b[1]), hi.max(a[1]).max(b[1])));
    let mut out = Vec::new();
    if !(y0.is_finite() && y1.is_finite()) || (y1 - y0) / gap > 4000.0 {
        return out;
    }
    let mut y = (y0 / gap).ceil() * gap;
    while y < y1 {
        let mut xs: Vec<f64> = edges
            .iter()
            .filter(|(a, b)| (a[1] <= y && y < b[1]) || (b[1] <= y && y < a[1]))
            .map(|(a, b)| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
            .collect();
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks_exact(2) {
            if let [a, b] = pair {
                out.push([back(*a, y), back(*b, y)]);
            }
        }
        y += gap;
    }
    out
}

/// A region contour in screen space, ready to draw: non-finite and repeated points dropped (the
/// last point back at the first, the points a sliver doubles back on) and sub-pixel slivers left
/// out, since they're invisible anyway (FigCraft's `clean_poly`).
fn clean_poly(points: impl IntoIterator<Item = Pt>) -> Option<Vec<Pt>> {
    let near = |a: &Pt, b: &Pt| (a[0] - b[0]).hypot(a[1] - b[1]) < 0.01;
    let mut out: Vec<Pt> = Vec::new();
    for q in points {
        if !(q[0].is_finite() && q[1].is_finite()) || out.last().is_some_and(|l| near(l, &q)) {
            continue;
        }
        out.push(q);
    }
    if out.len() > 1 && out.first().zip(out.last()).is_some_and(|(f, l)| near(f, l)) {
        out.pop();
    }
    let twice_area: f64 = out.iter().zip(out.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
    (out.len() > 2 && twice_area.abs() > 0.4).then_some(out)
}
