//! `BEGIN NOTES` lines of the `MGCF0` text chart (`FUN_14005f1d0`).

// Rust guideline compliant 2026-10-09

use margrete_model::{Direction, ExAttr, LongAttr, Note, NoteKind, Tick};

use super::lex;
use crate::error::FormatError;

/// Text heights are in AIR units; the model stores tenths (`DAT_1403986d0`).
const HEIGHT_SCALE: f64 = 10.0;

/// The only height an `H` (AIR-HOLD) note may have; any other height makes it an AIR-SLIDE.
const AIR_HOLD_HEIGHT: i32 = 80;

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
    pub(super) fn line(&mut self, notes: &mut Vec<Note>, tok: &[&str], version: i32, line_no: u64) -> Result<(), FormatError> {
        // Margrete checks the column count only for versions 1 and 2 and reads past the end of
        // the line otherwise; requiring the columns it reads avoids that.
        let needed = if version == 1 { BASE_COLUMNS } else { BASE_COLUMNS + 1 };
        if tok.len() < needed {
            return Ok(());
        }
        let depth = tok[0].bytes().take_while(|b| *b == b'.').count();
        // Margrete keeps one null entry in its stack before the first note, hence the `+ 1`.
        if depth > self.stack.len().max(1) {
            return Ok(());
        }
        let Some(note) = parse(tok, depth, version) else {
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
fn parse(tok: &[&str], depth: usize, version: i32) -> Option<Note> {
    let kind = kind(&tok[0][depth..])?;
    let mut note = Note::new(kind, long_attr(tok[1]), Tick(lex::int(tok[4])), lex::int(tok[5]), lex::int(tok[6]));
    note.direction = direction(tok[2]);
    note.ex_attr = ex_attr(tok[3]);
    note.height = (lex::float(tok[7]) * HEIGHT_SCALE) as i32;
    note.timeline = lex::int(tok[8]);
    note.crush_interval = tok.get(CRUSH_COLUMN).map_or(0, |t| lex::int(t));
    if kind == NoteKind::AirHold && note.height != AIR_HOLD_HEIGHT {
        note.kind = NoteKind::AirSlide;
    }
    if version >= 2 || version == 0 {
        // The variation column is an int; the model keeps the low byte, as `.mgxc` does.
        note.variation = lex::int(tok[BASE_COLUMNS]) as u8;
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

fn long_attr(code: &str) -> LongAttr {
    match code {
        "BG" => LongAttr::Begin,
        "ST" => LongAttr::Step,
        "LC" => LongAttr::Control,
        "CC" => LongAttr::CurveControl,
        "EN" => LongAttr::End,
        "EX" => LongAttr::EndNoAction,
        _ => LongAttr::None,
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

/// There is no text code for `ExAttr::ExJudge`; Margrete cannot express it in this format.
fn ex_attr(code: &str) -> ExAttr {
    match code {
        "IV" => ExAttr::Invert,
        "AT" => ExAttr::HasNote,
        "TY" => ExAttr::AxisY,
        "TZ" => ExAttr::AxisZ,
        _ => ExAttr::None,
    }
}
