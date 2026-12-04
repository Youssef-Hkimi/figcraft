//! Roblox mode: the devices a Roblox GUI must work on, their limits, and the checks that say what
//! breaks on each one. Pure data and math (no document types): `studcraft-export` turns a frame
//! into [`Item`]s and the engine command `studcraft.roblox.check` runs [`check`] per device.
//!
//! Placement follows the exporter (`studcraft-export`): the design's root frame is centred in the
//! area Roblox gives a ScreenGui (the screen minus the top bar and the device's safe-area insets),
//! takes at most [`ROOT_FILL`] of it, keeps its aspect ratio and never grows past its design size.
//! Everything inside shrinks with it, so a check works on the size a player actually sees.

use serde::Serialize;

/// Share of the ScreenGui area the exported root may take (width, height).
pub const ROOT_FILL: (f64, f64) = (0.92, 0.9);
/// Smallest button a finger hits reliably, in screen points (touch devices).
pub const MIN_TAP: f64 = 44.0;
/// Roblox draws text at most this size (`TextSize` and `MaxTextSize` stop at 100).
pub const MAX_TEXT: f64 = 100.0;

/// What a device is played with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Pc,
    Phone,
    Console,
}

/// A Roblox device frame: the screen in Roblox GUI units (pixels on PC and console, points on
/// phones) and what covers it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Device {
    /// Stable id (`pc`, `phone`, `console`), also the command parameter.
    pub id: &'static str,
    /// English name shown to people.
    pub name: &'static str,
    pub kind: Kind,
    pub width: f64,
    pub height: f64,
    /// Roblox's top bar: GUI with `IgnoreGuiInset` off starts below it.
    pub top_inset: f64,
    /// The notch or rounded corners, on each side (landscape).
    pub side_inset: f64,
    /// The home indicator.
    pub bottom_inset: f64,
    /// Share of each edge a TV may cut off (0: none).
    pub tv_safe: f64,
    /// Played by touch: buttons must be [`MIN_TAP`] points.
    pub touch: bool,
    /// Smallest text that is still readable there, at the size the player sees.
    pub min_text: f64,
}

/// The device frames of Roblox mode, in the order they are shown.
pub const DEVICES: &[Device] = &[
    Device {
        id: "pc",
        name: "PC",
        kind: Kind::Pc,
        width: 1920.0,
        height: 1080.0,
        top_inset: 58.0,
        side_inset: 0.0,
        bottom_inset: 0.0,
        tv_safe: 0.0,
        touch: false,
        min_text: 12.0,
    },
    Device {
        id: "phone",
        name: "Phone",
        kind: Kind::Phone,
        width: 844.0,
        height: 390.0,
        top_inset: 58.0,
        side_inset: 44.0,
        bottom_inset: 21.0,
        tv_safe: 0.0,
        touch: true,
        min_text: 12.0,
    },
    Device {
        id: "console",
        name: "Console",
        kind: Kind::Console,
        width: 1920.0,
        height: 1080.0,
        top_inset: 0.0,
        side_inset: 0.0,
        bottom_inset: 0.0,
        tv_safe: 0.05,
        touch: false,
        min_text: 24.0,
    },
];

/// The device with this id (any case).
pub fn device(id: &str) -> Option<&'static Device> {
    DEVICES.iter().find(|d| d.id.eq_ignore_ascii_case(id.trim()))
}

/// An axis-aligned rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    /// Whether `other` lies inside this rectangle (half a unit of slack for rounding).
    pub fn contains(&self, other: &Rect) -> bool {
        const SLACK: f64 = 0.5;
        other.x >= self.x - SLACK
            && other.y >= self.y - SLACK
            && other.x + other.w <= self.x + self.w + SLACK
            && other.y + other.h <= self.y + self.h + SLACK
    }

    /// Whether the two overlap by more than an edge.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.w && other.x < self.x + self.w && self.y < other.y + other.h && other.y < self.y + self.h
    }
}

/// Where a design lands on one device.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Placement {
    /// The ScreenGui's area: the screen minus the top bar and safe-area insets.
    pub area: Rect,
    /// Where nothing may go: `area`, or on a TV the part of it every TV shows.
    pub safe: Rect,
    /// The design's root frame on the screen.
    pub root: Rect,
    /// Screen units per design pixel.
    pub scale: f64,
}

/// Place a `design_w` x `design_h` root frame on `d` the way the exporter does.
pub fn place(d: &Device, design_w: f64, design_h: f64) -> Placement {
    let area = Rect::new(d.side_inset, d.top_inset, d.width - 2.0 * d.side_inset, d.height - d.top_inset - d.bottom_inset);
    let (dw, dh) = (design_w.max(1e-6), design_h.max(1e-6));
    let scale = (ROOT_FILL.0 * area.w / dw).min(ROOT_FILL.1 * area.h / dh).min(1.0);
    let (w, h) = (dw * scale, dh * scale);
    let root = Rect::new(area.x + (area.w - w) / 2.0, area.y + (area.h - h) / 2.0, w, h);
    let safe = if d.tv_safe > 0.0 {
        let tv = Rect::new(d.width * d.tv_safe, d.height * d.tv_safe, d.width * (1.0 - 2.0 * d.tv_safe), d.height * (1.0 - 2.0 * d.tv_safe));
        intersect(&area, &tv)
    } else {
        area
    };
    Placement { area, safe, root, scale }
}

fn intersect(a: &Rect, b: &Rect) -> Rect {
    let (x0, y0) = (a.x.max(b.x), a.y.max(b.y));
    let (x1, y1) = ((a.x + a.w).min(b.x + b.w), (a.y + a.h).min(b.y + b.h));
    Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
}

