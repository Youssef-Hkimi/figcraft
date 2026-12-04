use egui::{Align2, Context, CornerRadius, Frame, Id, Margin, RichText, Shadow, Stroke, vec2};

use crate::tokens::{self, Palette, RADIUS_LG, TEXT, TEXT_SM};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastVariant {
    Default,
    Success,
    Destructive,
}

/// The frame of a toast (shadcn's sonner look): popover card with a border and a lifted shadow.
pub fn toast_frame(p: &Palette) -> Frame {
    Frame::NONE
        .fill(p.popover)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(RADIUS_LG))
        .inner_margin(Margin::symmetric(16, 12))
        .shadow(Shadow { offset: [0, 4], blur: 16, spread: 0, color: p.shadow })
}

/// Draw a toast in the bottom-right corner this frame: `title`, an optional `description`, a
/// coloured mark for success and errors. The caller decides how long it stays.
pub fn toast(ctx: &Context, id: Id, title: &str, description: Option<&str>, variant: ToastVariant) -> egui::Response {
    let p = Palette::get(ctx);
    egui::Area::new(id)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .show(ctx, |ui| {
            toast_frame(&p).show(ui, |ui| {
                ui.set_max_width(356.0);
                ui.horizontal(|ui| {
                    let mark = match variant {
                        ToastVariant::Default => None,
                        ToastVariant::Success => Some(p.success),
                        ToastVariant::Destructive => Some(p.destructive),
                    };
                    if let Some(c) = mark {
                        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 4.0, c);
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).font(tokens::font(ctx, TEXT, true)).color(p.popover_foreground));
                        if let Some(d) = description {
                            ui.label(RichText::new(d).font(tokens::font(ctx, TEXT_SM, false)).color(p.muted_foreground));
                        }
                    });
                });
            })
        })
        .response
}
