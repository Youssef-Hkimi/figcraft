//! StudCraft Beta's window. The interface (React + shadcn) talks to the engine only through
//! `ui/src/bridge.ts`, which calls the commands registered here.
//!
//! FigCraft's engine runs here, in the app's Rust side (step 1 chose this, `docs/step-1-report.md`),
//! and each screen refresh (`tick`) sends back only the parts of the picture that changed, as raw
//! bytes. Open and Save dialogs are the system's, shown from here, so file paths stay on this side.

// No console window behind the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod auth;
mod clipboard;
mod connect;
mod control;
mod fonts;
mod home;
mod icons;
mod library;
mod links;
mod prefs;
mod settings;
mod studio;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use studcraft_bridge::{ActionSection, Bridge, Click, ContextMenu, Design, Drop, FieldEdit, Layer, Rows};
use studcraft_core::format;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::{DialogExt, FilePath};

/// The engine: one open document, shared by the commands below and the control channel.
#[derive(Default)]
pub(crate) struct Engine(Arc<Mutex<Bridge>>);

impl Engine {
    pub(crate) fn lock(&self) -> Result<MutexGuard<'_, Bridge>, String> {
        self.0.lock().map_err(|_| "the engine stopped after an error; restart the app".to_owned())
    }
}

/// The interface answered the unsaved-changes question: the window may close.
#[derive(Default)]
struct Closing(AtomicBool);

fn main() {
    // `studcraft-app mcp`: an agent's MCP server, reaching the open window (`agents.rs`).
    if std::env::args_os().nth(1).is_some_and(|a| a == "mcp") {
        std::process::exit(agents::serve_mcp());
    }
    studcraft_core::init();
    studcraft_skills::init();
    fonts::scan_installed();
    let engine = Engine::default();
    if let Ok(mut b) = engine.lock() {
        b.set_clipboard(Box::new(clipboard::System));
    }
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(engine)
        .manage(prefs::Kept::default())
        .manage(Closing::default())
        .manage(studio::Sent::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let (engine, kept) = (handle.state::<Engine>(), handle.state::<prefs::Kept>());
            if let Ok(mut b) = engine.lock() {
                prefs::load(&handle, &mut b, &kept);
            }
            icons::init(&handle);
            let kept_settings = settings::Kept::load(&handle);
            let chosen = kept_settings.get().agents_folder.map(PathBuf::from);
            app.manage(kept_settings);
            let agents = agents::Agents::new(engine.0.clone(), handle.path().document_dir().ok(), chosen);
            agents.start();
            app.manage(agents);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Unsaved changes: the interface asks Save / Don't save / Cancel, then calls `quit`.
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                let unsaved = app.state::<Engine>().lock().map(|b| b.any_unsaved()).unwrap_or(false);
                if unsaved && !app.state::<Closing>().0.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.emit("close-requested", ());
                } else {
                    if let Ok(mut b) = app.state::<Engine>().lock() {
                        prefs::keep(app, &mut b, &app.state::<prefs::Kept>());
                    }
                    if let Some(agents) = app.try_state::<Arc<agents::Agents>>() {
                        agents.quit();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            examples,
            open_path,
            open_bytes,
            open_dialog,
            import_dialog,
            recent_files,
            save,
            save_as_dialog,
            quit,
            tick,
            layers,
            layer_rows,
            layer_click,
            layer_open,
            layer_key,
            layer_drop,
            run,
            actions,
            run_action,
            context_menu,
            context_menu_run,
            context_menu_select,
            design,
            design_act,
            export_dialog,
            field,
            startup,
            save_report,
            agents_status,
            agents_set,
            studio::roblox_report,
            studio::studio_save,
            studio::studio_send,
            studio::studio_unsend,
            studio::studio_copy_luau,
            studio::studio_plugin,
            studio::studio_install_plugin,
            library::gallery,
            library::thumbnail,
            library::reveal,
            library::styles,
            library::style_description,
            library::style_save,
            connect::agent_apps,
            connect::agent_setup,
            connect::agent_remove,
            connect::agents_test,
            connect::agent_test,
            connect::open_folder,
            connect::skill_set_enabled,
            settings::settings_get,
            settings::settings_set,
            settings::pick_folder,
            settings::storage,
            settings::clear_cache,
            icons::icon_packs,
            icons::icon_import,
            icons::icon_rename,
            icons::icon_delete,
            icons::icon_search,
            home::recent_cards,
            home::file_thumbnail,
            home::file_rename,
            home::file_duplicate,
            home::file_show,
            home::open_template,
            links::open_link,
            auth::auth_status,
            auth::auth_sign_in,
            auth::auth_cancel,
            auth::auth_set_news,
            auth::auth_sign_out,
            auth::auth_delete_account
        ])
        .run(tauri::generate_context!());
    if let Err(e) = built {
        eprintln!("StudCraft Beta could not start: {e}");
        std::process::exit(1);
    }
}

