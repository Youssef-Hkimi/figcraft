//! The selection's size label text, as FigCraft's canvas writes it (`ui-egui` canvas/overlays.rs
//! `dimensions_label`, rulers.rs `fmt`, the spec): numbers to two decimals, and "Hug" or "Fill" on
//! an axis that auto layout sizes.

use figcraft_doc::{Document, NodeId, Sizing};

/// A size: whole numbers as they are, others to at most two decimals.
pub fn fmt(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    if (r - r.round()).abs() < 1e-9 { format!("{}", r.round() as i64) } else { format!("{r}") }
}

/// "w × h", with "Hug" or "Fill" for an axis auto layout sizes (one layer selected).
pub fn dimensions(doc: &Document, sel: &[NodeId], w: f64, h: f64) -> String {
    // A child in its parent's flow hugs or fills; an auto layout frame hugs its contents wherever
    // it is. An absolute child, or a layer moved out of the flow with its Fill kept, has no Fill.
    let sizing = match sel {
        [id] => doc.node(*id).and_then(|n| {
            let in_flow = !n.child_layout.absolute && n.parent.and_then(|p| doc.node(p)).is_some_and(|p| p.layout.is_some());
            let shown = |s: Sizing| if s == Sizing::Fill && !in_flow { Sizing::Fixed } else { s };
            (in_flow || n.layout.is_some()).then(|| (shown(n.child_layout.sizing_h), shown(n.child_layout.sizing_v)))
        }),
        _ => None,
    };
    let axis = |v: f64, s: Option<Sizing>| match s {
        Some(s @ (Sizing::Hug | Sizing::Fill)) => s.label().to_owned(),
        _ => fmt(v),
    };
    format!("{} × {}", axis(w, sizing.map(|s| s.0)), axis(h, sizing.map(|s| s.1)))
}
