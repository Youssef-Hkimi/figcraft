//! The Roblox export: layer tree → instance tree, and the Luau and JSON writers.
// Test helpers unwrap like the tests do (clippy only exempts `#[test]` functions themselves).
#![allow(clippy::unwrap_used)]

use figcraft_color::{Color, ColorStop, Gradient, GradientKind, ImageScaleMode, Paint};
use figcraft_doc::{
    AutoLayout, Constraints, Document, Effect, EffectKind, HConstraint, LayoutMode, MainAlign, NodeId, NodeKind, Shadow, TextData, VConstraint,
};
use serde_json::{Value, json};
use studcraft_export::commands::roblox;
use studcraft_export::tree::{Inst, Prop};
use studcraft_export::{Options, export, luau};

fn doc_with_root(w: f64, h: f64) -> (Document, NodeId) {
    let mut d = Document::new("t");
    let page = d.first_page().unwrap();
    let root = d.create(page, NodeKind::Frame, "Shop", 100.0, 50.0, w, h).unwrap();
    (d, root)
}

fn frame(d: &mut Document, parent: NodeId, name: &str, x: f64, y: f64, w: f64, h: f64) -> NodeId {
    d.create(parent, NodeKind::Frame, name, x, y, w, h).unwrap()
}

fn text(d: &mut Document, parent: NodeId, name: &str, chars: &str, size: f64) -> NodeId {
    let mut t = TextData::new(chars);
    t.style.font_size = size;
    t.style.font_family = "Fredoka".into();
    t.style.font_style = "SemiBold".into();
    d.create(parent, NodeKind::Text(t.into()), name, 10.0, 10.0, 120.0, size * 1.2).unwrap()
}

fn run(d: &Document, root: NodeId) -> (Inst, Vec<String>) {
    let out = export(d, root, &Options::default()).unwrap();
    (out.gui, out.warnings)
}

fn udim2(i: &Inst, key: &str) -> (f64, f64, f64, f64) {
    match i.get(key) {
        Some(Prop::UDim2(a, b, c, e)) => Some((*a, *b, *c, *e)),
        _ => None,
    }
    .unwrap()
}

fn find<'a>(gui: &'a Inst, name: &str) -> &'a Inst {
    gui.walk().into_iter().find(|i| i.name == name).unwrap()
}

#[test]
fn a_frame_that_isnt_a_screen_becomes_one_centred_panel_that_keeps_its_shape() {
    let (d, root) = doc_with_root(800.0, 500.0);
    let (gui, _) = run(&d, root);
    assert_eq!(gui.class, "ScreenGui");
    assert_eq!(gui.name, "ShopGui");
    let shop = gui.child("Shop").unwrap();
    assert_eq!(shop.get("AnchorPoint"), Some(&Prop::Vector2(0.5, 0.5)));
    let Some(Prop::Num(ratio)) = shop.child_of_class("UIAspectRatioConstraint").unwrap().get("AspectRatio") else { panic!() };
    assert!((ratio - 800.0 / 500.0).abs() < 1e-3);
    // Never larger than designed.
    assert_eq!(shop.child_of_class("UISizeConstraint").unwrap().get("MaxSize"), Some(&Prop::Vector2(800.0, 500.0)));
}

#[test]
fn a_screen_frame_becomes_the_whole_screen_and_draws_nothing_itself() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    d.get_mut(root).unwrap().fills = vec![Paint::solid(Color::WHITE)];
    let (gui, warnings) = run(&d, root);
    let shop = gui.child("Shop").unwrap();
    assert_eq!(udim2(shop, "Size"), (1.0, 0.0, 1.0, 0.0), "fills the ScreenGui");
    assert!(shop.get("Position").is_none() && shop.get("AnchorPoint").is_none());
    assert!(shop.child_of_class("UIAspectRatioConstraint").is_none() && shop.child_of_class("UISizeConstraint").is_none());
    assert_eq!(shop.get("BackgroundTransparency"), Some(&Prop::Num(1.0)), "it would cover the game");
    assert!(warnings.iter().any(|w| w.contains("backdrop")), "and the person is told");
}

fn constraints(d: &mut Document, id: NodeId, h: HConstraint, v: VConstraint) {
    d.get_mut(id).unwrap().constraints = Constraints { horizontal: h, vertical: v };
}

