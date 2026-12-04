//! STUDCRAFT: StudCraft-owned adapter (phase 3). FigCraft's theme, About window, tabs, dialogs
//! and toast call these through one-line `// STUDCRAFT:` hooks; the values come from
//! `studcraft_ui` (its `tokens.rs` is the single theme-token file). See STUDCRAFT.md.

use egui::{Context, Rect, Ui};
use studcraft_ui::Palette;

use crate::theme::Tokens;

/// FigCraft's tokens with StudCraft's shadcn-like values: neutral surfaces, text and controls
/// from the shadcn palette, the blue only for selection. Keeps FigCraft's component purple,
/// guides and grips.
pub(crate) fn restyle(t: Tokens) -> Tokens {
    let p = if t.dark { Palette::dark() } else { Palette::light() };
    Tokens {
        sc: p,
        bg: p.background,
        panel: if t.dark { p.card } else { p.background },
        canvas: if t.dark { p.background } else { p.muted },
        border: p.border,
        border_strong: p.border_strong,
        text: p.foreground,
        text_secondary: p.muted_foreground,
        icon: p.foreground,
        icon_secondary: p.muted_foreground,
        hover: p.accent,
        pressed: p.secondary_hover,
        field: if t.dark { p.accent } else { p.muted },
        field_hover_border: p.border_strong,
        accent: p.primary,
        accent_hover: p.primary_hover,
        accent_on: p.primary_foreground,
        accent_text: p.highlight_text,
        selected_row: p.highlight_soft,
        selected_row_child: p.highlight_soft_child,
        danger: p.destructive,
        tab_bar: if t.dark { p.background } else { p.muted },
        tab_active: if t.dark { p.card } else { p.background },
        shadow: p.shadow,
        menu: p.popover,
        menu_text: p.popover_foreground,
        menu_hover: p.accent,
        menu_dim: p.muted_foreground,
        focus: if t.dark { studcraft_ui::tokens::BRAND } else { studcraft_ui::tokens::ACCENT },
        ..t
    }
}

/// shadcn's look on egui's base visuals for tokens `t`.
pub(crate) fn visuals(v: &mut egui::Visuals, t: &Tokens) {
    studcraft_ui::tokens::restyle_visuals(v, &t.sc);
}

/// Make `t`'s palette the one the StudCraft blocks draw with.
pub(crate) fn install(ctx: &Context, t: &Tokens) {
    studcraft_ui::install(ctx, t.sc);
}

/// The About tab: StudCraft's name and version, and the FigCraft credit.
pub(crate) fn about(ui: &mut Ui) {
    let version = crate::channel::version();
    let line = crate::i18n::trf("Version {version}", &[("version", &version)]);
    studcraft_ui::about::show(ui, &line, |ui, r: Rect| crate::theme::paint_app_icon(ui, r));
}

/// A row of tabs drawn as shadcn Tabs.
pub(crate) fn tab_strip<T: Copy + PartialEq>(ui: &mut Ui, tabs: &[T], label: fn(T) -> &'static str, current: &mut T) {
    let labels: Vec<&str> = tabs.iter().map(|t| label(*t)).collect();
    let mut i = tabs.iter().position(|t| t == current).unwrap_or(0);
    if studcraft_ui::blocks::tabs(ui, &labels, &mut i).changed()
        && let Some(t) = tabs.get(i)
    {
        *current = *t;
    }
}

/// The frame of FigCraft's simple dialogs: a shadcn dialog's.
pub(crate) fn dialog_frame(ctx: &Context) -> egui::Frame {
    studcraft_ui::blocks::dialog_frame(&ctx.global_style(), &Palette::get(ctx))
}

/// The toast's frame and its text colour.
pub(crate) fn toast_frame(ctx: &Context) -> egui::Frame {
    studcraft_ui::blocks::toast_frame(&Palette::get(ctx))
}

pub(crate) fn toast_ink(ctx: &Context) -> egui::Color32 {
    Palette::get(ctx).popover_foreground
}

/// The StudCraft wordmark (FigCraft's two-tone wordmark's place).
pub(crate) fn wordmark(painter: &egui::Painter, left_center: egui::Pos2, size: f32, t: &Tokens) {
    studcraft_ui::brand::paint_wordmark(painter, left_center, size, &t.sc);
}
