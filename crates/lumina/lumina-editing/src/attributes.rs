//! Attribute Editing Mode: the menu a click on a note opens, and what its entries change
//! (`FUN_1400e4090`, menu 509).
//!
//! The clicked note picks one of the menu's eleven popups ([`Popup::of`]). An entry applies to
//! the clicked note, or to every selected note when the clicked note is selected
//! ([`targets`]); each entry only changes the targets it is meant for, such as notes of the
//! clicked note's kind. `docs/editing.md` (Attribute Editing Mode) has the details.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{CRUSH_COLOUR_NONE, CRUSH_HEAD_ONLY, Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind};

use crate::{NotePath, Object, Selection};

/// The first entry of a group of choices in the popups (the first direction, "Has Note", "Step").
pub const FIRST: u16 = 8000;
/// "Head Only" of an AIR-CRUSH begin.
pub const HEAD_ONLY: u16 = 8002;
/// "AIR-CRUSH interval": asks for the interval in dialog 571; see [`set_crush_interval`].
/// Only in [`Popup::AirCrush`]: other popups use the same id for other entries.
pub const CRUSH_INTERVAL: u16 = 8003;
/// "Invert" of an AIR.
pub const INVERT: u16 = 8009;
/// "X Axis (Normal)", "Y Axis" and "Z Axis" of an AIR-CRUSH begin.
pub const AXIS_X: u16 = 8009;
pub const AXIS_Y: u16 = 8010;
pub const AXIS_Z: u16 = 8011;
/// "Translate" to TAP, ExTAP, FLICK and DAMAGE.
pub const TRANSLATE: [u16; 4] = [8019, 8020, 8021, 8022];
/// The first line color entry ("Normal"); an entry's color is its id less this one.
pub const FIRST_COLOR: u16 = 32965;
/// "Sky" in the SLIDE begin popup.
pub const SKY: u16 = 32970;
/// "Transparent", the last line color.
pub const TRANSPARENT: u16 = 33000;

/// "No Note" of an AIR-CRUSH begin.
const NO_NOTE: u16 = 8001;
/// Number of ids from [`FIRST`] that the AIR, end and step popups take as theirs.
const CHOICES: u16 = 30;
/// The kinds the Translate entries give, in their order.
const TRANSLATED: [NoteKind; 4] = [NoteKind::Tap, NoteKind::ExTap, NoteKind::Flick, NoteKind::Damage];
/// The directions of the ExTAP, FLICK and AIR entries, from [`FIRST`].
const EX_TAP_DIRECTIONS: [Direction; 8] = [
    Direction::Up,
    Direction::Down,
    Direction::Center,
    Direction::Left,
    Direction::Right,
    Direction::RotateLeft,
    Direction::RotateRight,
    Direction::InOut,
];
const FLICK_DIRECTIONS: [Direction; 3] = [Direction::Auto, Direction::Left, Direction::Right];
const AIR_DIRECTIONS: [Direction; 6] =
    [Direction::Up, Direction::UpLeft, Direction::UpRight, Direction::Down, Direction::DownLeft, Direction::DownRight];

/// One of the popups of menu 509, in the menu's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    /// `[AIR]`: direction and Invert.
    Air,
    /// `[EXT]`: background effect and Translate.
    ExTap,
    /// `[FLK]`: effect direction during autoplay and Translate.
    Flick,
    /// `[HAS_NOTE}`: whether an AIR-HOLD, AIR-SLIDE or AIR-CRUSH end has a note.
    HasNote,
    /// `[ATB]`: judgement, axis and line color of an AIR-CRUSH.
    AirCrush,
    /// `[AIR_STR]`: Invert of an AIR that heads an AIR-HOLD or AIR-SLIDE.
    AirString,
    /// `[SLD]`: step or control.
    Step,
    /// `[NONE]`: "There are no changeable attributes".
    None,
    /// `[TAP]`: Translate.
    Tap,
    /// `[DMG]`: Translate.
    Damage,
    /// `[SLD_BGN]`: line color of a SLIDE.
    SlideBegin,
}

