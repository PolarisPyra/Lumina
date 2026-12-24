//! Note lines of `.ugc` version 4 and later: `#bar'tick:<letter><fields>` and `#offset><fields>`.
//!
//! Versions 4-8 are parsed by `FUN_140087180` and versions 9 and later by `FUN_1400896f0`. They
//! share the line grammar and differ in the lane encoding, the height width and a few letters.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Direction, ExAttribute, LongAttribute, NoteKind};

use super::raw::{Importer, Link, PRIORITY_AIR, RawNote, is_ground};
use super::text::{self, Units, base36, base62, substr};
use chunithm_charting::format_error::FormatError;

/// Bias of the v9 base-62 lane digit; lane 0 is written as `G`.
const LANE_BIAS: i32 = 16;

/// Weight of the high base-36 height digit.
const HEIGHT_RADIX: i32 = 36;

/// First version read by the second parser (`FUN_1400896f0`).
const SECOND_PARSER_VERSION: u32 = 9;

/// First version that writes an AIR under each AIR-HOLD and AIR-SLIDE.
const AIR_BEFORE_LONG_NOTE_VERSION: u32 = 5;

/// First version whose AIR-HOLD has no height field.
const AIR_HOLD_WITHOUT_HEIGHT_VERSION: u32 = 8;

/// Last version whose AIR-HOLD has a height field.
const LAST_AIR_HOLD_HEIGHT_VERSION: u32 = 7;

/// Last version with the `T` long notes ([`NoteKind::Reserved12`]).
const LAST_RESERVED12_VERSION: u32 = 7;

/// First version whose AIR-CRUSH head has an interval field.
const CRUSH_INTERVAL_VERSION: u32 = 8;

/// First version whose AIR-CRUSH children are always control points.
const CRUSH_CONTROL_ONLY_VERSION: u32 = 8;

/// Characters of the v9 height field.
const HEIGHT_LENGTH: usize = 2;

/// Characters of an AIR direction.
const AIR_DIRECTION_LENGTH: usize = 2;

/// Position of the invert flag of a v8 AIR-HOLD, less the length of the height field.
const AIR_HOLD_INVERT_OFFSET_V8: usize = 1;

/// Position of the interval of a v8 AIR-CRUSH head, less the length of the height field.
const CRUSH_INTERVAL_OFFSET: usize = 4;

/// Character positions of the fields after the note letter.
mod field {
    pub const LANE: usize = 0;
    pub const WIDTH: usize = 1;
    /// First character of the height, the high digit when it has two.
    pub const HEIGHT: usize = 2;
    pub const HEIGHT_LOW_DIGIT: usize = 3;
    /// Direction of an ExTAP, FLICK or AIR.
    pub const DIRECTION: usize = 2;
    pub const AIR_INVERT: usize = 4;
    /// Colour of a v9 SLIDE head.
    pub const SLIDE_COLOUR: usize = 2;
    pub const MODERN_AIR_SLIDE_INVERT: usize = 4;
    pub const MODERN_AIR_HOLD_INVERT: usize = 2;
    pub const MODERN_CRUSH_COLOUR: usize = 4;
    pub const MODERN_CRUSH_AXIS: usize = 5;
    pub const MODERN_CRUSH_INTERVAL: usize = 7;
}

/// Fewest characters Margrete needs after the note letter; shorter lines are skipped.
/// `MODERN` marks the lengths of v9 and later.
mod minimum_length {
    /// Lane and width.
    pub const LANES: usize = 2;
    /// ExTAP and FLICK: lane, width and a one-letter direction.
    pub const DIRECTION: usize = 3;
    pub const AIR: usize = 5;
    /// Lane, width and height of a child.
    pub const HEIGHT: usize = 3;
    pub const MODERN_HEIGHT: usize = 4;
    pub const MODERN_AIR_SLIDE_HEAD: usize = 5;
    pub const MODERN_AIR_HOLD_HEAD: usize = 3;
    /// AIR-HOLD and AIR-SLIDE heads of v8.
    pub const AIR_LONG_HEAD_V8: usize = 3;
    /// AIR-HOLD and AIR-SLIDE heads of v5 to v7.
    pub const AIR_LONG_HEAD_V5: usize = 4;
    pub const CRUSH_HEAD: usize = 4;
    pub const MODERN_CRUSH_HEAD: usize = 8;
}

