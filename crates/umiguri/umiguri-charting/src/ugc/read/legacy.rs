//! Note lines of `.ugc` versions 1-3: TAB-separated `#bar'tick<TAB>code...` lines.
//!
//! Version 1 (`FUN_140080230`) writes every field as its own decimal token. Versions 2
//! (`FUN_140081740`) and 3 (`FUN_140084280`) pack a two-letter code and base-36 lane, width and
//! height digits into the second token. Long-note parts carry a link ID that the post pass uses
//! to group them; there are no child lines.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Direction, ExAttribute, LongAttribute, NoteKind};

use super::raw::{Importer, Link, RawNote, is_ground};
use super::text::{self, Units, base36, substr};
use chunithm_charting::format_error::FormatError;

/// Height Margrete gives a version 1 AIR placed after a ground note.
const V1_AIR_HEIGHT: i32 = 8;

/// Indices of the TAB tokens of a version 1 line; token 0 is the position.
mod v1_token {
    pub const CODE: usize = 1;
    pub const LANE: usize = 2;
    pub const WIDTH: usize = 3;
    /// Direction of an ExTAP, FLICK or AIR.
    pub const DIRECTION: usize = 4;
    /// The `IV` mark of an AIR.
    pub const INVERT: usize = 5;
    /// Height of the air long notes.
    pub const HEIGHT: usize = 4;
    /// The `ACT` mark of an AIR-CRUSH.
    pub const CRUSH_ACTIVITY: usize = 5;
    /// Link ID of the parts that have no lane and width.
    pub const LINK_WITHOUT_LANES: usize = 2;
    /// Link ID of the ground long notes.
    pub const GROUND_LINK: usize = 4;
    /// Link ID of the parts that have a height.
    pub const AIR_LINK: usize = 5;
    /// Link ID of the AIR-CRUSH parts that have an activity mark.
    pub const CRUSH_LINK: usize = 6;
}

/// Indices of the TAB tokens of a version 2-3 line; token 0 is the position.
mod packed_token {
    /// The code letters and the packed fields, see [`super::packed_position`].
    pub const BODY: usize = 1;
    pub const LINK: usize = 2;
}

/// Characters of the packed token of a version 2-3 line.
mod packed_position {
    pub const LAST_CODE_LETTER: usize = 1;
    pub const LANE: usize = 2;
    pub const WIDTH: usize = 3;
    /// Height of the air long notes.
    pub const HEIGHT: usize = 4;
    /// Direction of an ExTAP, FLICK or AIR.
    pub const DIRECTION: usize = 4;
    /// The `A` flag of a version 2 AIR-CRUSH.
    pub const CRUSH_ACTIVITY: usize = 5;
    /// The `I` flag of an AIR.
    pub const INVERT: usize = 6;
}

/// Letters of a version 2-3 code.
const CODE_LENGTH: usize = 2;

/// Letters of an AIR direction in a version 2-3 line.
const AIR_DIRECTION_LENGTH: usize = 2;

