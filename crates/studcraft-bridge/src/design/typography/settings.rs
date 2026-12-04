//! The Type settings popover's values that the document decides (the fonts' part comes from the
//! `face` lookup), and its edits that need working out first.
// FigCraft: panels/typography/fields.rs `type_settings`, `decoration_details`, `position_row`

use figcraft_doc::{
    DecorationLength, DecorationStyle, Document, LeadingTrim, ListStyle, NodeId, TextAlignH, TextAutoResize, TextCase, TextData, TextDecoration,
    TextDirection, TextPosition, TextStyle, WordBreak, WrapStyle,
};
use serde::Serialize;
use serde_json::{Value, json};

use super::{Range, ids_in, shown_doc, uniform};
use crate::Bridge;
use crate::design::common;

/// OpenType features offered in Type settings ▸ Details: (tag, label, on by default in fonts).
// FigCraft: panels/typography.rs `FEATURES`
const FEATURES: [(&str, &str, bool); 12] = [
    ("liga", "Standard ligatures", true),
    ("calt", "Contextual alternates", true),
    ("tnum", "Tabular numbers", false),
    ("frac", "Fractions", false),
    ("case", "Case-sensitive forms", false),
    ("zero", "Slashed zero", false),
    ("ss01", "Stylistic set 1", false),
    ("ss02", "Stylistic set 2", false),
    ("ss03", "Stylistic set 3", false),
    ("ss04", "Stylistic set 4", false),
    ("ss05", "Stylistic set 5", false),
    ("smcp", "Small capitals", false),
];

/// The popover's values (`None`: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub decoration: Option<TextDecoration>,
    /// How the decoration looks, while every char has the same underline or strikethrough.
    pub look: Option<Look>,
    pub case: Option<TextCase>,
    pub list: Option<ListStyle>,
    pub list_spacing: Option<f64>,
    pub indent: Option<f64>,
    /// Paragraph indent applies to start-aligned text only (the field is greyed otherwise).
    pub indent_off: bool,
    /// The checkboxes: on when every layer has it.
    pub hanging_punctuation: bool,
    pub hanging_list: bool,
    pub keep_words: bool,
    pub trim: Option<LeadingTrim>,
    pub wrap: Option<WrapStyle>,
    /// Text direction shows once a right-to-left script is in the text or a direction is forced.
    pub direction_shown: bool,
    pub direction: Option<TextDirection>,
    pub truncating: Option<bool>,
    /// Max lines (while truncating): 0 is no limit ("Auto").
    pub max_lines: Option<u32>,
    pub position: Option<TextPosition>,
    pub features: Vec<Feature>,
}

/// How the decoration looks.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub style: Option<DecorationStyle>,
    pub thickness: Length,
    /// Underlines only.
    pub offset: Option<Length>,
    /// Underlines only: Skip ink is checked.
    pub skip_ink: Option<bool>,
    /// "#RRGGBB", or "" for the text's own colour (Auto); `None`: Mixed.
    pub color: Option<String>,
}

/// A decoration length: pixels in a number field, else what the field shows empty.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Length {
    pub px: Option<f64>,
    /// A percentage of the font size (shown as "N%").
    pub percent: Option<f64>,
    /// The font's own value ("Auto"; no Auto button then).
    pub auto: bool,
    /// The layers differ.
    pub mixed: bool,
}

/// One OpenType feature toggle (`on` None: mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Feature {
    pub tag: &'static str,
    pub label: &'static str,
    pub on: Option<bool>,
}

// FigCraft: panels/typography/fields.rs `type_settings` (Basics, and Details ▸ Position and features)
pub(super) fn settings(doc: &Document, ids: &[NodeId], styles: &[TextStyle], range: Range) -> Settings {
    let text = |f: &dyn Fn(&TextData) -> bool| ids.iter().all(|i| doc.node(*i).and_then(|n| n.kind.text()).is_some_and(f));
    let decoration = uniform(styles, |s| s.decoration);
    let truncating = common(doc, ids, |n| n.kind.text().map(TextData::truncates)).flatten();
    Settings {
        decoration,
        look: match decoration {
            Some(d @ (TextDecoration::Underline | TextDecoration::Strikethrough)) => Some(look(styles, d == TextDecoration::Underline)),
            _ => None,
        },
        case: uniform(styles, |s| s.case),
        // While typing: the selected paragraphs' list.
        list: common(doc, ids, |n| {
            n.kind.text().and_then(|t| {
                let (a, z) = range.filter(|r| r.0 == n.id).map_or((0, t.char_count()), |(_, a, z)| (a, z));
                t.common_para_list(a, z).map(|p| p.list)
            })
        })
        .flatten(),
        list_spacing: common(doc, ids, |n| n.kind.text().map(|t| t.list_spacing.to_bits())).flatten().map(f64::from_bits),
        indent: common(doc, ids, |n| n.kind.text().map(|t| t.paragraph_indent.to_bits())).flatten().map(f64::from_bits),
        indent_off: common(doc, ids, |n| n.kind.text().map(|t| t.align_h != TextAlignH::Center && t.align_h != TextAlignH::Justified)).flatten()
            == Some(false),
        hanging_punctuation: text(&|t| t.hanging_punctuation),
        hanging_list: text(&|t| t.hanging_list),
        keep_words: text(&|t| t.word_break == WordBreak::KeepAll),
        trim: common(doc, ids, |n| n.kind.text().map(|t| t.leading_trim)).flatten(),
        wrap: common(doc, ids, |n| n.kind.text().and_then(|t| t.common_wrap_style(0, t.char_count()))).flatten(),
        direction_shown: ids.iter().any(|i| doc.node(*i).and_then(|n| n.kind.text()).is_some_and(has_direction)),
        direction: common(doc, ids, |n| n.kind.text().and_then(direction)).flatten(),
        truncating,
        max_lines: if truncating == Some(true) { common(doc, ids, |n| n.kind.text().map(|t| t.max_lines)).flatten() } else { None },
        // The selected characters' while typing, else the whole layers'.
        position: common(doc, ids, |n| {
            let t = n.kind.text()?;
            let sel = range.filter(|r| r.0 == n.id && r.1 < r.2);
            let mut at = t.spans().into_iter().filter(|(s, e, _)| sel.is_none_or(|(_, a, z)| *s < z && *e > a)).map(|(_, _, st)| t.position_of(st));
            let first = at.next()?;
            at.all(|p| p == first).then_some(first)
        })
        .flatten(),
        features: FEATURES
            .iter()
            .map(|&(tag, label, default_on)| {
                let state = common(doc, ids, |n| n.kind.text().map(|t| t.features.get(tag).copied())).flatten();
                Feature { tag, label, on: state.map(|s| s.unwrap_or(default_on)) }
            })
            .collect(),
    }
}

