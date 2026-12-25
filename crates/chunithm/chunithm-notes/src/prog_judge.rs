//! Exact `chusanApp.exe` `ProgJudge` sustain-tick spacing (`0x0122b7e0`, `0x01234160`) and
//! chart note statistics (`0x0122fa60`, `T_JUDGE_*`).

use crate::time::{MODEL_TICKS_PER_C2S_TICK, Tick};
use crate::types::{ExAttribute, LongAttribute, Note, NoteKind};

/// Default `PROGJUDGE_BPM` header value (`chusanApp.exe`).
pub const DEFAULT_PROGRESS_JUDGE_BPM: f64 = 240.0;

/// Default `PROGJUDGE_AER` header value (`chusanApp.exe`).
pub const DEFAULT_PROGRESS_JUDGE_AER: f64 = 0.999;

/// Initial `ProgJudge` interval before halving, in `.c2s` ticks (one 4/4 bar = `384`).
pub const PROGRESS_JUDGE_LONGEST_STEP_384: i32 = 384;

/// Minimum BPM floor before doubling in `progress_judge_step_384`.
const MINIMUM_BPM: f64 = 1e-6;

/// Multiplier applied to `PROGJUDGE_BPM` in `chusanApp.exe:0x01234160` (`* 4.0`).
const PROGRESS_JUDGE_THRESHOLD_SCALE: f64 = 4.0;

/// Sub-type of a judged point inside a long note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LongTickKind {
    /// Internal sustain tick (`c0` on HOLD / HEAVEN-HOLD / SLIDE / AIR-HOLD / AIR-SLIDE).
    SustainTick,
    /// SLIDE visible relay (`jn`).
    SlideRelay,
    /// HOLD, HEAVEN-HOLD, or SLIDE end (`Un` / `Jn`).
    GroundTail,
    /// AIR-HOLD or AIR-SLIDE intermediate action (`Wn`, `e0`).
    AirAction,
    /// AIR-HOLD or AIR-SLIDE final end action (`Vn`, `i0`) — triggers radial end effect.
    AirActionEnd,
    /// AIR-CRUSH interval hit (`l0`).
    AirCrushTick,
}

/// Exact `chusanApp.exe:0x01234160` `ProgJudge` step in `.c2s` (`384/bar`) ticks.
///
/// Starting from `step = 384` and `b = bpm`, doubles `b` and halves `step` while
/// `b < progress_judge_bpm * 4.0`.
#[inline]
#[must_use]
pub fn progress_judge_step_384(bpm: f64, progress_judge_bpm: f64) -> i32 {
    let mut step = PROGRESS_JUDGE_LONGEST_STEP_384;
    let mut b = bpm.max(MINIMUM_BPM);
    let threshold = progress_judge_bpm.max(MINIMUM_BPM) * PROGRESS_JUDGE_THRESHOLD_SCALE;
    while threshold > b && step > 1 {
        b += b;
        step >>= 1;
    }
    step.max(1)
}

/// Exact `chusanApp.exe:0x01234160` `ProgJudge` step in internal model (`1920/bar`) ticks.
#[inline]
#[must_use]
pub fn progress_judge_step_ticks(bpm: f64, progress_judge_bpm: f64) -> i32 {
    progress_judge_step_384(bpm, progress_judge_bpm) * MODEL_TICKS_PER_C2S_TICK
}

/// Exact `chusanApp.exe:0x0122d6cd..0x0122d79e` `PROGJUDGE_AER` cutoff margin in model (`1920/bar`) ticks.
#[inline]
#[must_use]
pub fn aer_margin_ticks(bpm: f64, progress_judge_bpm: f64, progress_judge_aer: f64) -> i32 {
    let step_384 = progress_judge_step_384(bpm, progress_judge_bpm);
    (f64::from(step_384) * progress_judge_aer).floor() as i32 * MODEL_TICKS_PER_C2S_TICK
}

/// One generated `ProgJudge` tick along a long-note chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgJudgeTick {
    /// Tick position on the chart timeline.
    pub tick: Tick,
    /// Kind of judged point (sustain tick, relay, ground tail, air action).
    pub kind: LongTickKind,
    /// Index into the anchor slice passed to the generator (`Some` for explicit relay/end/action
    /// nodes, `None` for injected sustain ticks).
    pub anchor_index: Option<usize>,
}

