//! StudCraft Roblox export: a FigCraft frame becomes Roblox GUI instances (ScreenGui, Frame,
//! TextLabel, TextButton, ImageLabel, UICorner, UIStroke, UIGradient, UIPadding, UIListLayout and
//! size constraints), written as a Luau build script (`luau`) or as JSON for the Studio plugin
//! (`json`). Both are printed from one tree (`tree`), so they always agree.

pub mod check;
pub mod commands;
mod convert;
pub mod json;
pub mod luau;
pub mod tree;

pub use convert::{Export, Options, axes, export, gui_name_for, is_clickable, limited, roblox_family, weight_of};