#[test]
fn children_are_placed_in_scale_inside_their_parent() {
    let (mut d, root) = doc_with_root(800.0, 400.0);
    let card = frame(&mut d, root, "Card", 200.0, 100.0, 400.0, 200.0);
    frame(&mut d, card, "Inner", 100.0, 50.0, 200.0, 100.0);
    let (gui, _) = run(&d, root);
    let (xs, xo, ys, yo) = udim2(find(&gui, "Card"), "Position");
    assert_eq!((xo, yo), (0.0, 0.0), "no pixel offsets, so it scales with the screen");
    assert!((xs - 0.25).abs() < 1e-6 && (ys - 0.25).abs() < 1e-6);
    // The grandchild is relative to its own parent, not the root.
    let (ixs, _, iys, _) = udim2(find(&gui, "Inner"), "Position");
    let (iws, _, ihs, _) = udim2(find(&gui, "Inner"), "Size");
    assert!((ixs - 0.25).abs() < 1e-6 && (iys - 0.25).abs() < 1e-6);
    assert!(ixs + iws <= 1.0 && iys + ihs <= 1.0, "inside its parent");
}

#[test]
fn a_scale_layer_on_a_screen_is_anchored_to_the_side_it_sits_nearest() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    let card = frame(&mut d, root, "Card", 480.0, 270.0, 960.0, 540.0);
    constraints(&mut d, card, HConstraint::Scale, VConstraint::Scale);
    let side = frame(&mut d, root, "Side", 1800.0, 40.0, 100.0, 100.0);
    constraints(&mut d, side, HConstraint::Scale, VConstraint::Scale);
    let (gui, _) = run(&d, root);
    assert_eq!(find(&gui, "Card").get("AnchorPoint"), Some(&Prop::Vector2(0.5, 0.5)));
    assert_eq!(udim2(find(&gui, "Card"), "Position"), (0.5, 0.0, 0.5, 0.0));
    assert_eq!(udim2(find(&gui, "Card"), "Size"), (0.5, 0.0, 0.5, 0.0));
    assert_eq!(find(&gui, "Side").get("AnchorPoint"), Some(&Prop::Vector2(1.0, 0.0)), "top right");
}

#[test]
fn top_level_constraints_choose_scale_or_pixels_and_limits_become_roblox_constraints() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    let fixed = frame(&mut d, root, "Coins", 1500.0, 40.0, 380.0, 70.0);
    constraints(&mut d, fixed, HConstraint::Right, VConstraint::Top);
    let bar = frame(&mut d, root, "Bar", 100.0, 980.0, 1720.0, 60.0);
    constraints(&mut d, bar, HConstraint::LeftRight, VConstraint::Bottom);
    let shop = frame(&mut d, root, "Store", 210.0, 90.0, 1500.0, 900.0);
    constraints(&mut d, shop, HConstraint::Scale, VConstraint::Scale);
    {
        let n = d.get_mut(shop).unwrap();
        n.child_layout.max_w = Some(1100.0);
        n.child_layout.max_h = Some(800.0);
        n.constrain_proportions = true;
    }
    let buy = frame(&mut d, shop, "BuyButton", 300.0, 800.0, 200.0, 60.0);
    {
        let n = d.get_mut(buy).unwrap();
        n.child_layout.min_w = Some(44.0);
        n.child_layout.min_h = Some(44.0);
    }
    let (gui, _) = run(&d, root);
    let coins = find(&gui, "Coins");
    assert_eq!(coins.get("AnchorPoint"), Some(&Prop::Vector2(1.0, 0.0)));
    assert_eq!(udim2(coins, "Position"), (1.0, -40.0, 0.0, 40.0), "kept 40 px from the right");
    assert_eq!(udim2(coins, "Size"), (0.0, 380.0, 0.0, 70.0), "pixels");
    assert_eq!(udim2(find(&gui, "Bar"), "Size"), (1.0, -200.0, 0.0, 60.0), "stretches between both sides");
    let s = find(&gui, "Store");
    assert_eq!(s.child("SizeLimit").unwrap().get("MaxSize"), Some(&Prop::Vector2(1100.0, 800.0)));
    let aspect = s.child("AspectRatio").unwrap();
    assert_eq!(aspect.get("AspectType"), Some(&Prop::Enum("AspectType", "FitWithinMaxSize")));
    assert!(matches!(aspect.get("AspectRatio"), Some(Prop::Num(r)) if (r - 1500.0 / 900.0).abs() < 1e-3));
    let b = find(&gui, "BuyButton");
    assert_eq!(b.child("SizeLimit").unwrap().get("MinSize"), Some(&Prop::Vector2(44.0, 44.0)));
    assert_eq!(b.get("AnchorPoint"), Some(&Prop::Vector2(0.5, 0.5)), "a limited layer keeps its centre");
}

