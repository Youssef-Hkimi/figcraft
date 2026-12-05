//! FigCraft frame → Roblox instance tree. Follows FigCraft's own code generators
//! (`crates/engine/src/dev/codegen`): walk the layer tree once, map each layer's box, fills,
//! strokes, corners, auto layout and text to the target's nearest construct, and say what the
//! target cannot show instead of dropping it silently.
//!
//! Sizes (`studcraft_core::roblox::layout` places them the same way for the checks): a screen frame
//! (a device's screen size) fills the ScreenGui; any other root frame is one panel, centred, keeping
//! its shape and never past its design size. Each top-level layer is placed by its constraints: Scale follows the screen,
//! left, right, centre and left-and-right keep pixels (Offset). Everything deeper is in Scale
//! relative to its parent. A layer's minimum and maximum size become a UISizeConstraint and its
//! aspect-ratio lock a UIAspectRatioConstraint (it then keeps its shape, as large as fits). Text
//! scales with its box (`TextScaled`, at most the design font size and at least `TEXT_FLOOR`, or the
//! design size when smaller). Stroke widths stay in pixels.

use std::collections::BTreeMap;

use figcraft_color::{Color, GradientKind, ImageScaleMode, Paint, PaintKind};
use figcraft_doc::{
    CrossAlign, Document, EffectKind, HConstraint, LayoutMode, LetterSpacing, LineHeight, MainAlign, Node, NodeId, NodeKind, StrokeAlign, StrokeJoin,
    TextAlignH, TextAlignV, TextCase, VConstraint,
};
use figcraft_geom::{Point, Rect};

use studcraft_core::roblox::{Axis, PANEL_FILL, TEXT_FLOOR, is_screen, top_axis};

use crate::tree::{Inst, Prop};

/// A size limit with no limit on that side (Roblox's own default is infinite).
const NO_LIMIT: f64 = 100_000.0;
/// Deepest layer nesting exported; deeper layers are left out with a warning.
const MAX_DEPTH: usize = 64;
/// Roblox allows at most 20 keypoints in a ColorSequence or NumberSequence.
const MAX_KEYPOINTS: usize = 20;
/// Font families shipped with Roblox, by their asset name. A design family matches one when the
/// names agree ignoring case and spaces; `Fredoka` maps to `FredokaOne`.
const ROBLOX_FAMILIES: &[&str] = &[
    "AccanthisADFStd",
    "AmaticSC",
    "Arimo",
    "Balthazar",
    "Bangers",
    "BuilderSans",
    "Creepster",
    "DenkOne",
    "Fondamento",
    "FredokaOne",
    "GothamSSm",
    "Grenze",
    "IndieFlower",
    "Inconsolata",
    "JosefinSans",
    "Jura",
    "Kalam",
    "LuckiestGuy",
    "Merriweather",
    "Michroma",
    "Montserrat",
    "Nunito",
    "Oswald",
    "PatrickHand",
    "PermanentMarker",
    "PressStart2P",
    "Roboto",
    "RobotoCondensed",
    "RobotoMono",
    "Sarpanch",
    "SourceSansPro",
    "SpecialElite",
    "TitilliumWeb",
    "Ubuntu",
];
const FALLBACK_FAMILY: &str = "BuilderSans";

/// What the caller can tune.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Image content hash (as FigCraft stores it) → Roblox asset (`rbxassetid://N` or just `N`).
    pub assets: BTreeMap<String, String>,
    /// ScreenGui name; default: the frame's name plus `Gui`.
    pub gui_name: Option<String>,
}

/// The result: the ScreenGui and what could not be exported exactly.
#[derive(Clone, Debug)]
pub struct Export {
    pub gui: Inst,
    pub warnings: Vec<String>,
}

