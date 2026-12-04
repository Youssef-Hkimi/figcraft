//! Style: the open file's colour, text and effect styles and its most used colours, read only.
//! From `studcraft.style.get`. v4's locked style, shape controls and versions aren't built.

use egui::{RichText, Ui, vec2};
use serde_json::Value;

use super::{Action, Tr, header, hex_color, n, note, s, subheading, swatch, text};
use crate::blocks::{ButtonVariant, button, card};
use crate::tokens::{self, Palette};

/// Draw Style from `style` (null: no file open).
pub fn show(ui: &mut Ui, style: &Value, tr: Tr) -> Option<Action> {
    let mut act = None;
    header(ui, tr("Style"), tr("Read from the open file's styles. Agents get the same text with studcraft.style.describe."));
    if style.is_null() {
        note(ui, tr("No file is open."));
        return None;
    }
    ui.horizontal(|ui| {
        if button(ui, tr("Copy style description for my agent"), ButtonVariant::Default).clicked() {
            act = Some(Action::copy_from("studcraft.style.describe", "text"));
        }
        if button(ui, tr("Refresh"), ButtonVariant::Ghost).clicked() {
            act = Some(Action::Refresh);
        }
    });
    ui.add_space(8.0);
    note(ui, tr("Read only: make and edit styles in the Design panel. A locked style with versions (as in the prototype) is not built yet."));

    subheading(ui, tr("Colour styles"));
    colours(ui, style["colors"].as_array(), |c| (s(c, "name").to_string(), c["hex"].as_str().map_or_else(|| s(c, "kind").to_string(), str::to_string)), tr);

    subheading(ui, tr("Text styles"));
    let text_styles = style["text"].as_array().cloned().unwrap_or_default();
    if text_styles.is_empty() {
        note(ui, tr("None yet."));
    }
    let p = Palette::get(ui.ctx());
    for t in &text_styles {
        card(ui, |ui| {
            ui.set_width(ui.available_width().min(640.0));
            let size = t["size"].as_f64().unwrap_or(14.0) as f32;
            ui.label(RichText::new(s(t, "name")).size(size.clamp(11.0, 32.0)).color(p.foreground));
            note(ui, &format!("{} {}  ·  {} px  ·  {} {}", s(t, "family"), s(t, "style"), size, tr("line height"), s(t, "lineHeight")));
        });
        ui.add_space(6.0);
    }

    let effects = style["effects"].as_array().cloned().unwrap_or_default();
    if !effects.is_empty() {
        subheading(ui, tr("Effect styles"));
        for e in &effects {
            let kinds: Vec<&str> = e["effects"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            text(ui, &format!("{}: {}", s(e, "name"), kinds.join(", ")));
        }
    }

    subheading(ui, tr("Colours used most"));
    colours(ui, style["used"].as_array(), |u| (format!("{}: {}", tr("Layers"), n(u, "layers")), s(u, "hex").to_string()), tr);
    act
}

/// A wrapping grid of swatches with two lines under each.
fn colours(ui: &mut Ui, list: Option<&Vec<Value>>, label: impl Fn(&Value) -> (String, String), tr: Tr) {
    let list = list.cloned().unwrap_or_default();
    if list.is_empty() {
        note(ui, tr("None yet."));
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
        for c in &list {
            let (top, bottom) = label(c);
            ui.allocate_ui(vec2(96.0, 96.0), |ui| {
                ui.vertical(|ui| {
                    let color = hex_color(&bottom).unwrap_or(Palette::get(ui.ctx()).muted);
                    swatch(ui, color, 48.0, &format!("{top} {bottom}"));
                    ui.label(RichText::new(&top).font(tokens::font(ui.ctx(), tokens::TEXT_SM, true)));
                    note(ui, &bottom);
                });
            });
        }
    });
}
