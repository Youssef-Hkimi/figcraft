//! Roblox mode: the devices a Roblox GUI must work on, the screen sizes each one is checked at, and
//! the checks that say what breaks there. Pure data and math (no document types):
//! `studcraft-export` turns a frame into [`Item`]s and exports it the same way [`layout`] places it;
//! the engine command `studcraft.roblox.check` runs [`check_device`] per device.
//!
//! How a screen lands on a player's screen (the exporter writes exactly this): a screen frame (the
//! size of a device's screen, [`is_screen`]) fills the area Roblox gives a ScreenGui (the screen
//! minus the top bar and the device's safe-area insets). Any other frame is one panel: centred, at
//! most [`PANEL_FILL`] of that area, keeping its shape and never past its design size, everything
//! in it in Scale. Each top-level layer is placed by its constraints: Scale follows the screen,
//! the others (left, right, centre, left and right) are pixels (Offset). Deeper layers are always
//! Scale inside their parent. A layer's minimum and maximum size and its aspect-ratio lock become
//! Roblox's size and aspect-ratio constraints and apply after that, around its anchor point.

use serde::Serialize;

// Size budgets (gui-position-and-size / gui-sizing-rules). Starting defaults: tune them here.

/// A main panel may take at most this share of the safe width and height.
pub const PANEL_MAX_SHARE: (f64, f64) = (0.90, 0.78);
/// The maximum size the fix suggests for a main panel, in pixels at 1080p.
pub const PANEL_MAX_SIZE: (f64, f64) = (1100.0, 800.0);
/// A top-level layer holding other layers and covering at least this share of its screen frame's
/// width and height is a panel (a shop, an inventory); smaller ones are HUD pieces.
pub const PANEL_MIN_SHARE: f64 = 0.25;
/// Smallest button a finger hits reliably, in screen points (touch devices).
pub const MIN_TAP: f64 = 44.0;
/// Roblox draws text at most this size (`TextSize` and `MaxTextSize` stop at 100).
pub const MAX_TEXT: f64 = 100.0;
/// Readable text, at the size the player sees: PC, phones and tablets, console.
pub const MIN_TEXT: (f64, f64, f64) = (12.0, 14.0, 18.0);
/// Share of the ScreenGui area a frame that isn't a screen (one panel) may take, width and height.
pub const PANEL_FILL: (f64, f64) = (0.8, 0.7);
/// Share of each edge a TV may cut off.
pub const TV_MARGIN: f64 = 0.05;
/// Roblox's top bar: GUI with `IgnoreGuiInset` off starts below it.
pub const TOP_BAR: f64 = 58.0;
/// A layer this close to square (width / height within 1 ± this) is square.
const SQUARE: f64 = 0.05;
/// Smaller layers (dots, lines) are not checked for their shape.
const SQUARE_MIN: f64 = 16.0;

/// What a device is played with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Pc,
    Phone,
    Console,
}

/// A Roblox screen: the screen in Roblox GUI units (pixels on PC and console, points on phones)
/// and what covers it. [`DEVICES`] are the device tabs; [`SIZES`] the sizes each one is checked at.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Device {
    /// Stable id (`pc`, `phone`, `console`, or a size's own id), also the command parameter.
    pub id: &'static str,
    /// English name shown to people.
    pub name: &'static str,
    /// The device tab this screen belongs to (a tab's own id for the tabs).
    pub device: &'static str,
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
    /// Played by touch: buttons must be [`MIN_TAP`] points, the corners hold the touch controls.
    pub touch: bool,
    /// Smallest text that is still readable there, at the size the player sees.
    pub min_text: f64,
}

const fn screen(id: &'static str, name: &'static str, device: &'static str, kind: Kind, width: f64, height: f64) -> Device {
    Device {
        id,
        name,
        device,
        kind,
        width,
        height,
        top_inset: TOP_BAR,
        side_inset: 0.0,
        bottom_inset: 0.0,
        tv_safe: 0.0,
        touch: false,
        min_text: MIN_TEXT.0,
    }
}

const fn touch(d: Device, side: f64, bottom: f64) -> Device {
    Device { side_inset: side, bottom_inset: bottom, touch: true, min_text: MIN_TEXT.1, ..d }
}

