//! The design panel's header: the selection's type (or Mixed, or a lone component's name), the
//! frame/group switch, a frame's orientation swap, fit to contents, handoff status and its size
//! presets, and the component, mask and boolean quick actions. Ported from FigCraft's
//! `crates/ui-egui/src/panels/right.rs` (`header`, `named_component`, `label_hover`) and the
//! component panel it ends with (`panels/component_panel.rs` `instance_section`), whose editors
//! StudCraft doesn't have yet: the header names them so the interface can show them greyed.
//!
//! The Frame tool's own panel (`panels/frame_presets.rs` `panel`: New from selection and the
//! presets by category) is here too, as a lookup (`act` `frameTool`) and its two actions.

use figcraft_doc::{BoolOp, Document, Node, NodeId, NodeKind};
use figcraft_engine::cmd::create::FRAME_PRESETS;
use figcraft_engine::components::{OVERRIDE_GROUPS, inside_instance, owning_component, owning_instance, slot_def, variant_set};
use figcraft_engine::keymap::{self, Platform};
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use super::section_node::{self, Status};
use crate::Bridge;

/// A command a button or menu row runs, with its label and key.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    pub id: &'static str,
    pub label: &'static str,
    /// Its key on this platform ("Ctrl+Alt+K"); empty when it has none.
    pub keys: String,
}

fn cmd(id: &'static str, label: &'static str) -> Command {
    Command { id, label, keys: keymap::primary(id, Platform::current()).map(crate::toolbar::pretty).unwrap_or_default() }
}

/// A frame size preset.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub category: &'static str,
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
    /// "402×874".
    pub size: String,
    /// A Roblox device's id: the preset makes that device's screen (`studcraft.roblox.frame`).
    pub device: Option<&'static str>,
}

fn size(w: f64, h: f64) -> String {
    format!("{}×{}", crate::size::fmt(w), crate::size::fmt(h))
}

/// The presets: in Roblox mode the project's Roblox devices first; FigCraft's sizes unless
/// StudCraft hides them (`frame.figcraftPresets`).
fn presets(s: &studcraft_core::Settings, doc: Option<&Document>) -> Vec<Preset> {
    let devices = match doc {
        Some(doc) if s.roblox => crate::roblox::project_devices(doc),
        None if s.roblox => studcraft_core::project::devices(None),
        _ => Vec::new(),
    };
    let roblox = devices.into_iter().map(|d| Preset {
        category: "Roblox",
        name: d.name,
        width: d.width,
        height: d.height,
        size: size(d.width, d.height),
        device: Some(d.id),
    });
    let figcraft = FRAME_PRESETS.iter().filter(|_| s.is_enabled("frame.figcraftPresets")).map(|(category, name, w, h)| Preset {
        category,
        name,
        width: *w,
        height: *h,
        size: size(*w, *h),
        device: None,
    });
    roblox.chain(figcraft).collect()
}

/// A row of the boolean menu: its operation's icon, whether it is the one in use (`None`: no layer
/// uses one, so no row is checked) and its command.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoolRow {
    pub op: &'static str,
    pub on: Option<bool>,
    pub command: Command,
}

/// What the header shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Header {
    /// "Frame", "Rectangles" (several of one type), "Mixed", or a lone component's name.
    pub label: String,
    /// A lone component or component set: its icon ("component", "componentSet") before the name.
    pub icon: Option<&'static str>,
    /// Its type, for the name's hover ("Component", "Component set").
    pub kind: Option<&'static str>,
    /// The label is cut short to fit beside the controls (a frame, a group or a component name):
    /// at most this wide (pixels); `None`: a fixed 120 wide box.
    pub max_width: Option<f64>,
    /// The label opens the type menu: "frame" (Frame or Group, then the size presets) or "group"
    /// (Frame or Group).
    pub menu: Option<&'static str>,
    /// A single frame's size presets, in FigCraft's order (by category).
    pub presets: Vec<Preset>,
    /// A single frame: Swap orientation and Fit to contents beside the type.
    pub frame: bool,
    pub fit: Command,
    /// A single frame that carries a handoff status: its status button.
    pub status: Option<Status>,
    /// The component quick action: one layer clicks it, several open `create_menu`.
    pub create: Command,
    pub create_menu: Vec<Command>,
    pub mask: Command,
    /// The boolean button's icon: the operation in use ("union", "subtract"…), else "union".
    pub bool_op: &'static str,
    pub bools: Vec<BoolRow>,
    pub flatten: Command,
    /// Two or more main components: Combine as variants shows.
    pub combine: Option<Command>,
    /// What FigCraft's component panel shows here that StudCraft has no editor for yet
    /// ("Instance", "Properties", "Description", "Slot", "Overrides", "Component property").
    pub not_yet: Vec<&'static str>,
}

