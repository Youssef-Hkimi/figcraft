//! The design panel's Layout section, ported from FigCraft's `crates/ui-egui/src/panels/
//! layout_panel.rs` (`layout_section` and what it calls): the header's add or remove auto layout,
//! the flow's direction and wrap, width and height with the proportion lock, sizing (Fixed, Hug,
//! Fill) with min and max limits, the alignment picker and gap (fixed or Auto), padding, the gap
//! between wrapped lines, a grid's counts and track sizes, the selection's spacing
//! (`canvas/selection_spacing.rs` `panel`), a grid child's cell, spans and alignment in it, and clip
//! content. Edits go through `node.set` props and `layout.*` commands, as FigCraft's do.

use std::sync::{Arc, Mutex, Weak};

use figcraft_doc::{AutoLayout, CellAlign, ContentAlign, CrossAlign, Document, LayoutMode, MainAlign, Node, NodeId, NodeKind, Sizing};
use figcraft_engine::components::{inside_instance, owning_instance};
use figcraft_engine::keymap::{self, Platform};
use figcraft_engine::params::id_of;
use serde::Serialize;
use serde_json::{Value, json};
use web_time::Instant;

use super::common;
use crate::Bridge;

/// Most tracks listed per axis (FigCraft's `MAX_TRACK_ROWS`; the rest are still laid out).
const MAX_TRACK_ROWS: usize = 24;
/// Why a row is greyed for an instance or a layer in one.
const FROM_MAIN: &str = "In an instance, this comes from the main component";

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    /// "Auto layout" when the selection shares one, else "Layout".
    pub title: &'static str,
    /// The header's button (`None`: there is none).
    pub button: Option<HeaderButton>,
    /// Why the direction, track and layout settings rows are greyed (an instance or a layer in one).
    pub instance_why: Option<&'static str>,
    /// Why the proportion lock and a grid child's cell are greyed (layers inside an instance).
    pub nested_why: Option<&'static str>,
    /// The selection's common auto layout (`None`: none, or they differ).
    pub auto: Option<Auto>,
    pub dimensions: Dimensions,
    /// The gaps between the selected layers (`canvas/selection_spacing.rs` `panel`).
    pub spacing: Option<Spacing>,
    /// A grid child's cell, spans and alignment.
    pub cell: Option<Cell>,
    /// Clip content (frames only; `None`: the row doesn't show). FigCraft shows a mixed value as off.
    pub clip: Option<bool>,
}

/// The section header's `+` (add auto layout) or `−` (remove it), with its tooltip.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeaderButton {
    pub add: bool,
    pub tip: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dimensions {
    pub width: Option<f64>,
    pub height: Option<f64>,
    /// Constrain proportions (a mixed lock shows off).
    pub locked: bool,
    /// Why the lock is greyed.
    pub lock_why: Option<&'static str>,
    /// The sizing row, horizontal then vertical (auto layout frames, their children and texts;
    /// `None`: it doesn't show).
    pub sizing: Option<[SizingAxis; 2]>,
}

/// One axis' sizing dropdown, its menu and its min and max row.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SizingAxis {
    /// `None`: Mixed.
    pub sizing: Option<Sizing>,
    /// A layer has a min or max on this axis: tick marks on the icon's ends.
    pub limited: bool,
    /// The menu offers Hug contents and Fill container (Fixed always).
    pub hug: bool,
    pub fill: bool,
    /// The menu's limit items: add min, add max (the first layer has none), remove both (a layer
    /// has one).
    pub add_min: bool,
    pub add_max: bool,
    pub remove: bool,
    /// What an added limit starts at: the first layer's size on the axis.
    pub current: f64,
    /// The min and max row (`None`: it doesn't show).
    pub limits: Option<Limits>,
}

/// A min and max row: a slot shows its field when a layer has that limit, else a button adding it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub has_min: bool,
    pub min: Option<f64>,
    pub has_max: bool,
    pub max: Option<f64>,
}

