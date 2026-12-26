//! Compiles a [`Chart`] for playback: playable notes, scroll-speed timelines (`TIL`), note speed
//! modifiers (`SPDMOD`), measure lines and judged combo ticks.

#![allow(
    clippy::cast_precision_loss,
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::struct_excessive_bools,
    clippy::unreadable_literal,
    reason = "timeline math casts ticks to seconds, and note builders carry every note attribute"
)]

mod segment_split;

pub use chunithm_notes::{AirCrushAxis, AirSeat, LongTickKind};
pub use segment_split::{SplitSegment, split_path_segment_at_judge};

use std::collections::HashMap;

use chunithm_notes::{
    DEFAULT_AIR_LONG_HEIGHT, SlideLineStyle, build_ex_promotion_map, default_air_long_height, evaluate_bezier_1d,
    evaluate_bezier_2d, generate_air_long_ticks, generate_ground_long_ticks, mirror_direction, mirror_lane,
    progress_judge_step_ticks, promoted_ex_direction,
};

use crate::combo::Rules;
use crate::model::{
    Chart, DEFAULT_BPM, Difficulty, Direction, Events, ExAttribute, FIELD_LANES, LongAttribute, Note, NoteKind,
    TICKS_PER_BAR, TICKS_PER_BEAT, Tick,
};
/// Times closer than this count as the same moment, in seconds.
const SAME_TIME_SECONDS: f64 = 1e-9;
/// Playback time after the end of the last note, in seconds.
const END_PADDING_SECONDS: f64 = 2.0;
/// Bars that get measure lines after the last note.
const TRAILING_BARS: i32 = 4;
/// Every chart gets measure lines up to this bar at least.
const MINIMUM_LAST_BAR: i32 = 16;
/// Combo interval of a chart in compatibility mode, in model ticks: one beat.
const LEGACY_COMBO_STEP_TICKS: i32 = 480;
/// UMIGURI samples a curved segment once for this many model ticks.
const CURVE_SAMPLE_TICKS: i32 = 30;
/// Narrowest width of a sampled curve, in lanes.
const MINIMUM_CURVE_WIDTH: f64 = 0.25;

/// A single integrated scroll-speed timeline (`TIL`).
#[derive(Debug, Clone)]
struct TimelineTrack {
    timeline: i32,
    /// `(start_time_secs, integrated_time_at_start, speed)` sorted by `start_time_secs`.
    segments: Vec<(f64, f64, f64)>,
}

impl TimelineTrack {
    fn new(events: &Events, timeline: i32) -> Self {
        let mut changes: Vec<(f64, f64)> = events
            .scroll_speeds
            .iter()
            .filter(|c| c.timeline == timeline)
            .map(|c| (events.seconds_at(c.tick), c.speed))
            .collect();
        changes.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut segments = vec![(0.0, 0.0, 1.0)];
        for (seconds, speed) in changes {
            let (previous_t, previous_int, previous_speed) = segments[segments.len() - 1];
            let next_int = previous_int + (seconds - previous_t) * previous_speed;
            if (seconds - previous_t).abs() < SAME_TIME_SECONDS {
                segments.last_mut().expect("non-empty").2 = speed;
            } else {
                segments.push((seconds, next_int, speed));
            }
        }
        Self { timeline, segments }
    }

    /// Evaluates the piecewise-linear integrated timeline at `time`.
    fn evaluate(&self, time: f64) -> f64 {
        let index = self.segments.partition_point(|segment| segment.0 <= time).saturating_sub(1);
        let (segment_start, segment_int, speed) = self.segments[index];
        segment_int + (time - segment_start) * speed
    }
}

/// Kind of a compiled single/head/node note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayNoteKind {
    Tap,
    ExTap(Direction),
    Flick(Direction),
    Damage,
    Hold,
    Slide,
    Air {
        down: bool,
        direction: Direction,
        inverted: bool,
        seat: AirSeat,
        /// `gw`: an AIR-HOLD/AIR-SLIDE starts on this AIR note (its judge popup is drawn behind).
        chains_air_long: bool,
    },
    AirHold { inverted: bool },
    AirSlide { inverted: bool },
    AirCrush { color: u8, head_judged: bool, axis: AirCrushAxis },
}

/// A point along a long note's path (HOLD, SLIDE, AIR-HOLD, AIR-SLIDE, AIR-CRUSH).
#[expect(clippy::struct_excessive_bools, reason = "path node flags map directly to UMIGURI node attributes")]
#[derive(Debug, Clone, Copy)]
pub struct PathNode {
    pub tick: i32,
    pub time: f64,
    pub lane: f64,
    pub width: f64,
    pub height: i32,
    pub timeline: i32,
    pub note_speed: f64,
    /// `true` for visible relay/end nodes (`jn`, `Jn`, `Un`, `Wn`, `Vn`, `e0`, `i0`).
    pub is_action_or_relay: bool,
    /// `true` for the final end node.
    pub is_end: bool,
    /// `true` for hidden/non-judged cuts (`Xn`, `r0`, `a0`, `o0`) or overlaid tails (`pw`).
    pub hidden_tail: bool,
    /// `true` when an AIR note is attached to this HOLD/SLIDE end node (`r.Vg` -> draws `a*` cap).
    pub has_air_child: bool,
}

/// A judged sub-event inside a long note (tick `c0`, relay `jn`, tail `Jn`/`Un`, AIR-ACTION `Wn`/`e0`, AIR-CRUSH interval `l0`).
#[derive(Debug, Clone, Copy)]
pub struct LongTick {
    pub time: f64,
    pub lane: f64,
    pub width: f64,
    pub height: i32,
    pub timeline: i32,
    pub note_speed: f64,
    /// Whether this sub-event is a relay/tail/action (plays SE) vs an internal combo tick (`c0`).
    pub kind: LongTickKind,
}

/// A compiled playable note (single note or complete long-note chain).
#[derive(Debug, Clone)]
pub struct CompiledNote {
    pub id: usize,
    pub kind: PlayNoteKind,
    pub tick: i32,
    pub time: f64,
    pub lane: i32,
    pub width: i32,
    pub height: i32,
    pub timeline: i32,
    pub note_speed: f64,
    /// `true` when an ExTAP is overlaid on a HOLD/SLIDE head (`Jg === 1`).
    pub ex_head: bool,
    /// ExTAP background direction for `HXD`/`SXD`/`SXC` heads (`Direction::Up` when not Ex).
    pub ex_direction: Direction,
    /// `true` for SLIDE chains tagged `NCL` (no center guide line, `chusanApp.exe:0x01236ac9`).
    pub no_line: bool,
    /// Visual + interpolation path for long notes (`HOLD`, `SLIDE`, `AIR-HOLD`, `AIR-SLIDE`, `AIR-CRUSH`).
    pub path: Vec<PathNode>,
    /// Judged ticks/relays/tails/actions belonging to this long note (sorted by `time`).
    pub ticks: Vec<LongTick>,
    /// When a HOLD / SLIDE plays its step SE and answer click: every visible relay and the end
    /// (`chusanApp.exe` slide segment builder `0xb4f750`). An AIR on the end takes ticks out of the
    /// judgment, not out of this list.
    pub step_times: Vec<f64>,
    /// Ground ticks an AIR on the end takes out of the judgment (`0x122d572`). They still close a
    /// release period like a judged tick does.
    pub uncounted_ticks: Vec<f64>,
    /// Final time of the note (`time` for single notes, last node time for long notes).
    pub end_time: f64,
}