/// Parses one note line (the first TAB token after `#`).
///
/// Lines that do not match `^([0-9']+)([:>])(\S*)$`, unknown letters, short fields and AIRs not
/// placed after a ground note are skipped silently, as in Margrete.
///
/// # Errors
///
/// Returns an error where Margrete throws or crashes: a field read past the end of the line,
/// or a child line before any long note.
pub(super) fn parse(importer: &mut Importer, token: &Units, line: u64) -> Result<(), FormatError> {
    let Some((head, child, body)) = split_line(token) else {
        return Ok(());
    };
    let Some((&letter, fields)) = body.split_first() else {
        return Ok(());
    };
    let mut p = Parser { state: importer, fields, line, position: text::Position::default() };
    let offset = if child {
        text::int(head)
    } else {
        p.position = text::position(head, line)?;
        0
    };

    // A line that is not a child of the open long note closes it.
    let (letter, actual) = if let Some(h) = p.state.head.filter(|_| child && p.state.head_open) {
        (child_letter(p.state.arena[h].kind, p.state.version), letter)
    } else {
        p.state.close_head();
        (letter, 0)
    };
    let has_head = p.state.head_open;
    let Some((note, role)) = p.letter(letter, actual, child, has_head)? else {
        return Ok(());
    };
    let linkage = match (child, role) {
        (true, _) => Link::Child { offset },
        (false, Role::Head) => Link::Head,
        (false, Role::Plain) => Link::Plain,
    };
    p.state.push(note, linkage, line)
}

/// Splits `bar'tick:body` or `offset>body`; `None` when the line does not match.
fn split_line(token: &Units) -> Option<(&Units, bool, &Units)> {
    let digits = token.iter().take_while(|&&u| u == u16::from(b'\'') || u16::from(b'0') <= u && u <= u16::from(b'9')).count();
    if digits == 0 {
        return None;
    }
    let child = match *token.get(digits)? {
        u if u == u16::from(b':') => false,
        u if u == u16::from(b'>') => true,
        _ => return None,
    };
    let body = &token[digits + 1..];
    // `\S`: Margrete's `std::wregex` uses the C runtime's wide space test; Unicode white space
    // is the closest portable definition.
    let space = |&u: &u16| char::from_u32(u32::from(u)).is_some_and(char::is_whitespace);
    if body.iter().any(space) {
        return None;
    }
    Some((&token[..digits], child, body))
}

/// The letter a child line is parsed as, from the kind of its long note.
fn child_letter(kind: NoteKind, version: u32) -> u16 {
    let letter = match kind {
        NoteKind::Hold => b'h',
        NoteKind::Slide => b's',
        NoteKind::AirHold => b'H',
        NoteKind::AirSlide => b'S',
        NoteKind::AirCrush => b'C',
        NoteKind::Reserved12 if version < SECOND_PARSER_VERSION => b'T',
        _ => 0,
    };
    u16::from(letter)
}

/// Whether a parsed `:` line opens a long note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Plain,
    Head,
}

struct Parser<'a, 'b> {
    state: &'a mut Importer,
    fields: &'b Units,
    line: u64,
    position: text::Position,
}

type Parsed = Option<(RawNote, Role)>;

impl Parser<'_, '_> {
    fn n(&self) -> usize {
        self.fields.len()
    }

    fn modern(&self) -> bool {
        self.state.version >= SECOND_PARSER_VERSION
    }

    fn sub(&self, position: usize, length: usize) -> Result<&Units, FormatError> {
        substr(self.fields, position, length, self.line)
    }

    /// The single character at `position`, or 0 when `position` is the end.
    fn at(&self, position: usize) -> Result<u16, FormatError> {
        Ok(self.sub(position, 1)?.first().copied().unwrap_or(0))
    }

    fn digit(&self, position: usize) -> Result<i32, FormatError> {
        Ok(base36(self.sub(position, 1)?))
    }

    /// A note of `kind` at the line position.
    fn note(&self, kind: NoteKind) -> RawNote {
        let mut note = RawNote::new(kind);
        note.position = self.position;
        note
    }

    /// Reads the lane and width fields.
    fn lanes(&self, note: &mut RawNote) -> Result<(), FormatError> {
        note.x = if self.modern() { base62(self.sub(field::LANE, 1)?) - LANE_BIAS } else { self.digit(field::LANE)? };
        note.width = self.digit(field::WIDTH)?;
        Ok(())
    }

    /// Reads the height field that follows the width.
    fn height(&self) -> Result<i32, FormatError> {
        if self.modern() {
            Ok(base36(self.sub(field::HEIGHT, HEIGHT_LENGTH)?))
        } else if self.state.high_precision {
            Ok(self.digit(field::HEIGHT_LOW_DIGIT)?.wrapping_add(self.digit(field::HEIGHT)?.wrapping_mul(HEIGHT_RADIX)))
        } else {
            self.digit(field::HEIGHT)
        }
    }

