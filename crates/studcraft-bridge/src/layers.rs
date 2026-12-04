//! The layers panel's rules, ported from FigCraft's own panel (`crates/ui-egui/src/panels/layers.rs`)
//! so the interface only draws rows: which rows are listed (the open tree, or a name filter), their
//! icon, the click rules (plain, Shift range from the anchor, Ctrl toggle), opening and closing
//! (Alt: everything inside), revealing the canvas selection, the arrow keys and where a drop lands.
//! In FigCraft these live in its interface, not its engine; every change they make is an engine
//! command (`select.set`, `layers.reparent`), as in FigCraft.

use std::collections::{BTreeSet, HashMap};

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Bridge;

/// Each document's panel state, by document uid.
#[derive(Default)]
pub(crate) struct Panels(HashMap<u64, Panel>);

#[derive(Clone, Default)]
struct Panel {
    /// Rows showing their children.
    expanded: BTreeSet<NodeId>,
    /// Where a Shift range starts: the last row clicked.
    anchor: Option<NodeId>,
    /// The selection the panel last revealed (a new canvas selection opens the rows above it).
    seen: Vec<NodeId>,
}

/// One listed row.
#[derive(Clone, Debug, Serialize)]
pub struct LayerRow {
    pub id: String,
    /// The layer's name, or its kind's when it has none.
    pub name: String,
    /// FigCraft's icon for the layer (`frame`, `layoutV`, `text`, `component`…).
    pub icon: &'static str,
    pub depth: usize,
    pub has_kids: bool,
    pub open: bool,
    pub selected: bool,
    /// The outermost selected layer this row's highlight belongs to (itself, or a selected
    /// ancestor): consecutive rows with the same root share one background.
    pub root: Option<String>,
    /// That root is a component, variant set or instance (the rows take its tint).
    pub root_component: bool,
    pub visible: bool,
    pub locked: bool,
    /// Not shown on the canvas because of an ancestor (hidden, or a section hiding its contents).
    pub dimmed: bool,
    /// Locked because an ancestor is.
    pub locked_above: bool,
    /// Component, variant set or instance: the name and icon take the component tint.
    pub component: bool,
    /// A slot: the icon takes the component tint.
    pub slot: bool,
    /// A top-level frame or section: its name is semibold.
    pub top: bool,
    /// Layers can be dropped into it.
    pub container: bool,
}

/// The rows to draw and, when the canvas selection changed, the row to scroll to.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Rows {
    pub rows: Vec<LayerRow>,
    pub reveal: Option<String>,
}

/// A click on a row's name.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Click {
    pub id: String,
    #[serde(default)]
    pub shift: bool,
    /// Ctrl (Cmd on a Mac): toggle the row.
    #[serde(default)]
    pub toggle: bool,
    /// The name filter shown (empty: the tree).
    #[serde(default)]
    pub filter: String,
}

/// Dragged rows dropped on `target`: `zone` -1 above it, 0 into it, 1 below it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Drop {
    pub ids: Vec<String>,
    pub target: String,
    pub zone: i8,
    #[serde(default)]
    pub filter: String,
}

/// A row before it is described for the interface.
#[derive(Clone)]
struct Row {
    id: NodeId,
    depth: usize,
    has_kids: bool,
    dimmed: bool,
    locked_above: bool,
}

fn parse(id: &str) -> Result<NodeId, String> {
    id.parse::<NodeId>().map_err(|_| format!("not a layer id: {id}"))
}

impl Bridge {
    fn panel(&mut self) -> Option<(u64, &mut Panel)> {
        let uid = self.session.ds().ok()?.uid;
        Some((uid, self.layers.0.entry(uid).or_default()))
    }

