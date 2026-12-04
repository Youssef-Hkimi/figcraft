use egui::{CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{dim, focus_ring};
use crate::tokens::{self, CONTROL_H, Palette, RADIUS_MD, RADIUS_SM, TEXT};

/// shadcn Select: a bordered trigger showing `options[selected]` with a chevron; clicking opens a
/// list of the options, the chosen one checked. Returns the trigger's response, `changed` when
/// the choice changed.
pub fn select(ui: &mut Ui, selected: &mut usize, options: &[&str], width: f32) -> Response {
    let p = Palette::get(ui.ctx());
    let font = tokens::font(ui.ctx(), TEXT, false);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(width, CONTROL_H), Sense::click());
    let enabled = ui.is_enabled();
    let current = options.get(*selected).copied().unwrap_or("");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, current));
    let r = CornerRadius::same(RADIUS_MD);
    let fill = if resp.hovered() && enabled {
        p.accent
    } else if p.dark {
        p.input.gamma_multiply(0.3)
    } else {
        p.background
    };
    ui.painter().rect_filled(rect, r, fill);
    ui.painter().rect_stroke(rect, r, Stroke::new(1.0, p.input), StrokeKind::Inside);
    let text_r = rect.shrink2(vec2(12.0, 0.0));
    ui.painter().with_clip_rect(text_r.with_max_x(text_r.max.x - 18.0)).text(
        text_r.left_center(),
        egui::Align2::LEFT_CENTER,
        current,
        font.clone(),
        dim(p.foreground, enabled),
    );
    // Chevron down.
    let c = pos2(rect.max.x - 16.0, rect.center().y);
    let ink = Stroke::new(1.5, dim(p.muted_foreground, enabled));
    ui.painter().line_segment([pos2(c.x - 4.0, c.y - 2.0), pos2(c.x, c.y + 2.0)], ink);
    ui.painter().line_segment([pos2(c.x, c.y + 2.0), pos2(c.x + 4.0, c.y - 2.0)], ink);
    if resp.has_focus() {
        focus_ring(ui, rect, RADIUS_MD, p.ring.gamma_multiply(0.5));
    }
    let mut picked = None;
    egui::Popup::menu(&resp).width(width).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, label) in options.iter().enumerate() {
            let (row, rr) = ui.allocate_exact_size(vec2(width - 8.0, 30.0), Sense::click());
            rr.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, i == *selected, *label));
            if rr.hovered() {
                ui.painter().rect_filled(row, CornerRadius::same(RADIUS_SM), p.accent);
            }
            ui.painter().text(pos2(row.min.x + 8.0, row.center().y), egui::Align2::LEFT_CENTER, *label, font.clone(), p.popover_foreground);
            if i == *selected {
                let k = pos2(row.max.x - 14.0, row.center().y);
                let s = Stroke::new(1.5, p.popover_foreground);
                ui.painter().line_segment([pos2(k.x - 4.0, k.y), pos2(k.x - 1.0, k.y + 3.0)], s);
                ui.painter().line_segment([pos2(k.x - 1.0, k.y + 3.0), pos2(k.x + 4.0, k.y - 3.0)], s);
            }
            if rr.clicked() {
                picked = Some(i);
                ui.close();
            }
        }
    });
    if let Some(i) = picked
        && i != *selected
    {
        *selected = i;
        resp.mark_changed();
    }
    resp
}
