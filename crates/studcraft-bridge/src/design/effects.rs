//! The design panel's Effects section, ported from FigCraft's `crates/ui-egui/src/panels/right/
//! effects.rs` (`effects`, `effect_settings`, `fx_field`, `fx_color`): the effect list (the top one
//! first) with each row's settings button, type menu, eye and −, the settings each type shows under
//! its row, the effect style chip and the effect styles, and the colour picker of an effect's colour
//! (FigCraft's `PickerTarget::Effect`). Its number fields are `effects.<index>.<field>` keys; a
//! colour's are `effects.<index>.color.<field>` (`secondary.<field>`: a duo noise's second colour).

use figcraft_color::{Color, Paint};
use figcraft_doc::{BlurType, Document, Effect, EffectKind, Glass, MAX_BLUR_RADIUS, Node, NodeId, NoiseMode, StyleKind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::common;
use super::paints::{
    self,
    color::{self as colors, PaintEdit, PaintView},
};
use crate::Bridge;

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Effects {
    /// No effects, or the layers' lists differ: the title shows dim and a click on the header adds
    /// a drop shadow.
    pub empty: bool,
    /// The effects, the top one first (FigCraft lists the last one first); `None`: the layers'
    /// lists differ (FigCraft then shows no rows).
    pub rows: Option<Vec<EffectRow>>,
    /// The effect style every layer links to: its chip shows under the header.
    pub style: Option<StyleChip>,
    /// An effect was copied: the header's and the rows' menus offer "Paste effect".
    pub can_paste: bool,
    /// The type menu, in FigCraft's order: `[type, label]`.
    pub types: Vec<[&'static str; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleChip {
    pub id: String,
    pub name: String,
}

/// One effect's row and its settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectRow {
    /// Its index in the engine's list (bottom first).
    pub index: usize,
    /// Its type (`dropShadow`…) and label ("Drop shadow").
    pub kind: &'static str,
    pub label: &'static str,
    pub visible: bool,
    /// The rows its settings show when open, in FigCraft's order.
    pub settings: Vec<Setting>,
}

/// One row of an effect's settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum Setting {
    /// One or two number fields (`wide`: one across both columns).
    Fields { fields: Vec<Field>, wide: bool },
    /// The effect's colour (`secondary`: a duo noise's second): swatch, hex and opacity, or the
    /// colour variable it is bound to.
    Color { secondary: bool, paint: Box<PaintView>, bound: Option<Bound> },
    /// A dropdown (`blurType`, `noiseMode`): its value and options are labels.
    Menu { key: &'static str, label: &'static str, value: &'static str, options: Vec<&'static str> },
    /// A checkbox (`showBehind`, `clipToShape`).
    Check { key: &'static str, label: &'static str, on: bool },
}

/// A number field of an effect.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    /// Its key (`effects.<index>.<field>`).
    pub key: String,
    /// The label before the number ("X", "Blur").
    pub lead: &'static str,
    pub value: f64,
    pub suffix: &'static str,
    /// The value is a percentage.
    pub percent: bool,
    pub step: f64,
    /// The number variable it is bound to: its chip shows instead.
    pub bound: Option<Bound>,
}

/// A variable bound to an effect's field (`effects/<index>/<field>`).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bound {
    /// The binding's key, for `variable.bind` (detach).
    pub key: String,
    pub name: String,
}

/// An effect's type name, as `effect.add {type}` and FigCraft's `Effect::TYPES` call it.
fn type_name(e: &Effect) -> &'static str {
    match e.kind {
        EffectKind::DropShadow(_) => "dropShadow",
        EffectKind::InnerShadow(_) => "innerShadow",
        EffectKind::LayerBlur(_) => "layerBlur",
        EffectKind::BackgroundBlur(_) => "backgroundBlur",
        EffectKind::Noise(_) => "noise",
        EffectKind::Texture(_) => "texture",
        EffectKind::Glass(_) => "glass",
    }
}

