//! Importer state and the raw notes the line parsers produce (`ChuniChartUgcParser::UgcRawNote`).
//!
//! The parsers append raw notes to one flat list in file order. The post passes in `build` then
//! group long-note parts, attach AIRs and build the note tree.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Chart, Direction, ExAttribute, LongAttribute, NoteKind};

use super::text::Position;
use chunithm_charting::format_error::FormatError;

/// Height of a freshly constructed raw note (`FUN_14008d090`, disassembly at `14008d147`).
const DEFAULT_HEIGHT: i32 = 80;

/// Sort priority of long-note ends; ends sort before other notes on the same tick (v1-3).
const PRIORITY_END: i32 = 10;

/// Sort priority of AIR notes.
pub(super) const PRIORITY_AIR: i32 = 5;

/// One note line as parsed, before grouping.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RawNote {
    /// Note kind; `Reserved12` is the v4-7 `T` long note, turned into AIR-CRUSH when grouped.
    pub kind: NoteKind,
    /// Role inside a long note.
    pub attribute: LongAttribute,
    /// Direction attribute.
    pub direction: Direction,
    /// Extra attribute.
    pub ex_attribute: ExAttribute,
    /// Colour index (`+0x34`); AIR-CRUSH and SLIDE heads only.
    pub variation: u8,
    /// Leftmost lane.
    pub x: i32,
    /// Width in lanes.
    pub width: i32,
    /// Height before the precision scaling in `build`.
    pub height: i32,
    /// AIR-CRUSH judgement interval.
    pub crush_interval: i32,
    /// Timeline selected by the last `@USETIL`.
    pub timeline: i32,
    /// Position as written in the file.
    pub position: Position,
    /// Absolute tick, set by `build` from `position`.
    pub tick: i32,
    /// Kind of the previous accepted note line (AIR only); `None` when there was none.
    pub previous_kind: Option<NoteKind>,
    /// Tie-break for the v1-3 sort (higher first).
    pub priority: i32,
    /// Long-note group: the head's flat index (v4+) or the file's link ID (v1-3).
    pub group: i32,
    /// Notes attached by `build`, as arena indices.
    pub children: Vec<usize>,
}

impl RawNote {
    /// A note with the constructor defaults (width 1, height 80, everything else 0).
    pub fn new(kind: NoteKind) -> Self {
        Self {
            kind,
            attribute: LongAttribute::None,
            direction: Direction::None,
            ex_attribute: ExAttribute::None,
            variation: 0,
            x: 0,
            width: 1,
            height: DEFAULT_HEIGHT,
            crush_interval: 0,
            timeline: 0,
            position: Position::default(),
            tick: 0,
            previous_kind: None,
            priority: 0,
            group: 0,
            children: Vec::new(),
        }
    }
}

/// An entry of the flat note list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Entry {
    /// A raw note, by arena index.
    Note(usize),
    /// The synthetic marker that closes a v4+ long note (long attribute 7 in Margrete).
    ///
    /// Its position is never used, so only the kind and group are kept.
    End {
        /// Kind of the long note it closes.
        kind: NoteKind,
        /// Group of the long note it closes.
        group: i32,
    },
}

/// A header event waiting for the time signatures to be known (`@BPM`, `@SPDMOD`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PendingValue {
    /// Where the event is.
    pub position: Position,
    /// BPM or speed.
    pub value: f64,
}

/// A pending `@TIL` scroll-speed change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PendingSpeed {
    /// Timeline ID.
    pub timeline: i32,
    /// Where the change is.
    pub position: Position,
    /// Scroll speed.
    pub value: f64,
}

/// The importer object (`ChuniChartUgcParser`).
#[derive(Debug)]
pub(super) struct Importer {
    /// The chart being filled; header tags write here directly.
    pub chart: Chart,
    /// `@TICKS` times 4: position ticks per bar (`chart+0`).
    pub ticks_per_bar: i32,
    /// `@VER`, compared unsigned like the original.
    pub version: u32,
    /// Set by `@VER` above 7 (`chart+8`); charts without it get the legacy upgrades on load.
    pub modern: bool,
    /// `@FLAG HIPRECISION`: heights have two base-36 digits in v4-8.
    pub high_precision: bool,
    /// Divisor of the final height scaling (`importer+0xa8`).
    pub height_divisor: f64,
    /// `@USETIL` timeline (`+0x98`).
    pub timeline: i32,
    /// Kind of the last accepted note (`+0x9c`); `None` before the first one.
    pub last_kind: Option<NoteKind>,
    /// Arena index of the last long-note head (`+0xb0`); kept after the note is closed.
    pub head: Option<usize>,
    /// Whether `head` is still open (`+200`).
    pub head_open: bool,
    /// Position of the last child line (`+0xc0`); the closing marker is one tick after it.
    pub last_child: Position,
    /// Every raw note ever created.
    pub arena: Vec<RawNote>,
    /// The flat note list in file order.
    pub flat: Vec<Entry>,
    /// Pending `@BPM` events.
    pub bpm: Vec<PendingValue>,
    /// Pending `@SPDMOD` events.
    pub note_speeds: Vec<PendingValue>,
    /// Pending `@TIL` events.
    pub scroll_speeds: Vec<PendingSpeed>,
}

