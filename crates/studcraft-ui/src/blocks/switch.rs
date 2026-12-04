use egui::{CornerRadius, Response, Sense, Ui, pos2, vec2};

use super::{dim, focus_ring};
use crate::tokens::{self, Palette, TEXT};

/// shadcn Switch: a pill track with a sliding thumb, and an optional label to its right (clicking
/// the label toggles too). Returns the response, `changed` when `on` flipped.
pub fn switch(ui: &mut Ui, on: &mut bool, label: Option<&str>) -> Response {
    let p = Palette::get(ui.ctx());
    let track_size = vec2(32.0, 18.0);
    let galley = label.map(|l| ui.painter().layout_no_wrap(l.to_owned(), tokens::font(ui.ctx(), TEXT, true), p.foreground));
    let label_w = galley.as_ref().map_or(0.0, |g| g.size().x + 8.0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(track_size.x + label_w, 24.0), Sense::click());
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, enabled, *on, label.unwrap_or("")));
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let track = egui::Rect::from_min_size(pos2(rect.min.x, rect.center().y - track_size.y / 2.0), track_size);
    let fill = if *on { p.primary } else { p.input };
    ui.painter().rect_filled(track, CornerRadius::same(9), dim(fill, enabled));
    let thumb_x = egui::lerp(track.min.x + 9.0..=track.max.x - 9.0, t);
    let thumb = if p.dark { if *on { p.primary_foreground } else { p.foreground } } else { p.background };
    ui.painter().circle_filled(pos2(thumb_x, track.center().y), 7.0, dim(thumb, enabled));
    if let Some(g) = galley {
        ui.painter().galley(pos2(track.max.x + 8.0, rect.center().y - g.size().y / 2.0), g, dim(p.foreground, enabled));
    }
    if resp.has_focus() {
        focus_ring(ui, track, 9, p.ring);
    }
    resp
}
