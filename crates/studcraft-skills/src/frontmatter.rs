//! The frontmatter block at the top of a skill or rule file: a small YAML subset.
//!
//! ```text
//! ---
//! name: example-skill
//! description: What it is for, in one line
//! kind: skill
//! applies_to: [gui, shop]
//! version: 1
//! enabled: true
//! ---
//! The text.
//! ```
//!
//! Values are strings, `true`/`false`, or lists (`[a, b]` or `- a` lines under an empty key).

/// One frontmatter value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Bool(bool),
    List(Vec<String>),
}

/// Frontmatter fields as `(key, value)`, in file order.
pub type Fields = Vec<(String, Value)>;

/// Splits `text` into its frontmatter fields and the body after the block.
pub fn split(text: &str) -> Result<(Fields, &str), String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n');
    if lines.next().map(str::trim_end) != Some("---") {
        return Err("no frontmatter: the file must start with a `---` line".into());
    }
    let mut offset = text.find('\n').map_or(text.len(), |i| i + 1);
    let mut fields: Fields = Vec::new();
    for line in lines {
        offset += line.len();
        let trimmed = line.trim_end();
        if trimmed == "---" {
            let body = text.get(offset..).unwrap_or_default();
            return Ok((fields, body));
        }
        if trimmed.trim().is_empty() || trimmed.trim_start().starts_with('#') {
            continue;
        }
        if let Some(item) = trimmed.trim_start().strip_prefix("- ") {
            match fields.last_mut() {
                Some((_, Value::List(items))) => items.push(unquote(item)),
                _ => return Err(format!("list item `{}` has no key above it", item.trim())),
            }
            continue;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            return Err(format!("`{}` is not `key: value`", trimmed.trim()));
        };
        let key = key.trim();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!("bad key `{key}`"));
        }
        if fields.iter().any(|(k, _)| k == key) {
            return Err(format!("`{key}` is given twice"));
        }
        fields.push((key.to_string(), parse_value(value.trim())));
    }
    Err("frontmatter is not closed with a `---` line".into())
}

fn parse_value(v: &str) -> Value {
    match v {
        "" => Value::List(Vec::new()),
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => match v.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            Some(inner) => Value::List(inner.split(',').map(unquote).filter(|s| !s.is_empty()).collect()),
            None => Value::Str(unquote(v)),
        },
    }
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let inner = s.strip_prefix('"').and_then(|r| r.strip_suffix('"')).or_else(|| s.strip_prefix('\'').and_then(|r| r.strip_suffix('\'')));
    inner.unwrap_or(s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_and_body() {
        let (f, body) = split("---\nname: a\napplies_to: [gui, \"hud\"]\nenabled: false\n---\nHello\n").unwrap();
        assert!(f.contains(&("name".into(), Value::Str("a".into()))));
        assert!(f.contains(&("applies_to".into(), Value::List(vec!["gui".into(), "hud".into()]))));
        assert!(f.contains(&("enabled".into(), Value::Bool(false))));
        assert_eq!(body, "Hello\n");
    }

    #[test]
    fn reads_block_lists_and_crlf() {
        let (f, body) = split("---\r\napplies_to:\r\n  - gui\r\n  - shop\r\n---\r\nBody").unwrap();
        assert!(f.contains(&("applies_to".into(), Value::List(vec!["gui".into(), "shop".into()]))));
        assert_eq!(body, "Body");
    }

    #[test]
    fn refuses_malformed_blocks() {
        for bad in ["no block\n", "---\nname: a\n", "---\njust words\n---\n", "---\na: 1\na: 2\n---\n", "---\n- x\n---\n"] {
            assert!(split(bad).is_err(), "accepted {bad:?}");
        }
    }
}
