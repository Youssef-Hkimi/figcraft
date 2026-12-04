//! The export tree as a self-contained Luau build script: run it in Studio's command bar, through
//! the Roblox Studio MCP `execute_luau`, or from a plugin. It replaces `StarterGui.<gui name>` and
//! touches nothing else. Each property is set under `pcall`, so a property an older Studio build
//! doesn't know is reported with `warn` instead of stopping the build.

use std::fmt::Write as _;

use crate::tree::{Inst, Prop};

/// The Luau build script for `gui` (a ScreenGui), with `header` lines as `--` comments on top.
pub fn script(gui: &Inst, header: &[String]) -> String {
    let mut out = String::new();
    for line in header {
        let _ = writeln!(out, "-- {}", one_line(line));
    }
    out.push_str(
        "local StarterGui = game:GetService(\"StarterGui\")\n\
         local skipped = 0\n\
         local function make(class, parent, props)\n\
         \tlocal inst = Instance.new(class)\n\
         \tfor key, value in props do\n\
         \t\tlocal ok = pcall(function() inst[key] = value end)\n\
         \t\tif not ok then\n\
         \t\t\tskipped += 1\n\
         \t\t\twarn((\"StudCraft: %s.%s was not set\"):format(class, key))\n\
         \t\tend\n\
         \tend\n\
         \tinst.Parent = parent\n\
         \treturn inst\n\
         end\n\
         local n = {}\n",
    );
    let mut next = 0usize;
    emit(gui, "nil", &mut next, &mut out);
    let _ = writeln!(out, "local old = StarterGui:FindFirstChild({})", lit(&gui.name));
    out.push_str("if old then old:Destroy() end\nn[1].Parent = StarterGui\n");
    let _ = writeln!(out, "return (\"built %s (%d objects, %d properties skipped)\"):format({}, #n, skipped)", lit(&gui.name));
    out
}

/// Writes `inst` as `n[k] = make(...)` and its children after it. Locals are capped at 200 per
/// function in Luau, so every instance goes in the table `n`.
fn emit(inst: &Inst, parent: &str, next: &mut usize, out: &mut String) {
    *next += 1;
    let me = *next;
    let mut props = format!("Name = {}", lit(&inst.name));
    for (k, v) in &inst.props {
        let _ = write!(props, ", {k} = {}", value(v));
    }
    let _ = writeln!(out, "n[{me}] = make({}, {parent}, {{{props}}})", lit(inst.class));
    let here = format!("n[{me}]");
    for c in &inst.children {
        emit(c, &here, next, out);
    }
}

/// A Luau expression for one property value.
pub fn value(v: &Prop) -> String {
    match v {
        Prop::Bool(b) => b.to_string(),
        Prop::Num(x) => num(*x),
        Prop::Str(s) => lit(s),
        Prop::Color3(r, g, b) => format!("Color3.new({}, {}, {})", num(*r), num(*g), num(*b)),
        Prop::UDim(s, o) => format!("UDim.new({}, {})", num(*s), num(*o)),
        Prop::UDim2(xs, xo, ys, yo) => format!("UDim2.new({}, {}, {}, {})", num(*xs), num(*xo), num(*ys), num(*yo)),
        Prop::Vector2(x, y) => format!("Vector2.new({}, {})", num(*x), num(*y)),
        Prop::Enum(t, i) => format!("Enum.{t}.{i}"),
        Prop::ColorSeq(k) => {
            let keys: Vec<String> = k
                .iter()
                .map(|(t, r, g, b)| format!("ColorSequenceKeypoint.new({}, Color3.new({}, {}, {}))", num(*t), num(*r), num(*g), num(*b)))
                .collect();
            format!("ColorSequence.new({{{}}})", keys.join(", "))
        }
        Prop::NumberSeq(k) => {
            let keys: Vec<String> = k.iter().map(|(t, v)| format!("NumberSequenceKeypoint.new({}, {})", num(*t), num(*v))).collect();
            format!("NumberSequence.new({{{}}})", keys.join(", "))
        }
        Prop::Font(family, weight, style) => {
            format!("Font.new({}, Enum.FontWeight.{weight}, Enum.FontStyle.{style})", lit(&format!("rbxasset://fonts/families/{family}.json")))
        }
    }
}

/// A number as Luau source: integers without a fraction, others with up to 4 decimals.
pub fn num(x: f64) -> String {
    if !x.is_finite() {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return format!("{x:.0}");
    }
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

/// A Luau string literal: quotes, backslashes and control characters escaped.
pub fn lit(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                let _ = write!(out, "\\{}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn one_line(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}
