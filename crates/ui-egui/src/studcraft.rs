//! STUDCRAFT: StudCraft-owned adapter (phase 3). FigCraft's theme, About window, tabs, dialogs
//! and toast call these through one-line `// STUDCRAFT:` hooks; the values come from
//! `studcraft_ui` (its `tokens.rs` is the single theme-token file). See STUDCRAFT.md.

use egui::{Context, Rect, Ui};
use studcraft_ui::Palette;

use crate::theme::Tokens;

/// FigCraft's tokens with StudCraft's shadcn-like values: neutral surfaces, text and controls
/// from the shadcn palette, the blue only for selection. Keeps FigCraft's component purple,
/// guides and grips.
pub(crate) fn restyle(t: Tokens) -> Tokens {
    let p = if t.dark { Palette::dark() } else { Palette::light() };
    Tokens {
        sc: p,
        bg: p.background,
        panel: if t.dark { p.card } else { p.background },
        canvas: if t.dark { p.background } else { p.muted },
        border: p.border,
        border_strong: p.border_strong,
        text: p.foreground,
        text_secondary: p.muted_foreground,
        icon: p.foreground,
        icon_secondary: p.muted_foreground,
        hover: p.accent,
        pressed: p.secondary_hover,
        field: if t.dark { p.accent } else { p.muted },
        field_hover_border: p.border_strong,
        accent: p.primary,
        accent_hover: p.primary_hover,
        accent_on: p.primary_foreground,
        accent_text: p.highlight_text,
        selected_row: p.highlight_soft,
        selected_row_child: p.highlight_soft_child,
        danger: p.destructive,
        tab_bar: if t.dark { p.background } else { p.muted },
        tab_active: if t.dark { p.card } else { p.background },
        shadow: p.shadow,
        menu: p.popover,
        menu_text: p.popover_foreground,
        menu_hover: p.accent,
        menu_dim: p.muted_foreground,
        focus: if t.dark { studcraft_ui::tokens::BRAND } else { studcraft_ui::tokens::ACCENT },
        ..t
    }
}

/// shadcn's look on egui's base visuals for tokens `t`.
pub(crate) fn visuals(v: &mut egui::Visuals, t: &Tokens) {
    studcraft_ui::tokens::restyle_visuals(v, &t.sc);
}

/// Make `t`'s palette the one the StudCraft blocks draw with.
pub(crate) fn install(ctx: &Context, t: &Tokens) {
    studcraft_ui::install(ctx, t.sc);
}

/// The About tab: StudCraft's name and version, and the FigCraft credit.
pub(crate) fn about(ui: &mut Ui) {
    let version = crate::channel::version();
    let line = crate::i18n::trf("Version {version}", &[("version", &version)]);
    studcraft_ui::about::show(ui, &line, |ui, r: Rect| crate::theme::paint_app_icon(ui, r));
}

/// A row of tabs drawn as shadcn Tabs.
pub(crate) fn tab_strip<T: Copy + PartialEq>(ui: &mut Ui, tabs: &[T], label: fn(T) -> &'static str, current: &mut T) {
    let labels: Vec<&str> = tabs.iter().map(|t| label(*t)).collect();
    let mut i = tabs.iter().position(|t| t == current).unwrap_or(0);
    if studcraft_ui::blocks::tabs(ui, &labels, &mut i).changed()
        && let Some(t) = tabs.get(i)
    {
        *current = *t;
    }
}

/// The frame of FigCraft's simple dialogs: a shadcn dialog's.
pub(crate) fn dialog_frame(ctx: &Context) -> egui::Frame {
    studcraft_ui::blocks::dialog_frame(&ctx.global_style(), &Palette::get(ctx))
}

/// The toast's frame and its text colour.
pub(crate) fn toast_frame(ctx: &Context) -> egui::Frame {
    studcraft_ui::blocks::toast_frame(&Palette::get(ctx))
}

pub(crate) fn toast_ink(ctx: &Context) -> egui::Color32 {
    Palette::get(ctx).popover_foreground
}

/// The StudCraft wordmark (FigCraft's two-tone wordmark's place).
pub(crate) fn wordmark(painter: &egui::Painter, left_center: egui::Pos2, size: f32, t: &Tokens) {
    studcraft_ui::brand::paint_wordmark(painter, left_center, size, &t.sc);
}