impl Popup {
    /// The popup a click on `note` opens.
    #[must_use]
    pub fn of(note: &Note) -> Self {
        match (note.kind, note.long_attribute) {
            (NoteKind::Tap, _) => Self::Tap,
            (NoteKind::ExTap, _) => Self::ExTap,
            (NoteKind::Flick, _) => Self::Flick,
            (NoteKind::Damage, _) => Self::Damage,
            (NoteKind::Air, _) if heads_string(note) => Self::AirString,
            (NoteKind::Air, _) => Self::Air,
            (NoteKind::AirHold | NoteKind::AirSlide, LongAttribute::End | LongAttribute::EndNoAction)
            | (NoteKind::AirCrush, LongAttribute::End) => Self::HasNote,
            (NoteKind::AirCrush, LongAttribute::Begin) => Self::AirCrush,
            (NoteKind::Slide | NoteKind::AirSlide, LongAttribute::Step | LongAttribute::Control) => Self::Step,
            (NoteKind::Slide, LongAttribute::Begin) => Self::SlideBegin,
            _ => Self::None,
        }
    }

    /// Place of the popup in menu 509.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }
}

/// How an entry is marked when its popup opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// The chosen entry of a group (`CheckMenuRadioItem`).
    Radio,
    /// A checked entry (`CheckMenuItem`).
    Check,
}

/// The marked entries of the popup of the note at `clicked`.
///
/// A group whose value has no entry, such as an ExTAP without a direction, has none marked.
/// Margrete keeps one copy of the menu, so there the entry marked the last time stays marked.
#[must_use]
pub fn marks(chart: &Chart, clicked: &NotePath) -> Vec<(u16, Mark)> {
    let Some(note) = clicked.get(&chart.notes) else { return Vec::new() };
    let radio = |id: u16| (id, Mark::Radio);
    let direction = |table: &[Direction]| table.iter().position(|&d| d == note.direction).map(|i| radio(entry(i)));
    let translate = |kind: NoteKind| TRANSLATED.iter().position(|&k| k == kind).map(|i| radio(TRANSLATE[i]));
    match Popup::of(note) {
        Popup::Tap | Popup::Damage => translate(note.kind).into_iter().collect(),
        Popup::ExTap => direction(&EX_TAP_DIRECTIONS).into_iter().chain(translate(note.kind)).collect(),
        Popup::Flick => direction(&FLICK_DIRECTIONS).into_iter().chain(translate(note.kind)).collect(),
        Popup::Air => {
            let invert = (note.ex_attribute == ExAttribute::Invert).then_some((INVERT, Mark::Check));
            direction(&AIR_DIRECTIONS).into_iter().chain(invert).collect()
        }
        Popup::AirString => (note.ex_attribute == ExAttribute::Invert).then_some((INVERT, Mark::Check)).into_iter().collect(),
        Popup::HasNote if note.kind == NoteKind::AirCrush => {
            let interval = parent(chart, clicked).map_or(0, |begin| begin.crush_interval);
            vec![radio(if end_has_note(interval) { FIRST } else { FIRST + 1 })]
        }
        Popup::HasNote => vec![radio(if note.long_attribute == LongAttribute::End { FIRST } else { FIRST + 1 })],
        Popup::AirCrush => {
            let judgement = match note.crush_interval {
                CRUSH_HEAD_ONLY => HEAD_ONLY,
                0 => FIRST + 1,
                _ => FIRST,
            };
            let axis = match note.ex_attribute {
                ExAttribute::AxisY => AXIS_Y,
                ExAttribute::AxisZ => AXIS_Z,
                _ => AXIS_X,
            };
            vec![radio(judgement), radio(axis), radio(FIRST_COLOR + u16::from(note.variation))]
        }
        Popup::Step => vec![radio(if note.long_attribute == LongAttribute::Step { FIRST } else { FIRST + 1 })],
        Popup::SlideBegin => vec![radio(if note.variation == CRUSH_COLOUR_NONE { TRANSPARENT } else { SKY })],
        Popup::None => Vec::new(),
    }
}

