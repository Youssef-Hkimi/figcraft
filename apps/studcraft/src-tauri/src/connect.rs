//! The Connections page: StudCraft added to Claude Code or Codex with the agent's own command
//! (`claude mcp add`, `codex mcp add`), checked with `mcp get` and taken out with `mcp remove`;
//! a test of the whole link (this program's `mcp` mode reaching the open window); and the agent
//! and skills folders opened in Explorer.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};
use tauri::State;

use crate::Engine;
use crate::agents::Agents;

/// The name StudCraft gets in an agent's list of MCP servers.
const NAME: &str = "studcraft";
/// How long an agent's command may take.
const WAIT: Duration = Duration::from_secs(30);

/// An agent app StudCraft can add itself to.
struct Kind {
    id: &'static str,
    name: &'static str,
    program: &'static str,
    add: &'static [&'static str],
    get: &'static [&'static str],
    remove: &'static [&'static str],
}

/// `add` is followed by `-- <this program> mcp`.
const KINDS: [Kind; 2] = [
    Kind {
        id: "claude",
        name: "Claude Code",
        program: "claude",
        add: &["mcp", "add", "--scope", "user", NAME],
        get: &["mcp", "get", NAME],
        remove: &["mcp", "remove", "--scope", "user", NAME],
    },
    Kind { id: "codex", name: "Codex", program: "codex", add: &["mcp", "add", NAME], get: &["mcp", "get", NAME], remove: &["mcp", "remove", NAME] },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentApp {
    pub id: &'static str,
    pub name: &'static str,
    /// Its command is on this computer.
    pub installed: bool,
    /// StudCraft is in its list of MCP servers.
    pub set_up: bool,
    /// The command that adds StudCraft, to run by hand.
    pub command: String,
}

/// This program (the agent starts it with `mcp`).
fn exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| "studcraft-app.exe".to_owned())
}

/// `program` on the PATH (or where Claude Code's installer puts it), as a program Windows runs.
fn find(program: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(home) = std::env::var_os("USERPROFILE") {
        dirs.push(Path::new(&home).join(".local").join("bin"));
    }
    dirs.iter().flat_map(|d| ["exe", "cmd", "bat"].map(|ext| d.join(format!("{program}.{ext}")))).find(|p| p.is_file())
}

/// Run `program` with `args`, without a console window, for at most [`WAIT`]: whether it
/// succeeded and what it said.
fn run(program: &Path, args: &[String]) -> Result<(bool, String), String> {
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW
        cmd.creation_flags(0x0800_0000);
    }
    let child = cmd.spawn().map_err(|e| format!("can't start {}: {e}", program.display()))?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let out = rx.recv_timeout(WAIT).map_err(|_| format!("{} took too long", program.display()))?.map_err(|e| e.to_string())?;
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Ok((out.status.success(), said.trim().chars().take(600).collect()))
}

fn add_args(k: &Kind) -> Vec<String> {
    k.add.iter().map(|s| (*s).to_owned()).chain(["--".to_owned(), exe(), "mcp".to_owned()]).collect()
}

fn state(k: &Kind) -> AgentApp {
    let found = find(k.program);
    let set_up = found.as_ref().is_some_and(|p| run(p, &k.get.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()).is_ok_and(|(ok, _)| ok));
    let shown: Vec<String> = add_args(k).into_iter().map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a }).collect();
    AgentApp { id: k.id, name: k.name, installed: found.is_some(), set_up, command: format!("{} {}", k.program, shown.join(" ")) }
}

fn kind(id: &str) -> Result<&'static Kind, String> {
    KINDS.iter().find(|k| k.id == id).ok_or_else(|| format!("no agent app `{id}`"))
}

/// Cursor keeps its MCP servers in `%USERPROFILE%\.cursor\mcp.json` (it has no command to add one).
fn cursor_config() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").filter(|h| !h.is_empty()).map(|h| Path::new(&h).join(".cursor").join("mcp.json"))
}

