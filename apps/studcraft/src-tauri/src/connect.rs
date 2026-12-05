//! The Connections page: StudCraft set up in the agent apps on this computer, and checked.
//!
//! - Claude (the desktop app) and Cursor keep their MCP servers in a JSON settings file, which
//!   StudCraft edits (every other setting kept).
//! - Claude Code and Codex are set up with their own command (`claude mcp add`, `codex mcp add`);
//!   the Claude app's Code tab uses the same settings as Claude Code, and its built-in copy of the
//!   `claude` command is used when no other is installed.
//!
//! Each settings file is copied first (`<file>.studcraft-backup-<time>`). A test per app checks
//! what that app will run: Claude Code reports itself whether it reaches StudCraft
//! (`claude mcp get`); for the others, the exact command in their settings is started and asked
//! for StudCraft's skills through the open window.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{Value, json};
use tauri::State;

use crate::Engine;
use crate::agents::{Agents, TEST_AGENT};

// macOS only: where the agent apps live on a Mac (`connect/mac.rs`).
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac::{claude_code_settings, codex_settings, cursor_config, desktop_config, find_claude, find_codex};

/// The name StudCraft gets in an agent's list of MCP servers.
const NAME: &str = "studcraft";
/// How long an agent's command may take.
const WAIT: Duration = Duration::from_secs(30);

/// How an agent app keeps its MCP servers.
enum How {
    /// A JSON settings file with `mcpServers` (Claude, Cursor).
    File(fn() -> Option<PathBuf>),
    /// Its own command: the program, and where it keeps the settings that command changes.
    Cli {
        find: fn() -> Option<PathBuf>,
        settings: fn() -> Option<PathBuf>,
        add: &'static [&'static str],
        get: &'static [&'static str],
        remove: &'static [&'static str],
    },
}

/// An agent app StudCraft can set itself up in.
struct Kind {
    id: &'static str,
    name: &'static str,
    how: How,
    /// Where to get it, for the "not installed" message.
    get_it: &'static str,
    /// What to do after setting up so the app picks StudCraft up.
    after: &'static str,
}

/// What to do after setting up the Claude app.
#[cfg(not(target_os = "macos"))]
const CLAUDE_AFTER: &str = "Quit Claude completely (right-click its icon next to the clock, then Quit) and open it again.";
/// macOS only: the same, as a Mac quits an app.
#[cfg(target_os = "macos")]
const CLAUDE_AFTER: &str = "Quit Claude completely (Claude menu, then Quit Claude, or Cmd+Q) and open it again.";

const KINDS: [Kind; 4] = [
    Kind {
        id: "claude-desktop",
        name: "Claude",
        how: How::File(desktop_config),
        get_it: "Install the Claude app from claude.ai/download",
        after: CLAUDE_AFTER,
    },
    Kind {
        id: "claude",
        name: "Claude Code",
        how: How::Cli {
            find: find_claude,
            settings: claude_code_settings,
            add: &["mcp", "add", "--scope", "user", NAME],
            get: &["mcp", "get", NAME],
            remove: &["mcp", "remove", "--scope", "user", NAME],
        },
        get_it: "Install Claude Code, or the Claude app (its Code tab is Claude Code)",
        after: "Start a new Claude Code session (or a new session in the Claude app's Code tab).",
    },
    Kind {
        id: "codex",
        name: "Codex",
        how: How::Cli {
            find: find_codex,
            settings: codex_settings,
            add: &["mcp", "add", NAME],
            get: &["mcp", "get", NAME],
            remove: &["mcp", "remove", NAME],
        },
        get_it: "Install Codex from openai.com/codex",
        after: "Start a new Codex session.",
    },
    Kind {
        id: "cursor",
        name: "Cursor",
        how: How::File(cursor_config),
        get_it: "Install Cursor from cursor.com",
        after: "Restart Cursor (or reload its window).",
    },
];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentApp {
    pub id: &'static str,
    pub name: &'static str,
    /// The app is on this computer.
    pub installed: bool,
    /// StudCraft is in its list of MCP servers.
    pub set_up: bool,
    /// How to set it up by hand: a command, or what to add to which file.
    pub command: String,
    /// What to do after setting up.
    pub after: &'static str,
    /// The settings file StudCraft changes (and backs up), when known.
    pub config: Option<String>,
}

/// This program (the agent starts it with `mcp`).
fn exe() -> String {
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| "studcraft-app.exe".to_owned())
}

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Folders in `dir` whose name starts with `prefix` (case ignored), newest first.
fn dirs_starting(dir: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut found: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with(&prefix.to_lowercase()) && e.path().is_dir())
        .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH), e.path()))
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().map(|(_, p)| p).collect()
}

