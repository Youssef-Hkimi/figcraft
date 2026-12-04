//! StudCraft's look (phase 3): the shadcn-like theme tokens ([`tokens`]), the egui blocks built
//! from them ([`blocks`]), the visible brand ([`brand`]) and the About credits ([`about`]).
//! FigCraft's UI crate reaches these through `crates/ui-egui/src/studcraft.rs`.

pub mod about;
pub mod blocks;
pub mod brand;
pub mod tokens;

pub use tokens::{Palette, install};
