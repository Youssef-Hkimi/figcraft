//! StudCraft's own control-channel methods (`studcraft.*`). The app answers FigCraft's methods with
//! FigCraft's headless backend on the bridge's session (`apps/studcraft/src-tauri/src/control.rs`).

use serde_json::{Value, json};

use crate::Bridge;

impl Bridge {
    /// `studcraft.view.set {cx, cy, zoom}`; any other method is an error that says so.
    pub fn control(&mut self, method: &str, p: &Value) -> Result<Value, String> {
        match method {
            // Step 1 test: show the page at FigCraft's exact view, for side-by-side screenshots.
            "studcraft.view.set" => {
                let num = |k: &str| p.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).ok_or(format!("`{k}` required (a number)"));
                let (cx, cy, zoom) = (num("cx")?, num("cy")?, num("zoom")?);
                let ds = self.session.ds_mut().map_err(|e| e.to_string())?;
                ds.view.cx = cx;
                ds.view.cy = cy;
                ds.view.set_zoom_at(zoom, (cx, cy));
                Ok(json!({ "cx": ds.view.cx, "cy": ds.view.cy, "zoom": ds.view.zoom }))
            }
            other => Err(format!("unknown method `{other}` (StudCraft has only studcraft.view.set)")),
        }
    }
}
