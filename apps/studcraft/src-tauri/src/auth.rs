//! Google sign-in through Supabase Auth, as a desktop app should do it (RFC 8252): the browser
//! opens Supabase's Google sign-in with a one-time PKCE challenge, Google handles the password,
//! and the browser comes back to a one-time `http://127.0.0.1:<port>/callback` address that this
//! module listens on. The code is then swapped for a session.
//!
//! The session (its refresh token) and a copy of the account are kept in Windows Credential
//! Manager, never in a plain file, so StudCraft remembers the person and works offline. The
//! service's address and publishable key are set at build time (`build.rs`); without them sign-in
//! is off and the interface shows nothing about accounts.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// How long the browser has to come back before the sign-in gives up.
const WAIT: Duration = Duration::from_secs(300);
/// The Credential Manager entry.
const SERVICE: &str = "StudCraft";
const ENTRY: &str = "account";

fn config() -> Option<(&'static str, &'static str)> {
    let url = option_env!("STUDCRAFT_SUPABASE_URL")?.trim_end_matches('/');
    let key = option_env!("STUDCRAFT_SUPABASE_KEY")?;
    (url.starts_with("https://") && !key.is_empty()).then_some((url, key))
}

/// The signed-in person, as the interface shows them.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    pub picture: Option<String>,
    /// When the account was made (ISO 8601).
    pub created_at: String,
    /// "Send me StudCraft news and updates".
    pub news: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthState {
    /// Sign-in is built in (this build has the service's address and key).
    configured: bool,
    account: Option<Account>,
    /// The account is the saved copy: the service couldn't be reached.
    offline: bool,
    /// The saved session was no longer valid, so the person must sign in again.
    ended: bool,
}

/// What's kept in Credential Manager.
#[derive(Serialize, Deserialize)]
struct Saved {
    refresh_token: String,
    account: Account,
}

/// The session while the app runs.
struct Live {
    access_token: String,
    expires: Instant,
    saved: Saved,
}

static SESSION: Mutex<Option<Live>> = Mutex::new(None);
/// One account call at a time, so a refresh token is never used twice.
static BUSY: Mutex<()> = Mutex::new(());
static SIGNING_IN: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

/// Why a call failed.
enum Fail {
    /// No connection (or the service is down): keep the saved session.
    Offline(String),
    /// The service said no: the session is over, or a request was refused.
    Refused(String),
}

impl Fail {
    fn text(self) -> String {
        match self {
            Fail::Offline(s) | Fail::Refused(s) => s,
        }
    }
}

// ---- PKCE and the browser ------------------------------------------------------------------

/// A fresh PKCE verifier: 32 random bytes, base64url (43 characters).
fn verifier() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| format!("couldn't make a sign-in code: {e}"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// The S256 challenge for `verifier` (RFC 7636).
fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'+', _) => out.push(b' '),
            (b'%', Some(v)) => {
                out.push(v);
                i += 2;
            }
            (b, _) => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn authorize_url(base: &str, redirect: &str, challenge: &str) -> String {
    format!("{base}/auth/v1/authorize?provider=google&redirect_to={}&code_challenge={challenge}&code_challenge_method=s256", encode(redirect))
}

/// What the browser brought back to `/callback`.
#[derive(Debug, PartialEq)]
enum Callback {
    Code(String),
    Error(String),
    /// Another address (the browser asking for an icon): answer and keep waiting.
    Other,
}

/// Read the request line `GET /callback?code=… HTTP/1.1`.
fn parse_callback(request: &str) -> Callback {
    let Some(target) = request.lines().next().and_then(|l| l.strip_prefix("GET ")).and_then(|l| l.split(' ').next()) else {
        return Callback::Other;
    };
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if path != "/callback" {
        return Callback::Other;
    }
    let mut code = None;
    let mut error = None;
    let mut description = None;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        match k {
            "code" if !v.is_empty() => code = Some(decode(v)),
            "error" => error = Some(decode(v)),
            "error_description" => description = Some(decode(v)),
            _ => {}
        }
    }
    match (code, description.or(error)) {
        (Some(code), _) => Callback::Code(code),
        (None, Some(e)) => Callback::Error(e),
        (None, None) => Callback::Error("the browser came back without a sign-in code".into()),
    }
}

