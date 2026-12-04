//! The colour picker's colour maths and paint edits, ported from FigCraft's
//! `crates/ui-egui/src/widgets/colorpicker.rs` (`model_fields`, `Polar`, `sv_square`,
//! `hue_slider`, `alpha_slider`, `paint_type_row`, `blend_row`, `gradient_controls`,
//! `image_controls`, `pattern_controls`, `set_color`) and `widgets.rs` `paint_swatch`.
//!
//! For other sections with a colour (Effects, Selection colors, layout grids):
//! - [`ColorView::of`] is what the interface's colour components show of a colour (hex, alpha,
//!   the square's and sliders' positions, every model's fields, CSS to draw it with).
//! - [`ColorEdit::apply`] turns what the square, the sliders, the Hex or CSS field or a swatch sent
//!   into the new colour.
//! - [`field_value`] and [`with_field`] are a model field's number (`rgb.0`, `hsl.2`, `alpha`…) and
//!   the colour with it set: a section's number field keys end in these, and its `shown` and
//!   `command` call them.

use figcraft_color::{
    BlendMode, Color, ColorProfile, ColorStop, Gradient, GradientKind, Hsb, Hsl, ImageScaleMode, Lch, Oklch, Paint, PaintKind, PatternAlign,
    PatternTile, ProfileConversion,
};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// A colour as the picker and its fields show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorView {
    /// The colour's 8-bit RGBA as `RRGGBBAA`: what it is to the interface (a hue the interface
    /// keeps while a grey shows stays only while this does), and what a swatch of it sends back.
    pub key: String,
    /// `RRGGBB`, as the Hex field shows it.
    pub hex: String,
    /// Alpha in percent (rounded), as the alpha field shows it.
    pub alpha: f64,
    /// CSS for the colour with its alpha, and without, as the screen shows them (the document's
    /// profile converted to sRGB, as FigCraft's `doc_c32` does).
    pub css: String,
    pub opaque: String,
    /// CSS for the pure hue (the square's colour at full saturation and brightness).
    pub hue: String,
    /// Hue (0–360), saturation and brightness (0–1): where the square's and hue slider's knobs sit.
    pub square: [f64; 3],
    /// Each model's three fields, as FigCraft shows them (rounded to their decimals).
    pub rgb: [f64; 3],
    pub hsl: [f64; 3],
    pub hsb: [f64; 3],
    pub lch: [f64; 3],
    pub oklch: [f64; 3],
    /// The CSS field's text (`#RRGGBB`, or `rgba(…)` with alpha).
    pub css_text: String,
    /// A Display P3 colour sRGB can't show (the picker's "Outside sRGB" note).
    pub outside_srgb: bool,
}

/// How the screen shows the document's colours.
fn to_screen(profile: ColorProfile) -> ProfileConversion {
    profile.conversion_to(ColorProfile::Srgb)
}

/// `c` as CSS for the screen (`rgba(r, g, b, a)`).
fn css(conv: &ProfileConversion, c: Color) -> String {
    let [r, g, b, a] = conv.apply(c).to_rgba8();
    format!("rgba({r}, {g}, {b}, {})", (f64::from(a) / 255.0 * 1000.0).round() / 1000.0)
}

/// `RRGGBBAA` of a colour.
pub fn key_of(c: Color) -> String {
    let [r, g, b, a] = c.to_rgba8();
    format!("{r:02X}{g:02X}{b:02X}{a:02X}")
}

fn rounded(v: f64, decimals: i32) -> f64 {
    let p = 10f64.powi(decimals);
    (v * p).round() / p
}

