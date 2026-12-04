//! What people see of the app's name. Only visible text changes: data folders, the `.figcraft`
//! format, crate names, command ids and protocols keep FigCraft's names.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use egui::{CornerRadius, Painter, Pos2, Stroke, StrokeKind, pos2, vec2};

use crate::tokens::{self, Palette};

/// The app's name in titles, menus and dialogs.
pub const NAME: &str = "StudCraft Beta";
/// The name without the channel, for the wordmark.
pub const SHORT: &str = "StudCraft";
/// The upstream project StudCraft is built on, credited in About and the README.
pub const UPSTREAM: &str = "FigCraft";
pub const UPSTREAM_URL: &str = "https://github.com/storytold/figcraft";
pub const UPSTREAM_LICENSE: &str = "MIT OR Apache-2.0";

/// `text` with the upstream app name, as people see it in the interface, replaced by [`NAME`].
/// Text without it is returned as is; rewritten texts are kept for the rest of the run (a few
/// dozen interface strings per language).
pub fn visible(text: &str) -> &str {
    if !text.contains(UPSTREAM) {
        return text;
    }
    static CACHE: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let Ok(mut cache) = CACHE.get_or_init(Default::default).lock() else { return text };
    if let Some(s) = cache.get(text) {
        return s;
    }
    let s: &'static str = Box::leak(text.replace(UPSTREAM, NAME).into_boxed_str());
    cache.insert(text.to_owned(), s);
    s
}

/// [`visible`] for owned text.
pub fn visible_owned(text: String) -> String {
    if text.contains(UPSTREAM) { text.replace(UPSTREAM, NAME) } else { text }
}

/// The StudCraft wordmark: "StudCraft" with a small "Beta" pill, its left edge centred on
/// `left_center`, `size` the name's text size. Returns its width.
pub fn paint_wordmark(painter: &Painter, left_center: Pos2, size: f32, p: &Palette) -> f32 {
    let ctx = painter.ctx();
    let name = painter.layout_no_wrap(SHORT.to_owned(), tokens::font(ctx, size, true), p.foreground);
    let w = name.size().x;
    painter.galley(pos2(left_center.x, left_center.y - name.size().y / 2.0), name, p.foreground);
    let pill_text = painter.layout_no_wrap("Beta".to_owned(), tokens::font(ctx, (size * 0.6).max(9.0), true), p.muted_foreground);
    let pill = egui::Rect::from_min_size(
        pos2(left_center.x + w + size * 0.35, left_center.y - pill_text.size().y / 2.0 - 2.0),
        vec2(pill_text.size().x + 10.0, pill_text.size().y + 4.0),
    );
    painter.rect_filled(pill, CornerRadius::same(255), p.muted);
    painter.rect_stroke(pill, CornerRadius::same(255), Stroke::new(1.0, p.border), StrokeKind::Inside);
    painter.galley(pill.center() - pill_text.size() / 2.0, pill_text, p.muted_foreground);
    pill.max.x - left_center.x
}
