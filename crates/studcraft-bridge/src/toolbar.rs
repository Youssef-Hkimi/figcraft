//! The floating toolbar's model, ported from FigCraft's `crates/ui-egui/src/toolbar.rs`: its tool
//! groups (and Draw mode's), the tool each group's button shows, the pill shown (the tools, vector
//! edit's tools, the shape builder's modes, or a view-only file's few), labels and shortcuts as
//! FigCraft writes them. The interface only draws it and sends the choices back.

use std::collections::BTreeMap;

use figcraft_engine::ToolId;
use figcraft_engine::keymap::{self, Platform};
use figcraft_engine::vectoredit::VTool;
use serde::Serialize;
use serde_json::json;

use crate::Bridge;

struct Group {
    key: &'static str,
    /// The flyout button's name for screen readers.
    name: &'static str,
    tools: &'static [ToolId],
}

const MOVE: Group = Group { key: "move", name: "Move tools", tools: &[ToolId::Move, ToolId::Hand, ToolId::Scale] };
const FRAME: Group = Group { key: "frame", name: "Frame tools", tools: &[ToolId::Frame, ToolId::Section, ToolId::Slice] };
const SHAPE: Group = Group {
    key: "shape",
    name: "Shape tools",
    tools: &[ToolId::Rectangle, ToolId::Line, ToolId::Arrow, ToolId::Ellipse, ToolId::Polygon, ToolId::Star],
};
const TEXT: Group = Group { key: "text", name: "Text", tools: &[ToolId::Text, ToolId::TextOnPath] };
const COMMENT: Group = Group { key: "comment", name: "Comment", tools: &[ToolId::Comment] };

const GROUPS: &[Group] =
    &[MOVE, FRAME, SHAPE, Group { key: "pen", name: "Drawing tools", tools: &[ToolId::Pen, ToolId::Pencil, ToolId::ShapeBuilder] }, TEXT, COMMENT];

/// Draw mode's toolbar: the drawing tools each a button of their own right after Move.
const DRAW_GROUPS: &[Group] = &[
    MOVE,
    Group { key: "draw_pen", name: "Pen", tools: &[ToolId::Pen] },
    Group { key: "draw_pencil", name: "Pencil", tools: &[ToolId::Pencil] },
    FRAME,
    SHAPE,
    TEXT,
    COMMENT,
];

/// A tool as a button or flyout row shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tool {
    pub id: &'static str,
    pub label: &'static str,
    /// Its shortcut as FigCraft writes it ("Shift+C"), empty when it has none.
    pub keys: String,
    /// Why StudCraft can't use it yet (shown greyed with this), if so.
    pub off: Option<&'static str>,
}

/// One button of the main pill and its flyout.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ToolGroup {
    pub key: &'static str,
    pub name: &'static str,
    /// The tool the button shows and picks: the current one when it is in this group, else the
    /// last one picked from its flyout (the first one at first).
    pub shown: Tool,
    /// The current tool is in this group.
    pub active: bool,
    /// The flyout's tools; empty when the group has one tool (no caret).
    pub tools: Vec<Tool>,
}

/// One of vector edit mode's tools.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EditTool {
    pub id: &'static str,
    pub label: &'static str,
    /// The tooltip ("Bend  hold Ctrl").
    pub tip: String,
    pub active: bool,
}

/// The pill to draw.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "bar", rename_all = "lowercase")]
pub enum Toolbar {
    /// The tool groups, Actions and the mode switcher.
    Main {
        groups: Vec<ToolGroup>,
        tool: &'static str,
        /// "draw" or "design".
        mode: &'static str,
        /// Enter on the chosen tool places one (a shape or frame tool).
        places: bool,
    },
    /// Vector edit mode: its tools and Done.
    Edit { tools: Vec<EditTool>, done: String },
    /// The shape builder: Merge or Remove, a hint and Done.
    Builder { remove: bool, hint: String, done: String },
    /// A file that can't be edited now: moving around (and commenting), and why.
    View { tools: Vec<Tool>, tool: &'static str, label: &'static str, why: &'static str },
}

impl Default for Toolbar {
    fn default() -> Self {
        Toolbar::Main { groups: Vec::new(), tool: "move", mode: "design", places: false }
    }
}

/// The toolbar's own state: the tool each group last picked from its flyout, and Draw mode.
#[derive(Default)]
pub(crate) struct State {
    last: BTreeMap<&'static str, ToolId>,
    draw: bool,
    /// The toolbar last sent to the interface.
    sent: Option<Toolbar>,
}

/// "Shift+Cmd+K" as the platform writes it ("Ctrl+Shift+K" on Windows).
pub(crate) fn pretty(keys: &str) -> String {
    keymap::display(keys, Platform::current())
}

/// Why StudCraft can't offer tool `t` yet, if so: it would start something the interface can't show
/// or finish (typing into a text, a comment's thread).
pub(crate) fn not_yet(t: ToolId) -> Option<&'static str> {
    match t {
        ToolId::Text | ToolId::TextOnPath => Some("Typing text comes with step 7"),
        ToolId::Comment | ToolId::Annotation => Some("Comments are not in StudCraft yet"),
        _ => None,
    }
}