impl ColorView {
    /// What the picker shows of `c` in a document of `profile`.
    pub fn of(c: Color, profile: ColorProfile) -> Self {
        let conv = to_screen(profile);
        let hsb = Hsb::from_color(c);
        let polar = |p: Polar| {
            let fields = p.fields();
            let v = p.shown(c);
            [0, 1, 2].map(|k| rounded(v[k], fields[k].decimals))
        };
        let [r, g, b, _] = c.to_rgba8();
        Self {
            key: key_of(c),
            hex: c.to_hex(),
            alpha: (f64::from(c.a) * 100.0).round(),
            css: css(&conv, c),
            opaque: css(&conv, c.with_alpha(1.0)),
            hue: css(&conv, Hsb { h: hsb.h, s: 1.0, b: 1.0 }.to_color()),
            square: [f64::from(hsb.h), f64::from(hsb.s), f64::from(hsb.b)],
            rgb: [f64::from(r), f64::from(g), f64::from(b)],
            hsl: polar(Polar::Hsl),
            hsb: polar(Polar::Hsb),
            lch: polar(Polar::Lch),
            oklch: polar(Polar::Oklch),
            css_text: c.to_css(),
            outside_srgb: conv.clips(c),
        }
    }
}

/// One field of a [`Polar`] model: decimals shown and range (0..=max, or a hue that wraps at 360).
struct PolarField {
    decimals: i32,
    max: f64,
    wraps: bool,
}

const fn field(decimals: i32, max: f64) -> PolarField {
    PolarField { decimals, max, wraps: false }
}

const HUE: PolarField = PolarField { decimals: 0, max: 360.0, wraps: true };

/// The three-field models, in their CSS units (FigCraft's `Polar`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Polar {
    Hsl,
    Hsb,
    Lch,
    Oklch,
}

impl Polar {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "hsl" => Self::Hsl,
            "hsb" => Self::Hsb,
            "lch" => Self::Lch,
            "oklch" => Self::Oklch,
            _ => return None,
        })
    }

    const HSL: [PolarField; 3] = [HUE, field(0, 100.0), field(0, 100.0)];
    const HSB: [PolarField; 3] = [HUE, field(0, 100.0), field(0, 100.0)];
    const LCH: [PolarField; 3] = [field(0, 100.0), field(0, 230.0), HUE];
    const OKLCH: [PolarField; 3] = [field(0, 100.0), field(2, 0.5), HUE];

    const fn fields(self) -> &'static [PolarField; 3] {
        match self {
            Self::Hsl => &Self::HSL,
            Self::Hsb => &Self::HSB,
            Self::Lch => &Self::LCH,
            Self::Oklch => &Self::OKLCH,
        }
    }

    fn values(self, c: Color) -> [f64; 3] {
        let v = match self {
            Self::Hsl => {
                let x = Hsl::from_color(c);
                [x.h, x.s * 100.0, x.l * 100.0]
            }
            Self::Hsb => {
                let x = Hsb::from_color(c);
                [x.h, x.s * 100.0, x.b * 100.0]
            }
            Self::Lch => {
                let x = Lch::from_color(c);
                [x.l, x.c, x.h]
            }
            Self::Oklch => {
                let x = Oklch::from_color(c);
                [x.l * 100.0, x.c, x.h]
            }
        };
        v.map(f64::from)
    }

    /// What the model's fields show of `c`: the values last typed or scrubbed while `c` is still
    /// the colour they made, else `c`'s own.
    fn shown(self, c: Color) -> [f64; 3] {
        let rgb = rgb8(c);
        let kept = KEPT.lock().ok().and_then(|list| list.iter().find(|k| k.model == self && k.rgb == rgb).map(|k| k.values));
        kept.unwrap_or_else(|| self.values(c))
    }

    /// Keep `values`, which made `c`, for the fields to show while `c` stays.
    fn keep(self, values: [f64; 3], c: Color) {
        let rgb = rgb8(c);
        if let Ok(mut list) = KEPT.lock() {
            list.retain(|k| !(k.model == self && k.rgb == rgb));
            list.insert(0, Kept { model: self, values, rgb });
            list.truncate(KEPT_MAX);
        }
    }

    /// Opaque.
    fn color(self, v: [f64; 3]) -> Color {
        let [a, b, d] = v.map(|v| v as f32);
        match self {
            Self::Hsl => Hsl { h: a, s: b / 100.0, l: d / 100.0 }.to_color(),
            Self::Hsb => Hsb { h: a, s: b / 100.0, b: d / 100.0 }.to_color(),
            Self::Lch => Lch { l: a, c: b, h: d }.to_color(),
            Self::Oklch => Oklch { l: a / 100.0, c: b, h: d }.to_color(),
        }
    }
}

