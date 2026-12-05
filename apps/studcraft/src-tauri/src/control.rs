//! The control channel (FigCraft's protocol, `docs/control-protocol.md`) on loopback: agents and
//! scripts drive the open window through it and the person sees each change live. Where it listens
//! and with which token is `agents.rs`'s; this serves one listener.
//!
//! The methods run on the canvas's own engine session through FigCraft's headless backend, so the
//! window shows each change at its next refresh. View mode doesn't hold an agent back, and an
//! agent's file access stays inside the agent folder.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use figcraft_engine::file_access::{Roots, confined};
use figcraft_mcp::Backend;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;

use crate::agents::Agents;

/// A request line is at most this long (the control protocol's limit).
const MAX_LINE: u64 = 32 << 20;

/// One listener's terms: the token every connection's first request must carry, the folders its
/// requests are confined to (`None`: not confined, for scripted runs) and its off switch.
pub struct Channel {
    pub token: String,
    pub roots: Option<Arc<Roots>>,
    pub stop: Arc<AtomicBool>,
}

/// Run a control method on the canvas's session with FigCraft's headless backend.
fn call(bridge: &Mutex<Bridge>, method: &str, params: Value, roots: Option<&Arc<Roots>>) -> Result<Value, String> {
    let mut b = bridge.lock().map_err(|_| "the engine stopped after an error")?;
    confined(roots, || {
        b.for_agent(|b| {
            if method.starts_with("studcraft.") {
                return b.control(method, &params);
            }
            let session = std::mem::replace(b.session(), figcraft_engine::Session::new());
            let mut headless = figcraft_mcp::Headless::with_session(session);
            // `agent.folders` is a window's own answer (the folders this connection may use), not
            // an engine command: FigCraft's app answers it the same way.
            let out = if method == "agent.folders" { headless.agent_folders() } else { headless.call(method, params) };
            *b.session() = headless.session;
            out
        })
    })
}

/// Serve `listener` on a thread of its own until the channel's switch stops it.
pub fn listen(listener: TcpListener, agents: Arc<Agents>, channel: Arc<Channel>) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            if channel.stop.load(Ordering::SeqCst) {
                return;
            }
            let Ok(stream) = stream else { continue };
            let (agents, channel) = (agents.clone(), channel.clone());
            std::thread::spawn(move || serve(stream, &agents, &channel));
        }
    });
}

fn serve(stream: TcpStream, agents: &Agents, channel: &Channel) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    let mut signed_in = None;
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
        if channel.stop.load(Ordering::SeqCst) {
            let _ = writeln!(out, "{}", json!({ "id": id, "ok": false, "error": "agents were turned off in StudCraft" }));
            return;
        }
        let sent = req.get("token").and_then(Value::as_str);
        if sent.is_some_and(|t| !craft_control::auth::tokens_match(t, &channel.token)) || (signed_in.is_none() && sent.is_none()) {
            let _ = writeln!(out, "{}", json!({ "id": id, "ok": false, "error": "wrong or missing token" }));
            return;
        }
        // Counted as connected from its first signed-in request until it closes.
        signed_in.get_or_insert_with(|| agents.connected());
        let method = req.get("method").and_then(Value::as_str).unwrap_or_default();
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
        agents.heard(method, &params);
        let reply = match call(agents.bridge(), method, params, channel.roots.as_ref()) {
            Ok(v) => json!({ "id": id, "ok": true, "result": v }),
            Err(e) => json!({ "id": id, "ok": false, "error": e }),
        };
        if writeln!(out, "{reply}").is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents_are_told_the_folders_they_may_use() {
        let dir = std::env::temp_dir().join(format!("studcraft-control-agent-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("agent folder");
        let roots = Arc::new(Roots::new(&[], &[dir.to_string_lossy().into_owned()]).expect("roots"));
        let bridge = Mutex::new(Bridge::new());
        let answer = call(&bridge, "agent.folders", json!({}), Some(&roots));
        let _ = std::fs::remove_dir_all(&dir);
        let answer = answer.expect("an answer, not `unknown method`");
        assert_eq!(answer["confined"], json!(true), "{answer}");
        assert!(answer["write_folder"].as_str().is_some_and(|f| f.contains("studcraft-control-agent")), "{answer}");
    }
}
