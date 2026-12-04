use egui::{CornerRadius, Key, Response, Sense, Shadow, Ui, vec2};

use super::focus_ring;
use crate::tokens::{self, Palette, RADIUS_LG, RADIUS_MD, TEXT};

/// shadcn Tabs list: `labels` as triggers on a muted track, the `current` one raised. Arrow keys
/// move between tabs while one has the keyboard. Returns the track's response, `changed` when the
/// current tab changed.
pub fn tabs(ui: &mut Ui, labels: &[&str], current: &mut usize) -> Response {
    let p = Palette::get(ui.ctx());
    let font = tokens::font(ui.ctx(), TEXT, true);
    let galleys: Vec<_> = labels.iter().map(|l| ui.painter().layout_no_wrap((*l).to_owned(), font.clone(), p.foreground)).collect();
    let pad = 3.0;
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 20.0).collect();
    let (track, mut resp) = ui.allocate_exact_size(vec2(widths.iter().sum::<f32>() + 2.0 * pad, 34.0), Sense::hover());
    ui.painter().rect_filled(track, CornerRadius::same(RADIUS_LG), p.muted);
    let mut x = track.min.x + pad;
    let mut picked = None;
    for (i, (label, w)) in labels.iter().zip(&widths).enumerate() {
        let r = egui::Rect::from_min_size(egui::pos2(x, track.min.y + pad), vec2(*w, track.height() - 2.0 * pad));
        x += w;
        let tr = ui.interact(r, resp.id.with(i), Sense::click());
        let active = *current == i;
        tr.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, active, *label));
        if active {
            let radius = CornerRadius::same(RADIUS_MD);
            ui.painter().add(Shadow { offset: [0, 1], blur: 3, spread: 0, color: p.shadow }.as_shape(r, radius));
            ui.painter().rect_filled(r, radius, if p.dark { p.input } else { p.background });
        }
        let ink = if active || tr.hovered() { p.foreground } else { p.muted_foreground };
        let g = &galleys[i];
        ui.painter().galley_with_override_text_color(r.center() - g.size() / 2.0, g.clone(), ink);
        if tr.has_focus() {
            focus_ring(ui, r, RADIUS_MD, p.ring);
            let n = labels.len();
            if ui.input(|inp| inp.key_pressed(Key::ArrowRight)) && n > 0 {
                picked = Some((i + 1) % n);
            } else if ui.input(|inp| inp.key_pressed(Key::ArrowLeft)) && n > 0 {
                picked = Some((i + n - 1) % n);
            }
            if let Some(k) = picked {
                ui.memory_mut(|m| m.request_focus(resp.id.with(k)));
            }
        }
        if tr.clicked() {
            picked = Some(i);
            tr.request_focus();
        }
    }
    if let Some(k) = picked
        && k != *current
    {
        *current = k;
        resp.mark_changed();
    }
    resp
}
