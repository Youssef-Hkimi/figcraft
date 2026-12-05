//! The built-in icon library: the shipped catalog is whole, search finds icons by words with few
//! results, and each project's icon choice (my packs, built-in or both) behaves.

use std::path::{Path, PathBuf};

use studcraft_core::icon_library::{self, Library};
use studcraft_core::icons::{self, Kind, Source};

fn scratch(name: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("studcraft-library-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("money")).map(|()| dir)
}

/// A small library: three icons, one with an id that isn't a plain `<pack>/<icon>`.
fn small(name: &str) -> Result<Library, String> {
    let dir = scratch(name).map_err(|e| e.to_string())?;
    let catalog = r#"{"version":1,"name":"StudCraft built-in","packs":[{"id":"money","name":"Coins and Money","category":"Currency","count":3}],
      "icons":[
        {"id":"money/coin-gold-01","name":"Coin Gold 01","pack":"Coins and Money","category":"Currency","tags":["coin","gold"],"size":"512x512","format":"png"},
        {"id":"money/x-button","name":"X Button","pack":"Coins and Money","category":"Currency","tags":["x","button"],"size":"256x256","format":"png"},
        {"id":"money/settings-gear","name":"Gear","pack":"Coins and Money","category":"Currency","tags":["gear"],"size":"24x24","format":"svg"},
        {"id":"../escape","name":"Escape","pack":"Coins and Money","category":"Currency","tags":["coin"],"size":null,"format":"png"}
      ]}"#;
    std::fs::write(dir.join("catalog.json"), catalog).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("money").join("coin-gold-01.png"), b"png").map_err(|e| e.to_string())?;
    Library::load(&dir)
}

#[test]
fn search_finds_icons_by_words_plurals_and_synonyms() {
    let lib = small("search").expect("library");
    assert_eq!(lib.icons.len(), 3, "an id that could leave the folder is dropped");
    let names = |q: &str| lib.search(q, 10).0.iter().map(|e| e.name.clone()).collect::<Vec<_>>();
    assert_eq!(names("coin"), ["Coin Gold 01"]);
    assert_eq!(names("Coins"), ["Coin Gold 01"], "a plural finds the singular");
    assert_eq!(names("gold coin"), ["Coin Gold 01"]);
    assert_eq!(names("close"), ["X Button"], "close finds an X");
    assert_eq!(names("settings"), ["Gear"]);
    assert!(names("dragon").is_empty());
    assert_eq!(lib.search("", 10).1, 0, "an empty query lists nothing");
    let (some, count) = lib.search("currency", 1);
    assert_eq!((some.len(), count), (1, 3), "the limit keeps the answer short and says how many matched");
}

#[test]
fn files_come_only_from_the_catalog() {
    let lib = small("files").expect("library");
    let (path, kind) = lib.file("money/coin-gold-01").expect("file");
    assert_eq!(kind, Kind::Png);
    assert!(path.starts_with(lib.dir()) && path.is_file());
    assert!(lib.file("../escape").is_none());
    assert!(lib.file("money/nothing").is_none());
}

#[test]
fn the_shipped_library_is_whole() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../icon-library");
    let lib = Library::load(&dir).expect("the shipped catalog loads");
    assert!(lib.icons.len() > 2000, "{} icons", lib.icons.len());
    let categories = ["General", "Currency", "Cursors", "Keyboard and controls"];
    for e in &lib.icons {
        assert!(categories.contains(&e.category.as_str()), "{}: {}", e.id, e.category);
        assert!(!e.tags.is_empty() && e.size.is_some(), "{} has tags and a size", e.id);
        let (path, _) = lib.file(&e.id).expect("in the catalog");
        let len = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        assert!(len > 0 && len <= icons::MAX_ICON_BYTES, "{} is a real, small file", path.display());
    }
    assert_eq!(lib.packs.iter().map(|p| p.count).sum::<usize>(), lib.icons.len());
    for q in ["coin", "settings", "close", "cursor", "keyboard"] {
        let (found, count) = lib.search(q, 8);
        assert!(!found.is_empty() && count >= found.len(), "`{q}` finds icons");
    }
    assert!(lib.search("coin", 8).0.iter().all(|e| e.tags.iter().any(|t| t.starts_with("coin")) || e.name.to_lowercase().contains("coin")));
}

#[test]
fn the_library_is_found_and_kept_once() {
    let lib = icon_library::set_dir(small("found").expect("library").dir()).expect("set");
    let again = icon_library::library().expect("library");
    assert_eq!(again.icons.len(), lib.icons.len());
}

#[test]
fn a_project_chooses_where_its_icons_come_from() {
    assert_eq!(Source::stored(None), None, "nobody chose yet");
    assert_eq!(Source::in_use(None), Source::Both, "until then: the person's packs first, then built-in");
    assert_eq!(Source::stored(Some("builtin")), Some(Source::Builtin));
    assert_eq!(Source::stored(Some("emoji")), None);
    assert_eq!(Source::Mine.with_builtin(true), Source::Both);
    assert_eq!(Source::Both.with_builtin(false), Source::Mine);
    assert_eq!(Source::Builtin.with_builtin(false), Source::Mine);
    assert_eq!(Source::Builtin.with_mine(), Source::Both);
    assert!(Source::Both.uses_mine() && Source::Both.uses_builtin());
    assert!(!Source::Mine.uses_builtin() && !Source::Builtin.uses_mine());
    assert!(icons::ASK.contains("own icon pack") && icons::ASK.contains("built-in icons"));
}

#[test]
fn a_persons_pack_never_takes_the_builtin_id() {
    let root = scratch("root").expect("scratch");
    let pack = icons::create(&root, "Builtin").expect("pack");
    assert_ne!(pack.id, icon_library::ID);
}
