//! The design panel's Fill section and the paint list it shares with Stroke, ported from FigCraft's
//! `crates/ui-egui/src/panels/right/paints.rs` (`paints`, `paint_row`, `range_fill`, `paint_label`)
//! and its colour picker (`crates/ui-egui/src/widgets/colorpicker.rs`; the colour maths are in
//! [`color`]). The picker is a lookup (`act("paints", "picker")`) and its edits come back as
//! `act("paints", "edit")`; its number fields are `paints.<paint>.<field>` keys.

pub(crate) mod color;

use figcraft_color::{Color, ImageFilters, Paint, PaintKind};
use figcraft_doc::{Document, Node, NodeId, NodeKind, StyleKind};
use figcraft_engine::cmd::lists::{character_fills, paint_binding_key};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use self::color::{ColorView, PaintEdit, PaintView};
use super::common;
use crate::Bridge;

/// A Fill (or Stroke) section's paint list (`None` values: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paints {
    /// Fills (true) or strokes.
    pub fills: bool,
    /// The paints, the top one first (FigCraft draws the last paint on top); `None`: the layers'
    /// lists differ ("Click + to replace mixed content").
    pub rows: Option<Vec<PaintRow>>,
    /// No paints (or Mixed): the title shows dim.
    pub empty: bool,
    /// Regions selected in vector edit mode: the rows are their own fills, which have no style, no
    /// variable and no image crop (no Styles button either).
    pub region: bool,
    /// The colour style the layers use for this list.
    pub style: Option<StyleLink>,
    /// A copied fill (or stroke) can be pasted.
    pub can_paste: bool,
    /// A selected range of text: the section edits that range's fill instead.
    pub range: Option<RangeFill>,
}

/// One paint's row.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaintRow {
    /// Its index in the list (bottom first), as the engine's commands take it.
    pub index: usize,
    pub paint: PaintView,
    /// A colour variable bound to this paint's colour.
    pub bound: Option<Bound>,
    /// One layer's image fill: the row's Crop image button shows.
    pub crop: bool,
}

/// A colour variable bound to a paint.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bound {
    /// The layers' binding key (`fill`, `fills/1/color`).
    pub key: String,
    pub name: String,
    /// It is every layer's only paint: a click on it opens the Styles picker.
    pub only: bool,
}

/// The style a paint list links to.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleLink {
    pub id: String,
    pub name: String,
}

/// The fill of a selected range of text (FigCraft's `range_fill`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeFill {
    pub id: String,
    pub start: usize,
    pub end: usize,
    /// The range's top fill when every character shares one list (`None`: Mixed).
    pub paint: Option<PaintView>,
}

/// The section for the selection, or `None` when FigCraft shows none.
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Paints> {
    let mut p = list(b, doc, sel, true);
    if let Some((id, start, end)) = figcraft_engine::textedit::selected_range(&b.session)
        && start < end
        && sel.contains(&id)
    {
        let paint = range_paints(doc, id, start, end).and_then(|l| l.first().map(|p| PaintView::of(p, doc.color_profile)));
        p.range = Some(RangeFill { id: id.0.to_string(), start, end, paint });
    }
    Some(p)
}

/// The fills over a text range, when every character shares them (FigCraft's `range_fill`).
fn range_paints(doc: &Document, id: NodeId, start: usize, end: usize) -> Option<Vec<Paint>> {
    let n = doc.node(id)?;
    let tx = n.kind.text()?;
    let mut it =
        tx.spans().into_iter().filter(|(s, e, _)| *s < end && *e > start).map(|(_, _, st)| st.fills.clone().unwrap_or_else(|| n.fills.clone()));
    let first = it.next()?;
    it.all(|f| f == first).then_some(first)
}