/// Run `f` on the engine, then keep the preferences if it changed them (recent files).
fn with<T>(app: &AppHandle, engine: &Engine, kept: &prefs::Kept, f: impl FnOnce(&mut Bridge) -> Result<T, String>) -> Result<T, String> {
    let mut b = engine.lock()?;
    let out = f(&mut b);
    prefs::keep(app, &mut b, kept);
    out
}

/// The interface checks it reached the Rust side.
#[tauri::command]
fn ping() -> String {
    format!("StudCraft Beta {}", env!("CARGO_PKG_VERSION"))
}

#[derive(Serialize)]
struct Example {
    name: String,
    path: String,
}

/// Example files: the ones the setup put in the `examples` folder beside the installed app, else
/// (a developer's build) FigCraft's heaviest example and the shop from the checkout. Their names
/// never say FigCraft: people see StudCraft only.
#[tauri::command]
fn examples() -> Vec<Example> {
    if let Some(shipped) = shipped_examples() {
        return shipped;
    }
    let app = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let files =
        [("Ridgeline app (example)", app.join("../../examples/ridgeline-app.figcraft")), ("Shop (example)", app.join("examples/shop.studcraft"))];
    files
        .into_iter()
        .filter_map(|(name, path)| {
            let path = std::fs::canonicalize(path).ok()?;
            Some(Example { name: name.to_owned(), path: path.to_string_lossy().trim_start_matches(r"\\?\").to_owned() })
        })
        .collect()
}

/// The StudCraft files in the `examples` folder beside the app, named after the file ("shop" is
/// "Shop (example)"); `None` without that folder or without design files in it (a developer's
/// build has Cargo's own, empty `examples` folder there).
fn shipped_examples() -> Option<Vec<Example>> {
    let dir = std::env::current_exe().ok()?.parent()?.join("examples");
    let mut found: Vec<Example> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(format::is_design_file))
        .filter_map(|p| {
            let stem = p.file_stem()?.to_string_lossy().replace(['-', '_'], " ");
            let mut letters = stem.chars();
            let name = letters.next().map(|c| c.to_uppercase().chain(letters).collect::<String>())?;
            Some(Example { name: format!("{name} (example)"), path: p.to_string_lossy().into_owned() })
        })
        .collect();
    found.sort_by(|a, b| a.name.cmp(&b.name));
    // An empty folder is Cargo's `target/<profile>/examples`, not a shipped one.
    (!found.is_empty()).then_some(found)
}

#[tauri::command(async)]
fn open_path(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, path: String) -> Result<Value, String> {
    with(&app, &engine, &kept, |b| b.open_path(&path))
}

#[tauri::command(async)]
fn open_bytes(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, name: String, bytes: Vec<u8>) -> Result<Value, String> {
    with(&app, &engine, &kept, |b| b.open_bytes(&name, &bytes))
}

/// The export folder chosen in Settings, when it still exists: dialogs that export start there.
pub(crate) fn export_folder(app: &AppHandle) -> Option<PathBuf> {
    let dir = PathBuf::from(app.try_state::<settings::Kept>()?.get().export_folder?);
    dir.is_dir().then_some(dir)
}

pub(crate) fn path_of(p: FilePath) -> Option<String> {
    p.into_path().ok().map(|p| p.to_string_lossy().into_owned())
}

/// The system's Open dialog, then `file.open` on the chosen file. `None`: nothing was chosen.
#[tauri::command(async)]
fn open_dialog(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>) -> Result<Option<Value>, String> {
    // The engine stays free while the dialog is open (an agent may be working).
    let picked = app
        .dialog()
        .file()
        .set_title("Open")
        .add_filter(format::LABEL, &[format::EXTENSION])
        .add_filter("Other design files", OTHER_DESIGN_FILES)
        // Files from before StudCraft had its own extension open from here (or Recent files).
        .add_filter("All files", &["*"])
        .blocking_pick_file()
        .and_then(path_of);
    let Some(path) = picked else { return Ok(None) };
    with(&app, &engine, &kept, |b| b.open_path(&path)).map(Some)
}

/// Import (`file.import`) a file chosen in the system's Open dialog into the active file: another
/// StudCraft file's pages, a design from another app, or a picture. `None`: nothing was chosen.
#[tauri::command(async)]
fn import_dialog(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>) -> Result<Option<Value>, String> {
    let picked = app
        .dialog()
        .file()
        .set_title("Import")
        .add_filter(format::LABEL, &[format::EXTENSION])
        .add_filter("Pictures", PICTURES)
        .add_filter("Other design files", OTHER_DESIGN_FILES)
        .add_filter("All files", &["*"])
        .blocking_pick_file()
        .and_then(path_of);
    let Some(path) = picked else { return Ok(None) };
    with(&app, &engine, &kept, |b| b.run("file.import", &json!({ "path": path }))).map(Some)
}

/// Other apps' design files the engine opens and imports (best effort, with notes).
const OTHER_DESIGN_FILES: &[&str] = &["fig", "sketch", "penpot", "xd", "json", "svg"];
/// Pictures `file.import` places as image layers.
const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "svg"];

/// What a save did: `saved` false when the Save as dialog was cancelled.
#[derive(Serialize)]
struct Saved {
    saved: bool,
    result: Value,
}

/// Save (`file.save`): where the file was saved before, or through the Save as dialog when it has
/// no place yet (the engine asks for it, as in FigCraft).
#[tauri::command(async)]
fn save(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>) -> Result<Saved, String> {
    let asks = with(&app, &engine, &kept, |b| match b.run("file.save", &json!({})) {
        Ok(result) => Ok(Some(result)),
        // No place yet: answer the engine's Save as request here, with the system dialog.
        Err(e) => {
            if b.take_ui_request("dialog.saveAs") {
                Ok(None)
            } else {
                Err(e)
            }
        }
    })?;
    match asks {
        Some(result) => Ok(Saved { saved: true, result }),
        None => save_as_dialog(app.clone(), engine, kept),
    }
}

/// Save as (`file.saveAs`) to a place chosen in the system's Save dialog.
#[tauri::command(async)]
fn save_as_dialog(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>) -> Result<Saved, String> {
    let name = engine.lock()?.save_name();
    let picked = app
        .dialog()
        .file()
        .set_title("Save as")
        .set_file_name(name)
        .add_filter(format::LABEL, &[format::EXTENSION])
        .blocking_save_file()
        .and_then(path_of);
    let Some(path) = picked else { return Ok(Saved { saved: false, result: Value::Null }) };
    let result = with(&app, &engine, &kept, |b| b.run("file.saveAs", &json!({ "path": path })))?;
    Ok(Saved { saved: true, result })
}

/// Close the window after the interface dealt with unsaved changes.
#[tauri::command]
fn quit(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, closing: State<'_, Closing>) -> Result<(), String> {
    with(&app, &engine, &kept, |_| Ok(()))?;
    closing.0.store(true, Ordering::SeqCst);
    if let Some(w) = app.get_webview_window("main") {
        w.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// One screen refresh: apply the input since the last one, send back the changed pixels.
#[tauri::command(async)]
fn tick(engine: State<'_, Engine>, inputs: String) -> Result<Response, String> {
    Ok(Response::new(engine.lock()?.tick_packed(&inputs)))
}

#[tauri::command(async)]
fn layers(engine: State<'_, Engine>, depth: usize) -> Result<Vec<Layer>, String> {
    Ok(engine.lock()?.layers(depth))
}

/// The layers panel's rows (FigCraft's rules, `studcraft_bridge::layers`).
#[tauri::command(async)]
fn layer_rows(engine: State<'_, Engine>, filter: String) -> Result<Rows, String> {
    Ok(engine.lock()?.layer_rows(&filter))
}

#[tauri::command(async)]
fn layer_click(engine: State<'_, Engine>, click: Click) -> Result<(), String> {
    engine.lock()?.layer_click(&click)
}

#[tauri::command(async)]
fn layer_open(engine: State<'_, Engine>, id: String, open: bool, deep: bool) -> Result<(), String> {
    engine.lock()?.layer_open(&id, open, deep)
}

#[tauri::command(async)]
fn layer_key(engine: State<'_, Engine>, key: String, shift: bool, filter: String) -> Result<bool, String> {
    engine.lock()?.layer_key(&key, shift, &filter)
}

#[tauri::command(async)]
fn layer_drop(engine: State<'_, Engine>, drop: Drop) -> Result<Value, String> {
    engine.lock()?.layer_drop(&drop)
}

/// Any FigCraft engine command by id (the same ids as menus, shortcuts and MCP).
#[tauri::command(async)]
fn run(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, id: String, params: Value) -> Result<Value, String> {
    with(&app, &engine, &kept, |b| b.run(&id, &params))
}

/// The recent files, named as StudCraft shows them (no `.studcraft`, and no old extension).
#[tauri::command(async)]
fn recent_files(engine: State<'_, Engine>) -> Result<Value, String> {
    engine.lock()?.recent_files()
}

/// The Actions palette's rows for a search on a tab ("all", "assets", "plugins").
#[tauri::command(async)]
fn actions(engine: State<'_, Engine>, query: String, tab: String) -> Result<Vec<ActionSection>, String> {
    Ok(engine.lock()?.actions(&query, &tab))
}

/// Run an Actions palette row (it becomes the first recent, kept with the preferences).
#[tauri::command(async)]
fn run_action(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, key: String) -> Result<(), String> {
    with(&app, &engine, &kept, |b| b.run_action(&key))
}

/// Where the right-click menu opens from: the canvas (the point, Ctrl for the nested layer), a
/// layer row (the click, and the pointer from the canvas's top-left) or the keyboard (the focused
/// row's point when the layers panel has it).
#[derive(Deserialize)]
#[serde(tag = "from", rename_all = "camelCase")]
enum MenuOpen {
    Canvas { x: f64, y: f64, deep: bool },
    Layer { click: Click, x: f64, y: f64 },
    Keyboard { row: Option<[f64; 2]> },
}

/// The right-click menu (FigCraft's), picking what's under the pointer first.
#[tauri::command(async)]
fn context_menu(engine: State<'_, Engine>, open: MenuOpen) -> Result<ContextMenu, String> {
    let mut b = engine.lock()?;
    match open {
        MenuOpen::Canvas { x, y, deep } => Ok(b.context_menu_canvas(x, y, deep)),
        MenuOpen::Layer { click, x, y } => b.context_menu_layer(&click, x, y),
        MenuOpen::Keyboard { row } => Ok(b.context_menu_keyboard(row)),
    }
}

/// Run the right-click menu's item `id`; Paste here pastes at `at` (from the canvas's top-left).
#[tauri::command(async)]
fn context_menu_run(app: AppHandle, engine: State<'_, Engine>, kept: State<'_, prefs::Kept>, id: String, at: [f64; 2]) -> Result<(), String> {
    with(&app, &engine, &kept, |b| b.context_menu_run(&id, at))
}

/// The right-click menu's Select layer: the picked layer becomes the selection.
#[tauri::command(async)]
fn context_menu_select(engine: State<'_, Engine>, id: String) -> Result<(), String> {
    engine.lock()?.context_menu_select(&id)
}

/// What the design panel shows for the selection.
#[tauri::command(async)]
fn design(engine: State<'_, Engine>) -> Result<Design, String> {
    Ok(engine.lock()?.design())
}

/// A design panel number field's edit (typed, stepped or scrubbed), with FigCraft's field maths.
/// A design panel section's action (`design_act` in the bridge): an edit its panel makes, or a
/// lookup it needs.
#[tauri::command(async)]
fn design_act(engine: State<'_, Engine>, section: String, name: String, params: Value) -> Result<Value, String> {
    engine.lock()?.design_act(&section, &name, &params)
}

/// The design panel's Export buttons (FigCraft's `export_panel.rs` `export_layers`, `save_one`,
/// `export_files`): one file through the system's Save dialog, several into a folder picked in its
/// folder dialog. What is exported, and how, is the bridge's (`design/export.rs` `plan`, `save`,
/// `write`); this only asks where. Returns what to say after; `None` when nothing was exported (no
/// file to export, or the dialog was cancelled).
#[tauri::command(async)]
fn export_dialog(app: AppHandle, engine: State<'_, Engine>, params: Value) -> Result<Option<String>, String> {
    let plan = engine.lock()?.design_act("export", "plan", &params)?;
    // The engine stays free while the dialog is open (an agent may be working).
    let mut dialog = app.dialog().file().set_title("Export");
    if let Some(dir) = export_folder(&app) {
        dialog = dialog.set_directory(dir);
    }
    let (step, args) = match plan["kind"].as_str() {
        Some("file") => {
            let ext = plan["ext"].as_str().unwrap_or("png");
            let picked = dialog
                .set_file_name(plan["name"].as_str().unwrap_or_default())
                .add_filter(plan["label"].as_str().unwrap_or(ext), &[ext])
                .blocking_save_file()
                .and_then(path_of);
            let Some(path) = picked else { return Ok(None) };
            ("save", json!({ "params": plan["params"], "path": path }))
        }
        Some("folder") => {
            let Some(dir) = dialog.blocking_pick_folder().and_then(path_of) else { return Ok(None) };
            ("write", json!({ "params": plan["params"], "dir": dir }))
        }
        _ => return Ok(None),
    };
    let said = engine.lock()?.design_act("export", step, &args)?;
    Ok(said.as_str().map(str::to_owned))
}

#[tauri::command(async)]
fn field(engine: State<'_, Engine>, edit: FieldEdit) -> Result<(), String> {
    engine.lock()?.field(&edit)
}

/// Started to measure step 1 by itself: `STUDCRAFT_MEASURE` names the folder for the results.
fn measure_dir() -> Option<PathBuf> {
    std::env::var_os("STUDCRAFT_MEASURE").map(PathBuf::from)
}

/// How the app starts, for scripted test runs: `STUDCRAFT_MEASURE` (measure by itself) and
/// `STUDCRAFT_FILE` (part of an example's name, opened at start).
#[tauri::command]
fn startup() -> Value {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    json!({
        "measure": measure_dir().is_some(),
        "file": var("STUDCRAFT_FILE"),
    })
}

/// Save a measurement result in the `STUDCRAFT_MEASURE` folder (plain file names only).
#[tauri::command(async)]
fn save_report(name: String, text: String) -> Result<(), String> {
    let dir = measure_dir().ok_or("the app was not started to measure (STUDCRAFT_MEASURE)")?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) || name.starts_with('.') {
        return Err(format!("not a plain file name: {name}"));
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(name), text).map_err(|e| e.to_string())
}

/// What the Connections page and Home show about agents.
#[tauri::command]
fn agents_status(agents: State<'_, Arc<agents::Agents>>) -> agents::Status {
    agents.status()
}

/// Turn "Let agents use StudCraft" on or off.
#[tauri::command(async)]
fn agents_set(agents: State<'_, Arc<agents::Agents>>, on: bool) -> agents::Status {
    agents.set(on)
}
