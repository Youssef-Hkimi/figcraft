//! STUDCRAFT: registers the `studcraft.*` commands. Only the adapter lives here; what each
//! command does is in `crates/studcraft-*` (STUDCRAFT.md lists every hook).

use serde_json::{Value, json};

use crate::cmd::CommandSpec;
use crate::{Result, Session};
use studcraft_core::commands as core;
use studcraft_core::icon_library;
use studcraft_core::icons;
use studcraft_core::project;
use studcraft_core::roblox::{Device, Rect as ScreenRect};
use studcraft_export::check;
use studcraft_export::commands as export;
use studcraft_skills::commands as skills;

const PROJECT_DEVICES_PARAMS: &str = "{devices?: [pc|phone|console] (at least one)}  the Roblox devices this file designs for, kept in the file. Without devices: which they are. With devices: set them; the device tabs, the checks and the agent instructions follow → {devices: [{id, name}]}";

const PROJECT_GAME_TYPE_PARAMS: &str = "{gameType? (a few words: simulator, obby, tycoon…; empty clears it)}  the kind of game this file is for, kept in it; agents match the style to it → {gameType: string|null}";

const ICONS_SEARCH_PARAMS: &str = "{query (words: coin, settings, close…), limit? (default 10, at most 50)}  find icons in the source this project uses (the person's packs first, then StudCraft's built-in library); search before building and place what fits with studcraft.icons.place {id} → {icons: [{id, name}], more (how many others matched), source: mine|builtin|both, askUser? (ask the person this first)}";
const ICONS_LIST_PARAMS: &str = "{query? (words in the icon's name), pack? (a pack id; builtin: the built-in library), limit? (default 200)}  the icons of the packs this project uses (names only; studcraft.icons.search is shorter, studcraft.icons.get gives a file). The built-in library is listed only with a query or pack builtin → {packs: [{id, name, count}], icons: [{id, pack, name}], more}";
const ICONS_GET_PARAMS: &str = "{id? (from studcraft.icons.search), pack?, name? (instead of id)}  one icon's file → {id, pack, name, kind: svg|png, svg? (the SVG text), data (base64)}";
const ICONS_PLACE_PARAMS: &str = "{id? (from studcraft.icons.search), pack?, name? (instead of id), x?, y?, parent? (a frame), width?, height?}  put an icon on the page (SVG: an editable frame; PNG: an image layer) → what file.import returns";
const PROJECT_ICON_PACKS_PARAMS: &str = "{pack?, on?}  the icon packs this file uses (kept in it), the built-in library (id builtin) first. With pack and on: turn it on or off → {source, packs: [{id, name, count, on, builtIn}]}";
const PROJECT_ICON_SOURCE_PARAMS: &str = "{source?: mine|builtin|both}  where this project's icons come from, kept in the file: the person's icon packs, StudCraft's built-in icons, or both (their packs first). Without source: the choice (chosen false: nobody chose yet, so ask the person `ask`) → {source, chosen, ask?}";

const FRAME_PARAMS: &str = "{device: pc|phone|console, x?, y?, parent?, name? (default \"<Device> Screen\"), select? (default true)}  a frame the size of a Roblox device's screen (no position: beside the page's right-most layer) → {id, sizing}";

const PREVIEW_PARAMS: &str = "{id? (a frame; default the screen the selection is in), size: pc-1920x1080|pc-1366x768|pc-2560x1080|phone-844x390|phone-667x375|tablet-1024x768|console-1920x1080, scale? (0.1 to 1, default 1), marks? (default true: the top bar, TV margin and touch controls, and the problems outlined)}  a picture of how the frame's export lands on that screen size: each top-level layer drawn at the size and place Roblox gives it (inside a layer everything scales with it) → {size, name, width, height, png (base64)}";

/// What every new Roblox screen reminds the agent of.
const SIZING_HINT: &str = "Size every top-level layer with Scale constraints (node.set constraints {horizontal: scale, vertical: scale}), give panels a maximum size (maxWidth, maxHeight) and lock square layers (constrainProportions), as the skill gui-position-and-size and the rule gui-sizing-rules say; then studcraft.roblox.check checks every screen size.";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        crate::spec!("studcraft.skills.list", "List skills and rules", skills::LIST_PARAMS, false, skills_list),
        crate::spec!("studcraft.skills.get", "Get a skill or rule", skills::GET_PARAMS, false, skills_get),
        crate::spec!("studcraft.skills.reload", "Reload skills and rules", skills::RELOAD_PARAMS, false, skills_reload),
        crate::spec!("studcraft.agent.instructions", "Instructions for agents", skills::INSTRUCTIONS_PARAMS, false, agent_instructions),
        crate::spec!("studcraft.export.roblox", "Export frame to Roblox", export::ROBLOX_PARAMS, false, export_roblox),
        crate::spec!("studcraft.roblox.devices", "List Roblox devices", core::DEVICES_PARAMS, false, roblox_devices),
        crate::spec!("studcraft.roblox.check", "Check frame on Roblox devices", check::CHECK_PARAMS, false, roblox_check),
        crate::spec!("studcraft.roblox.frame", "New Roblox device frame", FRAME_PARAMS, true, roblox_frame),
        crate::spec!("studcraft.roblox.preview", "Preview a frame on a Roblox screen size", PREVIEW_PARAMS, false, roblox_preview),
        crate::spec!("studcraft.project.devices", "Devices for this project", PROJECT_DEVICES_PARAMS, true, project_devices),
        crate::spec!("studcraft.project.gameType", "Game type for this project", PROJECT_GAME_TYPE_PARAMS, true, project_game_type),
        crate::spec!("studcraft.project.iconPacks", "Icon packs for this project", PROJECT_ICON_PACKS_PARAMS, true, project_icon_packs),
        crate::spec!("studcraft.project.iconSource", "Icon source for this project", PROJECT_ICON_SOURCE_PARAMS, true, project_icon_source),
        crate::spec!("studcraft.icons.search", "Search icons", ICONS_SEARCH_PARAMS, false, icons_search),
        crate::spec!("studcraft.icons.list", "List icons", ICONS_LIST_PARAMS, false, icons_list),
        crate::spec!("studcraft.icons.get", "Get an icon", ICONS_GET_PARAMS, false, icons_get),
        crate::spec!("studcraft.icons.place", "Place an icon", ICONS_PLACE_PARAMS, true, icons_place),
        crate::spec!("studcraft.settings.get", "Show StudCraft settings", core::SETTINGS_GET_PARAMS, false, settings_get),
        crate::spec!("studcraft.settings.hide", "Hide or show a feature", core::SETTINGS_HIDE_PARAMS, false, settings_hide),
        crate::spec!("studcraft.settings.reload", "Reload StudCraft settings", core::SETTINGS_RELOAD_PARAMS, false, settings_reload),
        crate::spec!("studcraft.view.fitOpened", "Fit an opened file or page", "{}", false, view_fit_opened),
    ]
}

/// Screen margins (pixels) around content fitted when a file or page opens: room for the device
/// tabs above and the tool bar below, and some air at the sides.
pub const FIT_MARGINS: (f64, f64, f64, f64) = (64.0, 88.0, 64.0, 96.0);

