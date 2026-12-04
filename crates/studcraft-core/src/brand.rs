//! StudCraft's wording for engine text people see. The engine was written as FigCraft and its
//! messages, menu labels and refusals say so; StudCraft shows them with its own name and file type.
//!
//! Only for text the engine wrote (an error, a label, a reason), never for a person's own content
//! (layer names, text in a design): that is theirs and stays as it is.

/// Names of FigCraft's own tools, said the way a StudCraft user would understand them.
const SAYINGS: [(&str, &str); 2] = [("figcraft-cli", "the command line"), ("figcraft-server", "StudCraft's server")];

/// `s` in StudCraft's words: FigCraft's name becomes StudCraft (same capitals), `.figcraft`
/// becomes `.studcraft`, and FigCraft's command line and server are named plainly.
pub fn text(s: &str) -> String {
    if !s.to_ascii_lowercase().contains("figcraft") {
        return s.to_owned();
    }
    let mut out = s.to_owned();
    for (from, to) in SAYINGS {
        out = out.replace(from, to);
    }
    renamed(&out)
}

/// Every `figcraft`, in any capitals, as `studcraft` in the same style: `FIGCRAFT`, `FigCraft` /
/// `Figcraft` (a capital first: `StudCraft`) or `figcraft`.
fn renamed(s: &str) -> String {
    const OLD: &str = "figcraft";
    let lower = s.to_ascii_lowercase();
    let mut out = String::with_capacity(s.len());
    let mut at = 0;
    while let Some(found) = lower.get(at..).and_then(|rest| rest.find(OLD)) {
        let start = at + found;
        let end = start + OLD.len();
        out.push_str(s.get(at..start).unwrap_or_default());
        let word = s.get(start..end).unwrap_or_default();
        out.push_str(if word.chars().all(|c| c.is_ascii_uppercase()) {
            "STUDCRAFT"
        } else if word.starts_with(|c: char| c.is_ascii_uppercase()) {
            "StudCraft"
        } else {
            "studcraft"
        });
        at = end;
    }
    out.push_str(s.get(at..).unwrap_or_default());
    out
}

#[cfg(test)]
mod tests {
    use super::text;

    #[test]
    fn engine_text_says_studcraft() {
        assert_eq!(text("About FigCraft"), "About StudCraft");
        assert_eq!(text("the capture isn't an image FigCraft can read"), "the capture isn't an image StudCraft can read");
        assert_eq!(text("FigCraft's icons folder"), "StudCraft's icons folder");
        assert_eq!(text("save as .figcraft there"), "save as .studcraft there");
        assert_eq!(text("Open a .FIGCRAFT file"), "Open a .STUDCRAFT file");
        assert_eq!(text("another app or figcraft-cli wrote to it"), "another app or the command line wrote to it");
        assert_eq!(text("join a file on a FigCraft server first"), "join a file on a StudCraft server first");
    }

    #[test]
    fn other_text_is_left_alone() {
        for s in ["", "Frame 1", "Copy as PNG", "Größe ändern ✓", "craft"] {
            assert_eq!(text(s), s);
        }
        // Multi-byte text around the name keeps its characters.
        assert_eq!(text("« FigCraft » é"), "« StudCraft » é");
    }
}
