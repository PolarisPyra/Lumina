//! The timing window of every note of a chart.
//!
//! Notes that share a lane share the time between them: the game cuts the window of each at the
//! middle when it loads the chart (`0x122aa40`) and applies the cuts lane by lane when a note
//! becomes active (`0xc552d0`).

use std::ops::Range;

use chunithm_charting::playback::{AirSeat, CompiledChart, CompiledNote, PlayNoteKind};
use chunithm_game_data::judge_timing::{AirInputKind, JudgeTiming, LANE_COUNT, NoteWindow, TierLimits};

use super::evaluation::Window;
use super::frames;

/// Notes this close on the beat are one chord and never cut each other. The game asks for more than
/// `0.0052083335` of a beat; a beat is 480 ticks.
const CHORD_TICKS: f64 = 2.5;
/// JUSTICE CRITICAL and JUSTICE limits closer than this are the same limit.
const SAME_LIMIT: f32 = 1e-5;

/// The lanes of the field from `lane`, `width` lanes wide.
pub(super) fn covered_lanes(lane: i32, width: i32) -> Range<usize> {
    let limit = |value: i32| usize::try_from(value).unwrap_or(0).min(LANE_COUNT);
    limit(lane)..limit(lane + width).max(limit(lane))
}

/// Where a note's windows are in a [`WindowPlan`], and when the first opens and the last closes.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct NoteWindows {
    first: usize,
    first_lane: usize,
    lanes: usize,
    pub(super) opens: f32,
    pub(super) closes: f32,
    /// When the slash of a FLICK stops counting.
    pub(super) slash_closes: f32,
}

/// The windows of a whole chart, in frames from the time of each note.
#[derive(Debug, Clone)]
pub(super) struct WindowPlan {
    notes: Vec<NoteWindows>,
    /// Lane by lane for each note; a FLICK has the lanes of its tap, then those of its slash.
    lanes: Vec<Window>,
    air: [Window; AirInputKind::COUNT],
}

impl WindowPlan {
    pub(super) fn new(chart: &CompiledChart, timing: &JudgeTiming, judge_offset: f32) -> Self {
        let cuts = WindowCuts::new(chart, timing);
        let mut lanes = Vec::new();
        let notes = chart
            .notes
            .iter()
            .enumerate()
            .map(|(index, note)| {
                if note.kind == PlayNoteKind::Damage {
                    return NoteWindows::default();
                }
                let Some(window) = tap_window(note, timing, chart.easy_tap) else {
                    return NoteWindows::default();
                };
                let covered = covered_lanes(note.lane, note.width);
                let first = lanes.len();
                lanes.extend(covered.clone().map(|lane| cuts.window(index, lane, window, judge_offset)));
                let (opens, closes) = bounds(&lanes[first..]);
                let mut slash_closes = 0.0;
                if matches!(note.kind, PlayNoteKind::Flick(_)) {
                    let slash = lanes.len();
                    lanes.extend(covered.clone().map(|lane| cuts.window(index, lane, &timing.flick_slash, judge_offset)));
                    slash_closes = bounds(&lanes[slash..]).1;
                }
                NoteWindows { first, first_lane: covered.start, lanes: covered.len(), opens, closes, slash_closes }
            })
            .collect();
        let air = std::array::from_fn(|kind| {
            let window = &timing.air_windows[kind];
            Window::around(window.fast, window.late, judge_offset + timing.air.offset + window.offset)
        });
        Self { notes, lanes, air }
    }

    pub(super) fn note(&self, index: usize) -> NoteWindows {
        self.notes[index]
    }

    /// The lanes of a note with the window of each.
    pub(super) fn lanes(&self, note: NoteWindows) -> impl Iterator<Item = (usize, &Window)> {
        (note.first_lane..).zip(&self.lanes[note.first..note.first + note.lanes])
    }

    /// The window of a FLICK's slash, which is the one of its first lane.
    pub(super) fn slash(&self, note: NoteWindows) -> Option<&Window> {
        (note.lanes > 0).then(|| &self.lanes[note.first + note.lanes])
    }

    pub(super) const fn air(&self, kind: AirInputKind) -> &Window {
        &self.air[kind as usize]
    }
}

/// The input an AIR note asks for (`0xc559e0`).
pub(super) const fn air_input_kind(down: bool, seat: AirSeat) -> AirInputKind {
    match (seat, down) {
        (AirSeat::Long, false) => AirInputKind::KeepUp,
        (AirSeat::Long, true) => AirInputKind::KeepDown,
        (AirSeat::Tap, false) => AirInputKind::TapUp,
        (AirSeat::Tap, true) => AirInputKind::TapDown,
        (AirSeat::Flick, false) => AirInputKind::FlickUp,
        (AirSeat::Flick, true) => AirInputKind::FlickDown,
    }
}

/// The settings a ground note is pressed with (`0x1c6d5d0`), `None` for AIR notes.
const fn tap_window<'a>(note: &CompiledNote, timing: &'a JudgeTiming, easy: bool) -> Option<&'a NoteWindow> {
    let extended = match note.kind {
        PlayNoteKind::Tap => false,
        PlayNoteKind::ExTap(_) => true,
        PlayNoteKind::Hold | PlayNoteKind::Slide => note.ex_head,
        PlayNoteKind::Flick(_) => return Some(&timing.flick_tap),
        PlayNoteKind::Damage => return Some(&timing.mine_window),
        _ => return None,
    };
    Some(match (extended, easy) {
        (false, true) => &timing.tap_easy,
        (false, false) => &timing.tap_hard,
        (true, true) => &timing.extended_tap_easy,
        (true, false) => &timing.extended_tap_hard,
    })
}