/// The fills (or strokes) of the selection as FigCraft's `paints` lists them.
pub(crate) fn list(b: &Bridge, doc: &Document, sel: &[NodeId], fills: bool) -> Paints {
    // Regions selected in vector edit mode: their own fills (#1875).
    let region_list = match sel {
        [id] if fills => figcraft_engine::vectoredit::selected_region_fills(&b.session, *id),
        _ => None,
    };
    let region = region_list.is_some();
    // Else a text's fills are what its characters show: one list they share, or Mixed (#1856).
    let list = region_list.unwrap_or_else(|| common(doc, sel, |n| if fills { character_fills(n) } else { Some(n.strokes.clone()) }).flatten());
    let rows = list.as_ref().map(|l| {
        l.iter()
            .enumerate()
            .rev()
            .map(|(i, p)| PaintRow {
                index: i,
                paint: PaintView::of(p, doc.color_profile),
                bound: if region { None } else { bound(doc, sel, fills, i, p) },
                crop: fills && sel.len() == 1 && !region && matches!(p.kind, PaintKind::Image(_)),
            })
            .collect()
    });
    Paints {
        fills,
        empty: list.as_ref().is_none_or(Vec::is_empty),
        rows,
        region,
        style: if region { None } else { style_link(doc, sel, fills) },
        can_paste: b.session.clipboard.paint.as_ref().is_some_and(|(f, _)| *f == fills),
        range: None,
    }
}

/// The colour variable bound to solid paint `i` of every layer (FigCraft's `bound_name`).
fn bound(doc: &Document, sel: &[NodeId], fills: bool, i: usize, p: &Paint) -> Option<Bound> {
    if !matches!(p.kind, PaintKind::Solid { .. }) {
        return None;
    }
    let key = paint_binding_key(doc.node(*sel.first()?)?, fills, i)?.to_string();
    let var = common(doc, sel, |n| n.bound.get(&key).cloned()).flatten()?;
    let name = doc.variables.get_by_id(&var)?.name.clone();
    let only = sel.iter().all(|id| doc.node(*id).is_some_and(|n| if fills { n.fills.len() } else { n.strokes.len() } == 1));
    Some(Bound { key, name, only })
}

/// The style the layers' fills (or strokes) link to, when they all link to the same one.
fn style_link(doc: &Document, sel: &[NodeId], fills: bool) -> Option<StyleLink> {
    let id = common(doc, sel, |n| if fills { n.styles.fill.clone() } else { n.styles.stroke.clone() }).flatten()?;
    let name = doc.style(&id).map_or_else(|| "Missing style".to_string(), |s| s.name.clone());
    Some(StyleLink { id, name })
}

// ---- Number fields: `paints.fill.<i>.<field>`, `paints.stroke.<i>.<field>`,
// `paints.range.<start>.<end>.<field>`, with `stop.<s>.` before the field for a gradient stop.

/// Which paint a field edits.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Paint {
        fills: bool,
        index: usize,
    },
    /// A text range's top fill.
    Range {
        start: usize,
        end: usize,
    },
}

struct FieldKey {
    slot: Slot,
    stop: Option<usize>,
    field: String,
}

fn parse_key(key: &str) -> Option<FieldKey> {
    let parts: Vec<&str> = key.split('.').collect();
    let num = |i: usize| parts.get(i).and_then(|s| s.parse::<usize>().ok());
    let (slot, mut rest) = match *parts.first()? {
        "fill" => (Slot::Paint { fills: true, index: num(1)? }, 2),
        "stroke" => (Slot::Paint { fills: false, index: num(1)? }, 2),
        "range" => (Slot::Range { start: num(1)?, end: num(2)? }, 3),
        _ => return None,
    };
    let mut stop = None;
    if parts.get(rest) == Some(&"stop") {
        stop = Some(num(rest + 1)?);
        rest += 2;
    }
    Some(FieldKey { slot, stop, field: parts.get(rest..)?.join(".") })
}

/// The paint a field slot shows on layer `n`.
fn slot_paint(doc: &Document, n: &Node, slot: Slot) -> Option<Paint> {
    match slot {
        Slot::Paint { fills, index } => {
            let list = if fills { character_fills(n)? } else { n.strokes.clone() };
            list.get(index).cloned()
        }
        Slot::Range { start, .. } => range_fills(doc, n.id, start)?.into_iter().next(),
    }
}

/// The fills a text range paints with (its own, else the layer's).
fn range_fills(doc: &Document, id: NodeId, start: usize) -> Option<Vec<Paint>> {
    let n = doc.node(id)?;
    let t = n.kind.text()?;
    Some(t.style_at(start).fills.clone().unwrap_or_else(|| n.fills.clone()))
}