/// Polar fields last typed or scrubbed, with the colour they made (FigCraft's `cp_polar` picker
/// state): while a colour is still theirs its fields show them, so a hue typed on a grey, or a
/// chroma lowered to fit sRGB, isn't read back from the colour and lost. FigCraft keeps the last
/// model's values in its interface's memory; the bridge has one per model and colour, the latest
/// few, here (the `Bridge` struct is shared), so [`field_value`] and [`with_field`] keep their
/// signatures. Alpha doesn't change these values: only the RGB has to match.
struct Kept {
    model: Polar,
    values: [f64; 3],
    rgb: [u8; 3],
}

const KEPT_MAX: usize = 8;

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

fn rgb8(c: Color) -> [u8; 3] {
    let [r, g, b, _] = c.to_rgba8();
    [r, g, b]
}

/// A model field's name split: `rgb.1` → ("rgb", 1).
fn model_field(f: &str) -> Option<(&str, usize)> {
    let (model, k) = f.split_once('.')?;
    let k: usize = k.parse().ok().filter(|k| *k < 3)?;
    Some((model, k))
}

/// What field `f` (`rgb.0`…`oklch.2`, or `alpha` in percent) shows of `c`.
pub fn field_value(c: Color, f: &str) -> Option<f64> {
    if f == "alpha" {
        return Some((f64::from(c.a) * 100.0).round());
    }
    let (model, k) = model_field(f)?;
    if model == "rgb" {
        return c.to_rgba8().get(k).map(|v| f64::from(*v));
    }
    let p = Polar::of(model)?;
    Some(rounded(p.shown(c)[k], p.fields()[k].decimals))
}

/// `c` with field `f` set to `v` (as the field shows it), as FigCraft's `model_fields` writes it.
pub fn with_field(c: Color, f: &str, v: f64) -> Option<Color> {
    if !v.is_finite() {
        return None;
    }
    if f == "alpha" {
        return Some(c.with_alpha((v / 100.0).clamp(0.0, 1.0) as f32));
    }
    let (model, k) = model_field(f)?;
    if model == "rgb" {
        let [r, g, b, _] = c.to_rgba8();
        let mut rgb = [f64::from(r), f64::from(g), f64::from(b)];
        rgb[k] = v.clamp(0.0, 255.0);
        return Some(Color::new((rgb[0] / 255.0) as f32, (rgb[1] / 255.0) as f32, (rgb[2] / 255.0) as f32, c.a));
    }
    let p = Polar::of(model)?;
    let spec = &p.fields()[k];
    let mut vals = p.shown(c);
    vals[k] = if spec.wraps { v.rem_euclid(360.0) } else { v.clamp(0.0, spec.max) };
    let col = p.color(vals).with_alpha(c.a);
    p.keep(vals, col);
    Some(col)
}

/// A colour edit from the picker: the square or hue slider (`hsb`), the alpha slider, the Hex or CSS
/// field, or a swatch (`color`, its [`ColorView::key`]). What isn't sent stays.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ColorEdit {
    /// Hue 0–360, saturation and brightness 0–1.
    pub hsb: Option<[f64; 3]>,
    /// 0–1.
    pub alpha: Option<f64>,
    pub hex: Option<String>,
    pub css: Option<String>,
    pub color: Option<String>,
}

