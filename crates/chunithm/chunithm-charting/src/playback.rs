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

pub use segment_split::{SplitSegment, split_path_segment_at_judge};

use crate::combo::Rules;
use crate::model::{
    Chart, DEFAULT_AIR_LONG_HEIGHT, DEFAULT_BPM, Difficulty, Direction, Events, ExAttribute, FIELD_LANES, LongAttribute, Note, NoteKind,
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
/// Interval `ProgJudge` starts from before halving it, in `.c2s` ticks: one bar.
const PROGRESS_JUDGE_LONGEST_STEP: i32 = 384_i32;
/// Tempos below this are raised to it, so `ProgJudge` can double them.
const MINIMUM_BPM: f64 = 1e-6;
/// The `ProgJudge` interval is halved while the doubled tempo is below `PROGJUDGE_BPM` times this.
const PROGRESS_JUDGE_THRESHOLD_SCALE: f64 = 4.0;
/// Model ticks (1920 a bar) in one `.c2s` tick (384 a bar).
const MODEL_TICKS_PER_C2S_TICK: i32 = 5;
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

/// Axis orientation for AIR-CRUSH (`ALD`) trace ribbons (`chusanApp.exe:0x01c75f60`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AirCrushAxis {
    /// Horizontal `±X` ribbon (`DEF`, `0x00c41a5c`).
    #[default]
    Default,
    /// Vertical `±Y` ribbon (`AxisY`, `0x00c41b85`).
    AxisY,
    /// Depth-aligned `±Z` ribbon with `3.0x` half-width (`AxisZ`, `0x00c41ae6`).
    AxisZ,
    /// Thin camera-facing trace ribbon (`Trace`, `0x00c41629`, `hw = 0.5` cabinet units).
    Trace,
}

/// What an AIR note sits on, which decides the movement it asks for (`0xc559e0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirSeat {
    /// A TAP, an EXTAP, or nothing.
    Tap,
    /// The end of a HOLD or SLIDE.
    Long,
    Flick,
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