/// The section. FigCraft: `effects` (its header, style chip and rows).
pub(crate) fn section(b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Effects> {
    let list = common(doc, sel, |n| n.effects.clone());
    let empty = list.as_ref().is_none_or(Vec::is_empty);
    let rows = list.map(|l| l.iter().enumerate().rev().map(|(i, e)| row(doc, sel, i, e)).collect());
    // FigCraft: `style_picker::chip` (an effect style every layer links to).
    let style = match common(doc, sel, |n| n.styles.effect.clone()) {
        Some(Some(id)) => Some(StyleChip { name: doc.style(&id).map_or_else(|| "Missing style".to_string(), |s| s.name.clone()), id }),
        _ => None,
    };
    Some(Effects {
        empty,
        rows,
        style,
        can_paste: b.session.clipboard.effect.is_some(),
        types: Effect::TYPES.iter().map(|(l, t)| [*t, *l]).collect(),
    })
}

fn row(doc: &Document, ids: &[NodeId], i: usize, e: &Effect) -> EffectRow {
    let fx = Fx { doc, ids, i, e };
    EffectRow { index: i, kind: type_name(e), label: e.label(), visible: e.visible, settings: fx.settings() }
}

/// The variable `field` of `ids` is bound to, when they all agree. FigCraft: `variable_ui::bound_name`.
fn bound(doc: &Document, ids: &[NodeId], field: String) -> Option<Bound> {
    let mut it = ids.iter().map(|i| doc.node(*i).and_then(|n| n.bound.get(&field)).cloned());
    let first = it.next().flatten()?;
    if !it.all(|v| v.as_ref() == Some(&first)) {
        return None;
    }
    let name = doc.variables.get_by_id(&first)?.name.clone();
    Some(Bound { key: field, name })
}

/// One effect of the selection, for its settings rows.
struct Fx<'a> {
    doc: &'a Document,
    ids: &'a [NodeId],
    i: usize,
    e: &'a Effect,
}

impl Fx<'_> {
    /// A number field. `bindable`: FigCraft's `fx_field` (a variable can bind it); else a plain
    /// `widgets::number_field`.
    fn field(&self, prop: &str, lead: &'static str, suffix: &'static str, step: f64, bindable: bool) -> Field {
        Field {
            key: format!("effects.{}.{prop}", self.i),
            lead,
            value: value_of(self.e, prop).unwrap_or_default(),
            suffix,
            percent: suffix == "%",
            step,
            bound: if bindable { bound(self.doc, self.ids, format!("effects/{}/{prop}", self.i)) } else { None },
        }
    }

    fn fields(&self, specs: &[(&str, &'static str, &'static str)]) -> Setting {
        Setting::Fields { fields: specs.iter().map(|(p, lead, suffix)| self.field(p, lead, suffix, 1.0, true)).collect(), wide: false }
    }

    /// FigCraft: `fx_color` (inside `variable_ui::bindable` for a shadow's colour).
    fn color(&self, secondary: bool, bindable: bool) -> Option<Setting> {
        let c = self.e.color(secondary)?;
        let bound = if bindable { bound(self.doc, self.ids, format!("effects/{}/color", self.i)) } else { None };
        Some(Setting::Color { secondary, paint: Box::new(PaintView::of(&Paint::solid(c), self.doc.color_profile)), bound })
    }

    /// FigCraft: `effect_settings`.
    fn settings(&self) -> Vec<Setting> {
        match &self.e.kind {
            EffectKind::DropShadow(s) | EffectKind::InnerShadow(s) => {
                let mut rows = vec![
                    self.fields(&[("offsetX", "X", ""), ("offsetY", "Y", "")]),
                    self.fields(&[("radius", "Blur", ""), ("spread", "Spread", "")]),
                ];
                rows.extend(self.color(false, true));
                if matches!(self.e.kind, EffectKind::DropShadow(_)) {
                    rows.push(Setting::Check { key: "showBehind", label: "Show behind transparent areas", on: s.show_behind });
                }
                rows
            }
            EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b) => {
                let menu = Setting::Menu {
                    key: "blurType",
                    label: "Blur type",
                    value: b.blur_type.label(),
                    options: BlurType::ALL.iter().map(|t| t.label()).collect(),
                };
                // A progressive blur's ramp ends are dragged on the canvas.
                let radii = if b.is_progressive() {
                    self.fields(&[("startRadius", "Start", ""), ("radius", "End", "")])
                } else {
                    // A uniform blur's one field spans the row (FigCraft: `ui.available_width()`).
                    Setting::Fields { fields: vec![self.field("radius", "Blur", "", 1.0, true)], wide: true }
                };
                vec![menu, radii]
            }
            EffectKind::Noise(nz) => self.noise(nz.mode),
            EffectKind::Texture(t) => vec![
                Setting::Fields {
                    fields: vec![self.field("size", "Size", "", 0.1, false), self.field("radius", "Radius", "", 1.0, false)],
                    wide: false,
                },
                Setting::Check { key: "clipToShape", label: "Clip to shape", on: t.clip_to_shape },
            ],
            EffectKind::Glass(_) => vec![
                self.fields(&[("lightAngle", "Light", "°"), ("lightIntensity", "Intensity", "%")]),
                self.fields(&[("refraction", "Refraction", "%"), ("depth", "Depth", "")]),
                self.fields(&[("dispersion", "Dispersion", "%"), ("radius", "Frost", "")]),
                self.fields(&[("splay", "Splay", "%")]),
            ],
        }
    }

    /// A noise's mode menu, size and density, then its colours (Mono, Duo) or opacity (Multi).
    fn noise(&self, mode: NoiseMode) -> Vec<Setting> {
        let mut rows = vec![
            Setting::Menu { key: "noiseMode", label: "Noise type", value: mode.label(), options: NoiseMode::ALL.iter().map(|m| m.label()).collect() },
            Setting::Fields {
                fields: vec![self.field("size", "Size", "", 0.1, false), self.field("density", "Density", "%", 1.0, false)],
                wide: false,
            },
        ];
        match mode {
            NoiseMode::Mono => rows.extend(self.color(false, false)),
            NoiseMode::Duo => rows.extend([self.color(false, false), self.color(true, false)].into_iter().flatten()),
            NoiseMode::Multi => rows.push(Setting::Fields { fields: vec![self.field("opacity", "Opacity", "%", 1.0, false)], wide: false }),
        }
        rows
    }
}

