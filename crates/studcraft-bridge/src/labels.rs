//! Name labels of top-level frames and sections, which FigCraft's interface draws above the picture
//! (`crates/ui-egui/src/canvas/frame_labels.rs` and `overlays.rs`, the spec). The bridge says where
//! each one goes; the interface draws the text.

use figcraft_doc::{DevStatus, Document, NodeId, NodeKind};
use figcraft_geom::Point;
use serde::Serialize;

/// One label: its text starts at `corner` (logical pixels from the viewport's top-left) and reads
/// along `angle` (radians, clockwise on screen); `len` is the frame edge's length, which a long
/// name is cut to.
#[derive(Clone, Debug, Serialize)]
pub struct Label {
    pub id: String,
    pub name: String,
    /// "frame", "section" or "component".
    pub kind: &'static str,
    pub corner: [f64; 2],
    pub angle: f64,
    pub len: f64,
    pub selected: bool,
    pub hovered: bool,
    /// The hand-off status badge after the name: "ready", "changed" or "completed".
    pub status: Option<&'static str>,
}

/// Top-level frames, also those inside open sections, in FigCraft's order (`rulers.rs::boards`).
fn boards(doc: &Document, page: NodeId) -> Vec<NodeId> {
    fn walk(doc: &Document, id: NodeId, depth: usize, out: &mut Vec<NodeId>) {
        let Some(n) = doc.node(id) else { return };
        for c in &n.children {
            let Some(cn) = doc.node(*c) else { continue };
            if !cn.visible {
                continue;
            }
            if matches!(cn.kind, NodeKind::Section { contents_hidden: false }) && depth < 32 {
                walk(doc, *c, depth + 1, out);
            }
            out.push(*c);
        }
    }
    let mut out = Vec::new();
    walk(doc, page, 0, &mut out);
    out
}

/// The label edge of a frame whose local corners (0, 0), (w, 0) and (0, h) show at `p00`, `p10` and
/// `p01` (FigCraft's `label_edge`): its top edge as seen; a mirrored frame still reads upright.
fn edge(p00: [f64; 2], p10: [f64; 2], p01: [f64; 2]) -> ([f64; 2], f64, f64) {
    let ex = [p10[0] - p00[0], p10[1] - p00[1]];
    let ey = [p01[0] - p00[0], p01[1] - p00[1]];
    let len = ex[0].hypot(ex[1]);
    if !len.is_finite() || len <= 1e-3 {
        return (p00, 0.0, 0.0);
    }
    let mirrored = ex[0] * ey[1] - ex[1] * ey[0] < 0.0;
    let reversed = mirrored && ex[0] < 0.0;
    let d = if reversed { [-ex[0], -ex[1]] } else { ex };
    let up = [d[1], -d[0]];
    let bottom = up[0] * ey[0] + up[1] * ey[1] > 0.0;
    let mut corner = p00;
    if reversed {
        corner = [corner[0] + ex[0], corner[1] + ex[1]];
    }
    if bottom {
        corner = [corner[0] + ey[0], corner[1] + ey[1]];
    }
    (corner, d[1].atan2(d[0]), len)
}

/// The labels on screen (`to_screen`: page point to logical pixels; `size`: the viewport).
pub fn labels(
    doc: &Document,
    page: NodeId,
    sel: &[NodeId],
    hover: Option<NodeId>,
    size: [f64; 2],
    to_screen: impl Fn(f64, f64) -> [f64; 2],
) -> Vec<Label> {
    let mut out = Vec::new();
    for id in boards(doc, page) {
        let (Some(n), Some(b)) = (doc.node(id), doc.world_bounds(id)) else { continue };
        let is_section = matches!(n.kind, NodeKind::Section { .. });
        if !(n.kind.is_frame_like() || is_section) || n.is_board_atom() {
            continue;
        }
        // Off-screen frames have no label (labels sit just outside the frame).
        let [a, c] = [to_screen(b.x0, b.y0), to_screen(b.x1, b.y1)];
        let (x0, x1, y0, y1) = (a[0].min(c[0]) - 20.0, a[0].max(c[0]) + 20.0, a[1].min(c[1]) - 20.0, a[1].max(c[1]) + 20.0);
        if x1 < 0.0 || y1 < 0.0 || x0 > size[0] || y0 > size[1] {
            continue;
        }
        let w = doc.world_transform(id);
        let at = |x: f64, y: f64| {
            let p = w * Point::new(x, y);
            to_screen(p.x, p.y)
        };
        let (corner, angle, len) = edge(at(0.0, 0.0), at(n.width, 0.0), at(0.0, n.height));
        let kind = match n.kind {
            NodeKind::Component { .. } | NodeKind::ComponentSet { .. } => "component",
            NodeKind::Section { .. } => "section",
            _ => "frame",
        };
        // FigCraft's `rulers.rs::status_label`.
        let status = match n.dev_status {
            DevStatus::None => None,
            DevStatus::ReadyForDev if n.dev_changed => Some("changed"),
            DevStatus::ReadyForDev => Some("ready"),
            DevStatus::Completed => Some("completed"),
        };
        out.push(Label {
            id: id.to_string(),
            name: n.name.clone(),
            kind,
            corner,
            angle,
            len,
            selected: sel.contains(&id),
            hovered: hover == Some(id),
            status,
        });
    }
    out
}
