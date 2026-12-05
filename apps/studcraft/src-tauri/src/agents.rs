//! Agents in the open window (Claude Code, Codex, any MCP client). While "Let agents use
//! StudCraft" is on (the Connections page; on unless the person turned it off), the window listens
//! on a free loopback port from [`DEFAULT_PORT`] with a fresh random token, written to a file only
//! this user can read (`%APPDATA%\app.studcraft.beta\control\<port>.token`, with `current.port`
//! naming the port), through craft-control's token files as FigCraft's app writes its own. An
//! agent starts `studcraft-app.exe mcp` ([`serve_mcp`]), which finds the window through those files
//! and serves FigCraft's MCP tools on stdio. Agents open and save files only in the agent folder
//! (`Documents\StudCraft\Agents`) and reach no server.
//!
//! `STUDCRAFT_CONTROL=<port>` (scripted checks) listens on exactly that port, with
//! `STUDCRAFT_CONTROL_TOKEN` as the token when it is set, and doesn't confine the files.
//!
//! The window also keeps what the Connections page and Home show: which agent talked last, when,
//! and what it did.

use std::ffi::OsString;
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use craft_control::auth;
use figcraft_engine::file_access::Roots;
use serde::Serialize;
use serde_json::{Value, json};
use studcraft_bridge::Bridge;

use crate::control::{self, Channel};

/// The name StudCraft's own connection test gives itself (not shown as an agent).
pub const TEST_AGENT: &str = "StudCraft connection test";

/// The app's name in craft-control's messages.
const APP_NAME: &str = "StudCraft";
/// The first port tried (the next free one when it is taken).
pub const DEFAULT_PORT: u16 = 7983;
/// The app's settings folder in `%APPDATA%` (the same as Tauri's for the app's identifier). Read
/// from the environment, so a test's own `APPDATA` keeps it away from the person's.
const SETTINGS_FOLDER: &str = "app.studcraft.beta";
/// The switch, kept beside the token files' folder: `{"on": bool}`.
const SWITCH_FILE: &str = "agents.json";

/// Where StudCraft's token files live and which environment it reads (`STUDCRAFT_CONTROL_TOKEN`,
/// `STUDCRAFT_CONTROL_DIR`). The `mcp` side reads the same files.
pub fn control_app() -> auth::App {
    auth::App { name: APP_NAME, data_dir, env, utc, default_port: DEFAULT_PORT }
}

#[cfg(not(target_os = "macos"))]
fn data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").filter(|d| !d.is_empty()).map(|d| PathBuf::from(d).join(SETTINGS_FOLDER))
}

/// macOS only: `~/Library/Application Support/app.studcraft.beta` (the same as Tauri's folder
/// for the app's identifier on a Mac).
#[cfg(target_os = "macos")]
fn data_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|d| !d.is_empty())
        .map(|d| PathBuf::from(d).join("Library").join("Application Support").join(SETTINGS_FOLDER))
}

fn env(name: &str) -> Option<OsString> {
    std::env::var_os(format!("STUDCRAFT_{name}")).filter(|v| !v.is_empty())
}

fn utc(secs: u64) -> String {
    i64::try_from(secs)
        .ok()
        .and_then(|s| chrono::DateTime::from_timestamp(s, 0))
        .map_or_else(|| format!("{secs} s after 1970"), |t| t.format("%Y-%m-%d %H:%M:%S UTC").to_string())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// What the Connections page and Home show about agents.
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// "Let agents use StudCraft" is on.
    pub on: bool,
    /// The port agents reach the window on, while it listens.
    pub port: Option<u16>,
    /// Why the window doesn't listen though the switch is on.
    pub problem: Option<String>,
    /// The folder agents open files from and save them to.
    pub folder: Option<String>,
    /// Agents connected now.
    pub connected: usize,
    /// The agent heard from last (the name its MCP client gives), when (seconds since 1970) and
    /// the last command it ran.
    pub agent: Option<String>,
    pub last_seen: Option<u64>,
    pub last_action: Option<String>,
    /// What an agent starts to reach StudCraft: this program and `mcp`.
    pub command: Vec<String>,
}

/// The window's agents: the switch, the listening channel and what agents did.
pub struct Agents {
    bridge: Arc<Mutex<Bridge>>,
    /// The agent folder now: the one chosen in Settings, else `default_folder`.
    folder: Mutex<Option<PathBuf>>,
    default_folder: Option<PathBuf>,
    connected: AtomicUsize,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    on: bool,
    problem: Option<String>,
    open: Option<Open>,
    agent: Option<String>,
    last_seen: Option<u64>,
    last_action: Option<String>,
}

