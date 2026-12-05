//! Roblox mode: the screen sizes, where a design lands on each one, and the checks.

use studcraft_core::roblox::{self, Axis, Device, Finding, Item, MIN_TAP, PANEL_MAX_SHARE, Rect, Rule, Severity, TEXT_FLOOR, TextContent};

const W: f64 = 1920.0;
const H: f64 = 1080.0;

fn size(id: &str) -> &'static Device {
    // Every id used here exists; a typo would show as a wrong size in the asserts.
    roblox::size(id).unwrap_or(&roblox::SIZES[0])
}

fn root() -> Item {
    Item::new(1, "Screen", Rect::new(0.0, 0.0, W, H), 0)
}

fn at(id: u64, name: &str, x: f64, y: f64, w: f64, h: f64, depth: usize) -> Item {
    let mut i = Item::new(id, name, Rect::new(x, y, w, h), depth);
    i.clickable = name.ends_with("Button");
    i
}

fn pixels(mut i: Item) -> Item {
    (i.h, i.v) = (Axis::Start, Axis::Start);
    i
}

fn text(id: u64, size: f64, depth: usize) -> Item {
    let mut i = at(id, "Label", 800.0, 500.0, 300.0, size * 1.2, depth);
    i.text = Some(size);
    i
}

fn run(size_id: &str, items: &[Item]) -> Vec<Finding> {
    roblox::check(size(size_id), items).1
}

fn rect_of(size_id: &str, items: &[Item], k: usize) -> Rect {
    roblox::layout(size(size_id), items).rects[k]
}

fn has(f: &[Finding], rule: Rule, node: u64) -> bool {
    f.iter().any(|x| x.rule == rule && x.node == node)
}

#[test]
fn every_device_is_checked_at_the_owners_sizes() {
    let ids = |d: &str| roblox::sizes_of(d).into_iter().map(|s| (s.width, s.height)).collect::<Vec<_>>();
    assert_eq!(ids("pc"), [(1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1080.0)]);
    assert_eq!(ids("phone"), [(844.0, 390.0), (667.0, 375.0), (1024.0, 768.0)]);
    assert_eq!(ids("console"), [(1920.0, 1080.0)]);
    for s in roblox::SIZES {
        assert!(roblox::device(s.device).is_some(), "{} belongs to a device tab", s.id);
    }
    assert!(roblox::sizes_of("phone").iter().all(|s| s.touch && s.min_text >= 14.0));
    assert!(roblox::sizes_of("console").iter().all(|s| s.tv_safe > 0.0 && s.min_text >= 18.0));
}

#[test]
fn scale_layers_follow_the_screen_and_pixel_layers_do_not() {
    let items = [root(), at(2, "Panel", 480.0, 270.0, 960.0, 540.0, 1), pixels(at(3, "Fixed", 480.0, 270.0, 960.0, 540.0, 1))];
    let (area, _) = roblox::areas(size("pc-1366x768"));
    let scaled = rect_of("pc-1366x768", &items, 1);
    assert!((scaled.w - area.w / 2.0).abs() < 0.01 && (scaled.h - area.h / 2.0).abs() < 0.01, "half the screen stays half");
    let fixed = rect_of("pc-1366x768", &items, 2);
    assert_eq!((fixed.w, fixed.h), (960.0, 540.0), "pixels stay pixels");
    // The screen frame fills the area below the top bar.
    assert_eq!(rect_of("pc-1920x1080", &items, 0), roblox::areas(size("pc-1920x1080")).0);
}

#[test]
fn a_maximum_size_and_an_aspect_lock_keep_a_panel_in_shape_and_centred() {
    let mut shop = at(2, "Shop", 210.0, 90.0, 1500.0, 900.0, 1);
    shop.max = (Some(1100.0), Some(800.0));
    shop.aspect = true;
    let items = [root(), shop, at(3, "Title", 260.0, 120.0, 400.0, 80.0, 2)];
    for id in ["pc-1920x1080", "pc-2560x1080", "pc-1366x768"] {
        let r = rect_of(id, &items, 1);
        assert!(r.w <= 1100.01 && r.h <= 800.01, "{id}: never past its maximum");
        assert!((r.w / r.h - 1500.0 / 900.0).abs() < 1e-6, "{id}: keeps its shape");
        let s = size(id);
        assert!((r.x + r.w / 2.0 - s.width / 2.0).abs() < 1.0, "{id}: stays centred");
    }
    // Its children follow it.
    let (p, t) = (rect_of("pc-2560x1080", &items, 1), rect_of("pc-2560x1080", &items, 2));
    assert!(p.contains(&t));
}

