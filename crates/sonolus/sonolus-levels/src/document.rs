//! Lossless JSON values for level documents.
//!
//! Level data is JSON, but a general JSON library normalizes what it reads: numbers become
//! `f64` and are written back in their shortest form, objects may be reordered, and string
//! escapes are rewritten. A level written by another editor then changes on every save even
//! when nothing was edited. This module keeps the source text of every number and string and
//! the order of every object, so [`Value::write`] reproduces compact input byte for byte.
//!
//! Numbers keep their literal ([`Number::literal`]) and are parsed to `f64` on demand.
//! Strings keep their escaped source ([`Text::raw`]) and are decoded on demand. Values set
//! from Rust are written in the shortest form that round-trips.
//!
//! Whitespace between tokens is not kept: output is always compact JSON.

// Rust guideline compliant 2026-10-09

use std::borrow::Cow;
use std::fmt::Write as _;

use crate::error::ParseError;

/// The first character JSON strings may hold unescaped, as a character and as a byte.
const FIRST_UNESCAPED_CHARACTER: u32 = 0x20;
const FIRST_UNESCAPED_BYTE: u8 = 0x20;
/// The characters of the escapes `\b` and `\f`.
const BACKSPACE: char = '\u{8}';
const FORM_FEED: char = '\u{c}';
/// Digits of a `\uXXXX` escape, and their base.
const UNICODE_ESCAPE_DIGITS: usize = 4;
const HEXADECIMAL: u32 = 16;

/// UTF-16 surrogate pairs, which escapes write characters outside the basic plane with.
mod surrogate {
    /// The high surrogates run up to `LOW_START`, the low ones up to `END`.
    pub const HIGH_START: u32 = 0xD800;
    pub const LOW_START: u32 = 0xDC00;
    pub const END: u32 = 0xE000;
    /// Bits of the character each surrogate holds.
    pub const PAYLOAD_BITS: u32 = 10;
    pub const PAYLOAD_MASK: u32 = 0x3FF;
    /// The first character outside the basic plane.
    pub const FIRST_CHARACTER: u32 = 0x10000;
}

/// A JSON number kept as its source literal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Number(Box<str>);

impl Number {
    /// The number for `value`, written in its shortest round-trip form.
    ///
    /// Non-finite values have no JSON form and are written as `0`.
    #[must_use]
    pub fn new(value: f64) -> Self {
        if !value.is_finite() {
            return Self("0".into());
        }
        // Normalize -0 so a cleared field does not write "-0".
        let value = if value == 0.0 { 0.0 } else { value };
        Self(format!("{value}").into())
    }

    /// The literal as it appears in the document.
    #[must_use]
    pub fn literal(&self) -> &str {
        &self.0
    }

    /// The value of the literal.
    #[must_use]
    pub fn get(&self) -> f64 {
        self.0.parse().unwrap_or(0.0)
    }
}

/// A JSON string kept as its escaped source text, without the quotes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Text(Box<str>);

impl Text {
    /// The string for `text`, escaped as JSON requires.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let mut raw = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '"' => raw.push_str("\\\""),
                '\\' => raw.push_str("\\\\"),
                '\n' => raw.push_str("\\n"),
                '\r' => raw.push_str("\\r"),
                '\t' => raw.push_str("\\t"),
                c if u32::from(c) < FIRST_UNESCAPED_CHARACTER => {
                    let _ = write!(raw, "\\u{:04x}", u32::from(c));
                }
                c => raw.push(c),
            }
        }
        Self(raw.into())
    }

    /// The escaped source text, without the quotes.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.0
    }

    /// The decoded text.
    #[must_use]
    pub fn text(&self) -> Cow<'_, str> {
        if !self.0.contains('\\') {
            return Cow::Borrowed(&self.0);
        }
        let mut out = String::with_capacity(self.0.len());
        let mut chars = self.0.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('b') => out.push(BACKSPACE),
                Some('f') => out.push(FORM_FEED),
                Some('u') => {
                    let unit = hex4(&mut chars);
                    let code = if (surrogate::HIGH_START..surrogate::LOW_START).contains(&unit) {
                        // A high surrogate; the parser checked a low one follows.
                        let _ = chars.next();
                        let _ = chars.next();
                        let low = hex4(&mut chars);
                        surrogate::FIRST_CHARACTER + ((unit - surrogate::HIGH_START) << surrogate::PAYLOAD_BITS) + (low.wrapping_sub(surrogate::LOW_START) & surrogate::PAYLOAD_MASK)
                    } else {
                        unit
                    };
                    out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));
                }
                Some(other) => out.push(other),
                None => {}
            }
        }
        Cow::Owned(out)
    }
}