/// A measure bar line rendered on the 3D field.
#[derive(Debug, Clone, Copy)]
pub struct BarLine {
    pub tick: i32,
    pub time: f64,
}

/// Compiled UMIGURI chart ready for real-time gameplay and 3D rendering.
#[expect(clippy::struct_excessive_bools, reason = "independent chart-wide facts the renderer branches on")]
#[derive(Debug, Clone)]
pub struct CompiledChart {
    pub notes: Vec<CompiledNote>,
    /// Monotonic prefix maximum of `notes[0..=i].end_time` for O(log N) visibility/active-window culling.
    pub prefix_max_end_time: Vec<f64>,
    pub bar_lines: Vec<BarLine>,
    /// Chronological metronome click times in seconds (`Fumen::createClick`,
    /// `chusanApp.exe:0x0122a6b0`, generated from `CLK_DEF` + `MET` beats + explicit `CLK`).
    pub metronome_times: Vec<f64>,
    /// Total judged combo count (`Zu.kr`).
    pub total_notes: usize,
    /// Whether `difficulty < 2` (BASIC/ADVANCED -> `tapEasy` windows).
    pub easy_tap: bool,
    /// Exact end time (seconds) of the last note in the chart, including decorative `ALD` tails.
    pub last_note_end_time: f64,
    /// Chart duration in seconds (last note end time + 2s).
    pub end_time: f64,
    /// `true` when the chart uses non-unit scroll speeds (`TIL`) or note speed mods (`SPDMOD`),
    /// disabling simple chronological time-window culling in the renderer.
    pub has_scroll_modifiers: bool,
    /// Whether any DAMAGE note exists (its FX textures are decoded before playback reaches one).
    pub has_damage: bool,
    /// Whether any AIR-CRUSH note exists (as `has_damage`, for the AIR-CRUSH textures).
    pub has_air_crush: bool,
    /// Whether any downward AIR arrow exists.
    pub has_air_down: bool,
    /// Whether any inverted-colour AIR / AIR-HOLD / AIR-SLIDE exists.
    pub has_inverted_air: bool,
    tracks: Vec<TimelineTrack>,
    /// Dynamic CHUNITHM `DCM` intervals `(start_ms, end_ms, speed)` sorted by `start_ms`
    /// (`chusanApp.exe:0x012336c0`, queried by `0x00b52aa0` only when `soflan_dt > 0`).
    dcm_intervals: Vec<(f64, f64, f64)>,
    default_timeline: i32,
}