/// What effect field `prop` shows (a percentage as a percent). FigCraft: the values
/// `effect_settings` passes its fields.
fn value_of(e: &Effect, prop: &str) -> Option<f64> {
    let pct = |v: f64| (v * 100.0).round();
    Some(match (&e.kind, prop) {
        (EffectKind::DropShadow(s) | EffectKind::InnerShadow(s), _) => match prop {
            "offsetX" => s.offset.0,
            "offsetY" => s.offset.1,
            "radius" => s.radius,
            "spread" => s.spread,
            _ => return None,
        },
        (EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b), "startRadius") => b.start_radius,
        (EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b), "radius") => b.radius,
        (EffectKind::Noise(n), "size") => n.size,
        (EffectKind::Noise(n), "density") => pct(n.density),
        (EffectKind::Noise(n), "opacity") => pct(f64::from(n.opacity)),
        (EffectKind::Texture(t), "size") => t.size,
        (EffectKind::Texture(t), "radius") => t.radius,
        (EffectKind::Glass(g), _) => glass_value(g, prop)?,
        _ => return None,
    })
}

fn glass_value(g: &Glass, prop: &str) -> Option<f64> {
    let pct = |v: f64| (v * 100.0).round();
    Some(match prop {
        "lightAngle" => g.light_angle.round(),
        "lightIntensity" => pct(g.light_intensity),
        "refraction" => pct(g.refraction),
        "depth" => g.depth,
        "dispersion" => pct(g.dispersion),
        "radius" => g.sanitized().frost,
        "splay" => pct(g.splay),
        _ => return None,
    })
}

/// `e` with field `prop` set to `v` (as the field shows it), clamped as FigCraft's
/// `effect_settings` does.
fn with_value(e: &Effect, prop: &str, v: f64) -> Option<Effect> {
    let mut out = e.clone();
    let unit = |v: f64| (v / 100.0).clamp(0.0, 1.0);
    match (&mut out.kind, prop) {
        (EffectKind::DropShadow(s) | EffectKind::InnerShadow(s), _) => match prop {
            "offsetX" => s.offset.0 = v,
            "offsetY" => s.offset.1 = v,
            "radius" => s.radius = v.max(0.0),
            "spread" => s.spread = v,
            _ => return None,
        },
        (EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b), "startRadius") => b.start_radius = v.clamp(0.0, MAX_BLUR_RADIUS),
        (EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b), "radius") => b.radius = v.clamp(0.0, MAX_BLUR_RADIUS),
        (EffectKind::Noise(n), "size") => {
            n.size = v.clamp(0.01, 1000.0);
            n.size_y = None;
        }
        (EffectKind::Noise(n), "density") => n.density = unit(v),
        (EffectKind::Noise(n), "opacity") => n.opacity = unit(v) as f32,
        (EffectKind::Texture(t), "size") => {
            t.size = v.clamp(0.01, 1000.0);
            t.size_y = None;
        }
        (EffectKind::Texture(t), "radius") => t.radius = v.max(0.0),
        (EffectKind::Glass(g), _) => set_glass(g, prop, v)?,
        _ => return None,
    }
    Some(out)
}

fn set_glass(g: &mut Glass, prop: &str, v: f64) -> Option<()> {
    let unit = |v: f64| (v / 100.0).clamp(0.0, 1.0);
    match prop {
        "lightAngle" => g.light_angle = v.clamp(-180.0, 180.0),
        "lightIntensity" => g.light_intensity = unit(v),
        "refraction" => g.refraction = unit(v),
        "depth" => g.depth = v.clamp(1.0, 1000.0),
        "dispersion" => g.dispersion = unit(v),
        "radius" => g.frost = v.clamp(0.0, Glass::MAX_FROST),
        "splay" => g.splay = unit(v),
        _ => return None,
    }
    Some(())
}

