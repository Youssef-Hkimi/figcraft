//! The Actions palette's rows, ported from FigCraft's `crates/ui-egui/src/menus/palette.rs`
//! (`command_sections`, `recent_row`, `record_recent`): commands grouped by their top-level menu in
//! the menu catalog's order, a search over every engine command (best matches first), and the
//! recently run ones first; the Assets tab (`asset_sections`): the file's components and styles.
//! StudCraft runs engine commands only, and only those that need no parameters, as FigCraft's
//! palette; its Plugins & widgets tab has nothing, as in FigCraft's browser version.

use std::collections::{HashMap, HashSet};

use figcraft_doc::Document;
use figcraft_engine::catalog::{MENU, SEARCH_ALIASES, SEP};
use figcraft_engine::{MAX_RECENT_ACTIONS, all_commands, find_command, keymap, library};
use serde::Serialize;
use serde_json::json;

use crate::Bridge;
use crate::toolbar::pretty;

/// Most rows a search shows (the best matches).
const MAX_HITS: usize = 60;

/// One pickable row.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionRow {
    /// What runs it (`command:<id>`, `component:<node>`, `style:<id>`).
    pub key: String,
    pub label: String,
    /// Its shortcut, as the platform writes it.
    pub hint: String,
}

/// A section of rows under its name ("Recents", "Edit", "Other").
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionSection {
    pub name: String,
    pub rows: Vec<ActionRow>,
}

/// Whether StudCraft can run `id` from the palette: an engine command (not a plugin's) or a Copy
/// as item (FigCraft's palette offers its interface's commands too).
fn available(id: &str) -> bool {
    let known = find_command(id).is_some() || crate::clipboard::COPY_AS.contains(&id);
    !id.is_empty() && known && !id.starts_with("plugins.") && !id.starts_with("plugin.")
}

fn command_row(id: &str, label: &str) -> ActionRow {
    let hint = keymap::primary(id, keymap::Platform::current()).map(pretty).unwrap_or_default();
    ActionRow { key: format!("command:{id}"), label: label.to_string(), hint }
}

/// The text a search reads besides the label: the id and a name the feature had before.
fn search_text(english: &str, id: &str) -> String {
    let mut text = format!("{english} {id}");
    for (alias_id, alias) in SEARCH_ALIASES {
        if *alias_id == id {
            text.push(' ');
            text.push_str(alias);
        }
    }
    text
}

fn matches(q: &str, label: &str, extra: &str) -> bool {
    q.is_empty() || label.to_lowercase().contains(q) || extra.to_lowercase().contains(q)
}

/// `label` as two rows that read the same compare: any case, without a trailing ellipsis.
fn same_label(label: &str) -> String {
    label.trim().trim_end_matches(['…', '.']).trim_end().to_lowercase()
}

/// Commands grouped by top-level menu, filtered by `q`: without one, the menus' items in catalog
/// order; a search covers every engine command too ("Other" for those no menu lists), best matches
/// first (labels starting with the query, then the shortest), each group placed by its best row.
fn command_sections(q: &str) -> Vec<ActionSection> {
    let ql = q.trim().to_lowercase();
    let mut menu_of = HashMap::new();
    for m in MENU.iter().filter(|m| m.label != SEP) {
        menu_of.entry(m.id).or_insert(m);
    }
    let menu_items = MENU.iter().filter(|m| m.label != SEP).map(|m| (m.id, m.label));
    let engine = all_commands().iter().filter(|c| !figcraft_engine::cmd::needs_params(c.id)).map(|c| (c.id, c.label));
    let candidates: Box<dyn Iterator<Item = (&str, &str)>> = if ql.is_empty() { Box::new(menu_items) } else { Box::new(menu_items.chain(engine)) };
    let mut seen = HashSet::new();
    let mut menu_labels = HashSet::new();
    let mut hits: Vec<(Option<&str>, ActionRow)> = Vec::new();
    for (id, english) in candidates {
        if !available(id) || !seen.insert(id) {
            continue;
        }
        let menu = menu_of.get(id);
        let group = menu.map(|m| m.menu.split('/').next().unwrap_or(m.menu));
        if group == Some("Plugins") {
            continue;
        }
        // The engine's wording in StudCraft's words ("About FigCraft" is "About StudCraft").
        let label = studcraft_core::brand::text(menu.map_or(english, |m| m.label));
        let label = label.as_str();
        let same = same_label(label);
        if menu.is_some() {
            menu_labels.insert(same);
        } else if menu_labels.contains(&same) {
            continue;
        }
        if matches(&ql, label, &search_text(english, id)) {
            hits.push((group, command_row(id, label)));
        }
    }
    if !ql.is_empty() {
        hits.sort_by_cached_key(|(_, row)| (!row.label.to_lowercase().starts_with(&ql), row.label.chars().count()));
        hits.truncate(MAX_HITS);
    }
    let mut groups: Vec<ActionSection> = Vec::new();
    for (group, row) in hits {
        let name = group.unwrap_or("Other").to_string();
        match groups.iter_mut().find(|g| g.name == name) {
            Some(g) => g.rows.push(row),
            None => groups.push(ActionSection { name, rows: vec![row] }),
        }
    }
    groups
}

