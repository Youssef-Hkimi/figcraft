//! Roblox mode: device placement, the limit and warning checks, and hiding through settings.

mod icons;
mod user;

use studcraft_core::Settings;
use studcraft_core::roblox::{self, Finding, Item, MIN_TAP, Rect, Rule, Severity};

const W: f64 = 1920.0;
const H: f64 = 1080.0;

fn dev(id: &str) -> &'static roblox::Device {
    // Every id used here exists; a typo would show as a wrong device in the asserts.
    roblox::device(id).unwrap_or(&roblox::DEVICES[0])
}

fn root() -> Item {
    Item { id: 1, name: "Screen".into(), rect: Rect::new(0.0, 0.0, W, H), depth: 0, clickable: false, text: None }
}

fn item(id: u64, name: &str, rect: Rect, depth: usize) -> Item {
    Item { id, name: name.into(), rect, depth, clickable: name.ends_with("Button"), text: None }
}

fn text(id: u64, size: f64) -> Item {
    Item { id, name: "Label".into(), rect: Rect::new(800.0, 500.0, 300.0, size * 1.2), depth: 1, clickable: false, text: Some(size) }
}

fn run(device: &str, items: &[Item]) -> Vec<Finding> {
    roblox::check(dev(device), W, H, items).1
}

fn has(f: &[Finding], rule: Rule, node: u64) -> bool {
    f.iter().any(|x| x.rule == rule && x.node == node)
}

#[test]
fn the_root_fits_inside_the_gui_area_on_every_device_and_never_grows() {
    for d in roblox::DEVICES {
        for (w, h) in [(W, H), (600.0, 400.0), (3000.0, 900.0), (400.0, 1200.0)] {
            let p = roblox::place(d, w, h);
            assert!(p.area.contains(&p.root), "{} {w}x{h}: root inside the area", d.id);
            assert!(p.scale <= 1.0 && p.scale > 0.0);
            assert!(((p.root.w / p.root.h) - w / h).abs() < 1e-9, "aspect kept");
        }
    }
    assert!(roblox::place(dev("phone"), W, H).scale < roblox::place(dev("pc"), W, H).scale, "a phone shows a 1080p design smaller");
}

#[test]
fn a_button_too_small_for_a_finger_fails_on_touch_screens_only_and_the_fix_size_passes() {
    let small = [root(), item(2, "BuyButton", Rect::new(800.0, 500.0, 200.0, 80.0), 1)];
    let phone = run("phone", &small);
    assert!(phone.iter().any(|f| f.rule == Rule::TapSize && f.severity == Severity::Fail && f.node == 2));
    assert!(!has(&run("pc", &small), Rule::TapSize, 2) && !has(&run("console", &small), Rule::TapSize, 2));
    // The size the fix asks for is enough.
    let need = (MIN_TAP / roblox::place(dev("phone"), W, H).scale).ceil();
    let big = [root(), item(2, "BuyButton", Rect::new(800.0, 500.0, need, need), 1)];
    assert!(!has(&run("phone", &big), Rule::TapSize, 2));
    // Only buttons are tap targets.
    let label = [root(), item(3, "Title", Rect::new(800.0, 500.0, 200.0, 20.0), 1)];
    assert!(!has(&run("phone", &label), Rule::TapSize, 3));
}

#[test]
fn small_text_fails_where_it_is_too_small_to_read_and_huge_text_only_warns() {
    let body = [root(), text(2, 16.0)];
    assert!(has(&run("console", &body), Rule::TextSize, 2), "a TV is read from the sofa");
    assert!(!has(&run("pc", &body), Rule::TextSize, 2));
    let huge = [root(), text(3, 400.0)];
    let pc = run("pc", &huge);
    assert!(pc.iter().any(|f| f.rule == Rule::TextMax && f.severity == Severity::Warn));
    assert!(!pc.iter().any(|f| f.severity == Severity::Fail));
}

#[test]
fn a_layer_past_its_screen_fails_the_safe_area_once_with_its_children() {
    let items = [
        root(),
        item(2, "Panel", Rect::new(-200.0, 100.0, 600.0, 400.0), 1),
        item(3, "CloseButton", Rect::new(-180.0, 120.0, 150.0, 150.0), 2),
        item(4, "Inside", Rect::new(1000.0, 500.0, 100.0, 100.0), 1),
    ];
    let pc = run("pc", &items);
    assert!(has(&pc, Rule::SafeArea, 2));
    assert!(!has(&pc, Rule::SafeArea, 3), "the child goes with its parent");
    assert!(!has(&pc, Rule::SafeArea, 4), "a later sibling is checked on its own");
    assert!(has(&run("console", &items), Rule::TvEdge, 2), "a TV reports the TV edge instead");
}

#[test]
fn a_wide_screen_reaches_the_tv_edge_on_console_but_fits_on_pc() {
    let (w, h) = (2400.0, 1000.0);
    let items = [Item { rect: Rect::new(0.0, 0.0, w, h), ..root() }];
    assert!(roblox::check(dev("console"), w, h, &items).1.iter().any(|f| f.rule == Rule::TvEdge && f.node == 1));
    assert!(roblox::check(dev("pc"), w, h, &items).1.is_empty());
}

#[test]
fn a_button_in_the_jump_corner_warns_on_the_phone_only() {
    // A wide screen: a 16:9 one is pillarboxed on a phone and never reaches the controls.
    let (w, h) = (2400.0, 1000.0);
    let screen = Item { rect: Rect::new(0.0, 0.0, w, h), ..root() };
    let at = |x: f64, y: f64| [screen.clone(), item(2, "ShopButton", Rect::new(x, y, 240.0, 240.0), 1)];
    let corner = at(w - 260.0, h - 260.0);
    let phone = roblox::check(dev("phone"), w, h, &corner).1;
    assert!(phone.iter().any(|f| f.rule == Rule::Controls && f.severity == Severity::Warn && f.node == 2));
    assert!(!has(&roblox::check(dev("pc"), w, h, &corner).1, Rule::Controls, 2));
    assert!(!has(&roblox::check(dev("phone"), w, h, &at(1000.0, 300.0)).1, Rule::Controls, 2));
}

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
