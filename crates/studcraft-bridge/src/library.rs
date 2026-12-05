//! The Gallery and Style pages: the open file's screens (top-level frames on every page), its
//! components, its styles and its variables, with pictures from the engine's own export
//! (`file.export`, PNG). Read only: styles are edited in the Design panel.

use figcraft_color::{Paint, PaintKind};
use figcraft_doc::props::EffectKind;
use figcraft_doc::styles::{StyleKind, VariableType, VariableValue};
use figcraft_doc::{Document, Node, NodeId, NodeKind};
use figcraft_engine::library;
use serde::Serialize;
use serde_json::json;
use studcraft_core::roblox::{self, Severity};

use crate::{Bridge, TabDot};

/// A screen or a component.
#[derive(Clone, Debug, Serialize)]
pub struct Card {
    pub id: String,
    pub name: String,
    /// `screen` (a top-level frame) or `component` (a component, or a set of variants).
    pub kind: &'static str,
    pub page: String,
    pub page_id: String,
    pub width: f64,
    pub height: f64,
    /// Larger is newer (layers get growing ids).
    pub order: u64,
    /// A screen's Roblox check on every device (in Roblox mode).
    pub dot: Option<TabDot>,
}

/// A style as the Style page shows it.
#[derive(Clone, Debug, Serialize)]
pub struct StyleCard {
    pub id: String,
    /// The whole slash name ("Brand/Primary").
    pub name: String,
    pub description: String,
    /// `paint`, `text`, `effect` or `grid`.
    pub kind: &'static str,
    /// Paint styles: each paint as CSS (a colour or a gradient), top last.
    pub swatches: Vec<String>,
    /// Text styles: the font for a sample.
    pub font: Option<Font>,
    /// In words: "Inter Bold 24/32", "Drop shadow 0, 4 blur 12".
    pub summary: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Font {
    pub family: String,
    pub style: String,
    pub size: f64,
}

/// A variable with its value in its collection's first mode.
#[derive(Clone, Debug, Serialize)]
pub struct VariableCard {
    pub id: String,
    pub name: String,
    pub collection: String,
    /// `color`, `number`, `string` or `boolean`.
    pub kind: &'static str,
    /// The value as text; a colour as CSS.
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Styles {
    pub styles: Vec<StyleCard>,
    pub variables: Vec<VariableCard>,
}

/// A paint as CSS: a colour, or a gradient's stops left to right.
fn css(p: &Paint) -> Option<String> {
    match &p.kind {
        PaintKind::Solid { .. } => p.solid_color().map(|c| c.to_css_hex()),
        PaintKind::Gradient(g) => {
            let stops: Vec<String> = g
                .stops
                .iter()
                .map(|s| format!("{} {}%", s.color.with_alpha(s.color.a * p.opacity).to_css_hex(), (f64::from(s.position) * 100.0).round()))
                .collect();
            Some(format!("linear-gradient(90deg, {})", stops.join(", ")))
        }
        _ => None,
    }
}

fn num(v: f64) -> String {
    figcraft_doc::text::trim_num(v)
}

fn style_card(s: &figcraft_doc::styles::Style) -> StyleCard {
    let (kind, swatches, font, summary) = match &s.kind {
        StyleKind::Paint { paints } => {
            let swatches: Vec<String> = paints.iter().filter_map(css).collect();
            let summary = swatches.iter().filter(|c| c.starts_with('#')).cloned().collect::<Vec<_>>().join(", ");
            ("paint", swatches, None, if summary.is_empty() { "Gradient or image".to_owned() } else { summary })
        }
        StyleKind::Text { style, .. } => {
            let summary = format!("{} {} {}/{}", style.font_family, style.font_style, num(style.font_size), style.line_height.label());
            ("text", Vec::new(), Some(Font { family: style.font_family.clone(), style: style.font_style.clone(), size: style.font_size }), summary)
        }
        StyleKind::Effect { effects } => {
            let parts: Vec<String> = effects
                .iter()
                .map(|e| match &e.kind {
                    EffectKind::DropShadow(s) => format!("Drop shadow {}, {} blur {}", num(s.offset.0), num(s.offset.1), num(s.radius)),
                    EffectKind::InnerShadow(s) => format!("Inner shadow {}, {} blur {}", num(s.offset.0), num(s.offset.1), num(s.radius)),
                    EffectKind::LayerBlur(_) => "Layer blur".to_owned(),
                    EffectKind::BackgroundBlur(_) => "Background blur".to_owned(),
                    EffectKind::Noise(_) => "Noise".to_owned(),
                    EffectKind::Texture(_) => "Texture".to_owned(),
                    EffectKind::Glass(_) => "Glass".to_owned(),
                })
                .collect();
            ("effect", Vec::new(), None, parts.join("; "))
        }
        StyleKind::Grid { grids } => ("grid", Vec::new(), None, format!("{} layout grid{}", grids.len(), if grids.len() == 1 { "" } else { "s" })),
    };
    StyleCard { id: s.id.clone(), name: s.name.clone(), description: s.description.clone(), kind, swatches, font, summary }
}

fn variable_card(doc: &Document, v: &figcraft_doc::styles::Variable) -> VariableCard {
    let collection = doc.variables.collections.iter().find(|c| c.id == v.collection);
    let modes = collection.and_then(|c| c.default_mode().map(|m| [(c.id.clone(), m.clone())].into_iter().collect())).unwrap_or_default();
    let value = match doc.variables.resolve(&v.id, &modes) {
        Some(VariableValue::Color(c)) => c.to_css_hex(),
        Some(VariableValue::Number(n)) => num(n),
        Some(VariableValue::String(s)) => s,
        Some(VariableValue::Boolean(b)) => b.to_string(),
        _ => String::new(),
    };
    let kind = match v.kind {
        VariableType::Color => "color",
        VariableType::Number => "number",
        VariableType::String => "string",
        VariableType::Boolean => "boolean",
    };
    VariableCard { id: v.id.clone(), name: v.name.clone(), collection: collection.map(|c| c.name.clone()).unwrap_or_default(), kind, value }
}

/// The components in and under `n`: a set of variants counts once.
fn components(doc: &Document, n: &Node, out: &mut Vec<NodeId>) {
    for c in n.children.iter().filter_map(|c| doc.node(*c)) {
        match c.kind {
            NodeKind::ComponentSet { .. } => out.push(c.id),
            NodeKind::Component { .. } => out.push(c.id),
            _ => components(doc, c, out),
        }
    }
}

impl Bridge {
    /// The Gallery's cards: every page's screens and components.
    pub fn gallery(&self) -> Vec<Card> {
        let Ok(doc) = self.session.doc() else { return Vec::new() };
        let roblox_mode = self.roblox_mode();
        let mut out = Vec::new();
        for page in doc.pages.iter().filter_map(|p| doc.node(*p)) {
            let card = |n: &Node, kind: &'static str, dot: Option<TabDot>| Card {
                id: n.id.to_string(),
                name: n.name.clone(),
                kind,
                page: page.name.clone(),
                page_id: page.id.to_string(),
                width: n.width,
                height: n.height,
                order: n.id.0,
                dot,
            };
            for n in page.children.iter().filter_map(|c| doc.node(*c)) {
                if matches!(n.kind, NodeKind::Frame) && n.width > 0.0 && n.height > 0.0 {
                    out.push(card(n, "screen", roblox_mode.then(|| screen_dot(doc, n.id))));
                }
            }
            let mut found = Vec::new();
            components(doc, page, &mut found);
            out.extend(found.into_iter().filter_map(|id| doc.node(id)).map(|n| card(n, "component", None)));
        }
        out
    }

