// The sign-in service's address and publishable key come from `apps/studcraft/.env.local`
// (git-ignored, never committed) or from the same-named environment variables. Without them the
// app is built with sign-in turned off and shows nothing about accounts.

const KEYS: [&str; 2] = ["STUDCRAFT_SUPABASE_URL", "STUDCRAFT_SUPABASE_KEY"];

fn main() {
    println!("cargo:rerun-if-changed=../.env.local");
    let file = std::fs::read_to_string("../.env.local").unwrap_or_default();
    for key in KEYS {
        println!("cargo:rerun-if-env-changed={key}");
        let from_file =
            file.lines().filter_map(|l| l.trim().split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().trim_matches('"').to_string());
        if let Some(value) = std::env::var(key).ok().or(from_file).filter(|v| !v.is_empty()) {
            println!("cargo:rustc-env={key}={value}");
        }
    }
    tauri_build::build();
}