/// The common auto layout's rows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Auto {
    pub mode: LayoutMode,
    pub wrap: bool,
    /// The alignment picker's cells, row by row: which light.
    pub cells: [bool; 9],
    /// The lit cells draw as upright bars (a horizontal flow or a grid), else lying ones.
    pub horizontal: bool,
    /// A flow's gap (`None` while an auto gap spaces the items: "Auto").
    pub gap: Option<f64>,
    pub main_align: MainAlign,
    /// A grid's gap between columns and between rows.
    pub column_gap: f64,
    pub row_gap: f64,
    /// Top, right, bottom, left.
    pub padding: [f64; 4],
    /// The horizontal and vertical pair (`None`: its two sides differ).
    pub padding_h: Option<f64>,
    pub padding_v: Option<f64>,
    /// The gap between wrapped lines (a flow that wraps).
    pub wrap_gap: Option<WrapGap>,
    pub grid_columns: u32,
    pub grid_rows: u32,
    /// A single grid frame's track sizes.
    pub tracks: Option<Tracks>,
    /// The settings popover: strokes included in layout, first on top.
    pub strokes_included: bool,
    pub reverse_z: bool,
    /// Align text baselines (horizontal flows only).
    pub baseline: Option<bool>,
}

/// The gap between wrapped rows (horizontal flow) or columns (vertical flow).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WrapGap {
    /// Columns (a vertical flow) rather than rows.
    pub vertical: bool,
    /// `None` while the lines spread across the frame ("Auto").
    pub value: Option<f64>,
    pub spread: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tracks {
    pub columns: Vec<Track>,
    pub rows: Vec<Track>,
}

/// A grid track: Fill tracks edit their fractions, fixed and hug ones show their size in pixels.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub sizing: Sizing,
    pub value: f64,
    pub fr: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Spacing {
    pub horizontal: Option<SpacingAxis>,
    pub vertical: Option<SpacingAxis>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpacingAxis {
    /// `None`: the gaps differ (Mixed).
    pub value: Option<f64>,
}

/// A grid child's place.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cell {
    /// One layer: its column and row (from 1), and whether they're pinned rather than automatic.
    pub at: Option<CellAt>,
    pub column_span: Option<f64>,
    pub row_span: Option<f64>,
    /// "auto", "min", "center" or "max" (`None`: Mixed).
    pub align_h: Option<&'static str>,
    pub align_v: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellAt {
    pub column: f64,
    pub row: f64,
    pub anchored: bool,
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn parent_of(doc: &Document, id: NodeId) -> Option<&Node> {
    doc.node(id).and_then(|n| n.parent).and_then(|p| doc.node(p))
}

fn ids_of(v: Option<&Value>) -> Vec<NodeId> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(id_of).collect()).unwrap_or_default()
}

/// A tooltip naming a command's key ("Add auto layout  Shift+A"), as FigCraft's `shortcuts::tip`.
fn tip(label: &str, id: &str) -> String {
    match keymap::primary(id, Platform::current()) {
        Some(keys) => format!("{label}  {}", crate::toolbar::pretty(keys)),
        None => label.to_string(),
    }
}

