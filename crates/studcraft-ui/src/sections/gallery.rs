//! Gallery: the open file's screens and reusable pieces as cards (picture, size, Roblox device,
//! device check, where a piece is used), with search and a kind filter. From
//! `studcraft.gallery.list {check: true}`; the pictures come from the app (`thumb`).

use egui::{Rect, Ui, vec2};
use serde_json::{Value, json};

use super::{Action, Tr, header, n, note, s, text, vcard};
use crate::blocks::{BadgeVariant, ButtonSize, ButtonVariant, badge, button, button_sized, input, tabs};
use crate::tokens::Palette;

/// The search text and filter, kept by the app between frames.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub query: String,
    /// 0 all, 1 screens, 2 pieces.
    pub filter: usize,
}

const CARD_W: f32 = 260.0;
const THUMB_H: f32 = 150.0;

fn device_name(id: &str, tr: Tr) -> String {
    match id {
        "pc" => tr("PC").into(),
        "phone" => tr("Phone").into(),
        "console" => tr("Console").into(),
        other => other.into(),
    }
}

/// Draw the Gallery from `list`; `thumb` paints item `id`'s picture into a rect.
pub fn show(ui: &mut Ui, list: &Value, state: &mut State, tr: Tr, thumb: &mut dyn FnMut(&mut Ui, u64, Rect)) -> Option<Action> {
    let mut act = None;
    let counts = &list["counts"];
    header(ui, tr("Gallery"), &format!("{} {}  ·  {} {}", n(counts, "screens"), tr("screens"), n(counts, "components"), tr("reusable pieces")));
    ui.horizontal(|ui| {
        input(ui, &mut state.query, tr("Search by name"), 240.0);
        ui.add_space(8.0);
        tabs(ui, &[tr("All"), tr("Screens"), tr("Pieces")], &mut state.filter);
    });
    ui.add_space(16.0);
    let q = state.query.trim().to_lowercase();
    let items: Vec<&Value> = list["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|i| match state.filter {
            1 => s(i, "kind") == "screen",
            2 => s(i, "kind") == "component",
            _ => true,
        })
        .filter(|i| q.is_empty() || s(i, "name").to_lowercase().contains(&q))
        .collect();
    if items.is_empty() {
        if n(counts, "screens") + n(counts, "components") == 0 {
            text(ui, tr("No screens yet. Make one for a Roblox device:"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (device, label) in [("pc", tr("New PC screen")), ("phone", tr("New phone screen")), ("console", tr("New console screen"))] {
                    if button(ui, label, ButtonVariant::Outline).clicked() {
                        act = Some(Action::NewScreen(device));
                    }
                }
            });
        } else {
            note(ui, tr("Nothing matches the search."));
        }
        return act;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(16.0, 16.0);
        for item in items {
            if let Some(a) = item_card(ui, item, tr, thumb) {
                act = Some(a);
            }
        }
    });
    act
}

fn item_card(ui: &mut Ui, item: &Value, tr: Tr, thumb: &mut dyn FnMut(&mut Ui, u64, Rect)) -> Option<Action> {
    let p = Palette::get(ui.ctx());
    let mut act = None;
    let id = n(item, "id");
    let screen = s(item, "kind") == "screen";
    vcard(ui, CARD_W, |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(CARD_W, THUMB_H), egui::Sense::hover());
        ui.painter().rect_filled(rect, egui::CornerRadius::same(crate::tokens::RADIUS_MD), p.muted);
        thumb(ui, id, rect.shrink(8.0));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            text(ui, s(item, "name"));
            badge(ui, if screen { tr("Screen") } else { tr("Piece") }, BadgeVariant::Secondary);
        });
        let size = format!("{} × {}", item["width"].as_f64().unwrap_or(0.0).round(), item["height"].as_f64().unwrap_or(0.0).round());
        let mut line = format!("{size}  ·  {}", s(item, "pageName"));
        if let Some(d) = item["device"].as_str() {
            line = format!("{} {}  ·  {line}", device_name(d, tr), tr("screen"));
        }
        if !screen {
            line = format!("{line}  ·  {} {}", tr("used"), n(item, "uses"));
            if let Some(v) = item["variants"].as_u64() {
                line = format!("{line}  ·  {v} {}", tr("variants"));
            }
        }
        note(ui, &line);
        if screen {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for d in item["check"]["devices"].as_array().into_iter().flatten() {
                    let problems = n(d, "problems");
                    let ok = d["passed"].as_bool().unwrap_or(false);
                    let name = device_name(s(d, "id"), tr);
                    if ok {
                        badge(ui, &format!("{name} ✓"), BadgeVariant::Outline);
                    } else {
                        badge(ui, &format!("{name}: {problems} {}", tr("problems")), BadgeVariant::Destructive);
                    }
                }
                if let Some(e) = item["check"]["error"].as_str() {
                    note(ui, e);
                }
            });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button_sized(ui, tr("Show on canvas"), ButtonVariant::Default, ButtonSize::Sm).clicked() {
                act = Some(Action::run("studcraft.gallery.show", json!({"id": id})));
            }
            if screen && button_sized(ui, tr("Copy Luau"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                act = Some(Action::Run { command: "studcraft.export.roblox", params: json!({"id": id, "format": "luau"}), copy: Some("code") });
            }
            if button_sized(ui, tr("Copy name"), ButtonVariant::Ghost, ButtonSize::Sm).clicked() {
                act = Some(Action::Copy(s(item, "name").to_string()));
            }
        });
    });
    act
}
