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
