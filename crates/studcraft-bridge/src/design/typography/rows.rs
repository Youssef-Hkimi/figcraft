//! The section's rows outside the Type settings popover: the text style chip, the font rows, the
//! paragraph rows and text on a path.

use figcraft_doc::{Document, NodeId, TextAlignH, TextAlignV, TextAutoResize, TextStyle};
use serde::Serialize;

use super::{Range, bound_name, spacing, target_styles, uniform};
use crate::design::common;

/// The text style chip: the style's name (a click picks another), local changes and detach.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleChip {
    /// The style's name ("Missing style" when it's gone; "Mixed" when the chars differ).
    pub name: String,
    /// The chars link to different styles, or some to none.
    pub mixed: bool,
    /// The one style the chars link to (its id), for Reset to style.
    pub style: Option<String>,
    /// How many properties the chars set on top of their style.
    pub changes: usize,
}

/// Font family, style and size, line height and letter spacing (`None`: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontRows {
    pub family: Option<String>,
    pub style: Option<String>,
    pub size: Option<f64>,
    /// As FigCraft writes it: "Auto", "24" (pixels) or "150%".
    pub line_height: Option<String>,
    /// The number a drag of the field's icon starts from (none for Auto or Mixed).
    pub line_height_value: Option<f64>,
    /// "1.5" (pixels) or "2%".
    pub letter_spacing: Option<String>,
    pub letter_spacing_value: Option<f64>,
    /// The variables these fields are bound to (their chips stand in for the fields).
    pub bound: Bound,
}

/// The variable each font field is bound to on every layer, by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bound {
    pub font_family: Option<String>,
    pub font_style: Option<String>,
    pub font_size: Option<String>,
    pub line_height: Option<String>,
    pub letter_spacing: Option<String>,
}

/// Paragraph spacing, resizing and alignment (`None`: Mixed).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paragraph {
    pub spacing: Option<f64>,
    pub resize: Option<TextAutoResize>,
    pub align_h: Option<TextAlignH>,
    pub align_v: Option<TextAlignV>,
}

/// Text on a path.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathRow {
    /// Where the text starts along the path, 0..1 (`None`: Mixed).
    pub start: Option<f64>,
    /// Every layer runs on the other side of its path.
    pub flip: bool,
}

/// The text style the chars link to: `Some(Some(id))` one, `Some(None)` none, `None` when they
/// differ.
// FigCraft: widgets/style_picker.rs `link_of` (text)
pub(super) fn text_link(styles: &[TextStyle]) -> Option<Option<String>> {
    let mut links = styles.iter().map(|s| s.style_id.clone());
    let Some(first) = links.next() else { return Some(None) };
    links.all(|l| l == first).then_some(first)
}

// FigCraft: widgets/style_picker.rs `chip` (text)
pub(super) fn style_chip(doc: &Document, ids: &[NodeId], range: Range, link: Option<&Option<String>>) -> Option<StyleChip> {
    match link {
        Some(Some(id)) => {
            // Each layer's chars against the style as that layer's modes show it.
            let mut all = std::collections::BTreeSet::new();
            for i in ids {
                let own = target_styles(doc, std::slice::from_ref(i), range);
                all.extend(figcraft_engine::style_vars::text_style_changes(doc, *i, &own));
            }
            let name = doc.style(id).map_or_else(|| "Missing style".to_string(), |st| st.name.clone());
            Some(StyleChip { name, mixed: false, style: Some(id.clone()), changes: all.len() })
        }
        None => Some(StyleChip { name: "Mixed".into(), mixed: true, style: None, changes: 0 }),
        Some(None) => None,
    }
}

// FigCraft: panels/typography/fields.rs `font_rows`
pub(super) fn font_rows(doc: &Document, ids: &[NodeId], styles: &[TextStyle]) -> FontRows {
    let lh = uniform(styles, |s| s.line_height);
    let ls = uniform(styles, |s| s.letter_spacing);
    FontRows {
        family: uniform(styles, |s| s.font_family.clone()),
        style: uniform(styles, |s| s.font_style.clone()),
        size: uniform(styles, |s| s.font_size),
        line_height: lh.map(|l| l.label()),
        line_height_value: lh.and_then(spacing::line_height_number),
        letter_spacing: ls.map(|l| l.label()),
        letter_spacing_value: ls.map(spacing::letter_spacing_number),
        bound: Bound {
            font_family: bound_name(doc, ids, "fontFamily"),
            font_style: bound_name(doc, ids, "fontStyle"),
            font_size: bound_name(doc, ids, "fontSize"),
            line_height: bound_name(doc, ids, "lineHeight"),
            letter_spacing: bound_name(doc, ids, "letterSpacing"),
        },
    }
}

// FigCraft: panels/typography/fields.rs `paragraph_rows`
pub(super) fn paragraph(doc: &Document, ids: &[NodeId]) -> Paragraph {
    let align = common(doc, ids, |n| n.kind.text().map(|t| (t.align_h, t.align_v))).flatten();
    Paragraph {
        spacing: common(doc, ids, |n| n.kind.text().map(|t| t.paragraph_spacing.to_bits())).flatten().map(f64::from_bits),
        resize: common(doc, ids, |n| n.kind.text().map(|t| t.auto_resize)).flatten(),
        align_h: align.map(|a| a.0),
        align_v: align.map(|a| a.1),
    }
}

/// Where the text starts and which side it runs on, when every text layer is on a path.
// FigCraft: panels/typography.rs `path_row`
pub(super) fn path_row(doc: &Document, ids: &[NodeId]) -> Option<PathRow> {
    let paths: Vec<(f64, bool)> = ids
        .iter()
        .map(|i| doc.node(*i).and_then(|n| n.kind.text()).and_then(|t| t.path.as_ref()).map(|p| (p.start(), p.flip)))
        .collect::<Option<_>>()?;
    let start = paths.first().map(|p| p.0).filter(|s| paths.iter().all(|p| p.0 == *s));
    Some(PathRow { start, flip: paths.iter().all(|p| p.1) })
}

/// One text and one path selected (the text not on a path yet): the selection, for "Put text on
/// path".
// FigCraft: panels/typography.rs `path_row`
pub(super) fn put_on_path(doc: &Document, sel: &[NodeId], ids: &[NodeId]) -> Option<Vec<String>> {
    let on_path = ids.iter().all(|i| doc.node(*i).and_then(|n| n.kind.text()).is_some_and(|t| t.path.is_some()));
    let other = sel.iter().find(|i| !ids.contains(i)).and_then(|i| doc.node(*i));
    let offer = !on_path && ids.len() == 1 && sel.len() == 2 && other.is_some_and(|n| figcraft_doc::geometry::stroke_geometry(n).is_some());
    offer.then(|| sel.iter().map(|i| i.0.to_string()).collect())
}