const fn tv(d: Device) -> Device {
    Device { top_inset: 0.0, tv_safe: TV_MARGIN, min_text: MIN_TEXT.2, ..d }
}

/// The device tabs of Roblox mode, in the order they are shown; a new device frame has its size.
pub const DEVICES: &[Device] = &[
    screen("pc", "PC", "pc", Kind::Pc, 1920.0, 1080.0),
    touch(screen("phone", "Phone", "phone", Kind::Phone, 844.0, 390.0), 44.0, 21.0),
    tv(screen("console", "Console", "console", Kind::Console, 1920.0, 1080.0)),
];

/// Every screen size the checks run on, by device tab.
pub const SIZES: &[Device] = &[
    screen("pc-1920x1080", "PC 1920 × 1080", "pc", Kind::Pc, 1920.0, 1080.0),
    screen("pc-1366x768", "Laptop 1366 × 768", "pc", Kind::Pc, 1366.0, 768.0),
    screen("pc-2560x1080", "Ultra-wide 2560 × 1080", "pc", Kind::Pc, 2560.0, 1080.0),
    touch(screen("phone-844x390", "Phone 844 × 390", "phone", Kind::Phone, 844.0, 390.0), 44.0, 21.0),
    touch(screen("phone-667x375", "Small phone 667 × 375", "phone", Kind::Phone, 667.0, 375.0), 0.0, 0.0),
    touch(screen("tablet-1024x768", "Tablet 1024 × 768", "phone", Kind::Phone, 1024.0, 768.0), 0.0, 20.0),
    tv(screen("console-1920x1080", "TV 1920 × 1080", "console", Kind::Console, 1920.0, 1080.0)),
];

/// The device tab with this id (any case).
pub fn device(id: &str) -> Option<&'static Device> {
    DEVICES.iter().find(|d| d.id.eq_ignore_ascii_case(id.trim()))
}

/// The screen size with this id (any case).
pub fn size(id: &str) -> Option<&'static Device> {
    SIZES.iter().find(|d| d.id.eq_ignore_ascii_case(id.trim()))
}

/// Whether a `w` x `h` frame is a whole screen (the size of a device tab's or a checked screen):
/// then its layers size themselves on the screen; otherwise the frame is one panel.
pub fn is_screen(w: f64, h: f64) -> bool {
    DEVICES.iter().chain(SIZES).any(|d| (d.width - w).abs() < 1.0 && (d.height - h).abs() < 1.0)
}

/// Where a frame that isn't a screen lands in `area`: centred, at most [`PANEL_FILL`] of it,
/// keeping its shape and never past its design size.
pub fn panel_box(area: Rect, w: f64, h: f64) -> Rect {
    let (w0, h0) = (w.max(1e-6), h.max(1e-6));
    let s = (PANEL_FILL.0 * area.w / w0).min(PANEL_FILL.1 * area.h / h0).min(1.0);
    let (w, h) = (w0 * s, h0 * s);
    Rect::new(area.x + (area.w - w) / 2.0, area.y + (area.h - h) / 2.0, w, h)
}

/// The sizes device tab `device` is checked at.
pub fn sizes_of(device: &str) -> Vec<&'static Device> {
    SIZES.iter().filter(|s| s.device == device).collect()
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

/// Roblox's default touch controls on a touch screen: the thumbstick and the jump button. Generic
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

/// How a top-level layer is placed along one side of the screen: Scale follows the screen; the
/// others are pixels (Offset) kept from the start, the end, the centre, or both ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Axis {
    #[default]
    Scale,
    Start,
    End,
    Center,
    Stretch,
}

/// One layer of the design, as the checks see it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    /// The layer's id in the document.
    pub id: u64,
    pub name: String,
    /// Box in design pixels, relative to the root frame's top-left corner.
    pub rect: Rect,
    /// 0 for the root frame, 1 for its children, and so on (items come parent first, each
    /// followed by its own subtree).
    pub depth: usize,
    /// A button (house naming: the name ends in `Button` or `Tab`).
    pub clickable: bool,
    /// Font size in design pixels, for text.
    pub text: Option<f64>,
    /// How a top-level layer is placed across and down (deeper layers are always Scale).
    pub h: Axis,
    pub v: Axis,
    /// Smallest and largest width and height, in screen pixels (Roblox's UISizeConstraint).
    pub min: (Option<f64>, Option<f64>),
    pub max: (Option<f64>, Option<f64>),
    /// Keeps its width-to-height ratio (Roblox's UIAspectRatioConstraint).
    pub aspect: bool,
}