/// Parses one `#` line of a version 1-3 file; `tokens` are its TAB-separated fields.
///
/// Unknown codes and lines with too few fields are skipped, as in Margrete.
///
/// # Errors
///
/// Never in practice: every field access is guarded by the length checks Margrete makes. The
/// `Result` covers the substring reads, which would fail where Margrete throws.
pub(super) fn parse(importer: &mut Importer, tokens: &[&Units], line: u64) -> Result<(), FormatError> {
    if tokens.len() < 2 {
        return Ok(());
    }
    let mut note = RawNote::new(NoteKind::Tap);
    note.position = text::position(tokens[0], line)?;
    let group = if importer.version == 1 { v1(importer, &mut note, tokens) } else { packed(importer, &mut note, tokens, line)? };
    match group {
        Parsed::Group(group) => importer.push(note, Link::Group(group), line),
        Parsed::Plain => importer.push(note, Link::Plain, line),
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
fn v1(importer: &Importer, note: &mut RawNote, token: &[&Units]) -> Parsed {
    use LongAttribute::{Begin, Control, CurveControl, End, EndNoAction, Step};
    use NoteKind::{AirCrush, AirHold, AirSlide, Hold, Slide};

    let n = token.len();
    let code = token[v1_token::CODE];
    let is = |s: &str| text::eq(code, s);
    let at = |i: usize| token.get(i).copied().unwrap_or_default();
    let id = |i: usize| Parsed::Group(text::int(at(i)));
    let set = |note: &mut RawNote, kind, attribute| {
        note.kind = kind;
        note.attribute = attribute;
    };
    // Lane and width are tokens 2 and 3 except for the parts that only carry a link ID.
    let mut lanes = true;
    let result = if is("ts") && n > v1_token::WIDTH {
        set(note, NoteKind::Tap, LongAttribute::None);
        Parsed::Plain
    } else if is("es") && n > v1_token::DIRECTION {
        set(note, NoteKind::ExTap, LongAttribute::None);
        note.direction = v1_extap_direction(at(v1_token::DIRECTION));
        Parsed::Plain
    } else if is("fs") && n > v1_token::DIRECTION {
        set(note, NoteKind::Flick, LongAttribute::None);
        note.direction = if text::eq(at(v1_token::DIRECTION), "L") {
            Direction::Left
        } else if text::eq(at(v1_token::DIRECTION), "R") {
            Direction::Right
        } else {
            Direction::Auto
        };
        Parsed::Plain
    } else if is("ds") && n > v1_token::WIDTH {
        set(note, NoteKind::Damage, LongAttribute::None);
        Parsed::Plain
    } else if is("hb") && n > v1_token::GROUND_LINK {
        set(note, Hold, Begin);
        id(v1_token::GROUND_LINK)
    } else if is("he") && n > v1_token::LINK_WITHOUT_LANES {
        set(note, Hold, End);
        lanes = false;
        id(v1_token::LINK_WITHOUT_LANES)
    } else if let Some(attribute) = pick(code, &[("sb", Begin), ("ss", Step), ("se", End), ("sc", Control), ("sv", CurveControl)])
        && n > v1_token::GROUND_LINK
    {
        set(note, Slide, attribute);
        id(v1_token::GROUND_LINK)
    } else if is("as") && n > v1_token::DIRECTION {
        set(note, NoteKind::Air, LongAttribute::None);
        note.direction = v1_air_direction(at(v1_token::DIRECTION));
        note.previous_kind = importer.last_kind;
        if is_ground(note.previous_kind) {
            if n > v1_token::INVERT && text::eq(at(v1_token::INVERT), "IV") {
                note.ex_attribute = ExAttribute::Invert;
            }
            note.height = V1_AIR_HEIGHT;
        }
        Parsed::Plain
    } else if is("HB") && n > v1_token::AIR_LINK {
        set(note, AirHold, Begin);
        note.height = text::int(at(v1_token::HEIGHT));
        id(v1_token::AIR_LINK)
    } else if let Some(attribute) = pick(code, &[("HA", Step), ("HE", End), ("HX", EndNoAction)])
        && n > v1_token::LINK_WITHOUT_LANES
    {
        set(note, AirHold, attribute);
        lanes = false;
        id(v1_token::LINK_WITHOUT_LANES)
    } else if let Some(attribute) = pick(code, &[("SB", Begin), ("SA", Step), ("SC", Control), ("SE", End), ("SX", EndNoAction)])
        && n > v1_token::AIR_LINK
    {
        set(note, AirSlide, attribute);
        note.height = text::int(at(v1_token::HEIGHT));
        id(v1_token::AIR_LINK)
    } else if let Some(attribute) = pick(code, &[("CB", Begin), ("CE", End)])
        && n > v1_token::CRUSH_LINK
    {
        set(note, AirCrush, attribute);
        note.height = text::int(at(v1_token::HEIGHT));
        if text::eq(at(v1_token::CRUSH_ACTIVITY), "ACT") {
            note.ex_attribute = ExAttribute::HasNote;
        }
        id(v1_token::CRUSH_LINK)
    } else if is("CA") && n > v1_token::LINK_WITHOUT_LANES {
        set(note, AirCrush, Step);
        lanes = false;
        id(v1_token::LINK_WITHOUT_LANES)
    } else if is("CC") && n > v1_token::AIR_LINK {
        set(note, AirCrush, Control);
        note.height = text::int(at(v1_token::HEIGHT));
        id(v1_token::AIR_LINK)
    } else {
        Parsed::Skip
    };
    if result != Parsed::Skip && lanes {
        note.x = text::int(at(v1_token::LANE));
        note.width = text::int(at(v1_token::WIDTH));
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
fn packed(importer: &Importer, note: &mut RawNote, token: &[&Units], line: u64) -> Result<Parsed, FormatError> {
    use LongAttribute::{Begin, Control, CurveControl, End, EndNoAction, Step};
    use NoteKind::{AirCrush, AirHold, AirSlide, Hold, Reserved12, Slide};

    let v3 = importer.version == 3;
    let body = token[packed_token::BODY];
    let length = body.len();
    let code = &body[..length.min(CODE_LENGTH)];
    let is = |s: &str| text::eq(code, s);
    let char_at = |i: usize| -> Result<u16, FormatError> { Ok(substr(body, i, 1, line)?.first().copied().unwrap_or(0)) };
    // Long-note parts need the link ID token.
    let long = token.len() > packed_token::LINK;

    // (kind, attr, the last character token 1 must have, fields, whether it is a long-note part)
    let specification: Option<(NoteKind, LongAttribute, usize, Fields, bool)> = if is("ts") {
        Some((NoteKind::Tap, LongAttribute::None, packed_position::WIDTH, Fields::Lanes, false))
    } else if is("es") {
        Some((NoteKind::ExTap, LongAttribute::None, packed_position::DIRECTION, Fields::Lanes, false))
    } else if is("fs") {
        Some((NoteKind::Flick, LongAttribute::None, packed_position::DIRECTION, Fields::Lanes, false))
    } else if is("ds") {
        Some((NoteKind::Damage, LongAttribute::None, packed_position::WIDTH, Fields::Lanes, false))
    } else if is("as") {
        Some((NoteKind::Air, LongAttribute::None, packed_position::INVERT, Fields::Lanes, false))
    } else if is("hb") {
        Some((Hold, Begin, packed_position::WIDTH, Fields::Lanes, true))
    } else if is("he") {
        Some((Hold, End, packed_position::LAST_CODE_LETTER, Fields::None, true))
    } else if let Some(attribute) = pick(code, &[("sb", Begin), ("ss", Step), ("sc", Control), ("sv", CurveControl), ("se", End)]) {
        Some((Slide, attribute, packed_position::WIDTH, Fields::Lanes, true))
    } else if is("HB") {
        Some((AirHold, Begin, packed_position::HEIGHT, Fields::Height, true))
    } else if let Some(attribute) = pick(code, &[(if v3 { "HS" } else { "HA" }, Step), ("HE", End), ("HX", EndNoAction)]) {
        Some((AirHold, attribute, packed_position::LAST_CODE_LETTER, Fields::None, true))
    } else if let Some(attribute) =
        pick(code, &[("SB", Begin), (if v3 { "SS" } else { "SA" }, Step), ("SC", Control), ("SE", End), ("SX", EndNoAction)])
    {
        Some((AirSlide, attribute, packed_position::HEIGHT, Fields::Height, true))
    } else if let Some(attribute) = pick(code, &[("CB", Begin), ("CE", End)]) {
        // Version 2 has an activity flag at index 5; version 3 always sets it.
        Some((AirCrush, attribute, if v3 { packed_position::HEIGHT } else { packed_position::CRUSH_ACTIVITY }, Fields::Height, true))
    } else if is(if v3 { "CS" } else { "CA" }) {
        Some((AirCrush, Step, packed_position::LAST_CODE_LETTER, Fields::None, true))
    } else if is("CC") {
        Some((AirCrush, Control, packed_position::HEIGHT, Fields::Height, true))
    } else if v3 && is("CX") {
        Some((AirCrush, End, packed_position::HEIGHT, Fields::Height, true))
    } else if v3 && let Some(attribute) = pick(code, &[("TB", Begin), ("TC", Control), ("TE", End)]) {
        Some((Reserved12, attribute, packed_position::HEIGHT, Fields::Height, true))
    } else {
        None
    };
    let Some((kind, attribute, min_length, fields, is_long)) = specification else {
        return Ok(Parsed::Skip);
    };
    if length <= min_length || is_long && !long {
        return Ok(Parsed::Skip);
    }
    note.kind = kind;
    note.attribute = attribute;
    if fields != Fields::None {
        note.x = base36(substr(body, packed_position::LANE, 1, line)?);
        note.width = base36(substr(body, packed_position::WIDTH, 1, line)?);
    }
    if fields == Fields::Height {
        note.height = base36(substr(body, packed_position::HEIGHT, 1, line)?);
    }
    match kind {
        NoteKind::ExTap => note.direction = super::modern::extap_direction(char_at(packed_position::DIRECTION)?),
        NoteKind::Flick => note.direction = super::modern::flick_direction(char_at(packed_position::DIRECTION)?),
        NoteKind::Air => {
            note.previous_kind = importer.last_kind;
            if is_ground(note.previous_kind) {
                note.direction = super::modern::air_direction(substr(body, packed_position::DIRECTION, AIR_DIRECTION_LENGTH, line)?);
                if char_at(packed_position::INVERT)? == u16::from(b'I') {
                    note.ex_attribute = ExAttribute::Invert;
                }
            }
        }
        // The `CX` end and the type-12 codes never carry the flag.
        AirCrush if matches!(attribute, Begin | End) && !is("CX") && (v3 || char_at(packed_position::CRUSH_ACTIVITY)? == u16::from(b'A')) => {
            note.ex_attribute = ExAttribute::HasNote;
        }
        _ => {}
    }
    Ok(if is_long { Parsed::Group(text::int(token[packed_token::LINK])) } else { Parsed::Plain })
}

/// The attribute paired with `code` in `table`.
fn pick(code: &Units, table: &[(&str, LongAttribute)]) -> Option<LongAttribute> {
    table.iter().find(|(s, _)| text::eq(code, s)).map(|&(_, attribute)| attribute)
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