/// The notes an entry applies to: every selected note when `clicked` is selected, else `clicked`.
#[must_use]
pub fn targets(selection: &Selection, clicked: &NotePath) -> Vec<NotePath> {
    if selection.contains(&Object::Note(clicked.clone())) { selection.notes().cloned().collect() } else { vec![clicked.clone()] }
}

/// Applies the entry `id` of the popup of the note at `clicked` to `targets`.
///
/// `interval` is the AIR-CRUSH interval of the toolbar, which "Has Note" gives an AIR-CRUSH.
/// [`CRUSH_INTERVAL`] changes nothing here; the caller asks for the interval and calls
/// [`set_crush_interval`]. Ids the popup does not handle, such as Cancel, change nothing.
pub fn apply(chart: &mut Chart, targets: &[NotePath], clicked: &NotePath, id: u16, interval: i32) {
    let Some(note) = clicked.get(&chart.notes) else { return };
    let (kind, popup, inverted) = (note.kind, Popup::of(note), note.ex_attribute == ExAttribute::Invert);
    let choice = id.checked_sub(FIRST).filter(|&c| c < CHOICES).map(usize::from);
    let translated = TRANSLATE.iter().position(|&t| t == id).map(|i| TRANSLATED[i]).filter(|&k| k != kind);
    let mut each = |filter: &dyn Fn(&Note) -> bool, change: &dyn Fn(&mut Note)| {
        for path in targets {
            if let Some(note) = path.get_mut(&mut chart.notes).filter(|n| filter(n)) {
                change(note);
            }
        }
    };
    let same_kind = |n: &Note| n.kind == kind;
    match popup {
        Popup::Tap | Popup::Damage => {
            if let Some(to) = translated {
                each(&same_kind, &|n| n.kind = to);
            }
        }
        Popup::ExTap | Popup::Flick => {
            let table: &[Direction] = if popup == Popup::ExTap { &EX_TAP_DIRECTIONS } else { &FLICK_DIRECTIONS };
            if let Some(&direction) = choice.and_then(|c| table.get(c)) {
                each(&same_kind, &|n| n.direction = direction);
            } else if let Some(to) = translated {
                each(&same_kind, &|n| n.kind = to);
            }
        }
        Popup::Air | Popup::AirString if choice.is_some() => {
            let is_air = |n: &Note| n.kind == NoteKind::Air;
            if id == INVERT {
                let ex_attribute = if inverted { ExAttribute::None } else { ExAttribute::Invert };
                each(&is_air, &|n| n.ex_attribute = ex_attribute);
            } else {
                // Ids of the range without an entry give the table's first direction.
                let direction = choice.and_then(|c| AIR_DIRECTIONS.get(c)).copied().unwrap_or(Direction::Up);
                each(&|n| is_air(n) && !heads_string(n), &|n| n.direction = direction);
            }
        }
        Popup::HasNote if choice.is_some() => has_note(chart, targets, id == FIRST, interval),
        Popup::AirCrush => air_crush(chart, targets, id, interval),
        Popup::Step if choice.is_some() => {
            let long_attribute = if id == FIRST { LongAttribute::Step } else { LongAttribute::Control };
            each(&|n| same_kind(n) && matches!(n.long_attribute, LongAttribute::Step | LongAttribute::Control), &|n| n.long_attribute = long_attribute);
        }
        Popup::SlideBegin if (FIRST_COLOR..=TRANSPARENT).contains(&id) => {
            let variation = if id == TRANSPARENT { CRUSH_COLOUR_NONE } else { 0 };
            each(&|n| n.kind == NoteKind::Slide && n.long_attribute == LongAttribute::Begin, &|n| n.variation = variation);
        }
        _ => {}
    }
}

/// Gives every AIR-CRUSH begin of `targets` the judgement interval `interval`, as "AIR-CRUSH
/// interval" does when its dialog is confirmed.
pub fn set_crush_interval(chart: &mut Chart, targets: &[NotePath], interval: i32) {
    for path in targets {
        if let Some(note) = path.get_mut(&mut chart.notes).filter(|n| is_crush(n, LongAttribute::Begin)) {
            note.crush_interval = interval;
        }
    }
}