/// A colour field's colour and its field (`color.rgb.0` → main colour, `rgb.0`).
fn color_field(prop: &str) -> Option<(bool, &str)> {
    match prop.strip_prefix("color.") {
        Some(f) => Some((false, f)),
        None => prop.strip_prefix("secondary.").map(|f| (true, f)),
    }
}

/// A field key without its `effects.` prefix: the effect's index and its field.
fn parse_key(key: &str) -> Option<(usize, &str)> {
    let (i, prop) = key.split_once('.')?;
    Some((i.parse().ok()?, prop))
}

/// A number field's value on one layer (its key without the `effects.` prefix).
pub(crate) fn shown(_doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let (i, prop) = parse_key(key)?;
    let e = n.effects.get(i)?;
    match color_field(prop) {
        Some((secondary, f)) => colors::field_value(e.color(secondary)?, f),
        None => value_of(e, prop),
    }
}

/// `effect.set` of the effect with field `prop` at `v`: FigCraft's `effect_settings` builds the
/// effect anew from the first layer's (the list is the same on every layer, or no rows show).
pub(crate) fn command(doc: &Document, key: &str, ids: &Value, v: f64) -> Option<(String, Value)> {
    let (i, prop) = parse_key(key)?;
    let first = ids.as_array()?.first().and_then(figcraft_engine::params::id_of)?;
    let e = doc.node(first)?.effects.get(i)?;
    let ne = match color_field(prop) {
        Some((secondary, f)) => {
            let c = colors::with_field(e.color(secondary)?, f, v)?;
            with_color(e, secondary, c)
        }
        None => with_value(e, prop, v)?,
    };
    Some(("effect.set".into(), json!({ "ids": ids, "index": i, "effect": ne })))
}

/// `e` with its colour (`secondary`: a duo noise's second) set to `c`.
fn with_color(e: &Effect, secondary: bool, c: Color) -> Effect {
    let mut out = e.clone();
    if let Some(slot) = out.color_mut(secondary) {
        *slot = c;
    }
    out
}

/// The layers an action names (`ids`).
fn ids_of(p: &Value) -> Vec<NodeId> {
    p["ids"].as_array().map(|a| a.iter().filter_map(figcraft_engine::params::id_of).collect()).unwrap_or_default()
}

/// Effect `i` of the first of `ids`.
fn effect_at(b: &Bridge, ids: &[NodeId], i: usize) -> Option<Effect> {
    b.session.doc().ok()?.node(*ids.first()?)?.effects.get(i).cloned()
}

/// A row's edit that FigCraft's panel makes by building the effect anew (then `effect.set`): the
/// type menu (a new effect of that type), the eye, the blur type and noise mode menus, the
/// checkboxes, and a colour's hex (keeping its alpha; a hex that doesn't read changes nothing).
fn change(b: &mut Bridge, name: &str, p: &Value) -> Result<Value, String> {
    let ids = ids_of(p);
    let i = p["index"].as_u64().ok_or("no effect index")? as usize;
    let e = effect_at(b, &ids, i).ok_or("no effect there")?;
    let text = p["value"].as_str().unwrap_or_default();
    let ne = match name {
        "type" => Effect::of_type(text).ok_or_else(|| format!("no effect type {text}"))?,
        "toggle" => Effect { visible: !e.visible, ..e },
        "menu" => menu(&e, p["key"].as_str().unwrap_or_default(), text).ok_or("no such option")?,
        "check" => check(&e, p["key"].as_str().unwrap_or_default()).ok_or("no such setting")?,
        "hex" => {
            let secondary = p["secondary"].as_bool().unwrap_or(false);
            let (Some(c), Some(nc)) = (e.color(secondary), Color::from_hex_or_name(text)) else { return Ok(Value::Null) };
            with_color(&e, secondary, nc.with_alpha(c.a))
        }
        _ => return Err(format!("effects: unknown action {name}")),
    };
    b.run("effect.set", &json!({ "ids": p["ids"], "index": i, "effect": ne }))
}

/// The blur type or noise mode menu set to the option labelled `label`.
fn menu(e: &Effect, key: &str, label: &str) -> Option<Effect> {
    let mut out = e.clone();
    match (&mut out.kind, key) {
        (EffectKind::LayerBlur(b) | EffectKind::BackgroundBlur(b), "blurType") => {
            b.blur_type = BlurType::ALL.into_iter().find(|t| t.label() == label)?
        }
        (EffectKind::Noise(n), "noiseMode") => n.mode = NoiseMode::ALL.into_iter().find(|m| m.label() == label)?,
        _ => return None,
    }
    Some(out)
}

