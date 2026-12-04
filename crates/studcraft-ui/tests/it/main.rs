//! studcraft-ui: the blocks react to the mouse and keyboard, the palettes stay readable, and the
//! brand rewrite changes only what it should.

use egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, pos2, vec2};
use studcraft_ui::blocks::{self, ButtonVariant};
use studcraft_ui::tokens::{ACCENT, BRAND, contrast};
use studcraft_ui::{Palette, brand};

/// Run one frame with `events`, drawing `f` at the top left.
fn frame(ctx: &Context, events: Vec<Event>, f: &mut dyn FnMut(&mut Ui)) {
    let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), events, ..Default::default() };
    ctx.run_ui(input, |ui| f(ui)).textures_delta.clear();
}

/// A left click at `at`, over three frames (move, press, release).
fn click(ctx: &Context, at: Pos2, f: &mut dyn FnMut(&mut Ui)) {
    frame(ctx, vec![Event::PointerMoved(at)], f);
    frame(ctx, vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }], f);
    frame(ctx, vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }], f);
}

fn key(k: egui::Key) -> Vec<Event> {
    vec![Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]
}

#[test]
fn text_on_the_palettes_reads_in_both_themes() {
    for p in [Palette::light(), Palette::dark()] {
        let theme = if p.dark { "dark" } else { "light" };
        for (ink, bg, what) in [
            (p.foreground, p.background, "text"),
            (p.card_foreground, p.card, "card text"),
            (p.muted_foreground, p.background, "muted text"),
            (p.muted_foreground, p.card, "muted text on a card"),
            (p.primary_foreground, p.primary, "primary button"),
            (p.secondary_foreground, p.secondary, "secondary button"),
            (p.highlight_text, p.background, "links"),
            (p.foreground, p.highlight_soft, "selected row"),
        ] {
            let r = contrast(ink, bg);
            assert!(r >= 4.5, "{theme}: {what} is {r:.2}:1");
        }
        assert!(contrast(p.destructive_foreground, p.destructive) >= 3.0, "{theme}: destructive button");
        assert!(contrast(p.background, p.foreground) > contrast(p.muted_foreground, p.background), "{theme}: muted text is dimmer");
    }
    // Canvas selection: the outline blue on a white page, the bright blue on a dark one.
    assert!(contrast(ACCENT, Palette::light().background) >= 4.5);
    assert!(contrast(BRAND, egui::Color32::from_rgb(0x1E, 0x1E, 0x1E)) >= 3.0);
}

#[test]
fn a_disabled_button_ignores_clicks() {
    let ctx = Context::default();
    for enabled in [true, false] {
        let mut clicked = false;
        click(&ctx, pos2(20.0, 16.0), &mut |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                clicked |= blocks::button(ui, "Export", ButtonVariant::Default).clicked();
            });
        });
        assert_eq!(clicked, enabled);
    }
}

#[test]
fn a_switch_flips_when_clicked() {
    let ctx = Context::default();
    let mut on = false;
    let mut changed = false;
    click(&ctx, pos2(16.0, 12.0), &mut |ui| {
        changed |= blocks::switch(ui, &mut on, Some("Snap to grid")).changed();
    });
    assert!(on && changed);
    click(&ctx, pos2(60.0, 12.0), &mut |ui| {
        blocks::switch(ui, &mut on, Some("Snap to grid"));
    });
    assert!(!on, "the label toggles too");
}

#[test]
fn tabs_change_by_click_and_by_arrow_keys() {
    let ctx = Context::default();
    let labels = ["About", "Contributors", "Models"];
    let mut current = 0;
    let mut track = Rect::NOTHING;
    frame(&ctx, vec![], &mut |ui| track = blocks::tabs(ui, &labels, &mut current).rect);
    // The last third of the track is the last tab (or inside it).
    click(&ctx, pos2(track.max.x - 10.0, track.center().y), &mut |ui| {
        blocks::tabs(ui, &labels, &mut current);
    });
    assert_eq!(current, 2);
    // The clicked tab has the keyboard: the right arrow wraps to the first.
    frame(&ctx, key(egui::Key::ArrowRight), &mut |ui| {
        blocks::tabs(ui, &labels, &mut current);
    });
    assert_eq!(current, 0);
}

#[test]
fn select_opens_and_picks_an_option() {
    let ctx = Context::default();
    let options = ["PC", "Phone", "Console"];
    let mut chosen = 0;
    let mut trigger = Rect::NOTHING;
    frame(&ctx, vec![], &mut |ui| trigger = blocks::select(ui, &mut chosen, &options, 160.0).rect);
    click(&ctx, trigger.center(), &mut |ui| {
        blocks::select(ui, &mut chosen, &options, 160.0);
    });
    assert!(egui::Popup::is_any_open(&ctx), "clicking the trigger opens the list");
    // Walk down below the trigger until a click lands on another option.
    let mut picked = false;
    for y in (trigger.max.y as i32..trigger.max.y as i32 + 200).step_by(4) {
        let at = pos2(trigger.min.x + 30.0, y as f32);
        click(&ctx, at, &mut |ui| {
            picked |= blocks::select(ui, &mut chosen, &options, 160.0).changed();
        });
        if picked {
            break;
        }
        // Reopen the list if that click closed it.
        if !egui::Popup::is_any_open(&ctx) {
            click(&ctx, trigger.center(), &mut |ui| {
                blocks::select(ui, &mut chosen, &options, 160.0);
            });
        }
    }
    assert!(picked && chosen != 0, "clicking below the trigger picks another option");
    assert!(!egui::Popup::is_any_open(&ctx), "picking closes the list");
}

#[test]
fn input_takes_typed_text() {
    let ctx = Context::default();
    let mut text = String::new();
    click(&ctx, pos2(60.0, 16.0), &mut |ui| {
        blocks::input(ui, &mut text, "Frame name", 200.0);
    });
    frame(&ctx, vec![Event::Text("ShopGui".into())], &mut |ui| {
        blocks::input(ui, &mut text, "Frame name", 200.0);
    });
    assert_eq!(text, "ShopGui");
}

#[test]
fn escape_closes_a_dialog() {
    let ctx = Context::default();
    let mut open = true;
    let id = egui::Id::unique("test-dialog");
    let mut shown = 0;
    for events in [vec![], key(egui::Key::Escape), vec![]] {
        frame(&ctx, events, &mut |ui| {
            if blocks::dialog(ui.ctx(), id, &mut open, "Export", Some("Send this frame to Studio"), |_| ()).is_some() {
                shown += 1;
            }
        });
    }
    assert!(!open, "Escape closed it");
    assert_eq!(shown, 2, "drawn until it closed");
}

#[test]
fn only_the_app_name_is_rebranded() {
    assert_eq!(brand::visible("About FigCraft"), "About StudCraft Beta");
    assert_eq!(brand::visible("Open .figcraft, .svg or images"), "Open .figcraft, .svg or images");
    let plain = "Export";
    assert!(std::ptr::eq(brand::visible(plain), plain), "text without the name is passed through");
    assert!(std::ptr::eq(brand::visible("About FigCraft"), brand::visible("About FigCraft")), "rewrites are kept");
}
