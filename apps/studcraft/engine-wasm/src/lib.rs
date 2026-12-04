//! Step 1 canvas test, way B: FigCraft's engine compiled to WebAssembly and run inside the
//! interface, so nothing crosses to the app's Rust side per frame. It wraps the same
//! `studcraft_bridge::Bridge` as way A; `ui/src/bridge.ts` loads it from `ui/public/engine/`.
//!
//! Agents reach it through the app's control channel, which relays their requests here
//! (`src-tauri/src/control.rs`, `control`).
//!
//! Results that can fail come back as JSON text, `{"ok": value}` or `{"error": "why"}`.

use figcraft_text::fontdb::LocalFont;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub struct WasmBridge {
    inner: Bridge,
}

impl Default for WasmBridge {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl WasmBridge {
    /// A fresh engine with StudCraft's commands and skills registered, as way A has.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        studcraft_core::init();
        studcraft_skills::init();
        Self { inner: Bridge::new() }
    }

    /// Open a file from its bytes; `name` (with its extension) tells the format.
    pub fn open_bytes(&mut self, name: &str, bytes: &[u8]) -> String {
        reply(self.inner.open_bytes(name, bytes))
    }

    /// One screen refresh: the input as JSON, the packed reply (see `studcraft_bridge::tick`).
    pub fn tick(&mut self, inputs: &str) -> Vec<u8> {
        self.inner.tick_packed(inputs)
    }

    pub fn layers(&self, depth: usize) -> String {
        json!({ "ok": self.inner.layers(depth) }).to_string()
    }

    /// A control-channel method (FigCraft's `docs/control-protocol.md`) on this engine: how an
    /// agent's request, relayed by the app, reaches way B (`Bridge::control`).
    pub fn control(&mut self, method: &str, params: &str) -> String {
        match serde_json::from_str::<Value>(params) {
            Ok(p) => reply(self.inner.control(method, &p)),
            Err(e) => json!({ "error": format!("bad parameters: {e}") }).to_string(),
        }
    }

    /// The fonts installed on this computer, by name only (`[{id, family, style, postscript}]`, from
    /// the app's Rust side, which can read them): text that uses one asks for its bytes
    /// (`wanted_fonts`, then `load_font`), as FigCraft's browser build does. The families added.
    pub fn add_installed_fonts(&mut self, list: &str) -> String {
        let Ok(Value::Array(list)) = serde_json::from_str::<Value>(list) else {
            return json!({ "error": "expected a list of fonts" }).to_string();
        };
        let text = |f: &Value, k: &str| f.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let fonts = list
            .iter()
            .filter_map(|f| {
                let id = usize::try_from(f.get("id")?.as_u64()?).ok()?;
                Some(LocalFont { id, family: text(f, "family"), style: text(f, "style"), postscript: text(f, "postscript") })
            })
            .collect();
        json!({ "ok": figcraft_text::add_local_fonts(fonts) }).to_string()
    }

    /// The installed fonts text asked for since the last call, by `id`.
    pub fn wanted_fonts(&mut self) -> Vec<u32> {
        figcraft_text::take_wanted_local_fonts().into_iter().filter_map(|id| u32::try_from(id).ok()).collect()
    }

    /// Font `id`'s file (empty: it couldn't be read). Whether it became a face; the next tick
    /// draws the text in it.
    pub fn load_font(&mut self, id: u32, bytes: Vec<u8>) -> bool {
        figcraft_text::load_local_font(id as usize, bytes).is_some()
    }

    /// Any FigCraft engine command by id, its parameters as JSON.
    pub fn run(&mut self, id: &str, params: &str) -> String {
        match serde_json::from_str::<Value>(params) {
            Ok(p) => reply(self.inner.run(id, &p)),
            Err(e) => json!({ "error": format!("bad parameters: {e}") }).to_string(),
        }
    }
}

fn reply(r: Result<Value, String>) -> String {
    match r {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    }
    .to_string()
}
