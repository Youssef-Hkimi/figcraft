//! StudCraft's core: Roblox screens and checks (`roblox`), icons, user settings, and hiding through settings.

mod icon_library;
mod icons;
mod roblox;
mod user;

use studcraft_core::Settings;

#[test]
fn hiding_at_runtime_adds_once_and_showing_never_beats_a_broader_entry() {
    let mut s = Settings::parse(r#"hidden = ["board"]"#).unwrap_or_default();
    s.set_hidden("proto", true);
    s.set_hidden("proto", true);
    assert_eq!(s.hidden.iter().filter(|h| *h == "proto").count(), 1);
    assert!(!s.is_enabled("proto.present"));
    s.set_hidden("board.grid", false);
    assert!(!s.is_enabled("board.grid"), "board still hides it");
    s.set_hidden("proto", false);
    assert!(s.is_enabled("proto.present"));
}

#[test]
fn the_shipped_settings_hide_the_non_roblox_features() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../studcraft.toml");
    let s = Settings::parse(&std::fs::read_to_string(path).unwrap_or_default()).unwrap_or_default();
    assert!(s.roblox, "the shipped settings turn Roblox mode on");
    for id in ["proto.present", "collab.join", "file.newBoard", "effect.layerBlur", "effect.backgroundBlur", "effect.glass", "layer.blend"] {
        assert!(!s.is_enabled(id), "{id} is hidden in Roblox mode");
    }
    for id in ["file.save", "effect.dropShadow", "studcraft.export.roblox"] {
        assert!(s.is_enabled(id), "{id} stays");
    }
}