/// "Has Note" (`has`) or "No Note" from the end popup.
fn has_note(chart: &mut Chart, targets: &[NotePath], has: bool, interval: i32) {
    for path in targets {
        let Some(note) = path.get(&chart.notes) else { continue };
        if matches!(note.kind, NoteKind::AirHold | NoteKind::AirSlide)
            && matches!(note.long_attribute, LongAttribute::End | LongAttribute::EndNoAction)
        {
            let long_attribute = if has { LongAttribute::End } else { LongAttribute::EndNoAction };
            if let Some(note) = path.get_mut(&mut chart.notes) {
                note.long_attribute = long_attribute;
            }
        } else if is_crush(note, LongAttribute::Begin) {
            if has != (note.crush_interval != 0) {
                let value = if has { interval } else { 0 };
                if let Some(note) = path.get_mut(&mut chart.notes) {
                    note.crush_interval = value;
                }
            }
        } else if is_crush(note, LongAttribute::End) {
            set_end_parent(chart, path, has, interval);
        }
    }
}

/// An entry of the AIR-CRUSH begin popup.
fn air_crush(chart: &mut Chart, targets: &[NotePath], id: u16, interval: i32) {
    let judgement = match id {
        FIRST => Some(interval),
        NO_NOTE => Some(0),
        HEAD_ONLY => Some(CRUSH_HEAD_ONLY),
        _ => None,
    };
    let axis = match id {
        AXIS_X => Some(ExAttribute::None),
        AXIS_Y => Some(ExAttribute::AxisY),
        AXIS_Z => Some(ExAttribute::AxisZ),
        _ => None,
    };
    let color = id.checked_sub(FIRST_COLOR).and_then(|c| u8::try_from(c).ok()).filter(|&c| c <= CRUSH_COLOUR_NONE);
    for path in targets {
        let Some(note) = path.get(&chart.notes) else { continue };
        let (begin, end) = (is_crush(note, LongAttribute::Begin), is_crush(note, LongAttribute::End));
        if let Some(value) = judgement {
            if end {
                set_end_parent(chart, path, id == FIRST, interval);
            } else if let Some(note) = path.get_mut(&mut chart.notes).filter(|_| begin) {
                note.crush_interval = value;
            }
        } else if let Some(note) = path.get_mut(&mut chart.notes).filter(|_| begin) {
            if let Some(ex_attribute) = axis {
                note.ex_attribute = ex_attribute;
            } else if let Some(color) = color {
                note.variation = color;
            }
        }
    }
}

/// "Has Note" (`has`) or not, given at the AIR-CRUSH end `path`: changes its begin's interval
/// to `interval`, or to head only, if the begin is judged otherwise.
fn set_end_parent(chart: &mut Chart, path: &NotePath, has: bool, interval: i32) {
    let Some(begin) = parent_path(path).and_then(|p| p.get_mut(&mut chart.notes)) else { return };
    if has != end_has_note(begin.crush_interval) {
        begin.crush_interval = if has { interval } else { CRUSH_HEAD_ONLY };
    }
}

/// Whether an AIR-CRUSH whose begin has `interval` counts as having notes at its end.
fn end_has_note(interval: i32) -> bool {
    (1..CRUSH_HEAD_ONLY).contains(&interval)
}

fn is_crush(note: &Note, long_attribute: LongAttribute) -> bool {
    note.kind == NoteKind::AirCrush && note.long_attribute == long_attribute
}

/// Whether the AIR `note` heads an AIR-HOLD or AIR-SLIDE.
fn heads_string(note: &Note) -> bool {
    note.children
        .iter()
        .any(|child| matches!(child.kind, NoteKind::AirHold | NoteKind::AirSlide) && child.long_attribute == LongAttribute::Begin)
}

fn parent_path(path: &NotePath) -> Option<NotePath> {
    (path.0.len() > 1).then(|| NotePath(path.0[..path.0.len() - 1].to_vec()))
}

