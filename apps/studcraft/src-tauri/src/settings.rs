//! The Settings window's side here: the person's settings file (`studcraft_core::user`, in the
//! app's settings folder), what a change does at once (Windows start-up, the agents' folder), the
//! folder picker, storage used and Clear cache.

use std::path::{Path, PathBuf};
#[cfg(not(target_os = "macos"))]
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;
use studcraft_core::UserSettings;
use studcraft_core::user::FILE_NAME;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::agents::Agents;

/// The settings as last saved, and where they are saved.
pub struct Kept {
    path: Option<PathBuf>,
    now: Mutex<UserSettings>,
}

impl Kept {
    pub fn load(app: &AppHandle) -> Self {
        let path = app.path().app_config_dir().ok().map(|d| d.join(FILE_NAME));
        let now = path.as_deref().map(UserSettings::load).unwrap_or_default();
        Self { path, now: Mutex::new(now) }
    }

    pub fn get(&self) -> UserSettings {
        self.now.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// StudCraft's own cache (thumbnails and the like). A folder inside the app's local folder, never
/// the local folder itself: WebView2 keeps the window's own data there.
pub fn cache_dir(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok().map(|d| d.join("cache"))
}

#[tauri::command]
pub fn settings_get(kept: State<'_, Kept>) -> UserSettings {
    kept.get()
}

/// Change some settings (`{"theme": "light"}`), do what they change at once, and save the file.
/// On an error nothing is saved and the error says why.
#[tauri::command(async)]
pub fn settings_set(kept: State<'_, Kept>, agents: State<'_, Arc<Agents>>, patch: Value) -> Result<UserSettings, String> {
    let before = kept.get();
    let mut next = before.clone();
    next.patch(&patch)?;
    let path = kept.path.as_deref().ok_or("this computer has no settings folder for StudCraft")?;
    if next.start_with_windows != before.start_with_windows {
        autostart(next.start_with_windows)?;
    }
    next.save(path)?;
    if next.agents_folder != before.agents_folder {
        agents.set_folder(next.agents_folder.as_ref().map(PathBuf::from));
    }
    *kept.now.lock().unwrap_or_else(PoisonError::into_inner) = next.clone();
    Ok(next)
}

/// The system's folder picker; `None` when nothing was chosen.
#[tauri::command(async)]
pub fn pick_folder(app: AppHandle, title: String, start: Option<String>) -> Option<String> {
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(dir) = start.filter(|d| Path::new(d).is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog.blocking_pick_folder().and_then(crate::path_of)
}

#[derive(Serialize)]
pub struct Storage {
    /// Settings, recent files and other kept files, in bytes.
    settings: u64,
    /// The cache Clear cache empties.
    cache: u64,
}

#[tauri::command(async)]
pub fn storage(app: AppHandle) -> Storage {
    let settings = app.path().app_config_dir().map(|d| size(&d)).unwrap_or(0);
    let cache = cache_dir(&app).map(|d| size(&d)).unwrap_or(0);
    Storage { settings, cache }
}

/// Empty StudCraft's cache; returns how many bytes it freed.
#[tauri::command(async)]
pub fn clear_cache(app: AppHandle) -> Result<u64, String> {
    let Some(dir) = cache_dir(&app) else { return Ok(0) };
    let freed = size(&dir);
    match std::fs::remove_dir_all(&dir) {
        Ok(()) => Ok(freed),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(format!("some cached files are in use and were kept: {e}")),
    }
}

fn size(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else { return 0 };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path).map(|list| list.flatten().map(|e| size(&e.path())).sum()).unwrap_or(0)
}

/// "Open StudCraft when Windows starts": the current user's Run key in the registry.
#[cfg(not(target_os = "macos"))]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(not(target_os = "macos"))]
const RUN_NAME: &str = "StudCraft";

#[cfg(not(target_os = "macos"))]
fn autostart(on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let value = format!("\"{}\"", exe.display());
    let args: Vec<&str> =
        if on { vec!["add", RUN_KEY, "/v", RUN_NAME, "/t", "REG_SZ", "/d", &value, "/f"] } else { vec!["delete", RUN_KEY, "/v", RUN_NAME, "/f"] };
    let out = quiet(Command::new("reg")).args(&args).output().map_err(|e| format!("Windows' registry tool didn't run: {e}"))?;
    if out.status.success() || (!on && !autostart_is_on()) {
        Ok(())
    } else {
        Err(format!("Windows refused the change: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

#[cfg(not(target_os = "macos"))]
fn autostart_is_on() -> bool {
    quiet(Command::new("reg")).args(["query", RUN_KEY, "/v", RUN_NAME]).output().is_ok_and(|o| o.status.success())
}

/// No console window flashing up for a helper program.
#[cfg(not(target_os = "macos"))]
fn quiet(mut command: Command) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

/// macOS only: "Open StudCraft when I sign in" as a Mac does it, a launch agent in
/// `~/Library/LaunchAgents` that opens the app at sign-in. Turning it off removes the file.
#[cfg(target_os = "macos")]
fn autostart(on: bool) -> Result<(), String> {
    let home = std::env::var_os("HOME").filter(|d| !d.is_empty()).ok_or("this Mac has no home folder for StudCraft")?;
    let file = PathBuf::from(home).join("Library").join("LaunchAgents").join(format!("{MAC_AGENT}.plist"));
    if !on {
        return match std::fs::remove_file(&file) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("can't remove {}: {e}", file.display())),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("can't make {}: {e}", dir.display()))?;
    }
    std::fs::write(&file, mac_launch_agent(&exe)).map_err(|e| format!("can't write {}: {e}", file.display()))
}

/// macOS only: the launch agent's name (the app's identifier).
#[cfg(target_os = "macos")]
const MAC_AGENT: &str = "app.studcraft.beta";

/// macOS only: the launch agent: open the `.app` holding `exe` (or `exe` itself outside one).
#[cfg(target_os = "macos")]
fn mac_launch_agent(exe: &Path) -> String {
    let target = exe.ancestors().find(|d| d.extension().is_some_and(|e| e == "app")).unwrap_or(exe);
    let escape = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">
<plist version=\"1.0\">
<dict>
  <key>Label</key><string>{MAC_AGENT}</string>
  <key>ProgramArguments</key><array><string>/usr/bin/open</string><string>{}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
",
        escape(&target.to_string_lossy())
    )
}

/// macOS only: the launch agent opens the whole app, with its path written safely.
#[cfg(all(test, target_os = "macos"))]
mod mac_tests {
    use super::*;

    #[test]
    fn launch_agent_opens_the_app_bundle() {
        let plist = mac_launch_agent(Path::new("/Applications/StudCraft & Co.app/Contents/MacOS/StudCraft"));
        assert!(plist.contains("<string>/usr/bin/open</string><string>/Applications/StudCraft &amp; Co.app</string>"), "{plist}");
        assert!(plist.contains("<key>RunAtLoad</key><true/>"));
        assert!(plist.contains("<string>app.studcraft.beta</string>"));
    }
}