/// Export the layer `root` (a frame, group or component) as a ScreenGui.
pub fn export(doc: &Document, root: NodeId, opts: &Options) -> Result<Export, String> {
    let node = doc.node(root).ok_or_else(|| format!("no layer {}", root.0))?;
    if node.is_page() {
        return Err("export a frame, not a page".into());
    }
    if matches!(node.kind, NodeKind::Text(_)) {
        return Err("export a frame: a text layer can't be a screen".into());
    }
    if !(node.width > 0.0 && node.height > 0.0) {
        return Err(format!("layer {} has no size", node.name));
    }
    let mut cx = Cx { doc, opts, warnings: Vec::new() };
    let gui_name = opts.gui_name.clone().unwrap_or_else(|| gui_name_for(&node.name));
    let mut gui = Inst::new("ScreenGui", gui_name);
    gui.set("ResetOnSpawn", Prop::Bool(false))
        .set("ZIndexBehavior", Prop::Enum("ZIndexBehavior", "Sibling"))
        .set("IgnoreGuiInset", Prop::Bool(false));
    let mut frame = cx.layer(node, None, 1.0, 0)?;
    frame.props.retain(|(k, _)| *k != "Rotation" && *k != "LayoutOrder");
    frame.children.retain(|c| !matches!(c.class, "UISizeConstraint" | "UIAspectRatioConstraint"));
    if is_screen(node.width, node.height) {
        // A screen frame is the screen: it fills the ScreenGui and draws nothing itself (its fill
        // would cover the game); each top-level layer sizes itself (constraints, size limits and
        // aspect lock), so the GUI fits every screen shape.
        frame.props.retain(|(k, _)| !matches!(*k, "Position" | "AnchorPoint" | "BackgroundColor3"));
        frame.children.retain(|c| !matches!(c.class, "UIGradient" | "UIStroke" | "UICorner"));
        frame.set("Size", Prop::UDim2(1.0, 0.0, 1.0, 0.0)).set("BackgroundTransparency", Prop::Num(1.0));
        if visible(&node.fills).next().is_some() {
            cx.warn(node, "the screen's own fill is only a backdrop here: it isn't exported (put a full-screen layer inside for a background)");
        }
    } else {
        // Any other frame is one panel: centred, as large as fits, never past its design size.
        frame.set("AnchorPoint", Prop::Vector2(0.5, 0.5));
        frame.set("Position", Prop::UDim2(0.5, 0.0, 0.5, 0.0));
        frame.set("Size", Prop::UDim2(PANEL_FILL.0, 0.0, PANEL_FILL.1, 0.0));
        let mut aspect = Inst::new("UIAspectRatioConstraint", "AspectRatio");
        aspect.set("AspectRatio", Prop::Num(round(node.width / node.height, 4)));
        let mut max = Inst::new("UISizeConstraint", "DesignSize");
        max.set("MaxSize", Prop::Vector2(round(node.width, 1), round(node.height, 1)));
        frame.children.insert(0, max);
        frame.children.insert(0, aspect);
    }
    gui.children.push(frame);
    drop_defaults(&mut gui);
    Ok(Export { gui, warnings: cx.warnings })
}

/// Leaves out properties set to Roblox's own default, so the build script stays short.
fn drop_defaults(inst: &mut Inst) {
    inst.props.retain(|(k, v)| {
        !matches!(
            (*k, v),
            ("Position", Prop::UDim2(a, b, c, d)) if [*a, *b, *c, *d] == [0.0; 4]
        ) && !matches!((*k, v), ("BackgroundTransparency" | "ImageTransparency", Prop::Num(x)) if *x == 0.0)
    });
    for c in &mut inst.children {
        drop_defaults(c);
    }
}

/// `Shop` → `ShopGui`; a name that already ends in `Gui` stays.
pub fn gui_name_for(name: &str) -> String {
    let base: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    let base = if base.is_empty() { "StudCraft".to_string() } else { base };
    if base.ends_with("Gui") { base } else { format!("{base}Gui") }
}

struct Cx<'a> {
    doc: &'a Document,
    opts: &'a Options,
    warnings: Vec<String>,
}

/// The parent's box in page space and whether it lays its children out in a list.
#[derive(Clone, Copy)]
struct ParentBox {
    origin: Point,
    w: f64,
    h: f64,
    list: bool,
    /// The parent is the screen (the root frame): its children are the top-level layers.
    screen: bool,
}

