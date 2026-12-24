//! Header lines (`FUN_14006a330`).
//!
//! Keys are case-sensitive. Most values lose one leading and one trailing `"` first; `#WAVEOFFSET`,
//! `#BPMxx` and `#TILxx` read the value as written.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::Difficulty;

use super::{Importer, PendingSpeed, is_space};
use crate::mgcf::lexer;
use crate::ugc::read::text::{self, Units, character};

/// `#REQUEST "ticks_per_beat n"` counts ticks per beat; positions use four beats per bar.
const BEATS_PER_BAR: i32 = 4;

/// Characters of a `BPMxx` or `TILxx` key that hold the id `xx`.
const ID_START: usize = 3;
const ID_END: usize = 5;

/// Applies one header line; returns whether the key is a header key.
pub(super) fn parse(importer: &mut Importer, key: &Units, value: &Units) -> bool {
    let name = String::from_utf16_lossy(key);
    let unquoted = unquote(value);
    let string = || String::from_utf16_lossy(unquoted);
    let metadata = &mut importer.chart.metadata;
    match name.as_str() {
        "TITLE" => metadata.title = string(),
        "ARTIST" => metadata.artist = string(),
        "DESIGNER" => metadata.designer = string(),
        "PLAYLEVEL" => metadata.play_level = string(),
        "SONGID" => metadata.song_id = string(),
        "WAVE" => metadata.bgm_file = string(),
        "JACKET" => metadata.jacket = string(),
        "BACKGROUND" => metadata.background = string(),
        "FIELDBACKGROUND" => metadata.field_background = string(),
        "DIVLINECOLOR" => metadata.field_color = string(),
        "WAVEOFFSET" => metadata.bgm_offset = text::float(value),
        "DIFFICULTY" => difficulty(importer, unquoted),
        "REQUEST" => request(importer, unquoted),
        _ if name.starts_with("BPM") => {
            importer.bpm_definitions.insert(id(key), text::float(value));
        }
        _ if name.starts_with("TIL") => {
            let timeline = id(key);
            for item in text::split(value, b',') {
                if let Some((bar, tick, speed)) = speed_item(item) {
                    importer.speeds.push(PendingSpeed { timeline, bar, tick, speed });
                }
            }
        }
        _ => return false,
    }
    true
}

/// Drops one leading and one trailing `"`; a lone `"` becomes empty.
fn unquote(s: &Units) -> &Units {
    let quote = u16::from(b'"');
    let s = s.strip_prefix(&[quote]).unwrap_or(s);
    s.strip_suffix(&[quote]).unwrap_or(s)
}

/// Base-36 id in the two characters after `BPM` or `TIL`.
fn id(key: &Units) -> i32 {
    text::base36(&key[ID_START..key.len().min(ID_END)])
}

/// `#DIFFICULTY n` or `#DIFFICULTY "level:attribute"` (WORLD'S END).
fn difficulty(importer: &mut Importer, value: &Units) {
    let metadata = &mut importer.chart.metadata;
    if value.contains(&u16::from(b':')) {
        metadata.difficulty = Difficulty::WorldsEnd;
        if let [level, attribute] = &split_limit(value, b':', 2)[..] {
            metadata.play_level = String::from_utf16_lossy(level);
            metadata.we_attribute = String::from_utf16_lossy(attribute);
        }
        return;
    }
    let n = text::int(value);
    metadata.difficulty =
        if n > Difficulty::WorldsEnd.to_raw() { Difficulty::Ultima } else { Difficulty::from_raw(n.max(0)).unwrap_or_default() };
}

/// `#REQUEST "name value"`.
fn request(importer: &mut Importer, value: &Units) {
    let [name, argument] = &split_limit(value, b' ', 2)[..] else {
        return;
    };
    let metadata = &mut importer.chart.metadata;
    let flag = || lexer::boolean(&String::from_utf16_lossy(argument).to_ascii_lowercase());
    if text::eq(name, "ticks_per_beat") {
        importer.ticks_per_bar = text::int(argument).wrapping_mul(BEATS_PER_BAR);
    } else if text::eq(name, "metronome") {
        metadata.use_click = flag();
    } else if text::eq(name, "x_ug_tutorial") {
        metadata.tutorial = flag();
        if metadata.tutorial && metadata.use_click {
            metadata.use_click = false;
        }
    } else if (text::eq(name, "preview_range") || text::eq(name, "x_ug_preview_range"))
        && let [start, end] = &split_limit(argument, b',', 2)[..]
    {
        metadata.bgm_preview_start = text::float(start);
        metadata.bgm_preview_end = text::float(end);
    }
}

