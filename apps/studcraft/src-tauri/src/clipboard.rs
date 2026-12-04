//! The system clipboard the bridge uses for Copy, Paste and Copy as (`studcraft_bridge::Clipboard`),
//! through `arboard` as FigCraft's app does (`apps/figcraft/src/services.rs`).

use std::borrow::Cow;

/// Windows' clipboard, opened for each read or write.
pub struct System;

/// Pictures bigger than this many pixels are refused rather than read.
const MAX_PIXELS: u64 = 100_000_000;

impl studcraft_bridge::Clipboard for System {
    fn set_text(&mut self, text: &str) {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_text(text.to_owned());
        }
    }

    fn text(&mut self) -> Result<Option<String>, String> {
        let mut c = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        match c.get_text() {
            Ok(t) => Ok(Some(t)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    fn html(&mut self) -> Option<String> {
        arboard::Clipboard::new().ok()?.get().html().ok()
    }

    fn set_image(&mut self, width: u32, height: u32, rgba: &[u8]) {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_image(arboard::ImageData { width: width as usize, height: height as usize, bytes: Cow::Borrowed(rgba) });
        }
    }

    fn image(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let img = arboard::Clipboard::new().ok()?.get_image().ok()?;
        let (w, h) = (u32::try_from(img.width).ok()?, u32::try_from(img.height).ok()?);
        // Absurd sizes (and buffers that don't match) are refused rather than allocated.
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_PIXELS || img.bytes.len() != (w as usize) * (h as usize) * 4 {
            return None;
        }
        Some((w, h, img.bytes.into_owned()))
    }
}