/// Fit the page's content when a file or page opens: never above 100%, clear of the canvas bars
/// (`FIT_MARGINS`: left, top, right, bottom). An empty page shows the origin at 100%.
fn view_fit_opened(s: &mut Session, _: &Value) -> Result<Value> {
    let ds = s.ds_mut()?;
    let Some(r) = ds.doc.page_content_bounds(ds.page).filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite()) else {
        ds.zoom_to_fit();
        return Ok(json!({"zoom": ds.view.zoom}));
    };
    let v = &mut ds.view;
    let (left, top, right, bottom) = FIT_MARGINS;
    let (aw, ah) = ((v.vw - left - right).max(50.0), (v.vh - top - bottom).max(50.0));
    v.zoom = (aw / r.width().max(1e-6)).min(ah / r.height().max(1e-6)).clamp(crate::ViewState::MIN_ZOOM, 1.0);
    // The content's centre goes to the middle of the area between the margins.
    let (mx, my) = (left + aw / 2.0 - v.vw / 2.0, top + ah / 2.0 - v.vh / 2.0);
    v.cx = r.center().x - mx / v.zoom;
    v.cy = r.center().y - my / v.zoom;
    Ok(json!({"zoom": v.zoom}))
}

fn skills_list(_: &mut Session, p: &Value) -> Result<Value> {
    skills::list(p).map_err(|e| crate::bad("studcraft.skills.list", e))
}

fn skills_get(_: &mut Session, p: &Value) -> Result<Value> {
    skills::get(p).map_err(|e| crate::bad("studcraft.skills.get", e))
}

fn skills_reload(_: &mut Session, p: &Value) -> Result<Value> {
    skills::reload(p).map_err(|e| crate::bad("studcraft.skills.reload", e))
}

fn agent_instructions(s: &mut Session, p: &Value) -> Result<Value> {
    let mut out = skills::instructions(p).map_err(|e| crate::bad("studcraft.agent.instructions", e))?;
    // The open file's devices: the agent designs and checks only for those.
    if let Ok(doc) = s.doc() {
        if let Some(kind) = doc.studcraft.get(GAME_TYPE_KEY)
            && let Some(text) = out.get("text").and_then(Value::as_str)
        {
            out["text"] = json!(format!(
                "{text}

This project is for a {kind} game: match the look to it."
            ));
        }
        let on = devices_of(doc);
        let names = on.iter().map(|d| d.name).collect::<Vec<_>>().join(", ");
        out["devices"] = json!(on.iter().map(|d| d.id).collect::<Vec<_>>());
        if let Some(text) = out.get("text").and_then(Value::as_str) {
            out["text"] = json!(format!(
                "{text}

This project designs for: {names}. Design and check only for these devices (`studcraft.project.devices` lists them; `studcraft.roblox.check` checks only them unless you name others)."
            ));
        }
    }
    // Where this file's icons come from: real icons instead of emoji.
    if s.doc().is_ok()
        && let Some(text) = out.get("text").and_then(Value::as_str)
    {
        let (source, _) = icon_source(s);
        let mine: Vec<icons::Pack> = if source.uses_mine() { packs_on(s) } else { Vec::new() };
        let mut from = Vec::new();
        if !mine.is_empty() {
            let names = mine.iter().map(|k| k.name.as_str()).collect::<Vec<_>>().join(", ");
            from.push(format!("the person's icon packs ({names}, {} icons)", mine.iter().map(|k| k.icons.len()).sum::<usize>()));
        }
        if source.uses_builtin()
            && let Some(lib) = icon_library::library()
        {
            from.push(format!(
                "StudCraft's built-in icons ({} icons: game items, coins and money, cursors, keyboard and mouse keys)",
                lib.icons.len()
            ));
        }
        let from = if from.is_empty() { "no icons yet (the person's packs are empty or off)".to_owned() } else { from.join(", then ") };
        let mut text = format!(
            "{text}

Icons: this project uses {from}. Before building, search with `studcraft.icons.search {{query}}` (a few words: coin, settings, close) for every icon the GUI needs and place each with `studcraft.icons.place {{id, parent, width, height}}`. Never use emoji and never leave an empty icon box."
        );
        if let Some(ask) = ask_icon_choice(s) {
            text = format!(
                "FIRST, before you build anything: this project has no icon choice yet. Ask the person exactly: \"{ask}\" If they want their own pack, tell them to click Upload my icon pack in StudCraft (it is asking them too). Save their answer with `studcraft.project.iconSource {{source: mine|builtin|both}}`, or read it there once they clicked.

{text}"
            );
            out["iconChoice"] = json!({ "chosen": false, "ask": ask });
        }
        out["text"] = json!(text);
    }
    Ok(out)
}

/// The key of the game type in the document's `studcraft` map.
const GAME_TYPE_KEY: &str = "gameType";

fn project_game_type(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.gameType";
    if let Some(v) = p.get("gameType") {
        let given = v.as_str().ok_or_else(|| crate::bad(cmd, "gameType: a few words"))?;
        let text: String = given.trim().chars().take(40).collect();
        let next = (!text.is_empty()).then_some(text);
        if s.doc()?.studcraft.get(GAME_TYPE_KEY) != next.as_ref() {
            let doc = s.doc_mut()?;
            match next {
                Some(t) => doc.studcraft.insert(GAME_TYPE_KEY.into(), t),
                None => doc.studcraft.remove(GAME_TYPE_KEY),
            };
        }
    }
    Ok(json!({ "gameType": s.doc()?.studcraft.get(GAME_TYPE_KEY) }))
}

/// The devices the file `doc` designs for (every device when it says nothing).
fn devices_of(doc: &figcraft_doc::Document) -> Vec<&'static Device> {
    project::devices(doc.studcraft.get(project::DEVICES_KEY).map(String::as_str))
}

fn project_devices(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.devices";
    if let Some(list) = p.get("devices") {
        let ids = list
            .as_array()
            .ok_or_else(|| crate::bad(cmd, "devices: a list of pc|phone|console"))?
            .iter()
            .map(|v| v.as_str().ok_or_else(|| crate::bad(cmd, "devices: a list of pc|phone|console")))
            .collect::<Result<Vec<_>>>()?;
        let stored = project::store(&ids).map_err(|e| crate::bad(cmd, e))?;
        // Only an actual change touches the file (and becomes an undo step).
        if s.doc()?.studcraft.get(project::DEVICES_KEY) != stored.as_ref() {
            let doc = s.doc_mut()?;
            match stored {
                Some(text) => doc.studcraft.insert(project::DEVICES_KEY.into(), text),
                None => doc.studcraft.remove(project::DEVICES_KEY),
            };
        }
    }
    let on = devices_of(s.doc()?);
    Ok(json!({ "devices": on.iter().map(|d| json!({ "id": d.id, "name": d.name })).collect::<Vec<_>>() }))
}

/// The packs this file turned off.
fn packs_off(s: &Session) -> Vec<String> {
    s.doc().map(|d| icons::off(d.studcraft.get(icons::OFF_KEY).map(String::as_str))).unwrap_or_default()
}

/// The person's packs that are on in this file (none when the app keeps no packs).
fn packs_on(s: &Session) -> Vec<icons::Pack> {
    let off = packs_off(s);
    icons::root().map(|root| icons::packs(&root).into_iter().filter(|k| !off.contains(&k.id)).collect()).unwrap_or_default()
}

/// Where this file's icons come from, and whether someone chose it.
fn icon_source(s: &Session) -> (icons::Source, bool) {
    let stored = s.doc().ok().and_then(|d| d.studcraft.get(icons::SOURCE_KEY).cloned());
    (icons::Source::in_use(stored.as_deref()), icons::Source::stored(stored.as_deref()).is_some())
}

