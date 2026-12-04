//! Gallery: every screen (a top-level frame, also one inside a section) and every reusable piece
//! (component or component set) of the open file, with where each piece is used and, on request,
//! how each screen fares on the Roblox devices (the same check as `studcraft.roblox.check`).

use figcraft_doc::{Document, Node, NodeId, NodeKind};
use serde_json::{Value, json};

pub const LIST_PARAMS: &str = "{kind?: all|screens|components (default all), query? (part of a name, any case), check?: bool (default false: add each screen's Roblox device check)}  the open file's screens and reusable pieces → {items: [{id, kind: screen|component, name, page, pageName, width, height, device?, uses?, variants?, check?: {passed, devices: [{id, passed, problems}]}}], counts: {screens, components}}";
pub const SHOW_PARAMS: &str = "{id}  go to a screen or piece on the canvas: its page, selected and zoomed to → {id, page}";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Screens,
    Components,
}

/// The visible top-level frames of `page`, and those one level down in its sections.
fn screens_of(doc: &Document, page: &Node) -> Vec<NodeId> {
    let mut out = Vec::new();
    for c in &page.children {
        let Some(n) = doc.node(*c) else { continue };
        match n.kind {
            NodeKind::Frame => out.push(*c),
            NodeKind::Section { .. } => out.extend(n.children.iter().copied().filter(|g| doc.node(*g).is_some_and(|g| matches!(g.kind, NodeKind::Frame)))),
            _ => {}
        }
    }
    out
}

/// The pages that aren't dividers, in order.
fn pages(doc: &Document) -> impl Iterator<Item = &Node> {
    doc.pages.iter().filter(|p| !doc.is_divider(**p)).filter_map(|p| doc.node(*p))
}

/// The Roblox device whose screen is exactly this size.
fn device_of(w: f64, h: f64) -> Option<&'static str> {
    studcraft_core::roblox::DEVICES.iter().find(|d| (d.width - w).abs() < 0.5 && (d.height - h).abs() < 0.5).map(|d| d.id)
}

/// A screen's device check, shortened to what a card shows.
fn check(doc: &Document, id: NodeId) -> Value {
    match studcraft_export::check::run(doc, id, &json!({})) {
        Ok(r) => {
            let devices: Vec<Value> = r["devices"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|d| json!({"id": d["id"], "passed": d["passed"], "problems": d["findings"].as_array().map_or(0, Vec::len)}))
                .collect();
            json!({"passed": r["passed"], "devices": devices})
        }
        Err(e) => json!({"error": e}),
    }
}

/// How many instances use component `id` (for a set: any of its variants).
fn uses(doc: &Document, n: &Node) -> usize {
    let targets: Vec<NodeId> = match n.kind {
        NodeKind::ComponentSet { .. } => n.children.clone(),
        _ => vec![n.id],
    };
    doc.nodes().filter(|m| matches!(&m.kind, NodeKind::Instance { component, .. } if targets.contains(component))).count()
}

fn page_name(doc: &Document, id: NodeId) -> (Option<u64>, String) {
    let page = doc.page_of(id);
    (page.map(|p| p.0), page.and_then(|p| doc.node(p)).map(|p| p.name.clone()).unwrap_or_default())
}

/// `studcraft.gallery.list`.
pub fn list(doc: &Document, params: &Value) -> Result<Value, String> {
    let filter = match params.get("kind").and_then(Value::as_str) {
        None | Some("all") => Filter::All,
        Some("screens") => Filter::Screens,
        Some("components") => Filter::Components,
        Some(other) => return Err(format!("kind `{other}`: all, screens or components")),
    };
    let query = params.get("query").and_then(Value::as_str).unwrap_or_default().trim().to_lowercase();
    let with_check = params.get("check").and_then(Value::as_bool).unwrap_or(false);
    let named = |n: &Node| query.is_empty() || n.name.to_lowercase().contains(&query);
    let mut items = Vec::new();
    let mut counts = (0usize, 0usize);
    for page in pages(doc) {
        for id in screens_of(doc, page) {
            let Some(n) = doc.node(id) else { continue };
            counts.0 += 1;
            if filter == Filter::Components || !named(n) {
                continue;
            }
            let mut item = json!({
                "id": id.0, "kind": "screen", "name": n.name, "page": page.id.0, "pageName": page.name,
                "width": n.width, "height": n.height, "device": device_of(n.width, n.height),
            });
            if with_check {
                item["check"] = check(doc, id);
            }
            items.push(item);
        }
    }
    // Reusable pieces anywhere in the file, in page order; a variant counts as part of its set.
    let page_order = |id: NodeId| doc.page_of(id).and_then(|p| doc.pages.iter().position(|q| *q == p)).unwrap_or(usize::MAX);
    let mut pieces: Vec<&Node> = doc
        .nodes()
        .filter(|n| match n.kind {
            NodeKind::ComponentSet { .. } => true,
            NodeKind::Component { .. } => !n.parent.and_then(|p| doc.node(p)).is_some_and(|p| matches!(p.kind, NodeKind::ComponentSet { .. })),
            _ => false,
        })
        .collect();
    pieces.sort_by_key(|n| (page_order(n.id), n.name.to_lowercase()));
    for n in pieces {
        counts.1 += 1;
        if filter == Filter::Screens || !named(n) {
            continue;
        }
        let (page, page_name) = page_name(doc, n.id);
        let variants = matches!(n.kind, NodeKind::ComponentSet { .. }).then_some(n.children.len());
        items.push(json!({
            "id": n.id.0, "kind": "component", "name": n.name, "page": page, "pageName": page_name,
            "width": n.width, "height": n.height, "uses": uses(doc, n), "variants": variants,
        }));
    }
    Ok(json!({"items": items, "counts": {"screens": counts.0, "components": counts.1}}))
}

/// How many screens and reusable pieces the file has (Home's numbers).
pub fn counts(doc: &Document) -> (usize, usize) {
    list(doc, &json!({}))
        .ok()
        .map(|v| (v["counts"]["screens"].as_u64().unwrap_or(0) as usize, v["counts"]["components"].as_u64().unwrap_or(0) as usize))
        .unwrap_or((0, 0))
}
