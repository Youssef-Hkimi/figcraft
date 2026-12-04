//! Fonts installed on this computer (the shop's text uses one, Fredoka): the engine scans them at
//! start-up, as FigCraft's app does.

/// Scan the installed fonts in the background; text drawn meanwhile falls back and is laid out
/// again when they arrive (the canvas redraws on its next refresh).
pub fn scan_installed() {
    std::thread::spawn(figcraft_text::scan_system_fonts);
}