#[test]
fn a_hud_button_on_the_right_stays_at_the_right_edge_on_ultra_wide() {
    let mut b = at(2, "ShopButton", 1800.0, 480.0, 100.0, 100.0, 1);
    b.aspect = true;
    let items = [root(), b];
    let r = rect_of("pc-2560x1080", &items, 1);
    assert!((r.x + r.w - 2560.0 * 1900.0 / 1920.0).abs() < 0.5, "anchored to the right side");
    assert!((r.w - r.h).abs() < 1e-6, "still square");
}

#[test]
fn a_main_panel_bigger_than_the_budget_fails_and_one_inside_it_passes_everywhere() {
    let big = [root(), at(2, "Shop", 60.0, 40.0, 1800.0, 1000.0, 1), at(3, "Title", 100.0, 60.0, 300.0, 60.0, 2)];
    let f = run("pc-1920x1080", &big);
    assert!(f.iter().any(|x| x.rule == Rule::PanelSize && x.severity == Severity::Fail && x.node == 2));
    let mut fits = at(2, "Shop", 460.0, 190.0, 1000.0, 700.0, 1);
    fits.max = (Some(1100.0), Some(800.0));
    fits.aspect = true;
    let good = [root(), fits, at(3, "Title", 500.0, 220.0, 300.0, 60.0, 2)];
    for s in roblox::SIZES {
        let (lay, f) = roblox::check(s, &good);
        assert!(!has(&f, Rule::PanelSize, 2), "{}: {:?}", s.id, lay.rects[1]);
        assert!(lay.rects[1].w <= PANEL_MAX_SHARE.0 * lay.safe.w + 0.5);
    }
    // A small top-level piece is HUD, not a panel.
    let hud = [root(), at(2, "Coins", 1500.0, 20.0, 380.0, 70.0, 1), at(3, "Amount", 1560.0, 30.0, 200.0, 50.0, 2)];
    assert!(!has(&run("pc-1920x1080", &hud), Rule::PanelSize, 2));
}

#[test]
fn tap_targets_need_44_points_on_touch_sizes_and_a_minimum_size_fixes_it() {
    let small = [root(), at(2, "BuyButton", 900.0, 500.0, 80.0, 60.0, 1)];
    assert!(has(&run("phone-667x375", &small), Rule::TapSize, 2));
    assert!(has(&run("phone-844x390", &small), Rule::TapSize, 2));
    for pc in ["pc-1920x1080", "pc-1366x768", "console-1920x1080"] {
        assert!(!has(&run(pc, &small), Rule::TapSize, 2), "{pc}: not a touch screen");
    }
    let mut fixed = at(2, "BuyButton", 900.0, 500.0, 80.0, 60.0, 1);
    fixed.min = (Some(MIN_TAP), Some(MIN_TAP));
    for s in roblox::sizes_of("phone") {
        assert!(!has(&roblox::check(s, &[root(), fixed.clone()]).1, Rule::TapSize, 2), "{}", s.id);
    }
    // Only buttons are tap targets.
    assert!(!has(&run("phone-667x375", &[root(), at(3, "Title", 900.0, 500.0, 80.0, 20.0, 1)]), Rule::TapSize, 3));
}

