//! What the canvas draws over the text being typed in, ported from FigCraft's
//! `crates/ui-egui/src/canvas/overlays.rs` (`text_edit_overlay`, `caret_fill`, `caret_fallback`)
//! and `canvas/outline.rs` (`TextOnScreen`): the layer's outline, the selected characters'
//! highlight, the caret in the colour the next character gets, and an IME composition's underline.

use figcraft_color::{Color, PaintKind};
use figcraft_doc::{Document, Node, NodeId, NodeKind};
use figcraft_engine::TextEdit;
use figcraft_geom::{Affine, Point};
use figcraft_text::TextLayout;
use serde::Serialize;

use crate::Bridge;
use crate::overlay::{Pt, at, node_quad};

/// The text being typed in, on screen (FigCraft draws it instead of the selection's box).
#[derive(Clone, Debug, Serialize)]
pub struct TextOverlay {
    /// The layer's box, turned with it (1 px in the accent).
    pub outline: Option<[Pt; 4]>,
    /// The selected characters, one quad per line (the accent at 30%); none while composing.
    pub selection: Vec<[Pt; 4]>,
    /// The caret's top and bottom.
    pub caret: [Pt; 2],
    /// Its colour (CSS): the colour of the character before it, else black or white against what
    /// is behind the text.
    pub caret_color: String,
    /// Characters are selected: the caret stays on instead of blinking.
    pub steady: bool,
    /// An IME composition's underline, one segment per line.
    pub underline: Vec<[Pt; 2]>,
    /// The layer's name (the typing box's label for screen readers).
    pub name: String,
}

/// A text layer's layout placed on the page (FigCraft's `TextOnScreen`).
struct Placed {
    layout: std::sync::Arc<TextLayout>,
    dy: f64,
    world: Affine,
}

impl Placed {
    fn of(doc: &Document, id: NodeId) -> Option<Self> {
        let n = doc.node(id)?;
        let (layout, dy) = figcraft_text::layout_node(n)?;
        Some(Self { layout, dy, world: doc.world_transform(id) })
    }

    /// Layout point (`x`, `y`) on the page (on the path, for text on a path).
    fn page(&self, x: f64, y: f64) -> [f64; 2] {
        let q = self.layout.warp_point(x, y);
        let p = self.world * Point::new(q.x, q.y + self.dy);
        [p.x, p.y]
    }
}

/// The solid colour the next typed character gets (the one before the caret's, the first one's at
/// 0): its own fills when it has some, else the layer's; opaque. `None` when the topmost visible
/// paint isn't a solid (FigCraft's `caret_fill`).
fn caret_fill(n: &Node, caret: usize) -> Option<Color> {
    let t = n.kind.text()?;
    let style = t.style_at(caret.saturating_sub(1));
    let paints = style.fills.as_ref().unwrap_or(&n.fills);
    paints.iter().rev().find(|p| p.visible).and_then(|p| match &p.kind {
        PaintKind::Solid { color } => Some(color.with_alpha(1.0)),
        _ => None,
    })
}

/// The caret of a text without a solid fill: black on a light surface, white on a dark one. The
/// surface is the nearest layer around the text whose topmost visible fill is a solid at least
/// half opaque as drawn, else the page (FigCraft's `caret_fallback`).
fn caret_fallback(doc: &Document, id: NodeId) -> Color {
    let chain = doc.ancestors(id);
    // Each layer's opacity as drawn: its own times every container's above it.
    let drawn: Vec<f32> = {
        let mut acc = 1.0f32;
        let mut out: Vec<f32> = chain
            .iter()
            .rev()
            .map(|a| {
                acc *= doc.node(*a).map_or(1.0, |n| if n.opacity.is_finite() { n.opacity.clamp(0.0, 1.0) } else { 1.0 });
                acc
            })
            .collect();
        out.reverse();
        out
    };
    let under = chain.iter().zip(drawn).find_map(|(a, alpha)| {
        let n = doc.node(*a)?;
        match &n.kind {
            NodeKind::Page { background, .. } => Some(*background),
            _ => n.fills.iter().rev().find(|p| p.visible).and_then(|p| match &p.kind {
                PaintKind::Solid { color } if color.a * p.opacity * alpha >= 0.5 => Some(*color),
                _ => None,
            }),
        }
    });
    if under.is_some_and(Color::is_dark) { Color::new(1.0, 1.0, 1.0, 1.0) } else { Color::new(0.0, 0.0, 0.0, 1.0) }
}

fn build(doc: &Document, v: &figcraft_engine::ViewState, te: &TextEdit, composed: Option<((usize, usize), usize)>) -> Option<TextOverlay> {
    let n = doc.node(te.id)?;
    let text = Placed::of(doc, te.id)?;
    let layout = &text.layout;
    let on = |x: f64, y: f64| at(v, text.page(x, y));
    let (a, b) = (te.caret.min(te.anchor), te.caret.max(te.anchor));
    let selection = if a != b && composed.is_none() {
        layout.selection_rects(a, b).iter().map(|r| [on(r.x0, r.y0), on(r.x1, r.y0), on(r.x1, r.y1), on(r.x0, r.y1)]).collect()
    } else {
        Vec::new()
    };
    // The composition: underlined just below the baseline, across the composed characters only.
    let mut underline = Vec::new();
    if let Some((range, _)) = composed {
        for r in layout.selection_rects(range.0, range.1) {
            let Some(line) = layout.lines.iter().find(|l| (l.top - r.y0).abs() < 1e-6) else { continue };
            let x1 = layout
                .glyphs
                .get(line.glyph_start..line.glyph_end)
                .unwrap_or(&[])
                .iter()
                .filter(|g| g.char_end > g.char_start && g.char_start >= range.0 && g.char_end <= range.1)
                .map(|g| g.x + g.advance)
                .fold(r.x0, f64::max);
            let y = line.baseline + (line.top + line.height - line.baseline) * 0.35;
            underline.push([on(r.x0, y), on(x1, y)]);
        }
    }
    // The caret before character `index` (an empty layer: a line of default height at its origin).
    let index = composed.map_or(te.caret, |(_, cursor)| cursor);
    let (cx, li) = layout.caret(index);
    let caret = match layout.lines.get(li).or(layout.lines.last()) {
        Some(line) => [on(cx, line.top), on(cx, line.top + line.height)],
        None => {
            let p = on(0.0, 0.0);
            [p, [p[0], p[1] + 14.0 * v.zoom]]
        }
    };
    let color = caret_fill(n, index).unwrap_or_else(|| caret_fallback(doc, te.id));
    Some(TextOverlay {
        outline: node_quad(doc, v, te.id),
        selection,
        caret,
        caret_color: color.to_css_hex(),
        steady: a != b,
        underline,
        name: n.name.clone(),
    })
}

impl Bridge {
    /// The text being typed in, as the canvas draws it over the picture (with the IME's
    /// composition in it while there is one).
    pub(crate) fn text_overlay(&mut self) -> Option<TextOverlay> {
        let composed = self.composed().map(|c| (c.doc.clone(), (c.range, c.cursor)));
        let ds = self.session.ds().ok()?;
        let te = ds.text_edit.as_ref()?;
        match composed {
            Some((doc, c)) => build(&doc, &ds.view, te, Some(c)),
            None => build(&ds.doc, &ds.view, te, None),
        }
    }
}