// Roblox mode (phase 4): hiding, the Roblox section of the Design panel, the device presets.

/// Whether a FigCraft or StudCraft id is shown (`studcraft.toml`'s `hidden`, changed at runtime by
/// `studcraft.settings.hide`). Hooks in FigCraft's menus and panels ask this before drawing.
pub(crate) fn shown(id: &str) -> bool {
    studcraft_core::is_shown(id)
}

/// The toolbar's mode switcher width in cells: FigCraft's `all`, less the Prototype mode when hidden.
pub(crate) fn modes(all: f32) -> f32 {
    if shown("proto") { all } else { all - 1.0 }
}

/// Whether a menu path ("File/Export") has an item that is shown, so an emptied submenu goes too.
pub(crate) fn menu_shown(path: &str) -> bool {
    figcraft_engine::catalog::items().filter(|m| m.menu == path || m.menu.strip_prefix(path).is_some_and(|r| r.starts_with('/'))).any(|m| shown(m.id))
}

/// The top-level frame (the Roblox screen) the selection is in.
fn screen_of(doc: &figcraft_doc::Document, sel: &[figcraft_doc::NodeId]) -> Option<figcraft_doc::NodeId> {
    studcraft_export::check::screen_of(doc, *sel.first()?)
}

/// The check's input for one document version: kept while the document is unchanged.
#[derive(Clone)]
struct ScreenCheck {
    doc: std::sync::Arc<figcraft_doc::Document>,
    root: figcraft_doc::NodeId,
    size: (f64, f64),
    items: std::sync::Arc<Vec<studcraft_core::roblox::Item>>,
    export: std::sync::Arc<Vec<String>>,
}

fn screen_check(ctx: &Context, doc: &std::sync::Arc<figcraft_doc::Document>, root: figcraft_doc::NodeId) -> Option<ScreenCheck> {
    let key = egui::Id::unique("studcraft_roblox_check");
    if let Some(c) = ctx.data(|d| d.get_temp::<ScreenCheck>(key)).filter(|c| c.root == root && std::sync::Arc::ptr_eq(&c.doc, doc)) {
        return Some(c);
    }
    let (w, h, items) = studcraft_export::check::items(doc, root).ok()?;
    let export = studcraft_export::export(doc, root, &studcraft_export::Options::default()).map(|e| e.warnings).unwrap_or_default();
    let c = ScreenCheck { doc: doc.clone(), root, size: (w, h), items: std::sync::Arc::new(items), export: std::sync::Arc::new(export) };
    ctx.data_mut(|d| d.insert_temp(key, c.clone()));
    Some(c)
}

