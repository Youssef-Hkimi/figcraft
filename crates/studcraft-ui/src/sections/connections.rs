//! Connections: StudCraft's own "Let AI agents use StudCraft" switch with the window's live link
//! status, the setup lines for Claude Code, Codex and other MCP clients, and the Roblox Studio
//! plugin. From `studcraft.connections.get` plus the link status the app adds.

use egui::Ui;
use serde_json::{Value, json};

use super::{Action, Tr, header, n, note, s, text};
use crate::blocks::{BadgeVariant, ButtonSize, ButtonVariant, badge, button_sized, card, card_header, switch};

/// The window's agents link, as the app knows it.
#[derive(Clone, Debug, Default)]
pub struct Link {
    /// The loopback port agents connect on while the channel runs.
    pub port: Option<u16>,
    /// The window was started with `--control`: that channel is for scripts, agents aren't served.
    pub launch_flags: bool,
    pub problem: Option<String>,
}

/// Draw Connections from `data`.
pub fn show(ui: &mut Ui, data: &Value, link: &Link, tr: Tr) -> Option<Action> {
    let mut act = None;
    header(ui, tr("Connections"), tr("How AI agents and Roblox Studio reach StudCraft. Everything stays on this PC."));
    let width = ui.available_width().min(760.0);

    let allowed = data["agents"]["allowed"].as_bool().unwrap_or(false);
    card(ui, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            card_header(ui, tr("AI agents"), Some(tr("Claude, Codex or any MCP client, through figcraft-cli mcp")));
        });
        ui.add_space(8.0);
        let mut on = allowed;
        if switch(ui, &mut on, Some(tr("Let AI agents use StudCraft"))).changed() {
            act = Some(Action::run("studcraft.connections.agents", json!({"on": on})));
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            match (link.launch_flags, link.port, allowed) {
                (true, _, _) => {
                    badge(ui, tr("Script channel"), BadgeVariant::Secondary);
                    note(ui, tr("This window was started with --control: scripts drive it on that port; agents aren't served."));
                }
                (false, Some(port), _) => {
                    badge(ui, tr("Ready"), BadgeVariant::Default);
                    note(ui, &format!("{} {port}", tr("Agents can connect now (loopback, signed in with a token). Port")));
                }
                (false, None, true) => {
                    badge(ui, tr("Starting"), BadgeVariant::Secondary);
                    note(ui, tr("Allowed; the agents channel starts within a second or two."));
                }
                (false, None, false) => {
                    badge(ui, tr("Off"), BadgeVariant::Outline);
                    note(ui, tr("Agents can't use this window. figcraft-cli mcp then works without a window (headless)."));
                }
            }
        });
        if let Some(p) = &link.problem {
            note(ui, p);
        }
        ui.add_space(10.0);
        let cli = &data["cli"];
        if cli["found"].as_bool().unwrap_or(false) {
            note(ui, &format!("{} {}", tr("Agent program:"), s(cli, "path")));
        } else {
            note(ui, &format!("{} {}", tr("figcraft-cli wasn't found next to StudCraft; build or install it first:"), s(cli, "path")));
        }
        ui.add_space(8.0);
        let rows: [(&str, &str, Action); 3] = [
            (tr("Claude Code"), tr("One command in a terminal"), Action::Copy(s(data, "claudeCommand").to_string())),
            (tr("Codex"), tr("Add to ~/.codex/config.toml"), Action::Copy(s(data, "codexConfig").to_string())),
            (tr("Other MCP client"), tr("The usual mcpServers JSON"), Action::Copy(serde_json::to_string_pretty(&data["mcpConfig"]).unwrap_or_default())),
        ];
        for (name, how, copy) in rows {
            ui.horizontal(|ui| {
                text(ui, name);
                note(ui, how);
                if button_sized(ui, tr("Copy"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
                    act = Some(copy);
                }
            });
            ui.add_space(4.0);
        }
        ui.add_space(6.0);
        let sk = &data["skills"];
        note(ui, &format!("{} {} {}  ·  {}", tr("Agents read"), n(sk, "count"), tr("skills and rules (studcraft://skills)"), s(sk, "root")));
    });
    ui.add_space(16.0);

    let studio = &data["studio"];
    card(ui, |ui| {
        ui.set_width(width);
        ui.horizontal(|ui| {
            card_header(ui, tr("Roblox Studio"), Some(tr("The StudCraft plugin builds exported screens in StarterGui")));
            if studio["installed"].as_bool().unwrap_or(false) {
                badge(ui, tr("Plugin installed"), BadgeVariant::Default);
            } else {
                badge(ui, tr("Plugin not installed"), BadgeVariant::Outline);
            }
        });
        ui.add_space(8.0);
        note(ui, &format!("{} {}", tr("Plugins folder:"), s(studio, "pluginsFolder")));
        if studio["plugin"].is_null() {
            note(ui, tr("The plugin file wasn't found next to StudCraft."));
        }
        ui.add_space(6.0);
        if button_sized(ui, tr("Install plugin"), ButtonVariant::Outline, ButtonSize::Sm).clicked() {
            act = Some(Action::run("studcraft.connections.installPlugin", json!({})));
        }
        ui.add_space(6.0);
        note(ui, tr("Screens go to Studio by file for now (Gallery > Copy Luau, or the plugin's Import GUI). No live link yet."));
    });
    act
}