fn set_icon_source(s: &mut Session, source: icons::Source) -> Result<()> {
    if s.doc()?.studcraft.get(icons::SOURCE_KEY).map(String::as_str) != Some(source.as_str()) {
        s.doc_mut()?.studcraft.insert(icons::SOURCE_KEY.into(), source.as_str().into());
    }
    Ok(())
}

/// Nobody chose where this file's icons come from: the interface asks the person too (a small
/// dialog), and the question for the agent to ask.
fn ask_icon_choice(s: &mut Session) -> Option<&'static str> {
    if s.doc().is_err() || icon_source(s).1 {
        return None;
    }
    s.request_ui("studcraft.iconChoice", json!({ "ask": icons::ASK }));
    Some(icons::ASK)
}

/// Add the icon question to an agent's answer while nobody chose.
fn with_icon_question(s: &mut Session, mut out: Value) -> Value {
    if let Some(ask) = ask_icon_choice(s)
        && let Value::Object(m) = &mut out
    {
        m.insert("askUser".into(), json!(format!("Before building, ask the person: \"{ask}\" Then save it with studcraft.project.iconSource.")));
    }
    out
}

fn project_icon_source(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.iconSource";
    if let Some(v) = p.get("source") {
        let source = v.as_str().and_then(icons::Source::parse).ok_or_else(|| crate::bad(cmd, "source: mine, builtin or both"))?;
        set_icon_source(s, source)?;
    }
    let (source, chosen) = icon_source(s);
    let mut out = json!({ "source": source, "chosen": chosen });
    if !chosen {
        out["ask"] = json!(icons::ASK);
    }
    Ok(out)
}

fn project_icon_packs(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.project.iconPacks";
    let root = icons::root();
    if let Some(id) = p.get("pack").and_then(Value::as_str) {
        let on = p.get("on").and_then(Value::as_bool).ok_or_else(|| crate::bad(cmd, "on: true or false"))?;
        let (source, _) = icon_source(s);
        if id == icon_library::ID {
            set_icon_source(s, source.with_builtin(on))?;
        } else {
            root.as_deref().and_then(|r| icons::pack(r, id)).ok_or_else(|| crate::bad(cmd, format!("there is no icon pack `{id}`")))?;
            let stored = s.doc()?.studcraft.get(icons::OFF_KEY).cloned();
            let next = icons::store_off(stored.as_deref(), id, on);
            if next != stored {
                let doc = s.doc_mut()?;
                match next {
                    Some(text) => doc.studcraft.insert(icons::OFF_KEY.into(), text),
                    None => doc.studcraft.remove(icons::OFF_KEY),
                };
            }
            // Turning one of the person's packs on uses their packs again.
            if on && !source.uses_mine() {
                set_icon_source(s, source.with_mine())?;
            }
        }
    }
    let (source, _) = icon_source(s);
    let off = packs_off(s);
    let mut packs = Vec::new();
    if let Some(lib) = icon_library::library() {
        packs.push(
            json!({ "id": icon_library::ID, "name": icon_library::NAME, "count": lib.icons.len(), "on": source.uses_builtin(), "builtIn": true }),
        );
    }
    for k in root.as_deref().map(icons::packs).unwrap_or_default() {
        packs.push(json!({ "id": k.id, "name": k.name, "count": k.icons.len(), "on": source.uses_mine() && !off.contains(&k.id), "builtIn": false }));
    }
    Ok(json!({ "source": source, "packs": packs }))
}

/// An icon's id as agents see it: `builtin:<pack>/<icon>` or `<pack id>:<icon name>`.
fn icon_id(pack: &str, name: &str) -> String {
    format!("{pack}:{name}")
}

fn icons_search(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.icons.search";
    let query = p
        .get("query")
        .and_then(Value::as_str)
        .filter(|q| !q.trim().is_empty())
        .ok_or_else(|| crate::bad(cmd, "query: a few words, such as coin or close"))?;
    let limit = p.get("limit").and_then(Value::as_u64).map_or(10, |n| n.clamp(1, 50) as usize);
    let (source, _) = icon_source(s);
    let mut found = Vec::new();
    let mut total = 0;
    if source.uses_mine() {
        let packs = packs_on(s);
        let mine = icons::search(&packs, query, usize::MAX);
        total += mine.len();
        found.extend(mine.into_iter().take(limit).map(|(k, name)| json!({ "id": icon_id(&k.id, name), "name": name })));
    }
    if source.uses_builtin()
        && let Some(lib) = icon_library::library()
    {
        let (hits, count) = lib.search(query, limit);
        total += count;
        found.extend(hits.into_iter().map(|e| json!({ "id": icon_id(icon_library::ID, &e.id), "name": e.name })));
    }
    found.truncate(limit);
    let out = json!({ "icons": found, "more": total.saturating_sub(found.len()), "source": source });
    Ok(with_icon_question(s, out))
}

fn icons_list(s: &mut Session, p: &Value) -> Result<Value> {
    let (source, _) = icon_source(s);
    let wanted = p.get("pack").and_then(Value::as_str);
    let packs: Vec<icons::Pack> =
        if source.uses_mine() { packs_on(s).into_iter().filter(|k| wanted.is_none_or(|w| w == k.id)).collect() } else { Vec::new() };
    let limit = p.get("limit").and_then(Value::as_u64).map_or(200, |n| n.clamp(1, 2000) as usize);
    let query = p.get("query").and_then(Value::as_str).unwrap_or("");
    let mut list: Vec<Value> = icons::search(&packs, query, limit + 1)
        .into_iter()
        .map(|(k, name)| json!({ "id": icon_id(&k.id, name), "pack": k.id, "name": name }))
        .collect();
    let mut summary: Vec<Value> = packs.iter().map(|k| json!({ "id": k.id, "name": k.name, "count": k.icons.len() })).collect();
    if source.uses_builtin()
        && wanted.is_none_or(|w| w == icon_library::ID)
        && let Some(lib) = icon_library::library()
    {
        summary.insert(0, json!({ "id": icon_library::ID, "name": icon_library::NAME, "count": lib.icons.len() }));
        let hits: Vec<&icon_library::Entry> = if query.trim().is_empty() {
            if wanted.is_some() { lib.icons.iter().take(limit + 1).collect() } else { Vec::new() }
        } else {
            lib.search(query, limit + 1).0
        };
        list.extend(hits.into_iter().map(|e| json!({ "id": icon_id(icon_library::ID, &e.id), "pack": icon_library::ID, "name": e.name })));
    }
    let more = list.len() > limit;
    list.truncate(limit);
    let out = json!({ "packs": summary, "icons": list, "more": more });
    Ok(with_icon_question(s, out))
}

