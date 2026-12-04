//! Turning the renderer's image into what a web canvas takes: straight-alpha sRGB RGBA, only the
//! areas the interface doesn't already hold.

use figcraft_color::ColorProfile;
use figcraft_render::{Pixmap, View};

/// The image the interface holds: its view (snapped, see `figcraft_render::retained::snap`) and
/// its origin in device pixels.
#[derive(Clone, Debug)]
pub struct Held {
    pub view: View,
    pub px: (i64, i64),
}

/// The origin of a snapped `view` in whole device pixels.
pub fn origin_px(view: &View) -> (i64, i64) {
    ((view.origin.0 * view.scale).round() as i64, (view.origin.1 * view.scale).round() as i64)
}

/// The strips `[x, y, w, h]` of a `w`×`h` image at `new` that an image of the same size at `old`
/// doesn't cover; `None` when they don't overlap at all.
pub fn exposed(old: (i64, i64), new: (i64, i64), w: u32, h: u32) -> Option<Vec<[u32; 4]>> {
    let (dx, dy) = (new.0 - old.0, new.1 - old.1);
    let (wi, hi) = (i64::from(w), i64::from(h));
    if dx.abs() >= wi || dy.abs() >= hi {
        return None;
    }
    let mut out = Vec::new();
    // Columns: moving right uncovers the right edge, moving left the left edge.
    if dx > 0 {
        out.push([(wi - dx) as u32, 0, dx as u32, h]);
    } else if dx < 0 {
        out.push([0, 0, (-dx) as u32, h]);
    }
    if dy > 0 {
        out.push([0, (hi - dy) as u32, w, dy as u32]);
    } else if dy < 0 {
        out.push([0, 0, w, (-dy) as u32]);
    }
    Some(out)
}

/// The pixels of `areas` of `pix`, one after the other (each row by row), as straight-alpha sRGB
/// RGBA. Areas outside the image are skipped (and left out of the returned list).
pub fn extract(pix: &Pixmap, areas: &[[u32; 4]], profile: ColorProfile) -> (Vec<[u32; 4]>, Vec<u8>) {
    let (iw, ih) = (pix.width(), pix.height());
    let row = iw as usize * 4;
    let data = pix.data();
    let mut kept = Vec::with_capacity(areas.len());
    let mut out = Vec::new();
    for &[x, y, w, h] in areas {
        if w == 0 || h == 0 || x.saturating_add(w) > iw || y.saturating_add(h) > ih {
            continue;
        }
        let start = out.len();
        for r in y..y + h {
            let from = r as usize * row + x as usize * 4;
            if let Some(src) = data.get(from..from + w as usize * 4) {
                out.extend_from_slice(src);
            }
        }
        if let Some(part) = out.get_mut(start..) {
            to_screen(part, profile);
        }
        kept.push([x, y, w, h]);
    }
    (kept, out)
}

/// Premultiplied pixels of `profile` → straight-alpha sRGB, in place (what `ImageData` wants).
fn to_screen(rgba: &mut [u8], profile: ColorProfile) {
    if !profile.is_srgb() {
        profile.conversion_to(ColorProfile::Srgb).apply_pixels(rgba);
    }
    for p in rgba.chunks_exact_mut(4) {
        let a = u16::from(p[3]);
        if a != 0 && a != 255 {
            for c in &mut p[..3] {
                *c = ((u16::from(*c) * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
}
