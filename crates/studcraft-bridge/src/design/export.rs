//! The design panel's Export section, ported from FigCraft's `crates/ui-egui/src/panels/
//! export_panel.rs`: a row per export setting (size, suffix, format, its advanced options, remove;
//! a PDF's print settings under it), a preview, and the "Export N layers" button; also the page's
//! "Export page as PNG". Every change is an `export.*` command; the button's files are written by
//! `file.export` (one file, through the system's Save dialog) or `file.exportLayers` (several, into
//! a folder), which the app's `export_dialog` command asks this module to plan and run.

use std::collections::BTreeSet;

use base64::Engine as _;
use figcraft_doc::color::ColorProfile;
use figcraft_doc::{Document, ExportColorProfile, ExportFormat, ExportSetting, ExportSize, Node, NodeId, NodeKind, PrintSettings, VdCompat};
use figcraft_engine::cmd::file::{drawn_layers, export_area, export_jobs};
use serde::Serialize;
use serde_json::{Value, json};

use super::common;
use crate::Bridge;

/// What the section shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Export {
    /// The export settings every selected layer has (empty when they differ: `mixed`).
    pub rows: Vec<Row>,
    /// The selected layers' settings differ: + replaces them ("Click + to replace mixed content").
    pub mixed: bool,
    /// The layer the preview shows (the first file's); `None`: nothing to export, so neither the
    /// preview nor the button shows.
    pub preview: Option<String>,
    /// The button's label: "Export Frame 1", "Export 3 layers".
    pub button: Option<String>,
    /// The size field's presets ("0.5x" … "4x", "512w", "512h").
    pub sizes: Vec<String>,
    /// The format menu, in FigCraft's order.
    pub formats: Vec<Format>,
    /// The colour profiles a PNG, JPG or WebP can be written in, as `[key, label]` ("Same as file
    /// (sRGB)" names this file's).
    pub profiles: Vec<(&'static str, String)>,
    /// The Android Vector Drawable compatibility modes, as `[key, label]`.
    pub compat: Vec<(&'static str, &'static str)>,
}

/// One format in the format menu.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Format {
    /// What `export.update` takes ("png", "xml").
    pub ext: &'static str,
    /// What the menu shows ("PNG", "XML").
    pub label: &'static str,
    /// What the label doesn't say ("Android Vector Drawable").
    pub tip: Option<&'static str>,
}

/// One export setting.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    /// The size ("2x", "512w"); `None` for SVG, PDF and XML, which are vector and have none.
    pub size: Option<String>,
    pub suffix: String,
    /// The format's key ("png").
    pub format: &'static str,
    /// The preview's setting menu: "1: 2x PNG", "2: SVG".
    pub short: String,
    /// The advanced options' checkboxes, in FigCraft's order.
    pub options: Vec<Toggle>,
    /// XML: the compatibility mode's key.
    pub compat: Option<&'static str>,
    /// PNG, JPG and WebP: the colour profile's key.
    pub profile: Option<&'static str>,
    /// PDF: its print settings.
    pub print: Option<Print>,
}

/// An advanced option: `export.update` takes `{key: !on}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Toggle {
    pub key: &'static str,
    pub label: &'static str,
    pub on: bool,
}

/// A PDF setting's print settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Print {
    /// "3 mm bleed, crop marks, CMYK" (or "RGB, no bleed").
    pub summary: String,
    /// The bleed as its field shows it ("3 mm", "9 pt").
    pub bleed: String,
    pub crop_marks: bool,
    pub bleed_marks: bool,
    pub cmyk: bool,
    /// Bleed marks are on without a bleed: "Bleed marks need a bleed".
    pub needs_bleed: bool,
}