impl Cx<'_> {
    fn warn(&mut self, n: &Node, what: impl AsRef<str>) {
        let line = format!("{}: {}", path_name(n), what.as_ref());
        if !self.warnings.contains(&line) {
            self.warnings.push(line);
        }
    }

    /// One layer and its subtree. `alpha` is the opacity inherited from the layers above it.
    fn layer(&mut self, n: &Node, parent: Option<ParentBox>, alpha: f64, depth: usize) -> Result<Inst, String> {
        let alpha = alpha * f64::from(n.opacity).clamp(0.0, 1.0);
        let mut inst = match &n.kind {
            NodeKind::Text(_) => self.text(n, alpha),
            _ => self.boxed(n, alpha),
        };
        self.place(n, parent, &mut inst);
        if !n.visible {
            inst.set("Visible", Prop::Bool(false));
        }
        self.effects(n);
        if matches!(n.kind, NodeKind::Text(_)) {
            return Ok(inst);
        }
        if depth >= MAX_DEPTH && !n.children.is_empty() {
            self.warn(n, "nested too deep; its layers are left out");
            return Ok(inst);
        }
        let me = self.own_box(n);
        let list = self.list_layout(n, &mut inst, me);
        let mut order = 0;
        for &cid in &n.children {
            let Some(c) = self.doc.node(cid) else { continue };
            if !self.exportable(c) {
                continue;
            }
            if list && c.child_layout.absolute {
                self.warn(c, "absolute position inside auto layout: Roblox's list layout places it in the row");
            }
            order += 1;
            let screen = depth == 0 && is_screen(n.width, n.height);
            let mut child = self.layer(c, Some(ParentBox { list, screen, ..me }), alpha, depth + 1)?;
            child.set("ZIndex", Prop::Num(f64::from(order)));
            if list {
                child.set("LayoutOrder", Prop::Num(f64::from(order)));
            }
            inst.children.push(child);
        }
        Ok(inst)
    }

    /// Whether a child layer becomes an instance; masks and vector shapes are reported and skipped.
    fn exportable(&mut self, c: &Node) -> bool {
        if c.is_mask {
            self.warn(c, "masks can't be exported; left out");
            return false;
        }
        match c.kind {
            NodeKind::Vector { .. } | NodeKind::Star { .. } | NodeKind::Polygon { .. } | NodeKind::BooleanOp { .. } => {
                self.warn(c, "vector shapes can't be drawn by Roblox GUI; left out (use an image)");
                false
            }
            _ => true,
        }
    }

    fn own_box(&self, n: &Node) -> ParentBox {
        let origin = self.doc.world_bounds(n.id).map_or(Point::ZERO, |r: Rect| Point::new(r.x0, r.y0));
        ParentBox { origin, w: n.width.max(1e-6), h: n.height.max(1e-6), list: false, screen: false }
    }

    /// Position and size in Scale relative to the parent box; a rotated layer turns around its centre.
    fn place(&mut self, n: &Node, parent: Option<ParentBox>, inst: &mut Inst) {
        let Some(p) = parent else { return };
        let xf = self.doc.world_transform(n.id);
        let [a, b, ..] = xf.as_coeffs();
        let angle = b.atan2(a).to_degrees();
        let (sw, sh) = (n.width / p.w, n.height / p.h);
        if angle.abs() > 0.01 {
            let c = xf * Point::new(n.width / 2.0, n.height / 2.0);
            inst.set("AnchorPoint", Prop::Vector2(0.5, 0.5));
            if !p.list {
                inst.set("Position", Prop::UDim2(round((c.x - p.origin.x) / p.w, 4), 0.0, round((c.y - p.origin.y) / p.h, 4), 0.0));
            }
            inst.set("Rotation", Prop::Num(round(angle, 2)));
        } else if p.screen {
            // A top-level layer: placed by its constraints (Scale or pixels).
            let r = self.doc.world_bounds(n.id).unwrap_or_default();
            let (h, v) = axes(n);
            let (ax, (pxs, pxo), (sxs, sxo)) = top_axis(h, r.x0 - p.origin.x, r.x1 - r.x0, p.w);
            let (ay, (pys, pyo), (sys, syo)) = top_axis(v, r.y0 - p.origin.y, r.y1 - r.y0, p.h);
            if ax != 0.0 || ay != 0.0 {
                inst.set("AnchorPoint", Prop::Vector2(ax, ay));
            }
            inst.set("Position", Prop::UDim2(round(pxs, 4), round(pxo, 1), round(pys, 4), round(pyo, 1)));
            inst.set("Size", Prop::UDim2(round(sxs, 4), round(sxo, 1), round(sys, 4), round(syo, 1)));
            self.limits(n, inst);
            return;
        } else if !p.list {
            let r = self.doc.world_bounds(n.id).unwrap_or_default();
            // A layer with size limits shrinks and grows around its centre.
            let a = if limited(n) { 0.5 } else { 0.0 };
            if a != 0.0 {
                inst.set("AnchorPoint", Prop::Vector2(a, a));
            }
            let (x, y) = (r.x0 + a * (r.x1 - r.x0) - p.origin.x, r.y0 + a * (r.y1 - r.y0) - p.origin.y);
            inst.set("Position", Prop::UDim2(round(x / p.w, 4), 0.0, round(y / p.h, 4), 0.0));
        }
        inst.set("Size", Prop::UDim2(round(sw, 4), 0.0, round(sh, 4), 0.0));
        self.limits(n, inst);
    }

    /// The layer's size limits and aspect-ratio lock as Roblox constraints.
    fn limits(&mut self, n: &Node, inst: &mut Inst) {
        let cl = &n.child_layout;
        if cl.min_w.is_some() || cl.min_h.is_some() || cl.max_w.is_some() || cl.max_h.is_some() {
            let mut c = Inst::new("UISizeConstraint", "SizeLimit");
            if cl.min_w.is_some() || cl.min_h.is_some() {
                c.set("MinSize", Prop::Vector2(round(cl.min_w.unwrap_or(0.0), 1), round(cl.min_h.unwrap_or(0.0), 1)));
            }
            if cl.max_w.is_some() || cl.max_h.is_some() {
                c.set("MaxSize", Prop::Vector2(round(cl.max_w.unwrap_or(NO_LIMIT), 1), round(cl.max_h.unwrap_or(NO_LIMIT), 1)));
            }
            inst.children.push(c);
        }
        if n.constrain_proportions && n.width > 0.0 && n.height > 0.0 {
            let mut c = Inst::new("UIAspectRatioConstraint", "AspectRatio");
            c.set("AspectRatio", Prop::Num(round(n.width / n.height, 4)));
            c.set("AspectType", Prop::Enum("AspectType", "FitWithinMaxSize"));
            inst.children.push(c);
        }
    }

    /// A frame, group or shape: Frame, TextButton (name ends in `Button` or `Tab`), ImageLabel or
    /// ImageButton (image fill), with its fill, corners and stroke.
    fn boxed(&mut self, n: &Node, alpha: f64) -> Inst {
        let image = visible(&n.fills).find_map(|p| match &p.kind {
            PaintKind::Image(img) => Some((img.clone(), f64::from(p.opacity))),
            _ => None,
        });
        let clickable = is_clickable(&n.name);
        let class = match (clickable, image.is_some()) {
            (true, true) => "ImageButton",
            (true, false) => "TextButton",
            (false, true) => "ImageLabel",
            (false, false) => "Frame",
        };
        let mut inst = Inst::new(class, n.name.trim());
        inst.set("BorderSizePixel", Prop::Num(0.0));
        if class == "TextButton" {
            inst.set("Text", Prop::Str(String::new())).set("AutoButtonColor", Prop::Bool(false));
        }
        if let Some((img, opacity)) = &image {
            let asset = self.asset(n, &img.image);
            inst.set("Image", Prop::Str(asset));
            inst.set("ImageTransparency", Prop::Num(round(1.0 - opacity * alpha, 3)));
            let scale = match img.scale_mode {
                ImageScaleMode::Fit => "Fit",
                ImageScaleMode::Fill | ImageScaleMode::Crop => "Crop",
                ImageScaleMode::Tile => "Tile",
            };
            inst.set("ScaleType", Prop::Enum("ScaleType", scale));
        }
        let fill: Vec<&Paint> = visible(&n.fills).filter(|p| !matches!(p.kind, PaintKind::Image(_) | PaintKind::Pattern(_))).collect();
        if fill.len() > 1 {
            self.warn(n, "several fills: Roblox shows one; the top one is used");
        }
        if visible(&n.fills).any(|p| matches!(p.kind, PaintKind::Pattern(_))) {
            self.warn(n, "pattern fill can't be exported; left out");
        }
        match fill.last() {
            Some(p) => self.background(n, p, alpha, &mut inst),
            None => {
                inst.set("BackgroundTransparency", Prop::Num(1.0));
            }
        }
        if n.clip && !n.children.is_empty() {
            inst.set("ClipsDescendants", Prop::Bool(true));
        }
        if matches!(n.kind, NodeKind::Line) {
            // A line is its stroke: a thin bar in the stroke's colour.
            if let Some(c) = visible(&n.strokes).find_map(Paint::solid_color) {
                inst.set("BackgroundColor3", color3(c));
                inst.set("BackgroundTransparency", Prop::Num(round(1.0 - f64::from(c.a) * alpha, 3)));
            }
            return inst;
        }
        self.corners(n, &mut inst);
        if let Some(stroke) = self.stroke(n, alpha, "Border") {
            inst.children.push(stroke);
        }
        inst
    }

    fn background(&mut self, n: &Node, p: &Paint, alpha: f64, inst: &mut Inst) {
        match &p.kind {
            PaintKind::Solid { .. } => {
                let c = p.solid_color().unwrap_or(Color::WHITE);
                inst.set("BackgroundColor3", color3(c));
                inst.set("BackgroundTransparency", Prop::Num(round(1.0 - f64::from(c.a) * alpha, 3)));
            }
            PaintKind::Gradient(_) => {
                inst.set("BackgroundColor3", Prop::Color3(1.0, 1.0, 1.0));
                inst.set("BackgroundTransparency", Prop::Num(round(1.0 - alpha, 3)));
                if let Some(g) = self.gradient(n, p) {
                    inst.children.push(g);
                }
            }
            _ => {}
        }
    }

    /// A gradient paint as a UIGradient (linear; other kinds are drawn linear with a warning).
    fn gradient(&mut self, n: &Node, p: &Paint) -> Option<Inst> {
        let PaintKind::Gradient(g) = &p.kind else { return None };
        if g.kind != GradientKind::Linear {
            self.warn(n, "only linear gradients exist in Roblox; drawn linear");
        }
        let mut stops: Vec<(f64, Color)> = g.stops.iter().map(|s| (f64::from(s.position).clamp(0.0, 1.0), s.color)).collect();
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        if stops.is_empty() {
            return None;
        }
        if stops.len() > MAX_KEYPOINTS {
            self.warn(n, "more than 20 gradient stops; extra stops left out");
            stops.truncate(MAX_KEYPOINTS);
        }
        let opacity = f64::from(p.opacity);
        let colors = keypoints(&stops, |c| (round(f64::from(c.r), 4), round(f64::from(c.g), 4), round(f64::from(c.b), 4)));
        let alphas = keypoints(&stops, |c| round(1.0 - f64::from(c.a) * opacity, 3));
        let mut ui = Inst::new("UIGradient", "Gradient");
        ui.set("Color", Prop::ColorSeq(colors.into_iter().map(|(t, (r, g, b))| (t, r, g, b)).collect()));
        if alphas.iter().any(|(_, a)| *a > 0.0) {
            ui.set("Transparency", Prop::NumberSeq(alphas));
        }
        let (dx, dy) = ((g.to.0 - g.from.0) * n.width, (g.to.1 - g.from.1) * n.height);
        let rotation = if dx.abs() < 1e-9 && dy.abs() < 1e-9 { 0.0 } else { dy.atan2(dx).to_degrees() };
        if rotation.abs() > 0.01 {
            ui.set("Rotation", Prop::Num(round(rotation, 2)));
        }
        Some(ui)
    }

    fn corners(&mut self, n: &Node, inst: &mut Inst) {
        let short = n.width.min(n.height).max(1e-6);
        let radius = match n.kind {
            NodeKind::Ellipse { .. } => short / 2.0,
            _ => {
                let r = n.corners.radii;
                let max = r.iter().copied().fold(0.0_f64, f64::max);
                if r.iter().any(|x| (x - max).abs() > 0.01) {
                    self.warn(n, "different corner radii: Roblox rounds all corners alike; the largest is used");
                }
                max
            }
        };
        if radius > 0.0 {
            let mut c = Inst::new("UICorner", "Corner");
            c.set("CornerRadius", Prop::UDim(round((radius / short).min(0.5), 4), 0.0));
            inst.children.push(c);
        }
    }

    /// The layer's stroke as a UIStroke (`mode` Border for boxes, Contextual for text).
    fn stroke(&mut self, n: &Node, alpha: f64, mode: &'static str) -> Option<Inst> {
        let paint = visible(&n.strokes).last()?;
        if n.stroke.weight <= 0.0 {
            return None;
        }
        let color = match &paint.kind {
            PaintKind::Solid { .. } => paint.solid_color(),
            PaintKind::Gradient(g) => {
                self.warn(n, "gradient stroke: Roblox strokes take one colour here; the first stop is used");
                g.stops.first().map(|s| s.color.with_alpha(s.color.a * paint.opacity))
            }
            _ => None,
        }?;
        if n.stroke.sides.is_some() {
            self.warn(n, "per-side stroke weights: Roblox strokes all sides alike");
        }
        if !n.stroke.dashes.is_empty() {
            self.warn(n, "dashed stroke: drawn solid");
        }
        let mut s = Inst::new("UIStroke", "Stroke");
        s.set("ApplyStrokeMode", Prop::Enum("ApplyStrokeMode", mode))
            .set("Color", color3(color))
            .set("Thickness", Prop::Num(round(n.stroke.weight, 2)));
        let t = round(1.0 - f64::from(color.a) * alpha, 3);
        if t > 0.0 {
            s.set("Transparency", Prop::Num(t));
        }
        s.set(
            "LineJoinMode",
            Prop::Enum(
                "LineJoinMode",
                match n.stroke.join {
                    StrokeJoin::Round => "Round",
                    StrokeJoin::Bevel => "Bevel",
                    StrokeJoin::Miter => "Miter",
                },
            ),
        );
        if mode == "Border" {
            // Newer Studio builds place a border stroke inside, centred or outside the edge.
            let at = match n.stroke.align {
                StrokeAlign::Inside => "Inner",
                StrokeAlign::Center => "Center",
                StrokeAlign::Outside => "Outer",
            };
            s.set("BorderStrokePosition", Prop::Enum("BorderStrokePosition", at));
        }
        Some(s)
    }

    /// Auto layout as UIListLayout + UIPadding (Scale, so they shrink with the screen). Returns
    /// whether the children are laid out by the list.
    fn list_layout(&mut self, n: &Node, inst: &mut Inst, me: ParentBox) -> bool {
        let Some(l) = &n.layout else { return false };
        let horizontal = match l.mode {
            LayoutMode::Horizontal => true,
            LayoutMode::Vertical => false,
            LayoutMode::Grid => {
                self.warn(n, "grid auto layout: kept as fixed positions");
                return false;
            }
        };
        let mut list = Inst::new("UIListLayout", "List");
        list.set("FillDirection", Prop::Enum("FillDirection", if horizontal { "Horizontal" } else { "Vertical" }))
            .set("SortOrder", Prop::Enum("SortOrder", "LayoutOrder"));
        let main_size = if horizontal { me.w } else { me.h };
        if l.gap.abs() > 0.0 {
            list.set("Padding", Prop::UDim(round(l.gap / main_size, 4), 0.0));
        }
        let main = match l.main_align {
            MainAlign::Min | MainAlign::SpaceBetween | MainAlign::SpaceAround | MainAlign::SpaceEvenly => 0,
            MainAlign::Center => 1,
            MainAlign::Max => 2,
        };
        let cross = match l.cross_align {
            CrossAlign::Min => 0,
            CrossAlign::Center => 1,
            CrossAlign::Max => 2,
            CrossAlign::Baseline => {
                self.warn(n, "baseline alignment: centred in Roblox");
                1
            }
        };
        let h_items = ["Left", "Center", "Right"];
        let v_items = ["Top", "Center", "Bottom"];
        let (h, v) = if horizontal { (h_items[main], v_items[cross]) } else { (h_items[cross], v_items[main]) };
        list.set("HorizontalAlignment", Prop::Enum("HorizontalAlignment", h)).set("VerticalAlignment", Prop::Enum("VerticalAlignment", v));
        let flex = match l.main_align {
            MainAlign::SpaceBetween => Some("SpaceBetween"),
            MainAlign::SpaceAround => Some("SpaceAround"),
            MainAlign::SpaceEvenly => Some("SpaceEvenly"),
            _ => None,
        };
        if let Some(f) = flex {
            list.set(if horizontal { "HorizontalFlex" } else { "VerticalFlex" }, Prop::Enum("UIFlexAlignment", f));
        }
        if l.wrap {
            list.set("Wraps", Prop::Bool(true));
        }
        inst.children.push(list);
        let [top, right, bottom, left] = l.padding;
        if [top, right, bottom, left].iter().any(|p| p.abs() > 0.0) {
            let mut pad = Inst::new("UIPadding", "Padding");
            for (key, v, size) in
                [("PaddingTop", top, me.h), ("PaddingRight", right, me.w), ("PaddingBottom", bottom, me.h), ("PaddingLeft", left, me.w)]
            {
                if v.abs() > 0.0 {
                    pad.set(key, Prop::UDim(round(v / size, 4), 0.0));
                }
            }
            inst.children.push(pad);
        }
        true
    }

    /// A text layer: a TextLabel (TextButton when named `…Button`); with a drop shadow, a clear
    /// holder named like the layer holding a `Shadow` label and the `Text` label (Roblox text has
    /// no shadow of its own).
    fn text(&mut self, n: &Node, alpha: f64) -> Inst {
        let shadow = n.effects.iter().filter(|e| e.visible).find_map(|e| match &e.kind {
            EffectKind::DropShadow(s) => Some(s.clone()),
            _ => None,
        });
        let class = if is_clickable(&n.name) { "TextButton" } else { "TextLabel" };
        let mut label = self.label(n, class, alpha, None);
        let Some(s) = shadow else {
            label.name = n.name.trim().to_string();
            return label;
        };
        if s.radius > 0.5 {
            self.warn(n, "blurred text shadow: drawn hard");
        }
        let mut holder = Inst::new("Frame", n.name.trim());
        holder.set("BackgroundTransparency", Prop::Num(1.0)).set("BorderSizePixel", Prop::Num(0.0));
        let mut shade = self.label(n, "TextLabel", alpha, Some(s.color));
        shade.name = "Shadow".into();
        let (w, h) = (n.width.max(1e-6), n.height.max(1e-6));
        shade.set("Position", Prop::UDim2(round(s.offset.0 / w, 4), 0.0, round(s.offset.1 / h, 4), 0.0));
        shade.set("Size", Prop::UDim2(1.0, 0.0, 1.0, 0.0));
        shade.set("ZIndex", Prop::Num(1.0));
        label.name = "Text".into();
        label.set("Size", Prop::UDim2(1.0, 0.0, 1.0, 0.0));
        label.set("ZIndex", Prop::Num(2.0));
        holder.children.push(shade);
        holder.children.push(label);
        holder
    }

    /// The label itself; `tint` paints all of it (text and outline) one colour, for a shadow.
    fn label(&mut self, n: &Node, class: &'static str, alpha: f64, tint: Option<Color>) -> Inst {
        let mut inst = Inst::new(class, n.name.trim());
        let Some(t) = n.kind.text() else { return inst };
        let style = &t.style;
        if t.runs.iter().any(|r| r.style != *style) {
            self.warn(n, "mixed text styles: Roblox gets the first style for all of it");
        }
        if matches!(style.letter_spacing, LetterSpacing::Pixels(v) | LetterSpacing::Percent(v) if v.abs() > 0.01) {
            self.warn(n, "letter spacing can't be exported");
        }
        let chars = match style.case {
            TextCase::Upper => t.characters.to_uppercase(),
            TextCase::Lower => t.characters.to_lowercase(),
            _ => t.characters.clone(),
        };
        inst.set("BackgroundTransparency", Prop::Num(1.0)).set("BorderSizePixel", Prop::Num(0.0)).set("Text", Prop::Str(chars));
        if class == "TextButton" {
            inst.set("AutoButtonColor", Prop::Bool(false));
        }
        let (family, known) = roblox_family(&style.font_family);
        if !known {
            self.warn(n, format!("font {} isn't in Roblox; {FALLBACK_FAMILY} is used", style.font_family));
        }
        let (weight, italic) = weight_of(&style.font_style);
        inst.set("FontFace", Prop::Font(family, weight, if italic { "Italic" } else { "Normal" }));
        let fills = style.fills.as_ref().filter(|f| !f.is_empty()).unwrap_or(&n.fills);
        let top = visible(fills).last();
        let mut gradient = None;
        let color = match (tint, top) {
            (Some(c), _) => c,
            (None, Some(p)) if matches!(p.kind, PaintKind::Gradient(_)) => {
                gradient = self.gradient(n, p);
                Color::WHITE
            }
            (None, Some(p)) => p.solid_color().unwrap_or(Color::BLACK),
            (None, None) => Color::BLACK.with_alpha(0.0),
        };
        inst.set("TextColor3", color3(color));
        let t_alpha = round(1.0 - f64::from(color.a) * alpha, 3);
        if t_alpha > 0.0 {
            inst.set("TextTransparency", Prop::Num(t_alpha));
        }
        let size = style.font_size.max(1.0);
        // Scaled text always wraps: Roblox sizes scaled, unwrapped text built before it is placed
        // in the game far too small (seen in Studio, 2026-12-04). A one-line design text still
        // fits on one line at its design size, so wrapping changes nothing there.
        inst.set("TextScaled", Prop::Bool(true)).set("TextWrapped", Prop::Bool(true));
        inst.set(
            "TextXAlignment",
            Prop::Enum(
                "TextXAlignment",
                match t.align_h {
                    TextAlignH::Left | TextAlignH::Justified => "Left",
                    TextAlignH::Center => "Center",
                    TextAlignH::Right => "Right",
                },
            ),
        );
        inst.set(
            "TextYAlignment",
            Prop::Enum(
                "TextYAlignment",
                match t.align_v {
                    TextAlignV::Top => "Top",
                    TextAlignV::Middle => "Center",
                    TextAlignV::Bottom => "Bottom",
                },
            ),
        );
        let line = match style.line_height {
            LineHeight::Auto => 1.0,
            LineHeight::Pixels(px) => px / size,
            LineHeight::Percent(p) => p / 100.0,
        };
        if (line - 1.0).abs() > 0.01 && line.is_finite() {
            inst.set("LineHeight", Prop::Num(round(line.clamp(1.0, 3.0), 3)));
        }
        let mut cap = Inst::new("UITextSizeConstraint", "TextSize");
        cap.set("MaxTextSize", Prop::Num(size.round())).set("MinTextSize", Prop::Num(TEXT_FLOOR.min(size).round()));
        inst.children.push(cap);
        if let Some(mut s) = self.stroke(n, alpha, "Contextual") {
            if let Some(c) = tint {
                s.set("Color", color3(c));
            }
            inst.children.push(s);
        }
        if tint.is_none()
            && let Some(g) = gradient
        {
            inst.children.push(g);
        }
        inst
    }

    /// Effects other than a text's drop shadow can't be drawn by Roblox GUI objects.
    fn effects(&mut self, n: &Node) {
        let is_text = matches!(n.kind, NodeKind::Text(_));
        for e in n.effects.iter().filter(|e| e.visible) {
            let what = match e.kind {
                EffectKind::DropShadow(_) if is_text => continue,
                EffectKind::DropShadow(_) => "drop shadow",
                EffectKind::InnerShadow(_) => "inner shadow",
                EffectKind::LayerBlur(_) => "layer blur",
                EffectKind::BackgroundBlur(_) => "background blur",
                EffectKind::Noise(_) => "noise",
                EffectKind::Texture(_) => "texture",
                EffectKind::Glass(_) => "glass",
            };
            self.warn(n, format!("{what} can't be drawn by Roblox GUI; left out"));
        }
    }

    fn asset(&mut self, n: &Node, hash: &str) -> String {
        match self.opts.assets.get(hash) {
            Some(id) if id.chars().all(|c| c.is_ascii_digit()) && !id.is_empty() => format!("rbxassetid://{id}"),
            Some(id) => id.clone(),
            None => {
                self.warn(n, format!("image {hash} has no Roblox asset id yet (pass it in `assets`)"));
                String::new()
            }
        }
    }
}

