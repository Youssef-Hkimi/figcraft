use egui::{Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, vec2};

use super::{dim, focus_ring};
use crate::tokens::{self, CONTROL_H, CONTROL_H_SM, Palette, RADIUS_MD, TEXT, TEXT_SM};

/// shadcn's button variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Solid primary (near-black in light, near-white in dark).
    Default,
    Secondary,
    /// Border, no fill.
    Outline,
    /// No border or fill until hovered.
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Default,
    Sm,
}

/// A button in `variant` at the default size.
pub fn button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    button_sized(ui, label, variant, ButtonSize::Default)
}

/// A button in `variant` and `size`.
pub fn button_sized(ui: &mut Ui, label: &str, variant: ButtonVariant, size: ButtonSize) -> Response {
    let p = Palette::get(ui.ctx());
    let (h, text, pad) = match size {
        ButtonSize::Default => (CONTROL_H, TEXT, 12.0),
        ButtonSize::Sm => (CONTROL_H_SM, TEXT_SM, 10.0),
    };
    let font = tokens::font(ui.ctx(), text, true);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 2.0 * pad, h), Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    if ui.is_rect_visible(rect) {
        let hot = enabled && (resp.hovered() || resp.is_pointer_button_down_on());
        let (fill, ink, edge) = colors(&p, variant, hot);
        let r = CornerRadius::same(RADIUS_MD);
        ui.painter().rect_filled(rect, r, dim(fill, enabled));
        if let Some(edge) = edge {
            ui.painter().rect_stroke(rect, r, Stroke::new(1.0, dim(edge, enabled)), StrokeKind::Inside);
        }
        let at = rect.center() - galley.size() / 2.0;
        ui.painter().galley(at, galley, dim(ink, enabled));
        if resp.has_focus() {
            focus_ring(ui, rect, RADIUS_MD, p.ring);
        }
    }
    resp
}

/// (fill, text, border) of `variant`, `hot` while hovered or pressed.
fn colors(p: &Palette, variant: ButtonVariant, hot: bool) -> (Color32, Color32, Option<Color32>) {
    match variant {
        ButtonVariant::Default => (if hot { p.primary_hover } else { p.primary }, p.primary_foreground, None),
        ButtonVariant::Secondary => (if hot { p.secondary_hover } else { p.secondary }, p.secondary_foreground, None),
        ButtonVariant::Outline => (if hot { p.accent } else { p.background }, if hot { p.accent_foreground } else { p.foreground }, Some(p.input)),
        ButtonVariant::Ghost => (if hot { p.accent } else { Color32::TRANSPARENT }, if hot { p.accent_foreground } else { p.foreground }, None),
        ButtonVariant::Destructive => (if hot { p.destructive.gamma_multiply(0.9) } else { p.destructive }, p.destructive_foreground, None),
    }
}