/// `program` on the PATH or in `more`, as a program Windows runs.
#[cfg(not(target_os = "macos"))]
fn find(program: &str, more: &[PathBuf]) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    dirs.extend(more.iter().cloned());
    dirs.iter().flat_map(|d| ["exe", "cmd", "bat"].map(|ext| d.join(format!("{program}.{ext}")))).find(|p| p.is_file())
}

/// The Claude app's own data folders (`%LOCALAPPDATA%\Claude-Data\claude_<id>`), newest first.
#[cfg(not(target_os = "macos"))]
fn claude_data() -> Vec<PathBuf> {
    env_dir("LOCALAPPDATA").map(|l| dirs_starting(&l.join("Claude-Data"), "claude_")).unwrap_or_default()
}

/// Claude's (the desktop app's) settings file. Newer versions keep it in `Claude-Data`, the
/// Microsoft Store version in its package's `LocalCache`, the classic installer in
/// `%APPDATA%\Claude`. The first that exists wins; when none exists yet, the one for the version
/// installed. `None`: the Claude app isn't on this computer.
#[cfg(not(target_os = "macos"))]
fn desktop_config() -> Option<PathBuf> {
    const FILE: &str = "claude_desktop_config.json";
    let local = env_dir("LOCALAPPDATA");
    let packages: Vec<PathBuf> = local.as_ref().map(|l| dirs_starting(&l.join("Packages"), "Claude_")).unwrap_or_default();
    let classic = env_dir("APPDATA").map(|a| a.join("Claude"));
    let mut candidates: Vec<PathBuf> = claude_data().into_iter().map(|d| d.join(FILE)).collect();
    candidates.extend(packages.iter().map(|p| p.join("LocalCache").join("Roaming").join("Claude").join(FILE)));
    candidates.extend(classic.iter().map(|c| c.join(FILE)));
    if let Some(found) = candidates.iter().find(|c| c.is_file()) {
        return Some(found.clone());
    }
    let installer = local.as_ref().is_some_and(|l| l.join("AnthropicClaude").is_dir());
    if let Some(data) = claude_data().first() {
        Some(data.join(FILE))
    } else if let Some(p) = packages.first() {
        Some(p.join("LocalCache").join("Roaming").join("Claude").join(FILE))
    } else if installer || classic.as_ref().is_some_and(|c| c.is_dir()) {
        classic.map(|c| c.join(FILE))
    } else {
        None
    }
}

/// Cursor keeps its MCP servers in `%USERPROFILE%\.cursor\mcp.json`; `None` when Cursor isn't
/// installed.
#[cfg(not(target_os = "macos"))]
fn cursor_config() -> Option<PathBuf> {
    let file = env_dir("USERPROFILE")?.join(".cursor").join("mcp.json");
    let program = env_dir("LOCALAPPDATA").map(|d| d.join("Programs").join("cursor").join("Cursor.exe"));
    (program.is_some_and(|p| p.is_file()) || file.parent().is_some_and(Path::is_dir)).then_some(file)
}

/// The `claude` command: on the PATH, where Claude Code's installer puts it, or the Claude app's
/// built-in copy (`Claude-Data\claude_<id>\claude-code\<version>\...\claude.exe`, newest).
#[cfg(not(target_os = "macos"))]
fn find_claude() -> Option<PathBuf> {
    let home = env_dir("USERPROFILE").map(|h| h.join(".local").join("bin"));
    find("claude", home.as_slice()).or_else(|| {
        claude_data().iter().flat_map(|d| dirs_starting(&d.join("claude-code"), "")).find_map(|version| {
            let direct = version.join("claude.exe");
            if direct.is_file() { Some(direct) } else { dirs_starting(&version, "").into_iter().map(|h| h.join("claude.exe")).find(|p| p.is_file()) }
        })
    })
}

/// Claude Code's user settings, which `claude mcp add --scope user` changes.
#[cfg(not(target_os = "macos"))]
fn claude_code_settings() -> Option<PathBuf> {
    Some(env_dir("USERPROFILE")?.join(".claude.json"))
}

#[cfg(not(target_os = "macos"))]
fn find_codex() -> Option<PathBuf> {
    let npm = env_dir("APPDATA").map(|a| a.join("npm"));
    find("codex", npm.as_slice())
}