/// Where Roblox puts a top-level instance on a screen area: Position, Size, AnchorPoint, then
/// its size and aspect-ratio constraints.
fn roblox_place(i: &Inst, area: studcraft_core::roblox::Rect) -> (f64, f64, f64, f64) {
    let (pxs, pxo, pys, pyo) = udim2(i, "Position");
    let (sxs, sxo, sys, syo) = udim2(i, "Size");
    let (ax, ay) = match i.get("AnchorPoint") {
        Some(Prop::Vector2(x, y)) => (*x, *y),
        _ => (0.0, 0.0),
    };
    // A size below nothing shows nothing.
    let (mut w, mut h) = ((sxs * area.w + sxo).max(0.0), (sys * area.h + syo).max(0.0));
    if let Some(c) = i.child_of_class("UISizeConstraint") {
        if let Some(Prop::Vector2(mx, my)) = c.get("MaxSize") {
            (w, h) = (w.min(*mx), h.min(*my));
        }
        if let Some(Prop::Vector2(mx, my)) = c.get("MinSize") {
            (w, h) = (w.max(*mx), h.max(*my));
        }
    }
    if let Some(Prop::Num(r)) = i.child_of_class("UIAspectRatioConstraint").and_then(|c| c.get("AspectRatio")) {
        if w / h > *r { w = h * r } else { h = w / r }
    }
    (area.x + pxs * area.w + pxo - ax * w, area.y + pys * area.h + pyo - ay * h, w, h)
}

#[test]
fn the_check_places_top_level_layers_exactly_where_the_export_puts_them() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    let rules = [
        (HConstraint::Scale, VConstraint::Scale),
        (HConstraint::Right, VConstraint::Top),
        (HConstraint::Center, VConstraint::Bottom),
        (HConstraint::LeftRight, VConstraint::TopBottom),
        (HConstraint::Left, VConstraint::Center),
        (HConstraint::Scale, VConstraint::Scale),
    ];
    let mut ids = Vec::new();
    for (k, (h, v)) in rules.into_iter().enumerate() {
        let x = 60.0 + 300.0 * k as f64;
        let id = frame(&mut d, root, &format!("Piece{k}"), x, 100.0 + 120.0 * k as f64, 240.0, 160.0);
        constraints(&mut d, id, h, v);
        if k == 0 || k == 5 {
            let n = d.get_mut(id).unwrap();
            n.child_layout.max_w = Some(200.0);
            n.child_layout.min_h = Some(150.0);
            n.constrain_proportions = k == 5;
        }
        ids.push(id);
    }
    let (gui, _) = run(&d, root);
    let (_, _, items) = studcraft_export::check::items(&d, root).unwrap();
    for size in studcraft_core::roblox::SIZES {
        let lay = studcraft_core::roblox::layout(size, &items);
        for (k, id) in ids.iter().enumerate() {
            let at = items.iter().position(|i| i.id == id.0).unwrap();
            let r = lay.rects[at];
            let (x, y, w, h) = roblox_place(find(&gui, &format!("Piece{k}")), lay.area);
            for (a, b) in [(r.x, x), (r.y, y), (r.w, w), (r.h, h)] {
                // Scale is written with 4 decimals: a fraction of a pixel apart at most.
                assert!((a - b).abs() < 0.5, "{} piece {k}: check {r:?} vs export {:?}", size.id, (x, y, w, h));
            }
        }
    }
}