/// FigCraft: panels/layout_panel.rs `layout_section`. It always shows.
pub(crate) fn section(_b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Layout> {
    let nodes: Vec<&Node> = sel.iter().filter_map(|i| doc.node(*i)).collect();
    let every = |f: &dyn Fn(&Node) -> bool| nodes.len() == sel.len() && nodes.iter().all(|n| f(n));
    let frames = every(&|n| n.kind.is_frame_like());
    let containers = every(&|n| n.kind.is_frame_like() || matches!(n.kind, NodeKind::Group));
    let no_al = !sel.is_empty() && every(&|n| n.layout.is_none());
    let al = common(doc, sel, |n| n.layout.clone()).flatten();
    // An instance's auto layout is its main's (only padding, gap and alignment are its own); the
    // layers inside it override their size and resizing, not their place in the layout.
    let in_instance = sel.iter().any(|i| owning_instance(doc, *i).is_some());
    let nested = sel.iter().any(|i| inside_instance(doc, *i));
    let button = if in_instance {
        None
    } else if containers && no_al {
        Some(HeaderButton { add: true, tip: tip("Add auto layout", "layout.add") })
    } else if al.is_some() {
        Some(HeaderButton { add: false, tip: tip("Remove auto layout", "layout.remove") })
    } else {
        None
    };
    Some(Layout {
        title: if al.is_some() { "Auto layout" } else { "Layout" },
        button,
        instance_why: in_instance.then_some(FROM_MAIN),
        nested_why: nested.then_some(FROM_MAIN),
        auto: al.as_ref().map(|l| auto(doc, sel, l)),
        dimensions: dimensions(doc, sel, al.is_some(), nested),
        spacing: spacing(doc, sel),
        cell: cell(doc, sel),
        clip: frames.then(|| common(doc, sel, |n| n.clip).unwrap_or(false)),
    })
}

/// A node's min (`is_min`) or max limit on one axis (FigCraft's `limit`).
fn limit(n: &Node, horizontal: bool, is_min: bool) -> Option<f64> {
    let cl = &n.child_layout;
    match (horizontal, is_min) {
        (true, true) => cl.min_w,
        (true, false) => cl.max_w,
        (false, true) => cl.min_h,
        (false, false) => cl.max_h,
    }
}

/// What the sizing menus offer, from FigCraft's `dimensions`.
struct Offer {
    hug: bool,
    can_fill: bool,
    can_limit: bool,
}

/// FigCraft: panels/layout_panel.rs `dimensions`.
fn dimensions(doc: &Document, sel: &[NodeId], has_al: bool, nested: bool) -> Dimensions {
    let parent_al = sel.iter().all(|i| parent_of(doc, *i).is_some_and(|p| p.layout.is_some()));
    let is_text = sel.iter().all(|i| matches!(doc.node(*i).map(|n| &n.kind), Some(NodeKind::Text(_))));
    let sizing = (has_al || parent_al || is_text).then(|| {
        // Min/max apply to auto layout frames and their children; absolute children neither fill
        // nor limit.
        let can_fill = parent_al && sel.iter().all(|i| doc.node(*i).is_some_and(|n| !n.child_layout.absolute));
        let offer = Offer { hug: has_al || is_text, can_fill, can_limit: has_al || can_fill };
        [axis(doc, sel, true, &offer), axis(doc, sel, false, &offer)]
    });
    Dimensions {
        width: common(doc, sel, |n| r2(n.width)),
        height: common(doc, sel, |n| r2(n.height)),
        locked: common(doc, sel, |n| n.constrain_proportions).unwrap_or(false),
        lock_why: nested.then_some(FROM_MAIN),
        sizing,
    }
}

/// One axis of FigCraft's sizing row, its menu and its `limit_row`.
fn axis(doc: &Document, sel: &[NodeId], horizontal: bool, offer: &Offer) -> SizingAxis {
    let nodes: Vec<&Node> = sel.iter().filter_map(|i| doc.node(*i)).collect();
    let first = nodes.first();
    let has = |is_min: bool| nodes.iter().any(|n| limit(n, horizontal, is_min).is_some());
    let any_limit = has(true) || has(false);
    // Across a wrapping row that hugs this axis Fill is not offered.
    let wrapped = sel.iter().any(|i| parent_of(doc, *i).is_some_and(|p| figcraft_layout::wrapping_row_hugs_across(p, horizontal)));
    let shown = |is_min: bool| common(doc, sel, |n| limit(n, horizontal, is_min).map(r2)).flatten();
    SizingAxis {
        sizing: common(doc, sel, |n| if horizontal { n.child_layout.sizing_h } else { n.child_layout.sizing_v }),
        limited: any_limit,
        hug: offer.hug,
        fill: offer.can_fill && !wrapped,
        add_min: offer.can_limit && first.is_some_and(|n| limit(n, horizontal, true).is_none()),
        add_max: offer.can_limit && first.is_some_and(|n| limit(n, horizontal, false).is_none()),
        remove: offer.can_limit && any_limit,
        current: first.map_or(0.0, |n| if horizontal { n.width } else { n.height }),
        limits: (offer.can_limit && any_limit).then(|| Limits { has_min: has(true), min: shown(true), has_max: has(false), max: shown(false) }),
    }
}

/// The auto layout rows: FigCraft's `direction`, `alignment`, `spacing`, `settings` and `tracks`.
fn auto(doc: &Document, sel: &[NodeId], l: &AutoLayout) -> Auto {
    let grid = l.mode == LayoutMode::Grid;
    let [pt, pr, pb, pl] = l.padding;
    let spread = l.content_align == ContentAlign::SpaceBetween;
    Auto {
        mode: l.mode,
        wrap: l.wrap,
        cells: cells(l),
        horizontal: l.mode != LayoutMode::Vertical,
        gap: (!l.main_align.is_auto_gap()).then_some(l.gap),
        main_align: l.main_align,
        column_gap: l.gap,
        row_gap: l.cross_gap,
        padding: l.padding,
        padding_h: (pl == pr).then_some(pl),
        padding_v: (pt == pb).then_some(pt),
        wrap_gap: (!grid && l.wrap).then(|| WrapGap { vertical: l.mode == LayoutMode::Vertical, value: (!spread).then_some(l.cross_gap), spread }),
        grid_columns: l.grid_columns,
        grid_rows: l.grid_rows,
        tracks: match sel {
            [id] if grid => tracks(doc, *id, l),
            _ => None,
        },
        strokes_included: l.strokes_included,
        reverse_z: l.reverse_z,
        // Text baselines only mean something on a horizontal stack.
        baseline: (l.mode == LayoutMode::Horizontal).then_some(l.cross_align == CrossAlign::Baseline),
    }
}

/// Which cells of FigCraft's `alignment` picker light: the main and cross alignment's, a whole
/// line of them for an auto gap (main axis) or wrapped lines spread across the flow (cross axis).
fn cells(l: &AutoLayout) -> [bool; 9] {
    let horizontal = l.mode != LayoutMode::Vertical;
    let cur_main = match l.main_align {
        MainAlign::Min => 0,
        MainAlign::Center => 1,
        MainAlign::Max => 2,
        MainAlign::SpaceBetween | MainAlign::SpaceAround | MainAlign::SpaceEvenly => 9,
    };
    let spread = l.mode != LayoutMode::Grid && l.wrap && l.content_align == ContentAlign::SpaceBetween;
    let cur_cross = match l.cross_align {
        _ if spread => 9,
        CrossAlign::Min | CrossAlign::Baseline => 0,
        CrossAlign::Center => 1,
        CrossAlign::Max => 2,
    };
    let mut out = [false; 9];
    for (k, on) in out.iter_mut().enumerate() {
        let (xi, yi) = (k % 3, k / 3);
        let (main_i, cross_i) = if horizontal { (xi, yi) } else { (yi, xi) };
        *on = (cur_main == main_i || cur_main == 9) && (cur_cross == cross_i || cur_cross == 9);
    }
    out
}

/// FigCraft: panels/layout_panel.rs `tracks`: one row per column and row (at most
/// [`MAX_TRACK_ROWS`] each), Fill tracks in fractions, the others in pixels as laid out.
fn tracks(doc: &Document, id: NodeId, l: &AutoLayout) -> Option<Tracks> {
    let g = figcraft_layout::grid_geometry(doc, id)?;
    let list = |specs: &[figcraft_doc::GridTrack], ranges: &[(f64, f64)]| -> Vec<Track> {
        ranges
            .iter()
            .enumerate()
            .take(MAX_TRACK_ROWS)
            .map(|(i, (a, b))| {
                let t = specs.get(i).copied().unwrap_or_default();
                let fr = t.sizing == Sizing::Fill;
                Track { sizing: t.sizing, value: if fr { t.value } else { r2(b - a) }, fr }
            })
            .collect()
    };
    Some(Tracks { columns: list(&l.column_tracks, &g.columns), rows: list(&l.row_tracks, &g.rows) })
}

/// FigCraft: canvas/selection_spacing.rs `panel`: the gaps between the selected layers, when they
/// are siblings laid out by hand.
fn spacing(doc: &Document, sel: &[NodeId]) -> Option<Spacing> {
    let s = figcraft_engine::selection_spacing::selection_spacing(doc, sel);
    if s.horizontal.is_none() && s.vertical.is_none() {
        return None;
    }
    let axis = |a: Option<figcraft_engine::selection_spacing::Axis>| a.map(|a| SpacingAxis { value: a.value });
    Some(Spacing { horizontal: axis(s.horizontal), vertical: axis(s.vertical) })
}

/// A grid child's column and row (from 0), from its grid's geometry (FigCraft's `grid_cell`).
fn cell_of(doc: &Document, id: NodeId) -> Option<(f64, f64)> {
    let parent = doc.node(id)?.parent?;
    let cell = figcraft_layout::grid_geometry(doc, parent)?.cells.into_iter().find(|c| c.id == id)?;
    Some((cell.column as f64, cell.row as f64))
}

fn align_name(a: Option<CellAlign>) -> &'static str {
    match a {
        None => "auto",
        Some(CellAlign::Min) => "min",
        Some(CellAlign::Center) => "center",
        Some(CellAlign::Max) => "max",
    }
}

