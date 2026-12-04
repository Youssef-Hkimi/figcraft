//! studcraft-sections integration tests (one binary per crate). The commands' document side is
//! tested through the engine (`crates/engine/src/studcraft.rs`).

use studcraft_sections::connections;

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("studcraft-sections-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn agents_switch_starts_off_and_keeps_other_keys() {
    let dir = scratch("switch");
    let file = dir.join("connections.json");
    assert!(!connections::agents_on_in(&file), "no file: agents stay out");
    connections::set_agents_in(&file, true).expect("on");
    assert!(connections::agents_on_in(&file));
    std::fs::write(&file, r#"{"agents": true, "later": 1}"#).expect("write");
    connections::set_agents_in(&file, false).expect("off");
    assert!(!connections::agents_on_in(&file));
    assert!(std::fs::read_to_string(&file).expect("read").contains("later"), "other keys survive");
    std::fs::write(&file, "not json").expect("write");
    assert!(!connections::agents_on_in(&file), "a broken file is off, not a crash");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn agent_setup_lines_name_the_cli() {
    let cli = std::path::Path::new(r"C:\Apps\StudCraft\figcraft-cli.exe");
    assert!(connections::claude_command(cli).contains("figcraft-cli.exe"));
    let toml = connections::codex_config(cli);
    assert!(toml.contains("C:/Apps/StudCraft/figcraft-cli.exe") && !toml.contains('\\'), "backslashes would need escaping in TOML");
    assert_eq!(connections::mcp_config(cli)["mcpServers"]["studcraft"]["args"][0], "mcp");
}

#[test]
fn unknown_section_is_refused() {
    assert!(studcraft_sections::open("settings").is_err());
}
