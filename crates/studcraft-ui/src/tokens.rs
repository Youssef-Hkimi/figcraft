//! StudCraft's design tokens: shadcn's neutral preset as the v4 prototype uses it
//! (`blockwright-v4/src/index.css`, oklch values converted to sRGB), plus a blue for canvas
//! selection. Every StudCraft colour, radius and size comes from here; FigCraft's
//! `theme::Tokens` is filled from these values (`crates/ui-egui/src/studcraft.rs`).

use egui::{Color32, Context, CornerRadius, FontFamily, FontId, Id, Shadow, Stroke};

// shadcn neutral scale (Tailwind `neutral`, oklch L 0 0).
const N0: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
const N50: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA);
const N100: Color32 = Color32::from_rgb(0xF5, 0xF5, 0xF5);
const N200: Color32 = Color32::from_rgb(0xE5, 0xE5, 0xE5);
const N300: Color32 = Color32::from_rgb(0xD4, 0xD4, 0xD4);
const N400: Color32 = Color32::from_rgb(0xA1, 0xA1, 0xA1);
const N500: Color32 = Color32::from_rgb(0x73, 0x73, 0x73);
const N700: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
const N800: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
const N900: Color32 = Color32::from_rgb(0x17, 0x17, 0x17);
const N950: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);

/// Canvas selection on a dark page, and other bright highlight surfaces (Tailwind blue-500).
pub const BRAND: Color32 = Color32::from_rgb(0x2B, 0x7F, 0xFF);
/// Thin selection outlines and fills under white labels (Tailwind blue-600): 5.2:1 on white,
/// 3.2:1 on a dark canvas.
pub const ACCENT: Color32 = Color32::from_rgb(0x15, 0x5D, 0xFC);
/// Ink on the blue surfaces.
pub const ACCENT_ON: Color32 = N0;

/// shadcn's `--radius` (0.625rem) and its steps.
pub const RADIUS_SM: u8 = 6;
pub const RADIUS_MD: u8 = 8;
pub const RADIUS_LG: u8 = 10;
pub const RADIUS_XL: u8 = 14;
/// Heights of the blocks' controls (shadcn `h-8`, `h-7`).
pub const CONTROL_H: f32 = 32.0;
pub const CONTROL_H_SM: f32 = 28.0;
/// Text sizes of the blocks (shadcn `text-sm`, `text-xs` at the app's density).
pub const TEXT: f32 = 13.0;
pub const TEXT_SM: f32 = 12.0;
pub const TEXT_XS: f32 = 11.0;
pub const TEXT_TITLE: f32 = 16.0;

