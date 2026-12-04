use egui::{CornerRadius, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2};

use super::focus_ring;
use crate::tokens::{self, CONTROL_H, Palette, RADIUS_MD, TEXT};

/// shadcn Input: a bordered single-line text field `width` wide with a `placeholder`. Returns the
/// text edit's response (`changed` while typing, `lost_focus` on Enter or leaving).
pub fn input(ui: &mut Ui, text: &mut String, placeholder: &str, width: f32) -> Response {
    let p = Palette::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::hover());
    let fill = if p.dark { p.input.gamma_multiply(0.3) } else { p.background };
    let r = CornerRadius::same(RADIUS_MD);
    ui.painter().rect_filled(rect, r, fill);
    let font = tokens::font(ui.ctx(), TEXT, false);
    let edit = TextEdit::singleline(text)
        .frame(egui::Frame::NONE)
        .font(font)
        .text_color(p.foreground)
        .hint_text(egui::RichText::new(placeholder).color(p.muted_foreground))
        .desired_width(width - 20.0);
    let inner = rect.shrink2(vec2(10.0, (CONTROL_H - 18.0) / 2.0));
    let resp = ui.put(inner, edit);
    ui.painter().rect_stroke(rect, r, Stroke::new(1.0, if resp.has_focus() { p.ring } else { p.input }), StrokeKind::Inside);
    if resp.has_focus() {
        focus_ring(ui, rect, RADIUS_MD, p.ring.gamma_multiply(0.5));
    }
    resp
}
