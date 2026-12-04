//! The engine's preferences (recent files, among others), kept in StudCraft's own settings folder
//! as FigCraft's app keeps its own: `{"prefs": …}` in `prefs.json`, read at start, written when they
//! changed.

use std::path::PathBuf;
use std::sync::Mutex;

use figcraft_engine::Prefs;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;
use tauri::{AppHandle, Manager};

const FILE: &str = "prefs.json";

/// The text last written, so an unchanged set isn't written again.
#[derive(Default)]
pub struct Kept(Mutex<String>);

fn dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok()
}

/// The saved preferences into the engine session, before anything is opened.
pub fn load(app: &AppHandle, bridge: &mut Bridge, kept: &Kept) {
    let Some(text) = dir(app).and_then(|d| std::fs::read_to_string(d.join(FILE)).ok()) else { return };
    let Some(mut prefs) = serde_json::from_str::<Value>(&text).ok().and_then(|v| serde_json::from_value::<Prefs>(v.get("prefs")?.clone()).ok())
    else {
        return;
    };
    prefs.recent_files.truncate(figcraft_engine::cmd::file::MAX_RECENT);
    bridge.session().prefs = prefs;
    if let Ok(mut k) = kept.0.lock() {
        *k = text;
    }
}

/// Write the preferences if they changed since the last write.
pub fn keep(app: &AppHandle, bridge: &mut Bridge, kept: &Kept) {
    let text = json!({ "prefs": &bridge.session().prefs }).to_string();
    let Ok(mut last) = kept.0.lock() else { return };
    if *last == text {
        return;
    }
    let Some(dir) = dir(app) else { return };
    let tmp = dir.join(format!("{FILE}.tmp"));
    let written = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&tmp, &text)).and_then(|()| std::fs::rename(&tmp, dir.join(FILE)));
    match written {
        Ok(()) => *last = text,
        Err(e) => eprintln!("could not keep the preferences in {}: {e}", dir.display()),
    }
}