fn parent<'a>(chart: &'a Chart, path: &NotePath) -> Option<&'a Note> {
    parent_path(path)?.get(&chart.notes)
}

/// The id of the `index`th entry of a group starting at [`FIRST`].
fn entry(index: usize) -> u16 {
    FIRST + u16::try_from(index).unwrap_or(u16::MAX - FIRST)
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::Tick;

    use super::*;

    fn note(kind: NoteKind, long_attribute: LongAttribute) -> Note {
        Note::new(kind, long_attribute, Tick(0), 0, 4)
    }

    fn chart(notes: Vec<Note>) -> Chart {
        let mut chart = Chart::new_default();
        chart.notes = notes;
        chart
    }

    fn crush(interval: i32) -> Note {
        let mut begin = note(NoteKind::AirCrush, LongAttribute::Begin);
        begin.crush_interval = interval;
        begin.children.push(note(NoteKind::AirCrush, LongAttribute::End));
        begin
    }

    #[test]
    fn picks_the_popup_of_the_note() {
        let mut air = note(NoteKind::Air, LongAttribute::None);
        assert_eq!(Popup::of(&air), Popup::Air);
        air.children.push(note(NoteKind::AirHold, LongAttribute::Begin));
        assert_eq!(Popup::of(&air), Popup::AirString);
        assert_eq!(Popup::of(&note(NoteKind::AirSlide, LongAttribute::Control)), Popup::Step);
        assert_eq!(Popup::of(&note(NoteKind::AirSlide, LongAttribute::Begin)), Popup::None);
        assert_eq!(Popup::of(&note(NoteKind::Hold, LongAttribute::Begin)), Popup::None);
        assert_eq!(Popup::of(&note(NoteKind::AirCrush, LongAttribute::End)), Popup::HasNote);
        assert_eq!(Popup::SlideBegin.index(), 10);
    }

    #[test]
    fn translates_only_notes_of_the_clicked_kind() {
        let mut flick = note(NoteKind::Flick, LongAttribute::None);
        flick.direction = Direction::Left;
        let mut c = chart(vec![flick, note(NoteKind::Tap, LongAttribute::None), note(NoteKind::Flick, LongAttribute::None)]);
        let targets = [NotePath::root(0), NotePath::root(1), NotePath::root(2)];
        apply(&mut c, &targets, &NotePath::root(0), TRANSLATE[1], 0);
        let kinds: Vec<_> = c.notes.iter().map(|n| n.kind).collect();
        assert_eq!(kinds, [NoteKind::ExTap, NoteKind::Tap, NoteKind::ExTap]);
        assert_eq!(c.notes[0].direction, Direction::Left);
        // The FLICK's Left is also one of the ExTAP's directions.
        assert_eq!(marks(&c, &NotePath::root(0)), [(FIRST + 3, Mark::Radio), (TRANSLATE[1], Mark::Radio)]);
    }

    #[test]
    fn sets_directions_and_inverts_from_the_clicked_air() {
        let mut string = note(NoteKind::Air, LongAttribute::None);
        string.children.push(note(NoteKind::AirSlide, LongAttribute::Begin));
        let mut inverted = note(NoteKind::Air, LongAttribute::None);
        inverted.ex_attribute = ExAttribute::Invert;
        let mut c = chart(vec![note(NoteKind::Air, LongAttribute::None), string, inverted]);
        let targets = [NotePath::root(0), NotePath::root(1), NotePath::root(2)];
        apply(&mut c, &targets, &NotePath::root(0), FIRST + 4, 0);
        let directions: Vec<_> = c.notes.iter().map(|n| n.direction).collect();
        assert_eq!(directions, [Direction::DownLeft, Direction::None, Direction::DownLeft]);
        apply(&mut c, &targets, &NotePath::root(0), INVERT, 0);
        assert!(c.notes.iter().all(|n| n.ex_attribute == ExAttribute::Invert));
        assert_eq!(marks(&c, &NotePath::root(0)), [(FIRST + 4, Mark::Radio), (INVERT, Mark::Check)]);
    }

    #[test]
    fn has_note_changes_ends_and_crush_intervals() {
        let mut c = chart(vec![note(NoteKind::AirHold, LongAttribute::End), crush(0), crush(CRUSH_HEAD_ONLY)]);
        let end = NotePath::root(1).child(0);
        let targets = [NotePath::root(0), end.clone(), NotePath::root(2)];
        apply(&mut c, &targets, &NotePath::root(0), FIRST + 1, 240);
        assert_eq!(c.notes[0].long_attribute, LongAttribute::EndNoAction);
        // The begin at 2 counts as having a note, so No Note turns it off.
        assert_eq!(c.notes[2].crush_interval, 0);
        apply(&mut c, &targets, &NotePath::root(0), FIRST, 240);
        assert_eq!((c.notes[0].long_attribute, c.notes[1].crush_interval, c.notes[2].crush_interval), (LongAttribute::End, 240, 240));
        assert_eq!(marks(&c, &end), [(FIRST, Mark::Radio)]);
        apply(&mut c, std::slice::from_ref(&end), &end, FIRST + 1, 240);
        assert_eq!(c.notes[1].crush_interval, CRUSH_HEAD_ONLY);
    }

    #[test]
    fn edits_air_crush_begins() {
        let mut c = chart(vec![crush(240), note(NoteKind::Tap, LongAttribute::None)]);
        let targets = [NotePath::root(0), NotePath::root(1)];
        let clicked = NotePath::root(0);
        assert_eq!(marks(&c, &clicked), [(FIRST, Mark::Radio), (AXIS_X, Mark::Radio), (FIRST_COLOR, Mark::Radio)]);
        for id in [HEAD_ONLY, AXIS_Z, TRANSPARENT] {
            apply(&mut c, &targets, &clicked, id, 120);
        }
        let begin = &c.notes[0];
        assert_eq!((begin.crush_interval, begin.ex_attribute, begin.variation), (CRUSH_HEAD_ONLY, ExAttribute::AxisZ, CRUSH_COLOUR_NONE));
        assert_eq!(marks(&c, &clicked), [(HEAD_ONLY, Mark::Radio), (AXIS_Z, Mark::Radio), (TRANSPARENT, Mark::Radio)]);
        set_crush_interval(&mut c, &targets, 60);
        assert_eq!(c.notes[0].crush_interval, 60);
        assert_eq!(c.notes[1], note(NoteKind::Tap, LongAttribute::None));
    }

    #[test]
    fn edits_steps_and_slide_colors() {
        let mut slide = note(NoteKind::Slide, LongAttribute::Begin);
        slide.children.push(note(NoteKind::Slide, LongAttribute::Step));
        slide.children.push(note(NoteKind::Slide, LongAttribute::End));
        let mut c = chart(vec![slide]);
        let (begin, step, end) = (NotePath::root(0), NotePath::root(0).child(0), NotePath::root(0).child(1));
        let targets = [begin.clone(), step.clone(), end];
        apply(&mut c, &targets, &step, FIRST + 1, 0);
        assert_eq!(c.notes[0].children[0].long_attribute, LongAttribute::Control);
        assert_eq!(c.notes[0].children[1].long_attribute, LongAttribute::End);
        apply(&mut c, &targets, &begin, TRANSPARENT, 0);
        assert_eq!(c.notes[0].variation, CRUSH_COLOUR_NONE);
        apply(&mut c, &targets, &begin, SKY, 0);
        assert_eq!(c.notes[0].variation, 0);
        assert_eq!(marks(&c, &begin), [(SKY, Mark::Radio)]);
    }

    #[test]
    fn targets_the_selection_only_when_the_note_is_in_it() {
        let selection: Selection =
            [Object::Note(NotePath::root(1)), Object::Bpm(0), Object::Note(NotePath::root(2))].into_iter().collect();
        assert_eq!(targets(&selection, &NotePath::root(0)), [NotePath::root(0)]);
        assert_eq!(targets(&selection, &NotePath::root(2)), [NotePath::root(1), NotePath::root(2)]);
    }
}