/// A lone component or component set (its name shows with its icon).
// FigCraft: panels/right.rs named_component
fn named_component<'a>(doc: &'a Document, sel: &[NodeId]) -> Option<(&'a Node, &'static str)> {
    let [id] = sel else { return None };
    let n = doc.node(*id)?;
    match n.kind {
        NodeKind::Component { .. } => Some((n, "component")),
        NodeKind::ComponentSet { .. } => Some((n, "componentSet")),
        _ => None,
    }
}

/// The icon name of a boolean operation (the layers panel's names).
fn op_icon(op: BoolOp) -> &'static str {
    match op {
        BoolOp::Union => "union",
        BoolOp::Subtract => "subtract",
        BoolOp::Intersect => "intersect",
        BoolOp::Exclude => "exclude",
    }
}

/// The type label: a lone component's name, the type ("Frame"; "Frames" for several), or Mixed.
fn label(doc: &Document, sel: &[NodeId], named: Option<&Node>) -> String {
    match (named, common(doc, sel, |n| n.kind.label())) {
        (Some(n), _) => n.name.clone(),
        (None, Some(l)) if sel.len() == 1 => l.to_string(),
        // The plural ("Frames") is a key of its own.
        (None, Some(l)) => format!("{l}s"),
        (None, None) => "Mixed".into(),
    }
}

/// The boolean menu: each operation, checked when it is the one in use.
fn bools(current: Option<BoolOp>) -> Vec<BoolRow> {
    [(BoolOp::Union, "bool.union"), (BoolOp::Subtract, "bool.subtract"), (BoolOp::Intersect, "bool.intersect"), (BoolOp::Exclude, "bool.exclude")]
        .into_iter()
        .map(|(op, id)| BoolRow { op: op_icon(op), on: current.map(|c| c == op), command: cmd(id, op.label()) })
        .collect()
}

/// The parts of FigCraft's component panel (`instance_section`) the selection would show.
// FigCraft: panels/component_panel.rs instance_section, instances_ui
fn not_yet(doc: &Document, sel: &[NodeId]) -> Vec<&'static str> {
    let mut out = Vec::new();
    let [id] = sel else {
        if sel.len() > 1 && sel.iter().all(|i| matches!(doc.node(*i).map(|n| &n.kind), Some(NodeKind::Instance { .. }))) {
            out.push("Instance");
        }
        return out;
    };
    let Some(n) = doc.node(*id) else { return out };
    match &n.kind {
        NodeKind::Instance { .. } => out.push(if inside_instance(doc, n.id) { "Nested instance" } else { "Instance" }),
        NodeKind::ComponentSet { .. } => out.extend(["Properties", "Description"]),
        NodeKind::Component { .. } => {
            out.push(if variant_set(doc, n.id).is_some() { "Current variant" } else { "Properties" });
            out.push("Description");
        }
        _ => {}
    }
    let in_instance = owning_instance(doc, n.id).is_some();
    if in_instance && slot_def(doc, n.id).is_some() {
        out.push("Slot");
    }
    let instance = matches!(n.kind, NodeKind::Instance { .. });
    if !instance && n.source.is_some() && in_instance && n.overrides.iter().any(|g| OVERRIDE_GROUPS.contains(&g.as_str())) {
        out.push("Overrides");
    }
    let main = matches!(n.kind, NodeKind::Component { .. } | NodeKind::ComponentSet { .. });
    if !main && !inside_instance(doc, n.id) && owning_component(doc, n.id).is_some() {
        out.push("Component property");
    }
    out
}