fn tool(t: ToolId) -> Tool {
    Tool { id: t.id(), label: t.label(), keys: pretty(t.shortcut()), off: not_yet(t) }
}

impl Bridge {
    /// The toolbar as it is now (a view-only file drops a tool it doesn't allow, as FigCraft's does).
    pub fn toolbar(&mut self) -> Toolbar {
        if let Some(why) = self.session.active_read_only() {
            return self.view_only(why);
        }
        if let Some(v) = self.session.ds().ok().and_then(|d| d.vector_edit.as_ref()).map(|v| v.tool) {
            // Holding Ctrl (Cmd) with the Move tool bends: the pill shows it.
            let held = v == VTool::Move && self.last_pointer.is_some_and(|(_, _, k)| k.ctrl || k.meta);
            let tools = VTool::ALL
                .into_iter()
                .map(|t| {
                    let tip = if t == VTool::Bend {
                        format!("{}  hold {}", t.label(), pretty(t.shortcut()))
                    } else {
                        format!("{}  {}", t.label(), pretty(t.shortcut()))
                    };
                    EditTool { id: t.id(), label: t.label(), tip, active: t == v && !held || held && t == VTool::Bend }
                })
                .collect();
            return Toolbar::Edit { tools, done: "Done editing  Esc".into() };
        }
        let current = self.session.tool.tool;
        if current == ToolId::ShapeBuilder {
            let remove = self.session.tool.builder_remove;
            let regions = figcraft_engine::shapebuilder::current(&self.session).is_some_and(|a| !a.regions.is_empty());
            let alt = pretty("Alt");
            let hint = if !regions {
                "Select overlapping shapes".to_string()
            } else if remove {
                format!("Click or drag to remove · {alt} merges")
            } else {
                format!("Click or drag to merge · {alt} removes")
            };
            return Toolbar::Builder { remove, hint, done: format!("Done  {}", pretty("Enter")) };
        }
        let groups = if self.toolbar.draw { DRAW_GROUPS } else { GROUPS };
        let groups = groups
            .iter()
            .map(|g| {
                let active = g.tools.contains(&current);
                let first = g.tools.first().copied().unwrap_or(ToolId::Move);
                let shown = if active { current } else { self.toolbar.last.get(g.key).copied().filter(|t| g.tools.contains(t)).unwrap_or(first) };
                let tools = if g.tools.len() > 1 { g.tools.iter().map(|t| tool(*t)).collect() } else { Vec::new() };
                ToolGroup { key: g.key, name: g.name, shown: tool(shown), active, tools }
            })
            .collect();
        Toolbar::Main { groups, tool: current.id(), mode: if self.toolbar.draw { "draw" } else { "design" }, places: current.draws_shape() }
    }

    fn view_only(&mut self, why: &'static str) -> Toolbar {
        if !figcraft_engine::live::tool_left(why, self.session.tool.tool) {
            let _ = self.run("tool.set", &json!({ "tool": "move" }));
        }
        let comment = why == figcraft_engine::live::COMMENT_ONLY;
        let mut tools = vec![tool(ToolId::Move), tool(ToolId::Hand)];
        if comment {
            tools.push(tool(ToolId::Comment));
        }
        let label = match why {
            figcraft_engine::live::PUBLISHING => "Publishing…",
            _ if comment => "Can comment",
            _ => "View only",
        };
        Toolbar::View { tools, tool: self.session.tool.tool.id(), label, why }
    }

    /// The toolbar when it changed since last sent (or the interface asked for it again).
    pub(crate) fn toolbar_changed(&mut self) -> Option<Toolbar> {
        let now = self.toolbar();
        if self.toolbar.sent.as_ref() == Some(&now) {
            return None;
        }
        self.toolbar.sent = Some(now.clone());
        Some(now)
    }

    /// Send the toolbar with the next tick even if it didn't change (a new interface).
    pub fn resend_toolbar(&mut self) {
        self.toolbar.sent = None;
    }

    /// `tool` picked on the toolbar; from group `group`'s flyout, the group remembers it.
    pub fn choose_tool(&mut self, tool: &str, group: Option<&str>) -> Result<(), String> {
        let t = ToolId::from_id(tool).ok_or_else(|| format!("unknown tool `{tool}`"))?;
        if let Some(why) = not_yet(t) {
            self.note(why);
            return Ok(());
        }
        if let Some(key) = group
            && let Some(g) = GROUPS.iter().chain(DRAW_GROUPS).find(|g| g.key == key && g.tools.contains(&t))
        {
            self.toolbar.last.insert(g.key, t);
        }
        self.run("tool.set", &json!({ "tool": t.id() })).map(|_| ())
    }

    /// The mode switcher: "draw" picks the pencil and shows the drawing tools first; "design"
    /// leaves the pencil for Move.
    pub fn set_mode(&mut self, mode: &str) -> Result<(), String> {
        match mode {
            "draw" => {
                self.toolbar.draw = true;
                self.run("tool.set", &json!({ "tool": "pencil" })).map(|_| ())
            }
            "design" => {
                self.toolbar.draw = false;
                if self.session.tool.tool == ToolId::Pencil {
                    self.run("tool.set", &json!({ "tool": "move" }))?;
                }
                Ok(())
            }
            other => Err(format!("unknown mode `{other}`")),
        }
    }
}