fn bounds(windows: &[Window]) -> (f32, f32) {
    let opens = windows.iter().map(|window| window.fast.miss).reduce(f32::min);
    let closes = windows.iter().map(|window| window.late.miss).reduce(f32::max);
    (opens.unwrap_or(0.0), closes.unwrap_or(0.0))
}

/// How much of each side of a note's window its neighbours leave, lane by lane and in frames from
/// the note. Infinite where nothing cuts it.
#[derive(Debug, Clone, Copy)]
struct Cut {
    fast: [f32; LANE_COUNT],
    late: [f32; LANE_COUNT],
}

struct WindowCuts(Vec<Cut>);

impl WindowCuts {
    fn new(chart: &CompiledChart, timing: &JudgeTiming) -> Self {
        let mut cuts = vec![Cut { fast: [f32::INFINITY; LANE_COUNT], late: [f32::INFINITY; LANE_COUNT] }; chart.notes.len()];
        let cutting: Vec<(usize, &CompiledNote, &NoteWindow)> = chart
            .notes
            .iter()
            .enumerate()
            .filter_map(|(index, note)| Some((index, note, tap_window(note, timing, chart.easy_tap)?)))
            .filter(|(_, _, window)| window.cut)
            .collect();
        let widest_fast = cutting.iter().map(|(_, _, window)| -window.fast.miss).fold(0.0, f32::max);
        for (position, &(earlier_index, earlier, earlier_window)) in cutting.iter().enumerate() {
            for &(later_index, later, later_window) in &cutting[position + 1..] {
                let apart = frames(later.time - earlier.time);
                if apart >= widest_fast + earlier_window.late.miss {
                    break;
                }
                if f64::from(later.tick - earlier.tick) <= CHORD_TICKS
                    || apart >= earlier_window.late.miss - later_window.fast.miss
                {
                    continue;
                }
                let half = apart * 0.5;
                let earlier_lanes = covered_lanes(earlier.lane, earlier.width);
                let later_lanes = covered_lanes(later.lane, later.width);
                for lane in earlier_lanes.start.max(later_lanes.start)..earlier_lanes.end.min(later_lanes.end) {
                    let late = &mut cuts[earlier_index].late[lane];
                    lower(late, half.max(earlier_window.late_fixed), earlier_window.late.miss);
                    let fast = &mut cuts[later_index].fast[lane];
                    lower(fast, half.max(-later_window.fast_fixed), -later_window.fast.miss);
                }
            }
        }
        for &(index, note, window) in cutting.iter().filter(|(_, _, window)| window.minimalize) {
            let covered = covered_lanes(note.lane, note.width);
            let Cut { fast, late } = &mut cuts[index];
            narrow_to_shortest(fast, covered.clone(), -window.fast_fixed, -window.fast.miss);
            narrow_to_shortest(late, covered, window.late_fixed, window.late.miss);
        }
        Self(cuts)
    }

    /// The window of note `index` in `lane`.
    fn window(&self, index: usize, lane: usize, settings: &NoteWindow, judge_offset: f32) -> Window {
        let mut window = Window::around(settings.fast, settings.late, judge_offset);
        let centre = window.centre;
        let cut = &self.0[index];
        if cut.fast[lane].is_finite() {
            let limit = (centre - cut.fast[lane]).min(centre + settings.fast_fixed).min(centre);
            window.fast = each_limit(window.fast, |value| value.max(limit));
        }
        if cut.late[lane].is_finite() {
            let limit = (centre + cut.late[lane]).max(centre + settings.late_fixed).max(centre);
            window.late = each_limit(window.late, |value| value.min(limit));
        }
        // Where nothing lies between JUSTICE CRITICAL and JUSTICE any more, the innermost window
        // takes all of JUSTICE CRITICAL (`0xc59fa0`).
        if (window.fast.justice_critical - window.fast.justice).abs() < SAME_LIMIT {
            window.fast.justice_heaven = window.fast.justice_critical;
        }
        if (window.late.justice_critical - window.late.justice).abs() < SAME_LIMIT {
            window.late.justice_heaven = window.late.justice_critical;
        }
        window
    }
}

/// Takes `value` as the cut if it is no longer than the cut so far, or than `miss` without one.
fn lower(cut: &mut f32, value: f32, miss: f32) {
    if value <= cut.min(miss) {
        *cut = value;
    }
}

/// Gives all lanes the shortest cut of the `covered` ones.
fn narrow_to_shortest(cuts: &mut [f32; LANE_COUNT], covered: Range<usize>, fixed: f32, miss: f32) {
    let shortest = cuts[covered].iter().copied().fold(f32::INFINITY, f32::min);
    if shortest.is_finite() {
        for cut in cuts {
            lower(cut, shortest.max(fixed), miss);
        }
    }
}

fn each_limit(limits: TierLimits, change: impl Fn(f32) -> f32) -> TierLimits {
    TierLimits {
        miss: change(limits.miss),
        attack: change(limits.attack),
        justice: change(limits.justice),
        justice_critical: change(limits.justice_critical),
        justice_heaven: change(limits.justice_heaven),
    }
}