/// The section for the selection, or `None` when FigCraft shows none.
// FigCraft: panels/right.rs header
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Header> {
    let first = sel.first().and_then(|i| doc.node(*i))?;
    let named = named_component(doc, sel);
    let frame = sel.len() == 1 && matches!(first.kind, NodeKind::Frame);
    // Frames and groups convert into each other from the type menu.
    let group = sel.iter().all(|i| doc.node(*i).is_some_and(|n| matches!(n.kind, NodeKind::Group)));
    // A frame's name keeps clear of its controls, a component's of the quick actions (FigCraft's
    // widths at the panel's 320).
    let max_width = if frame {
        Some(118.0)
    } else if named.is_some() {
        Some(188.0)
    } else if group {
        Some(92.0)
    } else {
        None
    };
    let several = sel.len() > 1;
    let mut create_menu = Vec::new();
    if several {
        // Like the layers menu, leave out what the selection can't use.
        create_menu.push(cmd("component.create", "Create component"));
        create_menu.push(cmd("component.createMultiple", "Create multiple components"));
        if figcraft_engine::cmd::component::can_create_set(doc, sel) {
            create_menu.push(cmd("component.createSet", "Create component set"));
        }
    }
    let current = figcraft_engine::booleans::shown_op(doc, sel);
    Some(Header {
        label: label(doc, sel, named.map(|(n, _)| n)),
        icon: named.map(|(_, i)| i),
        kind: named.map(|(n, _)| n.kind.label()),
        max_width,
        menu: if frame {
            Some("frame")
        } else if group {
            Some("group")
        } else {
            None
        },
        presets: if frame { presets(&b.settings(), Some(doc)) } else { Vec::new() },
        frame,
        fit: cmd("object.resizeToFit", "Fit to contents"),
        status: (frame && figcraft_engine::devinspect::has_status(doc, first.id)).then(|| section_node::status(doc, sel)),
        create: cmd("component.create", "Create component"),
        create_menu,
        mask: cmd("object.mask", "Use as mask"),
        bool_op: current.map_or("union", op_icon),
        bools: bools(current),
        flatten: cmd("vector.flatten", "Flatten"),
        combine: figcraft_engine::cmd::component::can_combine_variants(doc, sel).then(|| cmd("component.combineVariants", "Combine as variants")),
        not_yet: not_yet(doc, sel),
    })
}

/// No number fields.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// No number fields.
pub(crate) fn command(_doc: &Document, _key: &str, _ids: &Value, _v: f64) -> Option<(String, Value)> {
    None
}

/// The Frame tool's panel: whether New from selection can frame the selection, and the presets.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameTool {
    pub can_frame: bool,
    pub presets: Vec<Preset>,
}

/// Whether `object.frameSelection` would frame `selection`: layers on a page, none of them a
/// section (sections never go in frames), each moved out of a parent that allows it.
// FigCraft: panels/frame_presets.rs can_frame
fn can_frame(doc: &Document, selection: &[NodeId]) -> bool {
    !selection.is_empty()
        && selection.iter().all(|i| doc.node(*i).is_some_and(|n| n.parent.is_some() && !matches!(n.kind, NodeKind::Section { .. })))
        && figcraft_engine::cmd::edit::roots(doc, selection)
            .iter()
            .all(|id| doc.node(*id).and_then(|n| n.parent).is_some_and(|parent| !figcraft_engine::components::structure_locked(doc, parent)))
}

/// `frameTool`: the Frame tool's panel. `fromSelection`: wrap the selection in a frame, then the
/// Move tool (the Frame tool stays when framing failed). `preset` `{name, device?}`: a frame of that preset (a Roblox device's screen)
/// next to the page's frames, the Move tool, and the view on it.
// FigCraft: panels/frame_presets.rs panel
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "frameTool" => {
            let can = b.session.ds().is_ok_and(|ds| can_frame(&ds.doc, &ds.selection));
            let doc = b.session.ds().ok().map(|ds| ds.doc.as_ref());
            serde_json::to_value(FrameTool { can_frame: can, presets: presets(&b.settings(), doc) }).map_err(|e| e.to_string())
        }
        "fromSelection" => {
            let out = b.run("object.frameSelection", &json!({}))?;
            b.run("tool.set", &json!({"tool": "move"}))?;
            Ok(out)
        }
        "preset" => {
            let out = match params.get("device").and_then(Value::as_str) {
                // A Roblox device's screen, beside the page's frames.
                Some(device) => b.run("studcraft.roblox.frame", &json!({"device": device}))?,
                None => {
                    let preset = params.get("name").and_then(Value::as_str).ok_or("header: preset needs a name")?;
                    b.run("frame.create", &json!({"preset": preset}))?
                }
            };
            b.run("tool.set", &json!({"tool": "move"}))?;
            // Show the new frame.
            b.run("view.zoomSelection", &json!({}))?;
            Ok(out)
        }
        _ => Err(format!("header: unknown action {name}")),
    }
}