#[test]
fn text_must_show_at_14_px_on_phones_and_18_px_on_console() {
    let body = [root(), pixels(text(2, 16.0, 1))];
    assert!(has(&run("console-1920x1080", &body), Rule::TextSize, 2), "read from the sofa");
    assert!(!has(&run("pc-1920x1080", &body), Rule::TextSize, 2));
    assert!(!has(&run("phone-667x375", &body), Rule::TextSize, 2), "pixels keep 16 px");
    // Scale text shrinks with the screen, but never under the export's text minimum (14 px)...
    let scaled = [root(), text(2, 24.0, 1)];
    assert!(!has(&run("phone-667x375", &scaled), Rule::TextSize, 2));
    // ...unless it is smaller than that in the design.
    let small = [root(), text(2, 13.0, 1)];
    assert!(has(&run("phone-667x375", &small), Rule::TextSize, 2));
    assert!(!has(&run("console-1920x1080", &scaled), Rule::TextSize, 2), "24 px scaled to the TV stays over 18");
    let huge = [root(), pixels(text(3, 400.0, 1))];
    let pc = run("pc-1920x1080", &huge);
    assert!(pc.iter().any(|f| f.rule == Rule::TextMax && f.severity == Severity::Warn));
    assert!(!pc.iter().any(|f| f.rule == Rule::TextMax && f.severity == Severity::Fail));
}

#[test]
fn layers_off_the_usable_screen_fail_once_with_their_children() {
    let items = [
        root(),
        pixels(at(2, "Shop", 510.0, 240.0, 900.0, 600.0, 1)),
        at(3, "CloseButton", 1300.0, 250.0, 100.0, 100.0, 2),
        at(4, "Coins", 900.0, 500.0, 100.0, 50.0, 1),
    ];
    let small = run("phone-667x375", &items);
    assert!(small.iter().any(|f| f.rule == Rule::SafeArea && f.node == 2 && f.message.contains("off the screen")));
    assert!(!has(&small, Rule::SafeArea, 3), "the child goes with its parent");
    assert!(!has(&small, Rule::SafeArea, 4), "a later sibling is checked on its own");
    let high = [root(), at(2, "Banner", 800.0, -40.0, 300.0, 80.0, 1)];
    assert!(run("pc-1920x1080", &high).iter().any(|f| f.rule == Rule::SafeArea && f.message.contains("top bar")));
}

#[test]
fn console_keeps_everything_inside_the_tv_margin() {
    let items = [root(), at(2, "Coins", 20.0, 20.0, 300.0, 80.0, 1)];
    assert!(has(&run("console-1920x1080", &items), Rule::TvEdge, 2));
    assert!(!has(&run("pc-1920x1080", &items), Rule::SafeArea, 2));
    let inside = [root(), at(2, "Coins", 120.0, 70.0, 300.0, 80.0, 1)];
    assert!(!has(&run("console-1920x1080", &inside), Rule::TvEdge, 2));
}

#[test]
fn nothing_in_the_phone_control_corners() {
    let corner = [root(), at(2, "ShopButton", 1780.0, 940.0, 120.0, 120.0, 1)];
    for s in roblox::sizes_of("phone") {
        let f = roblox::check(s, &corner).1;
        assert!(f.iter().any(|x| x.rule == Rule::Controls && x.severity == Severity::Fail && x.node == 2), "{}", s.id);
    }
    assert!(!has(&run("pc-1920x1080", &corner), Rule::Controls, 2));
    let side = [root(), at(2, "ShopButton", 1780.0, 480.0, 120.0, 120.0, 1)];
    assert!(!has(&run("phone-844x390", &side), Rule::Controls, 2));
}

