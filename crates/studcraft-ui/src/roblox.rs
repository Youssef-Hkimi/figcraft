//! Roblox mode's drawn parts: a device preview (the screen, what covers it, where the design lands
//! and which layers have problems) and a finding row. Colours come from [`Palette`]; a problem is
//! also told by its icon letter and its words, never by colour alone.

use egui::{Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use studcraft_core::roblox::{self, Device, Finding, Item, Placement, Severity};

use crate::blocks::focus_ring;
use crate::tokens::{self, Palette, RADIUS_MD, RADIUS_SM, TEXT_SM, TEXT_XS};

/// Draw `d`'s screen `width` wide with the placed design: the area outside the safe part shaded,
/// the phone's touch controls outlined, every layer's box, failing layers in red and warnings in
/// amber. Returns the drawing's response (an image with a name saying the result).
pub fn device_preview(ui: &mut Ui, d: &Device, p: &Placement, items: &[Item], findings: &[Finding], width: f32) -> Response {
    let pal = Palette::get(ui.ctx());
    let k = width / d.width as f32;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, d.height as f32 * k), Sense::hover());
    let fails = findings.iter().filter(|f| f.severity == Severity::Fail).count();
    let warns = findings.len() - fails;
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, preview_name(d, fails, warns)));
    let at =
        |r: &roblox::Rect| Rect::from_min_size(pos2(rect.min.x + r.x as f32 * k, rect.min.y + r.y as f32 * k), vec2(r.w as f32 * k, r.h as f32 * k));
    let painter = ui.painter_at(rect);
    // The whole screen is shaded; the safe area is drawn clear on top of it.
    painter.rect_filled(rect, CornerRadius::same(RADIUS_SM), pal.muted);
    painter.rect_filled(at(&p.safe), CornerRadius::ZERO, pal.background);
    if d.top_inset > 0.0 {
        let bar = Rect::from_min_size(rect.min, vec2(rect.width(), d.top_inset as f32 * k));
        painter.text(
            bar.left_center() + vec2(6.0, 0.0),
            Align2::LEFT_CENTER,
            "Top bar",
            tokens::font(ui.ctx(), TEXT_XS - 2.0, false),
            pal.muted_foreground,
        );
    }
    for z in roblox::controls(d) {
        painter.rect_stroke(at(&z.rect), CornerRadius::same(255), Stroke::new(1.0, pal.border_strong), StrokeKind::Inside);
    }
    painter.rect_filled(at(&p.root), CornerRadius::ZERO, pal.card);
    painter.rect_stroke(at(&p.root), CornerRadius::ZERO, Stroke::new(1.0, pal.border_strong), StrokeKind::Inside);
    let s = p.scale;
    for it in items.iter().filter(|i| i.depth > 0) {
        let r = roblox::Rect::new(p.root.x + it.rect.x * s, p.root.y + it.rect.y * s, it.rect.w * s, it.rect.h * s);
        let worst = findings.iter().filter(|f| f.node == it.id).map(|f| f.severity).min_by_key(|s| matches!(s, Severity::Warn));
        let (stroke, fill) = match worst {
            Some(Severity::Fail) => (Stroke::new(1.5, pal.destructive), pal.destructive.gamma_multiply(0.15)),
            Some(Severity::Warn) => (Stroke::new(1.5, pal.warning), pal.warning.gamma_multiply(0.15)),
            None => (Stroke::new(0.75, pal.border), Color32::TRANSPARENT),
        };
        painter.rect_filled(at(&r), CornerRadius::ZERO, fill);
        painter.rect_stroke(at(&r), CornerRadius::ZERO, stroke, StrokeKind::Inside);
    }
    painter.rect_stroke(rect, CornerRadius::same(RADIUS_SM), Stroke::new(1.0, pal.border_strong), StrokeKind::Inside);
    resp
}

/// The preview's accessible name: the device and its result.
pub fn preview_name(d: &Device, fails: usize, warns: usize) -> String {
    match (fails, warns) {
        (0, 0) => format!("{} preview: passes", d.name),
        (0, w) => format!("{} preview: passes, {w} to look at", d.name),
        (f, w) => format!("{} preview: {f} problem(s), {w} to look at", d.name),
    }
}

/// One finding: a round mark (`!` fails, `i` warns), the message and the fix, wrapped to `width`.
/// Clickable (the caller selects the layer); keyboard-focusable with a focus ring.
pub fn finding_row(ui: &mut Ui, f: &Finding, width: f32) -> Response {
    let pal = Palette::get(ui.ctx());
    let (mark, tone) = match f.severity {
        Severity::Fail => ("!", pal.destructive),
        Severity::Warn => ("i", pal.warning),
    };
    let text_w = (width - 30.0).max(40.0);
    let msg = ui.painter().layout(f.message.clone(), tokens::font(ui.ctx(), TEXT_SM, true), pal.foreground, text_w);
    let fix = ui.painter().layout(f.fix.clone(), tokens::font(ui.ctx(), TEXT_XS, false), pal.muted_foreground, text_w);
    let h = msg.size().y + fix.size().y + 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, h), Sense::click());
    let kind = if f.severity == Severity::Fail { "Problem" } else { "Look at" };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{kind}: {}. {}", f.message, f.fix)));
    if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS_MD), pal.accent);
    }
    if resp.has_focus() {
        focus_ring(ui, rect, RADIUS_MD, pal.ring);
    }
    let c = pos2(rect.min.x + 14.0, rect.min.y + 6.0 + msg.size().y / 2.0);
    ui.painter().circle_filled(c, 7.0, tone);
    ui.painter().text(c, Align2::CENTER_CENTER, mark, tokens::font(ui.ctx(), TEXT_XS, true), pal.destructive_foreground);
    let x = rect.min.x + 28.0;
    ui.painter().galley(pos2(x, rect.min.y + 6.0), msg.clone(), pal.foreground);
    ui.painter().galley(pos2(x, rect.min.y + 8.0 + msg.size().y), fix, pal.muted_foreground);
    resp
}