impl CompiledChart {
    /// Compiles `chart` into UMIGURI's runtime representation.
    #[must_use]
    pub fn compile(chart: &Chart, mirror: bool, force_fixed_judgment: bool) -> Self {
        let mut timelines: Vec<i32> = chart.events.scroll_speeds.iter().map(|c| c.timeline).collect();
        timelines.sort_unstable();
        timelines.dedup();
        let tracks: Vec<TimelineTrack> = timelines.into_iter().map(|t| TimelineTrack::new(&chart.events, t)).collect();

        let rules = Rules::for_chart(chart, force_fixed_judgment);
        let easy_tap = matches!(chart.metadata.difficulty, Difficulty::Basic | Difficulty::Advanced);
        // Step-change `SPDMOD` (`duration == 0`) bakes into per-note `note_speed`, whereas timed
        // CHUNITHM `DCM` intervals (`duration > 0`) are evaluated dynamically at `visual_time + soflan_dt`
        // (`chusanApp.exe:0x00b52aa0` -> `0x012336c0`).
        let mut sorted_note_speeds: Vec<(Tick, usize, f64)> = chart
            .events
            .note_speeds
            .iter()
            .enumerate()
            .filter(|(_, s)| s.duration == 0 && s.speed != 0.0)
            .map(|(i, s)| (s.tick, i, s.speed))
            .collect();
        sorted_note_speeds.sort_by_key(|&(t, i, _)| (t, i));
        let note_speed_at = |_timeline: i32, tick: Tick| -> f64 {
            let index = sorted_note_speeds.partition_point(|&(t, _, _)| t <= tick);
            if index == 0 { 1.0 } else { sorted_note_speeds[index - 1].2 }
        };

        let mut dcm_intervals: Vec<(f64, f64, f64)> = chart
            .events
            .note_speeds
            .iter()
            .filter(|s| s.duration > 0)
            .map(|s| {
                let start_ms = chart.events.seconds_at(s.tick) * 1000.0;
                let end_ms = chart.events.seconds_at(Tick(s.tick.0 + s.duration)) * 1000.0;
                (start_ms, end_ms, s.speed)
            })
            .collect();
        dcm_intervals.sort_by(|a, b| a.0.total_cmp(&b.0));

        // Exact `chusanApp.exe:0x0122f280` (`ExPromote`): non-Ex Tap/Hold/HeavenHold/Slide heads
        // completely covered by an ExTap / Ex-long head at the same tick are promoted to Ex.
        let ex_coverage = build_ex_promotion_map(&chart.notes);

        let mut notes = Vec::new();
        let mut next_id = 0usize;
        let mut max_tick = 0i32;

        // Collect all top-level notes and attached children (AIR, AIR-HOLD, AIR-SLIDE, etc.).
        for note in &chart.notes {
            note.walk(&mut |n| {
                max_tick = max_tick.max(n.tick.0);
            });
            compile_note_tree(
                chart,
                note,
                None,
                mirror,
                rules,
                &ex_coverage,
                &note_speed_at,
                &mut next_id,
                &mut notes,
            );
        }

        // Sort notes chronologically so runtime scanning is deterministic.
        notes.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.id.cmp(&b.id)));
        for (index, n) in notes.iter_mut().enumerate() {
            n.id = index;
        }

        let total_notes = notes
            .iter()
            .map(|n| match n.kind {
                PlayNoteKind::Tap
                | PlayNoteKind::ExTap(_)
                | PlayNoteKind::Flick(_)
                | PlayNoteKind::Damage
                | PlayNoteKind::Air { .. } => 1,
                PlayNoteKind::Hold | PlayNoteKind::Slide => 1 + n.ticks.len(),
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => n.ticks.len(),
                PlayNoteKind::AirCrush { head_judged, .. } => usize::from(head_judged) + n.ticks.len(),
            })
            .sum();

        let last_note_end_time = notes.iter().map(|n| n.end_time).fold(0.0_f64, f64::max);
        let end_time = last_note_end_time + END_PADDING_SECONDS;

        // Generate measure bar lines across the chart.
        // For CHUNITHM `.c2s` charts, follow `chusanApp.exe:0x0122992c` directly so `MET ... 0`
        // barline suppression and arbitrary fixed-grid MET resets match 1:1.
        let bar_lines = if chart.events.c2s_met_events.is_empty() {
            let last_bar = chart.events.bar_at(Tick(max_tick)) + TRAILING_BARS;
            let mut lines = Vec::with_capacity(usize::try_from(last_bar.max(0)).unwrap_or(0) + 1);
            for bar in 0..=last_bar.max(MINIMUM_LAST_BAR) {
                let tick = chart.events.bar_tick(bar).0;
                lines.push(BarLine { tick, time: chart.events.seconds_at(Tick(tick)) });
            }
            lines
        } else {
            let end_tick_for_bars = chart.events.tick_at_seconds(end_time).0.max(max_tick) + TICKS_PER_BAR * TRAILING_BARS;
            let mut lines = Vec::new();
            let meters = &chart.events.c2s_met_events;
            for (index, &(met_tick, number, denominator)) in meters.iter().enumerate() {
                let start_t = met_tick.0.max(0);
                let limit_t = meters.get(index + 1).map_or(end_tick_for_bars, |&(next_t, _, _)| next_t.0);
                lines.push(BarLine { tick: start_t, time: chart.events.seconds_at(Tick(start_t)) });
                if number > 0 && denominator > 0 {
                    let step = ((i64::from(TICKS_PER_BAR) * i64::from(number)) / i64::from(denominator)).max(1) as i32;
                    let mut t = start_t.saturating_add(step);
                    while t < limit_t {
                        lines.push(BarLine { tick: t, time: chart.events.seconds_at(Tick(t)) });
                        t = t.saturating_add(step);
                    }
                }
            }
            lines
        };

        // Generate CHUNITHM metronome clicks (`Fumen::createClick`, `chusanApp.exe:0x0122a6b0`):
        // every beat in the `MET` beat grid strictly before `CLK_DEF - 2/384 bar` (for standard
        // `CLK_DEF 384` in 4/4, beats 0..4 of bar 0 = 4 ticks), plus explicit `CLK` records.
        let mut metronome_ticks: Vec<i32> = Vec::new();
        if let Some(clock_definition) = chart.events.c2s_clock_definition_ticks
            && clock_definition > 0
        {
            const EPSILON_TICKS: i32 = 10; // 2 / 384 of a 1920-tick bar (`chusanApp.exe:0x0122a744`)
            let meters = &chart.events.c2s_met_events;
            if meters.is_empty() {
                let mut t = 0_i32;
                while t + EPSILON_TICKS < clock_definition {
                    metronome_ticks.push(t);
                    t = t.saturating_add(TICKS_PER_BEAT);
                }
            } else {
                for (index, &(met_tick, number, denominator)) in meters.iter().enumerate() {
                    let start_t = met_tick.0.max(0);
                    if start_t + EPSILON_TICKS >= clock_definition {
                        break;
                    }
                    let next_met = meters.get(index + 1).map_or(clock_definition, |&(tick, _, _)| tick.0);
                    let limit_t = next_met.min(clock_definition);
                    if number > 0 && denominator > 0 {
                        let beat_step = (TICKS_PER_BAR / denominator).max(1);
                        let mut t = start_t;
                        while t + EPSILON_TICKS < limit_t {
                            metronome_ticks.push(t);
                            t = t.saturating_add(beat_step);
                        }
                    }
                }
            }
        }
        for &clock in &chart.events.c2s_clock_ticks {
            metronome_ticks.push(clock.0.max(0));
        }
        metronome_ticks.sort_unstable();
        metronome_ticks.dedup();
        let metronome_times: Vec<f64> = metronome_ticks
            .into_iter()
            .map(|t| chart.events.seconds_at(Tick(t)))
            .collect();

        let has_scroll_modifiers = !chart.events.scroll_speeds.is_empty() || !chart.events.note_speeds.is_empty();
        let default_timeline = chart.metadata.main_timeline;
        let mut has_damage = false;
        let mut has_air_crush = false;
        let mut has_air_down = false;
        let mut has_inverted_air = false;
        let mut prefix_max_end_time = Vec::with_capacity(notes.len());
        let mut running_max = f64::NEG_INFINITY;
        for n in &notes {
            running_max = running_max.max(n.end_time);
            prefix_max_end_time.push(running_max);
            match n.kind {
                PlayNoteKind::Damage => has_damage = true,
                PlayNoteKind::AirCrush { .. } => has_air_crush = true,
                PlayNoteKind::Air { down, inverted, .. } => {
                    has_air_down |= down;
                    has_inverted_air |= inverted;
                }
                PlayNoteKind::AirHold { inverted } | PlayNoteKind::AirSlide { inverted } => {
                    has_inverted_air |= inverted;
                }
                _ => {}
            }
        }

        Self {
            notes,
            prefix_max_end_time,
            bar_lines,
            metronome_times,
            total_notes,
            easy_tap,
            last_note_end_time,
            end_time,
            has_scroll_modifiers,
            has_damage,
            has_air_crush,
            has_air_down,
            has_inverted_air,
            tracks,
            dcm_intervals,
            default_timeline,
        }
    }

    /// Evaluates `chusanApp.exe:0x012336c0` (`DCM` speed multiplier at `query_ms`).
    #[inline]
    fn dcm_multiplier_at_ms(&self, query_ms: f64) -> f64 {
        for &(start_ms, end_ms, speed) in &self.dcm_intervals {
            if query_ms + 1.0 < start_ms {
                break;
            }
            if query_ms + 1.0 < end_ms && speed != 0.0 {
                return speed;
            }
        }
        1.0
    }

    /// Returns the minimal contiguous index range `low..hi` containing every note with
    /// `note.end_time >= min_end_time` and `note.time <= max_start_time` in `O(log N)`.
    #[inline]
    #[must_use]
    pub fn active_note_range(&self, min_end_time: f64, max_start_time: f64) -> std::ops::Range<usize> {
        let low = self.prefix_max_end_time.partition_point(|&m| m < min_end_time);
        let high = self.notes.partition_point(|n| n.time <= max_start_time);
        low..high.max(low)
    }

    /// Evaluates the integrated scroll-speed timeline at `time` on `timeline`.
    #[inline]
    #[must_use]
    pub fn integrated_time(&self, time: f64, timeline: i32) -> f64 {
        if self.tracks.is_empty() {
            return time;
        }
        if let Some(track) = self.tracks.iter().find(|t| t.timeline == timeline) {
            track.evaluate(time)
        } else {
            time
        }
    }

    /// Computes normalized scroll progress `Pg` (for future notes `note_time >= visual_time`)
    /// or `Og` (for past notes `note_time < visual_time`), matching `chusanApp.exe:0x00b52aa0`
    /// (`DCM` queried at `(visual_time + soflan_dt) * 1000.0` ms only when `soflan_dt > 0.0`)
    /// and `game_pretty.js` lines 8623–8627, 9453, 9465.
    #[inline]
    #[must_use]
    pub fn progress(&self, note_time: f64, timeline: i32, note_speed: f64, visual_time: f64, high_speed_division: f64) -> f64 {
        if note_time >= visual_time {
            let soflan_dt = if self.tracks.is_empty() {
                note_time - visual_time
            } else {
                self.integrated_time(note_time, timeline) - self.integrated_time(visual_time, timeline)
            };
            let dcm = if !self.dcm_intervals.is_empty() && soflan_dt > 0.0 {
                self.dcm_multiplier_at_ms((visual_time + soflan_dt) * 1000.0)
            } else {
                1.0
            };
            (soflan_dt * note_speed * dcm) / high_speed_division
        } else {
            (note_time - visual_time) / high_speed_division
        }
    }

    /// Convenience wrapper for `progress(...)` with an explicit per-note `SPDMOD` multiplier.
    #[must_use]
    pub fn note_progress(
        &self,
        timeline: i32,
        note_speed: f64,
        visual_time: f64,
        note_time: f64,
        high_speed_division: f64,
    ) -> f64 {
        self.progress(note_time, timeline, note_speed, visual_time, high_speed_division)
    }

    /// Convenience wrapper for `progress(..., note_speed = 1.0)`.
    #[must_use]
    pub fn scroll_progress(&self, timeline: i32, visual_time: f64, note_time: f64, high_speed_division: f64) -> f64 {
        self.progress(note_time, timeline, 1.0, visual_time, high_speed_division)
    }

    /// Progress of a measure bar line on the chart's default timeline, matching
    /// `chusanApp.exe:0x00dfa736..0x00dfa76b` (`BarLineUpdate`): evaluates soflan with
    /// `apply_past = 0` (`0x00b53940`) and calls `calcZ(..., use_dcm = 0)` so bar lines
    /// never apply `DCM` speed multipliers.
    #[must_use]
    pub fn bar_progress(&self, bar_time: f64, visual_time: f64, high_speed_division: f64) -> f64 {
        if bar_time >= visual_time {
            let soflan_dt = if self.tracks.is_empty() {
                bar_time - visual_time
            } else {
                self.integrated_time(bar_time, self.default_timeline)
                    - self.integrated_time(visual_time, self.default_timeline)
            };
            soflan_dt / high_speed_division
        } else {
            (bar_time - visual_time) / high_speed_division
        }
    }

    /// Interpolates `(lane, width, height)` of a long note at `time` along its path.
    #[must_use]
    pub fn sample_long_at(path: &[PathNode], time: f64) -> Option<(f64, f64, f64)> {
        let first = path.first()?;
        let last = path.last()?;
        if time <= first.time {
            return Some((first.lane, first.width, f64::from(first.height)));
        }
        if time >= last.time {
            return Some((last.lane, last.width, f64::from(last.height)));
        }
        let index = path.partition_point(|p| p.time <= time).saturating_sub(1);
        let a = path[index];
        let b = path[index + 1];
        let delta_time = (b.time - a.time).max(SAME_TIME_SECONDS);
        let t = ((time - a.time) / delta_time).clamp(0.0, 1.0);
        Some((
            a.lane + (b.lane - a.lane) * t,
            a.width + (b.width - a.width) * t,
            f64::from(a.height) + f64::from(b.height - a.height) * t,
        ))
    }
}

