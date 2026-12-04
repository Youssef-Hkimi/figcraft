//! Connections: how agents and Roblox Studio reach StudCraft.
//!
//! StudCraft's own switch, "Let AI agents use StudCraft", replaces the ArtCraft Launcher's: while
//! it is on, the open window serves FigCraft's agents channel (loopback only, token handshake) and
//! `figcraft-cli mcp` sends each call there. The switch is one value in a small file both programs
//! read, `%APPDATA%\StudCraft\connections.json` (or `$STUDCRAFT_STATE_DIR`). It starts off.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Environment variable naming the folder that holds `connections.json` (tests, portable use).
pub const STATE_ENV: &str = "STUDCRAFT_STATE_DIR";
const STATE_FILE: &str = "connections.json";
/// The Studio plugin in the repository / install folder, and its name in Studio's Plugins folder.
const PLUGIN_SOURCE: &str = "studio-plugin/StudCraftImport.server.luau";
const PLUGIN_INSTALLED: &str = "StudCraftImport.lua";

pub const GET_PARAMS: &str = "{}  how agents and Roblox Studio connect → {agents: {allowed, stateFile}, cli: {path, found}, claudeCommand, codexConfig, mcpConfig, studio: {plugin, pluginsFolder, installed, transport}, skills: {root, count}}";
pub const AGENTS_PARAMS: &str = "{on: bool}  let AI agents use the open StudCraft window through `figcraft-cli mcp` (StudCraft's own switch, saved for next time; loopback only) → {allowed, stateFile}";
pub const INSTALL_PLUGIN_PARAMS: &str = "{}  copy StudCraft's Studio plugin into Roblox Studio's Plugins folder (restart Studio after) → {installed}";

/// The folder `connections.json` lives in: `$STUDCRAFT_STATE_DIR`, else `%APPDATA%\StudCraft`.
pub fn state_dir() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os(STATE_ENV) {
        return Some(PathBuf::from(p));
    }
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("StudCraft"))
}

/// The switch's file, if there is a folder for it.
pub fn state_file() -> Option<PathBuf> {
    state_dir().map(|d| d.join(STATE_FILE))
}

fn read_state(file: &Path) -> serde_json::Map<String, Value> {
    std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

/// Whether StudCraft's switch lets AI agents use the open window. Off when the file is missing or
/// can't be read. Reads a small file: ask from a timer or a command, not every frame.
pub fn agents_on() -> bool {
    state_file().is_some_and(|f| agents_on_in(&f))
}

/// [`agents_on`] for the switch kept in `file`.
pub fn agents_on_in(file: &Path) -> bool {
    read_state(file).get("agents").and_then(Value::as_bool).unwrap_or(false)
}

/// Turn the switch on or off; keeps the file's other keys. Returns the file written.
pub fn set_agents(on: bool) -> Result<PathBuf, String> {
    let file = state_file().ok_or("no folder for StudCraft's settings (APPDATA is not set)")?;
    set_agents_in(&file, on)?;
    log::info!("studcraft: AI agents {}", if on { "on" } else { "off" });
    Ok(file)
}

/// [`set_agents`] for the switch kept in `file`.
pub fn set_agents_in(file: &Path, on: bool) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    }
    let mut state = read_state(file);
    state.insert("agents".into(), Value::Bool(on));
    let text = serde_json::to_string_pretty(&Value::Object(state)).map_err(|e| e.to_string())?;
    std::fs::write(file, text).map_err(|e| format!("can't write {}: {e}", file.display()))
}

/// `studcraft.connections.agents`.
pub fn agents(params: &Value) -> Result<Value, String> {
    let on = params.get("on").and_then(Value::as_bool).ok_or("`on` must be true or false")?;
    let file = set_agents(on)?;
    Ok(json!({"allowed": agents_on(), "stateFile": file.display().to_string()}))
}