fn hex4(chars: &mut std::str::Chars<'_>) -> u32 {
    (0..UNICODE_ESCAPE_DIGITS).fold(0, |accumulated, _| {
        accumulated * HEXADECIMAL + chars.next().and_then(|c| c.to_digit(HEXADECIMAL)).unwrap_or(0)
    })
}

/// A JSON object whose members keep their document order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Object(Vec<(Text, Value)>);

impl Object {
    /// An empty object.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// The value of member `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.iter().find(|(k, _)| k.text() == key).map(|(_, v)| v)
    }

    /// The value of member `key`, mutably.
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.0
            .iter_mut()
            .find(|(k, _)| k.text() == key)
            .map(|(_, v)| v)
    }

    /// Sets member `key`, in place when present and appended otherwise.
    pub fn insert(&mut self, key: &str, value: Value) {
        match self.get_mut(key) {
            Some(slot) => *slot = value,
            None => self.0.push((Text::new(key), value)),
        }
    }

    /// Removes member `key` and returns its value.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        let index = self.0.iter().position(|(k, _)| k.text() == key)?;
        Some(self.0.remove(index).1)
    }

    /// The members in document order.
    pub fn iter(&self) -> impl Iterator<Item = (&Text, &Value)> {
        self.0.iter().map(|(k, v)| (k, v))
    }

    /// The number of members.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Writes the object as compact JSON.
    pub fn write(&self, out: &mut String) {
        out.push('{');
        for (i, (key, value)) in self.0.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(key.raw());
            out.push_str("\":");
            value.write(out);
        }
        out.push('}');
    }

    /// Whether the object has no members.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A JSON value that keeps its source form.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// `null`.
    Null,
    /// `true` or `false`.
    Bool(bool),
    /// A number literal.
    Number(Number),
    /// A string.
    String(Text),
    /// An array.
    Array(Vec<Self>),
    /// An object.
    Object(Object),
}

impl Value {
    /// Parses a complete JSON text.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] when `text` is not one JSON value, optionally surrounded by
    /// whitespace.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let mut parser = Parser {
            bytes: text.as_bytes(),
            text,
            at: 0,
        };
        parser.skip_space();
        let value = parser.value(0)?;
        parser.skip_space();
        if parser.at != parser.bytes.len() {
            return Err(ParseError::new(parser.at, "end of input"));
        }
        Ok(value)
    }

    /// Writes the value as compact JSON.
    pub fn write(&self, out: &mut String) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Number(n) => out.push_str(n.literal()),
            Self::String(s) => {
                out.push('"');
                out.push_str(s.raw());
                out.push('"');
            }
            Self::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Self::Object(object) => object.write(out),
        }
    }

    /// The value as compact JSON text.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// The numeric value, for a number.
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(n.get()),
            Self::Bool(b) => Some(f64::from(u8::from(*b))),
            _ => None,
        }
    }

    /// The decoded text, for a string.
    #[must_use]
    pub fn as_str(&self) -> Option<Cow<'_, str>> {
        match self {
            Self::String(s) => Some(s.text()),
            _ => None,
        }
    }

    /// The members, for an object.
    #[must_use]
    pub const fn as_object(&self) -> Option<&Object> {
        match self {
            Self::Object(o) => Some(o),
            _ => None,
        }
    }

    /// The members, for an object, mutably.
    pub const fn as_object_mut(&mut self) -> Option<&mut Object> {
        match self {
            Self::Object(o) => Some(o),
            _ => None,
        }
    }

    /// The items, for an array.
    #[must_use]
    pub fn as_array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(a) => Some(a),
            _ => None,
        }
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Self::Number(Number::new(value))
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::String(Text::new(text))
    }
}