/// [`text::split`] with at most `limit` parts; extra parts are appended to the last one without
/// the delimiter (`FUN_140060010` with a limit).
fn split_limit(s: &Units, delimiter: u8, limit: usize) -> Vec<Vec<u16>> {
    let parts = text::split(s, delimiter);
    let mut out: Vec<Vec<u16>> = parts.iter().take(limit).map(|p| p.to_vec()).collect();
    if let Some(last) = out.last_mut() {
        for p in parts.iter().skip(limit) {
            last.extend_from_slice(p);
        }
    }
    out
}

/// Matches one `#TIL` item, `bar'tick:speed`.
///
/// Margrete searches each item for `[\s]*(\d+)[\s]*?'[\s]*(\d+)[\s]*?:[\s]*?(-?\d+(\.\d+)?)[\s]*`,
/// so text before and after the match (such as the quotes around the list) is skipped. Because
/// each class in the pattern excludes the next one, the first position where it matches decides
/// the groups without backtracking.
fn speed_item(item: &Units) -> Option<(i32, i32, f64)> {
    (0..item.len()).find_map(|start| speed_at(&item[start..]))
}

/// Matches the `#TIL` item pattern at the start of `s`.
fn speed_at(s: &Units) -> Option<(i32, i32, f64)> {
    let mut i = 0;
    let skip_space = |i: &mut usize| *i += s[*i..].iter().take_while(|&&u| is_space(u)).count();
    let digits = |i: &mut usize| -> Option<&Units> {
        let n = s[*i..].iter().take_while(|&&u| is_digit(u)).count();
        let run = &s[*i..*i + n];
        *i += n;
        (n > 0).then_some(run)
    };
    let expect = |i: &mut usize, c: u8| -> Option<()> { (s.get(*i) == Some(&u16::from(c))).then(|| *i += 1) };

    skip_space(&mut i);
    let bar = digits(&mut i)?;
    skip_space(&mut i);
    expect(&mut i, b'\'')?;
    skip_space(&mut i);
    let tick = digits(&mut i)?;
    skip_space(&mut i);
    expect(&mut i, b':')?;
    skip_space(&mut i);
    let start = i;
    _ = expect(&mut i, b'-');
    digits(&mut i)?;
    let fraction = i;
    if expect(&mut i, b'.').is_some() && digits(&mut i).is_none() {
        i = fraction;
    }
    Some((text::int(bar), text::int(tick), text::float(&s[start..i])))
}

/// The regex class `\d`, taken as ASCII digits like [`is_space`].
fn is_digit(u: u16) -> bool {
    (character::DIGIT_ZERO..=character::DIGIT_NINE).contains(&u)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn speed_items_are_searched() {
        assert_eq!(speed_at(&u("1'2:3")), Some((1, 2, 3.0)));
        assert_eq!(speed_item(&u("\"0'0:1.5")), Some((0, 0, 1.5)));
        assert_eq!(speed_item(&u(" 2 ' 480 : -0.5\"")), Some((2, 480, -0.5)));
        assert_eq!(speed_item(&u("x3'4:5.y")), Some((3, 4, 5.0)));
        assert_eq!(speed_item(&u("3'4:")), None);
        assert_eq!(speed_item(&u("3:4")), None);
        assert_eq!(speed_item(&u("")), None);
    }

    #[test]
    fn split_limit_joins_the_rest() {
        assert_eq!(split_limit(&u("a:b:c"), b':', 2), [u("a"), u("bc")]);
        assert_eq!(split_limit(&u("a:"), b':', 2), [u("a")]);
        assert_eq!(split_limit(&u(""), b':', 2), Vec::<Vec<u16>>::new());
    }

    #[test]
    fn unquote_drops_one_quote_per_side() {
        assert_eq!(unquote(&u("\"\"a\"\"")), &u("\"a\"")[..]);
        assert_eq!(unquote(&u("\"")), &[] as &[u16]);
        assert_eq!(unquote(&u("a")), &u("a")[..]);
    }
}