impl ColorEdit {
    /// The colour `c` becomes; `None` when a typed colour doesn't read.
    pub fn apply(&self, c: Color) -> Option<Color> {
        let mut out = c;
        if let Some([h, s, b]) = self.hsb {
            // FigCraft's hue slider stops short of 360 (where the hue would wrap back to red).
            let hsb = Hsb { h: (h as f32).clamp(0.0, 359.9), s: (s as f32).clamp(0.0, 1.0), b: (b as f32).clamp(0.0, 1.0) };
            out = hsb.to_color().with_alpha(out.a);
        }
        if let Some(a) = self.alpha.filter(|a| a.is_finite()) {
            out = out.with_alpha(a.clamp(0.0, 1.0) as f32);
        }
        if let Some(h) = &self.hex {
            // A hex with its own alpha sets it; one without keeps the colour's.
            let n = Color::from_hex_or_name(h)?;
            out = n.with_alpha(if n.a < 1.0 { n.a } else { out.a });
        }
        if let Some(t) = &self.css {
            out = Color::parse_css(t)?;
        }
        if let Some(k) = &self.color {
            out = Color::from_hex(k)?;
        }
        Some(out)
    }
}

/// One gradient stop as the picker shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StopView {
    /// 0–1 along the bar.
    pub position: f64,
    pub color: ColorView,
}

/// An image paint's settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageView {
    /// The image's key in the document (a preview is asked for by it).
    pub hash: String,
    /// "Fill", "Fit", "Crop" or "Tile".
    pub scale_mode: &'static str,
    /// Exposure, contrast, saturation, temperature, tint, highlights, shadows: each −1…1.
    pub filters: [f64; 7],
}

/// A pattern paint's settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternView {
    /// The tiled layer's id.
    pub source: String,
    /// "grid", "horizontalHex", "verticalHex".
    pub tile: &'static str,
    /// "start", "center", "end".
    pub align: &'static str,
    /// Percent.
    pub scale: f64,
    pub spacing: [f64; 2],
}

/// A paint as a row's swatch and the picker show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaintView {
    /// "solid", "linear", "radial", "angular", "diamond", "image" or "pattern".
    pub kind: &'static str,
    /// The row's text: the hex of a solid colour, else the kind's name ("Linear", "Image").
    pub label: String,
    /// The paint's own opacity in percent (the row's opacity field).
    pub opacity: f64,
    pub visible: bool,
    /// The paint's blend mode's name ("Normal", "Multiply"…).
    pub blend: &'static str,
    /// A CSS background for the swatch (none for an image or pattern: it shows their icon).
    pub swatch: Option<String>,
    /// A solid paint's colour, its opacity as the alpha (what the picker edits).
    pub color: Option<ColorView>,
    /// A gradient's stops and a CSS bar of it.
    pub stops: Vec<StopView>,
    pub bar: Option<String>,
    pub image: Option<ImageView>,
    pub pattern: Option<PatternView>,
}

/// The kind name of a paint the picker's type row and the interface use.
pub fn kind_name(p: &Paint) -> &'static str {
    match &p.kind {
        PaintKind::Solid { .. } => "solid",
        PaintKind::Gradient(g) => match g.kind {
            GradientKind::Linear => "linear",
            GradientKind::Radial => "radial",
            GradientKind::Angular => "angular",
            GradientKind::Diamond => "diamond",
        },
        PaintKind::Image(_) => "image",
        PaintKind::Pattern(_) => "pattern",
    }
}

/// A gradient across the bar, left to right, as CSS.
fn gradient_css(conv: &ProfileConversion, g: &Gradient) -> String {
    let stops: Vec<String> =
        g.sorted_stops().iter().map(|s| format!("{} {}%", css(conv, s.color), rounded(f64::from(s.position) * 100.0, 2))).collect();
    match stops.as_slice() {
        [one] => format!("linear-gradient(90deg, {one}, {one})"),
        _ => format!("linear-gradient(90deg, {})", stops.join(", ")),
    }
}

