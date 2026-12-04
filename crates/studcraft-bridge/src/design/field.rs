//! The design panel's number fields, as FigCraft's (`crates/ui-egui/src/widgets.rs` `scrub`,
//! `scrub_amount`, `scrub_speed`, `scrubbed`; `panels/right.rs` `field`, `field_of`,
//! `field_run_named`): typed maths (`10+5`; `+10`, `*2`, `50%` relative to the value, or to each
//! layer's own on a mixed selection, in one undo step), arrow-key steps, and scrubbing a field's
//! label live as one undo step. The interface sends what was typed or how far the pointer moved;
//! the values are worked out here.

use figcraft_doc::{Document, Node, NodeId};
use serde::Deserialize;
use serde_json::{Value, json};

use super::field_math::{self, Rel, Typed};
use crate::Bridge;

/// The steps a point of scrubbing moves a field by (FigCraft's `SCRUB_STEPS_PER_POINT`).
const SCRUB_STEPS_PER_POINT: f64 = 0.5;
/// How far above where a scrub began the pointer goes for the fast speed (points).
const SCRUB_BAND: f64 = 100.0;

/// One edit of a number field.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldEdit {
    /// The layers the field was showing (kept from when it took the keyboard).
    pub ids: Vec<Value>,
    /// The property it sets through `node.set` ("x", "opacity", "cornerRadius"…).
    pub key: String,
    /// What the field shows now; `None`: Mixed.
    #[serde(default)]
    pub value: Option<f64>,
    /// The field shows the property times this (opacity: 100), so typed and shown values are
    /// divided by it before they are set.
    #[serde(default = "one")]
    pub scale: f64,
    /// The smallest step (1 for pixels, 1 for degrees, 1 for percent).
    #[serde(default = "one")]
    pub step: f64,
    /// The field shows a percentage: `%` after a number is its unit.
    #[serde(default)]
    pub percent: bool,
    /// Lowest and highest values the property takes (as shown).
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    /// What happened.
    pub how: How,
}

fn one() -> f64 {
    1.0
}

/// How a field changed.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum How {
    /// Text typed and committed (Enter, Tab, focus leaving).
    Typed { text: String },
    /// An arrow key: `steps` steps (−1 or 1; with Shift `big` is true: ten of them).
    Step { steps: f64, big: bool },
    /// The label dragged `dx` points since the last event, `rise` points above where the drag began;
    /// `done`: the button went up (the edit becomes one undo step).
    Scrub {
        dx: f64,
        rise: f64,
        #[serde(default)]
        shift: bool,
        #[serde(default)]
        alt: bool,
        #[serde(default)]
        done: bool,
    },
}

/// A scrub under way: where it began and how far it has moved the value.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scrub {
    key: String,
    from: f64,
    amount: f64,
}

/// How far a scrub of `dx` points moves a value whose field steps by `step`.
fn scrub_amount(dx: f64, step: f64, shift: bool, alt: bool) -> f64 {
    dx * step
        * SCRUB_STEPS_PER_POINT
        * match (shift, alt) {
            (true, false) => 10.0,
            (false, true) => 0.1,
            _ => 1.0,
        }
}

/// The speed for a pointer `rise` points above where the scrub began.
fn scrub_speed(rise: f64) -> f64 {
    if rise > SCRUB_BAND {
        2.0
    } else if rise < -2.0 * SCRUB_BAND {
        0.25
    } else if rise < -SCRUB_BAND {
        0.5
    } else {
        1.0
    }
}

fn scrubbed(from: f64, amount: f64, quantum: f64) -> f64 {
    if quantum > 0.0 && quantum.is_finite() { field_math::stepped(from, (amount / quantum).round(), quantum) } else { from }
}

/// What a layer's field shows for `key` before the scale (for relative edits of mixed values).
pub(crate) fn shown(doc: &Document, n: &Node, key: &str) -> Option<f64> {
    let v = match key {
        "x" => super::position::x_of(doc, n),
        "y" => super::position::y_of(doc, n),
        "absoluteRotation" => super::position::rot_of(doc, n),
        "width" => n.width,
        "height" => n.height,
        "opacity" => f64::from(n.opacity),
        _ => return super::shown_in(doc, n, key),
    };
    Some(v)
}

impl FieldEdit {
    fn clamp(&self, v: f64) -> f64 {
        let v = self.min.map_or(v, |m| v.max(m));
        self.max.map_or(v, |m| v.min(m))
    }

    /// The command setting the field to `shown` (as the field shows it) on `ids`: its section's
    /// own (`<module>.<key>`), or `node.set` with the key as the property. While characters are
    /// selected in the text being typed in (`range`), Typography's character fields set them.
    fn command(&self, doc: Option<&Document>, range: super::typography::Range, ids: &Value, shown: f64) -> (String, Value) {
        let v = self.clamp(shown) / self.scale;
        if let Some(c) = self.on_range(doc, range, ids, v) {
            return c;
        }
        if let Some(c) = doc.and_then(|d| super::command(d, &self.key, ids, v)) {
            return c;
        }
        let mut props = serde_json::Map::new();
        props.insert(self.key.clone(), json!(v));
        ("node.set".into(), json!({ "ids": ids, "props": Value::Object(props) }))
    }