#[test]
fn design_problems_are_pixels_a_missing_maximum_and_squares_that_stretch() {
    let pc = roblox::device("pc").unwrap_or(&roblox::DEVICES[0]);
    let mut locked = at(5, "Inventory", 1100.0, 200.0, 600.0, 600.0, 1);
    locked.max = (Some(1100.0), Some(800.0));
    locked.aspect = true;
    let mut square_text = text(8, 40.0, 1);
    square_text.rect = Rect::new(10.0, 10.0, 48.0, 48.0);
    let items = [
        root(),
        pixels(at(2, "Shop", 200.0, 200.0, 800.0, 600.0, 1)),
        at(3, "GemIcon", 250.0, 250.0, 120.0, 120.0, 2),
        at(4, "Title", 400.0, 250.0, 300.0, 60.0, 2),
        locked,
        at(6, "Tile", 1150.0, 250.0, 150.0, 150.0, 2),
        at(7, "Dot", 1400.0, 250.0, 8.0, 8.0, 2),
        square_text,
    ];
    let f = roblox::check_design(pc, &items);
    assert!(has(&f, Rule::Offset, 2) && !has(&f, Rule::Offset, 5));
    assert!(has(&f, Rule::NoMaxSize, 2) && !has(&f, Rule::NoMaxSize, 5));
    assert!(has(&f, Rule::NoAspect, 3), "a square icon in an unlocked panel stretches");
    assert!(!has(&f, Rule::NoAspect, 6), "inside a locked panel it keeps its shape");
    assert!(!has(&f, Rule::NoAspect, 7) && !has(&f, Rule::NoAspect, 8), "tiny dots and text aren't checked");
    assert!(!has(&f, Rule::NoAspect, 5) && !has(&f, Rule::NoAspect, 4));
    assert!(f.iter().all(|x| x.size.is_none() && x.device == "pc" && !x.fix.is_empty()));
    // A device's result: the design's problems once, then each size.
    let (design, sizes) = roblox::check_device(pc, &items);
    assert_eq!(design.len(), f.len());
    assert_eq!(sizes.len(), 3);
    assert!(sizes.iter().all(|s| s.findings.iter().all(|x| x.size == Some(s.size.id))));
}

#[test]
fn a_frame_that_isnt_a_screen_is_one_centred_panel_that_fits_every_size() {
    assert!(roblox::is_screen(1920.0, 1080.0) && roblox::is_screen(844.0, 390.0) && !roblox::is_screen(900.0, 578.0));
    let mut shop = Item::new(1, "Shop", Rect::new(0.0, 0.0, 900.0, 578.0), 0);
    shop.h = Axis::Start;
    let items = [shop, pixels(at(2, "Title", 20.0, 20.0, 300.0, 60.0, 1))];
    for s in roblox::SIZES {
        let (lay, f) = roblox::check(s, &items);
        let r = lay.rects[0];
        assert!(r.w <= 900.01 && (r.w / r.h - 900.0 / 578.0).abs() < 1e-6, "{}: never past its design size, same shape", s.id);
        assert!((r.x + r.w / 2.0 - (lay.area.x + lay.area.w / 2.0)).abs() < 0.01, "{}: centred", s.id);
        assert!(!has(&f, Rule::PanelSize, 1) && !has(&f, Rule::SafeArea, 1) && !has(&f, Rule::TvEdge, 1), "{}: {f:?}", s.id);
    }
    // Inside a panel everything scales with it: no pixel or maximum-size problems.
    let pc = roblox::device("pc").unwrap_or(&roblox::DEVICES[0]);
    let f = roblox::check_design(pc, &items);
    assert!(!has(&f, Rule::Offset, 2) && !has(&f, Rule::NoMaxSize, 1), "{f:?}");
}

#[test]
fn text_held_at_the_minimum_must_fit_its_box() {
    // A 24 px label whose text fills its box: on the small phone the box shrinks under what 14 px
    // text needs, so the text spills out.
    let mut label = text(2, 24.0, 1);
    label.content = Some(TextContent { w: 300.0, h: 28.8, lines: 1, words: 1 });
    let items = [root(), label.clone()];
    let phone = run("phone-667x375", &items);
    let f = phone.iter().find(|f| f.rule == Rule::TextFit && f.node == 2);
    assert!(f.is_some_and(|f| f.severity == Severity::Fail && f.fix.contains("minimum size")), "{phone:?}");
    assert!(!has(&run("pc-1920x1080", &items), Rule::TextFit, 2));
    let shown = roblox::text_shown(&label, &rect_of("phone-667x375", &items, 1));
    assert!(shown.is_some_and(|t| (t.size - TEXT_FLOOR).abs() < 1e-6 && !t.fits && t.needs.0 >= 175.0));
    // Short text in a big box has room to spare: it fits at 14 px.
    let mut short = at(2, "Label", 800.0, 500.0, 300.0, 120.0, 1);
    short.text = Some(24.0);
    short.content = Some(TextContent { w: 60.0, h: 28.8, lines: 1, words: 1 });
    assert!(!has(&run("phone-667x375", &[root(), short]), Rule::TextFit, 2));
    // A minimum size as big as the fix says makes it fit.
    let needs = shown.map_or((0.0, 0.0), |t| t.needs);
    let mut sized = label;
    sized.min = (Some(needs.0), Some(needs.1));
    assert!(!has(&run("phone-667x375", &[root(), sized]), Rule::TextFit, 2));
}

