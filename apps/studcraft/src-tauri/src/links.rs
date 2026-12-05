//! Opens StudCraft's own web pages (About → Website, Support, Privacy policy) in the default
//! browser. Only plain `https://` addresses are accepted.

use std::process::Command;

/// Whether `url` is a plain https address that is safe to hand to Windows.
fn allowed(url: &str) -> bool {
    url.starts_with("https://")
        && url.len() <= 2048
        && url.len() > "https://".len()
        && !url.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '^' | '|' | '`'))
}

/// Open a web page in the default browser.
#[tauri::command(async)]
pub fn open_link(url: String) -> Result<(), String> {
    if !allowed(&url) {
        return Err("that link can't be opened".into());
    }
    Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn().map(|_| ()).map_err(|e| format!("the browser didn't open: {e}"))
}

#[cfg(test)]
mod tests {
    use super::allowed;

    #[test]
    fn only_plain_https_links_open() {
        assert!(allowed("https://studcraft.example/support"));
        assert!(!allowed("http://studcraft.example"));
        assert!(!allowed("file:///C:/Windows"));
        assert!(!allowed("https://"));
        assert!(!allowed("https://a.example/\" & calc"));
        assert!(!allowed("https://a.example/x y"));
    }
}