/// The command writing `paint` to `slot` of `ids`.
fn slot_command(slot: Slot, ids: &Value, paint: &Paint) -> (String, Value) {
    match slot {
        Slot::Paint { fills, index } => (if fills { "fill.set" } else { "stroke.set" }.into(), json!({ "ids": ids, "index": index, "paint": paint })),
        Slot::Range { start, end } => {
            let id = ids.get(0).cloned().unwrap_or(Value::Null);
            ("text.style".into(), json!({ "id": id, "start": start, "end": end, "textFills": [paint] }))
        }
    }
}

/// A number field's value on one layer (its key without the `paints.` prefix), for relative edits on
/// a mixed selection.
pub(crate) fn shown(doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let k = parse_key(key)?;
    let p = slot_paint(doc, n, k.slot)?;
    match k.field.as_str() {
        "opacity" => Some(f64::from(p.opacity) * 100.0),
        f if f.starts_with("pattern") => color::pattern_value(&p, f),
        f => color::field_value(color::edited_color(&p, k.stop)?, f),
    }
}

/// The command a number field runs to set `v` (the engine's value) on `ids`; `None`: `node.set`
/// with the key as the property.
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let k = parse_key(key)?;
    // A row's opacity: FigCraft's `paint_row` sets it on its own (`fill.set {opacity}`).
    if let (Slot::Paint { fills, index }, "opacity") = (k.slot, k.field.as_str()) {
        let cmd = if fills { "fill.set" } else { "stroke.set" };
        return Some((cmd.into(), json!({ "ids": ids, "index": index, "opacity": (v / 100.0).clamp(0.0, 1.0) })));
    }
    let id = ids.as_array()?.first().and_then(figcraft_engine::params::id_of)?;
    let p = slot_paint(doc, doc.node(id)?, k.slot)?;
    let np = if k.field.starts_with("pattern") {
        color::with_pattern(&p, &k.field, v)?
    } else {
        let c = color::with_field(color::edited_color(&p, k.stop)?, &k.field, v)?;
        color::with_color(&p, c, k.stop)
    };
    Some(slot_command(k.slot, ids, &np))
}

// ---- The colour picker (FigCraft's `widgets/colorpicker.rs`).

/// What a picker edits: a paint of the layers, or a selected text range's fill.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
enum Target {
    Paint { fills: bool, index: usize, ids: Vec<Value> },
    Range { id: Value, start: usize, end: usize },
}

impl Target {
    fn ids(&self) -> Vec<NodeId> {
        match self {
            Target::Paint { ids, .. } => ids.iter().filter_map(figcraft_engine::params::id_of).collect(),
            Target::Range { id, .. } => figcraft_engine::params::id_of(id).into_iter().collect(),
        }
    }

    fn slot(&self) -> Slot {
        match self {
            Target::Paint { fills, index, .. } => Slot::Paint { fills: *fills, index: *index },
            Target::Range { start, end, .. } => Slot::Range { start: *start, end: *end },
        }
    }

    /// Its number fields' key prefix.
    fn key(&self) -> String {
        match self {
            Target::Paint { fills, index, .. } => format!("paints.{}.{index}", if *fills { "fill" } else { "stroke" }),
            Target::Range { start, end, .. } => format!("paints.range.{start}.{end}"),
        }
    }

    /// Regions selected in vector edit mode: the paint is theirs (FigCraft's `region_backed`).
    fn region(&self, b: &Bridge) -> bool {
        match (self, self.ids().as_slice()) {
            (Target::Paint { fills: true, .. }, [id]) => figcraft_engine::vectoredit::selected_region_fills(&b.session, *id).is_some(),
            _ => false,
        }
    }
}

/// The paint a picker edits now (FigCraft's `current_paint`); `None` once its layers aren't the
/// selection any more (it closes, as FigCraft's does).
fn current_paint(b: &Bridge, t: &Target) -> Option<Paint> {
    let doc = b.session.doc().ok()?;
    let ids = t.ids();
    let sel = b.session.selection();
    match t {
        Target::Paint { fills, index, .. } => {
            if ids.len() != sel.len() || !ids.iter().all(|i| sel.contains(i)) {
                return None;
            }
            let n = doc.node(*ids.first()?)?;
            if *fills
                && ids.len() == 1
                && let Some(Some(list)) = figcraft_engine::vectoredit::selected_region_fills(&b.session, n.id)
            {
                return list.get(*index).cloned();
            }
            slot_paint(doc, n, t.slot())
        }
        Target::Range { start, .. } => {
            let id = *ids.first()?;
            if !sel.contains(&id) {
                return None;
            }
            range_fills(doc, id, *start)?.into_iter().next()
        }
    }
}