/// One theme's colours, named after shadcn's CSS variables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub background: Color32,
    pub foreground: Color32,
    pub card: Color32,
    pub card_foreground: Color32,
    pub popover: Color32,
    pub popover_foreground: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_foreground: Color32,
    pub secondary: Color32,
    pub secondary_hover: Color32,
    pub secondary_foreground: Color32,
    pub muted: Color32,
    pub muted_foreground: Color32,
    pub accent: Color32,
    pub accent_foreground: Color32,
    pub destructive: Color32,
    pub destructive_foreground: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub input: Color32,
    pub ring: Color32,
    pub sidebar: Color32,
    pub success: Color32,
    pub warning: Color32,
    /// The selection blue as text and focus outlines on this theme's surfaces.
    pub highlight_text: Color32,
    /// Selected rows in lists: a tint of the selection blue, and its rows' children.
    pub highlight_soft: Color32,
    pub highlight_soft_child: Color32,
    pub shadow: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark: false,
            background: N0,
            foreground: N950,
            card: N0,
            card_foreground: N950,
            popover: N0,
            popover_foreground: N950,
            primary: N900,
            primary_hover: N700,
            primary_foreground: N50,
            secondary: N100,
            secondary_hover: N200,
            secondary_foreground: N900,
            muted: N100,
            muted_foreground: N500,
            accent: N100,
            accent_foreground: N900,
            destructive: Color32::from_rgb(0xE7, 0x00, 0x0B),
            destructive_foreground: N0,
            border: N200,
            border_strong: N300,
            input: N200,
            ring: N400,
            sidebar: N50,
            success: Color32::from_rgb(0x00, 0x99, 0x56),
            warning: Color32::from_rgb(0xD4, 0x8E, 0x00),
            highlight_text: Color32::from_rgb(0x14, 0x47, 0xE6),
            highlight_soft: Color32::from_rgb(0xDB, 0xEA, 0xFE),
            highlight_soft_child: Color32::from_rgb(0xEF, 0xF6, 0xFF),
            shadow: Color32::from_black_alpha(26),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            background: N950,
            foreground: N50,
            card: N900,
            card_foreground: N50,
            popover: N900,
            popover_foreground: N50,
            primary: N200,
            primary_hover: N300,
            primary_foreground: N900,
            secondary: N800,
            secondary_hover: N700,
            secondary_foreground: N50,
            muted: N800,
            muted_foreground: N400,
            accent: N800,
            accent_foreground: N50,
            destructive: Color32::from_rgb(0xFF, 0x64, 0x67),
            destructive_foreground: N950,
            border: N800,
            border_strong: N700,
            input: Color32::from_rgb(0x33, 0x33, 0x33),
            ring: N500,
            sidebar: N900,
            success: Color32::from_rgb(0x43, 0xC0, 0x7A),
            warning: Color32::from_rgb(0xED, 0xB3, 0x45),
            highlight_text: Color32::from_rgb(0x51, 0xA2, 0xFF),
            highlight_soft: Color32::from_rgb(0x16, 0x24, 0x56),
            highlight_soft_child: Color32::from_rgb(0x12, 0x1D, 0x45),
            shadow: Color32::from_black_alpha(110),
        }
    }

    /// The palette installed for this frame ([`install`]); light before one is.
    pub fn get(ctx: &Context) -> Palette {
        ctx.data(|d| d.get_temp::<Palette>(palette_id())).unwrap_or_else(Palette::light)
    }
}

fn palette_id() -> Id {
    Id::unique("studcraft_palette")
}

/// Make `p` the palette the blocks draw with.
pub fn install(ctx: &Context, p: Palette) {
    ctx.data_mut(|d| d.insert_temp(palette_id(), p));
}

/// shadcn's look on egui's base visuals: rounder corners, hairline borders on controls, soft
/// shadows, the selection blue for selected text.
pub fn restyle_visuals(v: &mut egui::Visuals, p: &Palette) {
    v.window_corner_radius = CornerRadius::same(RADIUS_XL);
    v.menu_corner_radius = CornerRadius::same(RADIUS_MD);
    v.window_fill = p.popover;
    v.window_stroke = Stroke::new(1.0, p.border);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(RADIUS_SM);
    }
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.input);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.ring);
    v.widgets.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    // egui fills the focused window's title bar with this: shadcn dialogs have no title band.
    v.widgets.open.weak_bg_fill = p.popover;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.3);
    v.selection.stroke = Stroke::new(1.0, p.highlight_text);
    v.hyperlink_color = p.highlight_text;
    v.text_cursor.stroke = Stroke::new(1.5, p.foreground);
    v.popup_shadow = Shadow { offset: [0, 4], blur: 12, spread: 0, color: p.shadow };
    v.window_shadow = Shadow { offset: [0, 10], blur: 30, spread: 0, color: p.shadow };
}

/// The UI font at `size`, medium weight when `medium` and the app installed it (Inter SemiBold
/// from `../craft-fonts` under the `semibold` family), else the regular face.
pub fn font(ctx: &Context, size: f32, medium: bool) -> FontId {
    let semibold = FontFamily::Name("semibold".into());
    if medium && ctx.fonts(|f| f.definitions().families.contains_key(&semibold)) {
        FontId::new(size, semibold)
    } else {
        FontId::new(size, FontFamily::Proportional)
    }
}

/// WCAG contrast ratio of two opaque colours.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}
