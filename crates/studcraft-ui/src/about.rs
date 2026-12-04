//! About ▸ About: the StudCraft name, version and what it is, and the credit to FigCraft, the
//! open-source app it is built on (name, link, licence). The credit text is not passed through
//! the brand rewrite ([`crate::brand::visible`]), so FigCraft's name stays in it.

use egui::{Rect, RichText, Sense, Ui, vec2};

use crate::blocks::{self, BadgeVariant, ButtonSize, ButtonVariant};
use crate::brand;
use crate::tokens::{self, Palette, TEXT, TEXT_SM, TEXT_XS};

/// The About tab's body. `version` is the translated version line; `icon` paints the app icon
/// into the rect it is given.
pub fn show(ui: &mut Ui, version: &str, icon: impl FnOnce(&mut Ui, Rect)) {
    let p = Palette::get(ui.ctx());
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
        icon(ui, r);
        ui.add_space(4.0);
        ui.vertical(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(180.0, 24.0), Sense::hover());
            brand::paint_wordmark(ui.painter(), mark.left_center(), 18.0, &p);
            ui.horizontal(|ui| {
                ui.label(RichText::new(version).font(tokens::font(&ctx, TEXT_SM, false)).color(p.muted_foreground));
                blocks::badge(ui, "Windows", BadgeVariant::Outline);
            });
        });
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new("A Roblox-first GUI studio for Windows: design menus and HUDs, check them per device, export them to Roblox Studio. AI agents can drive it over MCP.")
            .font(tokens::font(&ctx, TEXT, false))
            .color(p.foreground),
    );
    ui.add_space(12.0);
    blocks::card(ui, |ui| {
        ui.set_width(ui.available_width());
        blocks::card_header(ui, "Built on FigCraft", Some("StudCraft Beta is a fork of FigCraft, a free, open-source design app written in Rust."));
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "FigCraft is dual-licensed {}. StudCraft keeps both licences and FigCraft's notices (LICENSE-MIT, LICENSE-APACHE, NOTICE). Thank you to the FigCraft authors and contributors, listed on the Contributors tab.",
                brand::UPSTREAM_LICENSE
            ))
            .font(tokens::font(&ctx, TEXT_SM, false))
            .color(p.muted_foreground),
        );
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if blocks::button_sized(ui, "FigCraft on GitHub", ButtonVariant::Outline, ButtonSize::Sm).on_hover_text(brand::UPSTREAM_URL).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(brand::UPSTREAM_URL));
            }
            ui.label(RichText::new(brand::UPSTREAM_URL).font(tokens::font(&ctx, TEXT_XS, false)).color(p.muted_foreground));
        });
    });
}