/// A colour of the page or the recent colours, as a swatch.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Swatch {
    /// What a click on it sends back (`ColorEdit.color`).
    pub key: String,
    pub css: String,
    pub hex: String,
}

/// The contrast row (FigCraft's `contrast_row`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContrastView {
    /// "Contrast 4.5:1", or that there is no solid colour behind.
    pub shown: String,
    /// Its accessible name and why it passes or fails.
    pub name: String,
    pub why: String,
    /// Passes the level chosen (`None`: no ratio).
    pub pass: Option<bool>,
    /// The level chosen is AAA (else AA).
    pub aaa: bool,
}

/// An image paint's colour profile and adjustment presets.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInfo {
    /// "Color profile: …".
    pub profile: String,
    /// The preset in effect ("Vivid", a saved one's name, "No preset", "Custom").
    pub preset: String,
    /// The built-in presets: [id, label].
    pub presets: Vec<[String; 2]>,
    /// The file's saved presets.
    pub saved: Vec<String>,
    /// No adjustments (Reset is greyed).
    pub identity: bool,
    /// Image commands reach this paint (a layer's own, not a region's): Upload and presets go
    /// through them.
    pub commands: bool,
}

/// What the colour picker shows for its paint.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Picker {
    pub paint: PaintView,
    /// The number fields' key prefix (`paints.fill.0`): a field adds `.rgb.0`, `.alpha`… (with
    /// `.stop.<n>` before it for a gradient stop), or `.patternScale`.
    pub key: String,
    /// The paint type and blend mode rows show (a paint; not an effect's or a grid's colour).
    pub types: bool,
    /// The blend modes a paint can have, in menu order.
    pub blends: Vec<&'static str>,
    /// Colours used on this page, and the recent ones.
    pub page_colors: Vec<Swatch>,
    pub recent: Vec<Swatch>,
    pub contrast: Option<ContrastView>,
    pub image: Option<ImageInfo>,
    /// Layers a pattern can tile: [id, name]; and the tiled layer's name.
    pub sources: Vec<[String; 2]>,
    pub source_name: Option<String>,
}

fn swatch(c: Color, profile: figcraft_color::ColorProfile) -> Swatch {
    let v = ColorView::of(c, profile);
    Swatch { key: v.key, css: v.css, hex: v.hex }
}

/// Layers a pattern can tile (FigCraft's `pattern_sources`): the file's components and the page's
/// top-level layers, but the painted layers, what they contain and what contains them (at most 64).
fn pattern_sources(b: &Bridge, t: &Target) -> Vec<(NodeId, String)> {
    pattern_sources_of(b, &t.ids())
}

/// [`pattern_sources`] for the layers `painted` (Selection colours' rows too).
pub(crate) fn pattern_sources_of(b: &Bridge, painted: &[NodeId]) -> Vec<(NodeId, String)> {
    let Ok(doc) = b.session.doc() else { return Vec::new() };
    let top = b.session.page().ok().and_then(|p| doc.node(p)).map(|p| p.children.clone()).unwrap_or_default();
    let comps = doc.nodes().filter(|n| matches!(n.kind, NodeKind::Component { .. })).map(|n| n.id);
    let mut out: Vec<(NodeId, String)> = Vec::new();
    for id in comps.chain(top) {
        let related = painted.iter().any(|p| doc.is_ancestor(*p, id) || doc.is_ancestor(id, *p));
        if !related
            && !out.iter().any(|(o, _)| *o == id)
            && let Some(n) = doc.node(id)
        {
            out.push((id, n.name.clone()));
        }
        if out.len() >= 64 {
            break;
        }
    }
    out
}

/// The layer whose own fill the picker edits (FigCraft's `contrast_layer`).
fn contrast_layer(b: &Bridge, t: &Target) -> Option<(NodeId, Option<usize>)> {
    match (t, t.ids().as_slice()) {
        (Target::Paint { fills: true, .. }, [id]) if !t.region(b) => Some((*id, None)),
        (Target::Range { start, .. }, [id]) => Some((*id, Some(*start))),
        _ => None,
    }
}