impl Item {
    /// A layer in Scale with no size limits.
    pub fn new(id: u64, name: impl Into<String>, rect: Rect, depth: usize) -> Self {
        Self {
            id,
            name: name.into(),
            rect,
            depth,
            clickable: false,
            text: None,
            h: Axis::Scale,
            v: Axis::Scale,
            min: (None, None),
            max: (None, None),
            aspect: false,
        }
    }

    /// Has a size or aspect-ratio constraint of its own.
    pub fn constrained(&self) -> bool {
        self.aspect || self.min.0.is_some() || self.min.1.is_some() || self.max.0.is_some() || self.max.1.is_some()
    }
}

/// The anchor point a top-level Scale layer gets on one axis: the side it sits nearest to, so it
/// stays there when a size constraint changes its size (thirds of the screen).
pub fn anchor_of(start: f64, size: f64, whole: f64) -> f64 {
    let centre = (start + size / 2.0) / whole.max(1e-6);
    if centre < 1.0 / 3.0 {
        0.0
    } else if centre > 2.0 / 3.0 {
        1.0
    } else {
        0.5
    }
}

/// One axis of a top-level layer in Roblox's terms: anchor point, position (scale, offset) and
/// size (scale, offset), for a layer at `start` of `size` in a screen frame `whole` wide.
pub fn top_axis(rule: Axis, start: f64, size: f64, whole: f64) -> (f64, (f64, f64), (f64, f64)) {
    let whole = whole.max(1e-6);
    match rule {
        Axis::Scale => {
            let a = anchor_of(start, size, whole);
            (a, ((start + a * size) / whole, 0.0), (size / whole, 0.0))
        }
        Axis::Start => (0.0, (0.0, start), (0.0, size)),
        Axis::End => (1.0, (1.0, start + size - whole), (0.0, size)),
        Axis::Center => (0.5, (0.5, start + size / 2.0 - whole / 2.0), (0.0, size)),
        Axis::Stretch => (0.0, (0.0, start), (1.0, size - whole)),
    }
}

/// Where a design lands on one screen size.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Layout {
    /// The ScreenGui's area: the screen minus the top bar and safe-area insets.
    pub area: Rect,
    /// Where nothing may go past: `area`, or on a TV the part of it every TV shows.
    pub safe: Rect,
    /// Each item's box on the screen, in the order of the items.
    pub rects: Vec<Rect>,
}

/// The ScreenGui area and the safe part of it on `d`.
pub fn areas(d: &Device) -> (Rect, Rect) {
    let area = Rect::new(d.side_inset, d.top_inset, d.width - 2.0 * d.side_inset, d.height - d.top_inset - d.bottom_inset);
    let safe = if d.tv_safe > 0.0 {
        let tv = Rect::new(d.width * d.tv_safe, d.height * d.tv_safe, d.width * (1.0 - 2.0 * d.tv_safe), d.height * (1.0 - 2.0 * d.tv_safe));
        intersect(&area, &tv)
    } else {
        area
    };
    (area, safe)
}

/// Each item's parent (its index), from the order and depths.
pub fn parents(items: &[Item]) -> Vec<Option<usize>> {
    let mut stack: Vec<usize> = Vec::new();
    items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            while stack.last().is_some_and(|&p| items[p].depth >= it.depth) {
                stack.pop();
            }
            let parent = stack.last().copied();
            stack.push(i);
            parent
        })
        .collect()
}

