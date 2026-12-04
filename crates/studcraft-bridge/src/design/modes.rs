//! The design panel's Variable modes section: for the selected frames (sections, components,
//! instances), a row per variable collection with more than one mode, picking Auto (the mode the
//! layer inherits from its parent) or a mode of its own. Collections from enabled libraries follow
//! under their library's name. Ported from FigCraft's `crates/ui-egui/src/panels/right/paints.rs`
//! (`variable_modes`, `mode_section`, `set_variable_mode`) and `panels/variable_ui.rs`
//! (`libraries`, `mode_rows`).

use figcraft_doc::{Collection, Document, Node, NodeId};
use figcraft_engine::library;
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use crate::Bridge;

/// A collection the mode picker lists, before it is shown.
// FigCraft: panels/variable_ui.rs ModeRow
struct Source<'a> {
    coll: &'a Collection,
    /// The library's (id, name); `None` for this file's collections.
    library: Option<(&'a str, &'a str)>,
    /// The collection's id in the library, when the library is read.
    key: Option<&'a str>,
    /// The id frames' modes are kept under (`None` until a library collection is used here).
    local: Option<&'a str>,
}

/// The collections with more than one mode: this file's first, then each enabled library's
/// published ones (their copies once used), then copies of collections from libraries not read.
// FigCraft: panels/variable_ui.rs mode_rows
fn sources<'a>(b: &'a Bridge, doc: &'a Document) -> Vec<Source<'a>> {
    let several = |c: &Collection| c.modes.len() > 1;
    let mut out: Vec<Source<'a>> =
        library::local_collections(doc).filter(|c| several(c)).map(|c| Source { coll: c, library: None, key: None, local: Some(&c.id) }).collect();
    let copy = |lib: &str, key: &str| doc.libraries.collections.iter().find(|r| r.library == lib && r.key == key);
    for (_, lib) in library::read_libraries(&b.session.libraries, doc) {
        let (id, name) = (lib.manifest.id.as_str(), library::library_name(doc, &lib.manifest.id));
        for c in library::published_collections(lib) {
            let local = copy(id, &c.id).map(|r| r.local.as_str());
            let coll = local.and_then(|l| doc.variables.collection_by_id(l)).unwrap_or(c);
            if several(coll) {
                out.push(Source { coll, library: Some((id, name)), key: Some(&c.id), local });
            }
        }
    }
    for r in &doc.libraries.collections {
        if out.iter().any(|x| x.local == Some(r.local.as_str())) {
            continue;
        }
        if let Some(c) = doc.variables.collection_by_id(&r.local).filter(|c| several(c)) {
            out.push(Source { coll: c, library: Some((&r.library, library::library_name(doc, &r.library))), key: None, local: Some(&r.local) });
        }
    }
    out
}

/// One collection's row.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    /// The library it comes from (its name), shown over its first row; `None`: this file's.
    pub library: Option<String>,
    /// The collection's name.
    pub name: String,
    /// The name's hover: "Theme (from Brand)" for a library's.
    pub hover: String,
    /// What the picker shows: the mode's name, "Auto (Light)", or "Mixed".
    pub label: String,
    /// The Auto choice's label ("Auto (Light)": the mode the first layer inherits).
    pub auto: String,
    /// Every layer uses Auto (checked in the menu).
    pub is_auto: bool,
    /// The mode every layer has picked (checked in the menu).
    pub mode: Option<String>,
    pub modes: Vec<Mode>,
    /// Where a pick goes (`act` `set`): the library's id and the collection's id in it, and the
    /// collection's id in this file.
    pub library_id: Option<String>,
    pub key: Option<String>,
    pub local: Option<String>,
}

/// A mode of a collection.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Mode {
    pub id: String,
    pub name: String,
}

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Modes {
    pub rows: Vec<Row>,
}

fn row(doc: &Document, sel: &[NodeId], s: &Source<'_>, parent: &std::collections::BTreeMap<String, String>) -> Row {
    let c = s.coll;
    let name_of = |m: &str| c.modes.iter().find(|x| x.id == m).map_or("", |x| x.name.as_str()).to_string();
    // Each layer's own mode (None: Auto); None overall when they differ.
    let own: Option<Option<String>> = match s.local {
        Some(l) => common(doc, sel, |n| n.var_modes.get(l).cloned()),
        None => Some(None),
    };
    // Auto resolves as for the first selected layer: from its parent, or an instance's main.
    let inherited = s.local.and_then(|l| parent.get(l)).or(c.default_mode()).map_or(String::new(), |m| name_of(m));
    let auto = format!("Auto ({inherited})");
    let label = match &own {
        Some(Some(m)) => name_of(m),
        Some(None) => auto.clone(),
        None => "Mixed".into(),
    };
    Row {
        library: s.library.map(|(_, n)| n.to_string()),
        name: c.name.clone(),
        hover: s.library.map_or_else(|| c.name.clone(), |(_, lib)| format!("{} (from {lib})", c.name)),
        label,
        auto,
        is_auto: own == Some(None),
        mode: own.flatten(),
        modes: c.modes.iter().map(|m| Mode { id: m.id.clone(), name: m.name.clone() }).collect(),
        library_id: s.library.map(|(id, _)| id.to_string()),
        key: s.key.map(str::to_string),
        local: s.local.map(str::to_string),
    }
}

/// The section for the selection: only frames, and only when a collection has several modes.
// FigCraft: panels/right/paints.rs variable_modes, mode_section
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Modes> {
    if !sel.iter().all(|i| doc.node(*i).is_some_and(|n| n.kind.is_frame_like())) {
        return None;
    }
    let sources = sources(b, doc);
    if sources.is_empty() {
        return None;
    }
    let parent = sel.first().map(|i| doc.inherited_modes(*i)).unwrap_or_default();
    Some(Modes { rows: sources.iter().map(|s| row(doc, sel, s, &parent)).collect() })
}

/// No number fields.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

/// No number fields.
pub(crate) fn command(_doc: &Document, _key: &str, _ids: &Value, _v: f64) -> Option<(String, Value)> {
    None
}

fn text(p: &Value, key: &str) -> Option<String> {
    p.get(key).and_then(Value::as_str).map(str::to_string)
}

/// `set` `{ids, libraryId, key, local, mode}` (a row's ids; `mode` null: Auto): a library
/// collection goes through `library.setVariableMode` (copying it in); Auto on one never used here
/// is already so.
// FigCraft: panels/right/paints.rs set_variable_mode
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    if name != "set" {
        return Err(format!("modes: unknown action {name}"));
    }
    let mode = params.get("mode").cloned().unwrap_or(Value::Null);
    let ids = params.get("ids").filter(|i| i.as_array().is_some_and(|a| !a.is_empty())).cloned();
    let (cmd, mut p) = match (text(params, "libraryId"), text(params, "key"), text(params, "local")) {
        (Some(lib), Some(key), _) if !mode.is_null() => ("library.setVariableMode", json!({"library": lib, "collection": key, "mode": mode})),
        (_, _, Some(local)) => ("variable.setMode", json!({"collection": local, "mode": mode})),
        _ => return Ok(Value::Null),
    };
    if let (Some(ids), Some(o)) = (ids, p.as_object_mut()) {
        o.insert("ids".into(), ids);
    }
    b.run(cmd, &p)
}
