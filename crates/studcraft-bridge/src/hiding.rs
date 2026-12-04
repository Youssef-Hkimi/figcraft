//! StudCraft's hidden list and Roblox mode (`studcraft.toml`, read by `studcraft-core`): the
//! FigCraft features the beta doesn't show are left out wherever the interface lists FigCraft's
//! commands (the Actions palette, the right-click menu, the Design panel's menus and tabs), and
//! their keys say so instead of running them. Hidden, never deleted: agents can still run them.

use studcraft_core::Settings;

use crate::Bridge;
use crate::context_menu::MenuEntry;

impl Bridge {
    /// The settings in use: the ones set with [`set_settings`](Self::set_settings), else the app's
    /// `studcraft.toml` as `studcraft-core` read it (none in test binaries: nothing hidden).
    pub(crate) fn settings(&self) -> Settings {
        self.settings.clone().unwrap_or_else(studcraft_core::settings)
    }

    /// Use `settings` instead of the app's (`None`: the app's again).
    pub fn set_settings(&mut self, settings: Option<Settings>) {
        self.settings = settings;
    }

    /// Whether the feature or command `id` shows (an entry hides the id and every id under it).
    pub(crate) fn shown(&self, id: &str) -> bool {
        self.settings().is_enabled(id)
    }

    /// Roblox mode: Roblox's devices on the Frame tool, the device tabs and the Roblox checks.
    pub fn roblox_mode(&self) -> bool {
        self.settings().roblox
    }
}

/// `items` without the hidden ones (a submenu left empty goes too), with no separator first,
/// last or twice in a row.
pub(crate) fn visible_entries(s: &Settings, items: Vec<MenuEntry>) -> Vec<MenuEntry> {
    let mut out: Vec<MenuEntry> = Vec::with_capacity(items.len());
    for e in items {
        let e = match e {
            MenuEntry::Item { ref id, .. } if !s.is_enabled(id) => continue,
            MenuEntry::Submenu { label, enabled, why, items } => {
                let items = visible_entries(s, items);
                if items.is_empty() {
                    continue;
                }
                MenuEntry::Submenu { label, enabled, why, items }
            }
            e => e,
        };
        if matches!(e, MenuEntry::Separator) && out.last().is_none_or(|l| matches!(l, MenuEntry::Separator)) {
            continue;
        }
        out.push(e);
    }
    if matches!(out.last(), Some(MenuEntry::Separator)) {
        out.pop();
    }
    out
}
