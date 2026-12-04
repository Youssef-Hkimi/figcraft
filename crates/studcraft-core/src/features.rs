//! The feature registry: one line per StudCraft feature (a panel, its commands, its menu
//! entries). Phase 5 adds the four start-screen sections (`crates/studcraft-sections`).

use crate::Settings;

/// A StudCraft feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    /// Stable id, also the key `studcraft.toml` uses to hide it (`roblox.export`).
    pub id: &'static str,
    /// English name shown to people.
    pub name: &'static str,
}

/// Every registered feature, in menu order.
pub const REGISTRY: &[Feature] = &[
    Feature { id: "studcraft.home", name: "Home" },
    Feature { id: "studcraft.gallery", name: "Gallery" },
    Feature { id: "studcraft.style", name: "Style" },
    Feature { id: "studcraft.connections", name: "Connections" },
];

/// The registered features `settings` doesn't hide.
pub fn enabled(settings: &Settings) -> Vec<Feature> {
    REGISTRY.iter().copied().filter(|f| settings.is_enabled(f.id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_ids_are_unique() {
        let mut seen = HashSet::new();
        assert!(REGISTRY.iter().all(|f| seen.insert(f.id)), "duplicate feature id");
    }
}
