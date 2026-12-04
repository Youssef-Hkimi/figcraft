//! StudCraft's own files and words: new files save as `.studcraft` with StudCraft's header, old
//! `.figcraft` files open and are saved as `.studcraft` from then on, and what the engine says
//! (labels, errors) never names FigCraft.

use std::path::{Path, PathBuf};

use serde_json::json;
use studcraft_bridge::Bridge;
use studcraft_core::format;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("studcraft-branding-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn header_of(path: &Path) -> Option<format::Header> {
    let bytes = std::fs::read(path).unwrap();
    format::parse_header(&figcraft_format::app_format::read_header(&bytes, format::HEADER_MEMBER)?)
}

/// The active file's path, as the engine lists the open files.
fn active_path(b: &mut Bridge) -> String {
    let list = b.run("doc.list", &json!({})).unwrap();
    let docs = list.as_array().or_else(|| list["docs"].as_array()).cloned().unwrap_or_default();
    let active = docs.iter().find(|d| d["active"] == json!(true)).or(docs.first()).cloned().unwrap_or_default();
    active["path"].as_str().unwrap_or_default().to_owned()
}

/// A new file in a temporary folder, saved as `<name>.studcraft`, with one rectangle.
fn saved_file(b: &mut Bridge, dir: &Path, name: &str) -> PathBuf {
    b.run("file.new", &json!({})).unwrap();
    b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 40 })).unwrap();
    // No extension given: the engine adds StudCraft's.
    b.run("file.saveAs", &json!({ "path": dir.join(name).to_string_lossy() })).unwrap();
    dir.join(format!("{name}.studcraft"))
}

#[test]
fn a_new_file_saves_as_a_studcraft_file_with_its_header_and_opens_again() {
    let mut b = Bridge::new();
    b.run("file.new", &json!({})).unwrap();
    assert!(b.save_name().ends_with(".studcraft"), "Save as suggests {}", b.save_name());

    let dir = temp_dir("new");
    let path = saved_file(&mut b, &dir, "Shop");
    assert!(path.exists(), "saved as {}", path.display());
    assert_eq!(header_of(&path), Some(format::Header { format: "studcraft".into(), version: format::VERSION }));
    assert!(active_path(&mut b).ends_with("Shop.studcraft"), "{}", active_path(&mut b));

    let layers = b.layers(0).len();
    b.run("file.close", &json!({})).unwrap();
    b.open_path(&path.to_string_lossy()).unwrap();
    assert_eq!(b.layers(0).len(), layers, "the saved layers come back");
}

#[test]
fn an_old_figcraft_file_opens_and_is_saved_as_a_studcraft_file_beside_it() {
    let mut b = Bridge::new();
    let dir = temp_dir("old");
    // An old file: the repository's shop example as it was saved before StudCraft had its own files.
    let shop = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/studcraft/examples/shop.studcraft");
    let old = dir.join("Old.figcraft");
    std::fs::copy(shop, &old).unwrap();
    let before = std::fs::read(&old).unwrap();

    b.open_path(&old.to_string_lossy()).unwrap();
    b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 40 })).unwrap();
    b.run("file.save", &json!({})).unwrap();
    let new = dir.join("Old.studcraft");
    assert!(new.exists(), "saved beside it as a StudCraft file");
    assert_eq!(header_of(&new).map(|h| h.version), Some(format::VERSION));
    assert_eq!(std::fs::read(&old).unwrap(), before, "the old file is left as it was");
    assert!(active_path(&mut b).ends_with("Old.studcraft"), "from then on the file is the new one");
    assert!(!b.take_ui_requests().iter().any(|r| r.kind == "dialog.saveAs"), "nothing asked");
    // Recent files name StudCraft files by their name alone, old ones too.
    let recent = b.recent_files().unwrap();
    let names: Vec<&str> = recent["files"].as_array().unwrap().iter().filter_map(|f| f["name"].as_str()).collect();
    assert!(names.contains(&"Old") && !names.iter().any(|n| n.contains(".figcraft") || n.contains(".studcraft")), "{names:?}");
    assert_eq!(names.iter().filter(|n| **n == "Old").count(), 1, "the old file is listed once, as the new one: {names:?}");

    // Another old file whose StudCraft name is taken: nothing is written over, Save as is asked.
    let other = dir.join("Taken.figcraft");
    std::fs::copy(shop, &other).unwrap();
    std::fs::write(dir.join("Taken.studcraft"), b"someone's file").unwrap();
    b.open_path(&other.to_string_lossy()).unwrap();
    b.run("node.create", &json!({ "type": "rectangle", "x": 0, "y": 0, "width": 40, "height": 40 })).unwrap();
    assert!(b.run("file.save", &json!({})).is_err(), "not saved");
    assert!(b.take_ui_requests().iter().any(|r| r.kind == "dialog.saveAs"), "Save as is asked");
    assert_eq!(std::fs::read(dir.join("Taken.studcraft")).unwrap(), b"someone's file");
}

#[test]
fn what_the_engine_says_names_studcraft_never_figcraft() {
    let mut b = Bridge::new();
    b.run("file.new", &json!({})).unwrap();

    // The Actions palette: every row, and a search for the About item.
    for sec in b.actions("", "all").iter().chain(b.actions("about", "all").iter()) {
        for row in &sec.rows {
            assert!(!row.label.to_lowercase().contains("figcraft"), "palette row {:?}", row.label);
        }
    }
    let about: Vec<String> = b.actions("about", "all").iter().flat_map(|s| s.rows.iter().map(|r| r.label.clone())).collect();
    assert!(about.iter().any(|l| l == "About StudCraft"), "{about:?}");

    // About asks the interface for its About view; Import for its file dialog.
    b.run_action("command:help.about").unwrap();
    assert!(b.take_ui_requests().iter().any(|r| r.kind == "dialog.about"));
    b.run_action("command:file.import").unwrap();
    assert!(b.take_ui_requests().iter().any(|r| r.kind == "dialog.import"));

    // An engine error that names FigCraft is said with StudCraft's name.
    let e = b.run("collab.report", &json!({ "reason": "test" })).unwrap_err();
    assert!(e.contains("StudCraft") && !e.to_lowercase().contains("figcraft"), "{e}");
}