/// The Design panel's Roblox section for the screen the selection is in: a tab per device (with
/// its problem count), the device preview, the problems (a click selects the layer) and what the
/// exporter can't convert. Same checks as `studcraft.roblox.check`.
pub(crate) fn roblox_section(app: &mut crate::FigApp, ui: &mut Ui, doc: &std::sync::Arc<figcraft_doc::Document>, sel: &[figcraft_doc::NodeId]) {
    use studcraft_core::roblox::{self, DEVICES, Severity};
    use studcraft_ui::roblox as draw;
    if !studcraft_core::roblox_mode() || !shown("roblox.check") {
        return;
    }
    let Some(root) = screen_of(doc, sel) else { return };
    let Some(c) = screen_check(ui.ctx(), doc, root) else { return };
    let results: Vec<_> = DEVICES.iter().map(|d| (d, roblox::check(d, c.size.0, c.size.1, &c.items))).collect();
    let fails = |f: &[roblox::Finding]| f.iter().filter(|x| x.severity == Severity::Fail).count();
    let total: usize = results.iter().map(|(_, (_, f))| fails(f)).sum();
    let tip = if total == 0 { crate::i18n::tr("Passes on every device").to_string() } else { format!("{total} problem(s)") };
    crate::widgets::section_header(ui, &format!("{} · {tip}", crate::i18n::tr("Roblox")), &[], false);
    let key = egui::Id::unique(("studcraft_roblox_device", root.0));
    let first_failing = results.iter().position(|(_, (_, f))| fails(f) > 0).unwrap_or(0);
    let mut pick: usize = ui.data(|d| d.get_temp(key)).unwrap_or(first_failing).min(DEVICES.len().saturating_sub(1));
    let labels: Vec<String> =
        results.iter().map(|(d, (_, f))| if fails(f) > 0 { format!("{} · {}", d.name, fails(f)) } else { d.name.to_string() }).collect();
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let pad = crate::widgets::PAD;
    ui.horizontal(|ui| {
        ui.add_space(pad);
        if studcraft_ui::blocks::tabs(ui, &refs, &mut pick).changed() {
            ui.data_mut(|d| d.insert_temp(key, pick));
        }
    });
    let Some((d, (placement, findings))) = results.get(pick) else { return };
    let width = (ui.available_width() - 2.0 * pad).max(80.0);
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        draw::device_preview(ui, d, placement, &c.items, findings, width);
    });
    let t = Tokens::get(ui.ctx());
    let line = format!("{}×{} · design shown at {:.0}%", d.width, d.height, placement.scale * 100.0);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        ui.label(egui::RichText::new(line).font(crate::theme::regular(11.0)).color(t.text_secondary));
    });
    ui.add_space(4.0);
    if findings.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(pad);
            ui.label(egui::RichText::new(format!("No problems on {}", d.name)).font(crate::theme::regular(11.0)).color(t.text));
        });
    }
    let mut chosen = None;
    for f in findings {
        ui.horizontal(|ui| {
            ui.add_space(pad - 8.0);
            if draw::finding_row(ui, f, width + 16.0).clicked() {
                chosen = Some(f.node);
            }
        });
    }
    if !c.export.is_empty() {
        ui.add_space(6.0);
        crate::widgets::sublabels(ui, crate::i18n::tr("The export can't convert exactly"), None);
        for w in c.export.iter().take(8) {
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.add(egui::Label::new(egui::RichText::new(w).font(crate::theme::regular(11.0)).color(t.text_secondary)).wrap());
            });
        }
        if c.export.len() > 8 {
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.label(
                    egui::RichText::new(format!("and {} more (studcraft.roblox.check lists all)", c.export.len() - 8))
                        .font(crate::theme::regular(11.0))
                        .color(t.text_secondary),
                );
            });
        }
    }
    ui.add_space(8.0);
    crate::widgets::separator(ui);
    if let Some(node) = chosen {
        app.run("select.set", serde_json::json!({"ids": [node]}));
    }
}

/// The Frame tool's Roblox devices, above FigCraft's presets: a click adds a frame the size of that
/// device's screen (`studcraft.roblox.frame`). Returns true when FigCraft's own presets are hidden.
pub(crate) fn frame_presets(app: &mut crate::FigApp, ui: &mut Ui) -> bool {
    use egui::{Align2, CornerRadius, Sense, pos2, vec2};
    let figcraft_hidden = !shown("frame.figcraftPresets");
    if !studcraft_core::roblox_mode() || !shown("roblox.frames") {
        return figcraft_hidden;
    }
    let t = Tokens::get(ui.ctx());
    let pad = crate::widgets::PAD;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    ui.painter().text(
        pos2(r.min.x + pad, r.center().y),
        Align2::LEFT_CENTER,
        crate::i18n::tr("Roblox devices"),
        crate::theme::semibold(11.0),
        t.text,
    );
    let mut chosen = None;
    for d in studcraft_core::roblox::DEVICES {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
        let size = format!("{}×{}", d.width, d.height);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} {size}", d.name)));
        if resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r.shrink2(vec2(8.0, 1.0)), CornerRadius::same(5), t.hover);
        }
        ui.painter().text(pos2(r.min.x + pad + 16.0, r.center().y), Align2::LEFT_CENTER, d.name, crate::theme::regular(11.0), t.text);
        ui.painter().text(pos2(r.max.x - pad, r.center().y), Align2::RIGHT_CENTER, size, crate::theme::regular(11.0), t.text_secondary);
        if resp.clicked() {
            chosen = Some(d.id);
        }
    }
    ui.add_space(4.0);
    if let Some(device) = chosen {
        app.run("studcraft.roblox.frame", serde_json::json!({"device": device}));
        app.run("tool.set", serde_json::json!({"tool": "move"}));
        app.run("view.zoomSelection", serde_json::json!({}));
    }
    figcraft_hidden
}