/// The icon `p` names (`id`, or `pack` and `name`), from a source this file uses: its pack, its
/// name for a layer, its kind and bytes.
fn icon_bytes(s: &Session, cmd: &str, p: &Value) -> Result<(String, String, String, icons::Kind, Vec<u8>)> {
    let (pack, name) = match p.get("id").and_then(Value::as_str) {
        Some(id) => {
            id.split_once(':').map(|(a, b)| (a.to_owned(), b.to_owned())).ok_or_else(|| crate::bad(cmd, "id: an id from studcraft.icons.search"))?
        }
        None => (
            p.get("pack").and_then(Value::as_str).ok_or_else(|| crate::bad(cmd, "id (from studcraft.icons.search), or pack and name"))?.to_owned(),
            p.get("name").and_then(Value::as_str).ok_or_else(|| crate::bad(cmd, "name: an icon name"))?.to_owned(),
        ),
    };
    let (source, _) = icon_source(s);
    let (path, kind, label) = if pack == icon_library::ID {
        if !source.uses_builtin() {
            return Err(crate::bad(cmd, "this project doesn't use StudCraft's built-in icons (studcraft.project.iconSource)"));
        }
        let lib = icon_library::library().ok_or_else(|| crate::bad(cmd, "StudCraft's built-in icons aren't installed"))?;
        let label = lib.get(&name).map(|e| e.name.clone()).ok_or_else(|| crate::bad(cmd, format!("there is no built-in icon `{name}`")))?;
        let (path, kind) = lib.file(&name).ok_or_else(|| crate::bad(cmd, format!("there is no built-in icon `{name}`")))?;
        (path, kind, label)
    } else {
        if !source.uses_mine() {
            return Err(crate::bad(cmd, "this project uses only StudCraft's built-in icons (studcraft.project.iconSource)"));
        }
        if packs_off(s).contains(&pack) {
            return Err(crate::bad(cmd, format!("the icon pack `{pack}` is turned off for this project")));
        }
        let root = icons::root().ok_or_else(|| crate::bad(cmd, "this app keeps no icon packs"))?;
        let (path, kind) = icons::file(&root, &pack, &name).map_err(|e| crate::bad(cmd, e))?;
        (path, kind, name.clone())
    };
    // STUDCRAFT: the icon library and packs are the app's own folders (the path comes from the
    // catalog or `icons::file`, not from the command), so an agent confined to its folders may
    // still use them.
    let bytes = crate::automation::file_access::app_owned(|| crate::automation::file_access::read_capped(&path, icons::MAX_ICON_BYTES))
        .map_err(|e| crate::bad(cmd, format!("can't read the icon: {e}")))?;
    Ok((pack, name, label, kind, bytes))
}

fn icons_get(s: &mut Session, p: &Value) -> Result<Value> {
    use base64::Engine as _;
    let (pack, name, _, kind, bytes) = icon_bytes(s, "studcraft.icons.get", p)?;
    let mut out = json!({ "id": icon_id(&pack, &name), "pack": pack, "name": name, "kind": kind, "data": base64::engine::general_purpose::STANDARD.encode(&bytes) });
    if kind == icons::Kind::Svg {
        out["svg"] = json!(String::from_utf8_lossy(&bytes));
    }
    Ok(out)
}

/// Put an icon on the page or inside `parent`, at `x`/`y` (relative to the parent) and the size
/// asked for: a PNG as an image layer, an SVG as an editable frame scaled to fit `width`/`height`.
fn icons_place(s: &mut Session, p: &Value) -> Result<Value> {
    use base64::Engine as _;
    let cmd = "studcraft.icons.place";
    let (_, _, label, kind, bytes) = icon_bytes(s, cmd, p)?;
    let num = |k: &str| p.get(k).and_then(Value::as_f64);
    let out = match kind {
        icons::Kind::Png => {
            let mut q = json!({ "data": base64::engine::general_purpose::STANDARD.encode(&bytes), "name": label });
            for key in ["x", "y", "parent", "width", "height"] {
                if let Some(v) = p.get(key) {
                    q[key] = v.clone();
                }
            }
            crate::cmd::create::place_image(s, &q)?
        }
        icons::Kind::Svg => {
            let page = s.page()?;
            let parent = match p.get("parent").and_then(Value::as_u64) {
                Some(id) => {
                    let id = figcraft_doc::NodeId(id);
                    s.doc()?.node(id).ok_or_else(|| crate::bad(cmd, format!("there is no layer {}", id.0)))?;
                    id
                }
                None => page,
            };
            let doc = s.doc_mut()?;
            let imported = figcraft_svg::import_svg_with_notes(doc, &bytes, parent, num("x").unwrap_or(0.0), num("y").unwrap_or(0.0), &label)
                .map_err(|e| crate::bad(cmd, e.to_string()))?;
            let id = imported.frame;
            if let Some((w, h)) = doc.node(id).map(|n| (n.width, n.height))
                && w > 0.0
                && h > 0.0
            {
                let k = match (num("width"), num("height")) {
                    (Some(tw), Some(th)) => (tw / w).min(th / h),
                    (Some(tw), None) => tw / w,
                    (None, Some(th)) => th / h,
                    (None, None) => 1.0,
                };
                crate::cmd::arrange::scale_node(doc, id, k)?;
            }
            s.set_selection(vec![id]);
            let mut out = json!({ "id": id.0 });
            if !imported.notes.is_empty() {
                out["warnings"] = json!(imported.notes);
            }
            out
        }
    };
    Ok(with_icon_question(s, out))
}

fn export_roblox(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.export.roblox";
    let id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    export::roblox(s.doc()?, id, p).map_err(|e| crate::bad(cmd, e))
}

fn roblox_devices(_: &mut Session, p: &Value) -> Result<Value> {
    core::devices(p).map_err(|e| crate::bad("studcraft.roblox.devices", e))
}

fn roblox_check(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.roblox.check";
    let given = p.get("id").is_some() || p.get("ids").is_some();
    let mut id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    // From the selection: the screen it is in, as the Design panel's Roblox section shows.
    if !given {
        id = check::screen_of(s.doc()?, id).ok_or_else(|| crate::bad(cmd, "select a frame on the page or a layer in one"))?;
    }
    // No devices named: the ones this project designs for.
    let mut p = p.clone();
    if let Value::Object(m) = &mut p
        && !m.contains_key("devices")
    {
        m.insert("devices".into(), json!(devices_of(s.doc()?).iter().map(|d| d.id).collect::<Vec<_>>()));
    }
    check::run(s.doc()?, id, &p).map_err(|e| crate::bad(cmd, e))
}

fn roblox_frame(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "studcraft.roblox.frame";
    let mut q = match p {
        Value::Object(m) => m.clone(),
        _ => return Err(crate::bad(cmd, "params must be an object")),
    };
    let name = q.remove("device").and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let d = studcraft_core::roblox::device(&name).ok_or_else(|| crate::bad(cmd, "device: pc|phone|console"))?;
    q.insert("type".into(), json!("frame"));
    q.insert("width".into(), json!(d.width));
    q.insert("height".into(), json!(d.height));
    q.entry("name").or_insert(json!(format!("{} Screen", d.name)));
    // No position on the page: beside the right-most top-level layer, as frame presets land.
    if !q.contains_key("x") && !q.contains_key("y") && !q.contains_key("parent") {
        let (x, y) = free_spot(s, d.width, d.height)?;
        q.insert("x".into(), json!(x));
        q.insert("y".into(), json!(y));
    }
    let mut out = crate::cmd::create::create(s, &Value::Object(q))?;
    if let Value::Object(m) = &mut out {
        m.insert("sizing".into(), json!(SIZING_HINT));
    }
    // An agent (kept to its folders) starting a GUI in a file without an icon choice asks first.
    if crate::automation::file_access::current().is_some() {
        out = with_icon_question(s, out);
    }
    Ok(out)
}