/// Output of [`generate_ground_long_ticks`]: counted ticks plus uncounted ticks suppressed by an
/// attached end `AIR` (`chusanApp.exe:0x0122d572..0x0122d7b7`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GroundLongJudges {
    /// Judged sustain ticks, slide relays, and ground tail that count toward combo.
    pub counted: Vec<ProgJudgeTick>,
    /// Ticks removed from judgment by an attached end `AIR` (still close release periods).
    pub uncounted: Vec<Tick>,
    /// Ticks of every visible relay and the ground tail (play step SE / answer clicks even when
    /// excluded from combo by an attached end `AIR`).
    pub step_ticks: Vec<Tick>,
}

/// Generates `chusanApp.exe:0x0122b8c3` / `0x0122c303` (`ProgJudge`) ticks for a HOLD,
/// HEAVEN-HOLD, or SLIDE chain (`anchors` = `[begin, ...non-CurveControl children]`).
#[expect(clippy::too_many_arguments, reason = "pure domain generator parameterized by chart timing callbacks")]
#[must_use]
pub fn generate_ground_long_ticks(
    anchors: &[&Note],
    end_has_air_child: bool,
    tutorial: bool,
    progress_judge_bpm: f64,
    progress_judge_aer: f64,
    step_at: impl Fn(Tick) -> i32,
    bpm_at: impl Fn(Tick) -> f64,
    is_tutorial_stopped: impl Fn(i32, Tick) -> bool,
) -> GroundLongJudges {
    let mut out = GroundLongJudges::default();
    if anchors.len() < 2 {
        return out;
    }
    let head = anchors[0];
    let end_tick = anchors[anchors.len() - 1].tick.0;
    let mut raw: Vec<ProgJudgeTick> = Vec::new();
    let mut current_tick = head.tick.0 + step_at(head.tick);
    for segment_index in 0..anchors.len() - 1 {
        let segment_start = anchors[segment_index];
        let segment_end = anchors[segment_index + 1];
        if segment_index > 0 && segment_start.long_attribute == LongAttribute::Step {
            raw.push(ProgJudgeTick {
                tick: segment_start.tick,
                kind: LongTickKind::SlideRelay,
                anchor_index: Some(segment_index),
            });
            current_tick = segment_start.tick.0 + step_at(segment_start.tick);
        }
        while current_tick < segment_end.tick.0 {
            if !(tutorial && is_tutorial_stopped(head.timeline, Tick(current_tick))) {
                raw.push(ProgJudgeTick {
                    tick: Tick(current_tick),
                    kind: LongTickKind::SustainTick,
                    anchor_index: None,
                });
            }
            current_tick += step_at(Tick(current_tick));
        }
    }
    raw.push(ProgJudgeTick {
        tick: Tick(end_tick),
        kind: LongTickKind::GroundTail,
        anchor_index: Some(anchors.len() - 1),
    });

    out.step_ticks = raw
        .iter()
        .filter(|pt| matches!(pt.kind, LongTickKind::SlideRelay | LongTickKind::GroundTail))
        .map(|pt| pt.tick)
        .collect();
    out.step_ticks.sort();

    if end_has_air_child {
        for pt in raw {
            let counted = !tutorial
                && (progress_judge_aer < 0.0
                    || pt.tick.0 + aer_margin_ticks(bpm_at(pt.tick), progress_judge_bpm, progress_judge_aer) < end_tick);
            if counted {
                out.counted.push(pt);
            } else {
                out.uncounted.push(pt.tick);
            }
        }
        out.uncounted.sort();
    } else {
        out.counted = raw;
    }
    out.counted.sort_by_key(|pt| pt.tick);
    out
}