/// Place every item on screen size `d` the way the export makes Roblox place it.
pub fn layout(d: &Device, items: &[Item]) -> Layout {
    let (area, safe) = areas(d);
    let parent = parents(items);
    let mut rects: Vec<Rect> = Vec::with_capacity(items.len());
    for (i, it) in items.iter().enumerate() {
        let Some(p) = parent[i] else {
            rects.push(if is_screen(it.rect.w, it.rect.h) { area } else { panel_box(area, it.rect.w, it.rect.h) });
            continue;
        };
        let (pd, ps) = (items[p].rect, rects[p]);
        let (x, y) = (it.rect.x - pd.x, it.rect.y - pd.y);
        // Anchor point, the anchor's place on the screen, and the size before the constraints.
        let ((ax, px, sw), (ay, py, sh)) = if parent[p].is_none() && is_screen(pd.w, pd.h) {
            let axis = |rule, start, size, whole, from: f64, span: f64| {
                let (a, (ps_, po), (ss, so)) = top_axis(rule, start, size, whole);
                (a, from + ps_ * span + po, ss * span + so)
            };
            (axis(it.h, x, it.rect.w, pd.w, ps.x, ps.w), axis(it.v, y, it.rect.h, pd.h, ps.y, ps.h))
        } else {
            let a = if it.constrained() { 0.5 } else { 0.0 };
            let (fx, fy) = (ps.w / pd.w.max(1e-6), ps.h / pd.h.max(1e-6));
            ((a, ps.x + (x + a * it.rect.w) * fx, it.rect.w * fx), (a, ps.y + (y + a * it.rect.h) * fy, it.rect.h * fy))
        };
        let (w, h) = constrain(it, sw, sh);
        rects.push(Rect::new(px - ax * w, py - ay * h, w, h));
    }
    Layout { area, safe, rects }
}

/// Roblox's size constraint, then its aspect-ratio constraint (the largest box of the design's
/// ratio that fits).
fn constrain(it: &Item, w: f64, h: f64) -> (f64, f64) {
    let clamp = |v: f64, lo: Option<f64>, hi: Option<f64>| {
        let v = hi.map_or(v, |m| v.min(m));
        lo.map_or(v, |m| v.max(m))
    };
    let (mut w, mut h) = (clamp(w, it.min.0, it.max.0), clamp(h, it.min.1, it.max.1));
    if it.aspect && it.rect.w > 0.0 && it.rect.h > 0.0 {
        let r = it.rect.w / it.rect.h;
        if w / h.max(1e-9) > r {
            w = h * r;
        } else {
            h = w / r;
        }
    }
    (w.max(0.0), h.max(0.0))
}