/// FigCraft: panels/layout_panel.rs `grid_cell`, shown for layers in a grid that aren't absolute.
fn cell(doc: &Document, sel: &[NodeId]) -> Option<Cell> {
    let grid_parent = sel.iter().all(|i| parent_of(doc, *i).and_then(|p| p.layout.as_ref()).is_some_and(|l| l.mode == LayoutMode::Grid));
    if !grid_parent || common(doc, sel, |n| n.child_layout.absolute) != Some(false) {
        return None;
    }
    let at = match sel {
        [id] => cell_of(doc, *id).map(|(c, r)| CellAt {
            column: c + 1.0,
            row: r + 1.0,
            anchored: doc.node(*id).is_some_and(|n| n.child_layout.grid_column.is_some() || n.child_layout.grid_row.is_some()),
        }),
        _ => None,
    };
    Some(Cell {
        at,
        column_span: common(doc, sel, |n| f64::from(n.child_layout.column_span())),
        row_span: common(doc, sel, |n| f64::from(n.child_layout.row_span())),
        align_h: common(doc, sel, |n| n.child_layout.grid_align_h).map(align_name),
        align_v: common(doc, sel, |n| n.child_layout.grid_align_v).map(align_name),
    })
}

/// A number field's value on one layer (its key without the `layout.` prefix), for relative edits on
/// a mixed selection. Width and height go from each layer's own (FigCraft's `field_of`); the other
/// fields are FigCraft's settled ones (`Edit::settled`), with no value per layer to work from.
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    match key {
        "width" => Some(r2(n.width)),
        "height" => Some(r2(n.height)),
        _ => None,
    }
}

