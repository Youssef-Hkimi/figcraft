//! shadcn-style blocks for egui: Button, Card, Badge, Tabs, Switch, Dialog, Toast, Input and
//! Select. Colours come only from the installed [`crate::Palette`]; sizes from [`crate::tokens`].

mod badge;
mod button;
mod card;
mod dialog;
mod input;
mod select;
mod switch;
mod tabs;
mod toast;

pub use badge::{BadgeVariant, badge};
pub use button::{ButtonSize, ButtonVariant, button, button_sized};
pub use card::{card, card_header};
pub use dialog::{dialog, dialog_frame};
pub use input::input;
pub use select::select;
pub use switch::switch;
pub use tabs::tabs;
pub use toast::{ToastVariant, toast, toast_frame};

use egui::{Color32, CornerRadius, Rect, Stroke, StrokeKind, Ui};

/// shadcn's focus ring (`ring-[3px] ring-ring/50`) around a control that has the keyboard.
pub(crate) fn focus_ring(ui: &Ui, rect: Rect, radius: u8, ring: Color32) {
    ui.painter().rect_stroke(rect.expand(2.0), CornerRadius::same(radius.saturating_add(2)), Stroke::new(2.0, ring), StrokeKind::Outside);
}

/// `c` at half strength: a disabled control.
pub(crate) fn dim(c: Color32, enabled: bool) -> Color32 {
    if enabled { c } else { c.gamma_multiply(0.5) }
}