const PAGE: &str = "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>StudCraft</title><body style=\"font:15px system-ui,sans-serif;display:grid;place-items:center;height:90vh;margin:0;color:#222;background:#f7f7f8\"><div style=\"text-align:center\"><h1 style=\"font-size:22px\">{title}</h1><p>{text}</p></div></body></html>";

fn answer(stream: &mut TcpStream, status: &str, title: &str, text: &str) {
    let body = PAGE.replace("{title}", title).replace("{text}", text);
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body.as_bytes()));
}

/// Wait on `listener` for the browser to come back; the code and the browser's connection (to
/// answer once sign-in has really finished), or why not.
fn wait_for_code(listener: &TcpListener) -> Result<(String, TcpStream), String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let until = Instant::now() + WAIT;
    while Instant::now() < until {
        if CANCEL.load(Ordering::SeqCst) {
            return Err("Sign-in was cancelled.".into());
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 8192];
                let n = stream.read(&mut buf).unwrap_or(0);
                match parse_callback(&String::from_utf8_lossy(&buf[..n])) {
                    Callback::Code(code) => return Ok((code, stream)),
                    Callback::Error(e) => {
                        answer(&mut stream, "200 OK", "Sign-in didn't finish", "Go back to StudCraft and try again.");
                        return Err(format!("Google sign-in didn't finish: {e}."));
                    }
                    Callback::Other => answer(&mut stream, "404 Not Found", "StudCraft", "Nothing here."),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(format!("StudCraft couldn't hear back from the browser: {e}")),
        }
    }
    Err("Sign-in timed out after 5 minutes. Try again.".into())
}

// ---- The service ---------------------------------------------------------------------------

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).http_status_as_error(false).build().into()
}

/// Send a request; its JSON (or `null` when empty), or why not.
fn call(req: ureq::RequestBuilder<ureq::typestate::WithBody>, body: &Value) -> Result<Value, Fail> {
    let mut res = req
        .send_json(body)
        .map_err(|e| Fail::Offline(format!("StudCraft couldn't reach the sign-in service ({e}). Check your internet connection.")))?;
    let status = res.status().as_u16();
    let text = res.body_mut().read_to_string().unwrap_or_default();
    let value: Value = if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::String(text)) };
    if status < 300 {
        return Ok(value);
    }
    let said = ["error_description", "msg", "message", "error"]
        .iter()
        .find_map(|k| value.get(k).and_then(Value::as_str))
        .map(str::to_string)
        .unwrap_or_else(|| format!("error {status}"));
    if status >= 500 {
        Err(Fail::Offline(format!("The sign-in service had a problem ({said}). Try again in a minute.")))
    } else {
        Err(Fail::Refused(said))
    }
}

fn get(path: &str, token: &str) -> Result<Value, Fail> {
    let (base, key) = config().ok_or_else(|| Fail::Refused("sign-in isn't set up in this copy of StudCraft".into()))?;
    let mut res = agent()
        .get(format!("{base}{path}"))
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .call()
        .map_err(|e| Fail::Offline(format!("StudCraft couldn't reach the sign-in service ({e}).")))?;
    let status = res.status().as_u16();
    let text = res.body_mut().read_to_string().unwrap_or_default();
    match status {
        200..=299 => serde_json::from_str(&text).map_err(|e| Fail::Refused(e.to_string())),
        500.. => Err(Fail::Offline(format!("The sign-in service had a problem (error {status})."))),
        _ => Err(Fail::Refused(format!("error {status}: {text}"))),
    }
}

fn post(path: &str, token: Option<&str>, body: &Value) -> Result<Value, Fail> {
    let (base, key) = config().ok_or_else(|| Fail::Refused("sign-in isn't set up in this copy of StudCraft".into()))?;
    let mut req = agent().post(format!("{base}{path}")).header("apikey", key);
    if let Some(t) = token {
        req = req.header("Authorization", format!("Bearer {t}"));
    }
    call(req, body)
}