#[cfg(not(target_os = "macos"))]
fn codex_settings() -> Option<PathBuf> {
    Some(env_dir("CODEX_HOME").unwrap_or(env_dir("USERPROFILE")?.join(".codex")).join("config.toml"))
}

/// Run `program` with `args`, without a console window, for at most [`WAIT`]: whether it
/// succeeded and what it said.
fn run(program: &Path, args: &[String]) -> Result<(bool, String), String> {
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(&mut cmd);
    let child = cmd.spawn().map_err(|e| format!("couldn't start {}: {e}", program.display()))?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let out = rx.recv_timeout(WAIT).map_err(|_| format!("{} took too long", program.display()))?.map_err(|e| e.to_string())?;
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Ok((out.status.success(), said.trim().chars().take(600).collect()))
}

fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW
        cmd.creation_flags(0x0800_0000);
    }
    // macOS only: the agent commands find Node and the other tools an app opened from the Finder
    // doesn't have on its PATH.
    #[cfg(target_os = "macos")]
    mac::full_path(cmd);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = cmd;
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| (*s).to_owned()).collect()
}

fn add_args(add: &[&str]) -> Vec<String> {
    strings(add).into_iter().chain(["--".to_owned(), exe(), "mcp".to_owned()]).collect()
}

/// StudCraft's entry in a `mcpServers` settings file.
fn entry() -> Value {
    json!({ "command": exe(), "args": ["mcp"] })
}

/// Copy `path` beside itself before StudCraft changes it: `<file>.studcraft-backup-<seconds>`.
/// Nothing to copy when the file doesn't exist yet.
fn backup(path: &Path) -> Result<Option<PathBuf>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = format!("{}.studcraft-backup-{secs}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    let to = path.with_file_name(name);
    std::fs::copy(path, &to).map_err(|e| {
        format!(
            "StudCraft couldn't make a backup of {} ({e}), so it changed nothing. Fix: check that the folder isn't read-only, then try again.",
            path.display()
        )
    })?;
    Ok(Some(to))
}

/// The settings file's JSON, or an empty object when it doesn't exist yet.
fn read_json(path: &Path, app: &str) -> Result<Value, String> {
    match std::fs::read_to_string(path) {
        Ok(t) if !t.trim().is_empty() => serde_json::from_str(&t).map_err(|e| {
            format!("{app}'s settings file isn't valid JSON ({e}), so StudCraft left it alone. Fix: repair or delete {} and try again, or use Manual setup.", path.display())
        }),
        _ => Ok(json!({})),
    }
}

/// StudCraft's entry in the `mcpServers` of the settings file at `path`, if any.
fn file_entry(path: &Path) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    v.get("mcpServers")?.get(NAME).cloned()
}

/// Add StudCraft to (or take it out of) the `mcpServers` in the JSON file at `path`, keeping every
/// other setting; the file is backed up first. A file that isn't valid JSON is left alone.
fn file_set(path: &Path, on: bool, app: &str) -> Result<(), String> {
    let mut v = read_json(path, app)?;
    let fix = |what: &str| format!("{app}'s settings file has {what}, so StudCraft left it alone. Fix: use Manual setup.");
    let servers = v.as_object_mut().ok_or_else(|| fix("no settings object"))?.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or_else(|| fix("an unusual mcpServers list"))?;
    if on {
        if servers.get(NAME) == Some(&entry()) {
            return Ok(());
        }
        servers.insert(NAME.to_owned(), entry());
    } else if servers.remove(NAME).is_none() {
        return Ok(());
    }
    backup(path)?;
    let not_written = |e: std::io::Error| {
        format!(
            "StudCraft couldn't write {app}'s settings file {} ({e}). Fix: close {app}, check that the file isn't read-only, and try again.",
            path.display()
        )
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(not_written)?;
    }
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(not_written)
}

/// Hand-setup text for a settings file.
fn file_manual(path: Option<&Path>, app: &str) -> String {
    let shown = serde_json::to_string_pretty(&json!({ "mcpServers": { NAME: entry() } })).unwrap_or_default();
    format!("Add this to {}:\n{shown}", path.map_or_else(|| format!("{app}'s settings file"), |p| p.display().to_string()))
}