/// A ratio as the contrast row shows it: one decimal, rounded down, no ".0".
fn ratio_text(ratio: f32) -> String {
    figcraft_engine::contrast::floor_to(ratio, 1).to_string()
}

fn contrast(b: &Bridge, doc: &Document, id: NodeId, at: Option<usize>) -> ContrastView {
    let aaa = b.session.prefs.contrast_aaa;
    let level = if aaa { "AAA" } else { "AA" };
    match figcraft_engine::contrast::of_layer(doc, id, at) {
        Some(c) => {
            let ratio = ratio_text(c.ratio);
            let pass = c.passes(aaa);
            let verdict = if pass { "passes" } else { "fails" };
            ContrastView {
                shown: format!("Contrast {ratio}:1"),
                name: format!("Contrast {ratio}:1, {verdict} {level}"),
                why: format!("{level} needs {}:1 against {}", ratio_text(c.needed(aaa)), c.backdrop.to_css_hex()),
                pass: Some(pass),
                aaa,
            }
        }
        None => ContrastView {
            shown: "Contrast: no solid color behind".into(),
            name: "Contrast: no solid color behind".into(),
            why: "The contrast can't be told when a gradient, image or blend mode is in this fill or behind the layer".into(),
            pass: None,
            aaa,
        },
    }
}

fn image_info(b: &Bridge, doc: &Document, t: &Target, img: &figcraft_color::ImagePaint) -> ImageInfo {
    let profile = match figcraft_render::images::profile_name(&img.image, doc.images.get(&img.image)).as_deref() {
        None => "Unknown — treated as sRGB".to_string(),
        Some("") => "Embedded profile".to_string(),
        Some(name) => name.to_string(),
    };
    let saved: Vec<(String, ImageFilters)> = doc.image_presets.iter().map(|p| (p.name.clone(), p.filters)).collect();
    let built_in: Vec<_> = ImageFilters::PRESETS.iter().filter(|(id, ..)| *id != "reset").collect();
    let f = img.filters;
    let preset = built_in
        .iter()
        .map(|(_, label, x)| (label.to_string(), *x))
        .chain(saved.iter().cloned())
        .find(|(_, x)| *x == f)
        .map(|(name, _)| name)
        .unwrap_or_else(|| if f.is_identity() { "No preset".into() } else { "Custom".into() });
    ImageInfo {
        profile: format!("Color profile: {profile}"),
        preset,
        presets: built_in.iter().map(|(id, label, _)| [id.to_string(), label.to_string()]).collect(),
        saved: saved.into_iter().map(|(n, _)| n).collect(),
        identity: f.is_identity(),
        commands: matches!(t, Target::Paint { .. }) && !t.region(b),
    }
}

/// The picker's lookup: what it shows for `t`, or `None` when it closes.
fn picker(b: &Bridge, t: &Target) -> Option<Picker> {
    let paint = current_paint(b, t)?;
    let ds = b.session.ds().ok()?;
    let doc = &ds.doc;
    let mut p = color_picker(b, &paint, t.key());
    p.types = true;
    p.contrast = match (&paint.kind, contrast_layer(b, t)) {
        (PaintKind::Solid { .. }, Some((id, at))) => Some(contrast(b, doc, id, at)),
        _ => None,
    };
    p.image = match &paint.kind {
        PaintKind::Image(img) => Some(image_info(b, doc, t, img)),
        _ => None,
    };
    p.source_name = match &paint.kind {
        PaintKind::Pattern(pt) => Some(doc.node(NodeId(pt.source)).map_or_else(|| "Missing layer".to_string(), |n| n.name.clone())),
        _ => None,
    };
    p.sources = pattern_sources(b, t).into_iter().map(|(id, name)| [id.0.to_string(), name]).collect();
    Some(p)
}

