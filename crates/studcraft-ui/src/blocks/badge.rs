use egui::{Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, vec2};

use crate::tokens::{self, Palette, TEXT_XS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Outline,
    Destructive,
}

/// A small pill label (shadcn Badge).
pub fn badge(ui: &mut Ui, text: &str, variant: BadgeVariant) -> Response {
    let p = Palette::get(ui.ctx());
    let (fill, ink, edge) = match variant {
        BadgeVariant::Default => (p.primary, p.primary_foreground, None),
        BadgeVariant::Secondary => (p.secondary, p.secondary_foreground, None),
        BadgeVariant::Outline => (Color32::TRANSPARENT, p.foreground, Some(p.border)),
        BadgeVariant::Destructive => (p.destructive, p.destructive_foreground, None),
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), tokens::font(ui.ctx(), TEXT_XS, true), ink);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 16.0, 20.0), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    let r = CornerRadius::same(10);
    ui.painter().rect_filled(rect, r, fill);
    if let Some(edge) = edge {
        ui.painter().rect_stroke(rect, r, Stroke::new(1.0, edge), StrokeKind::Inside);
    }
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ink);
    resp
}
