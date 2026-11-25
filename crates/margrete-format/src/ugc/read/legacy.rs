//! Note lines of `.ugc` versions 1-3: TAB-separated `#bar'tick<TAB>code...` lines.
//!
//! Version 1 (`FUN_140080230`) writes every field as its own decimal token. Versions 2
//! (`FUN_140081740`) and 3 (`FUN_140084280`) pack a two-letter code and base-36 lane, width and
//! height digits into the second token. Long-note parts carry a link ID that the post pass uses
//! to group them; there are no child lines.

// Rust guideline compliant 2026-10-09

use margrete_model::{Direction, ExAttr, LongAttr, NoteKind};

use super::raw::{Importer, Link, RawNote, is_ground};
use super::text::{self, Units, base36, substr};
use crate::error::FormatError;

/// Height Margrete gives a version 1 AIR placed after a ground note.
const V1_AIR_HEIGHT: i32 = 8;

/// Parses one `#` line of a version 1-3 file; `tokens` are its TAB-separated fields.
///
/// Unknown codes and lines with too few fields are skipped, as in Margrete.
///
/// # Errors
///
/// Never in practice: every field access is guarded by the length checks Margrete makes. The
/// `Result` covers the substring reads, which would fail where Margrete throws.
pub(super) fn parse(st: &mut Importer, tokens: &[&Units], line: u64) -> Result<(), FormatError> {
    if tokens.len() < 2 {
        return Ok(());
    }
    let mut note = RawNote::new(NoteKind::Tap);
    note.position = text::position(tokens[0], line)?;
    let group = if st.version == 1 { v1(st, &mut note, tokens) } else { packed(st, &mut note, tokens, line)? };
    match group {
        Parsed::Group(group) => st.push(note, Link::Group(group), line),
        Parsed::Plain => st.push(note, Link::Plain, line),
        Parsed::Skip => Ok(()),
    }
}

/// What a version 1-3 line turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Parsed {
    /// Not a note Margrete reads; the line is skipped.
    Skip,
    /// A note that is not part of a long note.
    Plain,
    /// A long-note part with this link ID.
    Group(i32),
}

/// Fills `note` from a version 1 line.
fn v1(st: &Importer, note: &mut RawNote, tok: &[&Units]) -> Parsed {
    use LongAttr::{Begin, Control, CurveControl, End, EndNoAction, Step};
    use NoteKind::{AirCrush, AirHold, AirSlide, Hold, Slide};

    let n = tok.len();
    let code = tok[1];
    let is = |s: &str| text::eq(code, s);
    let at = |i: usize| tok.get(i).copied().unwrap_or_default();
    let id = |i: usize| Parsed::Group(text::int(at(i)));
    let set = |note: &mut RawNote, kind, attr| {
        note.kind = kind;
        note.attr = attr;
    };
    // Lane and width are tokens 2 and 3 except for the parts that only carry a link ID.
    let mut lanes = true;
    let result = if is("ts") && n > 3 {
        set(note, NoteKind::Tap, LongAttr::None);
        Parsed::Plain
    } else if is("es") && n > 4 {
        set(note, NoteKind::ExTap, LongAttr::None);
        note.direction = v1_extap_direction(at(4));
        Parsed::Plain
    } else if is("fs") && n > 4 {
        set(note, NoteKind::Flick, LongAttr::None);
        note.direction = if text::eq(at(4), "L") {
            Direction::Left
        } else if text::eq(at(4), "R") {
            Direction::Right
        } else {
            Direction::Auto
        };
        Parsed::Plain
    } else if is("ds") && n > 3 {
        set(note, NoteKind::Damage, LongAttr::None);
        Parsed::Plain
    } else if is("hb") && n > 4 {
        set(note, Hold, Begin);
        id(4)
    } else if is("he") && n > 2 {
        set(note, Hold, End);
        lanes = false;
        id(2)
    } else if let Some(attr) = pick(code, &[("sb", Begin), ("ss", Step), ("se", End), ("sc", Control), ("sv", CurveControl)])
        && n > 4
    {
        set(note, Slide, attr);
        id(4)
    } else if is("as") && n > 4 {
        set(note, NoteKind::Air, LongAttr::None);
        note.direction = v1_air_direction(at(4));
        note.prev_kind = st.last_kind;
        if is_ground(note.prev_kind) {
            if n > 5 && text::eq(at(5), "IV") {
                note.ex_attr = ExAttr::Invert;
            }
            note.height = V1_AIR_HEIGHT;
        }
        Parsed::Plain
    } else if is("HB") && n > 5 {
        set(note, AirHold, Begin);
        note.height = text::int(at(4));
        id(5)
    } else if let Some(attr) = pick(code, &[("HA", Step), ("HE", End), ("HX", EndNoAction)])
        && n > 2
    {
        set(note, AirHold, attr);
        lanes = false;
        id(2)
    } else if let Some(attr) = pick(code, &[("SB", Begin), ("SA", Step), ("SC", Control), ("SE", End), ("SX", EndNoAction)])
        && n > 5
    {
        set(note, AirSlide, attr);
        note.height = text::int(at(4));
        id(5)
    } else if let Some(attr) = pick(code, &[("CB", Begin), ("CE", End)])
        && n > 6
    {
        set(note, AirCrush, attr);
        note.height = text::int(at(4));
        if text::eq(at(5), "ACT") {
            note.ex_attr = ExAttr::HasNote;
        }
        id(6)
    } else if is("CA") && n > 2 {
        set(note, AirCrush, Step);
        lanes = false;
        id(2)
    } else if is("CC") && n > 5 {
        set(note, AirCrush, Control);
        note.height = text::int(at(4));
        id(5)
    } else {
        Parsed::Skip
    };
    if result != Parsed::Skip && lanes {
        note.x = text::int(at(2));
        note.width = text::int(at(3));
    }
    result
}