/// Sub-type of a judged point inside a long note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LongTickKind {
    /// Internal sustain tick (`c0` on HOLD/SLIDE/AIR-HOLD/AIR-SLIDE).
    SustainTick,
    /// SLIDE visible relay (`jn`).
    SlideRelay,
    /// HOLD or SLIDE end (`Un` / `Jn`).
    GroundTail,
    /// AIR-HOLD or AIR-SLIDE intermediate action (`Wn`, `e0`).
    AirAction,
    /// AIR-HOLD or AIR-SLIDE final end action (`Vn`, `i0`) — triggers radial `fxAirActionEnd`.
    AirActionEnd,
    /// AIR-CRUSH interval hit (`l0`).
    AirCrushTick,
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
        let mut sorted_note_speeds: Vec<(Tick, usize, f64)> = chart
            .events
            .note_speeds
            .iter()
            .enumerate()
            // `chusanApp.exe:0x012336c0` passes over a `DCM` entry whose speed is `0`, so such an
            // entry leaves the note speed as it was instead of pinning notes to the judgment line.
            .filter(|(_, s)| s.speed != 0.0)
            .map(|(i, s)| (s.tick, i, s.speed))
            .collect();
        sorted_note_speeds.sort_by_key(|&(t, i, _)| (t, i));
        let note_speed_at = |_timeline: i32, tick: Tick| -> f64 {
            let index = sorted_note_speeds.partition_point(|&(t, _, _)| t <= tick);
            if index == 0 { 1.0 } else { sorted_note_speeds[index - 1].2 }
        };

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
            default_timeline,
        }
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
    /// or `Og` (for past notes `note_time < visual_time`), matching `game_pretty.js` lines 8623–8627, 9453, 9465.
    #[inline]
    #[must_use]
    pub fn progress(&self, note_time: f64, timeline: i32, note_speed: f64, visual_time: f64, high_speed_division: f64) -> f64 {
        if note_time >= visual_time {
            if self.tracks.is_empty() {
                ((note_time - visual_time) * note_speed) / high_speed_division
            } else {
                let t_note = self.integrated_time(note_time, timeline);
                let t_now = self.integrated_time(visual_time, timeline);
                ((t_note - t_now) * note_speed) / high_speed_division
            }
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

    /// Progress of a measure bar line on the chart's default timeline (`game_pretty.js` line 9451).
    #[must_use]
    pub fn bar_progress(&self, bar_time: f64, visual_time: f64, high_speed_division: f64) -> f64 {
        let t_bar = self.integrated_time(bar_time, self.default_timeline);
        let t_now = self.integrated_time(visual_time, self.default_timeline);
        (t_bar - t_now) / high_speed_division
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

/// Mirror helper (`ou = 16 - Le - ou`, `game_pretty.js` line 10906).
fn mirror_lane(lane: i32, width: i32, mirror: bool) -> i32 {
    if mirror { FIELD_LANES - width - lane } else { lane }
}

fn mirror_direction(direction: Direction, mirror: bool) -> Direction {
    if !mirror {
        return direction;
    }
    match direction {
        Direction::UpLeft => Direction::UpRight,
        Direction::UpRight => Direction::UpLeft,
        Direction::DownLeft => Direction::DownRight,
        Direction::DownRight => Direction::DownLeft,
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
        Direction::RotateLeft => Direction::RotateRight,
        Direction::RotateRight => Direction::RotateLeft,
        other => other,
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

/// Exact `chusanApp.exe:0x01234160` `ProgJudge` step in 384-tick resolution.
fn progress_judge_step_384(bpm: f64, progress_judge_bpm: f64) -> i32 {
    let mut s = PROGRESS_JUDGE_LONGEST_STEP;
    let mut b = bpm.max(MINIMUM_BPM);
    let threshold = progress_judge_bpm.max(MINIMUM_BPM) * PROGRESS_JUDGE_THRESHOLD_SCALE;
    while threshold > b && s > 1 {
        b += b;
        s >>= 1;
    }
    s.max(1)
}

/// Combo tick interval in model (1920/bar) ticks.
fn combo_step_ticks(bpm: f64, progress_judge_bpm: f64, rules: Rules) -> i32 {
    if matches!(rules, Rules::Legacy) {
        return LEGACY_COMBO_STEP_TICKS;
    }
    progress_judge_step_384(bpm, progress_judge_bpm) * MODEL_TICKS_PER_C2S_TICK
}

/// Exact `chusanApp.exe:0x0122d6cd..0x0122d79e` `PROGJUDGE_AER` cutoff margin in 1920-tick units.
fn aer_margin_ticks(bpm: f64, progress_judge_bpm: f64, progress_judge_aer: f64) -> i32 {
    let step_384 = progress_judge_step_384(bpm, progress_judge_bpm);
    (f64::from(step_384) * progress_judge_aer).floor() as i32 * MODEL_TICKS_PER_C2S_TICK
}

#[expect(clippy::too_many_arguments, reason = "recursive chart note compiler")]
#[expect(clippy::too_many_lines, reason = "handles all 11 UMIGURI note kinds in one pass")]
fn compile_note_tree<F: Fn(i32, Tick) -> f64>(
    chart: &Chart,
    note: &Note,
    parent_kind: Option<NoteKind>,
    mirror: bool,
    rules: Rules,
    note_speed_at: &F,
    next_id: &mut usize,
    out: &mut Vec<CompiledNote>,
) {
    let time = chart.events.seconds_at(note.tick);
    let lane = mirror_lane(note.x, note.width, mirror);
    let width = note.width.clamp(1, FIELD_LANES);
    let speed = note_speed_at(note.timeline, note.tick);

    match note.kind {
        NoteKind::Click | NoteKind::Reserved12 | NoteKind::Reserved13 => {}
        NoteKind::Tap => {
            let id = *next_id;
            *next_id += 1;
            out.push(CompiledNote {
                id,
                kind: PlayNoteKind::Tap,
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
                compile_note_tree(chart, child, Some(NoteKind::Tap), mirror, rules, note_speed_at, next_id, out);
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
                compile_note_tree(chart, child, Some(NoteKind::ExTap), mirror, rules, note_speed_at, next_id, out);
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
                compile_note_tree(chart, child, Some(NoteKind::Flick), mirror, rules, note_speed_at, next_id, out);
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
                compile_note_tree(chart, child, Some(NoteKind::Damage), mirror, rules, note_speed_at, next_id, out);
            }
        }
        NoteKind::Air => {
            let down = matches!(note.direction, Direction::Down | Direction::DownLeft | Direction::DownRight);
            let inverted = note.ex_attribute == ExAttribute::Invert;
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
                        Some(NoteKind::Hold | NoteKind::Slide) => AirSeat::Long,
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
                compile_note_tree(chart, child, Some(NoteKind::Air), mirror, rules, note_speed_at, next_id, out);
            }
        }
        NoteKind::Hold | NoteKind::Slide => {
            if note.long_attribute != LongAttribute::Begin {
                return;
            }
            let is_slide = note.kind == NoteKind::Slide;
            let ex_head = note.ex_attribute == ExAttribute::ExJudge;
            let no_line = is_slide && note.variation == crate::model::CRUSH_COLOUR_NONE;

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

            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            let end_has_air_child = path.last().is_some_and(|p| p.has_air_child);
            let progress_judge_bpm = chart.metadata.progress_judge_bpm;
            let progress_judge_aer = chart.metadata.progress_judge_aer;

            // Exact `chusanApp.exe:0x0122b8c3` / `0x0122c303` (`ProgJudge`) tick generation:
            // - Segment 0 starts at `start + step(bpm_at(start))`.
            // - On a `Step` relay (`SLD`/`SXD`), emit `SlideRelay` and reset `cur = seg_start + step(...)`.
            // - On a `Control`/`CurveControl` vertex (`SLC`/`SXC`), keep `cur` running without resetting.
            // - Final node emits `GroundTail`.
            // - If an Air is attached to the end (`0x0122d572..0x0122d7b7`), drop all ticks in
            //   `TUTORIAL` mode or any tick with `tick + floor(step_384 * aer) * 5 >= end_tick`.
            let mut raw_ticks: Vec<(i32, LongTick)> = Vec::new();
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attribute != LongAttribute::CurveControl).collect();
            if anchors.len() >= 2 {
                let mut current_tick = anchors[0].tick.0 + combo_step_ticks(bpm_at(&chart.events, anchors[0].tick), progress_judge_bpm, rules);
                for segment_index in 0..anchors.len() - 1 {
                    let segment_start = anchors[segment_index];
                    let segment_end = anchors[segment_index + 1];
                    if segment_index > 0 && segment_start.long_attribute == LongAttribute::Step {
                        let r_time = chart.events.seconds_at(segment_start.tick);
                        raw_ticks.push((
                            segment_start.tick.0,
                            LongTick {
                                time: r_time,
                                lane: f64::from(mirror_lane(segment_start.x, segment_start.width, mirror)),
                                width: f64::from(segment_start.width.clamp(1, FIELD_LANES)),
                                height: 0,
                                timeline: segment_start.timeline,
                                note_speed: note_speed_at(segment_start.timeline, segment_start.tick),
                                kind: LongTickKind::SlideRelay,
                            },
                        ));
                        current_tick = segment_start.tick.0 + combo_step_ticks(bpm_at(&chart.events, segment_start.tick), progress_judge_bpm, rules);
                    }
                    while current_tick < segment_end.tick.0 {
                        let tutorial_stopped =
                            chart.metadata.tutorial && is_strictly_stopped_for_tutorial(&chart.events, note.timeline, current_tick);
                        if !tutorial_stopped {
                            let t_seconds = chart.events.seconds_at(Tick(current_tick));
                            if let Some((sl, sw, _)) = CompiledChart::sample_long_at(&path, t_seconds) {
                                raw_ticks.push((
                                    current_tick,
                                    LongTick {
                                        time: t_seconds,
                                        lane: sl,
                                        width: sw,
                                        height: 0,
                                        timeline: note.timeline,
                                        note_speed: note_speed_at(note.timeline, Tick(current_tick)),
                                        kind: LongTickKind::SustainTick,
                                    },
                                ));
                            }
                        }
                        let step = combo_step_ticks(bpm_at(&chart.events, Tick(current_tick)), progress_judge_bpm, rules);
                        current_tick += step;
                    }
                }
                if let Some(end_node) = anchors.last() {
                    raw_ticks.push((
                        end_node.tick.0,
                        LongTick {
                            time: chart.events.seconds_at(end_node.tick),
                            lane: f64::from(mirror_lane(end_node.x, end_node.width, mirror)),
                            width: f64::from(end_node.width.clamp(1, FIELD_LANES)),
                            height: 0,
                            timeline: end_node.timeline,
                            note_speed: note_speed_at(end_node.timeline, end_node.tick),
                            kind: LongTickKind::GroundTail,
                        },
                    ));
                }
            }
            let mut step_times: Vec<f64> = raw_ticks
                .iter()
                .filter(|(_, long_tick)| matches!(long_tick.kind, LongTickKind::SlideRelay | LongTickKind::GroundTail))
                .map(|(_, long_tick)| long_tick.time)
                .collect();
            step_times.sort_by(f64::total_cmp);
            let mut uncounted_ticks = Vec::new();
            if end_has_air_child {
                raw_ticks.retain(|&(tick, ref long_tick)| {
                    let counted = !chart.metadata.tutorial
                        && (progress_judge_aer < 0.0
                            || tick + aer_margin_ticks(bpm_at(&chart.events, Tick(tick)), progress_judge_bpm, progress_judge_aer) < end_tick);
                    if !counted {
                        uncounted_ticks.push(long_tick.time);
                    }
                    counted
                });
                uncounted_ticks.sort_by(f64::total_cmp);
            }
            let mut ticks: Vec<LongTick> = raw_ticks.into_iter().map(|(_, long_tick)| long_tick).collect();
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
                ex_direction: if ex_head { mirror_direction(note.direction, mirror) } else { Direction::Up },
                no_line,
                path,
                ticks,
                step_times,
                uncounted_ticks,
                end_time,
            });

            // Compile attached AIR/etc. notes on the head or end of the hold/slide.
            for child in attached {
                compile_note_tree(chart, child, Some(note.kind), mirror, rules, note_speed_at, next_id, out);
            }
            for node_child in &chain[1..] {
                for sub in &node_child.children {
                    compile_note_tree(chart, sub, Some(note.kind), mirror, rules, note_speed_at, next_id, out);
                }
            }
        }
        NoteKind::AirHold | NoteKind::AirSlide => {
            if note.long_attribute != LongAttribute::Begin {
                return;
            }
            let inverted = note.ex_attribute == ExAttribute::Invert;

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

            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            let end_no_action = path.last().is_some_and(|p| p.hidden_tail);
            let progress_judge_bpm = chart.metadata.progress_judge_bpm;
            let progress_judge_aer = chart.metadata.progress_judge_aer;

            // Exact `chusanApp.exe:0x0122c9f1` / `0x0122d065` (`ProgJudge`) for AirHold/AirSlide:
            // - Segment 0 starts with `skip_first = true`, `cur = seg0_start + step(bpm_at(seg0_start))`.
            // - On a `Step` action node (`AHD`/`ASD`), emit `AirAction`, reset `cur = segment_start + step(...)`,
            //   and reset `skip_first = true`.
            // - On a `Control`/`CurveControl` node (`AHX`/`ASC`/`ASX`), keep `cur` and `skip_first` running.
            // - Tutorial charts drop sustain ticks where scroll speed is `0.0` (`0x012354b0`).
            // - Final `End` emits `AirActionEnd`; `EndNoAction` omits it and applies `PROGJUDGE_AER` cutoff.
            let mut raw_ticks: Vec<(i32, LongTick)> = Vec::new();
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attribute != LongAttribute::CurveControl).collect();
            if anchors.len() >= 2 {
                let mut current_tick = anchors[0].tick.0 + combo_step_ticks(bpm_at(&chart.events, anchors[0].tick), progress_judge_bpm, rules);
                let mut skip_first = true;
                for segment_index in 0..anchors.len() - 1 {
                    let segment_start = anchors[segment_index];
                    let segment_end = anchors[segment_index + 1];
                    if segment_index > 0 && segment_start.long_attribute == LongAttribute::Step {
                        let a_time = chart.events.seconds_at(segment_start.tick);
                        raw_ticks.push((
                            segment_start.tick.0,
                            LongTick {
                                time: a_time,
                                lane: f64::from(mirror_lane(segment_start.x, segment_start.width, mirror)),
                                width: f64::from(segment_start.width.clamp(1, FIELD_LANES)),
                                height: default_air_long_height(segment_start.height),
                                timeline: segment_start.timeline,
                                note_speed: note_speed_at(segment_start.timeline, segment_start.tick),
                                kind: LongTickKind::AirAction,
                            },
                        ));
                        current_tick = segment_start.tick.0 + combo_step_ticks(bpm_at(&chart.events, segment_start.tick), progress_judge_bpm, rules);
                        skip_first = true;
                    }
                    while current_tick < segment_end.tick.0 {
                        if !skip_first {
                            let tutorial_stopped = chart.metadata.tutorial
                                && is_strictly_stopped_for_tutorial(&chart.events, note.timeline, current_tick);
                            if !tutorial_stopped {
                                let t_seconds = chart.events.seconds_at(Tick(current_tick));
                                if let Some((sl, sw, sh)) = CompiledChart::sample_long_at(&path, t_seconds) {
                                    raw_ticks.push((
                                        current_tick,
                                        LongTick {
                                            time: t_seconds,
                                            lane: sl,
                                            width: sw,
                                            height: sh.round() as i32,
                                            timeline: note.timeline,
                                            note_speed: note_speed_at(note.timeline, Tick(current_tick)),
                                            kind: LongTickKind::SustainTick,
                                        },
                                    ));
                                }
                            }
                        }
                        skip_first = false;
                        let step = combo_step_ticks(bpm_at(&chart.events, Tick(current_tick)), progress_judge_bpm, rules);
                        current_tick += step;
                    }
                }
                if let Some(end_node) = anchors.last()
                    && end_node.long_attribute == LongAttribute::End
                {
                    raw_ticks.push((
                        end_node.tick.0,
                        LongTick {
                            time: chart.events.seconds_at(end_node.tick),
                            lane: f64::from(mirror_lane(end_node.x, end_node.width, mirror)),
                            width: f64::from(end_node.width.clamp(1, FIELD_LANES)),
                            height: default_air_long_height(end_node.height),
                            timeline: end_node.timeline,
                            note_speed: note_speed_at(end_node.timeline, end_node.tick),
                            kind: LongTickKind::AirActionEnd,
                        },
                    ));
                }
            }
            if end_no_action && progress_judge_aer >= 0.0 {
                // Matches `chusanApp.exe:0x0122d01c` / `0x0122d813`: `PROGJUDGE_AER` cutoff only
                // removes `SustainTick`s before the `AHX`/`ASC`/`ASX` tail, never `AirAction`s.
                raw_ticks.retain(|&(tick, ref long_tick)| {
                    long_tick.kind != LongTickKind::SustainTick || {
                        let margin = aer_margin_ticks(bpm_at(&chart.events, Tick(tick)), progress_judge_bpm, progress_judge_aer);
                        tick + margin < end_tick
                    }
                });
            }
            let mut ticks: Vec<LongTick> = raw_ticks.into_iter().map(|(_, long_tick)| long_tick).collect();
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

/// Maps unset (`0`) AIR-HOLD / AIR-SLIDE heights to Margrete's standard `80` (`G0 = 8` -> `y = 233`).
#[inline]
const fn default_air_long_height(h: i32) -> i32 {
    if h == 0 { DEFAULT_AIR_LONG_HEIGHT } else { h }
}

/// Evaluates a 1D Bezier curve of arbitrary degree via De Casteljau's algorithm.
fn evaluate_bezier_1d(points: &[f64], t: f64) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    if points.len() == 1 {
        return points[0];
    }
    let mut work = points.to_vec();
    let mut n = work.len();
    while n > 1 {
        for i in 0..n - 1 {
            work[i] += (work[i + 1] - work[i]) * t;
        }
        n -= 1;
    }
    work[0]
}

/// Evaluates a 2D Bezier curve `(x, t_norm)` of arbitrary degree via De Casteljau's algorithm.
fn evaluate_bezier_2d(points: &[[f64; 2]], t: f64) -> [f64; 2] {
    if points.is_empty() {
        return [0.0, 0.0];
    }
    if points.len() == 1 {
        return points[0];
    }
    let mut work = points.to_vec();
    let mut n = work.len();
    while n > 1 {
        for i in 0..n - 1 {
            work[i][0] += (work[i + 1][0] - work[i][0]) * t;
            work[i][1] += (work[i + 1][1] - work[i][1]) * t;
        }
        n -= 1;
    }
    work[0]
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
            chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(tick), speed });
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
}
