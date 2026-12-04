//! The export tree as JSON, the format the StudCraft Studio plugin reads
//! (`studio-plugin/StudCraftImport.server.luau`). One object per instance:
//! `{"class", "name", "props": {Key: value}, "children": [...]}`. Plain numbers, strings and
//! booleans are written as they are; typed values are arrays starting with their type:
//! `["Color3", r, g, b]`, `["UDim", s, o]`, `["UDim2", xs, xo, ys, yo]`, `["Vector2", x, y]`,
//! `["Enum", type, item]`, `["ColorSequence", [t, r, g, b], ...]`,
//! `["NumberSequence", [t, v], ...]`, `["Font", family, weight, style]`.

use serde_json::{Value, json};

use crate::tree::{Inst, Prop};

/// Version of this JSON format; the plugin refuses a newer one.
pub const FORMAT_VERSION: u32 = 1;

/// The whole export file: format tag, version, the GUI and the warnings.
pub fn document(gui: &Inst, warnings: &[String]) -> Value {
    json!({"format": "studcraft.roblox-gui", "version": FORMAT_VERSION, "gui": instance(gui), "warnings": warnings})
}

pub fn instance(inst: &Inst) -> Value {
    let props: serde_json::Map<String, Value> = inst.props.iter().map(|(k, v)| ((*k).to_string(), value(v))).collect();
    json!({
        "class": inst.class,
        "name": inst.name,
        "props": props,
        "children": inst.children.iter().map(instance).collect::<Vec<_>>(),
    })
}

pub fn value(v: &Prop) -> Value {
    match v {
        Prop::Bool(b) => json!(b),
        Prop::Num(x) => json!(x),
        Prop::Str(s) => json!(s),
        Prop::Color3(r, g, b) => json!(["Color3", r, g, b]),
        Prop::UDim(s, o) => json!(["UDim", s, o]),
        Prop::UDim2(xs, xo, ys, yo) => json!(["UDim2", xs, xo, ys, yo]),
        Prop::Vector2(x, y) => json!(["Vector2", x, y]),
        Prop::Enum(t, i) => json!(["Enum", t, i]),
        Prop::ColorSeq(k) => {
            let mut a = vec![json!("ColorSequence")];
            a.extend(k.iter().map(|(t, r, g, b)| json!([t, r, g, b])));
            Value::Array(a)
        }
        Prop::NumberSeq(k) => {
            let mut a = vec![json!("NumberSequence")];
            a.extend(k.iter().map(|(t, v)| json!([t, v])));
            Value::Array(a)
        }
        Prop::Font(f, w, s) => json!(["Font", f, w, s]),
    }
}