/// What a version 2-3 code reads after the code letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fields {
    /// Only the link ID.
    None,
    /// Lane and width.
    Lanes,
    /// Lane, width and height.
    Height,
}

/// Fills `note` from a version 2-3 line; see [`v1`] for the return value.
fn packed(st: &Importer, note: &mut RawNote, tok: &[&Units], line: u64) -> Result<Parsed, FormatError> {
    use LongAttr::{Begin, Control, CurveControl, End, EndNoAction, Step};
    use NoteKind::{AirCrush, AirHold, AirSlide, Hold, Reserved12, Slide};

    let v3 = st.version == 3;
    let body = tok[1];
    let len = body.len();
    let code = &body[..len.min(2)];
    let is = |s: &str| text::eq(code, s);
    let char_at = |i: usize| -> Result<u16, FormatError> { Ok(substr(body, i, 1, line)?.first().copied().unwrap_or(0)) };
    // Long-note parts need the link ID token.
    let long = tok.len() > 2;

    // (kind, attr, the length token 1 must exceed, fields, whether it is a long-note part)
    let spec: Option<(NoteKind, LongAttr, usize, Fields, bool)> = if is("ts") {
        Some((NoteKind::Tap, LongAttr::None, 3, Fields::Lanes, false))
    } else if is("es") {
        Some((NoteKind::ExTap, LongAttr::None, 4, Fields::Lanes, false))
    } else if is("fs") {
        Some((NoteKind::Flick, LongAttr::None, 4, Fields::Lanes, false))
    } else if is("ds") {
        Some((NoteKind::Damage, LongAttr::None, 3, Fields::Lanes, false))
    } else if is("as") {
        Some((NoteKind::Air, LongAttr::None, 6, Fields::Lanes, false))
    } else if is("hb") {
        Some((Hold, Begin, 3, Fields::Lanes, true))
    } else if is("he") {
        Some((Hold, End, 1, Fields::None, true))
    } else if let Some(attr) = pick(code, &[("sb", Begin), ("ss", Step), ("sc", Control), ("sv", CurveControl), ("se", End)]) {
        Some((Slide, attr, 3, Fields::Lanes, true))
    } else if is("HB") {
        Some((AirHold, Begin, 4, Fields::Height, true))
    } else if let Some(attr) = pick(code, &[(if v3 { "HS" } else { "HA" }, Step), ("HE", End), ("HX", EndNoAction)]) {
        Some((AirHold, attr, 1, Fields::None, true))
    } else if let Some(attr) =
        pick(code, &[("SB", Begin), (if v3 { "SS" } else { "SA" }, Step), ("SC", Control), ("SE", End), ("SX", EndNoAction)])
    {
        Some((AirSlide, attr, 4, Fields::Height, true))
    } else if let Some(attr) = pick(code, &[("CB", Begin), ("CE", End)]) {
        // Version 2 has an activity flag at index 5; version 3 always sets it.
        Some((AirCrush, attr, if v3 { 4 } else { 5 }, Fields::Height, true))
    } else if is(if v3 { "CS" } else { "CA" }) {
        Some((AirCrush, Step, 1, Fields::None, true))
    } else if is("CC") {
        Some((AirCrush, Control, 4, Fields::Height, true))
    } else if v3 && is("CX") {
        Some((AirCrush, End, 4, Fields::Height, true))
    } else if v3 && let Some(attr) = pick(code, &[("TB", Begin), ("TC", Control), ("TE", End)]) {
        Some((Reserved12, attr, 4, Fields::Height, true))
    } else {
        None
    };
    let Some((kind, attr, min_len, fields, is_long)) = spec else {
        return Ok(Parsed::Skip);
    };
    if len <= min_len || is_long && !long {
        return Ok(Parsed::Skip);
    }
    note.kind = kind;
    note.attr = attr;
    if fields != Fields::None {
        note.x = base36(substr(body, 2, 1, line)?);
        note.width = base36(substr(body, 3, 1, line)?);
    }
    if fields == Fields::Height {
        note.height = base36(substr(body, 4, 1, line)?);
    }
    match kind {
        NoteKind::ExTap => note.direction = super::modern::extap_direction(char_at(4)?),
        NoteKind::Flick => note.direction = super::modern::flick_direction(char_at(4)?),
        NoteKind::Air => {
            note.prev_kind = st.last_kind;
            if is_ground(note.prev_kind) {
                note.direction = super::modern::air_direction(substr(body, 4, 2, line)?);
                if char_at(6)? == u16::from(b'I') {
                    note.ex_attr = ExAttr::Invert;
                }
            }
        }
        // The `CX` end and the type-12 codes never carry the flag.
        AirCrush if matches!(attr, Begin | End) && !is("CX") && (v3 || char_at(5)? == u16::from(b'A')) => {
            note.ex_attr = ExAttr::HasNote;
        }
        _ => {}
    }
    Ok(if is_long { Parsed::Group(text::int(tok[2])) } else { Parsed::Plain })
}

