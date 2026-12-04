//! The right-click menu, ported from FigCraft's `crates/ui-egui/src/menus.rs` (`popups`, the
//! context menu's part, and `available`), `canvas/input.rs` (`open_context_menu`), `a11y.rs`
//! (`context_menu`: from the keyboard), `panels/layers.rs` (a row's right-click) and `chat.rs`
//! (`context_menu`: the agent's items). The bridge decides what the menu holds; the interface draws
//! it and sends the picked item back ([`Bridge::context_menu_run`]).
//!
//! An item is greyed as FigCraft greys it (no command for it); one StudCraft can't do yet is greyed
//! too, with the reason ([`not_in_studcraft`]).

mod select_layer;

use figcraft_doc::{Node, NodeId, NodeKind};
use figcraft_engine::find_command;
use figcraft_engine::keymap::{self, Platform};
use serde::Serialize;

use crate::layers::Click;
use crate::toolbar::pretty;
use crate::{Bridge, clipboard};
pub use select_layer::SelectLayerRow;

/// The agent's quick requests (FigCraft's `QUICK_ASKS`).
const QUICK_ASKS: &[&str] = &[
    "Tidy up the spacing and alignment",
    "Turn this into a component with variants",
    "Make three variations of this",
    "Check contrast and accessibility, then fix what fails",
];

/// One row of the menu.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum MenuEntry {
    /// `id` runs it ([`Bridge::context_menu_run`]); `shortcut` as the platform writes it; `why`:
    /// the reason it is greyed, when StudCraft can't do it yet.
    Item {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        why: Option<String>,
    },
    Separator,
    Submenu {
        label: String,
        enabled: bool,
        why: Option<String>,
        items: Vec<MenuEntry>,
    },
}

/// The menu as it opens.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextMenu {
    /// Where it opens, in logical pixels from the canvas's top-left: the pointer, or (from the
    /// keyboard) below the selection, else the canvas's middle.
    pub at: [f64; 2],
    /// FigCraft's "Select layer" submenu, first: every layer under the point (two or more).
    pub select_layer: Vec<SelectLayerRow>,
    pub items: Vec<MenuEntry>,
}

/// Why StudCraft greys an item FigCraft runs: the part it needs isn't in StudCraft yet.
pub(crate) fn not_in_studcraft(id: &str) -> Option<&'static str> {
    Some(match id {
        "image.crop" => "Cropping on the canvas is not in StudCraft yet",
        "view.toggleUi" => "Hiding the interface is not in StudCraft yet",
        "view.rulers" => "Rulers are not in StudCraft yet",
        "view.pixelGrid" => "The pixel grid is not in StudCraft yet",
        "agent.ask" | "agent.quick" => "The agent chat is not in StudCraft yet",
        // FigCraft asks for the address in a box of its own first.
        "text.link" => "Adding a link to text is not in StudCraft yet",
        _ => return None,
    })
}

/// Whether StudCraft runs `id` from the menu: an engine command (not a plugin's) or a Copy as
/// item, and nothing it can't do yet.
fn available(id: &str) -> bool {
    let known = find_command(id).is_some() || clipboard::COPY_AS.contains(&id);
    known && !id.starts_with("plugins.") && !id.starts_with("plugin.") && not_in_studcraft(id).is_none()
}

fn item(id: &str, label: &str) -> MenuEntry {
    let shortcut = keymap::primary(id, Platform::current()).map(pretty).unwrap_or_default();
    MenuEntry::Item {
        id: id.into(),
        label: studcraft_core::brand::text(label),
        shortcut,
        enabled: available(id),
        why: not_in_studcraft(id).map(Into::into),
    }
}

fn is_section(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Section { .. })
}

impl Bridge {
    /// A right-click on the canvas at (`x`, `y`) (logical pixels from its top-left): what's under
    /// the pointer is selected first (`deep`, Ctrl held: the nested layer; locked layers too, so the
    /// menu's Lock/Unlock unlocks one; a frame's name label is the frame); a layer already selected
    /// keeps the whole selection.
    pub fn context_menu_canvas(&mut self, x: f64, y: f64, deep: bool) -> ContextMenu {
        if let Ok(ds) = self.session.ds() {
            let (doc, page, sel, zoom) = (ds.doc.clone(), ds.page, ds.selection.clone(), ds.view.zoom.max(1e-6));
            let (px, py) = ds.view.screen_to_page(x, y);
            let p = figcraft_geom::Point::new(px, py);
            let label = figcraft_engine::tools::label_at(&doc, page, &self.session.tool.labels, p);
            let opts = figcraft_doc::geometry::HitOpts { deep, locked: true };
            let hit = self.session.hit_pick_opts(&doc, page, p, 2.0 / zoom, opts);
            let target = label.or_else(|| hit.map(|leaf| figcraft_doc::geometry::select_target(&doc, leaf, &sel, deep)));
            if let Some(target) = target
                && !sel.contains(&target)
            {
                self.session.set_selection(vec![target]);
            }
        }
        let ids = self.session.selection();
        self.menu([x, y], &ids)
    }