    /// Typography's command for the selected characters (`range`), when this field is one that
    /// sets them.
    fn on_range(&self, doc: Option<&Document>, range: super::typography::Range, ids: &Value, v: f64) -> Option<(String, Value)> {
        let key = self.key.strip_prefix("typography.")?;
        let r = range.filter(|(_, a, z)| a < z)?;
        super::typography::range_command(doc?, r, key, ids, v)
    }
}

impl Bridge {
    /// Apply a number field's edit (see [`FieldEdit`]).
    pub fn field(&mut self, e: &FieldEdit) -> Result<(), String> {
        if e.ids.is_empty() {
            return Ok(());
        }
        // Characters selected in the text being typed in, when this field sets them: the typing
        // already makes one undo step, so a drag applies each value as it goes (FigCraft).
        let range = figcraft_engine::textedit::selected_range(&self.session);
        let on_range = e.on_range(self.session.doc().ok(), range, &json!(e.ids), 0.0).is_some();
        match &e.how {
            How::Typed { text } => match field_math::parse(text, e.percent) {
                None => Ok(()),
                Some(Typed::Value(v)) => self.set_all(e, v),
                Some(Typed::Rel(rel)) => match e.value {
                    Some(cur) => rel.apply(cur).map_or(Ok(()), |v| self.set_all(e, v)),
                    // Mixed selected characters have no value of their own to work from: `+10`
                    // is 10 typed, `*2` does nothing (FigCraft's plain number field while typing).
                    None if on_range => match rel {
                        Rel::Add(v) => self.set_all(e, v),
                        _ => Ok(()),
                    },
                    None => self.set_each(e, rel),
                },
            },
            How::Step { steps, big } => {
                let step = if *big { e.step * 10.0 } else { e.step };
                match e.value {
                    Some(cur) => self.set_all(e, field_math::stepped(cur, *steps, step)),
                    None if on_range => Ok(()),
                    None => self.set_each(e, Rel::Add(steps * step)),
                }
            }
            How::Scrub { dx, rise, shift, alt, done } => {
                let Some(cur) = e.value else { return Ok(()) };
                let scrub = self.scrub.get_or_insert_with(|| Scrub { key: e.key.clone(), from: cur, amount: 0.0 });
                if scrub.key != e.key {
                    *scrub = Scrub { key: e.key.clone(), from: cur, amount: 0.0 };
                }
                scrub.amount += scrub_amount(*dx, e.step, *shift, *alt) * scrub_speed(*rise);
                let quantum = if *alt { e.step * 0.1 } else { e.step };
                let v = scrubbed(scrub.from, scrub.amount, quantum);
                let (cmd, params) = e.command(self.session.doc().ok(), range, &json!(e.ids), v);
                if on_range {
                    if *done {
                        self.scrub = None;
                    }
                    return self.run(&cmd, &params).map(|_| ());
                }
                let _ = self.session.begin_interaction("Edit");
                let out = self.session.execute(&cmd, &params).map(|_| ()).map_err(|x| studcraft_core::brand::text(&x.to_string()));
                if *done {
                    self.scrub = None;
                    let _ = self.session.commit_interaction();
                }
                out
            }
        }
    }

    fn set_all(&mut self, e: &FieldEdit, shown: f64) -> Result<(), String> {
        let range = figcraft_engine::textedit::selected_range(&self.session);
        let (cmd, params) = e.command(self.session.doc().ok(), range, &json!(e.ids), shown);
        self.run(&cmd, &params).map(|_| ())
    }

    /// A relative edit of mixed values: each layer from its own value, in one undo step.
    fn set_each(&mut self, e: &FieldEdit, rel: Rel) -> Result<(), String> {
        let Ok(doc) = self.session.doc().cloned() else { return Ok(()) };
        // FigCraft's `Edit::settled`: a field with no value per layer to work from (`shown` is None
        // for every layer) takes `+10` as 10 typed into an empty field; `*2` and `/2` do nothing.
        let has_own =
            e.ids.iter().filter_map(figcraft_engine::params::id_of).any(|id| doc.node(id).is_some_and(|n| shown(&doc, n, &e.key).is_some()));
        if !has_own {
            return match rel {
                Rel::Add(v) => self.set_all(e, v),
                _ => Ok(()),
            };
        }
        let mut values: Vec<(NodeId, f64)> = e
            .ids
            .iter()
            .filter_map(figcraft_engine::params::id_of)
            .filter_map(|id| Some((id, rel.apply(shown(&doc, doc.node(id)?, &e.key)? * e.scale)?)))
            .collect();
        if e.key == "absoluteRotation" {
            // A page angle depends on the parents': turn a parent before the layers in it.
            values.sort_by_key(|(i, _)| doc.ancestors(*i).len());
        }
        if values.is_empty() || self.session.begin_interaction("Edit").is_err() {
            return Ok(());
        }
        let mut out = Ok(());
        for (id, v) in values {
            let (cmd, params) = e.command(Some(&doc), None, &json!([id.0]), v);
            if let Err(x) = self.session.execute(&cmd, &params) {
                out = Err(studcraft_core::brand::text(&x.to_string()));
            }
        }
        let _ = self.session.commit_interaction();
        self.keep_ui_requests();
        out
    }
}
