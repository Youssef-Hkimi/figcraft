use egui::{CornerRadius, Frame, InnerResponse, Margin, RichText, Shadow, Stroke, Ui};

use crate::tokens::{self, Palette, RADIUS_XL, TEXT, TEXT_SM};

/// A shadcn card: card fill, hairline border, large radius, a faint shadow; `add` draws inside.
pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let p = Palette::get(ui.ctx());
    Frame::NONE
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(RADIUS_XL))
        .inner_margin(Margin::same(16))
        .shadow(Shadow { offset: [0, 1], blur: 2, spread: 0, color: p.shadow.gamma_multiply(0.4) })
        .show(ui, |ui| {
            ui.style_mut().visuals.override_text_color = Some(p.card_foreground);
            add(ui)
        })
}

/// A card's title and optional description.
pub fn card_header(ui: &mut Ui, title: &str, description: Option<&str>) {
    let p = Palette::get(ui.ctx());
    ui.label(RichText::new(title).font(tokens::font(ui.ctx(), TEXT, true)).color(p.card_foreground));
    if let Some(d) = description {
        ui.label(RichText::new(d).font(tokens::font(ui.ctx(), TEXT_SM, false)).color(p.muted_foreground));
    }
}
