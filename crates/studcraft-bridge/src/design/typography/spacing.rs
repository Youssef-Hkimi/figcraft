//! Line height and letter spacing: typed with their units ("Auto", "24", "150%", "1.5px"), and
//! dragged from the field's icon in the unit they have.
// FigCraft: panels/typography/spacing.rs

use figcraft_doc::{Document, LetterSpacing, LineHeight, NodeId, trim_num};
use serde_json::{Value, json};

use super::{Range, ids_in, range, shown_doc, target_styles, uniform};
use crate::Bridge;
use crate::design::field_math::eval;

/// The number a line height field drags from: its pixels or percent (none for Auto).
pub(super) fn line_height_number(l: LineHeight) -> Option<f64> {
    match l {
        LineHeight::Auto => None,
        LineHeight::Pixels(v) | LineHeight::Percent(v) => Some(v),
    }
}

/// The number a letter spacing field drags from: its pixels or percent.
pub(super) fn letter_spacing_number(l: LetterSpacing) -> f64 {
    match l {
        LetterSpacing::Pixels(v) | LetterSpacing::Percent(v) => v,
    }
}

/// A decoration length in pixels (a number field shows only those; percent and Auto show as text).
pub(super) fn pixels(l: LineHeight) -> Option<f64> {
    match l {
        LineHeight::Pixels(v) => Some(v),
        _ => None,
    }
}

/// "Auto", "24", "150%" → the `lineHeight` value. A bare number keeps the current unit when it is
/// a percentage, else means pixels. Empty text means Auto, except on a Mixed field (`cur` is
/// `None`), where nothing typed is an untouched field and commits nothing.
// FigCraft: panels/typography/spacing.rs `parse_line_height`
pub(super) fn parse_line_height(s: &str, cur: Option<LineHeight>) -> Option<Value> {
    let s = s.trim();
    if s.is_empty() && cur.is_none() {
        return None;
    }
    if s.is_empty() || s.eq_ignore_ascii_case("auto") {
        return Some(json!("auto"));
    }
    let pct = |v: f64| json!(format!("{}%", trim_num(v.max(0.0))));
    let px = |v: f64| json!(v.max(0.0));
    if let Some(p) = s.strip_suffix('%') {
        let cur_pct = match cur {
            Some(LineHeight::Percent(p)) => Some(p),
            _ => None,
        };
        return eval(p.trim(), cur_pct).filter(|v| v.is_finite()).map(pct);
    }
    if let Some(p) = s.strip_suffix("px") {
        let cur_px = match cur {
            Some(LineHeight::Pixels(p)) => Some(p),
            _ => None,
        };
        return eval(p.trim(), cur_px).filter(|v| v.is_finite()).map(px);
    }
    match cur {
        Some(LineHeight::Percent(p)) => eval(s, Some(p)).filter(|v| v.is_finite()).map(pct),
        Some(LineHeight::Pixels(p)) => eval(s, Some(p)).filter(|v| v.is_finite()).map(px),
        _ => eval(s, None).filter(|v| v.is_finite()).map(px),
    }
}

/// "2%", "1.5px", "-0.5" → the `letterSpacing` value. A bare number keeps the current unit
/// (percent by default).
// FigCraft: panels/typography/spacing.rs `parse_letter_spacing`
pub(super) fn parse_letter_spacing(s: &str, cur: Option<LetterSpacing>) -> Option<Value> {
    let s = s.trim();
    let pct = |v: f64| json!(format!("{}%", trim_num(v)));
    if let Some(p) = s.strip_suffix('%') {
        let cur_pct = match cur {
            Some(LetterSpacing::Percent(p)) => Some(p),
            _ => None,
        };
        return eval(p.trim(), cur_pct).filter(|v| v.is_finite()).map(pct);
    }
    if let Some(p) = s.strip_suffix("px") {
        let cur_px = match cur {
            Some(LetterSpacing::Pixels(p)) => Some(p),
            _ => None,
        };
        return eval(p.trim(), cur_px).filter(|v| v.is_finite()).map(|v| json!(v));
    }
    match cur {
        Some(LetterSpacing::Pixels(p)) => eval(s, Some(p)).filter(|v| v.is_finite()).map(|v| json!(v)),
        Some(LetterSpacing::Percent(p)) => eval(s, Some(p)).filter(|v| v.is_finite()).map(pct),
        None => eval(s, None).filter(|v| v.is_finite()).map(pct),
    }
}

/// The value `text` typed into `field` ("lineHeight" or "letterSpacing") gives the styles shown.
fn parse(field: &str, text: &str, doc: &Document, ids: &[NodeId], range: Range) -> Option<Value> {
    let styles = target_styles(doc, ids, range);
    match field {
        "lineHeight" => parse_line_height(text, uniform(&styles, |s| s.line_height)),
        "letterSpacing" => parse_letter_spacing(text, uniform(&styles, |s| s.letter_spacing)),
        _ => None,
    }
}

/// The props a drag of `field`'s icon to `v` sets: the number in the unit the layers have.
// FigCraft: panels/typography/spacing.rs `SpacingEdit::text` then `parse_*`
pub(super) fn scrubbed(doc: &Document, ids: &[NodeId], range: Range, field: &str, v: f64) -> Option<Value> {
    let value = parse(field, &trim_num(v), doc, ids, range)?;
    let mut props = serde_json::Map::new();
    props.insert(field.to_string(), value);
    Some(Value::Object(props))
}

/// Typed text committed in the line height or letter spacing field: `{ids, field, text}`.
// FigCraft: panels/typography/fields.rs `font_rows`, spacing.rs `commit_spacing` (typed)
pub(super) fn act(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let field = params.get("field").and_then(Value::as_str).unwrap_or_default();
    let text = params.get("text").and_then(Value::as_str).unwrap_or_default();
    let ids = params.get("ids").cloned().unwrap_or(Value::Null);
    let Some(doc) = shown_doc(b) else { return Ok(Value::Null) };
    let Some(props) = parse(field, text, &doc, &ids_in(&ids), range(b)).map(|v| {
        let mut m = serde_json::Map::new();
        m.insert(field.to_string(), v);
        Value::Object(m)
    }) else {
        return Ok(Value::Null);
    };
    super::commit(b, &ids, props)
}