impl PaintView {
    /// What a row and the picker show of `p` in a document of `profile`.
    pub fn of(p: &Paint, profile: ColorProfile) -> Self {
        let conv = to_screen(profile);
        let mut v = Self {
            kind: kind_name(p),
            label: p.label(),
            opacity: rounded(f64::from(p.opacity) * 100.0, 2),
            visible: p.visible,
            blend: p.blend.label(),
            swatch: None,
            color: None,
            stops: Vec::new(),
            bar: None,
            image: None,
            pattern: None,
        };
        match &p.kind {
            PaintKind::Solid { color } => {
                // FigCraft's swatch: left half opaque, right half with the alpha.
                let shown = color.with_alpha(color.a * p.opacity);
                let opaque = css(&conv, color.with_alpha(1.0));
                v.swatch = Some(if shown.a >= 0.999 {
                    format!("linear-gradient({opaque}, {opaque})")
                } else {
                    format!("linear-gradient(90deg, {opaque} 50%, {} 50%)", css(&conv, shown))
                });
                v.color = Some(ColorView::of(shown, profile));
            }
            PaintKind::Gradient(g) => {
                let bar = gradient_css(&conv, g);
                v.swatch = Some(bar.clone());
                v.bar = Some(bar);
                v.stops = g.stops.iter().map(|s| StopView { position: f64::from(s.position), color: ColorView::of(s.color, profile) }).collect();
            }
            PaintKind::Image(img) => {
                let f = img.filters;
                v.image = Some(ImageView {
                    hash: img.image.clone(),
                    scale_mode: scale_mode_name(img.scale_mode),
                    filters: [f.exposure, f.contrast, f.saturation, f.temperature, f.tint, f.highlights, f.shadows].map(f64::from),
                });
            }
            PaintKind::Pattern(pt) => {
                v.pattern = Some(PatternView {
                    source: pt.source.to_string(),
                    tile: match pt.tile {
                        PatternTile::Grid => "grid",
                        PatternTile::HorizontalHex => "horizontalHex",
                        PatternTile::VerticalHex => "verticalHex",
                    },
                    align: match pt.align {
                        PatternAlign::Start => "start",
                        PatternAlign::Center => "center",
                        PatternAlign::End => "end",
                    },
                    scale: rounded(pt.scale * 100.0, 2),
                    spacing: [pt.spacing.0, pt.spacing.1],
                });
            }
        }
        v
    }
}

fn scale_mode_name(m: ImageScaleMode) -> &'static str {
    match m {
        ImageScaleMode::Fill => "Fill",
        ImageScaleMode::Fit => "Fit",
        ImageScaleMode::Crop => "Crop",
        ImageScaleMode::Tile => "Tile",
    }
}

/// An edit the picker makes to a paint (besides its number fields).
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum PaintEdit {
    /// The colour: a solid paint's, or gradient stop `stop`'s (FigCraft's `set_color` and the
    /// square, sliders and fields).
    Color {
        color: ColorEdit,
        #[serde(default)]
        stop: Option<usize>,
    },
    /// The paint type row: "solid", "linear", "radial", "angular", "diamond" or "pattern" (an image
    /// comes from a file: `image.replace`).
    Kind {
        kind: String,
    },
    /// The paint's own blend mode (its name, "Multiply").
    Blend {
        blend: String,
    },
    /// A gradient stop dragged along the bar to `position` (0–1).
    MoveStop {
        stop: usize,
        position: f64,
    },
    /// A click on the bar: a stop there, the colour the gradient has there.
    AddStop {
        position: f64,
    },
    RemoveStop {
        stop: usize,
    },
    /// Flip: the stops run the other way.
    Flip,
    /// Rotate 90°: the gradient's handles turn about its start.
    Rotate,
    /// An image's scale mode ("Fill", "Fit", "Crop", "Tile").
    ScaleMode {
        mode: String,
    },
    /// Rotate an image 90°.
    RotateImage,
    /// An image adjustment ("exposure"…"shadows") set to `value` (−1…1).
    Filter {
        name: String,
        value: f64,
    },
    /// A pattern's tiled layer, tile type ("grid", "horizontalHex", "verticalHex") or alignment.
    Source {
        source: String,
    },
    Tile {
        tile: String,
    },
    Align {
        align: String,
    },
}

/// The gradient kinds by their names.
fn gradient_kind(name: &str) -> Option<GradientKind> {
    Some(match name {
        "linear" => GradientKind::Linear,
        "radial" => GradientKind::Radial,
        "angular" => GradientKind::Angular,
        "diamond" => GradientKind::Diamond,
        _ => return None,
    })
}