    /// A right-click on a layer row, at (`x`, `y`) from the canvas's top-left: a row not selected is
    /// clicked first (selected alone); the menu acts on that row.
    pub fn context_menu_layer(&mut self, click: &Click, x: f64, y: f64) -> Result<ContextMenu, String> {
        let id = click.id.parse::<NodeId>().map_err(|e| format!("not a layer: {e}"))?;
        if !self.session.selection().contains(&id) {
            self.layer_click(&Click { id: click.id.clone(), shift: false, toggle: false, filter: click.filter.clone() })?;
        }
        Ok(self.menu([x, y], &[id]))
    }

    /// The selection's menu from the keyboard (Shift+F10, the Menu key): at `row` (the focused
    /// layer row's point, from the canvas's top-left) when the layers panel has the keyboard, else
    /// below the selection on the canvas, else in the canvas's middle.
    pub fn context_menu_keyboard(&mut self, row: Option<[f64; 2]>) -> ContextMenu {
        let (w, h) = self.size;
        let at = row.unwrap_or_else(|| {
            let below = self.session.ds().ok().and_then(|ds| {
                let b = ds.selection.iter().filter_map(|i| ds.doc.world_bounds(*i)).reduce(|a, b| a.union(b))?;
                let (sx, sy) = ds.view.page_to_screen(b.x0, b.y1);
                Some([sx, sy + 8.0])
            });
            below.filter(|[x, y]| (0.0..=w).contains(x) && (0.0..=h).contains(y)).unwrap_or([w / 2.0, h / 2.0])
        });
        let ids = self.session.selection();
        self.menu(at, &ids)
    }

