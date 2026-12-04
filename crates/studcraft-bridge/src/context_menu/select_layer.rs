//! The right-click menu's "Select layer" submenu, ported from FigCraft's
//! `crates/ui-egui/src/menus/select_layer.rs` (`select_layer_menu`): every layer under the point
//! (locked ones marked), nested ones deeper, the selected ones checked; shown only with more than
//! one layer under the pointer, and only on the canvas.

use serde::Serialize;

use crate::Bridge;

/// At most this many layers are listed (FigCraft's).
const MAX_ROWS: usize = 40;

/// One layer under the point.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectLayerRow {
    pub id: String,
    /// How deep it is nested under the topmost listed layer (the row's indent).
    pub depth: usize,
    /// Its name, or its type for an unnamed layer.
    pub name: String,
    /// It or a layer above it is locked (a padlock in its leading column).
    pub locked: bool,
    /// It is selected (a check in its leading column).
    pub checked: bool,
}

impl Bridge {
    /// The layers under `at` (logical pixels from the canvas's top-left) for the Select layer
    /// submenu: none off the canvas or with fewer than two.
    pub(super) fn select_layer_rows(&self, [x, y]: [f64; 2]) -> Vec<SelectLayerRow> {
        let (w, h) = self.size;
        if !(0.0..w).contains(&x) || !(0.0..h).contains(&y) {
            return Vec::new();
        }
        let Ok(ds) = self.session.ds() else { return Vec::new() };
        let (px, py) = ds.view.screen_to_page(x, y);
        let p = figcraft_geom::Point::new(px, py);
        let tol = 2.0 / ds.view.zoom.max(1e-6);
        let opts = figcraft_doc::geometry::HitOpts { locked: true, ..Default::default() };
        let result = figcraft_engine::booleans::result_outline(&ds.doc, &ds.selection);
        let image = |paint: &figcraft_color::ImagePaint, n: &figcraft_doc::Node, lp: figcraft_geom::Point| {
            figcraft_engine::image_hit::coverage(&ds.doc, paint, n, lp)
        };
        let rows: Vec<SelectLayerRow> = figcraft_doc::geometry::layers_at_opts(&ds.doc, ds.page, p, tol, Some(&result), opts, Some(&image))
            .into_iter()
            .take(MAX_ROWS)
            .filter_map(|(id, depth)| {
                let n = ds.doc.node(id)?;
                let name = if n.name.is_empty() { n.kind.type_name().to_lowercase() } else { n.name.clone() };
                let locked = figcraft_engine::tools::locked_in(&ds.doc, id);
                Some(SelectLayerRow { id: id.to_string(), depth: depth.min(8), name, locked, checked: ds.selection.contains(&id) })
            })
            .collect();
        if rows.len() < 2 { Vec::new() } else { rows }
    }
}