    /// The listed rows: the open tree, or the layers whose name contains `filter`. A canvas
    /// selection the panel hasn't revealed yet opens the rows above it first (FigCraft's
    /// `reveal_selection`).
    pub fn layer_rows(&mut self, filter: &str) -> Rows {
        let Ok(ds) = self.session.ds() else { return Rows::default() };
        let (doc, page, sel) = (ds.doc.clone(), ds.page, ds.selection.clone());
        let Some((_, panel)) = self.panel() else { return Rows::default() };
        let mut reveal = None;
        if sel != panel.seen {
            for a in sel.iter().flat_map(|s| doc.ancestors(*s)).filter(|a| *a != page) {
                panel.expanded.insert(a);
            }
            panel.seen = sel.clone();
            reveal = sel.last().map(|s| s.to_string());
        }
        let expanded = panel.expanded.clone();
        let filter = filter.trim().to_lowercase();
        let selected: BTreeSet<NodeId> = sel.iter().copied().collect();
        let rows = listed_rows(&doc, page, &expanded, &filter)
            .into_iter()
            .filter_map(|r| {
                let n = doc.node(r.id)?;
                let root = selection_root(&doc, &selected, r.id);
                let icon = node_icon(&doc, r.id);
                let top = n.parent.unwrap_or(page) == page && (n.kind.is_frame_like() || matches!(n.kind, NodeKind::Section { .. }));
                Some(LayerRow {
                    id: r.id.to_string(),
                    name: row_name(n).to_string(),
                    icon,
                    depth: r.depth,
                    has_kids: r.has_kids,
                    open: expanded.contains(&r.id),
                    selected: selected.contains(&r.id),
                    root_component: root.and_then(|x| doc.node(x)).is_some_and(|x| is_component(&x.kind)),
                    root: root.map(|x| x.to_string()),
                    visible: n.visible,
                    locked: n.locked,
                    dimmed: r.dimmed,
                    locked_above: r.locked_above,
                    component: is_component(&n.kind),
                    slot: icon == "slot",
                    top,
                    container: n.kind.is_container() && !matches!(n.kind, NodeKind::Instance { .. }),
                })
            })
            .collect();
        Rows { rows, reveal }
    }

    /// A click on a row: plain selects it, Shift adds the rows from the anchor to it (Ctrl+Shift
    /// keeps the selection too), Ctrl (or Shift with no anchor) toggles it (FigCraft's
    /// `select_clicked`).
    pub fn layer_click(&mut self, c: &Click) -> Result<(), String> {
        let id = parse(&c.id)?;
        let ds = self.session.ds().map_err(|e| e.to_string())?;
        let (doc, page, sel) = (ds.doc.clone(), ds.page, ds.selection.clone());
        let Some((_, panel)) = self.panel() else { return Ok(()) };
        let order: Vec<NodeId> = listed_rows(&doc, page, &panel.expanded, &c.filter.trim().to_lowercase()).iter().map(|r| r.id).collect();
        let pos = |x: NodeId| order.iter().position(|o| *o == x);
        let anchor = live_anchor(&doc, panel.anchor, &sel).and_then(pos);
        let ids: Vec<NodeId> = if let (true, Some(ai), Some(bi)) = (c.shift, anchor, pos(id)) {
            // Shift: the listed rows from the anchor to here (added to the selection with Ctrl).
            let (lo, hi) = (ai.min(bi), ai.max(bi));
            let mut s: Vec<NodeId> = if c.toggle { sel.clone() } else { vec![] };
            for x in order.get(lo..=hi).unwrap_or_default() {
                if !s.contains(x) {
                    s.push(*x);
                }
            }
            // A layer under a selected ancestor is covered by it, not a member of its own.
            let all = s.clone();
            s.retain(|x| !doc.ancestors(*x).iter().any(|a| all.contains(a)));
            s
        } else if c.shift || c.toggle {
            panel.anchor = Some(id);
            let mut s = sel.clone();
            match s.iter().position(|x| *x == id) {
                Some(i) => {
                    s.remove(i);
                }
                None => s.push(id),
            }
            s
        } else {
            panel.anchor = Some(id);
            vec![id]
        };
        // A click in the panel scrolls nothing into view.
        self.end_text_edit();
        self.run("select.set", &json!({ "ids": ids.iter().map(ToString::to_string).collect::<Vec<_>>() }))?;
        let sel = self.session.selection();
        if let Some((_, panel)) = self.panel() {
            panel.seen = sel;
        }
        Ok(())
    }