/// The command a number field runs to set `v` (the engine's value) on `ids`, as FigCraft's
/// `app.field` maps each field's value.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let set = |props: Value| Some(("node.set".to_string(), json!({ "ids": ids, "props": props })));
    match key {
        // `node.set` keeps the proportions of a layer whose lock is on.
        "width" | "height" | "minWidth" | "maxWidth" | "minHeight" | "maxHeight" | "columnGap" | "rowGap" | "padding" | "paddingHorizontal"
        | "paddingVertical" | "paddingTop" | "paddingRight" | "paddingBottom" | "paddingLeft" => set(json!({ key: v.max(0.0) })),
        "gap" => set(json!({ "gap": v })),
        // A typed gap between wrapped lines is a fixed gap.
        "crossGap" => set(json!({ "crossGap": v.max(0.0), "contentAlign": "auto" })),
        "gridColumns" | "gridRows" | "gridColumnSpan" | "gridRowSpan" => set(json!({ key: v.max(1.0) })),
        "cellColumn" | "cellRow" => {
            // Moving on one axis pins the other where it is, so the child doesn't jump.
            let id = ids.as_array().and_then(|a| a.first()).and_then(id_of);
            let (c0, r0) = id.and_then(|id| cell_of(doc, id)).map_or((0.0, 0.0), |(c, r)| (c + 1.0, r + 1.0));
            let (c, r) = if key == "cellColumn" { (v, r0) } else { (c0, v) };
            set(json!({ "gridColumn": (c - 1.0).max(0.0), "gridRow": (r - 1.0).max(0.0) }))
        }
        "spacingH" | "spacingV" => {
            let axis = if key == "spacingH" { "horizontal" } else { "vertical" };
            Some(("arrange.spacing".into(), json!({ "ids": ids, axis: v.clamp(-1e6, 1e6), "fromGesture": true })))
        }
        _ => track_command(doc, key, ids, v),
    }
}