/// Generates `chusanApp.exe:0x0122c9f1` / `0x0122d065` (`ProgJudge`) ticks for an AIR-HOLD or
/// AIR-SLIDE chain (`anchors` = `[begin, ...non-CurveControl children]`).
#[must_use]
pub fn generate_air_long_ticks(
    anchors: &[&Note],
    tutorial: bool,
    progress_judge_bpm: f64,
    progress_judge_aer: f64,
    step_at: impl Fn(Tick) -> i32,
    bpm_at: impl Fn(Tick) -> f64,
    is_tutorial_stopped: impl Fn(i32, Tick) -> bool,
) -> Vec<ProgJudgeTick> {
    let mut raw: Vec<ProgJudgeTick> = Vec::new();
    if anchors.len() < 2 {
        return raw;
    }
    let head = anchors[0];
    let tail = anchors[anchors.len() - 1];
    let end_tick = tail.tick.0;
    let end_no_action = tail.long_attribute == LongAttribute::EndNoAction;

    let mut current_tick = head.tick.0 + step_at(head.tick);
    let mut skip_first = true;
    for segment_index in 0..anchors.len() - 1 {
        let segment_start = anchors[segment_index];
        let segment_end = anchors[segment_index + 1];
        if segment_index > 0 && segment_start.long_attribute == LongAttribute::Step {
            raw.push(ProgJudgeTick {
                tick: segment_start.tick,
                kind: LongTickKind::AirAction,
                anchor_index: Some(segment_index),
            });
            current_tick = segment_start.tick.0 + step_at(segment_start.tick);
            skip_first = true;
        }
        while current_tick < segment_end.tick.0 {
            if !(skip_first || tutorial && is_tutorial_stopped(head.timeline, Tick(current_tick))) {
                raw.push(ProgJudgeTick {
                    tick: Tick(current_tick),
                    kind: LongTickKind::SustainTick,
                    anchor_index: None,
                });
            }
            skip_first = false;
            current_tick += step_at(Tick(current_tick));
        }
    }
    if tail.long_attribute == LongAttribute::End {
        raw.push(ProgJudgeTick {
            tick: tail.tick,
            kind: LongTickKind::AirActionEnd,
            anchor_index: Some(anchors.len() - 1),
        });
    }
    if end_no_action && progress_judge_aer >= 0.0 {
        raw.retain(|pt| {
            pt.kind != LongTickKind::SustainTick || {
                let margin = aer_margin_ticks(bpm_at(pt.tick), progress_judge_bpm, progress_judge_aer);
                pt.tick.0 + margin < end_tick
            }
        });
    }
    raw.sort_by_key(|pt| pt.tick);
    raw
}

/// Summary note-count statistics emitted in `.c2s` `T_NOTE_*` / `T_JUDGE_*` footers (`0x0122fa60`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChartNoteStats {
    pub tap: usize,
    pub ex_tap: usize,
    pub flick: usize,
    pub damage: usize,
    pub hold: usize,
    pub slide: usize,
    pub air: usize,
    pub air_hold: usize,
    pub air_slide: usize,
    pub air_crush: usize,
    pub air_string: usize,
}

impl ChartNoteStats {
    /// Total root + attached note objects (`T_NOTE_ALL`).
    #[must_use]
    pub const fn total_notes(&self) -> usize {
        self.tap
            + self.ex_tap
            + self.flick
            + self.damage
            + self.hold
            + self.slide
            + self.air
            + self.air_hold
            + self.air_slide
            + self.air_crush
            + self.air_string
    }
}

/// Counts note entities across a chart's note forest (matching `chusanApp.exe` note categories).
#[must_use]
pub fn collect_chart_note_stats(notes: &[Note]) -> ChartNoteStats {
    let mut stats = ChartNoteStats::default();
    for root in notes {
        root.walk(&mut |n| match n.kind {
            NoteKind::Tap => stats.tap += 1,
            NoteKind::ExTap => stats.ex_tap += 1,
            NoteKind::Flick => stats.flick += 1,
            NoteKind::Damage => stats.damage += 1,
            NoteKind::Hold | NoteKind::HeavenHold if n.long_attribute == crate::types::LongAttribute::Begin => {
                if n.ex_attribute == ExAttribute::ExJudge {
                    stats.ex_tap += 1;
                }
                stats.hold += 1;
            }
            NoteKind::Slide if n.long_attribute == crate::types::LongAttribute::Begin => {
                if n.ex_attribute == ExAttribute::ExJudge {
                    stats.ex_tap += 1;
                }
                stats.slide += 1;
            }
            NoteKind::Air => stats.air += 1,
            NoteKind::AirHold if n.long_attribute == crate::types::LongAttribute::Begin => stats.air_hold += 1,
            NoteKind::AirSlide if n.long_attribute == crate::types::LongAttribute::Begin => stats.air_slide += 1,
            NoteKind::AirCrush if n.long_attribute == crate::types::LongAttribute::Begin => stats.air_crush += 1,
            NoteKind::AirString => stats.air_string += 1,
            _ => {}
        });
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_judge_step_matches_chusan_halving() {
        // 195 BPM with PROGJUDGE_BPM 240 -> threshold 960 -> 195 -> 390 -> 780 -> 1560 (3 halvings: 384 -> 48).
        assert_eq!(progress_judge_step_384(195.0, 240.0), 48);
        assert_eq!(progress_judge_step_ticks(195.0, 240.0), 240);
        // 120 BPM with PROGJUDGE_BPM 240 -> threshold 960 -> 120 -> 240 -> 480 -> 960 (3 halvings: 48).
        assert_eq!(progress_judge_step_384(120.0, 240.0), 48);
        // 240 BPM with PROGJUDGE_BPM 240 -> threshold 960 -> 240 -> 480 -> 960 (2 halvings: 96).
        assert_eq!(progress_judge_step_384(240.0, 240.0), 96);
    }
}