    /// Open or close a row; `deep` (Alt-click) does the same to everything inside it.
    pub fn layer_open(&mut self, id: &str, open: bool, deep: bool) -> Result<(), String> {
        let id = parse(id)?;
        let doc = self.session.ds().map_err(|e| e.to_string())?.doc.clone();
        let Some((_, panel)) = self.panel() else { return Ok(()) };
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            if open {
                panel.expanded.insert(n);
            } else {
                panel.expanded.remove(&n);
            }
            if deep && let Some(node) = doc.node(n) {
                stack.extend(node.children.iter().copied());
            }
        }
        Ok(())
    }

    /// Arrow keys while the panel has the keyboard: Up/Down select the row above or below (Shift
    /// extends from the anchor), Left closes a row or goes to its parent, Right opens a row or goes
    /// to its first child (FigCraft's `key_nav`). Returns whether the key was used.
    pub fn layer_key(&mut self, key: &str, shift: bool, filter: &str) -> Result<bool, String> {
        if !matches!(key, "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight") {
            return Ok(false);
        }
        let ds = self.session.ds().map_err(|e| e.to_string())?;
        let (doc, page, sel) = (ds.doc.clone(), ds.page, ds.selection.clone());
        let filter = filter.trim().to_lowercase();
        let Some((_, panel)) = self.panel() else { return Ok(false) };
        let rows = listed_rows(&doc, page, &panel.expanded, &filter);
        let mut pick: Option<(Vec<NodeId>, NodeId)> = None;
        match sel.last().and_then(|c| rows.iter().enumerate().find(|(_, r)| r.id == *c)) {
            None => {
                // Nothing listed is selected: Down starts at the top, Up at the bottom.
                let first = if key == "ArrowUp" { rows.last() } else { rows.first() };
                if let Some(r) = first.filter(|_| matches!(key, "ArrowUp" | "ArrowDown")) {
                    pick = Some((vec![r.id], r.id));
                }
            }
            Some((i, row)) => {
                let (cur, depth, has_kids) = (row.id, row.depth, row.has_kids);
                match key {
                    "ArrowUp" | "ArrowDown" => {
                        let j = if key == "ArrowUp" { i.checked_sub(1) } else { Some(i + 1).filter(|j| *j < rows.len()) };
                        if let Some((j, next)) = j.and_then(|j| rows.get(j).map(|r| (j, r.id))) {
                            if shift {
                                // The rows from the anchor to the new one, with the moving end last.
                                let anchor = live_anchor(&doc, panel.anchor, &sel).unwrap_or(cur);
                                let a = rows.iter().position(|r| r.id == anchor).unwrap_or(i);
                                let ids: Vec<NodeId> = if a <= j {
                                    rows.get(a..=j).unwrap_or_default().iter().map(|r| r.id).collect()
                                } else {
                                    rows.get(j..=a).unwrap_or_default().iter().rev().map(|r| r.id).collect()
                                };
                                pick = Some((ids, anchor));
                            } else {
                                pick = Some((vec![next], next));
                            }
                        }
                    }
                    "ArrowLeft" => {
                        if has_kids && filter.is_empty() && panel.expanded.contains(&cur) {
                            panel.expanded.remove(&cur);
                        } else if let Some(p) = doc.node(cur).and_then(|n| n.parent).filter(|p| *p != page) {
                            pick = Some((vec![p], p));
                        }
                    }
                    _ => {
                        if has_kids && filter.is_empty() {
                            if !panel.expanded.contains(&cur) {
                                panel.expanded.insert(cur);
                            } else if let Some(c) = rows.get(i + 1).filter(|r| r.depth == depth + 1).map(|r| r.id) {
                                pick = Some((vec![c], c));
                            }
                        }
                    }
                }
            }
        }
        if let Some((ids, anchor)) = pick {
            panel.anchor = Some(anchor);
            self.run("select.set", &json!({ "ids": ids.iter().map(ToString::to_string).collect::<Vec<_>>() }))?;
        }
        Ok(true)
    }

    /// Drop dragged rows above, into or below `target`: `layers.reparent` with the index FigCraft's
    /// panel computes (`drop_layers`), the rows keeping their listed order. A dragged row that
    /// isn't selected moves alone.
    pub fn layer_drop(&mut self, d: &Drop) -> Result<Value, String> {
        let moving = d.ids.iter().map(|i| parse(i)).collect::<Result<Vec<_>, _>>()?;
        let target = parse(&d.target)?;
        let ds = self.session.ds().map_err(|e| e.to_string())?;
        let (doc, page) = (ds.doc.clone(), ds.page);
        let Some((_, panel)) = self.panel() else { return Ok(Value::Null) };
        let rows = listed_rows(&doc, page, &panel.expanded, &d.filter.trim().to_lowercase());
        let parent = if d.zone == 0 { Some(target) } else { doc.node(target).and_then(|n| n.parent) };
        let Some(parent) = parent.and_then(|id| doc.node(id)) else { return Err("nowhere to drop".into()) };
        let forward = vertical_flow(parent);
        let mut pending: BTreeSet<NodeId> = moving.iter().copied().collect();
        let index = (d.zone != 0).then(|| {
            let idx = doc.index_in_parent(target).unwrap_or(0);
            // Above means before the target in a vertical flow, after it in a stack.
            let gap = if (d.zone < 0) != forward { idx + 1 } else { idx };
            // `index` is the final position: the dragged layers below the gap leave it.
            let below = parent.children.iter().take(gap).filter(|c| pending.contains(c)).count();
            gap - below
        });
        // Keep the listed order of the moved rows; selected layers outside the list follow them.
        let mut ids: Vec<NodeId> = rows.iter().map(|row| row.id).chain(moving.iter().copied()).filter(|id| pending.remove(id)).collect();
        if !forward {
            ids.reverse();
        }
        let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
        self.run("layers.reparent", &json!({ "ids": ids, "parent": parent.id.to_string(), "index": index }))
    }

    /// Collapse layers (Alt+L): every row closes but those leading to the selection.
    pub(crate) fn collapse_layers(&mut self) {
        let Ok(ds) = self.session.ds() else { return };
        let keep: Vec<NodeId> = ds.selection.iter().flat_map(|s| ds.doc.ancestors(*s)).filter(|a| *a != ds.page).collect();
        if let Some((_, panel)) = self.panel() {
            panel.expanded = keep.into_iter().collect();
        }
    }

    /// A rename asked for by a key (`layers.rename {ids}`): open the rows above those layers.
    pub(crate) fn open_rows_above(&mut self, data: &Value) {
        let Ok(ds) = self.session.ds() else { return };
        let (doc, page) = (ds.doc.clone(), ds.page);
        let ids: Vec<NodeId> = data.get("ids").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str()?.parse().ok()).collect();
        if let Some((_, panel)) = self.panel() {
            panel.expanded.extend(ids.iter().flat_map(|i| doc.ancestors(*i)).filter(|a| *a != page));
        }
    }

    /// A click in the layers panel ends text editing on the canvas, as in FigCraft.
    fn end_text_edit(&mut self) {
        if self.session.ds().is_ok_and(|ds| ds.text_edit.is_some()) {
            let _ = figcraft_engine::textedit::end(&mut self.session);
        }
    }

    /// Forget closed documents' panel state.
    pub(crate) fn forget_closed_layers(&mut self) {
        let open: BTreeSet<u64> = self.session.docs.iter().map(|d| d.uid).collect();
        self.layers.0.retain(|uid, _| open.contains(uid));
    }
}