fn state(k: &Kind) -> AgentApp {
    match &k.how {
        How::File(config) => {
            let path = config();
            AgentApp {
                id: k.id,
                name: k.name,
                installed: path.is_some(),
                set_up: path.as_deref().and_then(file_entry).is_some(),
                command: file_manual(path.as_deref(), k.name),
                after: k.after,
                config: path.map(|p| p.display().to_string()),
            }
        }
        How::Cli { find, settings, add, get, .. } => {
            let found = find();
            let set_up = found.as_ref().is_some_and(|p| run(p, &strings(get)).is_ok_and(|(ok, _)| ok));
            let program = found.as_ref().map_or_else(|| k.id.to_owned(), |p| p.display().to_string());
            let shown: Vec<String> =
                std::iter::once(program).chain(add_args(add)).map(|a| if a.contains(' ') { format!("\"{a}\"") } else { a }).collect();
            AgentApp {
                id: k.id,
                name: k.name,
                installed: found.is_some(),
                set_up,
                command: shown.join(" "),
                after: k.after,
                config: settings().map(|p| p.display().to_string()),
            }
        }
    }
}

fn kind(id: &str) -> Result<&'static Kind, String> {
    KINDS.iter().find(|k| k.id == id).ok_or_else(|| format!("no agent app `{id}`"))
}

fn not_installed(k: &Kind) -> String {
    format!("{} isn't installed on this computer. Fix: {}, then press Set up again.", k.name, k.get_it)
}

/// Claude, Claude Code, Codex and Cursor: installed, and whether StudCraft is set up in them.
#[tauri::command(async)]
pub fn agent_apps() -> Vec<AgentApp> {
    KINDS.iter().map(state).collect()
}

/// Turn a skill or rule on or off (its file's `enabled:`), then load them again.
#[tauri::command(async)]
pub fn skill_set_enabled(name: String, kind: String, enabled: bool) -> Result<(), String> {
    studcraft_skills::set_enabled(&name, studcraft_skills::library::Kind::parse(&kind), enabled)
}

/// Add StudCraft to agent app `id` (its settings file backed up first).
#[tauri::command(async)]
pub fn agent_setup(id: String) -> Result<AgentApp, String> {
    set(kind(&id)?, true)
}

/// Take StudCraft out of agent app `id` (its settings file backed up first).
#[tauri::command(async)]
pub fn agent_remove(id: String) -> Result<AgentApp, String> {
    set(kind(&id)?, false)
}

fn set(k: &Kind, on: bool) -> Result<AgentApp, String> {
    match &k.how {
        How::File(config) => file_set(&config().ok_or_else(|| not_installed(k))?, on, k.name)?,
        How::Cli { find, settings, add, remove, .. } => {
            let program = find().ok_or_else(|| not_installed(k))?;
            if let Some(file) = settings() {
                backup(&file)?;
            }
            // Adding again replaces an old entry (a moved StudCraft): take it out first.
            if on {
                let _ = run(&program, &strings(remove));
            }
            let (ok, said) = run(&program, &if on { add_args(add) } else { strings(remove) })?;
            if !ok {
                return Err(format!("{} didn't accept the change. It said: {said}. Fix: use Manual setup and run the command yourself.", k.name));
            }
        }
    }
    Ok(state(k))
}

/// Test agent app `id` for real: Claude Code checks for itself that it reaches StudCraft; for
/// the others, the exact command in their settings is started and asked for StudCraft's skills.
#[tauri::command(async)]
pub fn agent_test(id: String) -> Result<String, String> {
    let k = kind(&id)?;
    match &k.how {
        How::File(config) => {
            let path = config().ok_or_else(|| not_installed(k))?;
            let e = file_entry(&path).ok_or_else(|| format!("StudCraft isn't in {}'s settings yet. Fix: press Set up.", k.name))?;
            let command = e["command"].as_str().unwrap_or_default().to_owned();
            let args: Vec<String> = e["args"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(str::to_owned)).collect();
            if !Path::new(&command).is_file() {
                return Err(format!("{}'s settings point to a StudCraft that isn't there anymore ({command}). Fix: press Set up again.", k.name));
            }
            let items = handshake(&command, &args)?;
            Ok(format!("Works: {}'s settings start StudCraft, and it read {items} skills and rules from this window. {}", k.name, k.after))
        }
        How::Cli { find, get, .. } => {
            let program = find().ok_or_else(|| not_installed(k))?;
            let (ok, said) = run(&program, &strings(get))?;
            if !ok {
                return Err(format!("StudCraft isn't set up in {} yet. Fix: press Set up.", k.name));
            }
            let lower = said.to_lowercase();
            if lower.contains("failed") || lower.contains("✗") {
                return Err(format!(
                    "{} can't reach StudCraft. It said: {said}. Fix: keep StudCraft open, turn on \"Agents can use StudCraft\", and press Set up again.",
                    k.name
                ));
            }
            if lower.contains("connected") {
                return Ok(format!("Works: {} reached StudCraft. {}", k.name, k.after));
            }
            // An agent that doesn't check its servers itself: run what it was given.
            let items = handshake(&exe(), &["mcp".to_owned()])?;
            Ok(format!("Works: StudCraft is in {}'s settings and read {items} skills and rules from this window. {}", k.name, k.after))
        }
    }
}