/// The Android Vector Drawable compatibility modes, as the advanced options list them (FigCraft:
/// `VD_COMPAT`). Best effort approximates what the format can't draw (with a warning), exact only
/// leaves it out (with a warning), ignore leaves it out silently.
const VD_COMPAT: [(VdCompat, &str); 3] =
    [(VdCompat::BestEffort, "Best effort"), (VdCompat::Exact, "Exact only"), (VdCompat::Ignore, "Ignore unsupported")];

/// What a format's short label doesn't say, for its tooltip (FigCraft: `format_tip`).
fn format_tip(f: ExportFormat) -> Option<&'static str> {
    match f {
        ExportFormat::VectorDrawable => Some("Android Vector Drawable"),
        _ => None,
    }
}

/// How the advanced options name an export colour profile: "Same as file (Display P3)" names the
/// document's (FigCraft: `color_profile_label`).
fn profile_label(p: ExportColorProfile, file: ColorProfile) -> String {
    match p {
        ExportColorProfile::SameAsFile => format!("Same as file ({})", file.label()),
        p => p.resolve(file).label().to_string(),
    }
}

/// FigCraft: `setting_short_label`.
fn short_label(i: usize, e: &ExportSetting) -> String {
    if e.format.is_raster() { format!("{}: {} {}", i + 1, e.size.label(), e.format.label()) } else { format!("{}: {}", i + 1, e.format.label()) }
}

/// "3 mm bleed, crop marks, CMYK" (or "RGB, no bleed"). FigCraft: `print_summary`.
fn print_summary(p: &PrintSettings) -> String {
    let mut parts = Vec::new();
    if p.bleed() > 0.0 {
        parts.push(format!("{} bleed", PrintSettings::length_label(p.bleed())));
    }
    if p.crop_marks {
        parts.push("crop marks".to_string());
    }
    if p.bleed_marks && p.bleed() > 0.0 {
        parts.push("bleed marks".to_string());
    }
    parts.push(if p.cmyk { "CMYK" } else { "RGB" }.to_string());
    if p.bleed() <= 0.0 && !p.marks() {
        parts.push("no bleed".to_string());
    }
    let s = parts.join(", ");
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or(s)
}

/// A setting's advanced options: ignore overlapping layers, include bounding box for text layers
/// (and for any setting that has it on, so it can be turned off); for SVG outline text, the id
/// attribute and simplified strokes; for XML the id attribute (FigCraft: `advanced_options`).
fn options(e: &ExportSetting, text: bool) -> Vec<Toggle> {
    let t = |key, label, on| Toggle { key, label, on };
    let mut out = vec![t("contentsOnly", "Ignore overlapping layers", e.contents_only)];
    if text || e.include_bounding_box {
        out.push(t("includeBoundingBox", "Include bounding box", e.include_bounding_box));
    }
    match e.format {
        ExportFormat::Svg => out.extend([
            t("svgOutlineText", "Outline text", e.svg_outline_text),
            t("svgIdAttribute", "Include id attribute", e.svg_id_attribute),
            t("svgSimplifyStroke", "Simplify stroke", e.svg_simplify_stroke),
        ]),
        ExportFormat::VectorDrawable => out.push(t("svgIdAttribute", "Include id attribute", e.svg_id_attribute)),
        _ => {}
    }
    out
}

fn row(i: usize, e: &ExportSetting, text: bool) -> Row {
    let p = &e.print;
    Row {
        size: e.format.is_raster().then(|| e.size.label()),
        suffix: e.suffix.clone(),
        format: e.format.ext(),
        short: short_label(i, e),
        options: options(e, text),
        compat: (e.format == ExportFormat::VectorDrawable).then(|| e.vd_compat.key()),
        profile: e.format.is_raster().then(|| e.color_profile.key()),
        print: (e.format == ExportFormat::Pdf).then(|| Print {
            summary: print_summary(p),
            bleed: PrintSettings::length_label(p.bleed()),
            crop_marks: p.crop_marks,
            bleed_marks: p.bleed_marks,
            cmyk: p.cmyk,
            needs_bleed: p.bleed_marks && p.bleed() <= 0.0,
        }),
    }
}