/// A paint's colour set to `c` (FigCraft's `set_color`): a solid paint's colour and opacity, or
/// gradient stop `stop`'s colour (the first when it has no such stop).
fn set_color(p: &mut Paint, c: Color, stop: Option<usize>) {
    match &mut p.kind {
        PaintKind::Solid { color } => {
            *color = c.with_alpha(1.0);
            p.opacity = c.a;
        }
        PaintKind::Gradient(g) => {
            let i = stop.filter(|i| *i < g.stops.len()).unwrap_or(0);
            if let Some(s) = g.stops.get_mut(i) {
                s.color = c;
            }
        }
        PaintKind::Image(_) | PaintKind::Pattern(_) => {}
    }
}

/// `p` with its colour (a solid's, or stop `stop`'s) set to `c`.
pub fn with_color(p: &Paint, c: Color, stop: Option<usize>) -> Paint {
    let mut out = p.clone();
    set_color(&mut out, c, stop);
    out
}

/// The colour a paint's picker edits: a solid paint's (with its opacity), or stop `stop`'s.
pub fn edited_color(p: &Paint, stop: Option<usize>) -> Option<Color> {
    match &p.kind {
        PaintKind::Solid { color } => Some(color.with_alpha(color.a * p.opacity)),
        PaintKind::Gradient(g) => g.stops.get(stop.filter(|i| *i < g.stops.len()).unwrap_or(0)).map(|s| s.color),
        PaintKind::Image(_) | PaintKind::Pattern(_) => None,
    }
}

/// The paint type row's switch (FigCraft's `paint_type_row`): a solid of the paint's colour, or a
/// gradient keeping the stops it had. `pattern`: the layer a new pattern tiles.
fn switch_kind(p: &mut Paint, kind: &str, pattern: Option<u64>) -> Result<(), String> {
    let base = p.preview_color();
    p.kind = match (kind, gradient_kind(kind)) {
        ("solid", _) => PaintKind::Solid { color: base.with_alpha(1.0) },
        ("pattern", _) => match pattern {
            Some(id) => Paint::pattern(id).kind,
            None => return Err("Add a layer or component to tile first".into()),
        },
        (_, Some(k)) => match &p.kind {
            PaintKind::Gradient(g) => {
                let mut ng = Gradient::default_for(k, base);
                if g.stops.len() >= 2 {
                    ng.stops = g.stops.clone();
                }
                PaintKind::Gradient(ng)
            }
            _ => PaintKind::Gradient(Gradient::default_for(k, base)),
        },
        _ => return Err(format!("no paint type {kind}")),
    };
    Ok(())
}

/// The gradient bar's and buttons' edits (FigCraft's `gradient_controls`).
fn edit_gradient(g: &mut Gradient, e: &PaintEdit) {
    match e {
        PaintEdit::MoveStop { stop, position } => {
            if let Some(s) = g.stops.get_mut(*stop) {
                s.position = (*position as f32).clamp(0.0, 1.0);
            }
        }
        PaintEdit::AddStop { position } => {
            let pos = (*position as f32).clamp(0.0, 1.0);
            let color = g.sample(pos);
            g.stops.push(ColorStop { position: pos, color });
        }
        PaintEdit::RemoveStop { stop } => {
            if g.stops.len() > 2 && *stop < g.stops.len() {
                g.stops.remove(*stop);
            }
        }
        PaintEdit::Flip => g.stops.iter_mut().for_each(|s| s.position = 1.0 - s.position),
        PaintEdit::Rotate => {
            let (fx, fy) = g.from;
            let rot = |(x, y): (f64, f64)| (fx - (y - fy), fy + (x - fx));
            g.to = rot(g.to);
            g.width = rot(g.width);
        }
        _ => {}
    }
}

