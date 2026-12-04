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

/// `text` with the frontmatter line `key: value` set (replaced where it is, else added at the end
/// of the frontmatter). The body and the other lines stay as they are, line endings included.
pub fn with_field(text: &str, key: &str, value: &str) -> Result<String, String> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<&str> = text.split(newline).collect();
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        return Err("the file has no frontmatter (it must start with ---)".into());
    }
    let end = lines.iter().skip(1).position(|l| l.trim_end() == "---").map(|i| i + 1).ok_or("the frontmatter never ends (no closing ---)")?;
    let line = format!("{key}: {value}");
    let is_key = |l: &&str| l.split_once(':').is_some_and(|(k, _)| k.trim() == key);
    match lines[1..end].iter().position(is_key) {
        Some(i) => lines[i + 1] = &line,
        None => lines.insert(end, &line),
    }
    Ok(lines.join(newline))
}

#[cfg(test)]
mod with_field_tests {
    use super::*;

    #[test]
    fn a_field_is_replaced_in_place_or_added_and_the_rest_stays() {
        let text = "---\r\nname: a\r\nenabled: true\r\n---\r\nBody with enabled: true\r\n";
        let off = with_field(text, "enabled", "false").unwrap();
        assert_eq!(off, "---\r\nname: a\r\nenabled: false\r\n---\r\nBody with enabled: true\r\n");
        let added = with_field("---\nname: a\n---\nBody\n", "enabled", "false").unwrap();
        assert_eq!(added, "---\nname: a\nenabled: false\n---\nBody\n");
        assert!(split(&added).unwrap().0.contains(&("enabled".into(), Value::Bool(false))));
        assert!(with_field("no frontmatter", "enabled", "true").is_err());
        assert!(with_field("---\nname: a\n", "enabled", "true").is_err());
    }
}