/// The text size a player sees for text `it` shown in box `r`: it scales with its box and never
/// grows past its design size (`TextScaled` with a maximum).
pub fn text_seen(it: &Item, r: &Rect) -> Option<f64> {
    let size = it.text?;
    let s = (r.w / it.rect.w.max(1e-6)).min(r.h / it.rect.h.max(1e-6));
    Some((size * s).min(size))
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
    /// A button or information under the touch controls.
    Controls,
    /// A main panel larger than [`PANEL_MAX_SHARE`] of the safe area.
    PanelSize,
    /// A top-level layer sized in pixels (Offset) instead of Scale.
    Offset,
    /// A panel without a maximum size.
    NoMaxSize,
    /// A square layer that can stretch.
    NoAspect,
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
    /// The device tab.
    pub device: &'static str,
    /// The screen size it shows on; `None` for a problem of the design itself (every size).
    pub size: Option<&'static str>,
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

/// What each item is to the checks.
struct Roles {
    /// The root frame is a whole screen ([`is_screen`]).
    screen: bool,
    /// Top level: a child of the screen frame, or of a screen-sized layer at the top.
    top: Vec<bool>,
    panel: Vec<bool>,
    /// Keeps its shape on every screen (it or a Scale ancestor has an aspect-ratio lock).
    locked: Vec<bool>,
}

fn roles(items: &[Item]) -> Roles {
    let parent = parents(items);
    let (dw, dh) = items.first().map_or((1.0, 1.0), |r| (r.rect.w.max(1e-6), r.rect.h.max(1e-6)));
    let screen = is_screen(dw, dh);
    let screen_sized = |it: &Item| it.rect.w >= 0.98 * dw && it.rect.h >= 0.98 * dh;
    let mut top = vec![false; items.len()];
    let mut panel = vec![false; items.len()];
    let mut locked = vec![false; items.len()];
    for (i, it) in items.iter().enumerate() {
        // In a frame that isn't a screen, the frame itself is the one panel.
        top[i] = if screen { it.depth == 1 || (it.depth == 2 && parent[i].is_some_and(|p| screen_sized(&items[p]))) } else { it.depth == 0 };
        let has_children = items.get(i + 1).is_some_and(|n| n.depth > it.depth);
        panel[i] = top[i]
            && !it.clickable
            && it.text.is_none()
            && has_children
            && (!screen || !screen_sized(it))
            && it.rect.w >= PANEL_MIN_SHARE * dw
            && it.rect.h >= PANEL_MIN_SHARE * dh;
        locked[i] = it.aspect || (!screen && it.depth == 0) || (it.depth >= 1 && parent[i].is_some_and(|p| locked[p]) && (it.depth >= 2 || !screen));
    }
    Roles { screen, top, panel, locked }
}

fn px(r: &Rect) -> String {
    format!("{:.0} × {:.0}", r.w, r.h)
}

/// Problems of the design itself, the same on every screen size of device `d`: top-level layers
/// in pixels, panels without a maximum size, square layers that can stretch.
pub fn check_design(d: &Device, items: &[Item]) -> Vec<Finding> {
    let r = roles(items);
    let mut out = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let mut add = |rule, message: String, fix: String| {
            out.push(Finding { device: d.device, size: None, rule, severity: Severity::Fail, node: it.id, name: it.name.clone(), message, fix });
        };
        if it.depth == 1 && r.screen && (it.h != Axis::Scale || it.v != Axis::Scale) {
            add(
                Rule::Offset,
                format!("{} is sized in pixels (Offset), so it doesn't follow the screen: too big on small screens, tiny on big ones", it.name),
                "Set both of its constraints to Scale".to_string(),
            );
        }
        // A frame that isn't a screen never grows past its design size.
        if r.panel[i] && it.depth > 0 && (it.max.0.is_none() || it.max.1.is_none()) {
            add(
                Rule::NoMaxSize,
                format!("{} has no maximum size, so it grows huge on big monitors", it.name),
                format!("Give it a maximum width and height (for a main panel about {:.0} × {:.0})", PANEL_MAX_SIZE.0, PANEL_MAX_SIZE.1),
            );
        }
        let stretches = it.depth >= 2 || it.h == Axis::Scale || it.v == Axis::Scale || it.h == Axis::Stretch || it.v == Axis::Stretch;
        let square = it.text.is_none() && it.rect.w.min(it.rect.h) >= SQUARE_MIN && (it.rect.w / it.rect.h.max(1e-6) - 1.0).abs() <= SQUARE;
        if it.depth > 0 && square && stretches && !r.locked[i] {
            add(
                Rule::NoAspect,
                format!("{} is square but has no aspect-ratio lock, so it stretches on wider or narrower screens", it.name),
                "Lock its aspect ratio (or lock the panel it is in)".to_string(),
            );
        }
    }
    out
}