/// Paints that are shown.
fn visible(paints: &[Paint]) -> impl DoubleEndedIterator<Item = &Paint> {
    paints.iter().filter(|p| p.visible)
}

/// How a top-level layer is placed across and down, from its constraints.
pub fn axes(n: &Node) -> (Axis, Axis) {
    let h = match n.constraints.horizontal {
        HConstraint::Left => Axis::Start,
        HConstraint::Right => Axis::End,
        HConstraint::LeftRight => Axis::Stretch,
        HConstraint::Center => Axis::Center,
        HConstraint::Scale => Axis::Scale,
    };
    let v = match n.constraints.vertical {
        VConstraint::Top => Axis::Start,
        VConstraint::Bottom => Axis::End,
        VConstraint::TopBottom => Axis::Stretch,
        VConstraint::Center => Axis::Center,
        VConstraint::Scale => Axis::Scale,
    };
    (h, v)
}

/// The layer has a size limit or an aspect-ratio lock (it gets Roblox constraints).
pub fn limited(n: &Node) -> bool {
    let cl = &n.child_layout;
    n.constrain_proportions || cl.min_w.is_some() || cl.min_h.is_some() || cl.max_w.is_some() || cl.max_h.is_some()
}

/// The house naming contract: a layer whose name ends in `Button` or `Tab` is clickable.
pub fn is_clickable(name: &str) -> bool {
    let n = name.trim();
    n.ends_with("Button") || n.ends_with("Tab")
}