// ---- Phase 5: the start screen's StudCraft sections (Home, Gallery, Style, Connections). ----
// FigCraft's home screen calls these through `// STUDCRAFT:` hooks in `home.rs`; the drawing is
// `studcraft_ui::sections`, the data the `studcraft.*` commands' results.

use studcraft_ui::sections::{self, Action};

/// The sidebar rows: (section id, icon, English name).
const SECTIONS: [(&str, crate::icons::Icon, &str); 4] = [
    ("home", crate::icons::Icon::Home, crate::i18n::tr_noop("Home")),
    ("gallery", crate::icons::Icon::ViewGrid, crate::i18n::tr_noop("Gallery")),
    ("style", crate::icons::Icon::Styles, crate::i18n::tr_noop("Style")),
    ("connections", crate::icons::Icon::Link, crate::i18n::tr_noop("Connections")),
];

/// The start screen's StudCraft state (`UiState::studcraft`).
#[derive(Default)]
pub struct Sections {
    /// The StudCraft section shown instead of FigCraft's own; `None`: FigCraft's.
    pub open: Option<&'static str>,
    /// Roblox mode opens on Home once, at the first frame.
    started: bool,
    gallery: sections::gallery::State,
    /// The section's data: for which section and document it was read, and when.
    data: Option<Cached>,
    thumbs: std::collections::HashMap<u64, Option<egui::TextureHandle>>,
    thumbs_doc: Option<std::sync::Arc<figcraft_doc::Document>>,
}

struct Cached {
    section: &'static str,
    doc: Option<std::sync::Arc<figcraft_doc::Document>>,
    at: f64,
    value: serde_json::Value,
}

fn section_id(id: &str) -> Option<&'static str> {
    SECTIONS.iter().map(|(s, ..)| *s).find(|s| *s == id)
}

/// Whether a StudCraft section fills the start screen (FigCraft's rows then aren't current).
pub(crate) fn section_open(app: &crate::FigApp) -> bool {
    app.ui.studcraft.open.is_some_and(studcraft_sections::shown)
}

/// A FigCraft section was chosen: the StudCraft one closes.
pub(crate) fn close_section(app: &mut crate::FigApp) {
    app.ui.studcraft.open = None;
}

/// A StudCraft UI request from a command (`studcraft.section`, `studcraft.canvas`).
pub(crate) fn request(app: &mut crate::FigApp, r: &figcraft_engine::UiRequest) {
    match r.kind.as_str() {
        "studcraft.section" => {
            if let Some(id) = r.data.get("id").and_then(serde_json::Value::as_str).and_then(section_id) {
                app.ui.studcraft.open = Some(id);
                app.ui.studcraft.data = None;
                app.ui.home = true;
                app.ui.home_view.file_query.clear();
            }
        }
        "studcraft.canvas" if app.has_files() => app.ui.home = false,
        _ => {}
    }
}

/// The StudCraft rows at the top of the start screen's sidebar, from `y`; returns the next `y`.
pub(crate) fn home_sidebar(app: &mut crate::FigApp, ui: &mut Ui, t: &Tokens, left: Rect, mut y: f32) -> f32 {
    use egui::{Align2, CornerRadius, Sense, pos2, vec2};
    if !app.ui.studcraft.started {
        app.ui.studcraft.started = true;
        if studcraft_sections::shown("home") && !app.has_files() {
            app.ui.studcraft.open = Some("home");
        }
    }
    let rows: Vec<_> = SECTIONS.iter().filter(|(id, ..)| studcraft_sections::shown(id)).collect();
    if rows.is_empty() {
        return y;
    }
    ui.painter().text(pos2(left.min.x + 18.0, y + 8.0), Align2::LEFT_CENTER, "StudCraft", crate::theme::regular(11.0), t.text_secondary);
    y += 20.0;
    for (id, icon, label) in rows {
        let r = Rect::from_min_size(pos2(left.min.x + 8.0, y), vec2(left.width() - 16.0, 32.0));
        let resp = ui.interact(r, ui.scope_id().with(("studcraft_section", *id)), Sense::click());
        let current = app.ui.home_view.file_query.trim().is_empty() && app.ui.studcraft.open == Some(*id);
        crate::a11y::tab(&resp, crate::i18n::tr(label), current);
        if current || resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(5), if current { t.selected_row } else { t.hover });
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(r.expand(2.0), CornerRadius::same(7), egui::Stroke::new(2.0, t.focus), egui::StrokeKind::Outside);
        }
        crate::icons::paint(ui.painter(), Rect::from_min_size(pos2(r.min.x + 10.0, r.center().y - 8.0), vec2(16.0, 16.0)), *icon, t.icon);
        ui.painter().text(pos2(r.min.x + 36.0, r.center().y), Align2::LEFT_CENTER, crate::i18n::tr(label), crate::theme::regular(12.0), t.text);
        if resp.clicked() {
            app.ui.studcraft.open = Some(id);
            app.ui.studcraft.data = None;
            app.ui.home_view.file_query.clear();
        }
        y += 34.0;
    }
    y + 10.0
}