impl CompiledNote {
    /// Interpolates `(lane, width, height)` along this long note's path at `time`.
    #[must_use]
    pub fn sample_path_at(&self, time: f64) -> Option<(f64, f64, f64)> {
        CompiledChart::sample_long_at(&self.path, time)
    }
}

fn bpm_at(events: &Events, tick: Tick) -> f64 {
    let index = events.bpm_changes.partition_point(|b| b.tick <= tick);
    if index == 0 { DEFAULT_BPM } else { events.bpm_changes[index - 1].bpm }
}

/// Exact `chusanApp.exe:0x01235500`: tutorial sustain ticks are suppressed ONLY strictly
/// inside a zero-speed `SFL` interval (`start < tick < end`), never at the start boundary.
fn is_strictly_stopped_for_tutorial(events: &Events, timeline: i32, tick: i32) -> bool {
    let mut speed = 1.0;
    let mut start_tick = i32::MIN;
    for change in events.scroll_speeds.iter().filter(|c| c.timeline == timeline) {
        if tick < change.tick.0 {
            break;
        }
        speed = change.speed;
        start_tick = change.tick.0;
    }
    speed == 0.0 && tick > start_tick
}

/// Combo tick interval in model (1920/bar) ticks.
fn combo_step_ticks(bpm: f64, progress_judge_bpm: f64, rules: Rules) -> i32 {
    if matches!(rules, Rules::Legacy) {
        return LEGACY_COMBO_STEP_TICKS;
    }
    progress_judge_step_ticks(bpm, progress_judge_bpm)
}