/// The agents' command-line program: `figcraft-cli.exe` next to the running program (the CLI
/// itself when it is the one running).
pub fn cli_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let stem = exe.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    if stem == "figcraft-cli" {
        return Some(exe);
    }
    Some(exe.parent()?.join(if cfg!(windows) { "figcraft-cli.exe" } else { "figcraft-cli" }))
}

/// The command that adds StudCraft to Claude Code.
pub fn claude_command(cli: &Path) -> String {
    format!("claude mcp add studcraft -- \"{}\" mcp", cli.display())
}

/// The entry for Codex's `config.toml`.
pub fn codex_config(cli: &Path) -> String {
    let path = cli.display().to_string().replace('\\', "/");
    format!("[mcp_servers.studcraft]\ncommand = \"{path}\"\nargs = [\"mcp\"]\n")
}

/// The `mcpServers` entry most other MCP clients read.
pub fn mcp_config(cli: &Path) -> Value {
    json!({"mcpServers": {"studcraft": {"command": cli.display().to_string().replace('\\', "/"), "args": ["mcp"]}}})
}

/// The Studio plugin file StudCraft ships, found like `studcraft.toml` (current folder, then the
/// program's folder and its parents).
pub fn plugin_source() -> Option<PathBuf> {
    studcraft_core::settings::search_roots().into_iter().map(|d| d.join(PLUGIN_SOURCE)).find(|p| p.is_file())
}

/// Roblox Studio's local Plugins folder (`%LOCALAPPDATA%\Roblox\Plugins`).
pub fn plugins_folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Roblox").join("Plugins"))
}

/// `studcraft.connections.installPlugin`: copies the plugin into Studio's Plugins folder.
pub fn install_plugin(_: &Value) -> Result<Value, String> {
    let source = plugin_source().ok_or("the Studio plugin file (studio-plugin/StudCraftImport.server.luau) wasn't found next to StudCraft")?;
    let folder = plugins_folder().ok_or("no LOCALAPPDATA folder: is this Windows?")?;
    let roblox = folder.parent().ok_or("no Roblox folder")?;
    if !roblox.is_dir() {
        return Err(format!("Roblox Studio isn't installed for this Windows user ({} is missing)", roblox.display()));
    }
    std::fs::create_dir_all(&folder).map_err(|e| format!("can't make {}: {e}", folder.display()))?;
    let target = folder.join(PLUGIN_INSTALLED);
    std::fs::copy(&source, &target).map_err(|e| format!("can't copy the plugin to {}: {e}", target.display()))?;
    Ok(json!({"installed": target.display().to_string(), "next": "Restart Roblox Studio: a StudCraft toolbar with Import GUI appears on the Plugins tab."}))
}

/// `studcraft.connections.get`.
pub fn get(_: &Value) -> Value {
    let cli = cli_path();
    let (count, root) = studcraft_skills::with_library(|l| (l.entries.len(), l.root.as_ref().map(|r| r.display().to_string())));
    let folder = plugins_folder();
    let installed = folder.as_ref().is_some_and(|f| f.join(PLUGIN_INSTALLED).is_file());
    json!({
        "agents": {"allowed": agents_on(), "stateFile": state_file().map(|f| f.display().to_string())},
        "cli": {"path": cli.as_ref().map(|p| p.display().to_string()), "found": cli.as_ref().is_some_and(|p| p.is_file())},
        "claudeCommand": cli.as_deref().map(claude_command),
        "codexConfig": cli.as_deref().map(codex_config),
        "mcpConfig": cli.as_deref().map(mcp_config),
        "studio": {
            "plugin": plugin_source().map(|p| p.display().to_string()),
            "pluginsFolder": folder.map(|p| p.display().to_string()),
            "installed": installed,
            "transport": "file: export JSON, then Plugins > StudCraft > Import GUI in Studio (no live link yet)",
        },
        "skills": {"root": root, "count": count},
    })
}