/// The account in a token answer's `user`.
fn account_from(user: &Value, news: bool) -> Result<Account, Fail> {
    let text = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(str::to_string);
    let meta = &user["user_metadata"];
    Ok(Account {
        id: text(&user["id"]).ok_or_else(|| Fail::Refused("the sign-in service sent no account id".into()))?,
        email: text(&user["email"]).unwrap_or_default(),
        name: text(&meta["full_name"]).or_else(|| text(&meta["name"])),
        picture: text(&meta["avatar_url"]).or_else(|| text(&meta["picture"])).filter(|u| u.starts_with("https://") && u.len() < 512),
        created_at: text(&user["created_at"]).unwrap_or_default(),
        news,
    })
}

/// Turn a token answer into the live session (and save it).
fn take_tokens(tokens: &Value, news: bool) -> Result<Account, Fail> {
    let str_of = |k: &str| tokens[k].as_str().map(str::to_string).ok_or_else(|| Fail::Refused(format!("the sign-in service sent no {k}")));
    let access_token = str_of("access_token")?;
    let refresh_token = str_of("refresh_token")?;
    let life = tokens["expires_in"].as_u64().unwrap_or(3600);
    let account = account_from(&tokens["user"], news)?;
    let saved = Saved { refresh_token, account: account.clone() };
    store::save(&saved).map_err(Fail::Refused)?;
    let live = Live { access_token, expires: Instant::now() + Duration::from_secs(life.saturating_sub(60)), saved };
    *session() = Some(live);
    Ok(account)
}

fn session() -> std::sync::MutexGuard<'static, Option<Live>> {
    SESSION.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn busy() -> std::sync::MutexGuard<'static, ()> {
    BUSY.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A valid access token and the account, refreshing the session when it's due.
fn access() -> Result<(String, Account), Fail> {
    if let Some(live) = session().as_ref().filter(|l| l.expires > Instant::now()) {
        return Ok((live.access_token.clone(), live.saved.account.clone()));
    }
    let saved = match session().take() {
        Some(live) => live.saved,
        None => store::load().ok_or_else(|| Fail::Refused("You're signed out.".into()))?,
    };
    match post("/auth/v1/token?grant_type=refresh_token", None, &json!({ "refresh_token": saved.refresh_token })) {
        Ok(tokens) => {
            let account = take_tokens(&tokens, saved.account.news)?;
            let token = session().as_ref().map(|l| l.access_token.clone()).unwrap_or_default();
            Ok((token, account))
        }
        Err(Fail::Offline(e)) => {
            // Keep the saved session for next time; nothing is live.
            *session() = Some(Live { access_token: String::new(), expires: Instant::now(), saved });
            Err(Fail::Offline(e))
        }
        Err(Fail::Refused(e)) => {
            store::delete();
            Err(Fail::Refused(e))
        }
    }
}

/// The account's row in `profiles` (news and sign-up date), merged into `account`.
fn with_profile(token: &str, mut account: Account) -> Result<Account, Fail> {
    let rows = get(&format!("/rest/v1/profiles?id=eq.{}&select=created_at,news", encode(&account.id)), token)?;
    let row = rows.get(0).ok_or_else(|| {
        Fail::Refused("Your account has no profile yet. The account table isn't set up on the sign-in service (run docs/supabase-setup.sql).".into())
    })?;
    account.news = row["news"].as_bool().unwrap_or(false);
    if let Some(d) = row["created_at"].as_str() {
        account.created_at = d.to_string();
    }
    Ok(account)
}

fn set_news_with(token: &str, account: &Account, news: bool) -> Result<(), Fail> {
    let (base, key) = config().ok_or_else(|| Fail::Refused("sign-in isn't set up".into()))?;
    let req = agent()
        .patch(format!("{base}/rest/v1/profiles?id=eq.{}", encode(&account.id)))
        .header("apikey", key)
        .header("Authorization", format!("Bearer {token}"))
        .header("Prefer", "return=representation");
    let rows = call(req, &json!({ "news": news }))?;
    if rows.as_array().is_some_and(|r| r.is_empty()) {
        return Err(Fail::Refused("the change wasn't saved: your profile row is missing".into()));
    }
    Ok(())
}

