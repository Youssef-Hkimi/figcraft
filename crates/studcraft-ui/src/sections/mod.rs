//! StudCraft's start-screen sections (phase 5): Home, Gallery, Style and Connections. Each draws
//! from the JSON its `studcraft.*` command returns (`crates/studcraft-sections`) and hands back
//! what was clicked as an [`Action`]; the app runs it (`crates/ui-egui/src/studcraft.rs`). Nothing
//! here reads the document, so a section shows exactly what an agent gets.

pub mod connections;
pub mod gallery;
pub mod home;
pub mod style;

use egui::{Color32, CornerRadius, RichText, Ui, vec2};
use serde_json::Value;

use crate::tokens::{self, Palette, TEXT, TEXT_SM, TEXT_TITLE};

/// The app's translation function (English is the key).
pub type Tr = fn(&str) -> &str;

/// What a click asks the app to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Run a command; with `copy`, put the result's field of that name on the clipboard.
    Run { command: &'static str, params: Value, copy: Option<&'static str> },
    /// Put this text on the clipboard.
    Copy(String),
    /// Show another section.
    Section(&'static str),
    /// A new screen for a Roblox device (in a new file when none is open).
    NewScreen(&'static str),
    /// Read the section's data again.
    Refresh,
}

impl Action {
    pub fn run(command: &'static str, params: Value) -> Self {
        Self::Run { command, params, copy: None }
    }
    pub fn copy_from(command: &'static str, field: &'static str) -> Self {
        Self::Run { command, params: Value::Object(Default::default()), copy: Some(field) }
    }
}

/// A section's title and one line under it.
pub(crate) fn header(ui: &mut Ui, title: &str, line: &str) {
    let p = Palette::get(ui.ctx());
    ui.label(RichText::new(title).font(tokens::font(ui.ctx(), TEXT_TITLE + 6.0, true)).color(p.foreground));
    ui.add_space(2.0);
    ui.label(RichText::new(line).font(tokens::font(ui.ctx(), TEXT, false)).color(p.muted_foreground));
    ui.add_space(16.0);
}

/// A card of `width` whose contents stack top to bottom, also inside a wrapping row.
pub(crate) fn vcard<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    crate::blocks::card(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(width);
            add(ui)
        })
        .inner
    })
    .inner
}

/// A small heading inside a section.
pub(crate) fn subheading(ui: &mut Ui, text: &str) {
    let p = Palette::get(ui.ctx());
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(tokens::font(ui.ctx(), TEXT_TITLE - 2.0, true)).color(p.foreground));
    ui.add_space(6.0);
}

/// Muted small text (notes, paths, what isn't built).
pub(crate) fn note(ui: &mut Ui, text: &str) {
    let p = Palette::get(ui.ctx());
    ui.label(RichText::new(text).font(tokens::font(ui.ctx(), TEXT_SM, false)).color(p.muted_foreground));
}

/// Body text.
pub(crate) fn text(ui: &mut Ui, text: &str) {
    let p = Palette::get(ui.ctx());
    ui.label(RichText::new(text).font(tokens::font(ui.ctx(), TEXT, false)).color(p.foreground));
}

/// `#RRGGBB` or `#RRGGBBAA` as a colour.
pub fn hex_color(hex: &str) -> Option<Color32> {
    let h = hex.trim_start_matches('#');
    let byte = |i: usize| h.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok());
    match h.len() {
        6 => Some(Color32::from_rgb(byte(0)?, byte(2)?, byte(4)?)),
        8 => Some(Color32::from_rgba_unmultiplied(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
        _ => None,
    }
}

/// A colour square with a hairline border (so white shows on white).
pub(crate) fn swatch(ui: &mut Ui, color: Color32, size: f32, name: &str) -> egui::Response {
    let p = Palette::get(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, name));
    let r = CornerRadius::same(tokens::RADIUS_MD);
    ui.painter().rect_filled(rect, r, color);
    ui.painter().rect_stroke(rect, r, egui::Stroke::new(1.0, p.border), egui::StrokeKind::Inside);
    resp
}

/// A string field of `v`, or "".
pub(crate) fn s<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// A count field of `v`, or 0.
pub(crate) fn n(v: &Value, key: &str) -> u64 {
    v.get(key).and_then(Value::as_u64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colours_parse_and_junk_does_not() {
        assert_eq!(hex_color("#FF0000"), Some(Color32::from_rgb(255, 0, 0)));
        assert!(hex_color("#00000080").is_some_and(|c| c.a() < 255));
        assert_eq!(hex_color("#GG0000"), None);
        assert_eq!(hex_color("red"), None);
    }
}