fn cursor_installed() -> bool {
    let program = std::env::var_os("LOCALAPPDATA").map(|d| Path::new(&d).join("Programs").join("cursor").join("Cursor.exe"));
    program.is_some_and(|p| p.is_file()) || cursor_config().and_then(|c| c.parent().map(Path::is_dir)).unwrap_or(false)
}

/// StudCraft's entry in a Cursor-style `mcp.json`.
fn entry() -> Value {
    json!({ "command": exe(), "args": ["mcp"] })
}

fn cursor_has(path: &Path) -> bool {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).is_some_and(|v| v["mcpServers"].get(NAME).is_some())
}

/// Add StudCraft to (or take it out of) the `mcp.json` at `path`, keeping every other server.
/// A file that isn't valid JSON is left alone.
fn cursor_set(path: &Path, on: bool) -> Result<(), String> {
    let mut v: Value = match std::fs::read_to_string(path) {
        Ok(t) if !t.trim().is_empty() => {
            serde_json::from_str(&t).map_err(|e| format!("Cursor's mcp.json isn't valid JSON, so it was left alone: {e}"))?
        }
        _ => json!({}),
    };
    let servers =
        v.as_object_mut().ok_or("Cursor's mcp.json isn't a JSON object, so it was left alone")?.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or("Cursor's mcpServers isn't a JSON object, so it was left alone")?;
    if on {
        servers.insert(NAME.to_owned(), entry());
    } else {
        servers.remove(NAME);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("can't write {}: {e}", path.display()))
}

fn cursor_state() -> AgentApp {
    let path = cursor_config();
    let shown = serde_json::to_string_pretty(&json!({ "mcpServers": { NAME: entry() } })).unwrap_or_default();
    AgentApp {
        id: "cursor",
        name: "Cursor",
        installed: cursor_installed(),
        set_up: path.as_deref().is_some_and(cursor_has),
        command: format!(
            "Add this to {}:
{shown}",
            path.map_or_else(|| "Cursor's mcp.json".to_owned(), |p| p.display().to_string())
        ),
    }
}

/// Claude Code, Codex and Cursor: installed, and whether StudCraft is set up in them.
#[tauri::command(async)]
pub fn agent_apps() -> Vec<AgentApp> {
    KINDS.iter().map(state).chain(std::iter::once(cursor_state())).collect()
}

/// Turn a skill or rule on or off (its file's `enabled:`), then load them again.
#[tauri::command(async)]
pub fn skill_set_enabled(name: String, kind: String, enabled: bool) -> Result<(), String> {
    studcraft_skills::set_enabled(&name, studcraft_skills::library::Kind::parse(&kind), enabled)
}

/// Add StudCraft to agent app `id` with its own command.
#[tauri::command(async)]
pub fn agent_setup(id: String) -> Result<AgentApp, String> {
    if id == "cursor" {
        cursor_set(&cursor_config().ok_or("this computer has no user folder for Cursor's settings")?, true)?;
        return Ok(cursor_state());
    }
    let k = kind(&id)?;
    let program = find(k.program).ok_or_else(|| format!("{}'s `{}` command isn't installed on this computer", k.name, k.program))?;
    let (ok, said) = run(&program, &add_args(k))?;
    if !ok {
        return Err(format!("{} said: {said}", k.name));
    }
    Ok(state(k))
}

/// Take StudCraft out of agent app `id`.
#[tauri::command(async)]
pub fn agent_remove(id: String) -> Result<AgentApp, String> {
    if id == "cursor" {
        cursor_set(&cursor_config().ok_or("this computer has no user folder for Cursor's settings")?, false)?;
        return Ok(cursor_state());
    }
    let k = kind(&id)?;
    let program = find(k.program).ok_or_else(|| format!("{}'s `{}` command isn't installed on this computer", k.name, k.program))?;
    let (ok, said) = run(&program, &k.remove.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())?;
    if !ok {
        return Err(format!("{} said: {said}", k.name));
    }
    Ok(state(k))
}

