//! STUDCRAFT: an app built on the engine (StudCraft) gives its native files its own extension and a
//! small header member, so its files are its own and a later version can upgrade them. FigCraft
//! registers nothing: its files and extension stay exactly as they were.

use std::io::Read;
use std::sync::OnceLock;

/// An app's own native file: the extension it saves with and the header written into each file.
#[derive(Debug, Clone)]
pub struct AppFormat {
    /// The extension, without the dot (`studcraft`).
    pub extension: &'static str,
    /// The archive member holding the header (`studcraft.json`).
    pub header_member: &'static str,
    /// The header's bytes (JSON naming the format and its version).
    pub header: String,
}

static APP_FORMAT: OnceLock<AppFormat> = OnceLock::new();

/// Make `format` the native file of this process. The first registration wins; `false` when one
/// was already made (by the same app: the bridge registers on every start).
pub fn register(format: AppFormat) -> bool {
    APP_FORMAT.set(format).is_ok()
}

/// The registered format, if an app registered one.
pub fn registered() -> Option<&'static AppFormat> {
    APP_FORMAT.get()
}

/// The extension new native files get: the app's, else `figcraft`.
pub fn native_extension() -> &'static str {
    registered().map_or("figcraft", |f| f.extension)
}

/// Whether `ext` (no dot, lowercase) names the native file: `figcraft`, or the app's extension.
pub fn is_native_extension(ext: &str) -> bool {
    ext == "figcraft" || registered().is_some_and(|f| f.extension == ext)
}

/// The header member's bytes in the native archive `bytes`, if it has one (at most 64 KiB).
pub fn read_header(bytes: &[u8], member: &str) -> Option<Vec<u8>> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut out = Vec::new();
    zip.by_name(member).ok()?.take(64 * 1024).read_to_end(&mut out).ok()?;
    Some(out)
}
