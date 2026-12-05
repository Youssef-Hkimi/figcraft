//! Roblox mode's device check: the layers of a frame as `studcraft_core::roblox::Item`s (what the
//! export keeps, where it sits, which are buttons and text), checked on each device, plus what the
//! exporter can't convert. Logic of `studcraft.roblox.check`.

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde_json::{Value, json};
use studcraft_core::roblox::{self, DEVICES, Device, Item, Rect, Severity, TextContent};

use crate::{Options, axes, export, is_clickable};

/// Deepest layer the check looks at (the export's own limit).
const MAX_DEPTH: usize = 64;

/// Params doc of `studcraft.roblox.check`.
pub const CHECK_PARAMS: &str = "{id? (a frame; default the screen the selection is in), devices?: [pc|phone|console] (default the project's), sizes?: [pc-1920x1080|pc-1366x768|pc-2560x1080|phone-844x390|phone-667x375|tablet-1024x768|console-1920x1080] (default every size of each device)}  how the frame's Roblox export lands on each screen size. Per size: main panels over 90% of the usable width or 78% of the height, buttons under 44 × 44 on touch screens, text under 14 px on phones and tablets or 18 px on console, text too big for its box (exported text never shrinks under 14 px), layers that run into a sibling or stick out of their parent, layers under the top bar, past the safe area or the 5% TV margin, buttons or information in the phone's thumbstick and jump corners. For the design: top-level layers sized in pixels instead of Scale, panels without a maximum size, square layers without an aspect-ratio lock. Each finding has a plain-words fix; also what the exporter can't convert → {frame, design: {width, height}, passed, devices: [{id, name, passed, design: [finding], sizes: [{id, name, width, height, area, safe, controls, passed, findings: [{device, size, rule, severity, node, name, message, fix}]}]}], export: [warning]}";

/// The frame's design size and its layers, parent first, as the export keeps them: hidden layers,
/// masks and vector shapes are left out with their children.
pub fn items(doc: &Document, root: NodeId) -> Result<(f64, f64, Vec<Item>), String> {
    let node = doc.node(root).ok_or_else(|| format!("no layer {}", root.0))?;
    if node.is_page() || matches!(node.kind, NodeKind::Text(_)) {
        return Err("check a frame, not a page or a text layer".into());
    }
    if !(node.width > 0.0 && node.height > 0.0) {
        return Err(format!("layer {} has no size", node.name));
    }
    let origin = doc.world_bounds(root).map_or((0.0, 0.0), |r| (r.x0, r.y0));
    let mut out = Vec::new();
    walk(doc, node, origin, 0, &mut out);
    Ok((node.width, node.height, out))
}

fn walk(doc: &Document, n: &Node, origin: (f64, f64), depth: usize, out: &mut Vec<Item>) {
    let Some(b) = doc.world_bounds(n.id) else { return };
    let (text, content) = match &n.kind {
        NodeKind::Text(t) => (Some(t.style.font_size.max(1.0)), Some(measure(t))),
        _ => (None, None),
    };
    let mut it = Item::new(n.id.0, n.name.trim(), Rect::new(b.x0 - origin.0, b.y0 - origin.1, b.x1 - b.x0, b.y1 - b.y0), depth);
    it.clickable = depth > 0 && is_clickable(&n.name);
    it.text = text;
    it.content = content;
    // Only top-level layers are placed by their constraints; deeper ones are always Scale.
    if depth == 1 {
        (it.h, it.v) = axes(n);
    }
    let cl = &n.child_layout;
    (it.min, it.max) = ((cl.min_w, cl.min_h), (cl.max_w, cl.max_h));
    it.aspect = n.constrain_proportions && n.width > 0.0 && n.height > 0.0;
    out.push(it);
    if text.is_some() || depth >= MAX_DEPTH {
        return;
    }
    for c in n.children.iter().filter_map(|c| doc.node(*c)) {
        let drawn = matches!(c.kind, NodeKind::Vector { .. } | NodeKind::Star { .. } | NodeKind::Polygon { .. } | NodeKind::BooleanOp { .. });
        if c.visible && !c.is_mask && !drawn {
            walk(doc, c, origin, depth + 1, out);
        }
    }
}