/// Initial position ticks per bar: 192 per beat times 4 (`FUN_14007d5e0` writes `0x300`).
const DEFAULT_TICKS_PER_BAR: i32 = 0x300;

/// Height divisor without `HIPRECISION` (`DAT_140398678`).
pub(super) const HEIGHT_DIVISOR_LOW: f64 = 1.0;

/// Height divisor with `HIPRECISION` (`DAT_1403986d0`).
pub(super) const HEIGHT_DIVISOR_HIGH: f64 = 10.0;

impl Importer {
    /// The state at the start of an import.
    ///
    /// The chart starts with the constructor's properties, except that `SOFFSET` and `CLICK`
    /// default to on, and with no events.
    pub fn new() -> Self {
        let mut chart = Chart::default();
        chart.metadata.start_offset = true;
        chart.metadata.use_click = true;
        Self {
            chart,
            ticks_per_bar: DEFAULT_TICKS_PER_BAR,
            version: 0,
            modern: false,
            high_precision: false,
            height_divisor: HEIGHT_DIVISOR_LOW,
            timeline: 0,
            last_kind: None,
            head: None,
            head_open: false,
            last_child: Position::default(),
            arena: Vec::new(),
            flat: Vec::new(),
            bpm: Vec::new(),
            note_speeds: Vec::new(),
            scroll_speeds: Vec::new(),
        }
    }

    /// Closes the open long note, if any, by appending its end marker.
    pub fn close_head(&mut self) {
        if self.head_open
            && let Some(head) = self.head
        {
            let head = &self.arena[head];
            self.flat.push(Entry::End { kind: head.kind, group: head.group });
        }
        self.head_open = false;
    }

    /// Applies the shared tail of every note parser and appends the note to the flat list.
    pub fn push(&mut self, mut note: RawNote, linkage: Link, line: u64) -> Result<(), FormatError> {
        note.priority = priority(note.kind, note.attribute, note.priority);
        note.timeline = self.timeline;
        self.last_kind = Some(note.kind);
        let index = self.arena.len();
        match linkage {
            Link::Plain => {}
            Link::Group(group) => note.group = group,
            Link::Head => {
                note.group = self.flat_length();
                self.head = Some(index);
                self.head_open = true;
            }
            Link::Child { offset } => {
                // Margrete dereferences the last head even when none is open, and crashes when
                // there never was one.
                let head = self
                    .head
                    .map(|h| &self.arena[h])
                    .ok_or_else(|| FormatError::malformed("child note line before any long note", line))?;
                note.position = head.position;
                note.position.tick = note.position.tick.wrapping_add(offset);
                note.group = head.group;
                self.last_child = note.position;
            }
        }
        self.arena.push(note);
        self.flat.push(Entry::Note(index));
        Ok(())
    }

    /// Appends a note without the shared tail (the AIR in front of an AIR-HOLD or AIR-SLIDE).
    pub fn push_bare(&mut self, note: RawNote) {
        self.last_kind = Some(note.kind);
        self.arena.push(note);
        self.flat.push(Entry::Note(self.arena.len() - 1));
    }

    /// Length of the flat list as Margrete's 32-bit group ID.
    fn flat_length(&self) -> i32 {
        i32::try_from(self.flat.len()).unwrap_or(i32::MAX)
    }
}

/// How a parsed note is linked to the notes around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Link {
    /// Not part of a long note, or a v4+ AIR.
    Plain,
    /// A v1-3 long-note part with its link ID.
    Group(i32),
    /// A v4+ long-note head (`:` line that opens a long note).
    Head,
    /// A v4+ child line (`>`), `offset` ticks after the head.
    Child {
        /// Position ticks after the head.
        offset: i32,
    },
}

/// Sort priority given by the shared tail; `current` is kept for other notes.
fn priority(kind: NoteKind, attribute: LongAttribute, current: i32) -> i32 {
    let end = match kind {
        NoteKind::Hold | NoteKind::Slide | NoteKind::AirCrush | NoteKind::Reserved12 => attribute == LongAttribute::End,
        NoteKind::AirHold | NoteKind::AirSlide => {
            matches!(attribute, LongAttribute::End | LongAttribute::EndNoAction)
        }
        _ => false,
    };
    if end {
        PRIORITY_END
    } else if kind == NoteKind::Air {
        PRIORITY_AIR
    } else {
        current
    }
}

/// Whether `kind` is one of the ground kinds an AIR can sit on (`1..=6`).
pub(super) fn is_ground(kind: Option<NoteKind>) -> bool {
    kind.is_some_and(|k| (NoteKind::Tap.to_raw()..=NoteKind::Slide.to_raw()).contains(&k.to_raw()))
}