/// `studcraft.roblox.preview`: the frame's top-level layers (and deeper ones with their own size
/// limits) drawn where `studcraft_core::roblox::layout` puts them on one screen size.
fn roblox_preview(s: &mut Session, p: &Value) -> Result<Value> {
    use base64::Engine as _;
    use studcraft_core::roblox;
    let cmd = "studcraft.roblox.preview";
    let Value::Object(m) = p else { return Err(crate::bad(cmd, "params must be an object")) };
    if let Some(k) = m.keys().find(|k| !matches!(k.as_str(), "id" | "ids" | "size" | "scale" | "marks")) {
        return Err(crate::bad(cmd, format!("unknown parameter `{k}`")));
    }
    let hint = || format!("size: {}", roblox::SIZES.iter().map(|d| d.id).collect::<Vec<_>>().join("|"));
    let size = m.get("size").and_then(Value::as_str).and_then(roblox::size).ok_or_else(|| crate::bad(cmd, hint()))?;
    let k = m.get("scale").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.1, 1.0);
    let marks = m.get("marks").and_then(Value::as_bool).unwrap_or(true);
    let given = m.contains_key("id") || m.contains_key("ids");
    let mut id = crate::params::req_targets(cmd, s, p)?.first().copied().ok_or_else(|| crate::bad(cmd, "select a frame"))?;
    if !given {
        id = check::screen_of(s.doc()?, id).ok_or_else(|| crate::bad(cmd, "select a frame on the page or a layer in one"))?;
    }
    let mut doc = s.doc()?.clone();
    let (_, _, items) = check::items(&doc, id).map_err(|e| crate::bad(cmd, e))?;
    let (lay, findings) = roblox::check(size, &items);
    let parents = roblox::parents(&items);
    let mut img = Canvas::new((size.width * k).round().max(1.0) as u32, (size.height * k).round().max(1.0) as u32, k)
        .ok_or_else(|| crate::bad(cmd, "the picture is too large"))?;
    img.fill(roblox::Rect::new(0.0, 0.0, size.width, size.height), [58, 63, 71, 255], false);
    // Pieces: the top-level layers of a screen (its own fill isn't exported), or the whole frame
    // when it is one panel, and deeper layers with their own limits (they size themselves).
    let screen = items.first().is_some_and(|r| roblox::is_screen(r.rect.w, r.rect.h));
    let top = if screen { 1 } else { 0 };
    let piece: Vec<bool> = items.iter().map(|it| it.depth == top || (it.depth > top && it.constrained())).collect();
    let inside = |j: usize, i: usize| {
        let mut a = parents[j];
        while let Some(x) = a {
            if x == i {
                return true;
            }
            a = parents[x];
        }
        false
    };
    for i in (0..items.len()).filter(|&i| piece[i]) {
        let (r, it) = (lay.rects[i], &items[i]);
        let own: Vec<usize> = (0..items.len()).filter(|&j| piece[j] && inside(j, i)).collect();
        let show = |doc: &mut figcraft_doc::Document, on: bool| {
            for &j in &own {
                if let Ok(n) = doc.get_mut(figcraft_doc::NodeId(items[j].id)) {
                    n.visible = on;
                }
            }
        };
        show(&mut doc, false);
        let nid = figcraft_doc::NodeId(it.id);
        let scale = ((r.w / it.rect.w.max(1e-6)).max(r.h / it.rect.h.max(1e-6)) * k).clamp(0.01, 8.0);
        let drawn = doc.world_bounds(nid).and_then(|b| figcraft_render::render_area(&doc, &[nid], b, scale));
        show(&mut doc, true);
        if let Some(pic) = drawn {
            img.draw(&pic, r);
        }
    }
    if marks {
        let (w, h) = (size.width, size.height);
        let bands = |o: roblox::Rect| {
            [
                roblox::Rect::new(0.0, 0.0, w, o.y),
                roblox::Rect::new(0.0, o.y + o.h, w, h - o.y - o.h),
                roblox::Rect::new(0.0, o.y, o.x, o.h),
                roblox::Rect::new(o.x + o.w, o.y, w - o.x - o.w, o.h),
            ]
        };
        for band in bands(lay.area) {
            img.fill(band, [20, 22, 26, 210], false);
        }
        if lay.safe != lay.area {
            for band in bands(lay.safe) {
                img.fill(band, [255, 196, 0, 50], false);
            }
        }
        for z in roblox::controls(size) {
            img.fill(z.rect, [255, 255, 255, 70], true);
        }
        let t = 3.0 / k;
        for f in &findings {
            let Some(at) = items.iter().position(|it| it.id == f.node) else { continue };
            let r = lay.rects[at];
            let c = if f.severity == roblox::Severity::Fail { [239, 68, 68, 255] } else { [245, 158, 11, 255] };
            for edge in [
                roblox::Rect::new(r.x, r.y, r.w, t),
                roblox::Rect::new(r.x, r.y + r.h - t, r.w, t),
                roblox::Rect::new(r.x, r.y, t, r.h),
                roblox::Rect::new(r.x + r.w - t, r.y, t, r.h),
            ] {
                img.fill(edge, c, false);
            }
        }
    }
    let png = figcraft_render::encode_png(&img.pix).map_err(|e| crate::bad(cmd, format!("could not make the picture: {e}")))?;
    Ok(json!({
        "size": size.id, "name": size.name, "width": img.pix.width(), "height": img.pix.height(),
        "png": base64::engine::general_purpose::STANDARD.encode(png),
    }))
}

/// The preview's picture: premultiplied RGBA, drawn in screen units times `k`.
struct Canvas {
    pix: figcraft_render::Pixmap,
    k: f64,
}

impl Canvas {
    fn new(w: u32, h: u32, k: f64) -> Option<Self> {
        Some(Self { pix: figcraft_render::Pixmap::new(w, h)?, k })
    }

    /// Pixel bounds of `r` on the canvas: x0, y0, x1, y1.
    fn span(&self, r: ScreenRect) -> (u32, u32, u32, u32) {
        let (w, h) = (f64::from(self.pix.width()), f64::from(self.pix.height()));
        let at = |v: f64, max: f64| (v * self.k).round().clamp(0.0, max) as u32;
        (at(r.x, w), at(r.y, h), at(r.x + r.w, w), at(r.y + r.h, h))
    }