#[test]
fn naming_contract_makes_buttons_and_tabs_clickable() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    frame(&mut d, root, "BuyButton", 0.0, 0.0, 100.0, 40.0);
    frame(&mut d, root, "ShopTab", 0.0, 50.0, 100.0, 40.0);
    frame(&mut d, root, "OptionButton1", 0.0, 100.0, 100.0, 40.0);
    let (gui, _) = run(&d, root);
    assert_eq!(find(&gui, "BuyButton").class, "TextButton");
    assert_eq!(find(&gui, "ShopTab").class, "TextButton");
    assert_eq!(find(&gui, "OptionButton1").class, "Frame", "only a name that ends in Button is clickable");
    assert_eq!(find(&gui, "BuyButton").get("Text"), Some(&Prop::Str(String::new())), "no default 'Button' text");
}

#[test]
fn auto_layout_becomes_a_list_layout_in_layer_order() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let row = frame(&mut d, root, "Row", 0.0, 0.0, 400.0, 100.0);
    d.get_mut(row).unwrap().layout = Some(AutoLayout {
        mode: LayoutMode::Horizontal,
        gap: 20.0,
        padding: [10.0, 0.0, 10.0, 40.0],
        main_align: MainAlign::SpaceBetween,
        ..AutoLayout::default()
    });
    for name in ["A", "B", "C"] {
        frame(&mut d, row, name, 0.0, 0.0, 50.0, 50.0);
    }
    let (gui, _) = run(&d, root);
    let row = find(&gui, "Row");
    let list = row.child_of_class("UIListLayout").unwrap();
    assert_eq!(list.get("FillDirection"), Some(&Prop::Enum("FillDirection", "Horizontal")));
    assert_eq!(list.get("HorizontalFlex"), Some(&Prop::Enum("UIFlexAlignment", "SpaceBetween")));
    let pad = row.child_of_class("UIPadding").unwrap();
    let (Some(Prop::UDim(left, _)), Some(Prop::UDim(top, _))) = (pad.get("PaddingLeft"), pad.get("PaddingTop")) else { panic!() };
    // Scale is a share of the side it pads: back in pixels it is the designed padding.
    assert!((left * 400.0 - 40.0).abs() < 0.1 && (top * 100.0 - 10.0).abs() < 0.1);
    let orders: Vec<f64> = ["A", "B", "C"]
        .iter()
        .map(|n| match find(&gui, n).get("LayoutOrder") {
            Some(Prop::Num(o)) => *o,
            _ => panic!(),
        })
        .collect();
    assert!(orders.windows(2).all(|w| w[0] < w[1]), "layer order kept: {orders:?}");
    assert!(find(&gui, "A").get("Position").is_none(), "the list places its items");
}

#[test]
fn text_never_shrinks_under_the_text_minimum_and_the_check_measures_it() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    text(&mut d, root, "Title", "Buy coins", 40.0);
    text(
        &mut d,
        root,
        "Note",
        "small print
second line",
        10.0,
    );
    let (gui, _) = run(&d, root);
    let cap = |name: &str| find(&gui, name).child("TextSize").map(|c| (c.get("MinTextSize").cloned(), c.get("MaxTextSize").cloned()));
    let floor = studcraft_core::roblox::TEXT_FLOOR;
    assert_eq!(cap("Title"), Some((Some(Prop::Num(floor)), Some(Prop::Num(40.0)))));
    assert_eq!(cap("Note"), Some((Some(Prop::Num(10.0)), Some(Prop::Num(10.0)))), "never larger than its design size");
    let (_, _, items) = studcraft_export::check::items(&d, root).unwrap();
    let title = items.iter().find(|i| i.name == "Title").and_then(|i| i.content).unwrap();
    assert!(title.w > 60.0 && title.w < 400.0 && title.h > 30.0, "{title:?}");
    assert_eq!((title.lines, title.words), (1, 2));
    let note = items.iter().find(|i| i.name == "Note").and_then(|i| i.content).unwrap();
    assert_eq!((note.lines, note.words), (2, 4));
}