/// The settings every layer of `sel` has (empty when they differ), and whether they differ.
/// FigCraft: `exports`.
fn shared(doc: &Document, sel: &[NodeId]) -> (Vec<ExportSetting>, bool) {
    let shared = common(doc, sel, |n| n.exports.clone());
    (shared.clone().unwrap_or_default(), shared.is_none() && sel.len() > 1)
}

/// The Export section for the selection. FigCraft: `export_panel.rs` `section` (and `exports`).
pub(crate) fn section(_b: &Bridge, doc: &Document, sel: &[NodeId]) -> Option<Export> {
    let (list, mixed) = shared(doc, sel);
    let text = sel.iter().all(|i| matches!(doc.node(*i).map(|n| &n.kind), Some(NodeKind::Text(_))));
    let jobs = export_jobs(doc, sel);
    let layers: BTreeSet<NodeId> = jobs.iter().map(|j| j.id).collect();
    let name = layers.first().and_then(|i| doc.node(*i)).map(|n| n.name.clone());
    let button = jobs.first().map(|_| match (layers.len(), name) {
        (1, Some(name)) => format!("Export {name}"),
        (1, None) => "Export 1 layer".to_string(),
        (k, _) => format!("Export {k} layers"),
    });
    let file = doc.color_profile;
    Some(Export {
        rows: list.iter().enumerate().map(|(i, e)| row(i, e, text)).collect(),
        mixed,
        preview: jobs.first().map(|j| j.id.0.to_string()),
        button,
        sizes: ExportSize::SCALES.iter().map(|value| ExportSize::Scale { value: *value }.label()).chain(["512w".into(), "512h".into()]).collect(),
        formats: ExportFormat::ALL.iter().map(|f| Format { ext: f.ext(), label: f.label(), tip: format_tip(*f) }).collect(),
        profiles: ExportColorProfile::ALL.iter().map(|p| (p.key(), profile_label(*p, file))).collect(),
        compat: VD_COMPAT.iter().map(|(m, l)| (m.key(), *l)).collect(),
    })
}

/// The section has no number fields of its own.
pub(crate) fn shown(_doc: &Document, _n: &Node, _key: &str) -> Option<f64> {
    None
}

pub(crate) fn command(_doc: &Document, _key: &str, _ids: &Value, _v: f64) -> Option<(String, Value)> {
    None
}

/// The section's buttons that work something out first, the preview, and the export itself:
/// - `add {ids}`: + (a mixed selection's settings are replaced by one default setting);
/// - `size {ids, index, size}`: a typed or picked size, set when it is another size;
/// - `print {ids, index, bleed?, cropMarks?, bleedMarks?, cmyk?}`: a PDF's print options (a bleed
///   typed with a unit; anything else keeps the bleed);
/// - `preview {ids, index, px}`: the preview as a PNG data URL (`null`: nothing to show);
/// - `plan {ids}` or `plan {page: true}`, then `save {params, path}` or `write {params, dir}`: the
///   Export button, run by the app's `export_dialog` around the system's dialogs.
pub(crate) fn act(b: &mut Bridge, name: &str, params: &Value) -> Result<Value, String> {
    match name {
        "add" => add(b, params),
        "size" => size(b, params),
        "print" => print(b, params),
        "preview" => preview(b, params),
        "plan" => plan(b, params),
        "save" => save(b, params),
        "write" => write(b, params),
        _ => Err(format!("export: unknown action {name}")),
    }
}

/// The layers a params' `ids` name (that exist).
fn ids_of(doc: &Document, params: &Value) -> Vec<NodeId> {
    params["ids"]
        .as_array()
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(figcraft_engine::params::id_of)
        .filter(|i| doc.node(*i).is_some())
        .collect()
}

fn index_of(params: &Value) -> usize {
    params["index"].as_u64().and_then(|i| usize::try_from(i).ok()).unwrap_or(0)
}