/// Test the whole link as an agent would: start this program's `mcp` mode, sign in to the open
/// window and read the skills list through it. Returns what it found.
#[tauri::command(async)]
pub fn agents_test() -> Result<String, String> {
    let mut cmd = Command::new(exe());
    cmd.arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| format!("can't start StudCraft's MCP server: {e}"))?;
    let lines = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "StudCraft connection test"}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "resources/read", "params": {"uri": "studcraft://skills"}}),
    ];
    let sent = child.stdin.take().map(|mut input| lines.iter().all(|l| writeln!(input, "{l}").is_ok()));
    let (tx, rx) = mpsc::channel::<Value>();
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(v) = serde_json::from_str::<Value>(&line)
                    && tx.send(v).is_err()
                {
                    return;
                }
            }
        });
    }
    let until = Instant::now() + Duration::from_secs(15);
    let mut answer = None;
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(v) if v["id"] == 2 => {
                answer = Some(v);
                break;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    if sent != Some(true) {
        return Err("StudCraft's MCP server didn't start".to_owned());
    }
    let answer = answer.ok_or("StudCraft's MCP server didn't answer")?;
    if let Some(e) = answer.get("error") {
        return Err(e["message"].as_str().unwrap_or("the test failed").to_owned());
    }
    let text = answer["result"]["contents"][0]["text"].as_str().unwrap_or_default();
    let items = serde_json::from_str::<Value>(text).ok().and_then(|v| v["items"].as_array().map(Vec::len)).unwrap_or(0);
    Ok(format!("Works: an agent reached this window and read {items} skills and rules"))
}

/// Open the agent folder (`agents`), the skills and rules folder (`skills`) or the folder with
/// the open-source licence files (`licenses`) in Explorer.
#[tauri::command(async)]
pub fn open_folder(engine: State<'_, Engine>, agents: State<'_, Arc<Agents>>, which: String) -> Result<(), String> {
    let path = match which.as_str() {
        "agents" => agents.status().folder.ok_or("no agent folder on this computer")?,
        "licenses" => licenses_folder().ok_or("the license files were not found")?,
        "skills" => {
            let list = engine.lock()?.run("studcraft.skills.list", &json!({ "include_disabled": true }))?;
            list["root"].as_str().ok_or("no skills folder was found")?.to_owned()
        }
        other => return Err(format!("no folder `{other}`")),
    };
    std::fs::create_dir_all(&path).map_err(|e| format!("can't make {path}: {e}"))?;
    Command::new("explorer").arg(&path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// The folder with the licence files (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`): `licenses`
/// beside the installed app, else (a developer's build) the checkout's root, where they are.
fn licenses_folder() -> Option<String> {
    let installed = std::env::current_exe().ok()?.parent()?.join("licenses");
    let dir = if installed.is_dir() { installed } else { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..") };
    let dir = std::fs::canonicalize(dir).ok().filter(|d| d.join("LICENSE-MIT").is_file())?;
    Some(dir.to_string_lossy().trim_start_matches(r"\\?\").to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn cursor_settings_keep_other_servers_and_refuse_broken_files() {
        let dir = std::env::temp_dir().join(format!("studcraft-cursor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(".cursor").join("mcp.json");
        super::cursor_set(&path, true).unwrap();
        assert!(super::cursor_has(&path), "a missing file is made");
        std::fs::write(&path, r#"{"mcpServers": {"other": {"command": "x"}}, "keep": 1}"#).unwrap();
        super::cursor_set(&path, true).unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(v["mcpServers"]["other"].is_object() && v["keep"] == 1 && v["mcpServers"]["studcraft"]["args"][0] == "mcp");
        super::cursor_set(&path, false).unwrap();
        assert!(!super::cursor_has(&path));
        std::fs::write(&path, "{ broken").unwrap();
        assert!(super::cursor_set(&path, true).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken", "left alone");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_licence_files_are_found() {
        let dir = super::licenses_folder().unwrap_or_default();
        for f in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
            assert!(std::path::Path::new(&dir).join(f).is_file(), "{f} in {dir:?}");
        }
    }
}
