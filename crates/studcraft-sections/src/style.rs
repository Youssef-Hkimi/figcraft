//! Style: the open file's look as agents and people read it: its colour, text and effect styles
//! and the colours its layers use most. Read only: styles are made and edited in the Design panel
//! (or with `style.*` commands); v4's locked style and versions aren't built (the UI says so).

use std::collections::BTreeMap;

use figcraft_color::{Paint, PaintKind};
use figcraft_doc::{Document, LineHeight, StyleKind};
use serde_json::{Value, json};

pub const GET_PARAMS: &str = "{}  the open file's style: colour, text and effect styles and the colours its visible layers use most → {colors: [{id, name, description, hex, kind}], text: [{id, name, family, style, size, lineHeight}], effects: [{id, name, effects}], grids, used: [{hex, layers}]}";
pub const DESCRIBE_PARAMS: &str = "{}  the open file's style as Markdown to hand to an agent → {text}";
/// How many of the most used colours are listed.
const USED: usize = 12;

fn paint_kind(p: &Paint) -> &'static str {
    match p.kind {
        PaintKind::Solid { .. } => "solid",
        PaintKind::Gradient(_) => "gradient",
        PaintKind::Image(_) => "image",
        PaintKind::Pattern(_) => "pattern",
    }
}

fn solid_hex(p: &Paint) -> Option<String> {
    match p.kind {
        PaintKind::Solid { color } if p.visible => Some(color.to_css_hex()),
        _ => None,
    }
}

fn line_height(l: &LineHeight) -> Value {
    match l {
        LineHeight::Auto => json!("auto"),
        LineHeight::Pixels(px) => json!(format!("{px} px")),
        LineHeight::Percent(pc) => json!(format!("{pc}%")),
    }
}

/// The solid colours of visible layers' fills and strokes, most used first.
fn used_colors(doc: &Document) -> Vec<(String, usize)> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for n in doc.nodes().filter(|n| n.visible && !n.is_page()) {
        let mut mine: Vec<String> = n.fills.iter().chain(n.strokes.iter()).filter_map(solid_hex).collect();
        mine.sort();
        mine.dedup();
        for hex in mine {
            *seen.entry(hex).or_default() += 1;
        }
    }
    let mut out: Vec<(String, usize)> = seen.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out.truncate(USED);
    out
}

/// `studcraft.style.get`.
pub fn get(doc: &Document) -> Value {
    let (mut colors, mut text, mut effects, mut grids) = (Vec::new(), Vec::new(), Vec::new(), 0usize);
    for s in &doc.styles {
        match &s.kind {
            StyleKind::Paint { paints } => colors.push(json!({
                "id": s.id, "name": s.name, "description": s.description,
                "hex": paints.iter().find_map(solid_hex),
                "kind": paints.first().map_or("none", paint_kind),
            })),
            StyleKind::Text { style, .. } => text.push(json!({
                "id": s.id, "name": s.name, "family": style.font_family, "style": style.font_style,
                "size": style.font_size, "lineHeight": line_height(&style.line_height),
            })),
            StyleKind::Effect { effects: list } => {
                let kinds: Vec<Value> = list.iter().filter_map(|e| serde_json::to_value(e).ok()).map(|v| v["type"].clone()).collect();
                effects.push(json!({"id": s.id, "name": s.name, "effects": kinds}));
            }
            StyleKind::Grid { .. } => grids += 1,
        }
    }
    let used: Vec<Value> = used_colors(doc).into_iter().map(|(hex, n)| json!({"hex": hex, "layers": n})).collect();
    json!({"colors": colors, "text": text, "effects": effects, "grids": grids, "used": used})
}

/// `studcraft.style.describe`: the style as Markdown.
pub fn describe(doc: &Document) -> String {
    let s = get(doc);
    let rows = |key: &str| s[key].as_array().cloned().unwrap_or_default();
    let text_of = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let mut out = format!("# Style of \"{}\"\n\nRead from the file's styles. Use these values; don't invent new colours or type sizes.\n", doc.name);
    out.push_str("\n## Colour styles\n");
    let colors = rows("colors");
    if colors.is_empty() {
        out.push_str("- none yet\n");
    }
    for c in colors {
        let value = c["hex"].as_str().map_or_else(|| text_of(&c["kind"]), str::to_string);
        out.push_str(&format!("- {}: {value}\n", text_of(&c["name"])));
    }
    out.push_str("\n## Text styles\n");
    let text = rows("text");
    if text.is_empty() {
        out.push_str("- none yet\n");
    }
    for t in text {
        out.push_str(&format!("- {}: {} {} {} px, line height {}\n", text_of(&t["name"]), text_of(&t["family"]), text_of(&t["style"]), t["size"], text_of(&t["lineHeight"])));
    }
    let effects = rows("effects");
    if !effects.is_empty() {
        out.push_str("\n## Effect styles\n");
        for e in effects {
            let kinds: Vec<String> = e["effects"].as_array().into_iter().flatten().map(text_of).collect();
            out.push_str(&format!("- {}: {}\n", text_of(&e["name"]), kinds.join(", ")));
        }
    }
    out.push_str("\n## Colours used most\n");
    let used = rows("used");
    if used.is_empty() {
        out.push_str("- none yet\n");
    }
    for u in used {
        out.push_str(&format!("- {}: {} layers\n", text_of(&u["hex"]), u["layers"]));
    }
    out
}