/// Deepest nesting accepted; level data nests four levels deep.
///
/// Bounds recursion so hostile input cannot overflow the stack.
const MAX_DEPTH: usize = 128;

struct Parser<'a> {
    bytes: &'a [u8],
    text: &'a str,
    at: usize,
}

impl Parser<'_> {
    fn skip_space(&mut self) {
        while let Some(b' ' | b'\n' | b'\r' | b'\t') = self.bytes.get(self.at) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8, reason: &'static str) -> Result<(), ParseError> {
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(ParseError::new(self.at, reason))
        }
    }

    fn keyword(&mut self, word: &str, value: Value) -> Result<Value, ParseError> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(value)
        } else {
            Err(ParseError::new(self.at, "a value"))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, ParseError> {
        if depth > MAX_DEPTH {
            return Err(ParseError::new(self.at, "shallower nesting"));
        }
        match self.bytes.get(self.at) {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b't') => self.keyword("true", Value::Bool(true)),
            Some(b'f') => self.keyword("false", Value::Bool(false)),
            Some(b'n') => self.keyword("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(ParseError::new(self.at, "a value")),
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.at += 1;
        let mut members = Vec::new();
        self.skip_space();
        if self.bytes.get(self.at) == Some(&b'}') {
            self.at += 1;
            return Ok(Value::Object(Object(members)));
        }
        loop {
            self.skip_space();
            if self.bytes.get(self.at) != Some(&b'"') {
                return Err(ParseError::new(self.at, "a member name"));
            }
            let key = self.string()?;
            self.skip_space();
            self.eat(b':', "':'")?;
            self.skip_space();
            let value = self.value(depth + 1)?;
            members.push((key, value));
            self.skip_space();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(Object(members)));
                }
                _ => return Err(ParseError::new(self.at, "',' or '}'")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, ParseError> {
        self.at += 1;
        let mut items = Vec::new();
        self.skip_space();
        if self.bytes.get(self.at) == Some(&b']') {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_space();
            items.push(self.value(depth + 1)?);
            self.skip_space();
            match self.bytes.get(self.at) {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(ParseError::new(self.at, "',' or ']'")),
            }
        }
    }

    fn string(&mut self) -> Result<Text, ParseError> {
        self.at += 1;
        let start = self.at;
        loop {
            match self.bytes.get(self.at) {
                None => return Err(ParseError::new(self.at, "a closing quote")),
                Some(b'"') => break,
                Some(b'\\') => {
                    self.at += 1;
                    match self.bytes.get(self.at) {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                            self.at += 1;
                        }
                        Some(b'u') => {
                            let unit = self.unicode_escape()?;
                            if (surrogate::HIGH_START..surrogate::LOW_START).contains(&unit) {
                                if !self.bytes[self.at..].starts_with(b"\\u") {
                                    return Err(ParseError::new(self.at, "a low surrogate"));
                                }
                                self.at += 1;
                                let low = self.unicode_escape()?;
                                if !(surrogate::LOW_START..surrogate::END).contains(&low) {
                                    return Err(ParseError::new(self.at, "a low surrogate"));
                                }
                            }
                        }
                        _ => return Err(ParseError::new(self.at, "an escape")),
                    }
                }
                Some(&b) if b < FIRST_UNESCAPED_BYTE => {
                    return Err(ParseError::new(self.at, "no control characters"));
                }
                Some(_) => self.at += 1,
            }
        }
        let raw = &self.text[start..self.at];
        self.at += 1;
        Ok(Text(raw.into()))
    }

    /// Reads `uXXXX` after a backslash; `at` is on the `u`.
    fn unicode_escape(&mut self) -> Result<u32, ParseError> {
        self.at += 1;
        let digits = self
            .bytes
            .get(self.at..self.at + UNICODE_ESCAPE_DIGITS)
            .ok_or(ParseError::new(self.at, "four hex digits"))?;
        let mut unit = 0;
        for &d in digits {
            let digit = char::from(d)
                .to_digit(HEXADECIMAL)
                .ok_or(ParseError::new(self.at, "four hex digits"))?;
            unit = unit * HEXADECIMAL + digit;
        }
        self.at += UNICODE_ESCAPE_DIGITS;
        Ok(unit)
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_digit) {
            self.at += 1;
        }
        self.at - start
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.at;
        if self.bytes[self.at] == b'-' {
            self.at += 1;
        }
        match self.bytes.get(self.at) {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(ParseError::new(self.at, "a digit")),
        }
        if self.bytes.get(self.at) == Some(&b'.') {
            self.at += 1;
            if self.digits() == 0 {
                return Err(ParseError::new(self.at, "a fraction digit"));
            }
        }
        if let Some(b'e' | b'E') = self.bytes.get(self.at) {
            self.at += 1;
            if let Some(b'+' | b'-') = self.bytes.get(self.at) {
                self.at += 1;
            }
            if self.digits() == 0 {
                return Err(ParseError::new(self.at, "an exponent digit"));
            }
        }
        Ok(Value::Number(Number(self.text[start..self.at].into())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(text: &str) -> String {
        Value::parse(text).expect("valid JSON").to_json()
    }

    #[test]
    fn keeps_number_literals() {
        let text = r"[-0.09999999999999964,0.1124897367,-0.222,1E+2,0,-0,1.50]";
        assert_eq!(round_trip(text), text);
    }

    #[test]
    fn keeps_member_order_and_escapes() {
        let text = r#"{"z":1,"a":"\u00e9\/\"x\"","m":{"b":[true,false,null],"a":{}}}"#;
        assert_eq!(round_trip(text), text);
    }

    #[test]
    fn drops_whitespace() {
        assert_eq!(round_trip(" { \"a\" : [ 1 , 2 ] } \n"), r#"{"a":[1,2]}"#);
    }

    #[test]
    fn decodes_strings() {
        let value = Value::parse(r#""a\n\u00e9\ud83c\udfb5\"""#).expect("valid JSON");
        assert_eq!(value.as_str().as_deref(), Some("a\né🎵\""));
    }

    #[test]
    fn writes_new_values_shortest() {
        assert_eq!(Value::from(0.1).to_json(), "0.1");
        assert_eq!(Value::from(4.0).to_json(), "4");
        assert_eq!(Value::from(-0.0).to_json(), "0");
        assert_eq!(Value::from("say \"hi\"").to_json(), r#""say \"hi\"""#);
    }

    #[test]
    fn rejects_bad_input() {
        for text in [
            "",
            "[1,]",
            "{\"a\" 1}",
            "01x",
            "\"\\x\"",
            "[1] 2",
            "1.",
            "\"\\ud800\"",
        ] {
            assert!(Value::parse(text).is_err(), "{text:?} should fail");
        }
    }

    #[test]
    fn edits_in_place() {
        let mut value = Value::parse(r#"{"a":1,"b":2}"#).expect("valid JSON");
        let object = value.as_object_mut().expect("object");
        object.insert("a", Value::from(3.5));
        object.insert("c", Value::Null);
        assert_eq!(object.remove("b"), Some(Value::Number(Number("2".into()))));
        assert_eq!(value.to_json(), r#"{"a":3.5,"c":null}"#);
    }
}