    /// Width in characters of the v4-8 height field.
    fn height_length(&self) -> usize {
        1 + usize::from(self.state.high_precision)
    }

    fn letter(&mut self, letter: u16, actual: u16, child: bool, has_head: bool) -> Result<Parsed, FormatError> {
        let Ok(letter) = u8::try_from(letter) else {
            return Ok(None);
        };
        let n = self.n();
        let plain = |note| Ok(Some((note, Role::Plain)));
        match letter {
            b't' | b'd' if n >= minimum_length::LANES => {
                let mut note = self.note(if letter == b't' { NoteKind::Tap } else { NoteKind::Damage });
                self.lanes(&mut note)?;
                plain(note)
            }
            b'x' if n >= minimum_length::DIRECTION => {
                let mut note = self.note(NoteKind::ExTap);
                self.lanes(&mut note)?;
                note.direction = extap_direction(self.at(field::DIRECTION)?);
                plain(note)
            }
            b'f' if n >= minimum_length::DIRECTION => {
                let mut note = self.note(NoteKind::Flick);
                self.lanes(&mut note)?;
                note.direction = flick_direction(self.at(field::DIRECTION)?);
                plain(note)
            }
            b'c' => plain(self.note(NoteKind::Click)),
            b'a' if n >= minimum_length::AIR => {
                let mut note = self.note(NoteKind::Air);
                self.lanes(&mut note)?;
                note.previous_kind = self.state.last_kind;
                if !is_ground(note.previous_kind) {
                    return Ok(None);
                }
                note.direction = air_direction(self.sub(field::DIRECTION, AIR_DIRECTION_LENGTH)?);
                if self.at(field::AIR_INVERT)? == u16::from(b'I') {
                    note.ex_attribute = ExAttribute::Invert;
                }
                plain(note)
            }
            b'h' | b's' if child => self.hold_or_slide_child(has_head, actual),
            b'h' | b's' => self.hold_or_slide_head(letter == b's'),
            b'H' | b'S' if child => self.air_long_child(has_head, actual),
            b'H' | b'S' => self.air_long_head(letter == b'S'),
            b'C' | b'T' if child => self.crush_child(letter == b'T', has_head, actual),
            b'C' | b'T' => self.crush_head(letter == b'T'),
            _ => Ok(None),
        }
    }

    fn hold_or_slide_head(&self, slide: bool) -> Result<Parsed, FormatError> {
        let min = if self.modern() { minimum_length::LANES + usize::from(slide) } else { minimum_length::LANES };
        if self.n() < min {
            return Ok(None);
        }
        let mut note = self.note(if slide { NoteKind::Slide } else { NoteKind::Hold });
        note.attribute = LongAttribute::Begin;
        self.lanes(&mut note)?;
        if slide && self.modern() {
            // Only "no colour" and the "none" colour 35 survive (`FUN_1400896f0`).
            let colour = crush_colour(self.digit(field::SLIDE_COLOUR)?);
            note.variation = if matches!(colour, 0 | CRUSH_COLOUR_NONE) { colour } else { 0 };
        }
        Ok(Some((note, Role::Head)))
    }

    fn hold_or_slide_child(&self, has_head: bool, actual: u16) -> Result<Parsed, FormatError> {
        let Some(head) = self.open_head(has_head) else {
            return Ok(None);
        };
        match head.kind {
            NoteKind::Hold => {
                let mut note = self.note(NoteKind::Hold);
                note.attribute = LongAttribute::Step;
                note.x = head.x;
                note.width = head.width;
                Ok(Some((note, Role::Plain)))
            }
            NoteKind::Slide if self.n() >= minimum_length::LANES => {
                let mut note = self.note(NoteKind::Slide);
                self.lanes(&mut note)?;
                note.attribute = match u8::try_from(actual) {
                    Ok(b'c') => LongAttribute::Control,
                    Ok(b'v') => LongAttribute::CurveControl,
                    _ => LongAttribute::Step,
                };
                Ok(Some((note, Role::Plain)))
            }
            _ => Ok(None),
        }
    }

