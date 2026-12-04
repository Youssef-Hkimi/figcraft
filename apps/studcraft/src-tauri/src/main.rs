//! StudCraft Beta's window. The interface (React + shadcn) talks to the engine only through
//! `ui/src/bridge.ts`, which calls the commands registered here.
//!
//! Step 1 canvas test, way A: FigCraft's engine runs here, in the app's Rust side, and each
//! screen refresh (`a_tick`) sends back only the parts of the picture that changed, as raw bytes.

// No console window behind the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod control;
mod fonts;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use serde_json::Value;
use studcraft_bridge::{Bridge, Layer};
use tauri::State;
use tauri::ipc::Response;

/// Way A's engine: one open document, shared by the commands below and the control channel.
#[derive(Default)]
struct EngineA(Arc<Mutex<Bridge>>);

impl EngineA {
    fn lock(&self) -> Result<MutexGuard<'_, Bridge>, String> {
        self.0.lock().map_err(|_| "the engine stopped after an error; restart the app".to_owned())
    }
}

fn main() {
    studcraft_core::init();
    studcraft_skills::init();
    fonts::scan_for_way_a();
    let engine = EngineA::default();
    let relay = Arc::new(control::Relay::default());
    let (bridge, relay_for_channel) = (engine.0.clone(), relay.clone());
    let built = tauri::Builder::default()
        .manage(engine)
        .manage(relay)
        .manage(fonts::Fonts::default())
        .setup(move |app| {
            control::start(app.handle().clone(), bridge, relay_for_channel);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ping,
            examples,
            read_file,
            a_open_path,
            a_open_bytes,
            a_tick,
            a_layers,
            a_run,
            startup,
            save_report,
            set_way,
            control_reply,
            fonts::installed_fonts,
            fonts::font_file
        ])
        .run(tauri::generate_context!());
    if let Err(e) = built {
        eprintln!("StudCraft Beta could not start: {e}");
        std::process::exit(1);
    }
}

/// The interface checks it reached the Rust side.
#[tauri::command]
fn ping() -> String {
    format!("StudCraft Beta {} (FigCraft engine)", env!("CARGO_PKG_VERSION"))
}

#[derive(Serialize)]
struct Example {
    name: String,
    path: String,
}

/// The step 1 test files that exist on this computer: FigCraft's heaviest example and the shop.
#[tauri::command]
fn examples() -> Vec<Example> {
    let app = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let files = [
        ("Ridgeline app (FigCraft example)", app.join("../../examples/ridgeline-app.figcraft")),
        ("Shop (StudCraft test file)", app.join("examples/shop.figcraft")),
    ];
    files
        .into_iter()
        .filter_map(|(name, path)| {
            let path = std::fs::canonicalize(path).ok()?;
            Some(Example { name: name.to_owned(), path: path.to_string_lossy().trim_start_matches(r"\\?\").to_owned() })
        })
        .collect()
}

/// A file's bytes, for way B (the engine inside the interface cannot read the disk itself).
#[tauri::command(async)]
fn read_file(path: String) -> Result<Response, String> {
    std::fs::read(&path).map(Response::new).map_err(|e| format!("could not read {path}: {e}"))
}

#[tauri::command(async)]
fn a_open_path(engine: State<'_, EngineA>, path: String) -> Result<Value, String> {
    engine.lock()?.open_path(&path)
}

#[tauri::command(async)]
fn a_open_bytes(engine: State<'_, EngineA>, name: String, bytes: Vec<u8>) -> Result<Value, String> {
    engine.lock()?.open_bytes(&name, &bytes)
}

/// One screen refresh: apply the input since the last one, send back the changed pixels.
#[tauri::command(async)]
fn a_tick(engine: State<'_, EngineA>, inputs: String) -> Result<Response, String> {
    Ok(Response::new(engine.lock()?.tick_packed(&inputs)))
}

#[tauri::command(async)]
fn a_layers(engine: State<'_, EngineA>, depth: usize) -> Result<Vec<Layer>, String> {
    Ok(engine.lock()?.layers(depth))
}

/// Any FigCraft engine command by id (the same ids as menus, shortcuts and MCP).
#[tauri::command(async)]
fn a_run(engine: State<'_, EngineA>, id: String, params: Value) -> Result<Value, String> {
    engine.lock()?.run(&id, &params)
}

/// Started to measure step 1 by itself: `STUDCRAFT_MEASURE` names the folder for the results.
fn measure_dir() -> Option<PathBuf> {
    std::env::var_os("STUDCRAFT_MEASURE").map(PathBuf::from)
}

/// How the app starts, for scripted test runs: `STUDCRAFT_MEASURE` (measure both ways by itself),
/// `STUDCRAFT_WAY` ("A" or "B") and `STUDCRAFT_FILE` (part of an example's name).
#[tauri::command]
fn startup() -> Value {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    serde_json::json!({
        "measure": measure_dir().is_some(),
        "way": if var("STUDCRAFT_WAY").as_deref() == Some("B") { "B" } else { "A" },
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

/// The way the interface shows, so the control channel knows where the engine is.
#[tauri::command]
fn set_way(relay: State<'_, Arc<control::Relay>>, way: String) {
    if let Ok(mut w) = relay.way.lock() {
        *w = way;
    }
}

/// The interface's answer to a control request relayed to way B's engine.
#[tauri::command]
fn control_reply(relay: State<'_, Arc<control::Relay>>, id: u64, ok: bool, result: Value) {
    relay.answer(id, if ok { Ok(result) } else { Err(result.as_str().unwrap_or("failed").to_owned()) });
}