#[test]
fn text_with_a_drop_shadow_gets_a_shadow_label_below_it() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let t = text(&mut d, root, "Title", "Shop", 40.0);
    d.get_mut(t).unwrap().effects.push(Effect {
        kind: EffectKind::DropShadow(Shadow { color: Color::BLACK, offset: (0.0, 3.0), radius: 0.0, ..Shadow::default() }),
        visible: true,
    });
    let (gui, warnings) = run(&d, root);
    let holder = find(&gui, "Title");
    assert_eq!(holder.class, "Frame");
    let shadow = holder.child("Shadow").unwrap();
    let label = holder.child("Text").unwrap();
    assert_eq!(label.get("Text"), Some(&Prop::Str("Shop".into())));
    assert_eq!(label.get("FontFace"), Some(&Prop::Font("FredokaOne".into(), "SemiBold", "Normal")));
    // A one-line (auto width) text still wraps: Roblox shrinks scaled text built unwrapped.
    assert_eq!(label.get("TextWrapped"), Some(&Prop::Bool(true)));
    let (_, _, sy, _) = udim2(shadow, "Position");
    assert!(sy > 0.0, "shadow sits lower");
    let (Some(Prop::Num(zs)), Some(Prop::Num(zt))) = (shadow.get("ZIndex"), label.get("ZIndex")) else { panic!() };
    assert!(zs < zt, "shadow drawn under the text");
    assert!(warnings.iter().all(|w| !w.contains("Title")), "a hard text shadow is exported, not warned: {warnings:?}");
}

#[test]
fn vertical_gradient_points_down() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let f = frame(&mut d, root, "Face", 0.0, 0.0, 200.0, 100.0);
    let mut g = Gradient::default_for(GradientKind::Linear, Color::WHITE);
    g.from = (0.5, 0.0);
    g.to = (0.5, 1.0);
    g.stops =
        vec![ColorStop { position: 0.0, color: Color::new(1.0, 0.0, 0.0, 1.0) }, ColorStop { position: 1.0, color: Color::new(0.0, 0.0, 1.0, 1.0) }];
    d.get_mut(f).unwrap().fills = vec![Paint::gradient(g)];
    let (gui, _) = run(&d, root);
    let ui = find(&gui, "Face").child_of_class("UIGradient").unwrap();
    assert_eq!(ui.get("Rotation"), Some(&Prop::Num(90.0)));
    let Some(Prop::ColorSeq(keys)) = ui.get("Color") else { panic!() };
    assert_eq!(keys.first().map(|k| k.0), Some(0.0));
    assert_eq!(keys.last().map(|k| k.0), Some(1.0));
}

#[test]
fn images_use_the_given_asset_ids_and_report_missing_ones() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let a = frame(&mut d, root, "Coin", 0.0, 0.0, 50.0, 50.0);
    d.get_mut(a).unwrap().fills = vec![Paint::image("abc", ImageScaleMode::Fit)];
    let b = frame(&mut d, root, "Gem", 60.0, 0.0, 50.0, 50.0);
    d.get_mut(b).unwrap().fills = vec![Paint::image("def", ImageScaleMode::Fit)];
    let mut opts = Options::default();
    opts.assets.insert("abc".into(), "123".into());
    let out = export(&d, root, &opts).unwrap();
    let coin = find(&out.gui, "Coin");
    assert_eq!(coin.class, "ImageLabel");
    assert_eq!(coin.get("Image"), Some(&Prop::Str("rbxassetid://123".into())));
    assert!(out.warnings.iter().any(|w| w.contains("def")), "{:?}", out.warnings);
}

#[test]
fn shapes_roblox_cannot_draw_are_reported_not_dropped_silently() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let f = frame(&mut d, root, "Glow", 0.0, 0.0, 50.0, 50.0);
    d.get_mut(f).unwrap().effects.push(Effect { kind: EffectKind::DropShadow(Shadow::default()), visible: true });
    d.create(root, NodeKind::Star { count: 5, inner_ratio: 0.5 }, "Star", 0.0, 0.0, 20.0, 20.0).unwrap();
    let (gui, warnings) = run(&d, root);
    assert!(warnings.iter().any(|w| w.contains("Glow") && w.contains("shadow")));
    assert!(warnings.iter().any(|w| w.contains("Star")));
    assert!(gui.walk().iter().all(|i| i.name != "Star"));
}

#[test]
fn a_page_or_text_cannot_be_exported_as_a_screen() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    let t = text(&mut d, root, "Label", "x", 10.0);
    let page = d.first_page().unwrap();
    assert!(export(&d, page, &Options::default()).is_err());
    assert!(export(&d, t, &Options::default()).is_err());
}

