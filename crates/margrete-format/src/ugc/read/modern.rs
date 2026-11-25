//! Note lines of `.ugc` version 4 and later: `#bar'tick:<letter><fields>` and `#offset><fields>`.
//!
//! Versions 4-8 are parsed by `FUN_140087180` and versions 9 and later by `FUN_1400896f0`. They
//! share the line grammar and differ in the lane encoding, the height width and a few letters.

// Rust guideline compliant 2026-10-09

use margrete_model::{CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Direction, ExAttr, LongAttr, NoteKind};

use super::raw::{Importer, Link, PRIORITY_AIR, RawNote, is_ground};
use super::text::{self, Units, base36, base62, substr};
use crate::error::FormatError;

/// Bias of the v9 base-62 lane digit; lane 0 is written as `G`.
const LANE_BIAS: i32 = 16;

/// Weight of the high base-36 height digit.
const HEIGHT_RADIX: i32 = 36;

/// Parses one note line (the first TAB token after `#`).
///
/// Lines that do not match `^([0-9']+)([:>])(\S*)$`, unknown letters, short fields and AIRs not
/// placed after a ground note are skipped silently, as in Margrete.
///
/// # Errors
///
/// Returns an error where Margrete throws or crashes: a field read past the end of the line,
/// or a child line before any long note.
pub(super) fn parse(st: &mut Importer, token: &Units, line: u64) -> Result<(), FormatError> {
    let Some((head, child, body)) = split_line(token) else {
        return Ok(());
    };
    let Some((&letter, fields)) = body.split_first() else {
        return Ok(());
    };
    let mut p = Parser { st, fields, line, position: text::Position::default() };
    let offset = if child {
        text::int(head)
    } else {
        p.position = text::position(head, line)?;
        0
    };

    // A line that is not a child of the open long note closes it.
    let (letter, actual) = if let Some(h) = p.st.head.filter(|_| child && p.st.head_open) {
        (child_letter(p.st.arena[h].kind, p.st.version), letter)
    } else {
        p.st.close_head();
        (letter, 0)
    };
    let has_head = p.st.head_open;
    let Some((note, role)) = p.letter(letter, actual, child, has_head)? else {
        return Ok(());
    };
    let linkage = match (child, role) {
        (true, _) => Link::Child { offset },
        (false, Role::Head) => Link::Head,
        (false, Role::Plain) => Link::Plain,
    };
    p.st.push(note, linkage, line)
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
        NoteKind::Reserved12 if version < 9 => b'T',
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
    st: &'a mut Importer,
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
        self.st.version >= 9
    }

    fn sub(&self, pos: usize, len: usize) -> Result<&Units, FormatError> {
        substr(self.fields, pos, len, self.line)
    }

    /// The single character at `pos`, or 0 when `pos` is the end.
    fn at(&self, pos: usize) -> Result<u16, FormatError> {
        Ok(self.sub(pos, 1)?.first().copied().unwrap_or(0))
    }

    fn digit(&self, pos: usize) -> Result<i32, FormatError> {
        Ok(base36(self.sub(pos, 1)?))
    }

    /// A note of `kind` at the line position.
    fn note(&self, kind: NoteKind) -> RawNote {
        let mut note = RawNote::new(kind);
        note.position = self.position;
        note
    }

    /// Reads the lane and width fields.
    fn lanes(&self, note: &mut RawNote) -> Result<(), FormatError> {
        note.x = if self.modern() { base62(self.sub(0, 1)?) - LANE_BIAS } else { self.digit(0)? };
        note.width = self.digit(1)?;
        Ok(())
    }

    /// Reads the height field that follows the width.
    fn height(&self) -> Result<i32, FormatError> {
        if self.modern() {
            Ok(base36(self.sub(2, 2)?))
        } else if self.st.high_precision {
            Ok(self.digit(3)?.wrapping_add(self.digit(2)?.wrapping_mul(HEIGHT_RADIX)))
        } else {
            self.digit(2)
        }
    }

    /// Width in characters of the v4-8 height field.
    fn height_len(&self) -> usize {
        1 + usize::from(self.st.high_precision)
    }

    fn letter(&mut self, letter: u16, actual: u16, child: bool, has_head: bool) -> Result<Parsed, FormatError> {
        let Ok(letter) = u8::try_from(letter) else {
            return Ok(None);
        };
        let n = self.n();
        let plain = |note| Ok(Some((note, Role::Plain)));
        match letter {
            b't' | b'd' if n >= 2 => {
                let mut note = self.note(if letter == b't' { NoteKind::Tap } else { NoteKind::Damage });
                self.lanes(&mut note)?;
                plain(note)
            }
            b'x' if n >= 3 => {
                let mut note = self.note(NoteKind::ExTap);
                self.lanes(&mut note)?;
                note.direction = extap_direction(self.at(2)?);
                plain(note)
            }
            b'f' if n >= 3 => {
                let mut note = self.note(NoteKind::Flick);
                self.lanes(&mut note)?;
                note.direction = flick_direction(self.at(2)?);
                plain(note)
            }
            b'c' => plain(self.note(NoteKind::Click)),
            b'a' if n >= 5 => {
                let mut note = self.note(NoteKind::Air);
                self.lanes(&mut note)?;
                note.prev_kind = self.st.last_kind;
                if !is_ground(note.prev_kind) {
                    return Ok(None);
                }
                note.direction = air_direction(self.sub(2, 2)?);
                if self.at(4)? == u16::from(b'I') {
                    note.ex_attr = ExAttr::Invert;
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
        let min = if self.modern() { 2 + usize::from(slide) } else { 2 };
        if self.n() < min {
            return Ok(None);
        }
        let mut note = self.note(if slide { NoteKind::Slide } else { NoteKind::Hold });
        note.attr = LongAttr::Begin;
        self.lanes(&mut note)?;
        if slide && self.modern() {
            // Only "no colour" and the "none" colour 35 survive (`FUN_1400896f0`).
            let colour = crush_colour(self.digit(2)?);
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
                note.attr = LongAttr::Step;
                note.x = head.x;
                note.width = head.width;
                Ok(Some((note, Role::Plain)))
            }
            NoteKind::Slide if self.n() >= 2 => {
                let mut note = self.note(NoteKind::Slide);
                self.lanes(&mut note)?;
                note.attr = match u8::try_from(actual) {
                    Ok(b'c') => LongAttr::Control,
                    Ok(b'v') => LongAttr::CurveControl,
                    _ => LongAttr::Step,
                };
                Ok(Some((note, Role::Plain)))
            }
            _ => Ok(None),
        }
    }

    fn air_long_head(&mut self, slide: bool) -> Result<Parsed, FormatError> {
        let n = self.n();
        let v = self.st.version;
        let kind = if slide { NoteKind::AirSlide } else { NoteKind::AirHold };
        let with_height = |p: &Self| slide || !p.modern() && v < 8;
        if !self.modern() && v < 5 {
            // Version 4 writes the AIR-HOLD/AIR-SLIDE without the AIR under it.
            if n <= 2 {
                return Ok(None);
            }
            let mut note = self.note(kind);
            note.attr = LongAttr::Begin;
            self.lanes(&mut note)?;
            note.height = self.height()?;
            return Ok(Some((note, Role::Head)));
        }
        let min = if self.modern() {
            if slide { 5 } else { 3 }
        } else if v > 7 {
            3
        } else {
            4
        };
        if n < min {
            return Ok(None);
        }
        let mut air = self.note(NoteKind::Air);
        self.lanes(&mut air)?;
        air.prev_kind = self.st.last_kind;
        if !is_ground(air.prev_kind) {
            return Ok(None);
        }
        air.direction = Direction::Up;
        let invert_at =
            if self.modern() { if slide { 4 } else { 2 } } else { self.height_len() + if slide || v < 8 { 2 } else { 1 } };
        if self.at(invert_at)? == u16::from(b'I') {
            air.ex_attr = ExAttr::Invert;
        }
        air.priority = PRIORITY_AIR;
        air.timeline = self.st.timeline;
        // The head is a copy of the AIR (`FUN_14008d440`), so it keeps the AIR's invert flag,
        // priority and previous kind.
        let mut note = air.clone();
        self.st.push_bare(air);
        note.kind = kind;
        note.attr = LongAttr::Begin;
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
        let attr = if actual == u16::from(b'c') { LongAttr::Control } else { LongAttr::Step };
        match head.kind {
            NoteKind::AirHold => {
                let mut note = self.note(NoteKind::AirHold);
                note.x = head.x;
                note.width = head.width;
                note.attr = attr;
                Ok(Some((note, Role::Plain)))
            }
            NoteKind::AirSlide if self.n() >= if self.modern() { 4 } else { 3 } => {
                let mut note = self.note(NoteKind::AirSlide);
                self.lanes(&mut note)?;
                note.height = self.height()?;
                note.attr = attr;
                Ok(Some((note, Role::Plain)))
            }
            _ => Ok(None),
        }
    }

    fn crush_head(&self, legacy_t: bool) -> Result<Parsed, FormatError> {
        let n = self.n();
        let v = self.st.version;
        if legacy_t && (self.modern() || v > 7) {
            return Ok(None);
        }
        let mut note = self.note(if legacy_t { NoteKind::Reserved12 } else { NoteKind::AirCrush });
        note.attr = LongAttr::Begin;
        if self.modern() {
            if n < 8 {
                return Ok(None);
            }
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.variation = crush_colour(self.digit(4)?);
            note.ex_attr = match u8::try_from(self.at(5)?) {
                Ok(b'Y') => ExAttr::AxisY,
                Ok(b'Z') => ExAttr::AxisZ,
                _ => ExAttr::None,
            };
            // Index 6 is a `,` separator that Margrete does not check.
            note.crush_interval = crush_interval(self.sub(7, usize::MAX)?);
            return Ok(Some((note, Role::Head)));
        }
        if n < 4 {
            return Ok(None);
        }
        self.lanes(&mut note)?;
        note.height = self.height()?;
        let colour = self.digit(2 + self.height_len())?;
        note.variation = match v {
            4 => colour_v4(colour),
            5 => colour_v5(colour),
            _ => crush_colour(colour),
        };
        if v < 8 {
            if !legacy_t {
                note.ex_attr = ExAttr::HasNote;
            }
        } else {
            note.crush_interval = crush_interval(self.sub(4 + self.height_len(), usize::MAX)?);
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
            if n < 3 {
                return Ok(None);
            }
            let mut note = self.note(NoteKind::Reserved12);
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.attr = LongAttr::Control;
            return Ok(Some((note, Role::Plain)));
        }
        if head.kind != NoteKind::AirCrush {
            return Ok(None);
        }
        let mut note = self.note(NoteKind::AirCrush);
        if self.modern() {
            if n < 4 {
                return Ok(None);
            }
            self.lanes(&mut note)?;
            note.height = self.height()?;
            note.attr = LongAttr::Control;
            return Ok(Some((note, Role::Plain)));
        }
        if n > 2 {
            self.lanes(&mut note)?;
            note.height = self.height()?;
        }
        note.attr = if self.st.version >= 8 || actual == u16::from(b'c') { LongAttr::Control } else { LongAttr::Step };
        Ok(Some((note, Role::Plain)))
    }

    /// The open long note a child line belongs to.
    fn open_head(&self, has_head: bool) -> Option<&RawNote> {
        self.st.head.filter(|_| has_head).map(|h| &self.st.arena[h])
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
