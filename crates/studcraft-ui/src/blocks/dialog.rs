use egui::{Context, CornerRadius, Frame, Id, Margin, RichText, Stroke, Style, Ui};

use crate::tokens::{self, Palette, RADIUS_XL, TEXT, TEXT_TITLE};

/// The frame of a shadcn dialog: popover fill, hairline border, large radius, a soft shadow.
pub fn dialog_frame(style: &Style, p: &Palette) -> Frame {
    Frame::window(style)
        .fill(p.popover)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(RADIUS_XL))
        .inner_margin(Margin::same(24))
}

/// A modal shadcn dialog over a dimmed backdrop: `title`, optional `description`, then `add`.
/// While `open`; a click on the backdrop or Escape clears `open`.
pub fn dialog<R>(ctx: &Context, id: Id, open: &mut bool, title: &str, description: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    if !*open {
        return None;
    }
    let p = Palette::get(ctx);
    let modal =
        egui::Modal::new(id).frame(dialog_frame(&ctx.global_style(), &p)).backdrop_color(egui::Color32::from_black_alpha(128)).show(ctx, |ui| {
            ui.set_max_width(480.0);
            ui.label(RichText::new(title).font(tokens::font(ctx, TEXT_TITLE, true)).color(p.popover_foreground));
            if let Some(d) = description {
                ui.label(RichText::new(d).font(tokens::font(ctx, TEXT, false)).color(p.muted_foreground));
            }
            ui.add_space(12.0);
            add(ui)
        });
    if modal.should_close() {
        *open = false;
    }
    Some(modal.inner)
}