#[test]
fn luau_script_builds_every_instance_and_survives_odd_names() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    frame(&mut d, root, "Say \"hi\"\\\nnow", 0.0, 0.0, 10.0, 10.0);
    // More instances than Luau allows locals in one function.
    for i in 0..250 {
        frame(&mut d, root, &format!("Cell{i}"), 0.0, 0.0, 1.0, 1.0);
    }
    let (gui, _) = run(&d, root);
    let code = luau::script(&gui, &["header".into()]);
    assert_eq!(code.matches("= make(").count(), gui.walk().len());
    assert!(code.contains(r#""Say \"hi\"\\\nnow""#), "name escaped");
    assert!(!code.contains("local i1"), "instances live in a table, not locals");
    assert!(code.trim_end().ends_with(")"), "ends by returning a summary");
}

#[test]
fn command_returns_matching_luau_and_json() {
    let (mut d, root) = doc_with_root(400.0, 300.0);
    frame(&mut d, root, "BuyButton", 0.0, 0.0, 100.0, 40.0);
    let out = roblox(&d, root, &json!({"format": "both"})).unwrap();
    let objects = out["objects"].as_u64().unwrap() as usize;
    assert_eq!(out["code"].as_str().unwrap().matches("= make(").count(), objects);
    fn count(v: &Value) -> usize {
        1 + v["children"].as_array().map_or(0, |c| c.iter().map(count).sum())
    }
    assert_eq!(out["json"]["format"], "studcraft.roblox-gui");
    assert_eq!(count(&out["json"]["gui"]), objects);
    assert!(roblox(&d, root, &json!({"format": "rbxm"})).is_err());
    assert!(roblox(&d, root, &json!({"colour": 1})).is_err(), "unknown params are refused");
    assert!(roblox(&d, root, &json!({"format": "json"})).unwrap().get("code").is_none());
}

// Roblox mode's device check (`studcraft.roblox.check`).

#[test]
fn the_check_sees_what_the_export_keeps_relative_to_the_screen() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    let buy = frame(&mut d, root, "BuyButton", 40.0, 30.0, 200.0, 80.0);
    let hidden = frame(&mut d, root, "Secret", 0.0, 0.0, 50.0, 50.0);
    d.get_mut(hidden).unwrap().visible = false;
    let label = text(&mut d, root, "Title", "Shop", 18.0);
    let (w, h, items) = studcraft_export::check::items(&d, root).unwrap();
    assert_eq!((w, h), (1920.0, 1080.0));
    assert!(items.first().is_some_and(|i| i.id == root.0 && i.depth == 0 && !i.clickable), "the root comes first");
    let b = items.iter().find(|i| i.id == buy.0).unwrap();
    assert!(b.clickable && b.rect.x < 100.0 && b.rect.y < 100.0, "relative to the screen, not the page");
    assert!(items.iter().all(|i| i.id != hidden.0), "hidden layers aren't exported, so aren't checked");
    assert!(items.iter().find(|i| i.id == label.0).is_some_and(|i| i.text == Some(18.0)));
}

#[test]
fn the_check_reports_each_device_and_what_the_exporter_cant_convert() {
    let (mut d, root) = doc_with_root(1920.0, 1080.0);
    frame(&mut d, root, "BuyButton", 860.0, 500.0, 200.0, 80.0);
    let card = frame(&mut d, root, "Card", 100.0, 100.0, 300.0, 300.0);
    d.get_mut(card).unwrap().effects.push(Effect::of_type("layerBlur").unwrap());
    let out = studcraft_export::check::run(&d, root, &json!({})).unwrap();
    let devices = out["devices"].as_array().unwrap();
    assert!(devices.len() >= 3, "PC, phone and console");
    assert_eq!(out["passed"], false, "the button is too small on a phone");
    assert!(out["export"].as_array().unwrap().iter().any(|w| w.as_str().is_some_and(|w| w.contains("Card"))), "the blur is reported");
    let only_pc = studcraft_export::check::run(&d, root, &json!({"devices": ["pc"]})).unwrap();
    assert_eq!(only_pc["devices"].as_array().unwrap().len(), 1);
    assert!(studcraft_export::check::run(&d, root, &json!({"devices": ["watch"]})).is_err());
    assert!(studcraft_export::check::run(&d, root, &json!({"device": "pc"})).is_err(), "unknown parameters are refused");
}