/// The channel listening now.
struct Open {
    port: u16,
    channel: Arc<Channel>,
}

/// Counts one connected agent until dropped.
pub struct Connected<'a>(&'a AtomicUsize);

impl Drop for Connected<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Agents {
    /// The agents of the window running `bridge`; `documents` is the person's Documents folder,
    /// `chosen` the agents' folder picked in Settings (`STUDCRAFT_AGENT_FOLDER` overrides both).
    pub fn new(bridge: Arc<Mutex<Bridge>>, documents: Option<PathBuf>, chosen: Option<PathBuf>) -> Arc<Self> {
        let default_folder = documents.map(|d| d.join("StudCraft").join("Agents"));
        let folder = env("AGENT_FOLDER").map(PathBuf::from).or(chosen).or_else(|| default_folder.clone());
        Arc::new(Self { bridge, folder: Mutex::new(folder), default_folder, connected: AtomicUsize::new(0), state: Mutex::new(State::default()) })
    }

    fn folder(&self) -> Option<PathBuf> {
        self.folder.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Settings picked another agents' folder (`None`: back to the default). A listening channel
    /// opens again on the new folder, so agents only ever reach the folder shown.
    pub fn set_folder(self: &Arc<Self>, chosen: Option<PathBuf>) {
        if env("AGENT_FOLDER").is_some() {
            return;
        }
        *self.folder.lock().unwrap_or_else(PoisonError::into_inner) = chosen.or_else(|| self.default_folder.clone());
        let listening = self.lock().open.as_ref().is_some_and(|o| o.channel.roots.is_some());
        if listening {
            self.close();
            let opened = self.open(auth::Listen::Default);
            self.lock().problem = opened.err();
        }
    }

    pub fn bridge(&self) -> &Mutex<Bridge> {
        &self.bridge
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// At launch: listen on `STUDCRAFT_CONTROL`'s port when it is set, else when the switch is on.
    pub fn start(self: &Arc<Self>) {
        let explicit = env("CONTROL").and_then(|p| p.to_str().and_then(|p| p.trim().parse::<u16>().ok()));
        let on = read_switch();
        self.lock().on = on;
        if let Some(how) = auth::plan(explicit, on) {
            let opened = self.open(how);
            self.lock().problem = opened.err();
        }
    }

    /// Turn "Let agents use StudCraft" on or off (kept for the next launch).
    pub fn set(self: &Arc<Self>, on: bool) -> Status {
        if let Err(e) = write_switch(on) {
            eprintln!("could not keep the agents switch: {e}");
        }
        self.lock().on = on;
        if on {
            if self.lock().open.is_none() {
                let opened = self.open(auth::Listen::Default);
                self.lock().problem = opened.err();
            }
        } else {
            self.close();
            self.lock().problem = None;
        }
        self.status()
    }

    /// At quit: stop listening and take the token files away.
    pub fn quit(&self) {
        self.close();
    }

    fn open(self: &Arc<Self>, how: auth::Listen) -> Result<(), String> {
        let app = control_app();
        let scripted = matches!(how, auth::Listen::Exact(_));
        let listener = match how {
            auth::Listen::Exact(port) => TcpListener::bind(("127.0.0.1", port)),
            auth::Listen::Default => auth::bind_with_fallback(app.default_port, auth::PORT_TRIES),
        }
        .map_err(|e| format!("StudCraft can't listen for agents on this computer: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let token = app.env_token().or_else(craft_control::server::new_token).ok_or("no random token could be made")?;
        let file = app.token_path(port).ok_or("no settings folder for the token file")?;
        app.write_token_file(&file, &token).map_err(|e| format!("can't write the token file {}: {e}", file.display()))?;
        // A scripted run doesn't take over the file agents find the window by.
        if !scripted {
            app.write_current_port(port).map_err(|e| format!("can't write the port file: {e}"))?;
        }
        let roots = (!scripted).then(|| Arc::new(self.roots()));
        let channel = Arc::new(Channel { token, roots, stop: Arc::new(AtomicBool::new(false)) });
        control::listen(listener, self.clone(), channel.clone());
        self.lock().open = Some(Open { port, channel });
        Ok(())
    }

    /// The agent folder, made if missing, for reading and writing; nothing when it can't be made.
    fn roots(&self) -> Roots {
        let made = self.folder().filter(|f| std::fs::create_dir_all(f).is_ok());
        let Some(dir) = made.map(|f| f.to_string_lossy().into_owned()) else { return Roots::none() };
        Roots::new(std::slice::from_ref(&dir), std::slice::from_ref(&dir)).unwrap_or_else(|_| Roots::none())
    }

    fn close(&self) {
        let Some(open) = self.lock().open.take() else { return };
        open.channel.stop.store(true, Ordering::SeqCst);
        // Wakes the listening thread, which sees the switch and ends.
        let _ = TcpStream::connect(("127.0.0.1", open.port));
        let app = control_app();
        if let Some(file) = app.token_path(open.port) {
            auth::remove_token_file(&file, &open.channel.token);
        }
        app.remove_current_port(open.port, &open.channel.token);
    }

    /// One more agent is connected, until the returned guard goes.
    pub fn connected(&self) -> Connected<'_> {
        self.connected.fetch_add(1, Ordering::SeqCst);
        Connected(&self.connected)
    }

    /// An agent sent `method`: note when, and the command an `engine.execute` ran and the agent
    /// that sent it.
    pub fn heard(&self, method: &str, params: &Value) {
        // StudCraft's own connection test isn't an agent's activity.
        if params.get("agent").and_then(Value::as_str) == Some(TEST_AGENT) {
            return;
        }
        let mut s = self.lock();
        s.last_seen = Some(now());
        if method == "engine.execute" {
            if let Some(a) = params.get("agent").and_then(Value::as_str).map(str::trim).filter(|a| !a.is_empty()) {
                s.agent = Some(a.chars().take(80).collect());
            }
            if let Some(id) = params.get("command").and_then(Value::as_str) {
                s.last_action = Some(figcraft_engine::find_command(id).map_or_else(|| id.to_owned(), |c| c.label.to_owned()));
            }
        }
    }

    pub fn status(&self) -> Status {
        let s = self.lock();
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| "studcraft-app.exe".to_owned());
        Status {
            on: s.on,
            port: s.open.as_ref().map(|o| o.port),
            problem: s.problem.clone(),
            folder: self.folder().map(|f| f.to_string_lossy().into_owned()),
            connected: if s.open.is_some() { self.connected.load(Ordering::SeqCst) } else { 0 },
            agent: s.agent.clone(),
            last_seen: s.last_seen,
            last_action: s.last_action.clone(),
            command: vec![exe, "mcp".to_owned()],
        }
    }
}

/// The saved switch; on when nothing was saved.
fn read_switch() -> bool {
    let saved = data_dir().and_then(|d| std::fs::read_to_string(d.join(SWITCH_FILE)).ok());
    saved.and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|v| v.get("on").and_then(Value::as_bool)).unwrap_or(true)
}

fn write_switch(on: bool) -> std::io::Result<()> {
    let dir = data_dir().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no settings folder"))?;
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(SWITCH_FILE), json!({ "on": on }).to_string())
}