/// The image controls' edits (FigCraft's `image_controls`).
fn edit_image(img: &mut figcraft_color::ImagePaint, e: &PaintEdit) {
    match e {
        PaintEdit::ScaleMode { mode } => {
            img.scale_mode = match mode.as_str() {
                "Fit" => ImageScaleMode::Fit,
                "Crop" => ImageScaleMode::Crop,
                "Tile" => ImageScaleMode::Tile,
                _ => ImageScaleMode::Fill,
            };
        }
        PaintEdit::RotateImage => {
            img.rotation = (img.rotation + 1) % 4;
            if img.scale_mode == ImageScaleMode::Crop {
                img.crop = None;
            }
        }
        PaintEdit::Filter { name, value } => {
            let v = if value.is_finite() { value.clamp(-1.0, 1.0) as f32 } else { 0.0 };
            let f = &mut img.filters;
            match name.as_str() {
                "exposure" => f.exposure = v,
                "contrast" => f.contrast = v,
                "saturation" => f.saturation = v,
                "temperature" => f.temperature = v,
                "tint" => f.tint = v,
                "highlights" => f.highlights = v,
                _ => f.shadows = v,
            }
        }
        _ => {}
    }
}

/// The pattern controls' menus (FigCraft's `pattern_controls`).
fn edit_pattern(pt: &mut figcraft_color::PatternPaint, e: &PaintEdit) {
    match e {
        PaintEdit::Source { source } => {
            if let Ok(id) = source.parse() {
                pt.source = id;
            }
        }
        PaintEdit::Tile { tile } => {
            pt.tile = match tile.as_str() {
                "horizontalHex" => PatternTile::HorizontalHex,
                "verticalHex" => PatternTile::VerticalHex,
                _ => PatternTile::Grid,
            };
        }
        PaintEdit::Align { align } => {
            pt.align = match align.as_str() {
                "center" => PatternAlign::Center,
                "end" => PatternAlign::End,
                _ => PatternAlign::Start,
            };
        }
        _ => {}
    }
}

/// `p` after the picker's edit `e`. `pattern`: the layer a switch to a pattern tiles.
pub fn apply(p: &Paint, e: &PaintEdit, pattern: Option<u64>) -> Result<Paint, String> {
    let mut out = p.clone();
    match e {
        PaintEdit::Color { color, stop } => {
            let c = edited_color(p, *stop).ok_or("this paint has no colour to set")?;
            let nc = color.apply(c).ok_or("not a colour")?;
            set_color(&mut out, nc, *stop);
        }
        PaintEdit::Kind { kind } => switch_kind(&mut out, kind, pattern)?,
        PaintEdit::Blend { blend } => {
            out.blend = BlendMode::ALL.into_iter().find(|b| b.label() == blend).ok_or_else(|| format!("no blend mode {blend}"))?;
        }
        _ => match &mut out.kind {
            PaintKind::Gradient(g) => edit_gradient(g, e),
            PaintKind::Image(img) => edit_image(img, e),
            PaintKind::Pattern(pt) => edit_pattern(pt, e),
            PaintKind::Solid { .. } => {}
        },
    }
    Ok(out)
}

/// A pattern number field (`patternScale` in percent, `patternGapX`, `patternGapY`) of `p`.
pub fn pattern_value(p: &Paint, f: &str) -> Option<f64> {
    let PaintKind::Pattern(pt) = &p.kind else { return None };
    match f {
        "patternScale" => Some(rounded(pt.scale * 100.0, 2)),
        "patternGapX" => Some(pt.spacing.0),
        "patternGapY" => Some(pt.spacing.1),
        _ => None,
    }
}

/// `p` with pattern field `f` set to `v` (clamped as FigCraft's `pattern_controls` does).
pub fn with_pattern(p: &Paint, f: &str, v: f64) -> Option<Paint> {
    let mut out = p.clone();
    let PaintKind::Pattern(pt) = &mut out.kind else { return None };
    match f {
        "patternScale" => {
            let (lo, hi) = figcraft_color::PatternPaint::SCALE_RANGE;
            pt.scale = (v / 100.0).clamp(lo, hi);
        }
        "patternGapX" => pt.spacing.0 = v.clamp(0.0, figcraft_color::PatternPaint::MAX_SPACING),
        "patternGapY" => pt.spacing.1 = v.clamp(0.0, figcraft_color::PatternPaint::MAX_SPACING),
        _ => return None,
    }
    Some(out)
}