fn path_name(n: &Node) -> String {
    format!("{} ({})", n.name.trim(), n.id.0)
}

fn color3(c: Color) -> Prop {
    Prop::Color3(round(f64::from(c.r), 4), round(f64::from(c.g), 4), round(f64::from(c.b), 4))
}

pub(crate) fn round(v: f64, places: i32) -> f64 {
    if !v.is_finite() {
        return 0.0;
    }
    let k = 10f64.powi(places);
    let r = (v * k).round() / k;
    if r == 0.0 { 0.0 } else { r }
}

/// Keypoints from sorted stops, starting at time 0 and ending at time 1 as Roblox requires.
fn keypoints<T: Copy>(stops: &[(f64, Color)], f: impl Fn(Color) -> T) -> Vec<(f64, T)> {
    let mut out: Vec<(f64, T)> = Vec::new();
    for (i, (t, c)) in stops.iter().enumerate() {
        if i == 0 && *t > 0.0 {
            out.push((0.0, f(*c)));
        }
        out.push((round(*t, 4), f(*c)));
    }
    if let (Some(last), Some((_, c))) = (out.last().map(|k| k.0), stops.last())
        && last < 1.0
    {
        out.push((1.0, f(*c)));
    }
    // Keep times strictly increasing; Roblox refuses equal times only at the ends.
    out.dedup_by(|b, a| (a.0 - b.0).abs() < 1e-9 && (a.0 == 0.0 || a.0 == 1.0));
    if out.len() > MAX_KEYPOINTS {
        let end = out.len() - 1;
        let last = out[end];
        out.truncate(MAX_KEYPOINTS - 1);
        out.push(last);
    }
    out
}

