//! The Settings window's file: changes are kept, survive a restart, and bad input never breaks it.

use std::path::PathBuf;

use serde_json::json;
use studcraft_core::UserSettings;
use studcraft_core::user::Theme;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studcraft-user-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("settings.json")
}

#[test]
fn a_change_is_kept_and_survives_a_restart() {
    let path = scratch("restart");
    let mut s = UserSettings::load(&path);
    assert_eq!(s, UserSettings::default(), "no file yet: the defaults");
    s.patch(&json!({ "theme": "light", "autosave": true, "exportFolder": "D:/Exports" })).unwrap();
    s.save(&path).unwrap();
    let again = UserSettings::load(&path);
    assert_eq!(again, s);
    assert_eq!(again.theme, Theme::Light);
}

#[test]
fn an_unknown_setting_or_a_wrong_value_changes_nothing() {
    let mut s = UserSettings::default();
    let before = s.clone();
    let typo = s.patch(&json!({ "autosave": true, "autosaev": true })).unwrap_err();
    assert!(typo.contains("autosaev"), "the error names the key: {typo}");
    assert!(s.patch(&json!({ "theme": "purple" })).is_err());
    assert!(s.patch(&json!({ "autosave": "yes" })).is_err());
    assert_eq!(s, before);
}

#[test]
fn a_broken_file_gives_the_defaults() {
    let path = scratch("broken");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(UserSettings::load(&path), UserSettings::default());
}

#[test]
fn a_file_from_another_version_keeps_what_it_knows() {
    let path = scratch("versions");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, r#"{ "theme": "system", "aSettingFromLater": 3 }"#).unwrap();
    let s = UserSettings::load(&path);
    assert_eq!(s.theme, Theme::System);
    assert_eq!(s.auto_update, UserSettings::default().auto_update, "a missing key takes its default");
}