/// +: a mixed selection's settings become one default setting, else `export.add`. FigCraft:
/// `section`'s header button.
fn add(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    let ids = ids_of(doc, params);
    if shared(doc, &ids).1 {
        b.run("node.set", &json!({"ids": ids, "props": {"exports": [ExportSetting::default()]}}))
    } else {
        b.run("export.add", &json!({"ids": ids}))
    }
}

/// A typed or picked size, set only when it reads as another size (FigCraft: `setting_row`'s size
/// field); what doesn't read as a size goes to the engine, which says why.
fn size(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    let ids = ids_of(doc, params);
    let i = index_of(params);
    let s = params["size"].as_str().unwrap_or_default().to_string();
    let current = ids.first().and_then(|id| doc.node(*id)).and_then(|n| n.exports.get(i)).map(|e| e.size);
    if current.is_some() && ExportSize::parse(&s) == current {
        return Ok(Value::Null);
    }
    b.run("export.update", &json!({"ids": ids, "index": i, "size": s}))
}

/// A PDF's print options (FigCraft: `print_options`, `print_params`): the bleed typed with a unit
/// ("3 mm", "0.125 in", "9 pt"; anything else keeps it), crop and bleed marks, CMYK colour.
fn print(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    let ids = ids_of(doc, params);
    let i = index_of(params);
    let Some(p) = ids.first().and_then(|id| doc.node(*id)).and_then(|n| n.exports.get(i)).map(|e| e.print) else { return Ok(Value::Null) };
    let mut next = p;
    if let Some(bleed) = params["bleed"].as_str().and_then(PrintSettings::parse_length).filter(|b| *b <= PrintSettings::MAX_BLEED) {
        next.bleed = bleed;
    }
    for (key, on) in [("cropMarks", &mut next.crop_marks), ("bleedMarks", &mut next.bleed_marks), ("cmyk", &mut next.cmyk)] {
        if let Some(v) = params[key].as_bool() {
            *on = v;
        }
    }
    if next == p {
        return Ok(Value::Null);
    }
    let mut update = print_params(&next);
    update["ids"] = json!(ids);
    update["index"] = json!(i);
    b.run("export.update", &update)
}

/// Print options as command params. FigCraft: `print_params`.
fn print_params(p: &PrintSettings) -> Value {
    json!({"bleed": p.bleed(), "cropMarks": p.crop_marks, "bleedMarks": p.bleed_marks, "cmyk": p.cmyk})
}

/// `file.export` params for `setting`: its size, format and options (PDF: its print options).
/// FigCraft: `setting_params`.
fn setting_params(setting: &ExportSetting) -> Value {
    let mut params = serde_json::to_value(setting).unwrap_or_else(|_| json!({}));
    if let Value::Object(m) = &mut params {
        m.remove("print");
        m.remove("suffix");
        if setting.format == ExportFormat::Pdf
            && let Value::Object(p) = print_params(&setting.print)
        {
            m.extend(p);
        }
    }
    params
}

/// The preview of the setting at `index` (or the layer's first, when the selection's settings
/// differ): the layer the first file is of, at most 2x and `px` pixels on its long side, as
/// FigCraft's `preview` and `assets_panel.rs` `thumbnail_pixmap_for_setting` draw it.
fn preview(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    let sel = ids_of(doc, params);
    let (list, _) = shared(doc, &sel);
    let Some(id) = export_jobs(doc, &sel).first().map(|j| j.id) else { return Ok(Value::Null) };
    let index = index_of(params).min(list.len().saturating_sub(1));
    let setting = list.get(index).cloned().or_else(|| doc.node(id).and_then(|n| n.exports.first()).cloned()).unwrap_or_default();
    let px = params["px"].as_f64().unwrap_or(300.0);
    let Some(area) = export_area(doc, &[id], &setting) else { return Ok(Value::Null) };
    let side = area.width().max(area.height());
    if !(side.is_finite() && side > 0.0) {
        return Ok(Value::Null);
    }
    let scale = (px / side).min(2.0);
    let is_slice = doc.node(id).is_some_and(|n| matches!(n.kind, NodeKind::Slice));
    let pix = if is_slice || !setting.contents_only || setting.include_bounding_box {
        figcraft_render::render_area(doc, &drawn_layers(doc, &[id], &setting), area, scale)
    } else {
        figcraft_render::render_node(doc, id, scale)
    };
    // Tagged with the file's colour profile, so the page shows its colours as the canvas does.
    let png = pix.and_then(|p| figcraft_render::encode_export(&p, ExportFormat::Png, doc.color_profile).ok());
    Ok(png.map_or(Value::Null, |png| json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))))
}

