//! StudCraft's View and Edit modes (prototype v4's switch in the top bar): in View the engine
//! refuses edits as it does for a file shared to view only (`Session::studcraft_view`, a STUDCRAFT
//! engine change), so selecting, inspecting and exporting work and nothing changes, and the
//! toolbar keeps Move and Hand as FigCraft's view-only pill does. Agents work in either mode: the
//! app lifts it while an agent's request runs.

use figcraft_engine::ToolId;
use serde_json::json;

use crate::Bridge;

impl Bridge {
    /// Turn View mode on or off. On: typing, a gesture and the editing tools end first.
    pub fn set_view(&mut self, on: bool) -> Result<(), String> {
        if on == self.session.studcraft_view {
            return Ok(());
        }
        if on {
            if self.editing_text() {
                figcraft_engine::textedit::end(&mut self.session).map_err(|e| e.to_string())?;
            }
            if self.session.ds().is_ok_and(|d| d.vector_edit.is_some()) {
                self.run("vector.edit.end", &json!({}))?;
            }
            self.session.cancel_interaction().map_err(|e| e.to_string())?;
            if !matches!(self.session.tool.tool, ToolId::Move | ToolId::Hand) {
                self.run("tool.set", &json!({ "tool": "move" }))?;
            }
        }
        self.session.studcraft_view = on;
        Ok(())
    }

    /// Whether View mode is on.
    pub fn view_mode(&self) -> bool {
        self.session.studcraft_view
    }

    /// Run an agent's request: View mode doesn't hold it back (it holds back the person's edits).
    pub fn for_agent<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let view = std::mem::replace(&mut self.session.studcraft_view, false);
        let out = f(self);
        self.session.studcraft_view = view;
        out
    }
}