/// The open document as the window shows it, if any.
fn shown_doc(app: &crate::FigApp) -> Option<std::sync::Arc<figcraft_doc::Document>> {
    if !app.has_files() {
        return None;
    }
    app.session.ds().ok().map(|ds| ds.doc.clone())
}

/// The section's data, read again when the file changed, after an action, or (Connections, whose
/// switch lives outside the file) every two seconds.
fn data(app: &mut crate::FigApp, ctx: &Context, section: &'static str) -> serde_json::Value {
    let doc = shown_doc(app);
    let now = ctx.input(|i| i.time);
    let fresh = app.ui.studcraft.data.as_ref().is_some_and(|c| {
        c.section == section
            && match (&c.doc, &doc) {
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
            && (section != "connections" || now - c.at < 2.0)
    });
    if let (true, Some(c)) = (fresh, &app.ui.studcraft.data) {
        return c.value.clone();
    }
    let has_doc = doc.is_some();
    let value = match section {
        "home" => run_quiet(app, "studcraft.home.summary", serde_json::json!({})).map(|mut v| {
            if !has_doc {
                v["document"] = serde_json::Value::Null;
            }
            v
        }),
        "gallery" if has_doc => run_quiet(app, "studcraft.gallery.list", serde_json::json!({"check": true})),
        "style" if has_doc => run_quiet(app, "studcraft.style.get", serde_json::json!({})),
        "connections" => run_quiet(app, "studcraft.connections.get", serde_json::json!({})),
        _ => None,
    }
    .unwrap_or(serde_json::Value::Null);
    if section == "connections" {
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
    }
    app.ui.studcraft.data = Some(Cached { section, doc, at: now, value: value.clone() });
    value
}

/// Run a read-only command without a toast on failure (the section shows what it got).
fn run_quiet(app: &mut crate::FigApp, id: &str, params: serde_json::Value) -> Option<serde_json::Value> {
    app.session.execute(id, &params).ok()
}

/// Paint item `id`'s picture, rendered once per document version, into `rect`.
fn thumb(ui: &mut Ui, thumbs: &mut std::collections::HashMap<u64, Option<egui::TextureHandle>>, doc: Option<&figcraft_doc::Document>, id: u64, rect: Rect) {
    let Some(doc) = doc else { return };
    let tex = thumbs
        .entry(id)
        .or_insert_with(|| {
            let node = figcraft_doc::NodeId(id);
            let b = figcraft_render::export_bounds(doc, node)?;
            if !(b.width() > 0.0 && b.height() > 0.0) {
                return None;
            }
            let scale = (f64::from(rect.width()) / b.width()).min(f64::from(rect.height()) / b.height()) * f64::from(ui.ctx().pixels_per_point());
            let pix = figcraft_render::render_area(doc, &[node], b, scale.min(1.0))?;
            let image = crate::render_worker::screen_image(&pix, doc.color_profile);
            Some(ui.ctx().load_texture(format!("studcraft-thumb-{id}"), image, egui::TextureOptions::LINEAR))
        })
        .clone();
    if let Some(tex) = tex {
        let size = tex.size_vec2();
        let k = (rect.width() / size.x).min(rect.height() / size.y);
        let r = Rect::from_center_size(rect.center(), size * k);
        ui.painter().image(tex.id(), r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
}

/// Draw the open StudCraft section in `main`; `false` when FigCraft's own section shows.
pub(crate) fn home_section(app: &mut crate::FigApp, ui: &mut Ui, main: Rect) -> bool {
    let Some(section) = app.ui.studcraft.open.filter(|s| studcraft_sections::shown(s)) else { return false };
    if !app.ui.home_view.file_query.trim().is_empty() {
        return false;
    }
    let ctx = ui.ctx().clone();
    let value = data(app, &ctx, section);
    let tr: sections::Tr = crate::i18n::tr;
    let mut action = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(main), |ui| {
        egui::ScrollArea::vertical().id_salt("studcraft_section").auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::symmetric(40, 28)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                action = match section {
                    "home" => sections::home::show(ui, &value, tr),
                    "gallery" if value.is_null() => no_file(ui, tr("Gallery")),
                    "gallery" => {
                        let doc = shown_doc(app);
                        let st = &mut app.ui.studcraft;
                        if !st.thumbs_doc.as_ref().zip(doc.as_ref()).is_some_and(|(a, b)| std::sync::Arc::ptr_eq(a, b)) {
                            st.thumbs.clear();
                            st.thumbs_doc = doc.clone();
                        }
                        let thumbs = &mut st.thumbs;
                        let mut paint = |ui: &mut Ui, id: u64, rect: Rect| thumb(ui, thumbs, doc.as_deref(), id, rect);
                        sections::gallery::show(ui, &value, &mut st.gallery, tr, &mut paint)
                    }
                    "style" if value.is_null() => no_file(ui, tr("Style")),
                    "style" => sections::style::show(ui, &value, tr),
                    "connections" => {
                        let link = app.agents.as_ref().map(|a| a.status()).map(|s| sections::connections::Link {
                            port: s.port,
                            launch_flags: s.launch_flags,
                            problem: s.problem.as_ref().map(ToString::to_string),
                        });
                        sections::connections::show(ui, &value, &link.unwrap_or_default(), tr)
                    }
                    _ => None,
                };
            });
        });
    });
    if let Some(a) = action {
        act(app, &ctx, a);
    }
    true
}