    /// Paint `c` (straight RGBA) over `r`; `round`: only the ellipse inside it.
    fn fill(&mut self, r: ScreenRect, c: [u8; 4], round: bool) {
        let (x0, y0, x1, y1) = self.span(r);
        let (cx, cy, rx, ry) =
            ((r.x + r.w / 2.0) * self.k, (r.y + r.h / 2.0) * self.k, (r.w * self.k / 2.0).max(1e-6), (r.h * self.k / 2.0).max(1e-6));
        let a = f64::from(c[3]) / 255.0;
        let src = [f64::from(c[0]) * a, f64::from(c[1]) * a, f64::from(c[2]) * a, a * 255.0];
        let width = self.pix.width() as usize;
        let data = self.pix.data_mut();
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = ((f64::from(x) + 0.5 - cx) / rx, (f64::from(y) + 0.5 - cy) / ry);
                if round && dx * dx + dy * dy > 1.0 {
                    continue;
                }
                let o = (y as usize * width + x as usize) * 4;
                for i in 0..4 {
                    data[o + i] = (src[i] + f64::from(data[o + i]) * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    /// Draw `pic` stretched over `r` (bilinear), over what is there.
    fn draw(&mut self, pic: &figcraft_render::Pixmap, r: ScreenRect) {
        let (x0, y0, x1, y1) = self.span(r);
        let (pw, ph) = (pic.width() as usize, pic.height() as usize);
        if pw == 0 || ph == 0 || x1 <= x0 || y1 <= y0 {
            return;
        }
        let (fx, fy) = (pw as f64 / f64::from(x1 - x0), ph as f64 / f64::from(y1 - y0));
        let src = pic.data();
        let at = |x: usize, y: usize, i: usize| f64::from(src[(y.min(ph - 1) * pw + x.min(pw - 1)) * 4 + i]);
        let width = self.pix.width() as usize;
        let data = self.pix.data_mut();
        for y in y0..y1 {
            let sy = ((f64::from(y - y0) + 0.5) * fy - 0.5).max(0.0);
            let (iy, ty) = (sy.floor() as usize, sy.fract());
            for x in x0..x1 {
                let sx = ((f64::from(x - x0) + 0.5) * fx - 0.5).max(0.0);
                let (ix, tx) = (sx.floor() as usize, sx.fract());
                let px = |i| {
                    let top = at(ix, iy, i) * (1.0 - tx) + at(ix + 1, iy, i) * tx;
                    let bottom = at(ix, iy + 1, i) * (1.0 - tx) + at(ix + 1, iy + 1, i) * tx;
                    top * (1.0 - ty) + bottom * ty
                };
                let a = px(3) / 255.0;
                let o = (y as usize * width + x as usize) * 4;
                for i in 0..4 {
                    data[o + i] = (px(i) + f64::from(data[o + i]) * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// Where a new top-level frame of `w` x `h` goes: 100 px right of the right-most layer on the
/// page, else centred in the view.
fn free_spot(s: &Session, w: f64, h: f64) -> Result<(f64, f64)> {
    let ds = s.ds()?;
    let doc = &ds.doc;
    let right_most = doc
        .node(ds.page)
        .map(|pg| pg.children.iter().filter_map(|c| doc.world_bounds(*c)).filter(|b| b.x1.is_finite() && b.y0.is_finite()).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .max_by(|a, b| a.x1.total_cmp(&b.x1));
    Ok(match right_most {
        Some(b) => ((b.x1 + 100.0).round(), b.y0.round()),
        None => ((ds.view.cx - w / 2.0).round(), (ds.view.cy - h / 2.0).round()),
    })
}

fn settings_get(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_get(p).map_err(|e| crate::bad("studcraft.settings.get", e))
}

fn settings_hide(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_hide(p).map_err(|e| crate::bad("studcraft.settings.hide", e))
}

fn settings_reload(_: &mut Session, p: &Value) -> Result<Value> {
    core::settings_reload(p).map_err(|e| crate::bad("studcraft.settings.reload", e))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::Session;

    #[test]
    fn an_opened_file_fits_at_most_at_100_percent_and_clear_of_the_canvas_bars() {
        let mut s = Session::new();
        let size = |s: &mut Session| {
            let v = &mut s.ds_mut().expect("doc").view;
            (v.vw, v.vh) = (1000.0, 700.0);
        };
        size(&mut s);
        assert_eq!(s.execute("studcraft.view.fitOpened", &json!({})).expect("empty")["zoom"], json!(1.0), "an empty page shows 100%");
        s.execute("frame.create", &json!({"x": 400, "y": 300, "width": 200, "height": 120})).expect("small");
        assert_eq!(s.execute("studcraft.view.fitOpened", &json!({})).expect("small")["zoom"], json!(1.0), "a small frame isn't blown up");
        s.execute("frame.create", &json!({"x": -2000, "y": -1500, "width": 4000, "height": 3000})).expect("large");
        let z = s.execute("studcraft.view.fitOpened", &json!({})).expect("large")["zoom"].as_f64().expect("zoom");
        assert!(z < 1.0, "a large frame is zoomed out");
        let v = s.ds().expect("doc").view.clone();
        let (ox, oy) = v.origin();
        let (left, top, right, bottom) = super::FIT_MARGINS;
        let (x0, y0, x1, y1) = ((-2000.0 - ox) * z, (-1500.0 - oy) * z, (2000.0 - ox) * z, (1500.0 - oy) * z);
        assert!(
            x0 >= left - 0.5 && y0 >= top - 0.5 && x1 <= v.vw - right + 0.5 && y1 <= v.vh - bottom + 0.5,
            "inside the margins: {x0} {y0} {x1} {y1}"
        );
    }

    #[test]
    fn export_reads_a_frame_built_by_commands_and_falls_back_to_the_selection() {
        let mut s = Session::new();
        let shop = s.execute("frame.create", &json!({"x": 0, "y": 0, "width": 600, "height": 400, "name": "Shop"})).expect("frame")["id"].clone();
        s.execute("frame.create", &json!({"parent": shop, "x": 20, "y": 300, "width": 200, "height": 60, "name": "BuyButton"})).expect("button");
        let out = s.execute("studcraft.export.roblox", &json!({"id": shop})).expect("export");
        assert_eq!(out["gui"], "ShopGui");
        assert!(out["code"].as_str().is_some_and(|c| c.contains("\"TextButton\"")), "the button is clickable in Roblox");
        s.execute("select.set", &json!({"ids": [shop]})).expect("select");
        assert_eq!(s.execute("studcraft.export.roblox", &json!({"format": "json"})).expect("selection")["json"]["gui"]["class"], "ScreenGui");
        assert!(s.execute("studcraft.export.roblox", &json!({"id": shop, "format": "rbxl"})).is_err());
    }

    #[test]
    fn a_device_frame_is_checked_and_a_small_button_fails_only_on_the_phone() {
        let mut s = Session::new();
        let screen = s.execute("studcraft.roblox.frame", &json!({"device": "pc"})).expect("frame")["id"].clone();
        let pc = studcraft_core::roblox::device("pc").map(|d| (d.width, d.height));
        let node = figcraft_doc::NodeId(screen.as_u64().expect("numeric id"));
        assert_eq!(s.doc().expect("doc").node(node).map(|n| (n.width, n.height)), pc, "the frame is the device's screen");
        let play = s
            .execute("frame.create", &json!({"parent": screen, "x": 860, "y": 500, "width": 200, "height": 80, "name": "PlayButton"}))
            .expect("button")["id"]
            .clone();
        // New layers keep pixels from the top-left: every device fails until they use Scale.
        let out = s.execute("studcraft.roblox.check", &json!({"id": screen, "detail": true})).expect("check");
        let design = |out: &Value, dev: &str| out["devices"].as_array().into_iter().flatten().find(|d| d["id"] == dev).map(|d| d["design"].clone());
        assert!(design(&out, "pc").is_some_and(|f| f.as_array().is_some_and(|f| f.iter().any(|f| f["rule"] == "offset"))));
        // The short answer (the default) names it once, on every device, with its fix.
        let short = s.execute("studcraft.roblox.check", &json!({"id": screen})).expect("short check");
        let offset = short["problems"].as_array().and_then(|p| p.iter().find(|p| p["rule"] == "offset").cloned()).unwrap_or_default();
        assert_eq!(offset["on"], json!(["pc", "phone", "console"]), "{short}");
        assert!(offset["fix"].as_str().is_some_and(|f| f.contains("Scale")) && offset.get("sizes").is_none());
        assert!(short["devices"].as_array().is_some_and(|d| d.iter().all(|d| d["passed"] == false && d["problems"].as_u64() >= Some(1))));
        s.execute("node.set", &json!({"id": play, "props": {"constraints": {"horizontal": "scale", "vertical": "scale"}}})).expect("scale");
        let short = s.execute("studcraft.roblox.check", &json!({"id": screen})).expect("short check");
        let tap = short["problems"].as_array().and_then(|p| p.iter().find(|p| p["rule"] == "tapSize").cloned()).unwrap_or_default();
        assert!(tap["on"].as_array().is_some_and(|on| on.contains(&json!("phone-667x375")) && !on.contains(&json!("pc-1920x1080"))), "{short}");
        assert!(tap["problem"].as_str().is_some_and(|m| m.contains("Small phone")), "the fix is for the smallest screen: {tap}");
        assert!(serde_json::to_string(&short).is_ok_and(|t| t.len() < 1500), "a short answer: {short}");
        let out = s.execute("studcraft.roblox.check", &json!({"id": screen, "detail": true})).expect("check");
        let failed = |dev: &str| out["devices"].as_array().into_iter().flatten().find(|d| d["id"] == dev).is_some_and(|d| d["passed"] == false);
        assert!(failed("phone"), "200x80 at 1080p shrinks below a finger on a phone");
        assert!(!failed("pc") && !failed("console"));
        let small_phone =
            out["devices"][1]["sizes"].as_array().and_then(|z| z.iter().find(|z| z["id"] == "phone-667x375").cloned()).unwrap_or_default();
        assert!(
            small_phone["findings"]
                .as_array()
                .is_some_and(|f| f.iter().any(|f| f["rule"] == "tapSize" && f["fix"].as_str().is_some_and(|t| t.contains("44"))))
        );
        // Only the sizes asked for.
        let one = s.execute("studcraft.roblox.check", &json!({"id": screen, "sizes": ["pc-2560x1080"], "detail": true})).expect("one size");
        assert!(s.execute("studcraft.roblox.check", &json!({"id": screen, "detail": "yes"})).is_err());
        assert_eq!(one["devices"].as_array().map(Vec::len), Some(1));
        assert_eq!(one["devices"][0]["sizes"].as_array().map(Vec::len), Some(1));
        assert!(s.execute("studcraft.roblox.check", &json!({"id": screen, "sizes": ["pc-800x600"]})).is_err());
        assert!(s.execute("studcraft.roblox.frame", &json!({"device": "watch"})).is_err());
        // From a selected button: the screen it is in is checked, as in the Design panel.
        let button = s
            .execute("frame.create", &json!({"parent": screen, "x": 10, "y": 10, "width": 300, "height": 300, "name": "BigButton"}))
            .expect("big")["id"]
            .clone();
        s.execute("select.set", &json!({"ids": [button]})).expect("select");
        assert_eq!(s.execute("studcraft.roblox.check", &json!({"detail": true})).expect("from selection")["design"]["width"], json!(1920.0));
    }

    #[test]
    fn a_preview_is_a_picture_of_the_screen_size_and_new_screens_remind_agents_of_sizing() {
        use base64::Engine as _;
        let mut s = Session::new();
        let made = s.execute("studcraft.roblox.frame", &json!({"device": "pc"})).expect("frame");
        assert!(made["sizing"].as_str().is_some_and(|t| t.contains("gui-position-and-size")));
        let screen = made["id"].clone();
        s.execute("frame.create", &json!({"parent": screen, "x": 460, "y": 190, "width": 1000, "height": 700, "name": "Shop"})).expect("panel");
        let out = s.execute("studcraft.roblox.preview", &json!({"id": screen, "size": "pc-2560x1080", "scale": 0.5})).expect("preview");
        assert_eq!((out["width"].clone(), out["height"].clone()), (json!(1280), json!(540)));
        let png = base64::engine::general_purpose::STANDARD.decode(out["png"].as_str().unwrap_or_default()).unwrap_or_default();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "a PNG picture");
        assert!(s.execute("studcraft.roblox.preview", &json!({"id": screen, "size": "huge"})).is_err());
        assert!(s.execute("studcraft.roblox.preview", &json!({"id": screen, "size": "pc-1920x1080", "zoom": 2})).is_err());
    }

    #[test]
    fn a_projects_devices_are_kept_in_the_file_and_steer_checks_and_agents() {
        let mut s = Session::new();
        let count = |s: &mut Session| s.execute("studcraft.project.devices", &json!({})).expect("get")["devices"].as_array().map(Vec::len);
        assert_eq!(count(&mut s), Some(3), "a new file designs for every device");
        s.execute("studcraft.project.devices", &json!({"devices": ["console", "pc"]})).expect("set");
        assert_eq!(count(&mut s), Some(2));
        let screen = s.execute("studcraft.roblox.frame", &json!({"device": "pc"})).expect("frame")["id"].clone();
        let out = s.execute("studcraft.roblox.check", &json!({"id": screen})).expect("check");
        let checked: Vec<Value> = out["devices"].as_array().into_iter().flatten().map(|d| d["id"].clone()).collect();
        assert_eq!(checked, [json!("pc"), json!("console")], "the phone is off: not checked");
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert_eq!(told["devices"], json!(["pc", "console"]));
        assert!(told["text"].as_str().is_some_and(|t| t.contains("PC, Console")), "the agent reads which devices are on");
        s.execute("studcraft.project.gameType", &json!({"gameType": " Tycoon "})).expect("game type");
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert!(told["text"].as_str().is_some_and(|t| t.contains("Tycoon game")));
        s.execute("edit.undo", &json!({})).expect("undo the game type");
        assert!(s.execute("studcraft.project.devices", &json!({"devices": []})).is_err(), "at least one device stays on");
        assert!(s.execute("studcraft.project.devices", &json!({"devices": ["tablet"]})).is_err());
        s.execute("edit.undo", &json!({})).expect("undo the frame");
        s.execute("edit.undo", &json!({})).expect("undo the devices");
        assert_eq!(count(&mut s), Some(3), "choosing devices is one undo step");
    }

    #[test]
    fn a_projects_devices_survive_saving_and_opening_the_file() {
        let path = std::env::temp_dir().join(format!("studcraft-devices-{}.studcraft", std::process::id()));
        let mut s = Session::new();
        s.execute("studcraft.project.devices", &json!({"devices": ["phone"]})).expect("set");
        s.execute("file.saveAs", &json!({"path": path})).expect("save");
        let mut again = Session::new();
        again.execute("file.open", &json!({"path": path})).expect("open");
        let on = again.execute("studcraft.project.devices", &json!({})).expect("get");
        let _ = std::fs::remove_file(&path);
        assert_eq!(on["devices"], json!([{"id": "phone", "name": "Phone"}]));
    }

    #[test]
    fn agents_list_and_place_icons_from_the_packs_this_project_uses() {
        let root = std::env::temp_dir().join(format!("studcraft-engine-icons-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="24" height="24"/></svg>"#;
        let pack = studcraft_core::icons::create(&root, "Shop").expect("pack");
        studcraft_core::icons::add(&root, &pack.id, "coin.svg", svg).expect("icon");
        studcraft_core::icons::set_root(root.clone());
        let mut s = Session::new();
        s.execute("studcraft.project.iconSource", &json!({"source": "mine"})).expect("my packs only");
        let listed = s.execute("studcraft.icons.list", &json!({"query": "coin"})).expect("list");
        assert_eq!(listed["icons"], json!([{"id": format!("{}:coin", pack.id), "pack": pack.id, "name": "coin"}]));
        let found = s.execute("studcraft.icons.search", &json!({"query": "coin"})).expect("search");
        assert_eq!(found["icons"], json!([{"id": format!("{}:coin", pack.id), "name": "coin"}]), "only the person's packs: {found}");
        assert!(found.get("askUser").is_none(), "chosen already");
        assert!(
            s.execute("studcraft.icons.place", &json!({"id": "builtin:coins-and-money/1-coin-gold"})).is_err(),
            "built-in is off for this project"
        );
        assert!(
            s.execute("studcraft.icons.get", &json!({"pack": pack.id, "name": "coin"})).expect("get")["svg"]
                .as_str()
                .is_some_and(|t| t.contains("<svg"))
        );
        // An agent kept to its own folder still reads the person's icon library (the app's own).
        let agent = std::env::temp_dir().join(format!("studcraft-engine-agent-{}", std::process::id()));
        std::fs::create_dir_all(&agent).expect("agent folder");
        let roots = std::sync::Arc::new(crate::automation::file_access::Roots::new(&[], &[agent.to_string_lossy().into_owned()]).expect("roots"));
        let confined =
            crate::automation::file_access::confined(Some(&roots), || s.execute("studcraft.icons.get", &json!({"pack": pack.id, "name": "coin"})));
        let _ = std::fs::remove_dir_all(&agent);
        assert!(confined.is_ok_and(|v| v["svg"].as_str().is_some_and(|t| t.contains("<svg"))));
        let placed = s.execute("studcraft.icons.place", &json!({"pack": pack.id, "name": "coin", "x": 10, "y": 10})).expect("place");
        assert!(placed.get("id").is_some() || placed.get("ids").is_some(), "a layer on the page: {placed}");
        s.execute("studcraft.project.iconPacks", &json!({"pack": pack.id, "on": false})).expect("off");
        assert_eq!(s.execute("studcraft.icons.list", &json!({})).expect("list")["icons"], json!([]), "a pack turned off isn't offered");
        assert!(s.execute("studcraft.icons.place", &json!({"pack": pack.id, "name": "coin"})).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_first_gui_asks_about_icons_and_the_builtin_library_is_searched_and_placed() {
        let mut s = Session::new();
        // Nobody chose: the agent is told to ask first, and the interface is asked to show the choice.
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert!(told["text"].as_str().is_some_and(|t| t.starts_with("FIRST") && t.contains(studcraft_core::icons::ASK)), "{told}");
        assert_eq!(told["iconChoice"]["chosen"], json!(false));
        assert!(s.ui_requests.iter().any(|r| r.kind == "studcraft.iconChoice"), "the app shows the dialog too");
        s.ui_requests.clear();
        let agent = std::env::temp_dir().join(format!("studcraft-engine-frame-agent-{}", std::process::id()));
        std::fs::create_dir_all(&agent).expect("agent folder");
        let roots = std::sync::Arc::new(crate::automation::file_access::Roots::new(&[], &[agent.to_string_lossy().into_owned()]).expect("roots"));
        let frame =
            crate::automation::file_access::confined(Some(&roots), || s.execute("studcraft.roblox.frame", &json!({"device": "pc"}))).expect("frame");
        let _ = std::fs::remove_dir_all(&agent);
        assert!(frame["askUser"].as_str().is_some_and(|t| t.contains("own icon pack")), "an agent's first screen asks: {frame}");
        let asked = s.execute("studcraft.project.iconSource", &json!({})).expect("source");
        assert_eq!((asked["chosen"].clone(), asked["source"].clone()), (json!(false), json!("both")));

        // The person picks the built-in icons: saved in the file, asked no more.
        s.execute("studcraft.project.iconSource", &json!({"source": "builtin"})).expect("choose");
        assert_eq!(s.doc().expect("doc").studcraft.get(studcraft_core::icons::SOURCE_KEY).map(String::as_str), Some("builtin"));
        s.ui_requests.clear();
        let told = s.execute("studcraft.agent.instructions", &json!({})).expect("instructions");
        assert!(told.get("iconChoice").is_none() && told["text"].as_str().is_some_and(|t| !t.starts_with("FIRST") && t.contains("built-in icons")));
        assert!(s.ui_requests.iter().all(|r| r.kind != "studcraft.iconChoice"));

        // A short answer: names and ids only, the rest counted.
        let found = s.execute("studcraft.icons.search", &json!({"query": "gold coin", "limit": 5})).expect("search");
        let list = found["icons"].as_array().expect("icons");
        assert!(!list.is_empty() && list.len() <= 5, "{found}");
        assert!(list.iter().all(|i| i["id"].as_str().is_some_and(|id| id.starts_with("builtin:")) && i.as_object().is_some_and(|o| o.len() == 2)));
        assert!(found["more"].as_u64().is_some_and(|n| n > 0));
        assert!(s.execute("studcraft.icons.search", &json!({})).is_err(), "a query is needed");

        // Used: only then the file is read and placed on the page.
        let id = list[0]["id"].as_str().expect("id").to_owned();
        let placed = s.execute("studcraft.icons.place", &json!({"id": id, "x": 10, "y": 10, "width": 48, "height": 48})).expect("place");
        assert!(placed.get("id").is_some() || placed.get("ids").is_some(), "a layer on the page: {placed}");
        assert!(s.execute("studcraft.icons.get", &json!({"id": id})).expect("get")["data"].as_str().is_some_and(|d| !d.is_empty()));
        assert!(s.execute("studcraft.icons.get", &json!({"id": "builtin:../../secret"})).is_err());

        // Inside the card, at the size asked for: a PNG as an image, an SVG as a frame scaled to fit.
        let card = s.execute("frame.create", &json!({"x": 0, "y": 0, "width": 200, "height": 200})).expect("card")["id"].as_u64().expect("id");
        let png = s.execute("studcraft.icons.search", &json!({"query": "gold coin", "limit": 1})).expect("png")["icons"][0]["id"].clone();
        let svg = s.execute("studcraft.icons.search", &json!({"query": "cursor pointer", "limit": 1})).expect("svg")["icons"][0]["id"].clone();
        for (icon, size) in [(png, 48.0), (svg, 32.0)] {
            let placed = s
                .execute("studcraft.icons.place", &json!({"id": icon, "parent": card, "x": 10, "y": 20, "width": size, "height": size}))
                .expect("place");
            let id = figcraft_doc::NodeId(placed["id"].as_u64().expect("id"));
            let doc = s.doc().expect("doc");
            let n = doc.node(id).expect("node");
            assert_eq!(n.parent, Some(figcraft_doc::NodeId(card)), "{icon} goes inside the card");
            assert!((n.width.max(n.height) - size).abs() < 0.5, "{icon} is {}x{}, asked {size}", n.width, n.height);
            let at = figcraft_geom::translation(n.transform);
            assert!((at.x - 10.0).abs() < 0.5 && (at.y - 20.0).abs() < 0.5, "{icon} at its place: {at:?}");
        }

        // Settings shows the library like a pack; turning it off leaves the person's packs.
        let packs = s.execute("studcraft.project.iconPacks", &json!({"pack": "builtin", "on": false})).expect("off");
        assert_eq!(packs["source"], json!("mine"));
        assert_eq!(packs["packs"][0]["id"], json!("builtin"));
        assert_eq!(packs["packs"][0]["on"], json!(false));
        assert!(s.execute("studcraft.icons.place", &json!({"id": id})).is_err());
        assert!(s.execute("studcraft.project.iconSource", &json!({"source": "emoji"})).is_err());
    }
}