/// The range anchor while it is still part of the selection: selected itself, or covered by a
/// selected frame (a range across parents selects the frame and not its children).
fn live_anchor(doc: &Document, anchor: Option<NodeId>, sel: &[NodeId]) -> Option<NodeId> {
    let a = anchor?;
    (sel.contains(&a) || doc.ancestors(a).iter().any(|p| sel.contains(p))).then_some(a)
}

/// The outermost selected layer owning a row's continuous highlight.
fn selection_root(doc: &Document, sel: &BTreeSet<NodeId>, id: NodeId) -> Option<NodeId> {
    if sel.is_empty() {
        return None;
    }
    doc.ancestors(id).into_iter().rev().find(|a| sel.contains(a)).or_else(|| sel.contains(&id).then_some(id))
}

/// A row's name: the layer's, or its kind's label when it has none.
fn row_name(n: &Node) -> &str {
    if n.name.is_empty() { n.kind.label() } else { &n.name }
}

fn is_component(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Component { .. } | NodeKind::ComponentSet { .. } | NodeKind::Instance { .. })
}

/// The rows to list: the open tree, or the layers matching `filter` (lowercase).
fn listed_rows(doc: &Document, page: NodeId, expanded: &BTreeSet<NodeId>, filter: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    if filter.is_empty() {
        collect(doc, page, 0, false, false, expanded, &mut rows);
    } else {
        matching(doc, page, filter, &mut rows);
    }
    rows
}

/// Whether the children of `n` don't show on the canvas (given whether `n` itself doesn't).
fn hides_children(n: &Node, dimmed: bool) -> bool {
    dimmed || !n.visible || n.hides_contents()
}

fn vertical_flow(n: &Node) -> bool {
    n.layout.as_ref().is_some_and(|layout| layout.mode == figcraft_doc::LayoutMode::Vertical)
}

/// Follow a vertical flow from top to bottom; elsewhere start at the top of the stacking order.
fn panel_children(n: &Node) -> impl Iterator<Item = &NodeId> {
    let mut children = n.children.iter();
    let forward = vertical_flow(n);
    std::iter::from_fn(move || if forward { children.next() } else { children.next_back() })
}