/// Check `items` (a root frame and its layers) on screen size `d`.
pub fn check(d: &Device, items: &[Item]) -> (Layout, Vec<Finding>) {
    let lay = layout(d, items);
    let r = roles(items);
    let zones = controls(d);
    let mut out = Vec::new();
    // A layer past the safe area or in a control zone is reported once: its children go with it.
    let mut edge_at: Option<usize> = None;
    let mut zone_at: Option<usize> = None;
    for (i, it) in items.iter().enumerate() {
        if edge_at.is_some_and(|k| it.depth <= k) {
            edge_at = None;
        }
        if zone_at.is_some_and(|k| it.depth <= k) {
            zone_at = None;
        }
        let rect = lay.rects[i];
        let mut add = |rule, severity, message: String, fix: String| {
            out.push(Finding { device: d.device, size: Some(d.id), rule, severity, node: it.id, name: it.name.clone(), message, fix });
        };
        if r.panel[i] {
            let (mw, mh) = (PANEL_MAX_SHARE.0 * lay.safe.w, PANEL_MAX_SHARE.1 * lay.safe.h);
            if rect.w > mw + 0.5 || rect.h > mh + 0.5 {
                add(
                    Rule::PanelSize,
                    Severity::Fail,
                    format!(
                        "{} is {} on {}: more than {:.0}% of the usable width or {:.0}% of the height, so it covers the game",
                        it.name,
                        px(&rect),
                        d.name,
                        PANEL_MAX_SHARE.0 * 100.0,
                        PANEL_MAX_SHARE.1 * 100.0
                    ),
                    format!("Make it smaller or give it a maximum size: here it may be at most {mw:.0} × {mh:.0}"),
                );
            }
        }
        if d.touch && it.clickable && rect.w.min(rect.h) < MIN_TAP - 0.05 {
            add(
                Rule::TapSize,
                Severity::Fail,
                format!("{} is {} on {}: too small to tap ({MIN_TAP:.0} × {MIN_TAP:.0} needed)", it.name, px(&rect), d.name),
                format!("Give it a minimum size of {MIN_TAP:.0} × {MIN_TAP:.0}, or make it bigger"),
            );
        }
        if let Some(seen) = text_seen(it, &rect) {
            if seen < d.min_text - 0.05 {
                add(
                    Rule::TextSize,
                    Severity::Fail,
                    format!("{} shows {seen:.0} px text on {}: too small to read ({:.0} px needed)", it.name, d.name, d.min_text),
                    format!("Make its text box bigger or the text larger, so it shows at {:.0} px or more here", d.min_text),
                );
            } else if seen > MAX_TEXT + 0.05 {
                add(
                    Rule::TextMax,
                    Severity::Warn,
                    format!("{} would be {seen:.0} px on {}: Roblox stops at {MAX_TEXT:.0} px", it.name, d.name),
                    format!("Keep text at most {MAX_TEXT:.0} px"),
                );
            }
        }
        if it.depth > 0 && edge_at.is_none() && !lay.safe.contains(&rect) {
            edge_at = Some(it.depth);
            let whole = Rect::new(0.0, 0.0, d.width, d.height);
            let fix = "Move it in, or make it smaller (Scale and a maximum size keep it on small screens)".to_string();
            if d.tv_safe > 0.0 && whole.contains(&rect) {
                add(
                    Rule::TvEdge,
                    Severity::Fail,
                    format!("{} is outside the {:.0}% margin on {}: a TV may cut it off", it.name, d.tv_safe * 100.0, d.name),
                    fix,
                );
            } else {
                let where_ = if !whole.contains(&rect) {
                    "goes off the screen"
                } else if rect.y < lay.area.y - 0.5 {
                    "is under the Roblox top bar"
                } else {
                    "goes past the safe area (notch or screen edge)"
                };
                add(Rule::SafeArea, Severity::Fail, format!("{} {where_} on {}", it.name, d.name), fix);
            }
        }
        let shown = it.clickable || it.text.is_some() || (r.top[i] && !r.panel[i]);
        if it.depth > 0
            && zone_at.is_none()
            && shown
            && let Some(z) = zones.iter().find(|z| z.rect.overlaps(&rect))
        {
            zone_at = Some(it.depth);
            add(
                Rule::Controls,
                Severity::Fail,
                format!("{} sits under the {} on {} while playing", it.name, z.label.to_lowercase(), d.name),
                "Move it out of the bottom corners (keep it above or beside the touch controls)".to_string(),
            );
        }
    }
    (lay, out)
}

/// One screen size's result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SizeCheck {
    pub size: &'static Device,
    pub layout: Layout,
    pub findings: Vec<Finding>,
}

impl SizeCheck {
    pub fn passed(&self) -> bool {
        !self.findings.iter().any(|f| f.severity == Severity::Fail)
    }
}

/// Device tab `d` checked at each of its sizes: the design's own problems, then each size's.
pub fn check_device(d: &Device, items: &[Item]) -> (Vec<Finding>, Vec<SizeCheck>) {
    let design = check_design(d, items);
    let sizes = sizes_of(d.device)
        .into_iter()
        .map(|s| {
            let (layout, findings) = check(s, items);
            SizeCheck { size: s, layout, findings }
        })
        .collect();
    (design, sizes)
}