/// A picker for `paint` with the page's and the recent colours, its number fields under `key`
/// (`<module>.<…>`): what another section's colour (an effect's, a grid's) shows, with `types`
/// off. Its edits come back to that section as [`color::PaintEdit::Color`].
pub(crate) fn color_picker(b: &Bridge, paint: &Paint, key: String) -> Picker {
    let profile = b.session.doc().map(|d| d.color_profile).unwrap_or_default();
    let page_colors = b
        .session
        .ds()
        .map(|ds| figcraft_engine::cmd::styles::document_colors(&ds.doc, ds.page).into_iter().take(21).map(|(c, _)| swatch(c, profile)).collect())
        .unwrap_or_default();
    Picker {
        paint: PaintView::of(paint, profile),
        key,
        types: false,
        blends: figcraft_color::BlendMode::ALL.into_iter().filter(|m| *m != figcraft_color::BlendMode::PassThrough).map(|m| m.label()).collect(),
        page_colors,
        recent: b.session.recent_colors.iter().take(14).map(|c| swatch(*c, profile)).collect(),
        contrast: None,
        image: None,
        sources: Vec::new(),
        source_name: None,
    }
}

/// Keep `c` first among the recent colours (FigCraft's `remember_recent`; by 8-bit value).
fn remember_recent(b: &mut Bridge, c: Color) {
    let r = &mut b.session.recent_colors;
    r.retain(|x| x.to_rgba8() != c.to_rgba8());
    r.insert(0, c);
    r.truncate(16);
}

/// Write `paint` to `t` (FigCraft's `write`, then `finish` once the edit is done).
fn write(b: &mut Bridge, t: &Target, paint: &Paint, live: bool) -> Result<(), String> {
    let ids = json!(t.ids().iter().map(|i| i.0).collect::<Vec<_>>());
    let (cmd, params) = slot_command(t.slot(), &ids, paint);
    write_color(b, &cmd, &params, paint.solid_color(), live)
}

/// Run a colour edit's command `cmd` (FigCraft's colour picker `write` and `finish`; other
/// sections' colours use it too): `live` while a drag goes on, held open as one undo step; any
/// other edit is a choice (its `color` is kept among the recent colours) and ends a drag it
/// finishes, so the whole drag undoes in one step.
pub(crate) fn write_color(b: &mut Bridge, cmd: &str, params: &Value, color: Option<Color>, live: bool) -> Result<(), String> {
    if live {
        let _ = b.session.begin_interaction("Color");
        let out = b.session.execute(cmd, params).map(|_| ()).map_err(|e| studcraft_core::brand::text(&e.to_string()));
        b.keep_ui_requests();
        return out;
    }
    let out = b.run(cmd, params).map(|_| ());
    if let Some(c) = color.filter(|_| out.is_ok()) {
        remember_recent(b, c);
    }
    // Only the picker's own drag: an "Edit text" one held open while text is edited stays open.
    finish(b);
    out
}

/// The end of a colour drag (FigCraft's `finish`): what it held open becomes one undo step.
pub(crate) fn finish(b: &mut Bridge) {
    if b.session.ds().ok().and_then(|d| d.interaction.as_ref()).is_some_and(|i| i.label == "Color") {
        let _ = b.session.commit_interaction();
    }
}

/// A picker edit: `{target, edit, phase}`, `phase` "live" while a drag goes on, else "done".
/// Returns the edited colour's key (`ColorView.key`) after it.
fn edit(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let t: Target = serde_json::from_value(p["target"].clone()).map_err(|e| e.to_string())?;
    let e: PaintEdit = serde_json::from_value(p["edit"].clone()).map_err(|e| e.to_string())?;
    let live = p["phase"].as_str() == Some("live");
    let Some(paint) = current_paint(b, &t) else { return Ok(Value::Null) };
    let pattern = match &e {
        PaintEdit::Kind { kind } if kind == "pattern" => pattern_sources(b, &t).first().map(|(id, _)| id.0),
        _ => None,
    };
    let np = color::apply(&paint, &e, pattern)?;
    write(b, &t, &np, live)?;
    let stop = match &e {
        PaintEdit::Color { stop, .. } => *stop,
        _ => None,
    };
    Ok(json!({ "key": color::edited_color(&np, stop).map(color::key_of) }))
}