    /// A picture of layer `id`, `width` pixels wide, as a PNG data URL.
    pub fn thumbnail(&mut self, id: &str, width: u32) -> Result<String, String> {
        let out = self.run("file.export", &json!({ "ids": [id], "format": "png", "size": { "by": "width", "value": width.clamp(16, 2048) } }))?;
        let data = out["data"].as_str().ok_or("the export gave no picture")?;
        Ok(format!("data:image/png;base64,{data}"))
    }

    /// Show layer `id` on the canvas: its page, selected, zoomed to.
    pub fn reveal(&mut self, id: &str) -> Result<(), String> {
        let node = id.parse::<u64>().map(NodeId).map_err(|_| format!("not a layer id: {id}"))?;
        let page = self.session.doc().ok().and_then(|d| d.page_of(node)).ok_or_else(|| format!("no layer {id}"))?;
        if self.session.doc().ok().and_then(|d| d.current_page) != Some(page) {
            self.run("page.select", &json!({ "id": page.to_string() }))?;
        }
        self.run("select.set", &json!({ "ids": [id] }))?;
        self.run("view.zoomSelection", &json!({})).map(|_| ())
    }

    /// The Style page: this file's own styles and variables.
    pub fn styles(&self) -> Styles {
        let Ok(doc) = self.session.doc() else { return Styles { styles: Vec::new(), variables: Vec::new() } };
        Styles {
            styles: library::local_styles(doc).map(style_card).collect(),
            variables: doc.variables.variables.iter().filter(|v| !library::is_remote_variable(doc, &v.id)).map(|v| variable_card(doc, v)).collect(),
        }
    }

    /// The file's styles and variables as Markdown, for an agent or a person to read.
    pub fn style_description(&self) -> String {
        let s = self.styles();
        let name = self.session.doc().map(|d| d.name.clone()).unwrap_or_default();
        let mut md =
            format!("# Style of {name}\n\nThe colours, text styles, effects and variables this design uses. Use them, don't invent new ones.\n");
        let groups: [(&str, &str); 4] = [("paint", "Colours"), ("text", "Text styles"), ("effect", "Effects"), ("grid", "Layout grids")];
        for (kind, title) in groups {
            let rows: Vec<&StyleCard> = s.styles.iter().filter(|c| c.kind == kind).collect();
            if rows.is_empty() {
                continue;
            }
            md.push_str(&format!("\n## {title}\n\n"));
            for c in rows {
                let about = if c.description.is_empty() { String::new() } else { format!(" ({})", c.description) };
                md.push_str(&format!("- **{}**: {}{about}\n", c.name, c.summary));
            }
        }
        if !s.variables.is_empty() {
            md.push_str("\n## Variables\n\n");
            for v in &s.variables {
                let group = if v.collection.is_empty() { String::new() } else { format!("{} / ", v.collection) };
                md.push_str(&format!("- **{group}{}** ({}): {}\n", v.name, v.kind, v.value));
            }
        }
        if s.styles.is_empty() && s.variables.is_empty() {
            md.push_str("\nThis file has no styles or variables yet.\n");
        }
        md
    }
}

/// A screen's Roblox check on the project's devices: fails when one of them fails.
fn screen_dot(doc: &Document, id: NodeId) -> TabDot {
    let Ok((_, _, items)) = studcraft_export::check::items(doc, id) else { return TabDot::None };
    let fails = crate::roblox::project_devices(doc).into_iter().any(|d| {
        let (design, sizes) = roblox::check_device(d, &items);
        design.iter().any(|f| f.severity == Severity::Fail) || sizes.iter().any(|s| !s.passed())
    });
    if fails { TabDot::Fail } else { TabDot::Pass }
}