/// A track size field (`track.<columns|rows>.<index>`): `layout.setTrack`, keeping the track a Fill
/// track (its fractions) or making it a fixed one (pixels).
fn track_command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let (axis, index) = key.strip_prefix("track.")?.split_once('.')?;
    let index: usize = index.parse().ok()?;
    let id = ids.as_array().and_then(|a| a.first()).and_then(id_of)?;
    let l = doc.node(id)?.layout.as_ref()?;
    let specs = if axis == "columns" { &l.column_tracks } else { &l.row_tracks };
    let fill = specs.get(index).copied().unwrap_or_default().sizing == Sizing::Fill;
    let sizing = if fill { "fill" } else { "fixed" };
    Some(("layout.setTrack".into(), json!({ "ids": [id.0], "axis": axis, "index": index, "sizing": sizing, "value": v.max(0.0) })))
}

/// The document the alignment picker's last click left and when, if that click changed it
/// (FigCraft keeps it in egui's memory as `al_grid_click_step`).
static CLICK_STEP: Mutex<Option<(Weak<Document>, Instant)>> = Mutex::new(None);

/// The document as it stands outside a gesture.
fn doc_now(b: &Bridge) -> Option<Arc<Document>> {
    b.session.ds().ok().filter(|d| d.interaction.is_none()).map(|d| d.doc.clone())
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "alignCell" => align_cell(b, params),
        _ => Err(format!("layout: unknown action {name}")),
    }
}

/// FigCraft: panels/layout_panel.rs `alignment`, a cell of the picker clicked (`{ids, x, y,
/// double}`, `x` and `y` from 0 to 2). A click aligns there (an auto gap keeps its mode and takes
/// the cell's cross alignment); the second click of a double-click switches between an auto gap
/// and the cell, taking back the first click's step so the gesture is one undo step.
fn align_cell(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let ids = ids_of(p.get("ids"));
    let index =
        |k: &str| p.get(k).and_then(Value::as_u64).filter(|v| *v < 3).map(|v| v as usize).ok_or_else(|| format!("layout: `{k}` must be 0, 1 or 2"));
    let (xi, yi) = (index("x")?, index("y")?);
    let double = p.get("double").and_then(Value::as_bool).unwrap_or(false);
    let Some(l) = b.session.doc().ok().and_then(|doc| common(doc, &ids, |n| n.layout.clone()).flatten()) else { return Ok(Value::Null) };
    let grid = l.mode == LayoutMode::Grid;
    let (main_i, cross_i) = if l.mode != LayoutMode::Vertical { (xi, yi) } else { (yi, xi) };
    let names = ["min", "center", "max"];
    let (m, cr) = (names.get(main_i).copied().unwrap_or("min"), names.get(cross_i).copied().unwrap_or("min"));
    let ids_v = json!(ids.iter().map(|i| i.0).collect::<Vec<_>>());
    let mut step = CLICK_STEP.lock().map_err(|_| "layout: the alignment picker's state is unreadable".to_string())?;
    if double && !grid {
        // An auto gap packs the items at the cell, packed items spread out with space between. The
        // first click kept an auto gap an auto gap, so `l` still says which way to switch.
        let first = step.take();
        let current = doc_now(b);
        let same = first.is_some_and(|(doc, at)| {
            current.is_some_and(|c| std::ptr::eq(doc.as_ptr(), Arc::as_ptr(&c))) && at.elapsed() < std::time::Duration::from_secs(1)
        });
        if same {
            b.run("edit.undo", &json!({}))?;
        }
        let main = if l.main_align.is_auto_gap() { json!(m) } else { json!("spaceBetween") };
        return b.run("node.set", &json!({ "ids": ids_v, "props": { "mainAlign": main, "crossAlign": cr } }));
    }
    let main = if l.main_align.is_auto_gap() && !grid { json!(l.main_align) } else { json!(m) };
    let before = doc_now(b);
    let out = b.run("node.set", &json!({ "ids": ids_v, "props": { "mainAlign": main, "crossAlign": cr } }));
    let after = doc_now(b).filter(|a| before.as_ref().is_some_and(|bf| !Arc::ptr_eq(bf, a)));
    *step = after.map(|a| (Arc::downgrade(&a), Instant::now()));
    out
}
