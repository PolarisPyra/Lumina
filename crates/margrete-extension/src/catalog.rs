//! The extensions found in the extension folder (`FUN_1400ed840`).

// Rust guideline compliant 2026-10-09

use std::cmp::Ordering;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Extension of the description file that makes a folder entry an extension.
const INFO_EXTENSION: &str = "ini";

/// Extension of the Lua file next to the description, in place of Margrete's `dll`.
pub const SCRIPT_EXTENSION: &str = "lua";

/// Byte order mark of a UTF-16 little-endian file, which is how Margrete's sample is saved.
const UTF16_LE_BOM: [u8; 2] = [0xff, 0xfe];

/// Byte order mark of a UTF-8 file.
const UTF8_BOM: [u8; 3] = [0xef, 0xbb, 0xbf];

/// An extension: a description file and the Lua file with the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionInfo {
    /// File name without extension; what Settings > `Plugins` stores and the dialog lists.
    pub name: String,
    /// `title` of the description; the menu falls back to it without a command name.
    pub title: String,
    /// `dev` of the description.
    pub developer: String,
    /// `desc` of the description, with each `\n` turned into a line break.
    pub description: String,
    /// The Lua file to load.
    pub script: PathBuf,
}

/// Lists the extensions in `dir`, reading their descriptions in the `language` section.
///
/// Every `*.ini` file is one extension, whether or not its Lua file exists; loading tells.
/// A missing section or key reads as an empty text, as `GetPrivateProfileStringW` gives. The
/// extensions come sorted by name ignoring ASCII case, the order an NTFS folder lists them
/// in, where Margrete takes the folder order.
///
/// A missing folder holds no extensions.
///
/// # Errors
///
/// Returns the error of listing `dir` when it exists but cannot be read.
pub fn scan(dir: &Path, language: &str) -> io::Result<Vec<ExtensionInfo>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry?.path();
        let is_info = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case(INFO_EXTENSION));
        let Some(name) = path.file_stem().and_then(|stem| stem.to_str()) else { continue };
        if !is_info || !path.is_file() {
            continue;
        }
        // An unreadable description reads as empty texts, like a missing one in Margrete.
        let text = fs::read(&path).map(|bytes| decode(&bytes)).unwrap_or_default();
        let value = |key| profile_value(&text, language, key).unwrap_or_default();
        found.push(ExtensionInfo {
            name: name.to_owned(),
            title: value("title"),
            developer: value("dev"),
            description: value("desc").replace("\\n", "\n"),
            script: path.with_extension(SCRIPT_EXTENSION),
        });
    }
    found.sort_by(|a, b| compare_names(&a.name, &b.name));
    Ok(found)
}

/// Orders names by their ASCII-uppercase bytes, then exactly.
fn compare_names(a: &str, b: &str) -> Ordering {
    a.bytes().map(|byte| byte.to_ascii_uppercase()).cmp(b.bytes().map(|byte| byte.to_ascii_uppercase())).then_with(|| a.cmp(b))
}

/// Decodes a description: UTF-16 with its byte order mark, otherwise UTF-8.
///
/// Margrete reads a file without the UTF-16 mark in the ANSI code page; the port takes UTF-8.
fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&UTF16_LE_BOM) {
        let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|&pair| u16::from_le_bytes(pair)).collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes.strip_prefix(&UTF8_BOM).unwrap_or(bytes)).into_owned()
}

/// The first value of `key` in `section`, like `GetPrivateProfileStringW`.
///
/// Section and key names ignore ASCII case, the value is trimmed, and one pair of matching
/// quotes around it is removed.
fn profile_value(text: &str, section: &str, key: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|rest| rest.split_once(']')).map(|(name, _)| name) {
            inside = name.trim().eq_ignore_ascii_case(section);
            continue;
        }
        let Some((name, value)) = line.split_once('=') else { continue };
        if inside && name.trim().eq_ignore_ascii_case(key) {
            let value = value.trim();
            let unquoted = ['"', '\'']
                .iter()
                .find_map(|&quote| value.strip_prefix(quote).and_then(|rest| rest.strip_suffix(quote)))
                .unwrap_or(value);
            return Some(unquoted.to_owned());
        }
    }
    None
}

/// The names in a Settings > `Plugins` list, where each name ends with `;` (`FUN_1400bf290`).
///
/// # Examples
///
/// ```
/// use margrete_extension::enabled_names;
///
/// assert_eq!(enabled_names("Sample;Other;").collect::<Vec<_>>(), ["Sample", "Other"]);
/// ```
pub fn enabled_names(list: &str) -> impl Iterator<Item = &str> {
    list.split(';').filter(|name| !name.is_empty())
}

/// Writes `names` as a Settings > `Plugins` list (`FUN_1400be0b0`).
///
/// # Examples
///
/// ```
/// use margrete_extension::enabled_list;
///
/// assert_eq!(enabled_list(["Sample", "Other"]), "Sample;Other;");
/// ```
pub fn enabled_list<'a>(names: impl IntoIterator<Item = &'a str>) -> String {
    names.into_iter().flat_map(|name| [name, ";"]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str =
        "[ja_JP]\ntitle=Sample\ndesc=サンプル\n\n[en_US]\nTitle = Sample \nDESC=First\\nSecond\ndev=\"someone\"\n";

    #[test]
    fn values_come_from_the_language_section() {
        assert_eq!(profile_value(SAMPLE, "en_US", "title").as_deref(), Some("Sample"));
        assert_eq!(profile_value(SAMPLE, "EN_us", "desc").as_deref(), Some("First\\nSecond"));
        assert_eq!(profile_value(SAMPLE, "en_US", "dev").as_deref(), Some("someone"));
        assert_eq!(profile_value(SAMPLE, "ja_JP", "desc").as_deref(), Some("サンプル"));
        assert_eq!(profile_value(SAMPLE, "fr_FR", "title"), None);
    }

    #[test]
    fn utf16_descriptions_are_decoded() {
        let mut bytes = UTF16_LE_BOM.to_vec();
        bytes.extend("[en_US]\r\ntitle=Wide\r\n".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(profile_value(&decode(&bytes), "en_US", "title").as_deref(), Some("Wide"));
        assert_eq!(decode(b"\xef\xbb\xbfplain"), "plain");
    }

    #[test]
    fn names_sort_like_ntfs() {
        let mut names = ["b", "A_", "a", "B"];
        names.sort_by(|a, b| compare_names(a, b));
        assert_eq!(names, ["a", "A_", "B", "b"]);
    }
}