/// A section that needs an open file, while none is.
fn no_file(ui: &mut Ui, title: &str) -> Option<Action> {
    let tr = crate::i18n::tr;
    ui.label(egui::RichText::new(title).font(studcraft_ui::tokens::font(ui.ctx(), 22.0, true)));
    ui.add_space(8.0);
    ui.label(tr("No file is open. Open a file, or make a screen:"));
    ui.add_space(8.0);
    let mut act = None;
    ui.horizontal(|ui| {
        for (device, label) in [("pc", tr("New PC screen")), ("phone", tr("New phone screen")), ("console", tr("New console screen"))] {
            if studcraft_ui::blocks::button(ui, label, studcraft_ui::blocks::ButtonVariant::Outline).clicked() {
                act = Some(Action::NewScreen(device));
            }
        }
    });
    act
}

/// Do what a section asked: run its command (copying a field of the result), copy, switch section.
fn act(app: &mut crate::FigApp, ctx: &Context, a: Action) {
    let tr = crate::i18n::tr;
    match a {
        Action::Run { command, params, copy } => {
            if let Some(v) = app.run(command, params) {
                if let Some(field) = copy {
                    if let Some(text) = v.get(field).and_then(serde_json::Value::as_str) {
                        crate::services::egui_copy_text(ctx, text);
                        app.toast(tr("Copied to the clipboard"));
                    }
                } else if command == "studcraft.connections.installPlugin" {
                    app.toast(tr("Plugin installed: restart Roblox Studio"));
                } else if command == "studcraft.connections.agents" {
                    app.toast(if v["allowed"].as_bool().unwrap_or(false) { tr("AI agents may use StudCraft") } else { tr("AI agents are off") });
                }
            }
            app.ui.studcraft.data = None;
        }
        Action::Copy(text) => {
            crate::services::egui_copy_text(ctx, &text);
            app.toast(tr("Copied to the clipboard"));
        }
        Action::Section(id) => {
            if let Some(id) = section_id(id) {
                app.ui.studcraft.open = Some(id);
                app.ui.studcraft.data = None;
            }
        }
        Action::NewScreen(device) => {
            if !app.has_files() {
                app.run("file.new", serde_json::json!({}));
            }
            if app.run("studcraft.roblox.frame", serde_json::json!({"device": device})).is_some() {
                app.run("view.zoomSelection", serde_json::json!({}));
                app.ui.home = false;
            }
        }
        Action::Refresh => app.ui.studcraft.data = None,
    }
}