/// An image adjustment preset applied (FigCraft's `image_presets`): layers' paints through
/// `image.adjust`, a region's or a text range's written like any edit.
fn image_preset(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let t: Target = serde_json::from_value(p["target"].clone()).map_err(|e| e.to_string())?;
    let name = p["name"].as_str().ok_or("no preset name")?;
    if let Target::Paint { fills, index, ids } = &t
        && !t.region(b)
    {
        return b.run("image.adjust", &json!({ "ids": ids, "target": if *fills { "fill" } else { "stroke" }, "index": index, "preset": name }));
    }
    let preset = b.session.doc().ok().and_then(|d| figcraft_engine::cmd::image::find_preset(d, name));
    if let (Some(f), Some(mut paint)) = (preset, current_paint(b, &t))
        && let PaintKind::Image(img) = &mut paint.kind
    {
        img.filters = f;
        write(b, &t, &paint, false)?;
    }
    Ok(Value::Null)
}

/// A paint style in the Styles picker.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleRow {
    pub id: String,
    pub name: String,
    /// Its first paint's swatch.
    pub paint: Option<PaintView>,
}

/// The file's colour styles (the Styles picker's own list; FigCraft's `style_picker` for a Fill or
/// Stroke slot, this file's styles only).
fn styles(b: &Bridge) -> Value {
    let Ok(doc) = b.session.doc() else { return json!([]) };
    let rows: Vec<StyleRow> = doc
        .styles
        .iter()
        .filter_map(|s| match &s.kind {
            StyleKind::Paint { paints } => {
                Some(StyleRow { id: s.id.clone(), name: s.name.clone(), paint: paints.last().map(|p| PaintView::of(p, doc.color_profile)) })
            }
            _ => None,
        })
        .collect();
    serde_json::to_value(rows).unwrap_or_default()
}

/// The image `hash` as a PNG data URL at most 480 pixels across, for the picker's preview.
fn image_preview(b: &Bridge, hash: &str) -> Value {
    let Ok(doc) = b.session.doc() else { return Value::Null };
    let Some(pix) = figcraft_render::images::shown(hash, doc.images.get(hash), &ImageFilters::default(), doc.color_profile, 480.0) else {
        return Value::Null;
    };
    match figcraft_render::encode_png(&pix) {
        Ok(png) => {
            use base64::Engine as _;
            json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
        }
        Err(_) => Value::Null,
    }
}

/// A row's or a text range's typed hex (FigCraft's `paint_row` and `range_fill` hex fields).
fn hex(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let text = p["text"].as_str().unwrap_or_default();
    let Some(c) = Color::from_hex_or_name(text) else { return Ok(Value::Null) };
    match p["id"].clone() {
        Value::Null => {
            let cmd = if p["fills"].as_bool().unwrap_or(true) { "fill.set" } else { "stroke.set" };
            b.run(cmd, &json!({ "ids": p["ids"], "index": p["index"], "color": c.to_css_hex() }))
        }
        id => b.run("text.style", &json!({ "id": id, "start": p["start"], "end": p["end"], "textFills": [c.to_css_hex()] })),
    }
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "picker" => {
            let t: Target = serde_json::from_value(params["target"].clone()).map_err(|e| e.to_string())?;
            Ok(picker(b, &t).and_then(|p| serde_json::to_value(p).ok()).unwrap_or(Value::Null))
        }
        "edit" => edit(b, params),
        // The picker closed: a colour drag it held open lands.
        "close" => {
            finish(b);
            Ok(Value::Null)
        }
        "hex" => hex(b, params),
        "imagePreset" => image_preset(b, params),
        "imagePreview" => Ok(image_preview(b, params["hash"].as_str().unwrap_or_default())),
        "styles" => Ok(styles(b)),
        // The Styles picker's +: a colour style from the first layer's fills (or strokes), named
        // "Color <n>" (FigCraft's `style_picker` `Act::Create`, `next_name`).
        "createStyle" => {
            let fills = params["fills"].as_bool().unwrap_or(true);
            let name = b.session.doc().map(|d| (1..).map(|n| format!("Color {n}")).find(|n| d.styles.iter().all(|s| &s.name != n))).ok().flatten();
            let from = params["ids"].get(0).cloned().unwrap_or(Value::Null);
            b.run("style.create", &json!({ "type": if fills { "paint" } else { "stroke" }, "name": name, "from": from }))
        }
        // The contrast row's AA / AAA choice (FigCraft keeps it in the preferences).
        "contrastLevel" => {
            b.session.prefs.contrast_aaa = params["aaa"].as_bool().unwrap_or(false);
            Ok(Value::Null)
        }
        _ => Err(format!("paints: unknown action {name}")),
    }
}