/// The attribute paired with `code` in `table`.
fn pick(code: &Units, table: &[(&str, LongAttr)]) -> Option<LongAttr> {
    table.iter().find(|(s, _)| text::eq(code, s)).map(|&(_, attr)| attr)
}

/// Version 1 ExTAP effect token.
fn v1_extap_direction(s: &Units) -> Direction {
    const TABLE: [(&str, Direction); 9] = [
        ("U", Direction::Up),
        ("D", Direction::Down),
        ("C", Direction::Center),
        ("RL", Direction::RotateLeft),
        ("RR", Direction::RotateRight),
        ("L", Direction::Left),
        ("R", Direction::Right),
        ("IO", Direction::InOut),
        ("OI", Direction::OutIn),
    ];
    TABLE.iter().find(|(t, _)| text::eq(s, t)).map_or(Direction::Up, |&(_, d)| d)
}

/// Version 1 AIR direction token.
fn v1_air_direction(s: &Units) -> Direction {
    const TABLE: [(&str, Direction); 6] = [
        ("U", Direction::Up),
        ("D", Direction::Down),
        ("UL", Direction::UpLeft),
        ("UR", Direction::UpRight),
        ("DL", Direction::DownLeft),
        ("DR", Direction::DownRight),
    ];
    TABLE.iter().find(|(t, _)| text::eq(s, t)).map_or(Direction::Up, |&(_, d)| d)
}