#[expect(clippy::too_many_arguments, reason = "recursive chart note compiler")]
#[expect(clippy::too_many_lines, reason = "handles all 11 UMIGURI note kinds in one pass")]
fn compile_note_tree<F: Fn(i32, Tick) -> f64>(
    chart: &Chart,
    note: &Note,
    parent_kind: Option<NoteKind>,
    mirror: bool,
    rules: Rules,
    ex_coverage: &HashMap<(Tick, i32), Direction>,
    note_speed_at: &F,
    next_id: &mut usize,
    out: &mut Vec<CompiledNote>,
) {
    let time = chart.events.seconds_at(note.tick);
    let lane = mirror_lane(note.x, note.width, mirror);
    let width = note.width.clamp(1, FIELD_LANES);
    let speed = note_speed_at(note.timeline, note.tick);

    match note.kind {
        NoteKind::Click | NoteKind::AirString | NoteKind::Reserved12 | NoteKind::Reserved13 => {}
        NoteKind::Tap => {
            let id = *next_id;
            *next_id += 1;
            let kind = match promoted_ex_direction(ex_coverage, note) {
                Some(dir) => PlayNoteKind::ExTap(mirror_direction(dir, mirror)),
                None => PlayNoteKind::Tap,
            };
            out.push(CompiledNote {
                id,
                kind,
                tick: note.tick.0,
                time,
                lane,
                width,
                height: 0,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Tap), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
        }
        NoteKind::ExTap => {
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::ExTap(mirror_direction(note.direction, mirror)),
                tick: note.tick.0,
                time,
                lane,
                width,
                height: 0,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::ExTap), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
        }
        NoteKind::Flick => {
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::Flick(mirror_direction(note.direction, mirror)),
                tick: note.tick.0,
                time,
                lane,
                width,
                height: 0,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Flick), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
        }
        NoteKind::Damage => {
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::Damage,
                tick: note.tick.0,
                time,
                lane,
                width,
                height: 0,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Damage), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
        }
        NoteKind::Air => {
            let down = note.is_air_down();
            let inverted = note.is_air_inverted();
            let direction = mirror_direction(note.direction, mirror);
            let air_long_child = note
                .children
                .iter()
                .find(|c| matches!(c.kind, NoteKind::AirHold | NoteKind::AirSlide) && c.long_attribute == LongAttribute::Begin);
            let chains_air_long = air_long_child.is_some();
            // `AirSlideNote::setup` (`chusanApp.exe:0x00c6515c..0x00c65185`) scales the head
            // `ntt_airup_NN` arrow from the child AirSlide's start height `h0`, while standalone
            // `AirNote` (`0x00c5b573`) and `AirHoldNote` (`0x00c61073`) use standard height `80`.
            let height = if note.height > 0 {
                note.height
            } else if let Some(child) = air_long_child {
                default_air_long_height(child.height)
            } else {
                0
            };
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::Air {
                    down,
                    direction,
                    inverted,
                    seat: match parent_kind {
                        Some(NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) => AirSeat::Long,
                        Some(NoteKind::Flick) => AirSeat::Flick,
                        _ => AirSeat::Tap,
                    },
                    chains_air_long,
                },
                tick: note.tick.0,
                time,
                lane,
                width,
                height,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Air), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
        }
        NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide => {
            if note.long_attribute != LongAttribute::Begin {
                return;
            }
            let is_slide = note.kind == NoteKind::Slide;
            let (ex_head, raw_ex_dir) = if note.ex_attribute == ExAttribute::ExJudge {
                (true, note.direction)
            } else if let Some(dir) = promoted_ex_direction(ex_coverage, note) {
                (true, dir)
            } else {
                (false, Direction::Up)
            };
            let no_line = is_slide && note.slide_line_style() == SlideLineStyle::NoCenterLine;

            // Separate same-kind chain nodes from attached AIR/etc. children.
            let mut chain: Vec<&Note> = vec![note];
            let mut attached: Vec<&Note> = Vec::new();
            for child in &note.children {
                if child.kind == note.kind {
                    chain.push(child);
                } else {
                    attached.push(child);
                }
            }

            // Build dense visual/sampling path (sampling curved SLIDEs every 30 ticks with 2D Bezier).
            let mut path = Vec::new();
            let mut relay_nodes = Vec::new();
            let mut index = 0usize;
            while index < chain.len() {
                let n = chain[index];
                if n.long_attribute == LongAttribute::CurveControl {
                    index += 1;
                    continue;
                }
                let n_lane = f64::from(mirror_lane(n.x, n.width, mirror));
                let n_width = f64::from(n.width.clamp(1, FIELD_LANES));
                let n_time = chart.events.seconds_at(n.tick);
                let is_end = n.long_attribute == LongAttribute::End;
                let is_relay = matches!(n.long_attribute, LongAttribute::Step | LongAttribute::End);
                let has_air_child = is_end && n.children.iter().any(|c| c.kind == NoteKind::Air);
                let point = PathNode {
                    tick: n.tick.0,
                    time: n_time,
                    lane: n_lane,
                    width: n_width,
                    height: 0,
                    timeline: n.timeline,
                    note_speed: note_speed_at(n.timeline, n.tick),
                    is_action_or_relay: is_relay,
                    is_end,
                    hidden_tail: false,
                    has_air_child,
                };
                path.push(point);
                if index > 0 && is_relay {
                    relay_nodes.push(point);
                }

                // If followed by one or more CurveControl nodes, evaluate UMIGURI's 2D (left, t) & (right, t) Bezier.
                if is_slide && index + 1 < chain.len() && chain[index + 1].long_attribute == LongAttribute::CurveControl {
                    let mut next_index = index + 1;
                    while next_index < chain.len() && chain[next_index].long_attribute == LongAttribute::CurveControl {
                        next_index += 1;
                    }
                    if let Some(next_anchor) = chain.get(next_index) {
                        let end_lane = f64::from(mirror_lane(next_anchor.x, next_anchor.width, mirror));
                        let end_width = f64::from(next_anchor.width.clamp(1, FIELD_LANES));
                        let span = (next_anchor.tick.0 - n.tick.0).max(1);
                        let mut left_points = Vec::with_capacity(next_index - index + 1);
                        let mut right_points = Vec::with_capacity(next_index - index + 1);
                        left_points.push([n_lane, 0.0]);
                        right_points.push([n_lane + n_width, 0.0]);
                        for control in &chain[index + 1..next_index] {
                            let o = (f64::from(control.tick.0 - n.tick.0) / f64::from(span)).clamp(0.0, 1.0);
                            let c_lane = f64::from(mirror_lane(control.x, control.width, mirror));
                            let c_width = f64::from(control.width.clamp(1, FIELD_LANES));
                            let center = c_lane + c_width * 0.5;
                            let half = f64::midpoint(n_width, (end_width - n_width) * o);
                            left_points.push([center - half, o]);
                            right_points.push([center + half, o]);
                        }
                        left_points.push([end_lane, 1.0]);
                        right_points.push([end_lane + end_width, 1.0]);
                        let steps = (span / CURVE_SAMPLE_TICKS).max(2);
                        let clamp_field = !chart.metadata.extended_field;
                        for s in 1..steps {
                            let t = f64::from(s) / f64::from(steps);
                            let l = evaluate_bezier_2d(&left_points, t);
                            let r = evaluate_bezier_2d(&right_points, t);
                            let tick = n.tick.0 + ((f64::from(span) * l[1]).round() as i32);
                            let (i_lane, i_width) = if clamp_field {
                                let max_lane = f64::from(FIELD_LANES);
                                let left = l[0].clamp(0.0, max_lane - MINIMUM_CURVE_WIDTH);
                                let right = r[0].clamp(left + MINIMUM_CURVE_WIDTH, max_lane);
                                (left, right - left)
                            } else {
                                (l[0], (r[0] - l[0]).max(MINIMUM_CURVE_WIDTH))
                            };
                            path.push(PathNode {
                                tick,
                                time: chart.events.seconds_at(Tick(tick)),
                                lane: i_lane,
                                width: i_width,
                                height: 0,
                                timeline: n.timeline,
                                note_speed: note_speed_at(n.timeline, Tick(tick)),
                                is_action_or_relay: false,
                                is_end: false,
                                hidden_tail: false,
                                has_air_child: false,
                            });
                        }
                    }
                }
                index += 1;
            }

            let end_time = path.last().map_or(time, |p| p.time);
            let end_has_air_child = path.last().is_some_and(|p| p.has_air_child);
            let progress_judge_bpm = chart.metadata.progress_judge_bpm;
            let progress_judge_aer = chart.metadata.progress_judge_aer;

            // Exact `chusanApp.exe:0x0122b8c3` / `0x0122c303` (`ProgJudge`) via `chunithm-notes`.
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attribute != LongAttribute::CurveControl).collect();
            let generated = generate_ground_long_ticks(
                &anchors,
                end_has_air_child,
                chart.metadata.tutorial,
                progress_judge_bpm,
                progress_judge_aer,
                |t| combo_step_ticks(bpm_at(&chart.events, t), progress_judge_bpm, rules),
                |t| bpm_at(&chart.events, t),
                |tl, t| is_strictly_stopped_for_tutorial(&chart.events, tl, t.0),
            );
            let step_times: Vec<f64> = generated.step_ticks.into_iter().map(|t| chart.events.seconds_at(t)).collect();
            let uncounted_ticks: Vec<f64> = generated.uncounted.into_iter().map(|t| chart.events.seconds_at(t)).collect();
            let mut ticks: Vec<LongTick> = Vec::with_capacity(generated.counted.len());
            for pt in generated.counted {
                let t_seconds = chart.events.seconds_at(pt.tick);
                if let Some(anchor_idx) = pt.anchor_index {
                    let anchor = anchors[anchor_idx];
                    ticks.push(LongTick {
                        time: t_seconds,
                        lane: f64::from(mirror_lane(anchor.x, anchor.width, mirror)),
                        width: f64::from(anchor.width.clamp(1, FIELD_LANES)),
                        height: 0,
                        timeline: anchor.timeline,
                        note_speed: note_speed_at(anchor.timeline, anchor.tick),
                        kind: pt.kind,
                    });
                } else if let Some((sl, sw, _)) = CompiledChart::sample_long_at(&path, t_seconds) {
                    ticks.push(LongTick {
                        time: t_seconds,
                        lane: sl,
                        width: sw,
                        height: 0,
                        timeline: note.timeline,
                        note_speed: note_speed_at(note.timeline, pt.tick),
                        kind: pt.kind,
                    });
                }
            }
            ticks.sort_by(|a, b| a.time.total_cmp(&b.time));

            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: if is_slide { PlayNoteKind::Slide } else { PlayNoteKind::Hold },
                tick: note.tick.0,
                time,
                lane,
                width,
                height: 0,
                timeline: note.timeline,
                note_speed: speed,
                ex_head,
                ex_direction: if ex_head { mirror_direction(raw_ex_dir, mirror) } else { Direction::Up },
                no_line,
                path,
                ticks,
                step_times,
                uncounted_ticks,
                end_time,
            });

            // Compile attached AIR/etc. notes on the head or end of the hold/slide.
            for child in attached {
                compile_note_tree(chart, child, Some(note.kind), mirror, rules, ex_coverage, note_speed_at, next_id, out);
            }
            for node_child in &chain[1..] {
                for sub in &node_child.children {
                    compile_note_tree(chart, sub, Some(note.kind), mirror, rules, ex_coverage, note_speed_at, next_id, out);
                }
            }
        }
        NoteKind::AirHold | NoteKind::AirSlide => {
            if note.long_attribute != LongAttribute::Begin {
                return;
            }
            let inverted = note.is_air_inverted();

            let mut path = Vec::new();
            let mut action_nodes = Vec::new();
            let mut chain: Vec<&Note> = vec![note];
            for child in &note.children {
                if child.kind == note.kind {
                    chain.push(child);
                }
            }
            // UMIGURI auto-promotes AirHold (`ue`) with non-standard height (`G0 != 8`, i.e. height != 80)
            // or moving lane/width into AirSlide (`t0`).
            let is_air_slide = note.kind == NoteKind::AirSlide
                || chain.iter().any(|n| default_air_long_height(n.height) != DEFAULT_AIR_LONG_HEIGHT || n.x != note.x || n.width != note.width);
            let mut index = 0usize;
            while index < chain.len() {
                let n = chain[index];
                if n.long_attribute == LongAttribute::CurveControl {
                    index += 1;
                    continue;
                }
                let n_lane = f64::from(mirror_lane(n.x, n.width, mirror));
                let n_width = f64::from(n.width.clamp(1, FIELD_LANES));
                let n_height = default_air_long_height(n.height);
                let n_time = chart.events.seconds_at(n.tick);
                let is_end = n.long_attribute == LongAttribute::End;
                let is_action = index > 0 && matches!(n.long_attribute, LongAttribute::Step | LongAttribute::End);
                let point = PathNode {
                    tick: n.tick.0,
                    time: n_time,
                    lane: n_lane,
                    width: n_width,
                    height: n_height,
                    timeline: n.timeline,
                    note_speed: note_speed_at(n.timeline, n.tick),
                    is_action_or_relay: is_action,
                    is_end,
                    hidden_tail: n.long_attribute == LongAttribute::EndNoAction,
                    has_air_child: false,
                };
                path.push(point);
                if is_action {
                    action_nodes.push(point);
                }

                // Sample curved AIR-SLIDE segments with UMIGURI's 2D (left, t) & (right, t) Bezier every 30 ticks.
                if is_air_slide && index + 1 < chain.len() && chain[index + 1].long_attribute == LongAttribute::CurveControl {
                    let mut next_index = index + 1;
                    while next_index < chain.len() && chain[next_index].long_attribute == LongAttribute::CurveControl {
                        next_index += 1;
                    }
                    if let Some(next_anchor) = chain.get(next_index) {
                        let end_lane = f64::from(mirror_lane(next_anchor.x, next_anchor.width, mirror));
                        let end_width = f64::from(next_anchor.width.clamp(1, FIELD_LANES));
                        let span = (next_anchor.tick.0 - n.tick.0).max(1);
                        let mut left_points = Vec::with_capacity(next_index - index + 1);
                        let mut right_points = Vec::with_capacity(next_index - index + 1);
                        let mut control_heights = Vec::with_capacity(next_index - index + 1);
                        left_points.push([n_lane, 0.0]);
                        right_points.push([n_lane + n_width, 0.0]);
                        control_heights.push(f64::from(n_height));
                        for control in &chain[index + 1..next_index] {
                            let o = (f64::from(control.tick.0 - n.tick.0) / f64::from(span)).clamp(0.0, 1.0);
                            let c_lane = f64::from(mirror_lane(control.x, control.width, mirror));
                            let c_width = f64::from(control.width.clamp(1, FIELD_LANES));
                            let center = c_lane + c_width * 0.5;
                            let half = f64::midpoint(n_width, (end_width - n_width) * o);
                            left_points.push([center - half, o]);
                            right_points.push([center + half, o]);
                            control_heights.push(f64::from(default_air_long_height(control.height)));
                        }
                        left_points.push([end_lane, 1.0]);
                        right_points.push([end_lane + end_width, 1.0]);
                        control_heights.push(f64::from(default_air_long_height(next_anchor.height)));
                        let steps = (span / CURVE_SAMPLE_TICKS).max(2);
                        let clamp_field = !chart.metadata.extended_field;
                        for s in 1..steps {
                            let t = f64::from(s) / f64::from(steps);
                            let l = evaluate_bezier_2d(&left_points, t);
                            let r = evaluate_bezier_2d(&right_points, t);
                            let tick = n.tick.0 + ((f64::from(span) * l[1]).round() as i32);
                            let (i_lane, i_width) = if clamp_field {
                                let max_lane = f64::from(FIELD_LANES);
                                let left = l[0].clamp(0.0, max_lane - MINIMUM_CURVE_WIDTH);
                                let right = r[0].clamp(left + MINIMUM_CURVE_WIDTH, max_lane);
                                (left, right - left)
                            } else {
                                (l[0], (r[0] - l[0]).max(MINIMUM_CURVE_WIDTH))
                            };
                            let i_height = evaluate_bezier_1d(&control_heights, t).round() as i32;
                            path.push(PathNode {
                                tick,
                                time: chart.events.seconds_at(Tick(tick)),
                                lane: i_lane,
                                width: i_width,
                                height: i_height,
                                timeline: n.timeline,
                                note_speed: note_speed_at(n.timeline, Tick(tick)),
                                is_action_or_relay: false,
                                is_end: false,
                                hidden_tail: false,
                                has_air_child: false,
                            });
                        }
                    }
                }
                index += 1;
            }

            let end_time = path.last().map_or(time, |p| p.time);
            let progress_judge_bpm = chart.metadata.progress_judge_bpm;
            let progress_judge_aer = chart.metadata.progress_judge_aer;

            // Exact `chusanApp.exe:0x0122c9f1` / `0x0122d065` (`ProgJudge`) via `chunithm-notes`.
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attribute != LongAttribute::CurveControl).collect();
            let generated = generate_air_long_ticks(
                &anchors,
                chart.metadata.tutorial,
                progress_judge_bpm,
                progress_judge_aer,
                |t| combo_step_ticks(bpm_at(&chart.events, t), progress_judge_bpm, rules),
                |t| bpm_at(&chart.events, t),
                |tl, t| is_strictly_stopped_for_tutorial(&chart.events, tl, t.0),
            );
            let mut ticks: Vec<LongTick> = Vec::with_capacity(generated.len());
            for pt in generated {
                let t_seconds = chart.events.seconds_at(pt.tick);
                if let Some(anchor_idx) = pt.anchor_index {
                    let anchor = anchors[anchor_idx];
                    ticks.push(LongTick {
                        time: t_seconds,
                        lane: f64::from(mirror_lane(anchor.x, anchor.width, mirror)),
                        width: f64::from(anchor.width.clamp(1, FIELD_LANES)),
                        height: default_air_long_height(anchor.height),
                        timeline: anchor.timeline,
                        note_speed: note_speed_at(anchor.timeline, anchor.tick),
                        kind: pt.kind,
                    });
                } else if let Some((sl, sw, sh)) = CompiledChart::sample_long_at(&path, t_seconds) {
                    ticks.push(LongTick {
                        time: t_seconds,
                        lane: sl,
                        width: sw,
                        height: sh.round() as i32,
                        timeline: note.timeline,
                        note_speed: note_speed_at(note.timeline, pt.tick),
                        kind: pt.kind,
                    });
                }
            }
            ticks.sort_by(|a, b| a.time.total_cmp(&b.time));

            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: if is_air_slide {
                    PlayNoteKind::AirSlide { inverted }
                } else {
                    PlayNoteKind::AirHold { inverted }
                },
                tick: note.tick.0,
                time,
                lane,
                width,
                height: default_air_long_height(note.height),
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path,
                ticks,
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time,
            });
        }
        NoteKind::AirCrush => {
            if note.long_attribute != LongAttribute::Begin {
                return;
            }
            let mut path = Vec::new();
            let mut chain: Vec<&Note> = vec![note];
            for child in &note.children {
                if child.kind == NoteKind::AirCrush {
                    chain.push(child);
                }
            }
            for n in &chain {
                if n.long_attribute == LongAttribute::CurveControl {
                    continue;
                }
                path.push(PathNode {
                    tick: n.tick.0,
                    time: chart.events.seconds_at(n.tick),
                    lane: f64::from(mirror_lane(n.x, n.width, mirror)),
                    width: f64::from(n.width.clamp(1, FIELD_LANES)),
                    height: n.height,
                    timeline: n.timeline,
                    note_speed: note_speed_at(n.timeline, n.tick),
                    is_action_or_relay: false,
                    is_end: n.long_attribute == LongAttribute::End,
                    hidden_tail: false,
                    has_air_child: false,
                });
            }
            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            // Color 35 (`CRUSH_COLOUR_NONE`) hides only the trace line (`k.hc`), not judged boxes.
            let head_judged = note.crush_interval > 0;

            let mut ticks = Vec::new();
            if head_judged && note.crush_interval > 0 && note.crush_interval != crate::model::CRUSH_HEAD_ONLY {
                let mut current_tick = note.tick.0.saturating_add(note.crush_interval);
                while current_tick <= end_tick {
                    let t_seconds = chart.events.seconds_at(Tick(current_tick));
                    if let Some((sl, sw, sh)) = CompiledChart::sample_long_at(&path, t_seconds) {
                        ticks.push(LongTick {
                            time: t_seconds,
                            lane: sl,
                            width: sw,
                            height: sh.round() as i32,
                            timeline: note.timeline,
                            note_speed: note_speed_at(note.timeline, Tick(current_tick)),
                            kind: LongTickKind::AirCrushTick,
                        });
                    }
                    let Some(next) = current_tick.checked_add(note.crush_interval) else { break };
                    current_tick = next;
                }
            }

            let axis = match note.ex_attribute {
                ExAttribute::AxisY => AirCrushAxis::AxisY,
                ExAttribute::AxisZ => AirCrushAxis::AxisZ,
                ExAttribute::Trace => AirCrushAxis::Trace,
                _ => AirCrushAxis::Default,
            };
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::AirCrush { color: note.variation, head_judged, axis },
                tick: note.tick.0,
                time,
                lane,
                width,
                height: note.height,
                timeline: note.timeline,
                note_speed: speed,
                ex_head: false,
                ex_direction: Direction::Up,
                no_line: false,
                path,
                ticks,
                step_times: Vec::new(),
                uncounted_ticks: Vec::new(),
                end_time,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{NoteSpeedChange, ObjectId, ScrollSpeedChange};

    use super::*;

    #[test]
    fn mirror_flips_lanes_and_directions_as_umiguri_lw() {
        let mut tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 2, 4);
        let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(480), 2, 4);
        air.direction = Direction::UpLeft;
        tap.children.push(air);
        let chart = Chart { notes: vec![tap], ..Chart::default() };

        let compiled = CompiledChart::compile(&chart, true, true);
        assert_eq!(compiled.notes.len(), 2);
        // 16 - 4 - 2 = 10
        assert_eq!(compiled.notes[0].lane, 10);
        assert_eq!(compiled.notes[1].lane, 10);
        assert!(matches!(compiled.notes[1].kind, PlayNoteKind::Air { direction: Direction::UpRight, .. }));
    }

    #[test]
    fn zero_note_speed_entry_is_skipped_like_the_game() {
        let mut chart = Chart::default();
        for (tick, speed) in [(0, 2.0), (960, 0.0), (1920, 0.5)] {
            chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(tick), duration: 0, speed });
        }
        for tick in [480, 1440, 2400] {
            chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(tick), 0, 4));
        }
        let compiled = CompiledChart::compile(&chart, false, true);
        let speeds: Vec<f64> = compiled.notes.iter().map(|n| n.note_speed).collect();
        // The `0` entry at tick 960 leaves the earlier `2.0` in force.
        assert_eq!(speeds, vec![2.0, 2.0, 0.5]);
    }

    #[test]
    fn scroll_speed_integration_matches_umiguri_tw() {
        let mut chart = Chart::default();
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            timeline: 0,
            tick: Tick(960), // 1.0s at 120 BPM
            speed: 2.0,
        });
        let compiled = CompiledChart::compile(&chart, false, true);
        // At 120 BPM, tick 1920 = 2.0s. From 0..1s speed=1 (dist=1), from 1..2s speed=2 (dist=2), total=3.
        let pg = compiled.progress(2.0, 0, 1.0, 0.0, 1.0);
        assert!((pg - 3.0).abs() < 1e-9);
        // Past notes use linear (note_time - visual_time) / div.
        let og = compiled.progress(0.5, 0, 1.0, 1.0, 1.0);
        assert!((og - (-0.5)).abs() < 1e-9);
    }

    #[test]
    fn air_children_compile_air_holds_and_head_only_air_crush_does_not_overflow() {
        let mut tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4);
        let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(480), 4, 4);
        let mut hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(480), 4, 4);
        hold.height = 80;
        let mut hold_end = Note::new(NoteKind::AirHold, LongAttribute::End, Tick(960), 4, 4);
        hold_end.height = 80;
        hold.children.push(hold_end);
        air.children.push(hold);
        tap.children.push(air);

        let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(1440), 2, 6);
        crush.height = 80;
        crush.variation = 0;
        crush.crush_interval = crate::model::CRUSH_HEAD_ONLY;
        let mut crush_end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(1920), 6, 4);
        crush_end.height = 120;
        crush.children.push(crush_end);

        let chart = Chart { notes: vec![tap, crush], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.notes.len(), 4);
        assert!(matches!(compiled.notes[0].kind, PlayNoteKind::Tap));
        assert!(matches!(compiled.notes[1].kind, PlayNoteKind::Air { .. }));
        assert!(matches!(compiled.notes[2].kind, PlayNoteKind::AirHold { .. }));
        assert_eq!(compiled.notes[2].path.len(), 2);
        assert!(matches!(compiled.notes[3].kind, PlayNoteKind::AirCrush { head_judged: true, .. }));
        assert!(compiled.notes[3].ticks.is_empty());
    }

    #[test]
    fn air_slide_multi_control_bezier_and_default_height() {
        let mut slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 2, 4);
        // Leave height == 0 to verify default 80 promotion.
        let mut c1 = Note::new(NoteKind::AirSlide, LongAttribute::CurveControl, Tick(720), 6, 4);
        c1.height = 120;
        let mut c2 = Note::new(NoteKind::AirSlide, LongAttribute::CurveControl, Tick(960), 10, 4);
        c2.height = 120;
        let mut end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(1200), 12, 4);
        end.height = 80;
        slide.children.push(c1);
        slide.children.push(c2);
        slide.children.push(end);

        let chart = Chart { notes: vec![slide], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.notes.len(), 1);
        let note = &compiled.notes[0];
        assert_eq!(note.height, 80);
        assert!(note.path.len() > 4, "cubic Bezier should sample intermediate points");
        // Midpoint height should rise above 80 because both controls are at 120.
        let mid = note.path[note.path.len() / 2];
        assert!(mid.height > 90 && mid.height <= 120, "unexpected midpoint height {}", mid.height);
        assert!(note.ticks.iter().any(|t| t.kind == LongTickKind::AirActionEnd));
    }

    #[test]
    fn damage_notes_compile_attached_air_and_air_slide_children() {
        let mut mine = Note::new(NoteKind::Damage, LongAttribute::None, Tick(480), -16, 4);
        let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(480), -16, 4);
        air.direction = Direction::DownRight;
        let mut slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), -16, 4);
        slide.height = 80;
        let mut end = Note::new(NoteKind::AirSlide, LongAttribute::EndNoAction, Tick(960), -12, 4);
        end.height = 80;
        slide.children.push(end);
        air.children.push(slide);
        mine.children.push(air);

        let mut chart = Chart { notes: vec![mine], ..Chart::default() };
        chart.metadata.extended_field = true;
        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.notes.len(), 3, "Damage + Air + AirSlide must all compile");
        assert!(matches!(compiled.notes[0].kind, PlayNoteKind::Damage));
        assert_eq!(compiled.notes[0].lane, -16);
        assert!(matches!(compiled.notes[1].kind, PlayNoteKind::Air { direction: Direction::DownRight, .. }));
        assert!(matches!(compiled.notes[2].kind, PlayNoteKind::AirSlide { .. }));
    }

    #[test]
    fn air_slide_head_height_propagates_to_parent_air() {
        for (raw_height, expected_height) in [(16, 16), (32, 32), (0, 80), (238, 238), (784, 784)] {
            let mut tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4);
            let mut air = Note::new(NoteKind::Air, LongAttribute::None, Tick(480), 4, 4);
            let mut slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 4, 4);
            slide.height = raw_height;
            let mut end = Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(960), 8, 4);
            end.height = 80;
            slide.children.push(end);
            air.children.push(slide);
            tap.children.push(air);

            let chart = Chart { notes: vec![tap], ..Chart::default() };
            let compiled = CompiledChart::compile(&chart, false, true);
            let compiled_air = compiled
                .notes
                .iter()
                .find(|n| matches!(n.kind, PlayNoteKind::Air { .. }))
                .expect("compiled Air");
            assert_eq!(compiled_air.height, expected_height, "raw_h={raw_height}");
        }
    }

    #[test]
    fn ex_promote_upgrades_slide_head_to_extap_when_paired_with_chr() {
        // `chusanApp.exe:0x0122f280`: a CHR overlapping a Slide head promotes the Slide head to Ex.
        let text = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
CHR\t1\t0\t4\t4\tLC
SLD\t1\t0\t4\t4\t192\t8\t4\tSLD
";
        let chart = crate::c2s::parse(text).expect("parse");
        let compiled = CompiledChart::compile(&chart, false, true);
        let slide = compiled
            .notes
            .iter()
            .find(|n| matches!(n.kind, PlayNoteKind::Slide))
            .expect("compiled slide");
        assert!(slide.ex_head, "SLD head paired with CHR should be promoted by ExPromote");
        assert_eq!(slide.ex_direction, Direction::RotateLeft);
    }

    #[test]
    fn dynamic_dcm_scales_scroll_progress_only_before_judge_line() {
        // `chusanApp.exe:0x00b52aa0` + `0x012336c0`: DCM evaluates at `visual_time + soflan_dt`
        // only when `soflan_dt > 0`.
        let text = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
DCM\t1\t0\t384\t2.0000
TAP\t1\t192\t4\t4
";
        let chart = crate::c2s::parse(text).expect("parse");
        let compiled = CompiledChart::compile(&chart, false, true);
        let note = &compiled.notes[0];
        // Note is at 1:192 = 3.0s; DCM covers [2.0s, 4.0s) with factor 2.0.
        // At visual_time = 2.5s, soflan_dt = +0.5s -> eval_time = 3.0s (inside DCM) -> scaled by 2.0!
        let pg_before = compiled.progress(note.time, 0, 1.0, 2.5, 1.0);
        let pg_unscaled = note.time - 2.5;
        assert!(
            (pg_before - pg_unscaled * 2.0).abs() < 1e-6,
            "expected DCM x2 before judge line: got {pg_before}, base {pg_unscaled}"
        );
        // At visual_time = 3.5s, soflan_dt = -0.5s (past judge line) -> DCM must NOT scale.
        let pg_after = compiled.progress(note.time, 0, 1.0, 3.5, 1.0);
        let pg_after_unscaled = note.time - 3.5;
        assert!(
            (pg_after - pg_after_unscaled).abs() < 1e-6,
            "expected no DCM past judge line: got {pg_after}, base {pg_after_unscaled}"
        );
    }
}