    fn air_long_head(&mut self, slide: bool) -> Result<Parsed, FormatError> {
        let n = self.n();
        let v = self.state.version;
        let kind = if slide { NoteKind::AirSlide } else { NoteKind::AirHold };
        let with_height = |p: &Self| slide || !p.modern() && v < AIR_HOLD_WITHOUT_HEIGHT_VERSION;
        if !self.modern() && v < AIR_BEFORE_LONG_NOTE_VERSION {
            // Version 4 writes the AIR-HOLD/AIR-SLIDE without the AIR under it.
            if n <= minimum_length::LANES {
                return Ok(None);
            }
            let mut note = self.note(kind);
            note.attribute = LongAttribute::Begin;
            self.lanes(&mut note)?;
            note.height = self.height()?;
            return Ok(Some((note, Role::Head)));
        }
        let min = if self.modern() {
            if slide { minimum_length::MODERN_AIR_SLIDE_HEAD } else { minimum_length::MODERN_AIR_HOLD_HEAD }
        } else if v > LAST_AIR_HOLD_HEIGHT_VERSION {
            minimum_length::AIR_LONG_HEAD_V8
        } else {
            minimum_length::AIR_LONG_HEAD_V5
        };
        if n < min {
            return Ok(None);
        }
        let mut air = self.note(NoteKind::Air);
        self.lanes(&mut air)?;
        air.previous_kind = self.state.last_kind;
        if !is_ground(air.previous_kind) {
            return Ok(None);
        }
        air.direction = Direction::Up;
        let invert_at =
            if self.modern() { if slide { field::MODERN_AIR_SLIDE_INVERT } else { field::MODERN_AIR_HOLD_INVERT } } else { self.height_length() + if slide || v < AIR_HOLD_WITHOUT_HEIGHT_VERSION { field::HEIGHT } else { AIR_HOLD_INVERT_OFFSET_V8 } };
        if self.at(invert_at)? == u16::from(b'I') {
            air.ex_attribute = ExAttribute::Invert;
        }
        air.priority = PRIORITY_AIR;
        air.timeline = self.state.timeline;
        // The head is a copy of the AIR (`FUN_14008d440`), so it keeps the AIR's invert flag,
        // priority and previous kind.
        let mut note = air.clone();
        self.state.push_bare(air);
        note.kind = kind;
        note.attribute = LongAttribute::Begin;
        note.direction = Direction::None;
        self.lanes(&mut note)?;
        if with_height(self) {
            note.height = self.height()?;
        }
        Ok(Some((note, Role::Head)))
    }

    fn air_long_child(&self, has_head: bool, actual: u16) -> Result<Parsed, FormatError> {
        let Some(head) = self.open_head(has_head) else {
            return Ok(None);
        };
        let attribute = if actual == u16::from(b'c') { LongAttribute::Control } else { LongAttribute::Step };
        match head.kind {
            NoteKind::AirHold => {
                let mut note = self.note(NoteKind::AirHold);
                note.x = head.x;
                note.width = head.width;
                note.attribute = attribute;
                Ok(Some((note, Role::Plain)))
            }
            NoteKind::AirSlide if self.n() >= if self.modern() { minimum_length::MODERN_HEIGHT } else { minimum_length::HEIGHT } => {
                let mut note = self.note(NoteKind::AirSlide);
                self.lanes(&mut note)?;
                note.height = self.height()?;
                note.attribute = attribute;
                Ok(Some((note, Role::Plain)))
            }
            _ => Ok(None),
        }
    }

    fn crush_head(&self, legacy_t: bool) -> Result<Parsed, FormatError> {
        let n = self.n();
        let v = self.state.version;
        if legacy_t && (self.modern() || v > LAST_RESERVED12_VERSION) {
            return Ok(None);
        }
        let mut note = self.note(if legacy_t { NoteKind::Reserved12 } else { NoteKind::AirCrush });
        note.attribute = LongAttribute::Begin;
        if self.modern() {
            if n < minimum_length::MODERN_CRUSH_HEAD {
                return Ok(None);
            }
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.variation = crush_colour(self.digit(field::MODERN_CRUSH_COLOUR)?);
            note.ex_attribute = match u8::try_from(self.at(field::MODERN_CRUSH_AXIS)?) {
                Ok(b'Y') => ExAttribute::AxisY,
                Ok(b'Z') => ExAttribute::AxisZ,
                _ => ExAttribute::None,
            };
            // The character before the interval is a `,` separator that Margrete does not check.
            note.crush_interval = crush_interval(self.sub(field::MODERN_CRUSH_INTERVAL, usize::MAX)?);
            return Ok(Some((note, Role::Head)));
        }
        if n < minimum_length::CRUSH_HEAD {
            return Ok(None);
        }
        self.lanes(&mut note)?;
        note.height = self.height()?;
        let colour = self.digit(field::HEIGHT + self.height_length())?;
        note.variation = match v {
            4 => colour_v4(colour),
            5 => colour_v5(colour),
            _ => crush_colour(colour),
        };
        if v < CRUSH_INTERVAL_VERSION {
            if !legacy_t {
                note.ex_attribute = ExAttribute::HasNote;
            }
        } else {
            note.crush_interval = crush_interval(self.sub(CRUSH_INTERVAL_OFFSET + self.height_length(), usize::MAX)?);
        }
        Ok(Some((note, Role::Head)))
    }

