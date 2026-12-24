//! The list of script SLIDE files found at startup.
//!
//! Ported from `FUN_140095950(map, L"slide")`: every `*.lua` file directly in
//! `<app dir>/scripts/slide` becomes an entry keyed by its file stem, ordered like the
//! original's `std::map<std::wstring, …>` (UTF-16 code unit order).

// Rust guideline compliant 2026-10-09

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::header::{ScriptHeader, parse_header};

/// One script found in the scripts folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// The file stem; the dialog and the Zigzag SLIDE command select scripts by it.
    pub key: String,
    /// The name shown in the dialog's combo box: the header title, or the key without one.
    pub title: String,
    /// The script file.
    pub path: PathBuf,
    /// The parsed header; empty if the file could not be read.
    pub header: ScriptHeader,
}

/// Lists the `*.lua` files directly inside `directory`, sorted by key.
///
/// The extension matches without regard to case, as Windows' `*.lua` pattern does. Two files
/// whose stems are equal (possible only on case-sensitive file systems) keep the first in path
/// order. A file that cannot be read keeps an empty header, as the original's failed stream does.
///
/// # Errors
///
/// Returns the I/O error if `directory` cannot be listed; a missing folder is not an error and gives
/// an empty list, which the dialog reports as "No scripts loaded".
pub fn load_scripts(directory: &Path) -> io::Result<Vec<Script>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let is_lua = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("lua"));
        if is_lua && !entry.file_type()?.is_dir() {
            paths.push(path);
        }
    }
    paths.sort();

    let mut scripts: Vec<Script> = Vec::with_capacity(paths.len());
    for path in paths {
        let Some(key) = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()) else { continue };
        let header = fs::read(&path).map(|source| parse_header(&source)).unwrap_or_default();
        let title = header.title.clone().unwrap_or_else(|| key.clone());
        scripts.push(Script { key, title, path, header });
    }
    scripts.sort_by(|a, b| compare_utf16(&a.key, &b.key));
    scripts.dedup_by(|later, earlier| later.key == earlier.key);
    Ok(scripts)
}

/// Orders two strings by their UTF-16 code units, like `std::wstring::compare`.
fn compare_utf16(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_order_differs_from_utf8_above_the_bmp() {
        // U+FF5E sorts after U+1F600 in UTF-8 order but before it in UTF-16 order.
        assert_eq!(compare_utf16("\u{ff5e}", "\u{1f600}"), Ordering::Greater);
        assert_eq!("\u{ff5e}".cmp("\u{1f600}"), Ordering::Less);
    }
}
