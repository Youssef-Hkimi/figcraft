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
pub const CHECK_PARAMS: &str = "{id? (a frame; default the screen the selection is in), devices?: [pc|phone|console] (default the project's), sizes?: [pc-1920x1080|pc-1366x768|pc-2560x1080|phone-844x390|phone-667x375|tablet-1024x768|console-1920x1080] (default every size of each device), detail? (true: every size's full result)}  how the frame's Roblox export lands on each screen size. Per size: main panels over 90% of the usable width or 78% of the height, buttons under 44 × 44 on touch screens, text under 14 px on phones and tablets or 18 px on console, text too big for its box (exported text never shrinks under 14 px), layers that run into a sibling or stick out of their parent, layers under the top bar, past the safe area or the 5% TV margin, buttons or information in the phone's thumbstick and jump corners. For the design: top-level layers sized in pixels instead of Scale, panels without a maximum size, square layers without an aspect-ratio lock. Each finding has a plain-words fix; also what the exporter can't convert. Short answer (default): each problem once, failures first, at most 30 → {frame, passed, devices: [{id, passed, problems}], problems: [{node, name, rule, on: [size or device ids], problem, fix, warn?}], more?, export: [warning] (at most 10), exportMore?}. With detail: true → {frame, design: {width, height}, passed, devices: [{id, name, passed, design: [finding], sizes: [{id, name, width, height, area, safe, controls, passed, findings: [{device, size, rule, severity, node, name, message, fix}]}]}], export: [warning]}";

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
    if let Some(k) = p.keys().find(|k| !matches!(k.as_str(), "id" | "ids" | "devices" | "sizes" | "detail")) {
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
    let detail = match p.get("detail") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("detail: true or false".into()),
    };
    let (w, h, items) = items(doc, id)?;
    let exported = export(doc, id, &Options::default())?;
    let frame = doc.node(id).map(|n| n.name.clone()).unwrap_or_default();
    if !detail {
        let mut out = short(&devices, &items, sizes.as_deref());
        out["frame"] = json!(frame);
        let more = exported.warnings.len().saturating_sub(SHORT_EXPORT);
        out["export"] = json!(exported.warnings.into_iter().take(SHORT_EXPORT).collect::<Vec<_>>());
        if more > 0 {
            out["exportMore"] = json!(more);
        }
        return Ok(out);
    }
    let results: Vec<Value> = devices.iter().map(|d| device_result(d, &items, sizes.as_deref())).collect();
    let passed = results.iter().all(|r| r["passed"] == true);
    Ok(json!({
        "frame": frame, "design": {"width": w, "height": h}, "passed": passed,
        "devices": results, "export": exported.warnings,
    }))
}

/// Most problems the short answer lists; the rest are counted.
pub const SHORT_MAX: usize = 30;
/// Most export notes the short answer lists.
const SHORT_EXPORT: usize = 10;

/// The check in few words, for agents: each problem once (one layer, one rule) with the screen
/// sizes it shows on and the fix for the smallest of them, failures first, at most [`SHORT_MAX`].
pub fn short(devices: &[&Device], items: &[Item], only: Option<&[&Device]>) -> Value {
    struct Problem<'a> {
        at: usize,
        on: Vec<&'static str>,
        pick: &'a roblox::Finding,
        area: f64,
    }
    let order = |node: u64| items.iter().position(|i| i.id == node).unwrap_or(usize::MAX);
    let checks: Vec<(&Device, Vec<roblox::Finding>, Vec<roblox::SizeCheck>)> = devices
        .iter()
        .map(|d| {
            let (design, mut sizes) = roblox::check_device(d, items);
            sizes.retain(|s| only.is_none_or(|o| o.iter().any(|x| x.id == s.size.id)));
            (*d, design, sizes)
        })
        .collect();
    let mut problems: Vec<Problem> = Vec::new();
    let mut summary = Vec::new();
    for (d, design, sizes) in &checks {
        let found = design
            .iter()
            .map(|f| (f, d.id, f64::INFINITY))
            .chain(sizes.iter().flat_map(|s| s.findings.iter().map(|f| (f, s.size.id, s.size.width * s.size.height))));
        let mut fails = 0;
        for (f, on, area) in found {
            fails += usize::from(f.severity == Severity::Fail);
            match problems.iter_mut().find(|p| p.pick.node == f.node && p.pick.rule == f.rule) {
                Some(p) => {
                    if !p.on.contains(&on) {
                        p.on.push(on);
                    }
                    if area < p.area {
                        (p.pick, p.area) = (f, area);
                    }
                }
                None => problems.push(Problem { at: order(f.node), on: vec![on], pick: f, area }),
            }
        }
        let passed = !design.iter().chain(sizes.iter().flat_map(|s| s.findings.iter())).any(|f| f.severity == Severity::Fail);
        summary.push(json!({ "id": d.id, "passed": passed, "problems": fails }));
    }
    problems.sort_by_key(|p| (p.pick.severity != Severity::Fail, p.at));
    let more = problems.len().saturating_sub(SHORT_MAX);
    let list: Vec<Value> = problems
        .iter()
        .take(SHORT_MAX)
        .map(|p| {
            let mut v =
                json!({ "node": p.pick.node, "name": p.pick.name, "rule": p.pick.rule, "on": p.on, "problem": p.pick.message, "fix": p.pick.fix });
            if p.pick.severity == Severity::Warn {
                v["warn"] = json!(true);
            }
            v
        })
        .collect();
    let passed = summary.iter().all(|d| d["passed"] == true);
    let mut out = json!({ "passed": passed, "devices": summary, "problems": list });
    if more > 0 {
        out["more"] = json!(more);
    }
    out
}

fn sizes_hint() -> String {
    format!("sizes: a list of {}", roblox::SIZES.iter().map(|s| s.id).collect::<Vec<_>>().join("|"))
}

fn ids_hint() -> String {
    DEVICES.iter().map(|d| d.id).collect::<Vec<_>>().join("|")
}
