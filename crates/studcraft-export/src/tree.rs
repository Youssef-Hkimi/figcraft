//! The neutral export tree: Roblox instances with typed property values. The converter builds it;
//! the Luau and JSON writers only print it, so both outputs always describe the same GUI.

/// One property value, typed the way Roblox types it.
#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Bool(bool),
    Num(f64),
    Str(String),
    /// Red, green, blue in 0..=1.
    Color3(f64, f64, f64),
    /// Scale, offset.
    UDim(f64, f64),
    /// X scale, X offset, Y scale, Y offset.
    UDim2(f64, f64, f64, f64),
    Vector2(f64, f64),
    /// `Enum.<type>.<item>`.
    Enum(&'static str, &'static str),
    /// Keypoints `(time, r, g, b)`, times from 0 to 1.
    ColorSeq(Vec<(f64, f64, f64, f64)>),
    /// Keypoints `(time, value)`, times from 0 to 1.
    NumberSeq(Vec<(f64, f64)>),
    /// A font face: family asset name (`rbxasset://fonts/families/<family>.json`), weight, style.
    Font(String, &'static str, &'static str),
}

/// One Roblox instance: its class, name, properties in the order they are set, and children.
#[derive(Clone, Debug, PartialEq)]
pub struct Inst {
    pub class: &'static str,
    pub name: String,
    pub props: Vec<(&'static str, Prop)>,
    pub children: Vec<Inst>,
}

impl Inst {
    pub fn new(class: &'static str, name: impl Into<String>) -> Self {
        Self { class, name: name.into(), props: Vec::new(), children: Vec::new() }
    }

    /// Set (or replace) a property.
    pub fn set(&mut self, key: &'static str, value: Prop) -> &mut Self {
        match self.props.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = value,
            None => self.props.push((key, value)),
        }
        self
    }

    pub fn get(&self, key: &str) -> Option<&Prop> {
        self.props.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    pub fn child(&self, name: &str) -> Option<&Inst> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn child_of_class(&self, class: &str) -> Option<&Inst> {
        self.children.iter().find(|c| c.class == class)
    }

    /// This instance and all its descendants, parents before children.
    pub fn walk(&self) -> Vec<&Inst> {
        let mut out = vec![self];
        let mut i = 0;
        while i < out.len() {
            let n = out[i];
            out.extend(n.children.iter());
            i += 1;
        }
        out
    }
}