/// What the Export button does (FigCraft: `export_layers`; the page's: `page_section`): nothing
/// (`{kind: "none"}`), one file through a Save dialog (`{kind: "file", name, ext, label,
/// params}`, the suggested name keeping only the file's own name), or several into a folder
/// (`{kind: "folder", params}`).
fn plan(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let doc = b.session.doc().map_err(|e| e.to_string())?;
    if params["page"].as_bool() == Some(true) {
        // The whole page as one PNG.
        let page = b.session.page().map_err(|e| e.to_string())?;
        let all: Vec<NodeId> = doc.node(page).map(|p| p.children.clone()).unwrap_or_default();
        let setting = ExportSetting::default();
        let page_name = doc.node(page).map_or("Page", |p| p.name.as_str());
        return Ok(one_file(&all, &setting, &format!("{page_name}.{}", setting.format.ext())));
    }
    let ids = ids_of(doc, params);
    let jobs = export_jobs(doc, &ids);
    Ok(match jobs.as_slice() {
        [] => json!({"kind": "none"}),
        [one] => one_file(&[one.id], &one.setting, one.file.rsplit('/').next().unwrap_or(&one.file)),
        _ => json!({"kind": "folder", "params": {"ids": ids, "assets": false}}),
    })
}

/// One file of `ids` with `setting`, suggested as `file`. FigCraft: `save_one`.
fn one_file(ids: &[NodeId], setting: &ExportSetting, file: &str) -> Value {
    let mut params = setting_params(setting);
    params["ids"] = json!(ids);
    json!({"kind": "file", "name": file, "ext": setting.format.ext(), "label": setting.format.label(), "params": params})
}

/// Write the planned file to `path` and say so: Android Vector Drawables say what they changed or
/// left out. FigCraft: `save_one`'s toast.
fn save(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let path = params["path"].as_str().ok_or("export: no path")?.to_string();
    let mut run = params["params"].clone();
    run["path"] = json!(path);
    let r = b.run("file.export", &run)?;
    let name = std::path::Path::new(&path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    Ok(json!(match r["warnings"].as_array().map_or(0, Vec::len) {
        0 => format!("Exported {name}"),
        1 => format!("Exported {name}; 1 kind of content was changed or left out"),
        n => format!("Exported {name}; {n} kinds of content were changed or left out"),
    }))
}

/// Write the planned files into `dir` and say how many. FigCraft: `export_files`,
/// `exported_toast`.
fn write(b: &mut Bridge, params: &Value) -> Result<Value, String> {
    let dir = params["dir"].as_str().ok_or("export: no folder")?.to_string();
    let mut run = params["params"].clone();
    run["dir"] = json!(dir);
    let r = b.run("file.exportLayers", &run)?;
    let files = r["files"].as_array().map_or(&[][..], Vec::as_slice);
    let changed = files.iter().any(|f| f["warnings"].as_array().is_some_and(|w| !w.is_empty()));
    let (n, s) = (files.len(), if files.len() == 1 { "" } else { "s" });
    Ok(json!(if changed { format!("Exported {n} file{s}; some content was changed or left out") } else { format!("Exported {n} file{s}") }))
}