/// Save `account` as the live and stored copy.
fn remember(account: &Account) {
    if let Some(live) = session().as_mut() {
        live.saved.account = account.clone();
        let _ = store::save(&live.saved);
    }
}

// ---- Credential Manager --------------------------------------------------------------------

mod store {
    use super::{ENTRY, SERVICE, Saved};

    fn entry() -> Option<keyring::Entry> {
        keyring::Entry::new(SERVICE, ENTRY).ok()
    }

    pub fn save(saved: &Saved) -> Result<(), String> {
        let text = serde_json::to_string(saved).map_err(|e| e.to_string())?;
        entry()
            .ok_or("Windows Credential Manager isn't available")?
            .set_password(&text)
            .map_err(|e| format!("StudCraft couldn't save your sign-in in Windows Credential Manager: {e}"))
    }

    pub fn load() -> Option<Saved> {
        serde_json::from_str(&entry()?.get_password().ok()?).ok()
    }

    pub fn delete() {
        if let Some(e) = entry() {
            let _ = e.delete_credential();
        }
    }
}

// ---- Commands ------------------------------------------------------------------------------

/// Whether sign-in is built in, and who is signed in. Refreshes the session when online.
#[tauri::command(async)]
pub fn auth_status() -> AuthState {
    let configured = config().is_some();
    if !configured {
        return AuthState { configured, account: None, offline: false, ended: false };
    }
    let _one = busy();
    let had = session().is_some() || store::load().is_some();
    if !had {
        return AuthState { configured, account: None, offline: false, ended: false };
    }
    match access() {
        Ok((token, account)) => {
            let account = with_profile(&token, account.clone()).unwrap_or(account);
            remember(&account);
            AuthState { configured, account: Some(account), offline: false, ended: false }
        }
        Err(Fail::Offline(_)) => {
            let account = session().as_ref().map(|l| l.saved.account.clone());
            AuthState { configured, account, offline: true, ended: false }
        }
        Err(Fail::Refused(_)) => AuthState { configured, account: None, offline: false, ended: true },
    }
}

/// Sign in with Google in the browser; `news` is the "Send me news" choice.
#[tauri::command(async)]
pub fn auth_sign_in(news: bool) -> Result<Account, String> {
    let (base, _) = config().ok_or("Sign-in isn't set up in this copy of StudCraft.")?;
    if SIGNING_IN.swap(true, Ordering::SeqCst) {
        return Err("A sign-in is already waiting in your browser.".into());
    }
    CANCEL.store(false, Ordering::SeqCst);
    let result = sign_in(base, news);
    SIGNING_IN.store(false, Ordering::SeqCst);
    result
}

fn sign_in(base: &str, news: bool) -> Result<Account, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("StudCraft couldn't get ready for the browser: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let verifier = verifier()?;
    let url = authorize_url(base, &format!("http://127.0.0.1:{port}/callback"), &challenge(&verifier));
    crate::links::open_link(url)?;
    let (code, mut browser) = wait_for_code(&listener)?;
    let _one = busy();
    match finish(&code, &verifier, news) {
        Ok(account) => {
            answer(&mut browser, "200 OK", "You're signed in", "You can close this tab and go back to StudCraft.");
            Ok(account)
        }
        Err(e) => {
            // Nothing half-done is kept: the person signs in again.
            *session() = None;
            store::delete();
            answer(&mut browser, "200 OK", "Sign-in didn't finish", "Go back to StudCraft to see why.");
            Err(e.text())
        }
    }
}