/// A design font family as a Roblox family asset name, and whether Roblox has it.
pub fn roblox_family(family: &str) -> (String, bool) {
    let key: String = family.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    if key == "fredoka" {
        return ("FredokaOne".into(), true);
    }
    match ROBLOX_FAMILIES.iter().find(|f| f.to_ascii_lowercase() == key) {
        Some(f) => ((*f).to_string(), true),
        None => (FALLBACK_FAMILY.into(), false),
    }
}

/// A font style name (`SemiBold Italic`) as a Roblox FontWeight item and whether it is italic.
pub fn weight_of(style: &str) -> (&'static str, bool) {
    let s: String = style.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let italic = s.contains("italic") || s.contains("oblique");
    let weight = if s.contains("thin") || s.contains("hairline") {
        "Thin"
    } else if s.contains("extralight") || s.contains("ultralight") {
        "ExtraLight"
    } else if s.contains("light") {
        "Light"
    } else if s.contains("semibold") || s.contains("demibold") {
        "SemiBold"
    } else if s.contains("extrabold") || s.contains("ultrabold") {
        "ExtraBold"
    } else if s.contains("black") || s.contains("heavy") {
        "Heavy"
    } else if s.contains("bold") {
        "Bold"
    } else if s.contains("medium") {
        "Medium"
    } else {
        "Regular"
    };
    (weight, italic)
}