/// A recent action back as a row (gone or unavailable commands drop out).
fn recent_row(key: &str, q: &str) -> Option<ActionRow> {
    let id = key.strip_prefix("command:")?;
    let spec = find_command(id);
    let english = MENU.iter().find(|m| m.id == id).map(|m| m.label).or_else(|| spec.map(|s| s.label)).unwrap_or(id);
    let label = studcraft_core::brand::text(english);
    if !available(id) || !matches(&q.to_lowercase(), &label, &format!("{english} {id}")) {
        return None;
    }
    Some(command_row(id, &label))
}

/// The file's components and styles matching `q` (FigCraft's Assets tab).
fn asset_sections(doc: &Document, q: &str) -> Vec<ActionSection> {
    let ql = q.to_lowercase();
    let components = library::local_components(doc)
        .iter()
        .filter_map(|id| doc.node(*id))
        .filter(|n| matches(&ql, &n.name, ""))
        .map(|n| ActionRow { key: format!("component:{}", n.id.0), label: n.name.clone(), hint: "Component".into() })
        .collect();
    let styles = library::local_styles(doc)
        .filter(|s| matches(&ql, &s.name, ""))
        .map(|s| ActionRow { key: format!("style:{}", s.id), label: s.name.clone(), hint: "Style".into() })
        .collect();
    vec![ActionSection { name: "Components".into(), rows: components }, ActionSection { name: "Styles".into(), rows: styles }]
}

impl Bridge {
    /// The palette's sections for `query` on `tab` ("all", "assets" or "plugins"): Recents, then
    /// the commands by menu; or the file's components and styles (empty ones left out).
    pub fn actions(&self, query: &str, tab: &str) -> Vec<ActionSection> {
        let mut out = match tab {
            "assets" => self.session.doc().map(|d| asset_sections(d, query)).unwrap_or_default(),
            "plugins" => Vec::new(),
            _ => {
                let recents = self.session.prefs.recent_actions.iter().filter_map(|k| recent_row(k, query)).collect();
                let mut out = vec![ActionSection { name: "Recents".into(), rows: recents }];
                out.extend(command_sections(query));
                out
            }
        };
        // What StudCraft hides (`studcraft.toml`) isn't offered.
        let s = self.settings();
        for sec in &mut out {
            sec.rows.retain(|r| r.key.strip_prefix("command:").is_none_or(|id| s.is_enabled(id)));
        }
        out.retain(|s| !s.rows.is_empty());
        out
    }

    /// Run a palette row: a command (kept first among the recents) runs as a menu runs it; a
    /// component is placed in the middle of the view; a style is applied to the selection.
    pub fn run_action(&mut self, key: &str) -> Result<(), String> {
        if let Some(node) = key.strip_prefix("component:") {
            let n = node.parse::<u64>().map_err(|e| e.to_string())?;
            let (cx, cy) = self.session.ds().map(|d| (d.view.cx, d.view.cy)).unwrap_or((0.0, 0.0));
            return self.run("instance.place", &json!({ "component": n, "x": cx, "y": cy })).map(|_| ());
        }
        if let Some(style) = key.strip_prefix("style:") {
            if self.session.selection().is_empty() {
                self.note("Select layers to apply the style to");
                return Ok(());
            }
            return self.run("style.apply", &json!({ "style": style })).map(|_| ());
        }
        let id = key.strip_prefix("command:").filter(|id| available(id)).ok_or_else(|| format!("not an action: {key}"))?;
        let r = &mut self.session.prefs.recent_actions;
        if r.first().is_none_or(|f| f != key) {
            r.retain(|k| k != key);
            r.insert(0, key.to_string());
            r.truncate(MAX_RECENT_ACTIONS);
        }
        self.invoke(id).map(|_| ())
    }
}
