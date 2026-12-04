//! StudCraft's look (phase 3): the shadcn-like theme tokens ([`tokens`]), the egui blocks built
//! from them ([`blocks`]), the visible brand ([`brand`]) and the About credits ([`about`]); Roblox
//! mode's device preview and finding rows ([`roblox`], phase 4); the start-screen sections ([`sections`], phase 5).
//! FigCraft's UI crate reaches these through `crates/ui-egui/src/studcraft.rs`.

pub mod about;
pub mod blocks;
pub mod brand;
pub mod roblox;
pub mod sections;
pub mod tokens;

pub use tokens::{Palette, install};
