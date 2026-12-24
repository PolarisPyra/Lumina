//! `BEGIN NOTES` lines of the `MGCF0` text chart (`FUN_14005f1d0`).

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Direction, ExAttribute, LongAttribute, Note, NoteKind, Tick};

use super::lexer;
use chunithm_charting::format_error::FormatError;

/// Text heights are in AIR units; the model stores tenths (`DAT_1403986d0`).
const HEIGHT_SCALE: f64 = 10.0;

/// The only height an `H` (AIR-HOLD) note may have; any other height makes it an AIR-SLIDE.
const AIR_HOLD_HEIGHT: i32 = 80;

/// Columns of a note line, in file order.
mod column {
    /// Depth dots followed by the type letter.
    pub const TYPE: usize = 0;
    pub const LONG_ATTRIBUTE: usize = 1;
    pub const DIRECTION: usize = 2;
    pub const EX_ATTRIBUTE: usize = 3;
    pub const TICK: usize = 4;
    pub const X: usize = 5;
    pub const WIDTH: usize = 6;
    pub const HEIGHT: usize = 7;
    pub const TIMELINE: usize = 8;
}

/// Columns before the variation column: type, sub, direction, ex, tick, x, width, height, timeline.
const BASE_COLUMNS: usize = 9;

/// Column holding the AIR-CRUSH interval, when present.
const CRUSH_COLUMN: usize = 10;

/// Builds the note forest from `NOTES` lines, which give each note's depth explicitly.
#[derive(Debug, Default)]
pub(super) struct NoteBuilder {
    /// `stack[d]` is the path (indices from the roots) of the latest note at depth `d`.
    stack: Vec<Vec<usize>>,
}

impl NoteBuilder {
    /// Handles one `NOTES` line; malformed lines are skipped as Margrete does.
    ///
    /// Fails only when a child line appears before any top-level note, where Margrete would
    /// dereference a null parent.
    pub(super) fn line(&mut self, notes: &mut Vec<Note>, token: &[&str], version: i32, line_no: u64) -> Result<(), FormatError> {
        // Margrete checks the column count only for versions 1 and 2 and reads past the end of
        // the line otherwise; requiring the columns it reads avoids that.
        let needed = if version == 1 { BASE_COLUMNS } else { BASE_COLUMNS + 1 };
        if token.len() < needed {
            return Ok(());
        }
        let depth = token[column::TYPE].bytes().take_while(|b| *b == b'.').count();
        // Margrete keeps one null entry in its stack before the first note, hence the `+ 1`.
        if depth > self.stack.len().max(1) {
            return Ok(());
        }
        let Some(note) = parse(token, depth, version) else {
            return Ok(());
        };

        let path = if depth == 0 {
            notes.push(note);
            vec![notes.len() - 1]
        } else {
            let Some(parent_path) = self.stack.get(depth - 1) else {
                return Err(FormatError::malformed("child note appears before any top-level note", line_no));
            };
            let parent = node_mut(notes, parent_path);
            parent.children.push(note);
            let mut path = parent_path.clone();
            path.push(parent.children.len() - 1);
            path
        };
        self.stack.truncate(depth);
        self.stack.push(path);
        Ok(())
    }
}

fn node_mut<'a>(roots: &'a mut [Note], path: &[usize]) -> &'a mut Note {
    let (first, rest) = path.split_first().expect("note path is never empty");
    rest.iter().fold(&mut roots[*first], |node, i| &mut node.children[*i])
}

/// Parses the columns of one note line; `None` for an unknown type letter.
fn parse(token: &[&str], depth: usize, version: i32) -> Option<Note> {
    let kind = kind(&token[column::TYPE][depth..])?;
    let mut note = Note::new(kind, long_attribute(token[column::LONG_ATTRIBUTE]), Tick(lexer::integer(token[column::TICK])), lexer::integer(token[column::X]), lexer::integer(token[column::WIDTH]));
    note.direction = direction(token[column::DIRECTION]);
    note.ex_attribute = ex_attribute(token[column::EX_ATTRIBUTE]);
    note.height = (lexer::float(token[column::HEIGHT]) * HEIGHT_SCALE) as i32;
    note.timeline = lexer::integer(token[column::TIMELINE]);
    note.crush_interval = token.get(CRUSH_COLUMN).map_or(0, |t| lexer::integer(t));
    if kind == NoteKind::AirHold && note.height != AIR_HOLD_HEIGHT {
        note.kind = NoteKind::AirSlide;
    }
    if version >= 2 || version == 0 {
        // The variation column is an int; the model keeps the low byte, as `.mgxc` does.
        note.variation = lexer::integer(token[BASE_COLUMNS]) as u8;
    }
    Some(note)
}

fn kind(letter: &str) -> Option<NoteKind> {
    Some(match letter {
        "t" => NoteKind::Tap,
        "e" => NoteKind::ExTap,
        "f" => NoteKind::Flick,
        "d" => NoteKind::Damage,
        "h" => NoteKind::Hold,
        "s" => NoteKind::Slide,
        "a" => NoteKind::Air,
        "H" => NoteKind::AirHold,
        "S" => NoteKind::AirSlide,
        "C" => NoteKind::AirCrush,
        "c" => NoteKind::Click,
        _ => return None,
    })
}

fn long_attribute(code: &str) -> LongAttribute {
    match code {
        "BG" => LongAttribute::Begin,
        "ST" => LongAttribute::Step,
        "LC" => LongAttribute::Control,
        "CC" => LongAttribute::CurveControl,
        "EN" => LongAttribute::End,
        "EX" => LongAttribute::EndNoAction,
        _ => LongAttribute::None,
    }
}

fn direction(code: &str) -> Direction {
    match code {
        "A" => Direction::Auto,
        "U" => Direction::Up,
        "D" => Direction::Down,
        "C" => Direction::Center,
        "L" => Direction::Left,
        "R" => Direction::Right,
        "UL" => Direction::UpLeft,
        "UR" => Direction::UpRight,
        "DL" => Direction::DownLeft,
        "DR" => Direction::DownRight,
        "RL" => Direction::RotateLeft,
        "RR" => Direction::RotateRight,
        "IO" => Direction::InOut,
        "OI" => Direction::OutIn,
        _ => Direction::None,
    }
}

/// There is no text code for `ExAttribute::ExJudge`; Margrete cannot express it in this format.
fn ex_attribute(code: &str) -> ExAttribute {
    match code {
        "IV" => ExAttribute::Invert,
        "AT" => ExAttribute::HasNote,
        "TY" => ExAttribute::AxisY,
        "TZ" => ExAttribute::AxisZ,
        _ => ExAttribute::None,
    }
}
