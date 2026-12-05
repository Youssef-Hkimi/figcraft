//! Icon packs: importing keeps only icons, names stay unique, search and per-project switches work,
//! and nothing reaches outside the packs' folder.

use std::path::PathBuf;

use studcraft_core::icons::{self, Kind};

fn scratch(name: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("studcraft-icons-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map(|()| dir)
}

const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/></svg>"#;

#[test]
fn a_folder_import_keeps_only_icons_and_finds_nested_ones() {
    let source = scratch("source").unwrap();
    std::fs::write(source.join("coin.svg"), SVG).unwrap();
    std::fs::write(source.join("readme.txt"), "not an icon").unwrap();
    std::fs::write(source.join("._coin.svg"), "mac junk").unwrap();
    std::fs::create_dir_all(source.join("ui")).unwrap();
    std::fs::write(source.join("ui").join("shop-cart.svg"), SVG).unwrap();
    std::fs::write(source.join("ui").join("coin.svg"), SVG).unwrap();
    let root = scratch("root-folder").unwrap();
    let pack = icons::import(&root, "  Game UI  ", &[source]).unwrap();
    assert_eq!(pack.name, "Game UI");
    assert_eq!(pack.icons, ["coin", "coin 2", "shop-cart"], "a taken name gets a number; the text file is left out");
    assert_eq!(icons::packs(&root).len(), 1);
    assert!(matches!(icons::file(&root, &pack.id, "shop-cart"), Ok((_, Kind::Svg))));
}

#[test]
fn nothing_to_import_keeps_no_empty_pack() {
    let source = scratch("empty-source").unwrap();
    std::fs::write(source.join("notes.txt"), "x").unwrap();
    let root = scratch("root-empty").unwrap();
    assert!(icons::import(&root, "Empty", &[source]).is_err());
    assert!(icons::packs(&root).is_empty());
}

#[test]
fn rename_delete_and_paths_stay_inside_the_packs_folder() {
    let root = scratch("root-manage").unwrap();
    let pack = icons::create(&root, "Shop").unwrap();
    assert!(icons::add(&root, &pack.id, "gem.svg", SVG).unwrap());
    assert!(!icons::add(&root, &pack.id, "virus.exe", b"MZ").unwrap(), "only SVG and PNG");
    assert_eq!(icons::rename(&root, &pack.id, "Shop icons").unwrap().name, "Shop icons");
    assert!(icons::file(&root, &pack.id, "../pack").is_err());
    assert!(icons::file(&root, "..", "gem").is_err());
    assert!(icons::delete(&root, "../..").is_err());
    let second = icons::create(&root, "Shop").unwrap();
    assert_ne!(second.id, pack.id, "the same name makes a new id");
    icons::delete(&root, &pack.id).unwrap();
    assert_eq!(icons::packs(&root).iter().map(|p| p.id.clone()).collect::<Vec<_>>(), [second.id]);
}

#[test]
fn search_matches_every_word_and_projects_turn_packs_off() {
    let root = scratch("root-search").unwrap();
    let pack = icons::create(&root, "UI").unwrap();
    for name in ["shop-cart.svg", "cart.svg", "shop_bag.svg"] {
        icons::add(&root, &pack.id, name, SVG).unwrap();
    }
    let packs = icons::packs(&root);
    let names = |q: &str| icons::search(&packs, q, 10).into_iter().map(|(_, n)| n.to_owned()).collect::<Vec<_>>();
    assert_eq!(names("cart"), ["cart", "shop-cart"]);
    assert_eq!(names("SHOP bag"), ["shop_bag"]);
    let off = icons::store_off(None, "ui", false);
    assert_eq!(icons::off(off.as_deref()), ["ui"]);
    assert_eq!(icons::store_off(off.as_deref(), "ui", true), None, "back on: nothing stored");
}
