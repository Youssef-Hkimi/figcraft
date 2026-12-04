//! The design panel's rows for sections and top-level frames: a section's colour and hiding its
//! contents, the handoff status (with resolving a change to a ready-for-dev layer), the last
//! change's note and Resize to fit. Ported from FigCraft's `crates/ui-egui/src/panels/
//! section_panel.rs` (`section`, `status_label`, `status_menu`, `status_icon`).

use figcraft_doc::{DevStatus, Document, Node, NodeId, NodeKind};
use figcraft_engine::devinspect::has_status;
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use crate::Bridge;

/// The names of the section fill presets ([`figcraft_doc::SECTION_COLORS`], in its order).
// FigCraft: panels/section_panel.rs SECTION_COLOR_NAMES
const SECTION_COLOR_NAMES: [&str; 8] = ["White", "Gray", "Red", "Orange", "Yellow", "Green", "Blue", "Violet"];

/// One choice of a menu: the value it sets and its label.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

/// The handoff status as its dropdown or the frame header's icon shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// "Ready for dev", "Changed" when edited since marked ready, "Mixed" when the layers differ.
    pub label: String,
    /// The status every layer has (its `devStatus` id), checked in the menu; `None`: Mixed.
    pub current: Option<&'static str>,
    /// How the header's icon is tinted: "plain" (no status, or Mixed), "ready" or "changed".
    pub tone: &'static str,
    pub options: Vec<Choice>,
}

/// A section colour swatch.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swatch {
    pub name: &'static str,
    /// The tone the canvas draws (the dark one on a dark interface), `#rrggbb`.
    pub shown: String,
    /// What a click sets the section's fill to (the light tone), `#rrggbb`.
    pub value: String,
    pub on: bool,
}

/// What the section shows (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionNode {
    /// Sections only: the colour swatches.
    pub colors: Vec<Swatch>,
    /// Sections only: whether every one hides its contents (`None`: not sections).
    pub hidden: Option<bool>,
    /// The status dropdown (not for a single frame: its header has the same control).
    pub status: Option<Status>,
    /// A layer was changed since marked ready: the reason field and Resolve show.
    pub changed: bool,
    /// The last change's note, when nothing is changed now.
    pub note: Option<String>,
    /// Resize to fit (not for a single frame: its header has the same action).
    pub resize: bool,
    /// Its tip's key (Fit to contents, "Ctrl+Alt+Shift+R"); empty when it has none.
    pub fit_keys: String,
}

/// The handoff status of `ids` as FigCraft's dropdown and header icon show it.
// FigCraft: panels/section_panel.rs status_label, status_menu, status_icon
pub(crate) fn status(doc: &Document, ids: &[NodeId]) -> Status {
    let both = common(doc, ids, |n| (n.dev_status, n.dev_changed));
    let label = match both {
        Some((DevStatus::ReadyForDev, true)) => "Changed",
        Some((d, _)) => d.label(),
        None => "Mixed",
    };
    let tone = match both {
        Some((DevStatus::ReadyForDev, true)) => "changed",
        Some((DevStatus::None, _)) | None => "plain",
        Some(_) => "ready",
    };
    Status {
        label: label.to_string(),
        current: common(doc, ids, |n| n.dev_status).map(DevStatus::id),
        tone,
        options: DevStatus::ALL.into_iter().map(|d| Choice { value: d.id(), label: d.label() }).collect(),
    }
}

fn is_section(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Section { .. })
}

/// The section colour swatches, the selection's colour on.
fn swatches(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Vec<Swatch> {
    let current = common(doc, sel, |n| n.fills.first().and_then(|p| p.solid_color()).map(|c| c.to_hex()));
    SECTION_COLOR_NAMES
        .into_iter()
        .zip(figcraft_doc::SECTION_COLORS)
        .map(|(name, (light, dark))| {
            let hex = light.to_hex();
            Swatch {
                name,
                shown: format!("#{}", if b.dark { dark.to_hex() } else { hex.clone() }),
                on: current.as_ref().and_then(|c| c.as_ref()).is_some_and(|h| *h == hex),
                value: format!("#{hex}"),
            }
        })
        .collect()
}

/// The section for the selection, or `None` when FigCraft shows none.
// FigCraft: panels/section_panel.rs section
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<SectionNode> {
    if sel.is_empty() || !sel.iter().all(|i| has_status(doc, *i)) {
        return None;
    }
    let sections = sel.iter().all(|i| doc.node(*i).is_some_and(is_section));
    let single_frame = sel.len() == 1 && sel.first().and_then(|id| doc.node(*id)).is_some_and(|n| matches!(n.kind, NodeKind::Frame));
    let changed = sel.iter().any(|i| doc.node(*i).is_some_and(|n| n.dev_status == DevStatus::ReadyForDev && n.dev_changed));
    let s = SectionNode {
        colors: if sections { swatches(b, doc, sel) } else { Vec::new() },
        hidden: sections.then(|| sel.iter().all(|i| doc.node(*i).is_some_and(Node::hides_contents))),
        status: (!single_frame).then(|| status(doc, sel)),
        changed,
        note: if changed { None } else { common(doc, sel, |n| n.dev_note.clone()).filter(|n| !n.is_empty()) },
        resize: !single_frame,
        fit_keys: String::new(),
    };
    // A single frame without a change or a note has nothing here (its header has the rest).
    if s == SectionNode::default() {
        return None;
    }
    let fit_keys = figcraft_engine::keymap::primary("object.resizeToFit", figcraft_engine::keymap::Platform::current());
    Some(SectionNode { fit_keys: fit_keys.map(crate::toolbar::pretty).unwrap_or_default(), ..s })
}

/// No number fields.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// No number fields.
pub(crate) fn command(_doc: &Document, _key: &str, _ids: &Value, _v: f64) -> Option<(String, Value)> {
    None
}

/// `resolve` `{ids, reason}`: back to Ready for dev, saying why it changed (a blank reason is left
/// out). FigCraft: panels/section_panel.rs section (the Resolve button).
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "resolve" => {
            let ids = params.get("ids").cloned().unwrap_or(Value::Null);
            let reason = params.get("reason").and_then(Value::as_str).map(str::trim).unwrap_or_default();
            let p = if reason.is_empty() { json!({"ids": ids}) } else { json!({"ids": ids, "reason": reason}) };
            b.run("dev.resolveChange", &p)
        }
        _ => Err(format!("section_node: unknown action {name}")),
    }
}
