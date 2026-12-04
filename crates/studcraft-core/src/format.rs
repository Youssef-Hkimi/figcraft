//! StudCraft's file format (`.studcraft`). Inside it is the engine's own file (a zip archive with
//! `document.json`, `images/`, `versions/`, `branches/` and `thumbnail.png`, unchanged) plus one
//! small member, [`HEADER_MEMBER`], that names the format and its version, so a later StudCraft can
//! tell which version wrote a file and upgrade it. Files from before (`.figcraft`) are the same
//! archive without the header: they open, and are saved as `.studcraft` from then on.
//! The bridge registers this with the engine (`studcraft_bridge::Bridge::new`). Decision:
//! `docs/decisions.md`, 2026-12-04 (`.studcraft` format).

use serde::Deserialize;

/// The extension of StudCraft files.
pub const EXTENSION: &str = "studcraft";
/// What file dialogs call them.
pub const LABEL: &str = "StudCraft file";
/// The format's name in the header.
pub const FORMAT: &str = "studcraft";
/// The format's version in the header. Raise it when the file changes in a way an older StudCraft
/// can't read, and teach the new one to upgrade files of the older version.
pub const VERSION: u32 = 1;
/// The archive member holding the header.
pub const HEADER_MEMBER: &str = "studcraft.json";
/// The extension files had before StudCraft had its own. Never shown in the interface.
pub const OLD_EXTENSION: &str = "figcraft";

/// The header as written in every saved file: `{"format":"studcraft","version":1}`.
pub fn header() -> String {
    serde_json::json!({ "format": FORMAT, "version": VERSION }).to_string()
}

/// A file's header, as read back.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Header {
    pub format: String,
    pub version: u32,
}

/// The header in `bytes` (the [`HEADER_MEMBER`]'s contents); `None` when it isn't StudCraft's.
pub fn parse_header(bytes: &[u8]) -> Option<Header> {
    serde_json::from_slice::<Header>(bytes).ok().filter(|h| h.format == FORMAT)
}

/// Whether `ext` (no dot, any capitals) is a StudCraft file's extension, old or new.
pub fn is_design_file(ext: &str) -> bool {
    ext.eq_ignore_ascii_case(EXTENSION) || ext.eq_ignore_ascii_case(OLD_EXTENSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_names_the_format_and_its_version() {
        let h = header();
        assert_eq!(h, r#"{"format":"studcraft","version":1}"#);
        assert_eq!(parse_header(h.as_bytes()), Some(Header { format: "studcraft".into(), version: VERSION }));
        assert_eq!(parse_header(br#"{"format":"other","version":1}"#), None);
        assert_eq!(parse_header(b"not json"), None);
    }

    #[test]
    fn old_and_new_files_are_design_files() {
        assert!(is_design_file("studcraft") && is_design_file("StudCraft") && is_design_file("figcraft"));
        assert!(!is_design_file("fig") && !is_design_file("json"));
    }
}