    /// The menu at `at` for `ids` (FigCraft's `popups`): items for a selection or for the canvas,
    /// with the ones FigCraft adds or swaps for what is selected.
    fn menu(&self, at: [f64; 2], ids: &[NodeId]) -> ContextMenu {
        let select_layer = self.select_layer_rows(at);
        let has_sel = !ids.is_empty();
        let Ok(doc) = self.session.doc() else {
            return ContextMenu { at, select_layer, items: Vec::new() };
        };
        let nodes: Vec<&Node> = ids.iter().filter_map(|i| doc.node(*i)).collect();
        // Sections in the selection add a contents toggle naming what it will do.
        let secs: Vec<bool> = nodes.iter().filter(|n| is_section(n)).map(|n| n.hides_contents()).collect();
        let section_toggle = (!secs.is_empty()).then(|| if secs.iter().all(|h| *h) { "Show section contents" } else { "Hide section contents" });
        // Frames on the page (or in a section) convert to sections, and sections to frames.
        let on_board = |n: &Node| n.parent.and_then(|p| doc.node(p)).is_some_and(|p| p.is_page() || is_section(p));
        let convert = if nodes.is_empty() {
            None
        } else if nodes.iter().all(|n| is_section(n)) {
            Some(("object.convertToFrame", "Convert to frame"))
        } else if nodes.iter().all(|n| matches!(n.kind, NodeKind::Frame) && on_board(n)) {
            Some(("object.convertToSection", "Convert to section"))
        } else {
            None
        };
        // Judged on the selection the command acts on (a layer row right-clicked in a
        // multi-selection passes only itself): main components combine into a set, layers with an
        // image fill vectorize, and one of them crops.
        let sel = self.session.selection();
        let combine = figcraft_engine::cmd::component::can_combine_variants(doc, &sel);
        let images = !sel.is_empty() && sel.iter().all(|id| doc.node(*id).and_then(figcraft_engine::cmd::image::top_image_fill).is_some());
        let crop = images && sel.len() == 1;
        let instances = !nodes.is_empty() && nodes.len() == ids.len() && nodes.iter().all(|n| matches!(n.kind, NodeKind::Instance { .. }));
        let guide = !has_sel && self.session.ds().is_ok_and(|d| d.selected_guide().is_some());

        let mut entries: Vec<(&str, &str)> = if has_sel {
            vec![
                ("edit.copy", "Copy"),
                ("edit.paste", "Paste here"),
                ("edit.pasteReplace", "Paste to replace"),
                ("copyAs", "Copy as"),
                ("-", ""),
                ("arrange.front", "Bring to front"),
                ("arrange.forward", "Bring forward"),
                ("arrange.backward", "Send backward"),
                ("arrange.back", "Send to back"),
                ("-", ""),
                ("object.group", "Group selection"),
                ("object.frameSelection", "Frame selection"),
                ("object.wrapInSection", "Wrap in new section"),
                ("object.ungroup", "Ungroup"),
                ("vector.flatten", "Flatten"),
                ("vector.outlineStroke", "Outline stroke"),
                ("object.mask", "Use as mask"),
                ("-", ""),
                ("layout.add", "Add auto layout"),
                ("layout.removeAll", "Remove all auto layout"),
                ("component.create", "Create component"),
                ("component.detach", "Detach instance"),
                ("-", ""),
                ("object.toggleVisible", "Show/Hide"),
                ("object.toggleLock", "Lock/Unlock"),
                ("-", ""),
                ("object.flipH", "Flip horizontal"),
                ("object.flipV", "Flip vertical"),
                ("-", ""),
                ("edit.delete", "Delete"),
            ]
        } else {
            vec![
                ("edit.paste", "Paste here"),
                ("-", ""),
                ("select.all", "Select all"),
                ("-", ""),
                ("view.toggleUi", "Show/Hide UI"),
                ("view.zoomFit", "Zoom to fit"),
                ("view.rulers", "Rulers"),
                ("view.pixelGrid", "Pixel grid"),
            ]
        };
        let pos = |entries: &[(&str, &str)], id: &str| entries.iter().position(|e| e.0 == id);
        if let Some(label) = section_toggle
            && let Some(i) = pos(&entries, "object.toggleLock")
        {
            entries.insert(i + 1, ("section.toggleContents", label));
        }
        if let Some(entry) = convert
            && let Some(i) = pos(&entries, "object.wrapInSection")
        {
            entries.insert(i + 1, entry);
        }
        if combine && let Some(i) = pos(&entries, "component.create") {
            entries.insert(i + 1, ("component.combineVariants", "Combine as variants"));
        }
        if images && let Some(i) = pos(&entries, "object.mask") {
            entries.insert(i + 1, ("image.vectorize", "Vectorize"));
            if crop {
                entries.insert(i + 1, ("image.crop", "Crop image"));
            }
        }
        // An instance's actions reach its main component.
        if instances && let Some(i) = pos(&entries, "component.create") {
            entries[i] = ("component.goToMain", "Go to main component");
        }
        // A right-clicked ruler guide (selected, with no layers) can be removed.
        if guide {
            entries.splice(0..0, [("guide.remove", "Remove guide"), ("-", "")]);
        }

        let mut items = Vec::new();
        // The agent, first for a selection: ask about it, or one of the quick requests.
        if has_sel {
            items.push(item("agent.ask", "Ask agent…"));
            let why = not_in_studcraft("agent.quick").map(Into::into);
            let quick = QUICK_ASKS.iter().map(|q| MenuEntry::Item {
                id: "agent.quick".into(),
                label: (*q).into(),
                shortcut: String::new(),
                enabled: false,
                why: why.clone(),
            });
            let quick = quick.collect();
            items.push(MenuEntry::Submenu { label: "Agent quick actions".into(), enabled: false, why, items: quick });
            items.push(MenuEntry::Separator);
        }
        for (id, label) in entries {
            items.push(match id {
                "-" => MenuEntry::Separator,
                "copyAs" => MenuEntry::Submenu {
                    label: label.into(),
                    enabled: true,
                    why: None,
                    items: vec![
                        item("edit.copyAsCss", "Copy as CSS"),
                        item("edit.copyAsSvg", "Copy as SVG"),
                        item("edit.copyAsPng", "Copy as PNG"),
                        item("edit.copyLink", "Copy link to selection"),
                    ],
                },
                id => item(id, label),
            });
        }
        // What StudCraft hides (`studcraft.toml`) isn't offered.
        let items = crate::hiding::visible_entries(&self.settings(), items);
        ContextMenu { at, select_layer, items }
    }

    /// Run the menu's item `id` (FigCraft's `invoke`); Paste here pastes at the menu's point `at`
    /// (logical pixels from the canvas's top-left). Greyed items do nothing.
    pub fn context_menu_run(&mut self, id: &str, at: [f64; 2]) -> Result<(), String> {
        if !available(id) {
            if let Some(why) = not_in_studcraft(id) {
                self.note(why);
            }
            return Ok(());
        }
        if id == "edit.paste" {
            let p = self.session.ds().map(|d| d.view.screen_to_page(at[0], at[1])).map_err(|e| e.to_string())?;
            return self.paste(Some(p));
        }
        self.invoke(id).map(|_| ())
    }

    /// Select layer: the picked layer becomes the selection.
    pub fn context_menu_select(&mut self, id: &str) -> Result<(), String> {
        let id = id.parse::<NodeId>().map_err(|e| format!("not a layer: {e}"))?;
        self.run("select.set", &serde_json::json!({"ids": [id]})).map(|_| ())
    }
}