/// Swap the code for a session, read the profile and save the news choice.
fn finish(code: &str, verifier: &str, news: bool) -> Result<Account, Fail> {
    let tokens = post("/auth/v1/token?grant_type=pkce", None, &json!({ "auth_code": code, "code_verifier": verifier }))?;
    let account = take_tokens(&tokens, news)?;
    let token = session().as_ref().map(|l| l.access_token.clone()).unwrap_or_default();
    // The news choice made on the sign-in screen is saved with the account (a returning person
    // keeps what they chose before unless they ticked it now).
    let mut account = with_profile(&token, account)?;
    if news && !account.news {
        set_news_with(&token, &account, true)?;
        account.news = true;
    }
    remember(&account);
    Ok(account)
}

/// Stop waiting for the browser.
#[tauri::command]
pub fn auth_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// Turn "Send me StudCraft news and updates" on or off.
#[tauri::command(async)]
pub fn auth_set_news(news: bool) -> Result<Account, String> {
    let _one = busy();
    let (token, mut account) = access().map_err(|e| match e {
        Fail::Offline(_) => "You're offline. Connect to the internet to change this.".to_string(),
        Fail::Refused(e) => e,
    })?;
    set_news_with(&token, &account, news).map_err(Fail::text)?;
    account.news = news;
    remember(&account);
    Ok(account)
}

/// Sign out on this computer: the saved session is deleted (and ended on the service when online).
#[tauri::command(async)]
pub fn auth_sign_out() {
    let _one = busy();
    if let Ok((token, _)) = access() {
        let _ = post("/auth/v1/logout?scope=local", Some(&token), &json!({}));
    }
    *session() = None;
    store::delete();
}

/// Delete the account on the service (its profile goes with it), then sign out here.
#[tauri::command(async)]
pub fn auth_delete_account() -> Result<(), String> {
    let _one = busy();
    let (token, _) = access().map_err(|e| match e {
        Fail::Offline(_) => "You're offline. Connect to the internet to delete your account.".to_string(),
        Fail::Refused(e) => e,
    })?;
    post("/rest/v1/rpc/delete_my_account", Some(&token), &json!({})).map_err(Fail::text)?;
    *session() = None;
    store::delete();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_challenge_matches_the_pkce_standard() {
        // RFC 7636, appendix B.
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let v = verifier().unwrap();
        assert_eq!(v.len(), 43);
        assert_ne!(v, verifier().unwrap());
    }

    #[test]
    fn the_browser_link_carries_the_return_address_and_challenge() {
        let url = authorize_url("https://abc.supabase.co", "http://127.0.0.1:5000/callback", "CH");
        assert_eq!(
            url,
            "https://abc.supabase.co/auth/v1/authorize?provider=google&redirect_to=http%3A%2F%2F127.0.0.1%3A5000%2Fcallback&code_challenge=CH&code_challenge_method=s256"
        );
    }

    #[test]
    fn the_callback_gives_the_code_or_the_reason() {
        assert_eq!(parse_callback("GET /callback?code=ab%2Dc HTTP/1.1\r\nHost: x\r\n\r\n"), Callback::Code("ab-c".into()));
        assert_eq!(
            parse_callback("GET /callback?error=access_denied&error_description=User+said+no HTTP/1.1\r\n"),
            Callback::Error("User said no".into())
        );
        assert_eq!(parse_callback("GET /favicon.ico HTTP/1.1\r\n"), Callback::Other);
        assert_eq!(parse_callback("GET /callback HTTP/1.1\r\n"), Callback::Error("the browser came back without a sign-in code".into()));
        assert_eq!(decode("100%"), "100%");
    }

    #[test]
    fn the_account_comes_from_the_service_answer() {
        let user = json!({ "id": "u1", "email": "a@b.c", "created_at": "2026-12-05T10:00:00Z", "user_metadata": { "full_name": "A B", "avatar_url": "https://img/x" } });
        let a = account_from(&user, true).ok().unwrap();
        assert_eq!(
            a,
            Account {
                id: "u1".into(),
                email: "a@b.c".into(),
                name: Some("A B".into()),
                picture: Some("https://img/x".into()),
                created_at: "2026-12-05T10:00:00Z".into(),
                news: true
            }
        );
        assert!(account_from(&json!({}), false).is_err());
    }
}