/// How the decoration looks: style, thickness, (underlines) offset and skip ink, and colour.
// FigCraft: panels/typography/fields.rs `decoration_details`
fn look(styles: &[TextStyle], underline: bool) -> Look {
    let length = |v: Option<DecorationLength>| match v {
        Some(DecorationLength::Pixels(p)) => Length { px: Some(p), ..Length::default() },
        Some(DecorationLength::Percent(p)) => Length { percent: Some(p), ..Length::default() },
        Some(DecorationLength::Auto) => Length { auto: true, ..Length::default() },
        None => Length { mixed: true, ..Length::default() },
    };
    Look {
        style: uniform(styles, |s| s.look().style),
        thickness: length(uniform(styles, |s| s.look().thickness)),
        offset: underline.then(|| length(uniform(styles, |s| s.look().offset))),
        skip_ink: underline.then(|| uniform(styles, |s| s.look().skip_ink) == Some(true)),
        color: uniform(styles, |s| s.look().color.map(|c| format!("#{}", c.to_hex()))).map(Option::unwrap_or_default),
    }
}

/// Whether the text has a right-to-left letter or a paragraph with a forced direction.
// FigCraft: panels/typography/fields.rs `type_settings` (`has_direction`)
fn has_direction(t: &TextData) -> bool {
    figcraft_text::display::has_rtl(&t.characters) || t.paragraphs.iter().any(|p| p.direction != TextDirection::Auto)
}

/// The paragraphs' direction when they agree.
fn direction(t: &TextData) -> Option<TextDirection> {
    let (p0, p1) = t.para_span(0, t.char_count());
    let first = t.para_list(p0).direction;
    (p0..=p1).all(|p| t.para_list(p).direction == first).then_some(first)
}

/// Decoration colour typed: `{ids, text}` (empty or "auto": the text's own).
// FigCraft: panels/typography/fields.rs `decoration_details` (Colour)
pub(super) fn decoration_color(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let s = params.get("text").and_then(Value::as_str).unwrap_or_default().trim();
    let v = if s.is_empty() || s.eq_ignore_ascii_case("auto") {
        json!("auto")
    } else if let Some(c) = figcraft_color::Color::parse_css(s).or_else(|| figcraft_color::Color::from_hex(s)) {
        json!(format!("#{}", c.to_hex()))
    } else {
        return Err(format!("{s} isn't a colour"));
    };
    super::commit(b, &ids, json!({ "textDecorationColor": v }))
}

/// A feature toggled: `{ids, tag}`. Back to the font's default clears the override.
// FigCraft: panels/typography/fields.rs `type_settings` (Details)
pub(super) fn feature(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let tag = params.get("tag").and_then(Value::as_str).unwrap_or_default();
    let Some(&(tag, _, default_on)) = FEATURES.iter().find(|f| f.0 == tag) else { return Err(format!("no feature {tag}")) };
    let Some(doc) = shown_doc(b) else { return Ok(Value::Null) };
    let state = common(&doc, &ids_in(&ids), |n| n.kind.text().map(|t| t.features.get(tag).copied())).flatten();
    let want = !state.map(|s| s.unwrap_or(default_on)).unwrap_or(false);
    let v = if want == default_on { Value::Null } else { json!(want) };
    b.run("text.setFeatures", &json!({ "ids": ids, "features": { tag: v } }))
}

/// Truncate text ▸ Off or "…": `{ids, on}`. Auto height text truncates with a line limit, so Off
/// there clears the limit; fixed text stops truncating; auto width text has nothing to undo.
// FigCraft: panels/typography/fields.rs `type_settings` (Truncate text)
pub(super) fn truncate(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let on = params.get("on").and_then(Value::as_bool).unwrap_or(false);
    let Some(doc) = shown_doc(b) else { return Ok(Value::Null) };
    let list = ids_in(&ids);
    let resize = common(&doc, &list, |n| n.kind.text().map(|t| t.auto_resize)).flatten();
    let truncating = common(&doc, &list, |n| n.kind.text().map(TextData::truncates)).flatten();
    let props = match (on, resize) {
        (true, _) if truncating != Some(true) => json!({ "textAutoResize": "truncate" }),
        (false, Some(TextAutoResize::Height)) if truncating == Some(true) => json!({ "maxLines": 0 }),
        (false, Some(TextAutoResize::Height)) => return Ok(Value::Null),
        (false, r) if r != Some(TextAutoResize::WidthAndHeight) => json!({ "textAutoResize": "none" }),
        _ => return Ok(Value::Null),
    };
    b.run("node.set", &json!({ "ids": ids, "props": props }))
}