/// Something the game draws over the GUI on a device (screen units).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Zone {
    pub id: &'static str,
    pub label: &'static str,
    pub rect: Rect,
}

/// Roblox's default touch controls on a phone: the thumbstick and the jump button. Generic
/// shapes in our own measurements, not any platform's art.
pub fn controls(d: &Device) -> Vec<Zone> {
    if !d.touch {
        return Vec::new();
    }
    vec![
        Zone { id: "thumbstick", label: "Thumbstick", rect: Rect::new(16.0, d.height - 150.0, 130.0, 134.0) },
        Zone { id: "jump", label: "Jump button", rect: Rect::new(d.width - 118.0, d.height - 118.0, 92.0, 92.0) },
    ]
}

/// One layer of the design, as the checks see it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    /// The layer's id in the document.
    pub id: u64,
    pub name: String,
    /// Box in design pixels, relative to the root frame's top-left corner.
    pub rect: Rect,
    /// 0 for the root frame, 1 for its children, and so on (items come parent first).
    pub depth: usize,
    /// A button (house naming: the name ends in `Button` or `Tab`).
    pub clickable: bool,
    /// Font size in design pixels, for text.
    pub text: Option<f64>,
}

/// Which check a finding comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Rule {
    /// A button smaller than [`MIN_TAP`] on a touch screen.
    TapSize,
    /// Text smaller than the device's `min_text`.
    TextSize,
    /// Text larger than Roblox draws ([`MAX_TEXT`]).
    TextMax,
    /// A layer past the ScreenGui area (under the top bar, the notch or off the screen).
    SafeArea,
    /// A layer in the edge a TV may cut off.
    TvEdge,
    /// A button or text under the phone's touch controls.
    Controls,
}

/// How bad a finding is: `fail` breaks the device check, `warn` is worth a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Fail,
    Warn,
}

/// One problem on one device.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Finding {
    pub device: &'static str,
    pub rule: Rule,
    pub severity: Severity,
    /// The layer's id in the document.
    pub node: u64,
    pub name: String,
    /// What is wrong, in plain words.
    pub message: String,
    /// What to change in the design.
    pub fix: String,
}

/// Check `items` (a root frame of `design_w` x `design_h` and its layers) on device `d`.
pub fn check(d: &Device, design_w: f64, design_h: f64, items: &[Item]) -> (Placement, Vec<Finding>) {
    let p = place(d, design_w, design_h);
    let s = p.scale;
    let zones = controls(d);
    let mut out = Vec::new();
    // A layer past the safe area is reported once: its children go with it.
    let mut edge_reported_at: Option<usize> = None;
    for it in items {
        if edge_reported_at.is_some_and(|k| it.depth <= k) {
            edge_reported_at = None;
        }
        let r = Rect::new(p.root.x + it.rect.x * s, p.root.y + it.rect.y * s, it.rect.w * s, it.rect.h * s);
        let mut add = |rule, severity, message: String, fix: String| {
            out.push(Finding { device: d.id, rule, severity, node: it.id, name: it.name.clone(), message, fix });
        };
        if d.touch && it.clickable && r.w.min(r.h) < MIN_TAP - 0.05 {
            let need = (MIN_TAP / s).ceil();
            add(
                Rule::TapSize,
                Severity::Fail,
                format!("{} is {:.0}×{:.0} on {}: too small to tap ({MIN_TAP:.0} needed)", it.name, r.w, r.h, d.name),
                format!("Make it at least {need:.0} px on its short side in the design"),
            );
        }
        if let Some(size) = it.text {
            let seen = size * s;
            if seen < d.min_text - 0.05 {
                let need = (d.min_text / s).ceil();
                add(
                    Rule::TextSize,
                    Severity::Fail,
                    format!("{} shows {seen:.0} px text on {}: too small to read ({:.0} needed)", it.name, d.name, d.min_text),
                    format!("Use at least {need:.0} px text in the design"),
                );
            } else if seen > MAX_TEXT + 0.05 {
                add(
                    Rule::TextMax,
                    Severity::Warn,
                    format!("{} would be {seen:.0} px on {}: Roblox stops at {MAX_TEXT:.0} px", it.name, d.name),
                    format!("Keep text at most {:.0} px in the design", (MAX_TEXT / s).floor()),
                );
            }
        }
        if edge_reported_at.is_none() && !p.safe.contains(&r) {
            edge_reported_at = Some(it.depth);
            if d.tv_safe > 0.0 {
                add(
                    Rule::TvEdge,
                    Severity::Fail,
                    format!("{} reaches the edge of the screen a TV may cut off on {}", it.name, d.name),
                    format!("Keep it {:.0}% away from every edge (move it in, or make the screen narrower)", d.tv_safe * 100.0),
                );
            } else {
                add(
                    Rule::SafeArea,
                    Severity::Fail,
                    format!("{} goes past the safe area on {} (top bar, notch or screen edge)", it.name, d.name),
                    "Keep it inside its screen frame".to_string(),
                );
            }
        }
        if it.depth > 0 && (it.clickable || it.text.is_some()) {
            for z in zones.iter().filter(|z| z.rect.overlaps(&r)) {
                add(
                    Rule::Controls,
                    Severity::Warn,
                    format!("{} sits under the {} on {} while playing", it.name, z.label.to_lowercase(), d.name),
                    "Move it away from that corner, or hide the touch controls while this screen is open".to_string(),
                );
            }
        }
    }
    (p, out)
}
