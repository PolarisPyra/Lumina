//! Reads single tags out of the game's XML files without building a document tree.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

// -----------------------------------------------------------------------------
// Fast XML metadata scanners & binary texture helpers
// -----------------------------------------------------------------------------

#[must_use]
pub fn read_xml_prefix(path: &Path, max_bytes: usize) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut buffer = vec![0u8; max_bytes];
    let n = file.read(&mut buffer).ok()?;
    buffer.truncate(n);
    Some(String::from_utf8_lossy(&buffer).into_owned())
}

#[must_use]
pub fn extract_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&close)?;
    Some(xml[start..end].trim())
}

#[must_use]
pub fn extract_nested_tag<'a>(xml: &'a str, outer: &str, inner: &str) -> Option<&'a str> {
    let block = extract_tag(xml, outer)?;
    extract_tag(block, inner)
}

#[must_use]
pub fn unescape_xml(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn parse_trailing_u32(s: &str) -> u32 {
    let digits: String = s.chars().rev().take_while(char::is_ascii_digit).collect();
    let reversed: String = digits.chars().rev().collect();
    reversed.parse::<u32>().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes_xml_entities_in_catalog_strings() {
        assert_eq!(unescape_xml("POPS &amp; ANIME"), "POPS & ANIME");
        assert_eq!(unescape_xml("A &lt;B&gt; &quot;C&quot; &apos;D&apos;"), "A <B> \"C\" 'D'");
        assert_eq!(unescape_xml("plain"), "plain");
    }
}
