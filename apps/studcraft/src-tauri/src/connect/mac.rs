//! macOS only: where the agent apps keep their settings and programs on a Mac. The Windows
//! versions are in `connect.rs`; this file is compiled only for macOS.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{dirs_starting, env_dir};

fn home() -> Option<PathBuf> {
    env_dir("HOME")
}

/// `~/Library/Application Support/<name>`.
fn app_support(name: &str) -> Option<PathBuf> {
    Some(home()?.join("Library").join("Application Support").join(name))
}

/// Whether `<name>.app` is in `/Applications` or the person's own `~/Applications`.
fn app_installed(name: &str) -> bool {
    let app = format!("{name}.app");
    Path::new("/Applications").join(&app).is_dir() || home().is_some_and(|h| h.join("Applications").join(&app).is_dir())
}

/// The folders command-line tools are installed in on a Mac. An app opened from the Finder gets
/// only the system's short PATH, so these are searched too: the Claude Code installer's, Homebrew's
/// (Apple silicon and Intel), npm's, Bun's and Volta's.
fn tool_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(h) = home() {
        dirs.push(h.join(".local").join("bin"));
        dirs.push(h.join(".claude").join("local"));
        dirs.push(h.join(".npm-global").join("bin"));
        dirs.push(h.join(".bun").join("bin"));
        dirs.push(h.join(".volta").join("bin"));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    dirs
}

fn is_program(p: &Path) -> bool {
    p.is_file() && p.metadata().is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
}

/// `program` on the PATH, in `more` or in the usual tool folders.
pub fn find(program: &str, more: &[PathBuf]) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    dirs.extend(more.iter().cloned());
    dirs.extend(tool_dirs());
    dirs.iter().map(|d| d.join(program)).find(|p| is_program(p))
}

/// The agent commands run with the tool folders on their PATH, so a command that starts Node
/// (`#!/usr/bin/env node`) finds it when StudCraft was opened from the Finder.
pub fn full_path(cmd: &mut Command) {
    let mut dirs = tool_dirs();
    if let Some(p) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&p));
    }
    if let Ok(joined) = std::env::join_paths(dirs) {
        cmd.env("PATH", joined);
    }
}

/// Claude's (the desktop app's) settings file: `~/Library/Application Support/Claude/
/// claude_desktop_config.json`. `None`: the Claude app isn't on this Mac.
pub fn desktop_config() -> Option<PathBuf> {
    let dir = app_support("Claude")?;
    let file = dir.join("claude_desktop_config.json");
    (file.is_file() || dir.is_dir() || app_installed("Claude")).then_some(file)
}

/// Cursor keeps its MCP servers in `~/.cursor/mcp.json`; `None` when Cursor isn't installed.
pub fn cursor_config() -> Option<PathBuf> {
    let dir = home()?.join(".cursor");
    (app_installed("Cursor") || dir.is_dir()).then_some(dir.join("mcp.json"))
}

/// The `claude` command: on the PATH, in the usual tool folders, or the Claude app's built-in
/// copy (`~/Library/Application Support/Claude/claude-code/<version>/.../claude`, newest).
pub fn find_claude() -> Option<PathBuf> {
    find("claude", &[]).or_else(|| {
        let builtin = app_support("Claude")?.join("claude-code");
        dirs_starting(&builtin, "").into_iter().find_map(|version| {
            let direct = version.join("claude");
            if is_program(&direct) { Some(direct) } else { dirs_starting(&version, "").into_iter().map(|h| h.join("claude")).find(|p| is_program(p)) }
        })
    })
}

/// Claude Code's user settings, which `claude mcp add --scope user` changes.
pub fn claude_code_settings() -> Option<PathBuf> {
    Some(home()?.join(".claude.json"))
}

pub fn find_codex() -> Option<PathBuf> {
    find("codex", &[])
}

pub fn codex_settings() -> Option<PathBuf> {
    Some(env_dir("CODEX_HOME").unwrap_or(home()?.join(".codex")).join("config.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_folders_include_homebrew_and_the_claude_installer() {
        let dirs = tool_dirs();
        assert!(dirs.contains(&PathBuf::from("/opt/homebrew/bin")));
        assert!(dirs.contains(&PathBuf::from("/usr/local/bin")));
        if let Some(h) = home() {
            assert!(dirs.contains(&h.join(".local").join("bin")));
        }
    }

    #[test]
    fn finds_a_program_only_when_it_can_run() {
        let dir = std::env::temp_dir().join(format!("studcraft-mac-find-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tool = dir.join("studcraft-test-tool");
        std::fs::write(&tool, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(find("studcraft-test-tool", std::slice::from_ref(&dir)), None);
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(find("studcraft-test-tool", std::slice::from_ref(&dir)), Some(tool));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn full_path_puts_the_tool_folders_first() {
        let mut cmd = Command::new("true");
        full_path(&mut cmd);
        let path = cmd.get_envs().find(|(k, _)| *k == "PATH").and_then(|(_, v)| v).map(|v| v.to_owned()).unwrap();
        assert!(std::env::split_paths(&path).any(|d| d == Path::new("/opt/homebrew/bin")));
    }
}
