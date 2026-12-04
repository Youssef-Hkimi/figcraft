//! Roblox mode's device check: the layers of a frame as `studcraft_core::roblox::Item`s (what the
//! export keeps, where it sits, which are buttons and text), checked on each device, plus what the
//! exporter can't convert. Logic of `studcraft.roblox.check`.

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde_json::{Value, json};
use studcraft_core::roblox::{self, DEVICES, Device, Item, Rect, Severity};

use crate::{Options, export, is_clickable};

/// Deepest layer the check looks at (the export's own limit).
const MAX_DEPTH: usize = 64;

/// Params doc of `studcraft.roblox.check`.
pub const CHECK_PARAMS: &str = "{id? (a frame; default the screen the selection is in), devices?: [pc|phone|console] (default all)}  how the frame's Roblox export lands on each device: buttons too small to tap, text too small or too big, layers past the safe area or the TV edge, buttons under the phone's touch controls, and what the exporter can't convert → {frame, design: {width, height}, passed, devices: [{id, name, width, height, scale, area, safe, root, controls, passed, findings: [{device, rule, severity, node, name, message, fix}]}], export: [warning]}";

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
    let text = match &n.kind {
        NodeKind::Text(t) => Some(t.style.font_size.max(1.0)),
        _ => None,
    };
    out.push(Item {
        id: n.id.0,
        name: n.name.trim().to_string(),
        rect: Rect::new(b.x0 - origin.0, b.y0 - origin.1, b.x1 - b.x0, b.y1 - b.y0),
        depth,
        clickable: depth > 0 && is_clickable(&n.name),
        text,
    });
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

/// One device's result as JSON.
pub fn device_result(d: &Device, w: f64, h: f64, items: &[Item]) -> Value {
    let (p, findings) = roblox::check(d, w, h, items);
    let passed = !findings.iter().any(|f| f.severity == Severity::Fail);
    json!({
        "id": d.id, "name": d.name, "width": d.width, "height": d.height,
        "scale": p.scale, "area": p.area, "safe": p.safe, "root": p.root,
        "controls": roblox::controls(d), "passed": passed, "findings": findings,
    })
}

/// Run `studcraft.roblox.check` on layer `id` with the command's params.
pub fn run(doc: &Document, id: NodeId, params: &Value) -> Result<Value, String> {
    let p = match params {
        Value::Null => serde_json::Map::new(),
        Value::Object(m) => m.clone(),
        _ => return Err("params must be an object".into()),
    };
    if let Some(k) = p.keys().find(|k| !matches!(k.as_str(), "id" | "ids" | "devices")) {
        return Err(format!("unknown parameter `{k}`"));
    }
    let devices: Vec<&Device> = match p.get("devices") {
        None | Some(Value::Null) => DEVICES.iter().collect(),
        Some(Value::Array(list)) => {
            list.iter().map(|v| v.as_str().and_then(roblox::device).ok_or_else(|| format!("devices: {}", ids_hint()))).collect::<Result<_, _>>()?
        }
        Some(_) => return Err(format!("devices: a list of {}", ids_hint())),
    };
    let (w, h, items) = items(doc, id)?;
    let results: Vec<Value> = devices.iter().map(|d| device_result(d, w, h, &items)).collect();
    let passed = results.iter().all(|r| r["passed"] == true);
    let exported = export(doc, id, &Options::default())?;
    let frame = doc.node(id).map(|n| n.name.clone()).unwrap_or_default();
    Ok(json!({
        "frame": frame, "design": {"width": w, "height": h}, "passed": passed,
        "devices": results, "export": exported.warnings,
    }))
}

fn ids_hint() -> String {
    DEVICES.iter().map(|d| d.id).collect::<Vec<_>>().join("|")
}
