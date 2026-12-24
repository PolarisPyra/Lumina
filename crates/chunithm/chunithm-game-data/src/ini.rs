//! The `.ini` reader of the game (`chusanApp.exe:0x103d1d0`).

use std::collections::HashMap;

/// Section of the keys written before any `[section]` line.
const NO_SECTION: &str = "__no_category__";

/// The values of one `.ini` file by section and key.
///
/// The game keeps one map keyed `section_key`, so a section written twice is merged and the last
/// value of a repeated key wins (`0x103ccd0`, `0x103cba0`).
#[derive(Debug, Clone, Default)]
pub struct IniFile {
    values: HashMap<String, String>,
}

impl IniFile {
    /// Reads the file text. Sections and keys are ASCII, so the text needs no exact decoding.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut values = HashMap::new();
        let mut section = NO_SECTION;
        for line in text.split(['\n', '\r']) {
            let line = line.split('#').next().unwrap_or_default().trim_matches(BLANKS);
            if let Some(name) = line.strip_prefix('[').and_then(|rest| rest.strip_suffix(']')) {
                section = name;
            } else if let Some((left, right)) = line.split_once('=') {
                let key = left.split(' ').next().unwrap_or_default();
                values.insert(joined_key(section, key), right.trim_start_matches(BLANKS).to_owned());
            }
        }
        Self { values }
    }

    /// The text of a key; `None` when the file does not have it.
    #[must_use]
    pub fn text(&self, section: &str, key: &str) -> Option<&str> {
        self.values.get(&joined_key(section, key)).map(String::as_str)
    }

    /// A whole number, read like `strtol`: text after the digits is ignored.
    #[must_use]
    pub fn integer(&self, section: &str, key: &str) -> Option<i32> {
        longest_number(self.text(section, key)?, |digits| digits.parse().ok())
    }

    /// A decimal number, read like `strtof`: text after the number is ignored.
    #[must_use]
    pub fn decimal(&self, section: &str, key: &str) -> Option<f32> {
        longest_number(self.text(section, key)?, |digits| digits.parse().ok())
    }
}

/// The characters the game trims around lines and values.
const BLANKS: [char; 2] = [' ', '\t'];

fn joined_key(section: &str, key: &str) -> String {
    format!("{section}_{key}")
}

/// The number at the start of `text`: the longest leading part `parse` accepts.
fn longest_number<T>(text: &str, parse: impl Fn(&str) -> Option<T>) -> Option<T> {
    let text = text.trim_start();
    let end = text.find(|c: char| !(c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'))).unwrap_or(text.len());
    (1..=end).rev().find_map(|length| parse(&text[..length]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_sections_merge_and_the_last_value_wins() {
        let ini = IniFile::parse(b"[MINE]\r\nIN = -2.1\r\nOUT = 1.0\r\n[KEEP]\r\nOUT = 9\r\n[MINE]\r\nOUT = 3.5\r\n");
        assert_eq!(ini.decimal("MINE", "IN"), Some(-2.1));
        assert_eq!(ini.decimal("MINE", "OUT"), Some(3.5));
        assert_eq!(ini.decimal("KEEP", "OUT"), Some(9.0));
    }

    #[test]
    fn comments_blanks_and_trailing_text_are_ignored() {
        let ini = IniFile::parse(b"A = 1\n [S] # note\n\tKEY extra=\t 12abc # 13\n#B = 2\nHALF=0.5frames\n");
        assert_eq!(ini.integer(NO_SECTION, "A"), Some(1));
        assert_eq!(ini.integer("S", "KEY"), Some(12));
        assert_eq!(ini.integer("S", "B"), None);
        assert_eq!(ini.decimal("S", "HALF"), Some(0.5));
    }
}