#[test]
fn wrapping_text_takes_more_lines_before_it_shrinks() {
    // Four words on one line, in a box that only gets narrower: Roblox wraps it.
    let mut label = at(2, "Info", 800.0, 400.0, 400.0, 120.0, 1);
    label.text = Some(20.0);
    label.content = Some(TextContent { w: 400.0, h: 24.0, lines: 1, words: 4 });
    let r = Rect::new(0.0, 0.0, 200.0, 120.0);
    let shown = roblox::text_shown(&label, &r);
    assert!(shown.is_some_and(|t| (t.size - 20.0).abs() < 1e-6 && t.fits), "two lines of 20 px fit 200 × 120");
}

#[test]
fn layers_that_run_into_each_other_or_out_of_their_parent_fail() {
    // Two HUD buttons side by side, each held at its tap size: on the small phone they touch.
    let mut a = at(2, "MenuButton", 1700.0, 900.0, 60.0, 60.0, 1);
    let mut b = at(3, "BagButton", 1765.0, 900.0, 60.0, 60.0, 1);
    a.min = (Some(64.0), Some(64.0));
    b.min = (Some(64.0), Some(64.0));
    let items = [root(), a, b];
    let phone = run("phone-667x375", &items);
    assert!(
        phone.iter().any(|f| f.rule == Rule::Overlap
            && f.node == 3
            && f.message.contains("MenuButton")
            && f.message.contains("overlap by")
            && f.fix.contains("px more")
            && f.severity == Severity::Fail),
        "{phone:?}"
    );
    assert!(!has(&phone, Rule::Overlap, 2), "each pair once");
    assert!(!has(&run("pc-1920x1080", &items), Rule::Overlap, 3));
    // Layers that overlap in the design (a background behind a label) are meant to.
    let back = at(2, "Back", 100.0, 100.0, 400.0, 200.0, 1);
    let label = at(3, "Title", 120.0, 120.0, 200.0, 40.0, 1);
    assert!(!has(&run("phone-667x375", &[root(), back, label]), Rule::Overlap, 3));

    // A close button held at 44 × 44 in a thin header sticks out of it; its icon goes with it.
    let panel = at(2, "Shop", 460.0, 240.0, 1000.0, 600.0, 1);
    let header = at(3, "Header", 460.0, 240.0, 1000.0, 60.0, 2);
    let mut close = at(4, "CloseButton", 1405.0, 250.0, 40.0, 40.0, 3);
    close.min = (Some(MIN_TAP), Some(MIN_TAP));
    let icon = at(5, "Icon", 1410.0, 255.0, 30.0, 30.0, 4);
    let items = [root(), panel, header, close, icon];
    let phone = run("phone-667x375", &items);
    assert!(
        phone.iter().any(|f| f.rule == Rule::Spill && f.node == 4 && f.message.contains("bottom edge") && f.fix.contains("minimum size of at least")),
        "{phone:?}"
    );
    assert!(!has(&phone, Rule::Spill, 5), "the icon goes with its button");
    assert!(!has(&run("pc-1920x1080", &items), Rule::Spill, 4));
    // In a tall enough header it only pokes out at the top: moving it in fixes that.
    let tall = at(3, "Header", 460.0, 240.0, 1000.0, 200.0, 2);
    let mut low = at(4, "CloseButton", 1405.0, 242.0, 40.0, 40.0, 3);
    low.min = (Some(MIN_TAP), Some(MIN_TAP));
    let items = [root(), at(2, "Shop", 460.0, 240.0, 1000.0, 600.0, 1), tall, low];
    let phone = run("phone-667x375", &items);
    assert!(
        phone.iter().any(|f| f.rule == Rule::Spill
            && f.node == 4
            && f.message.contains("top edge")
            && f.fix.starts_with("Move it")
            && f.fix.contains("down")),
        "{phone:?}"
    );
}
