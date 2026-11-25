//! Header lines (`FUN_14006a330`).
//!
//! Keys are case-sensitive. Most values lose one leading and one trailing `"` first; `#WAVEOFFSET`,
//! `#BPMxx` and `#TILxx` read the value as written.

// Rust guideline compliant 2026-10-09

use margrete_model::Difficulty;

use super::{Importer, PendingSpeed, is_space};
use crate::mgcf::lex;
use crate::ugc::read::text::{self, Units};

/// `#REQUEST "ticks_per_beat n"` counts ticks per beat; positions use four beats per bar.
const BEATS_PER_BAR: i32 = 4;

/// Applies one header line; returns whether the key is a header key.
pub(super) fn parse(st: &mut Importer, key: &Units, value: &Units) -> bool {
    let name = String::from_utf16_lossy(key);
    let unquoted = unquote(value);
    let string = || String::from_utf16_lossy(unquoted);
    let meta = &mut st.chart.meta;
    match name.as_str() {
        "TITLE" => meta.title = string(),
        "ARTIST" => meta.artist = string(),
        "DESIGNER" => meta.designer = string(),
        "PLAYLEVEL" => meta.play_level = string(),
        "SONGID" => meta.song_id = string(),
        "WAVE" => meta.bgm_file = string(),
        "JACKET" => meta.jacket = string(),
        "BACKGROUND" => meta.background = string(),
        "FIELDBACKGROUND" => meta.field_background = string(),
        "DIVLINECOLOR" => meta.field_color = string(),
        "WAVEOFFSET" => meta.bgm_offset = text::float(value),
        "DIFFICULTY" => difficulty(st, unquoted),
        "REQUEST" => request(st, unquoted),
        _ if name.starts_with("BPM") => {
            st.bpm_defs.insert(id(key), text::float(value));
        }
        _ if name.starts_with("TIL") => {
            let timeline = id(key);
            for item in text::split(value, b',') {
                if let Some((bar, tick, speed)) = speed_item(item) {
                    st.speeds.push(PendingSpeed { timeline, bar, tick, speed });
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
    text::base36(&key[3..key.len().min(5)])
}

/// `#DIFFICULTY n` or `#DIFFICULTY "level:attribute"` (WORLD'S END).
fn difficulty(st: &mut Importer, value: &Units) {
    let meta = &mut st.chart.meta;
    if value.contains(&u16::from(b':')) {
        meta.difficulty = Difficulty::WorldsEnd;
        if let [level, attribute] = &split_limit(value, b':', 2)[..] {
            meta.play_level = String::from_utf16_lossy(level);
            meta.we_attribute = String::from_utf16_lossy(attribute);
        }
        return;
    }
    let n = text::int(value);
    meta.difficulty =
        if n > Difficulty::WorldsEnd.to_raw() { Difficulty::Ultima } else { Difficulty::from_raw(n.max(0)).unwrap_or_default() };
}

/// `#REQUEST "name value"`.
fn request(st: &mut Importer, value: &Units) {
    let [name, arg] = &split_limit(value, b' ', 2)[..] else {
        return;
    };
    let meta = &mut st.chart.meta;
    let flag = || lex::boolean(&String::from_utf16_lossy(arg).to_ascii_lowercase());
    if text::eq(name, "ticks_per_beat") {
        st.ticks_per_bar = text::int(arg).wrapping_mul(BEATS_PER_BAR);
    } else if text::eq(name, "metronome") {
        meta.use_click = flag();
    } else if text::eq(name, "x_ug_tutorial") {
        meta.tutorial = flag();
        if meta.tutorial && meta.use_click {
            meta.use_click = false;
        }
    } else if (text::eq(name, "preview_range") || text::eq(name, "x_ug_preview_range"))
        && let [start, end] = &split_limit(arg, b',', 2)[..]
    {
        meta.bgm_preview_start = text::float(start);
        meta.bgm_preview_end = text::float(end);
    }
}

/// [`text::split`] with at most `limit` parts; extra parts are appended to the last one without
/// the delimiter (`FUN_140060010` with a limit).
fn split_limit(s: &Units, delim: u8, limit: usize) -> Vec<Vec<u16>> {
    let parts = text::split(s, delim);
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
    (0x30..=0x39).contains(&u)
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