/// `studcraft-app mcp`: FigCraft's MCP server on stdio, reaching the open StudCraft window.
pub fn serve_mcp() -> i32 {
    eprintln!("StudCraft MCP server on stdio: it works in the open StudCraft window");
    let mut server = figcraft_mcp::Server::new(Box::new(Window { app: control_app(), attached: None }))
        .named("studcraft", APP_NAME)
        .file_extension(studcraft_core::format::EXTENSION);
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    match server.serve(stdin.lock(), stdout.lock()) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("stdio: {e}");
            1
        }
    }
}

/// The open window as the MCP server's backend, found anew through the port and token files
/// whenever they change: an agent started before StudCraft works once it opens, and after a
/// restart.
struct Window {
    app: auth::App,
    attached: Option<(u16, String, figcraft_mcp::Attached)>,
}

impl Window {
    fn reach(&mut self) -> Result<&mut figcraft_mcp::Attached, String> {
        let closed = || "StudCraft isn't open, or agents are turned off in it (Connections page): open StudCraft and try again".to_owned();
        let port = self.app.read_current_port().ok_or_else(closed)?;
        let token = self.app.client_token(port, None).ok_or_else(closed)?.token;
        if !matches!(&self.attached, Some((p, t, _)) if *p == port && *t == token) {
            let window = figcraft_mcp::Attached::connect(&format!("127.0.0.1:{port}")).map_err(|_| closed())?.with_token(token.clone());
            self.attached = Some((port, token, window));
        }
        self.attached.as_mut().map(|(_, _, w)| w).ok_or_else(closed)
    }
}

impl figcraft_mcp::Backend for Window {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.reach()?.call(method, params)
    }

    fn has_ui(&self) -> bool {
        true
    }

    fn describe(&self) -> String {
        "the open StudCraft window".to_owned()
    }
}