/// Text laid out at its design size with each paragraph on one line (StudCraft's own fonts, close
/// to but not exactly Roblox's).
fn measure(t: &figcraft_doc::TextData) -> TextContent {
    let l = figcraft_text::layout_cached(t, None, None);
    let lines = t.characters.lines().count().max(1);
    let words = t.characters.split_whitespace().count().max(lines);
    TextContent { w: l.width, h: l.height, lines, words }
}

/// The top-level frame (the Roblox screen) layer `id` is in: itself when it sits on the page.
pub fn screen_of(doc: &Document, id: NodeId) -> Option<NodeId> {
    let mut id = id;
    for _ in 0..10_000 {
        let n = doc.node(id)?;
        let parent = doc.node(n.parent?)?;
        if parent.is_page() {
            return (n.kind.is_frame_like() && n.width > 0.0 && n.height > 0.0).then_some(id);
        }
        id = parent.id;
    }
    None
}

/// One device's result as JSON: the design's own problems, then each screen size (all of the
/// device's sizes, or only those in `only`).
pub fn device_result(d: &Device, items: &[Item], only: Option<&[&Device]>) -> Value {
    let (design, sizes) = roblox::check_device(d, items);
    let sizes: Vec<Value> = sizes
        .iter()
        .filter(|s| only.is_none_or(|o| o.iter().any(|x| x.id == s.size.id)))
        .map(|s| {
            json!({
                "id": s.size.id, "name": s.size.name, "width": s.size.width, "height": s.size.height,
                "area": s.layout.area, "safe": s.layout.safe, "controls": roblox::controls(s.size),
                "passed": s.passed(), "findings": s.findings,
            })
        })
        .collect();
    let passed = !design.iter().any(|f| f.severity == Severity::Fail) && sizes.iter().all(|s| s["passed"] == true);
    json!({ "id": d.id, "name": d.name, "passed": passed, "design": design, "sizes": sizes })
}

/// Run `studcraft.roblox.check` on layer `id` with the command's params.
pub fn run(doc: &Document, id: NodeId, params: &Value) -> Result<Value, String> {
    let p = match params {
        Value::Null => serde_json::Map::new(),
        Value::Object(m) => m.clone(),
        _ => return Err("params must be an object".into()),
    };
    if let Some(k) = p.keys().find(|k| !matches!(k.as_str(), "id" | "ids" | "devices" | "sizes")) {
        return Err(format!("unknown parameter `{k}`"));
    }
    let mut devices: Vec<&Device> = match p.get("devices") {
        None | Some(Value::Null) => DEVICES.iter().collect(),
        Some(Value::Array(list)) => {
            list.iter().map(|v| v.as_str().and_then(roblox::device).ok_or_else(|| format!("devices: {}", ids_hint()))).collect::<Result<_, _>>()?
        }
        Some(_) => return Err(format!("devices: a list of {}", ids_hint())),
    };
    let sizes: Option<Vec<&Device>> = match p.get("sizes") {
        None | Some(Value::Null) => None,
        Some(Value::Array(list)) => Some(list.iter().map(|v| v.as_str().and_then(roblox::size).ok_or_else(sizes_hint)).collect::<Result<_, _>>()?),
        Some(_) => return Err(sizes_hint()),
    };
    // Sizes asked for: only their devices.
    if let Some(only) = &sizes {
        devices.retain(|d| only.iter().any(|s| s.device == d.id));
    }
    let (w, h, items) = items(doc, id)?;
    let results: Vec<Value> = devices.iter().map(|d| device_result(d, &items, sizes.as_deref())).collect();
    let passed = results.iter().all(|r| r["passed"] == true);
    let exported = export(doc, id, &Options::default())?;
    let frame = doc.node(id).map(|n| n.name.clone()).unwrap_or_default();
    Ok(json!({
        "frame": frame, "design": {"width": w, "height": h}, "passed": passed,
        "devices": results, "export": exported.warnings,
    }))
}

fn sizes_hint() -> String {
    format!("sizes: a list of {}", roblox::SIZES.iter().map(|s| s.id).collect::<Vec<_>>().join("|"))
}

fn ids_hint() -> String {
    DEVICES.iter().map(|d| d.id).collect::<Vec<_>>().join("|")
}