/// Start `command args` as an agent would (StudCraft's `mcp` mode), sign in to the open window and
/// read the skills list through it: how many skills and rules it read.
fn handshake(command: &str, args: &[String]) -> Result<usize, String> {
    let mut cmd = Command::new(command);
    cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    no_window(&mut cmd);
    let mut child = cmd.spawn().map_err(|e| format!("StudCraft's agent link didn't start ({e}). Fix: press Set up again."))?;
    let lines = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": TEST_AGENT}}}),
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
        return Err("StudCraft's agent link didn't start. Fix: press Set up again.".to_owned());
    }
    let answer = answer.ok_or("StudCraft's agent link didn't answer. Fix: keep this window open and turn on \"Agents can use StudCraft\".")?;
    if let Some(e) = answer.get("error") {
        return Err(format!(
            "The test failed: {}. Fix: turn on \"Agents can use StudCraft\" and try again.",
            e["message"].as_str().unwrap_or("no reason given")
        ));
    }
    let text = answer["result"]["contents"][0]["text"].as_str().unwrap_or_default();
    Ok(serde_json::from_str::<Value>(text).ok().and_then(|v| v["items"].as_array().map(Vec::len)).unwrap_or(0))
}

/// Test the link as an agent would: start this program's `mcp` mode, sign in to the open window
/// and read the skills list through it. Not counted as an agent's activity.
#[tauri::command(async)]
pub fn agents_test() -> Result<String, String> {
    let items = handshake(&exe(), &["mcp".to_owned()])?;
    Ok(format!("Works: an agent can reach this window (it read {items} skills and rules)"))
}

/// Open the agent folder (`agents`) or the skills and rules folder (`skills`) in Explorer.
#[tauri::command(async)]
pub fn open_folder(engine: State<'_, Engine>, agents: State<'_, Arc<Agents>>, which: String) -> Result<(), String> {
    let path = match which.as_str() {
        "agents" => agents.status().folder.ok_or("no agent folder on this computer")?,
        "skills" => {
            let list = engine.lock()?.run("studcraft.skills.list", &json!({ "include_disabled": true }))?;
            list["root"].as_str().ok_or("no skills folder was found")?.to_owned()
        }
        other => return Err(format!("no folder `{other}`")),
    };
    std::fs::create_dir_all(&path).map_err(|e| format!("can't make {path}: {e}"))?;
    #[cfg(not(target_os = "macos"))]
    let shown = Command::new("explorer").arg(&path).spawn();
    // macOS only: the Finder opens the folder.
    #[cfg(target_os = "macos")]
    let shown = Command::new("open").arg(&path).spawn();
    shown.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    fn backups(dir: &Path) -> usize {
        std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".studcraft-backup-")).count()
    }

    #[test]
    fn a_settings_file_keeps_other_settings_is_backed_up_and_broken_files_are_left_alone() {
        let dir = std::env::temp_dir().join(format!("studcraft-agent-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("Claude").join("claude_desktop_config.json");
        super::file_set(&path, true, "Claude").unwrap();
        assert!(super::file_entry(&path).is_some(), "a missing file is made");
        assert_eq!(backups(path.parent().unwrap()), 0, "nothing to back up the first time");
        std::fs::write(&path, r#"{"mcpServers": {"other": {"command": "x"}}, "preferences": {"keep": 1}}"#).unwrap();
        super::file_set(&path, true, "Claude").unwrap();
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert!(v["mcpServers"]["other"].is_object() && v["preferences"]["keep"] == 1 && v["mcpServers"]["studcraft"]["args"][0] == "mcp");
        assert_eq!(backups(path.parent().unwrap()), 1, "the file was copied before the change");
        super::file_set(&path, true, "Claude").unwrap();
        assert_eq!(backups(path.parent().unwrap()), 1, "no change, no new copy");
        super::file_set(&path, false, "Claude").unwrap();
        assert!(super::file_entry(&path).is_none());
        std::fs::write(&path, "{ broken").unwrap();
        let err = super::file_set(&path, true, "Claude").unwrap_err();
        assert!(err.contains("Fix:"), "the message says what to do: {err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken", "left alone");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
