//! FigCraft's control channel (`docs/control-protocol.md`) on loopback, so FigCraft's own agent
//! server can drive this window and the user sees each change live:
//! `figcraft-cli mcp --attach <port>`. Step 1 test only: it listens when the app is started with
//! `STUDCRAFT_CONTROL=<port>` and `FIGCRAFT_CONTROL_TOKEN` (at least 32 characters), the token
//! every connection's first request must carry.
//!
//! The methods run on the canvas's own engine session through FigCraft's headless backend, so the
//! window shows each change at its next refresh.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use figcraft_mcp::Backend;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;

/// A request line is at most this long (the control protocol's limit).
const MAX_LINE: u64 = 32 << 20;

/// Run a control method on the canvas's session with FigCraft's headless backend.
fn call(bridge: &Mutex<Bridge>, method: &str, params: Value) -> Result<Value, String> {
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
pub fn start(bridge: Arc<Mutex<Bridge>>) {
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
            let (bridge, token) = (bridge.clone(), token.clone());
            std::thread::spawn(move || serve(stream, &bridge, &token));
        }
    });
}

fn serve(stream: TcpStream, bridge: &Mutex<Bridge>, token: &str) {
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
        let reply = match call(bridge, method, params) {
            Ok(v) => json!({ "id": id, "ok": true, "result": v }),
            Err(e) => json!({ "id": id, "ok": false, "error": e }),
        };
        if writeln!(out, "{reply}").is_err() {
            return;
        }
    }
}