/// A checkbox flipped: a drop shadow's "Show behind transparent areas", a texture's "Clip to shape".
fn check(e: &Effect, key: &str) -> Option<Effect> {
    let mut out = e.clone();
    match (&mut out.kind, key) {
        (EffectKind::DropShadow(s), "showBehind") => s.show_behind = !s.show_behind,
        (EffectKind::Texture(t), "clipToShape") => t.clip_to_shape = !t.clip_to_shape,
        _ => return None,
    }
    Some(out)
}

// ---- An effect colour's picker (FigCraft's `PickerTarget::Effect`).

/// The colour a picker edits: effect `index` of `ids`, its `secondary` colour or its main one.
#[derive(Clone, Debug, Deserialize)]
struct Target {
    ids: Vec<Value>,
    index: usize,
    #[serde(default)]
    secondary: bool,
}

impl Target {
    fn ids(&self) -> Vec<NodeId> {
        self.ids.iter().filter_map(figcraft_engine::params::id_of).collect()
    }

    /// The colour now; `None` once its layers aren't the selection (the picker closes, as
    /// FigCraft's does: `same_layers`) or the effect has no such colour.
    fn color(&self, b: &Bridge) -> Option<Color> {
        let ids = self.ids();
        let sel = b.session.selection();
        if ids.len() != sel.len() || !ids.iter().all(|i| sel.contains(i)) {
            return None;
        }
        effect_at(b, &ids, self.index)?.color(self.secondary)
    }
}

fn target(p: &Value) -> Result<Target, String> {
    serde_json::from_value(p["target"].clone()).map_err(|e| e.to_string())
}

/// A picker edit `{target, edit, phase}` (only colour edits: an effect's colour is a plain colour).
/// Returns the colour's key after it.
fn edit(b: &mut Bridge, p: &Value) -> Result<Value, String> {
    let t = target(p)?;
    let e: PaintEdit = serde_json::from_value(p["edit"].clone()).map_err(|e| e.to_string())?;
    let live = p["phase"].as_str() == Some("live");
    let (Some(c), Some(fx), PaintEdit::Color { color, .. }) = (t.color(b), effect_at(b, &t.ids(), t.index), &e) else { return Ok(Value::Null) };
    let nc = color.apply(c).ok_or("not a colour")?;
    let params = json!({ "ids": t.ids, "index": t.index, "effect": with_color(&fx, t.secondary, nc) });
    paints::write_color(b, "effect.set", &params, Some(nc), live)?;
    Ok(json!({ "key": colors::key_of(nc) }))
}

/// This file's effect styles, for the Styles button and the chip: `[{id, name}]`.
fn styles(b: &Bridge) -> Value {
    let Ok(doc) = b.session.doc() else { return json!([]) };
    let rows: Vec<Value> =
        doc.styles.iter().filter(|s| matches!(s.kind, StyleKind::Effect { .. })).map(|s| json!({ "id": s.id, "name": s.name })).collect();
    Value::Array(rows)
}

/// The next free "Effect <n>" name. FigCraft: `style_picker::next_name`.
fn next_name(doc: &Document, base: &str) -> String {
    (1..).map(|n| format!("{base} {n}")).find(|n| doc.styles.iter().all(|s| &s.name != n)).unwrap_or_else(|| base.to_string())
}

/// A button, menu or other edit the section ports from FigCraft's panel, or a lookup it needs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "picker" => {
            let t = target(params)?;
            let key = format!("effects.{}.{}", t.index, if t.secondary { "secondary" } else { "color" });
            Ok(t.color(b).and_then(|c| serde_json::to_value(paints::color_picker(b, &Paint::solid(c), key)).ok()).unwrap_or(Value::Null))
        }
        "edit" => edit(b, params),
        // The picker closed: a colour drag it held open lands.
        "close" => {
            paints::finish(b);
            Ok(Value::Null)
        }
        "styles" => Ok(styles(b)),
        // The styles' +: an effect style from the first layer's effects. FigCraft: `style_picker`
        // `Act::Create`.
        "createStyle" => {
            let name = b.session.doc().map(|d| next_name(d, "Effect")).map_err(|e| e.to_string())?;
            let from = params["ids"].get(0).cloned().unwrap_or(Value::Null);
            b.run("style.create", &json!({ "type": "effect", "name": name, "from": from }))
        }
        _ => change(b, name, params),
    }
}
