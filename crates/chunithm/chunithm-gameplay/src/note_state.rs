//! The progress of one note through judging.

use chunithm_charting::playback::{CompiledChart, CompiledNote, PathNode, PlayNoteKind};
use crate::frame_timing::AUTOPLAY_LEAD;
use crate::judgment::Judgment;
use crate::sound_event::SoundEvent;

/// Bits of [`NoteState::judged_tick_mask`].
const TICK_MASK_BITS: usize = u128::BITS as usize;
/// How far an AIR-ACTION and its tick may lie apart, to absorb rounding.
const ACTION_TICK_TOLERANCE_SECONDS: f64 = 1e-4;

/// The values of [`NoteState::long_state`]: how the sustain of a long note stands.
pub mod sustain_state {
    pub const PENDING: u8 = 0;
    pub const HELD: u8 = 1;
    pub const RELEASED: u8 = 2;
    /// The head was missed or the hold broken: it needs a new press.
    pub const MISSED: u8 = 3;
    pub const DONE: u8 = 5;
}
/// Per-note mutable gameplay state.
#[expect(clippy::struct_excessive_bools, reason = "per-note runtime flags mirror UMIGURI note state")]
#[derive(Debug, Clone)]
pub struct NoteState {
    /// Head/single note judgment (`None` = unjudged).
    pub judgment: Option<Judgment>,
    /// Long-note sustain state (`Ug`: `0`=pending, `1`=held, `2`=released, `3`=missed_needs_regrab, `5`=done).
    pub long_state: u8,
    /// Accumulated unheld drop time (`xw`, in seconds).
    pub drop_timer: f64,
    /// Whether this long note has ever been successfully held (`Sw !== null`).
    pub ever_held: bool,
    /// Whether held since last judged tick (`_k`).
    pub re_held: bool,
    /// Index of the next unjudged `LongTick` in `note.ticks`.
    pub next_tick: usize,
    /// Ticks judged ahead of `next_tick`: bit `n` is tick `next_tick + n`.
    judged_tick_mask: u128,
    /// Whether the Guide SE has fired for the head.
    pub guide_fired: bool,
    /// Index of the next Guide click: into `step_times` for ground longs, else into `ticks`.
    pub next_guide_tick: usize,
    /// Index of the next `step_times` entry whose early step SE has not been evaluated.
    pub next_step_sound_effect: usize,
    /// Index of the next `step_times` entry whose own time has not been reached.
    pub next_step_end: usize,
    /// Whether the early step SE played, for `next_step_end` (bit 0) and those after it (`+0x351`).
    pub step_sound_effect_sounded: u64,
    /// Index of the next `uncounted_ticks` entry.
    pub next_uncounted: usize,
    /// FLICK stage 1: whether initial tap landed (`HI`).
    pub flick_tapped: bool,
    /// FLICK stage 2: last sensor centroid (`Aw`).
    pub flick_last_position: Option<f64>,
    /// FLICK stage 2: accumulated travel distance (`UI`).
    pub flick_travel: f64,
    /// FLICK stage 2: sensor centroid at first contact; the slash direction is measured from it.
    pub flick_origin: Option<f64>,
}

impl Default for NoteState {
    fn default() -> Self {
        Self {
            judgment: None,
            long_state: sustain_state::PENDING,
            drop_timer: 0.0,
            ever_held: false,
            re_held: false,
            next_tick: 0,
            judged_tick_mask: 0,
            guide_fired: false,
            next_guide_tick: 0,
            next_step_sound_effect: 0,
            next_step_end: 0,
            step_sound_effect_sounded: 0,
            next_uncounted: 0,
            flick_tapped: false,
            flick_last_position: None,
            flick_travel: 0.0,
            flick_origin: None,
        }
    }
}

impl NoteState {
    /// Returns `true` if `tick_index` has already been judged (either sequentially or out-of-order).
    #[inline]
    #[must_use]
    pub const fn is_tick_judged(&self, tick_index: usize) -> bool {
        match tick_index.checked_sub(self.next_tick) {
            None => true,
            Some(ahead) => ahead < TICK_MASK_BITS && self.judged_tick_mask & (1 << ahead) != 0,
        }
    }

    /// Notes that `tick_index` is judged, which may be before the ticks in front of it are.
    #[inline]
    pub const fn mark_tick_judged(&mut self, tick_index: usize) {
        if let Some(ahead) = tick_index.checked_sub(self.next_tick)
            && ahead < TICK_MASK_BITS
        {
            self.judged_tick_mask |= 1 << ahead;
        }
        while self.judged_tick_mask & 1 != 0 {
            self.judged_tick_mask >>= 1;
            self.next_tick += 1;
        }
    }
}

#[inline]
pub(crate) const fn note_is_long(kind: PlayNoteKind) -> bool {
    matches!(
        kind,
        PlayNoteKind::Hold
            | PlayNoteKind::Slide
            | PlayNoteKind::AirHold { .. }
            | PlayNoteKind::AirSlide { .. }
            | PlayNoteKind::AirCrush { .. }
    )
}

/// SE of a ground long's relay or tail.
pub(crate) const fn step_sound(note: &CompiledNote) -> SoundEvent {
    if matches!(note.kind, PlayNoteKind::Hold) { SoundEvent::HoldStep } else { SoundEvent::SlideStep }
}

/// How many Guide clicks a long's body has to step through ([`NoteState::next_guide_tick`]).
pub(crate) fn guide_length(note: &CompiledNote) -> usize {
    if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) { note.step_times.len() } else { note.ticks.len() }
}

/// Whether a note's head is a judgment of its own.
pub(crate) const fn head_counts(kind: &PlayNoteKind) -> bool {
    !matches!(
        kind,
        PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } | PlayNoteKind::AirCrush { head_judged: false, .. }
    )
}

/// When autoplay makes the chart's last judgment, which is what starts the finish sequence.
pub(crate) fn last_autoplay_judgment_time(chart: &CompiledChart) -> f64 {
    chart
        .notes
        .iter()
        .filter_map(|note| {
            let tick_lead =
                if matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) { 0.0 } else { AUTOPLAY_LEAD };
            let head = head_counts(&note.kind).then_some(note.time - AUTOPLAY_LEAD);
            let tick = note.ticks.last().map(|t| t.time - tick_lead);
            head.into_iter().chain(tick).reduce(f64::max)
        })
        .fold(0.0, f64::max)
}

#[inline]
pub(crate) fn note_is_permanently_done(note: &CompiledNote, note_state: &NoteState) -> bool {
    if note_is_long(note.kind) {
        note_state.long_state == sustain_state::DONE
    } else {
        note_state.judgment.is_some()
    }
}

/// Whether the AIR-ACTION at `action` has already been judged, in order or ahead of it.
#[must_use]
pub fn is_air_action_judged(note: &CompiledNote, note_state: &NoteState, action: &PathNode) -> bool {
    if note_state.long_state == sustain_state::DONE {
        return true;
    }
    if note_state.next_tick >= note.ticks.len() {
        return true;
    }
    // Check if the matching tick in `note.ticks` has been judged (either sequentially or out-of-order).
    if let Some(ti) = note.ticks.iter().position(|t| (t.time - action.time).abs() <= ACTION_TICK_TOLERANCE_SECONDS) {
        return note_state.is_tick_judged(ti);
    }
    note.ticks[note_state.next_tick].time > action.time + ACTION_TICK_TOLERANCE_SECONDS
}