fn collect(doc: &Document, id: NodeId, depth: usize, dimmed: bool, locked: bool, expanded: &BTreeSet<NodeId>, out: &mut Vec<Row>) {
    let Some(n) = doc.node(id) else { return };
    let dim_kids = !n.is_page() && hides_children(n, dimmed);
    let lock_kids = locked || n.locked;
    for c in panel_children(n) {
        let Some(cn) = doc.node(*c) else { continue };
        let has_kids = !cn.children.is_empty() || matches!(cn.kind, NodeKind::BooleanOp { .. });
        out.push(Row { id: *c, depth, has_kids, dimmed: dim_kids, locked_above: lock_kids });
        if expanded.contains(c) && depth < 64 {
            collect(doc, *c, depth + 1, dim_kids, lock_kids, expanded, out);
        }
    }
}

/// Layers whose name contains `q` (lowercase), in panel order as a flat list.
fn matching(doc: &Document, id: NodeId, q: &str, out: &mut Vec<Row>) {
    let Some(n) = doc.node(id) else { return };
    for c in panel_children(n) {
        let Some(cn) = doc.node(*c) else { continue };
        if row_name(cn).to_lowercase().contains(q) {
            let above: Vec<&Node> = doc.ancestors(*c).iter().filter_map(|a| doc.node(*a)).filter(|a| !a.is_page()).collect();
            let dimmed = above.iter().any(|a| hides_children(a, false));
            out.push(Row { id: *c, depth: 0, has_kids: false, dimmed, locked_above: above.iter().any(|a| a.locked) });
        }
        if out.len() < 5000 {
            matching(doc, *c, q, out);
        }
    }
}

fn op_icon(op: figcraft_doc::BoolOp) -> &'static str {
    match op {
        figcraft_doc::BoolOp::Union => "union",
        figcraft_doc::BoolOp::Subtract => "subtract",
        figcraft_doc::BoolOp::Intersect => "intersect",
        figcraft_doc::BoolOp::Exclude => "exclude",
    }
}

/// FigCraft's row icon for a layer (`node_icon`), by name.
fn node_icon(doc: &Document, id: NodeId) -> &'static str {
    let Some(n) = doc.node(id) else { return "rectangle" };
    // An operand combining by an operation other than its group's shows that operation.
    if let Some(op) = figcraft_engine::booleans::distinct_op(doc, id) {
        return op_icon(op);
    }
    let image = |n: &Node| n.fills.iter().any(|f| matches!(f.kind, figcraft_color::PaintKind::Image(_)));
    // A shape filled with a video shows the video mark.
    let shape =
        matches!(n.kind, NodeKind::Rectangle | NodeKind::Ellipse { .. } | NodeKind::Polygon { .. } | NodeKind::Star { .. } | NodeKind::Vector { .. });
    if shape
        && n.fills.iter().any(
            |f| matches!(&f.kind, figcraft_color::PaintKind::Image(img) if figcraft_render::images::is_video(&img.image, doc.images.get(&img.image))),
        )
    {
        return "video";
    }
    match &n.kind {
        NodeKind::Page { .. } => "page",
        NodeKind::Frame if figcraft_engine::components::is_slot(doc, id) => "slot",
        NodeKind::Frame => match n.layout.as_ref().map(|l| l.mode) {
            Some(figcraft_doc::LayoutMode::Vertical) => "layoutV",
            Some(figcraft_doc::LayoutMode::Grid) => "layoutGrid",
            Some(_) => "layoutH",
            None => "frame",
        },
        NodeKind::Group => "group",
        NodeKind::Section { .. } => "section",
        NodeKind::Rectangle if image(n) => "image",
        NodeKind::Rectangle => "rectangle",
        NodeKind::Ellipse { .. } => "ellipse",
        NodeKind::Polygon { .. } => "polygon",
        NodeKind::Star { .. } => "star",
        NodeKind::Line if n.stroke.cap_end.is_arrow() => "arrow",
        NodeKind::Line => "line",
        NodeKind::Vector { .. } => "vector",
        NodeKind::Text(_) => "text",
        NodeKind::BooleanOp { op } => op_icon(*op),
        NodeKind::Component { .. } => "component",
        NodeKind::ComponentSet { .. } => "componentSet",
        NodeKind::Instance { .. } => "instance",
        NodeKind::Slice => "slice",
    }
}
