//! FigCraft's control channel (`docs/control-protocol.md`) on loopback, so FigCraft's own agent
//! server can drive this window and the user sees each change live:
//! `figcraft-cli mcp --attach <port>`. Step 1 test only: it listens when the app is started with
//! `STUDCRAFT_CONTROL=<port>` and `FIGCRAFT_CONTROL_TOKEN` (at least 32 characters), the token
//! every connection's first request must carry.
//!
//! Way A answers in-process: the methods run on the canvas's own engine session through FigCraft's
//! headless backend. Way B's engine lives in the interface, so each request is relayed there
//! (`Relay`) and the interface's answer comes back through `control_reply`.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use figcraft_mcp::Backend;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;
use tauri::{AppHandle, Emitter};

/// A request line is at most this long (the control protocol's limit).
const MAX_LINE: u64 = 32 << 20;

/// Requests waiting for the interface's answer (way B).
#[derive(Default)]
pub struct Relay {
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, Sender<Result<Value, String>>>>,
    /// The way the interface shows; "B" relays.
    pub way: Mutex<String>,
}

impl Relay {
    /// The interface's answer to relayed request `id`.
    pub fn answer(&self, id: u64, result: Result<Value, String>) {
        if let Some(tx) = self.waiting.lock().ok().and_then(|mut w| w.remove(&id)) {
            let _ = tx.send(result);
        }
    }

    fn ask(&self, app: &AppHandle, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = channel();
        self.waiting.lock().map_err(|_| "relay stopped")?.insert(id, tx);
        app.emit("control", json!({ "id": id, "method": method, "params": params })).map_err(|e| e.to_string())?;
        let out = rx.recv_timeout(Duration::from_secs(60)).map_err(|_| "the interface did not answer within 60 s".to_owned());
        if let Ok(mut w) = self.waiting.lock() {
            w.remove(&id);
        }
        out?
    }
}

/// Run a control method on way A's session with FigCraft's headless backend.
fn call_a(bridge: &Mutex<Bridge>, method: &str, params: Value) -> Result<Value, String> {
    let mut b = bridge.lock().map_err(|_| "the engine stopped after an error")?;
    if method.starts_with("studcraft.") {
        return b.control(method, &params);
    }
    let session = std::mem::replace(b.session(), figcraft_engine::Session::new());
    let mut headless = figcraft_mcp::Headless::with_session(session);
    let out = headless.call(method, params);
    *b.session() = headless.session;
    out
}

/// Listen when the app was started to (see the module notes).
pub fn start(app: AppHandle, bridge: Arc<Mutex<Bridge>>, relay: Arc<Relay>) {
    let Some(port) = std::env::var("STUDCRAFT_CONTROL").ok().and_then(|p| p.parse::<u16>().ok()) else { return };
    let Some(token) = std::env::var("FIGCRAFT_CONTROL_TOKEN").ok().filter(|t| t.len() >= 32) else {
        eprintln!("STUDCRAFT_CONTROL needs FIGCRAFT_CONTROL_TOKEN (at least 32 characters); not listening");
        return;
    };
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("control channel: cannot listen on 127.0.0.1:{port}: {e}");
            return;
        }
    };
    eprintln!("control channel on 127.0.0.1:{port}");
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (app, bridge, relay, token) = (app.clone(), bridge.clone(), relay.clone(), token.clone());
            std::thread::spawn(move || serve(stream, &app, &bridge, &relay, &token));
        }
    });
}

fn serve(stream: TcpStream, app: &AppHandle, bridge: &Mutex<Bridge>, relay: &Relay, token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut signed_in = false;
    loop {
        let mut line = String::new();
        match (&mut reader).take(MAX_LINE).read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let req: Value = match serde_json::from_str(line.trim()) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(out, "{}", json!({ "id": null, "ok": false, "error": format!("bad JSON: {e}") }));
                return;
            }
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let sent = req.get("token").and_then(Value::as_str);
        if sent.is_some_and(|t| t != token) || (!signed_in && sent.is_none()) {
            let _ = writeln!(out, "{}", json!({ "id": id, "ok": false, "error": "wrong or missing token" }));
            return;
        }
        signed_in = true;
        let method = req.get("method").and_then(Value::as_str).unwrap_or_default();
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
        let way_b = relay.way.lock().map(|w| w.as_str() == "B").unwrap_or(false);
        let result = if way_b { relay.ask(app, method, params) } else { call_a(bridge, method, params) };
        let reply = match result {
            Ok(v) => json!({ "id": id, "ok": true, "result": v }),
            Err(e) => json!({ "id": id, "ok": false, "error": e }),
        };
        if writeln!(out, "{reply}").is_err() {
            return;
        }
    }
}