    fn crush_child(&self, legacy_t: bool, has_head: bool, actual: u16) -> Result<Parsed, FormatError> {
        let Some(head) = self.open_head(has_head) else {
            return Ok(None);
        };
        let n = self.n();
        if legacy_t {
            // Only reachable below version 8, through a `T` head.
            if n < minimum_length::HEIGHT {
                return Ok(None);
            }
            let mut note = self.note(NoteKind::Reserved12);
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.attribute = LongAttribute::Control;
            return Ok(Some((note, Role::Plain)));
        }
        if head.kind != NoteKind::AirCrush {
            return Ok(None);
        }
        let mut note = self.note(NoteKind::AirCrush);
        if self.modern() {
            if n < minimum_length::MODERN_HEIGHT {
                return Ok(None);
            }
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.attribute = LongAttribute::Control;
            return Ok(Some((note, Role::Plain)));
        }
        if n > minimum_length::LANES {
            self.lanes(&mut note)?;
            note.height = self.height()?;
        }
        note.attribute = if self.state.version >= CRUSH_CONTROL_ONLY_VERSION || actual == u16::from(b'c') { LongAttribute::Control } else { LongAttribute::Step };
        Ok(Some((note, Role::Plain)))
    }

    /// The open long note a child line belongs to.
    fn open_head(&self, has_head: bool) -> Option<&RawNote> {
        self.state.head.filter(|_| has_head).map(|h| &self.state.arena[h])
    }
}

/// The current colour numbering (`FUN_14004b0f0`), also used by v6-8 files.
fn crush_colour(c: i32) -> u8 {
    match c {
        1..=3 => c as u8,
        4 => 12,
        5 => 4,
        6 => 5,
        7 => 13,
        8 => 14,
        9 => 6,
        10 => 7,
        11 => 8,
        12 => 10,
        13 => 11,
        34 => 15,
        35 => CRUSH_COLOUR_NONE,
        _ => 0,
    }
}

/// Version 4 colour numbering: the current indices, with fewer colours.
fn colour_v4(c: i32) -> u8 {
    match c {
        1..=8 | 10 | 11 | 35 => c as u8,
        _ => 0,
    }
}

/// Version 5 colour numbering.
fn colour_v5(c: i32) -> u8 {
    match c {
        1..=3 => c as u8,
        4 => 12,
        5 => 4,
        6 => 5,
        7 => 13,
        8 => 6,
        9 => 7,
        10 => 8,
        11 => 10,
        12 => 11,
        35 => CRUSH_COLOUR_NONE,
        _ => 0,
    }
}

/// AIR-CRUSH interval text: `$` is head only, anything else is read like `_wtoi`.
fn crush_interval(s: &Units) -> i32 {
    if text::eq(s, "$") { CRUSH_HEAD_ONLY } else { text::int(s) }
}

/// ExTAP effect letter.
pub(super) fn extap_direction(c: u16) -> Direction {
    match u8::try_from(c) {
        Ok(b'A') => Direction::RotateLeft,
        Ok(b'C') => Direction::Center,
        Ok(b'D') => Direction::Down,
        Ok(b'I') => Direction::InOut,
        Ok(b'L') => Direction::Left,
        Ok(b'O') => Direction::OutIn,
        Ok(b'R') => Direction::Right,
        Ok(b'W') => Direction::RotateRight,
        _ => Direction::Up,
    }
}

/// FLICK effect letter.
pub(super) fn flick_direction(c: u16) -> Direction {
    match u8::try_from(c) {
        Ok(b'L') => Direction::Left,
        Ok(b'R') => Direction::Right,
        _ => Direction::Auto,
    }
}

/// AIR direction pair.
pub(super) fn air_direction(s: &Units) -> Direction {
    if text::eq(s, "DC") {
        Direction::Down
    } else if text::eq(s, "UL") {
        Direction::UpLeft
    } else if text::eq(s, "UR") {
        Direction::UpRight
    } else if text::eq(s, "DL") {
        Direction::DownLeft
    } else if text::eq(s, "DR") {
        Direction::DownRight
    } else {
        Direction::Up
    }
}
