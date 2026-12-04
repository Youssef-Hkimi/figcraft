//! Home: the open file and its numbers, quick actions, whether agents may use the window (with a
//! three-step guide while they may not), skills and rules. From `studcraft.home.summary`.

use egui::Ui;
use serde_json::{Value, json};

use super::{Action, Tr, header, n, note, s, subheading, text, vcard};
use crate::blocks::{BadgeVariant, ButtonSize, ButtonVariant, badge, button, button_sized, card, card_header};

/// Draw Home from `summary`; returns what was clicked.
pub fn show(ui: &mut Ui, summary: &Value, tr: Tr) -> Option<Action> {
    let mut act = None;
    let doc = &summary["document"];
    let line = if doc.is_object() {
        format!("{} {}  ·  {} {}  ·  {} {}", tr("Open file:"), s(doc, "name"), n(doc, "screens"), tr("screens"), n(doc, "components"), tr("reusable pieces"))
    } else {
        tr("No file is open. Make a screen to start one.").to_string()
    };
    header(ui, tr("Home"), &line);

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if button(ui, tr("Copy instructions for my agent"), ButtonVariant::Default).clicked() {
            act = Some(Action::copy_from("studcraft.home.instructions", "text"));
        }
        for (device, label) in [("pc", tr("New PC screen")), ("phone", tr("New phone screen")), ("console", tr("New console screen"))] {
            if button(ui, label, ButtonVariant::Outline).clicked() {
                act = Some(Action::NewScreen(device));
            }
        }
        if button(ui, tr("Open Gallery"), ButtonVariant::Ghost).clicked() {
            act = Some(Action::Section("gallery"));
        }
    });
    ui.add_space(16.0);

    let agents = summary["agents"]["allowed"].as_bool().unwrap_or(false);
    card(ui, |ui| {
        ui.set_width(ui.available_width().min(760.0));
        ui.horizontal(|ui| {
            card_header(ui, tr("Your AI agent"), None);
            if agents {
                badge(ui, tr("Allowed"), BadgeVariant::Default);
            } else {
                badge(ui, tr("Off"), BadgeVariant::Outline);
            }
        });
        ui.add_space(6.0);
        if agents {
            text(ui, tr("Agents may use this window: Claude, Codex or another MCP client reach it through figcraft-cli mcp."));
            ui.add_space(8.0);
            if button_sized(ui, tr("Connections"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                act = Some(Action::Section("connections"));
            }
        } else {
            note(ui, tr("Three steps to let an agent build screens here:"));
            ui.add_space(6.0);
            let steps: [(&str, &str, Action); 3] = [
                ("1", tr("Turn on \"Let AI agents use StudCraft\" in Connections."), Action::run("studcraft.connections.agents", json!({"on": true}))),
                ("2", tr("Add StudCraft to your agent (Claude Code command)."), Action::Section("connections")),
                ("3", tr("Paste the instructions into your agent's chat."), Action::copy_from("studcraft.home.instructions", "text")),
            ];
            let labels = [tr("Turn on"), tr("Open Connections"), tr("Copy instructions")];
            for ((num, what, action), label) in steps.into_iter().zip(labels) {
                ui.horizontal(|ui| {
                    badge(ui, num, BadgeVariant::Secondary);
                    text(ui, what);
                    if button_sized(ui, label, ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                        act = Some(action);
                    }
                });
                ui.add_space(4.0);
            }
        }
    });
    ui.add_space(16.0);

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(16.0, 16.0);
        let sk = &summary["skills"];
        vcard(ui, 240.0, |ui| {
            card_header(ui, tr("Skills and rules"), Some(tr("Markdown files agents read before designing")));
            ui.add_space(6.0);
            text(ui, &format!("{} {}  ·  {} {}", n(sk, "skills"), tr("skills"), n(sk, "rules"), tr("rules")));
            if n(sk, "examples") > 0 {
                note(ui, &format!("{} {}", n(sk, "examples"), tr("of them are format examples, not real guidance")));
            }
            if n(sk, "warnings") > 0 {
                note(ui, &format!("{} {}", n(sk, "warnings"), tr("files skipped: see studcraft.skills.list")));
            }
        });
        vcard(ui, 240.0, |ui| {
            card_header(ui, tr("Screens"), Some(tr("Every screen and reusable piece of the open file")));
            ui.add_space(6.0);
            text(ui, &format!("{} {}  ·  {} {}", n(doc, "screens"), tr("screens"), n(doc, "components"), tr("pieces")));
            if button_sized(ui, tr("Open Gallery"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                act = Some(Action::Section("gallery"));
            }
        });
        vcard(ui, 240.0, |ui| {
            card_header(ui, tr("Style"), Some(tr("The open file's colours and type")));
            ui.add_space(6.0);
            if button_sized(ui, tr("Open Style"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                act = Some(Action::Section("style"));
            }
        });
    });
    subheading(ui, tr("Activity"));
    note(ui, tr("Not built yet: StudCraft doesn't keep a log of what agents did in a file."));
    act
}
