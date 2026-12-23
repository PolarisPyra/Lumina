//! Compiles a `margrete_model::Chart` into UMIGURI's playable note structures,
//! timelines (`TIL`), note speed mods (`SPDMOD`), measure lines, and judged combo ticks.

use margrete_edit::combo::Rules;
use margrete_model::{
    Chart, DEFAULT_BPM, Difficulty, Direction, Events, ExAttr, FIELD_LANES, LongAttr, Note, NoteKind, Tick,
};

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
        for (sec, speed) in changes {
            let (prev_t, prev_int, prev_spd) = segments[segments.len() - 1];
            let next_int = prev_int + (sec - prev_t) * prev_spd;
            if (sec - prev_t).abs() < 1e-9 {
                segments.last_mut().expect("non-empty").2 = speed;
            } else {
                segments.push((sec, next_int, speed));
            }
        }
        Self { timeline, segments }
    }

    /// Evaluates the piecewise-linear integrated timeline at `time`.
    fn eval(&self, time: f64) -> f64 {
        let idx = self.segments.partition_point(|seg| seg.0 <= time).saturating_sub(1);
        let (seg_start, seg_int, speed) = self.segments[idx];
        seg_int + (time - seg_start) * speed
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
        dir: Direction,
        inverted: bool,
        on_flick: bool,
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
    pub ex_dir: Direction,
    /// `true` for SLIDE chains tagged `NCL` (no center guide line, `chusanApp.exe:0x01236ac9`).
    pub no_line: bool,
    /// Visual + interpolation path for long notes (`HOLD`, `SLIDE`, `AIR-HOLD`, `AIR-SLIDE`, `AIR-CRUSH`).
    pub path: Vec<PathNode>,
    /// Judged ticks/relays/tails/actions belonging to this long note (sorted by `time`).
    pub ticks: Vec<LongTick>,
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
    pub has_scroll_mods: bool,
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
        let easy_tap = matches!(chart.meta.difficulty, Difficulty::Basic | Difficulty::Advanced);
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
            let idx = sorted_note_speeds.partition_point(|&(t, _, _)| t <= tick);
            if idx == 0 { 1.0 } else { sorted_note_speeds[idx - 1].2 }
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
        for (idx, n) in notes.iter_mut().enumerate() {
            n.id = idx;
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
        let end_time = last_note_end_time + 2.0;

        // Generate measure bar lines across the chart.
        // For CHUNITHM `.c2s` charts, follow `chusanApp.exe:0x0122992c` directly so `MET ... 0`
        // barline suppression and arbitrary fixed-grid MET resets match 1:1.
        let bar_lines = if chart.events.c2s_met_events.is_empty() {
            let last_bar = chart.events.bar_at(Tick(max_tick)) + 4;
            let mut lines = Vec::with_capacity(usize::try_from(last_bar.max(0)).unwrap_or(0) + 1);
            for bar in 0..=last_bar.max(16) {
                let tick = chart.events.bar_tick(bar).0;
                lines.push(BarLine { tick, time: chart.events.seconds_at(Tick(tick)) });
            }
            lines
        } else {
            let end_tick_for_bars = chart.events.tick_at_seconds(end_time).0.max(max_tick) + 1920 * 4;
            let mut lines = Vec::new();
            let mets = &chart.events.c2s_met_events;
            for (idx, &(met_tick, num, den)) in mets.iter().enumerate() {
                let start_t = met_tick.0.max(0);
                let limit_t = mets.get(idx + 1).map_or(end_tick_for_bars, |&(next_t, _, _)| next_t.0);
                lines.push(BarLine { tick: start_t, time: chart.events.seconds_at(Tick(start_t)) });
                if num > 0 && den > 0 {
                    let step = ((i64::from(1920) * i64::from(num)) / i64::from(den)).max(1) as i32;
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
        if let Some(clk_def) = chart.events.c2s_clk_def_ticks
            && clk_def > 0
        {
            const EPS_TICKS: i32 = 10; // 2 / 384 of a 1920-tick bar (`chusanApp.exe:0x0122a744`)
            let mets = &chart.events.c2s_met_events;
            if mets.is_empty() {
                let mut t = 0_i32;
                while t + EPS_TICKS < clk_def {
                    metronome_ticks.push(t);
                    t = t.saturating_add(480);
                }
            } else {
                for (idx, &(met_tick, num, den)) in mets.iter().enumerate() {
                    let start_t = met_tick.0.max(0);
                    if start_t + EPS_TICKS >= clk_def {
                        break;
                    }
                    let next_met = mets.get(idx + 1).map_or(clk_def, |&(nt, _, _)| nt.0);
                    let limit_t = next_met.min(clk_def);
                    if num > 0 && den > 0 {
                        let beat_step = (1920 / den).max(1);
                        let mut t = start_t;
                        while t + EPS_TICKS < limit_t {
                            metronome_ticks.push(t);
                            t = t.saturating_add(beat_step);
                        }
                    }
                }
            }
        }
        for &clk in &chart.events.c2s_clk_ticks {
            metronome_ticks.push(clk.0.max(0));
        }
        metronome_ticks.sort_unstable();
        metronome_ticks.dedup();
        let metronome_times: Vec<f64> = metronome_ticks
            .into_iter()
            .map(|t| chart.events.seconds_at(Tick(t)))
            .collect();

        let has_scroll_mods = !chart.events.scroll_speeds.is_empty() || !chart.events.note_speeds.is_empty();
        let default_timeline = chart.meta.main_timeline;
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
            has_scroll_mods,
            has_damage,
            has_air_crush,
            has_air_down,
            has_inverted_air,
            tracks,
            default_timeline,
        }
    }

    /// Returns the minimal contiguous index range `lo..hi` containing every note with
    /// `note.end_time >= min_end_time` and `note.time <= max_start_time` in `O(log N)`.
    #[inline]
    #[must_use]
    pub fn active_note_range(&self, min_end_time: f64, max_start_time: f64) -> std::ops::Range<usize> {
        let lo = self.prefix_max_end_time.partition_point(|&m| m < min_end_time);
        let hi = self.notes.partition_point(|n| n.time <= max_start_time);
        lo..hi.max(lo)
    }

    /// Evaluates the integrated scroll-speed timeline at `time` on `timeline`.
    #[inline]
    #[must_use]
    pub fn integrated_time(&self, time: f64, timeline: i32) -> f64 {
        if self.tracks.is_empty() {
            return time;
        }
        if let Some(track) = self.tracks.iter().find(|t| t.timeline == timeline) {
            track.eval(time)
        } else {
            time
        }
    }

    /// Computes normalized scroll progress `Pg` (for future notes `note_time >= visual_time`)
    /// or `Og` (for past notes `note_time < visual_time`), matching `game_pretty.js` lines 8623–8627, 9453, 9465.
    #[inline]
    #[must_use]
    pub fn progress(&self, note_time: f64, timeline: i32, note_speed: f64, visual_time: f64, hi_speed_div: f64) -> f64 {
        if note_time >= visual_time {
            if self.tracks.is_empty() {
                ((note_time - visual_time) * note_speed) / hi_speed_div
            } else {
                let t_note = self.integrated_time(note_time, timeline);
                let t_now = self.integrated_time(visual_time, timeline);
                ((t_note - t_now) * note_speed) / hi_speed_div
            }
        } else {
            (note_time - visual_time) / hi_speed_div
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
        hi_speed_div: f64,
    ) -> f64 {
        self.progress(note_time, timeline, note_speed, visual_time, hi_speed_div)
    }

    /// Convenience wrapper for `progress(..., note_speed = 1.0)`.
    #[must_use]
    pub fn scroll_progress(&self, timeline: i32, visual_time: f64, note_time: f64, hi_speed_div: f64) -> f64 {
        self.progress(note_time, timeline, 1.0, visual_time, hi_speed_div)
    }

    /// Progress of a measure bar line on the chart's default timeline (`game_pretty.js` line 9451).
    #[must_use]
    pub fn bar_progress(&self, bar_time: f64, visual_time: f64, hi_speed_div: f64) -> f64 {
        let t_bar = self.integrated_time(bar_time, self.default_timeline);
        let t_now = self.integrated_time(visual_time, self.default_timeline);
        (t_bar - t_now) / hi_speed_div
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
        let idx = path.partition_point(|p| p.time <= time).saturating_sub(1);
        let a = path[idx];
        let b = path[idx + 1];
        let dt = (b.time - a.time).max(1e-9);
        let t = ((time - a.time) / dt).clamp(0.0, 1.0);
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

fn mirror_direction(dir: Direction, mirror: bool) -> Direction {
    if !mirror {
        return dir;
    }
    match dir {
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
    let idx = events.bpm_changes.partition_point(|b| b.tick <= tick);
    if idx == 0 { DEFAULT_BPM } else { events.bpm_changes[idx - 1].bpm }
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
fn progjudge_step_384(bpm: f64, progjudge_bpm: f64) -> i32 {
    let mut s = 384_i32;
    let mut b = bpm.max(1e-6);
    let thresh = progjudge_bpm.max(1e-6) * 4.0;
    while thresh > b && s > 1 {
        b += b;
        s >>= 1;
    }
    s.max(1)
}

/// Combo tick interval in model (1920/bar) ticks.
fn combo_step_ticks(bpm: f64, progjudge_bpm: f64, rules: Rules) -> i32 {
    if matches!(rules, Rules::Legacy) {
        return 480;
    }
    progjudge_step_384(bpm, progjudge_bpm) * 5
}

/// Exact `chusanApp.exe:0x0122d6cd..0x0122d79e` `PROGJUDGE_AER` cutoff margin in 1920-tick units.
fn aer_margin_ticks(bpm: f64, progjudge_bpm: f64, progjudge_aer: f64) -> i32 {
    let step_384 = progjudge_step_384(bpm, progjudge_bpm);
    (f64::from(step_384) * progjudge_aer).floor() as i32 * 5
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
    let spd = note_speed_at(note.timeline, note.tick);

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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Damage), mirror, rules, note_speed_at, next_id, out);
            }
        }
        NoteKind::Air => {
            let down = matches!(note.direction, Direction::Down | Direction::DownLeft | Direction::DownRight);
            let inverted = note.ex_attr == ExAttr::Invert;
            let dir = mirror_direction(note.direction, mirror);
            let air_long_child = note
                .children
                .iter()
                .find(|c| matches!(c.kind, NoteKind::AirHold | NoteKind::AirSlide) && c.long_attr == LongAttr::Begin);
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
                    dir,
                    inverted,
                    on_flick: parent_kind == Some(NoteKind::Flick),
                    chains_air_long,
                },
                tick: note.tick.0,
                time,
                lane,
                width,
                height,
                timeline: note.timeline,
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path: Vec::new(),
                ticks: Vec::new(),
                end_time: time,
            });
            for child in &note.children {
                compile_note_tree(chart, child, Some(NoteKind::Air), mirror, rules, note_speed_at, next_id, out);
            }
        }
        NoteKind::Hold | NoteKind::Slide => {
            if note.long_attr != LongAttr::Begin {
                return;
            }
            let is_slide = note.kind == NoteKind::Slide;
            let ex_head = note.ex_attr == ExAttr::ExJudge;
            let no_line = is_slide && note.variation == margrete_model::CRUSH_COLOUR_NONE;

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
            let mut idx = 0usize;
            while idx < chain.len() {
                let n = chain[idx];
                if n.long_attr == LongAttr::CurveControl {
                    idx += 1;
                    continue;
                }
                let n_lane = f64::from(mirror_lane(n.x, n.width, mirror));
                let n_width = f64::from(n.width.clamp(1, FIELD_LANES));
                let n_time = chart.events.seconds_at(n.tick);
                let is_end = n.long_attr == LongAttr::End;
                let is_relay = matches!(n.long_attr, LongAttr::Step | LongAttr::End);
                let has_air_child = is_end && n.children.iter().any(|c| c.kind == NoteKind::Air);
                let pt = PathNode {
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
                path.push(pt);
                if idx > 0 && is_relay {
                    relay_nodes.push(pt);
                }

                // If followed by one or more CurveControl nodes, evaluate UMIGURI's 2D (left, t) & (right, t) Bezier.
                if is_slide && idx + 1 < chain.len() && chain[idx + 1].long_attr == LongAttr::CurveControl {
                    let mut next_idx = idx + 1;
                    while next_idx < chain.len() && chain[next_idx].long_attr == LongAttr::CurveControl {
                        next_idx += 1;
                    }
                    if let Some(next_anchor) = chain.get(next_idx) {
                        let end_lane = f64::from(mirror_lane(next_anchor.x, next_anchor.width, mirror));
                        let end_width = f64::from(next_anchor.width.clamp(1, FIELD_LANES));
                        let span = (next_anchor.tick.0 - n.tick.0).max(1);
                        let mut left_pts = Vec::with_capacity(next_idx - idx + 1);
                        let mut right_pts = Vec::with_capacity(next_idx - idx + 1);
                        left_pts.push([n_lane, 0.0]);
                        right_pts.push([n_lane + n_width, 0.0]);
                        for ctrl in &chain[idx + 1..next_idx] {
                            let o = (f64::from(ctrl.tick.0 - n.tick.0) / f64::from(span)).clamp(0.0, 1.0);
                            let c_lane = f64::from(mirror_lane(ctrl.x, ctrl.width, mirror));
                            let c_width = f64::from(ctrl.width.clamp(1, FIELD_LANES));
                            let center = c_lane + c_width * 0.5;
                            let half = f64::midpoint(n_width, (end_width - n_width) * o);
                            left_pts.push([center - half, o]);
                            right_pts.push([center + half, o]);
                        }
                        left_pts.push([end_lane, 1.0]);
                        right_pts.push([end_lane + end_width, 1.0]);
                        let steps = (span / 30).max(2);
                        let clamp_field = !chart.meta.extended_field;
                        for s in 1..steps {
                            let t = f64::from(s) / f64::from(steps);
                            let l = eval_bezier_2d(&left_pts, t);
                            let r = eval_bezier_2d(&right_pts, t);
                            let tick = n.tick.0 + ((f64::from(span) * l[1]).round() as i32);
                            let (i_lane, i_width) = if clamp_field {
                                let max_lane = f64::from(FIELD_LANES);
                                let left = l[0].clamp(0.0, max_lane - 0.25);
                                let right = r[0].clamp(left + 0.25, max_lane);
                                (left, right - left)
                            } else {
                                (l[0], (r[0] - l[0]).max(0.25))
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
                idx += 1;
            }

            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            let end_has_air_child = path.last().is_some_and(|p| p.has_air_child);
            let pj_bpm = chart.meta.progjudge_bpm;
            let pj_aer = chart.meta.progjudge_aer;

            // Exact `chusanApp.exe:0x0122b8c3` / `0x0122c303` (`ProgJudge`) tick generation:
            // - Segment 0 starts at `start + step(bpm_at(start))`.
            // - On a `Step` relay (`SLD`/`SXD`), emit `SlideRelay` and reset `cur = seg_start + step(...)`.
            // - On a `Control`/`CurveControl` vertex (`SLC`/`SXC`), keep `cur` running without resetting.
            // - Final node emits `GroundTail`.
            // - If an Air is attached to the end (`0x0122d572..0x0122d7b7`), drop all ticks in
            //   `TUTORIAL` mode or any tick with `tick + floor(step_384 * aer) * 5 >= end_tick`.
            let mut raw_ticks: Vec<(i32, LongTick)> = Vec::new();
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attr != LongAttr::CurveControl).collect();
            if anchors.len() >= 2 {
                let mut cur_tick = anchors[0].tick.0 + combo_step_ticks(bpm_at(&chart.events, anchors[0].tick), pj_bpm, rules);
                for seg_idx in 0..anchors.len() - 1 {
                    let seg_start = anchors[seg_idx];
                    let seg_end = anchors[seg_idx + 1];
                    if seg_idx > 0 && seg_start.long_attr == LongAttr::Step {
                        let r_time = chart.events.seconds_at(seg_start.tick);
                        raw_ticks.push((
                            seg_start.tick.0,
                            LongTick {
                                time: r_time,
                                lane: f64::from(mirror_lane(seg_start.x, seg_start.width, mirror)),
                                width: f64::from(seg_start.width.clamp(1, FIELD_LANES)),
                                height: 0,
                                timeline: seg_start.timeline,
                                note_speed: note_speed_at(seg_start.timeline, seg_start.tick),
                                kind: LongTickKind::SlideRelay,
                            },
                        ));
                        cur_tick = seg_start.tick.0 + combo_step_ticks(bpm_at(&chart.events, seg_start.tick), pj_bpm, rules);
                    }
                    while cur_tick < seg_end.tick.0 {
                        let tutorial_stopped =
                            chart.meta.tutorial && is_strictly_stopped_for_tutorial(&chart.events, note.timeline, cur_tick);
                        if !tutorial_stopped {
                            let t_sec = chart.events.seconds_at(Tick(cur_tick));
                            if let Some((sl, sw, _)) = CompiledChart::sample_long_at(&path, t_sec) {
                                raw_ticks.push((
                                    cur_tick,
                                    LongTick {
                                        time: t_sec,
                                        lane: sl,
                                        width: sw,
                                        height: 0,
                                        timeline: note.timeline,
                                        note_speed: note_speed_at(note.timeline, Tick(cur_tick)),
                                        kind: LongTickKind::SustainTick,
                                    },
                                ));
                            }
                        }
                        let step = combo_step_ticks(bpm_at(&chart.events, Tick(cur_tick)), pj_bpm, rules);
                        cur_tick += step;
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
            if end_has_air_child {
                if chart.meta.tutorial {
                    raw_ticks.clear();
                } else if pj_aer >= 0.0 {
                    raw_ticks.retain(|&(tk, _)| {
                        let margin = aer_margin_ticks(bpm_at(&chart.events, Tick(tk)), pj_bpm, pj_aer);
                        tk + margin < end_tick
                    });
                }
            }
            let mut ticks: Vec<LongTick> = raw_ticks.into_iter().map(|(_, lt)| lt).collect();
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
                note_speed: spd,
                ex_head,
                ex_dir: if ex_head { mirror_direction(note.direction, mirror) } else { Direction::Up },
                no_line,
                path,
                ticks,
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
            if note.long_attr != LongAttr::Begin {
                return;
            }
            let inverted = note.ex_attr == ExAttr::Invert;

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
                || chain.iter().any(|n| default_air_long_height(n.height) != 80 || n.x != note.x || n.width != note.width);
            let mut idx = 0usize;
            while idx < chain.len() {
                let n = chain[idx];
                if n.long_attr == LongAttr::CurveControl {
                    idx += 1;
                    continue;
                }
                let n_lane = f64::from(mirror_lane(n.x, n.width, mirror));
                let n_width = f64::from(n.width.clamp(1, FIELD_LANES));
                let n_height = default_air_long_height(n.height);
                let n_time = chart.events.seconds_at(n.tick);
                let is_end = n.long_attr == LongAttr::End;
                let is_action = idx > 0 && matches!(n.long_attr, LongAttr::Step | LongAttr::End);
                let pt = PathNode {
                    tick: n.tick.0,
                    time: n_time,
                    lane: n_lane,
                    width: n_width,
                    height: n_height,
                    timeline: n.timeline,
                    note_speed: note_speed_at(n.timeline, n.tick),
                    is_action_or_relay: is_action,
                    is_end,
                    hidden_tail: n.long_attr == LongAttr::EndNoAction,
                    has_air_child: false,
                };
                path.push(pt);
                if is_action {
                    action_nodes.push(pt);
                }

                // Sample curved AIR-SLIDE segments with UMIGURI's 2D (left, t) & (right, t) Bezier every 30 ticks.
                if is_air_slide && idx + 1 < chain.len() && chain[idx + 1].long_attr == LongAttr::CurveControl {
                    let mut next_idx = idx + 1;
                    while next_idx < chain.len() && chain[next_idx].long_attr == LongAttr::CurveControl {
                        next_idx += 1;
                    }
                    if let Some(next_anchor) = chain.get(next_idx) {
                        let end_lane = f64::from(mirror_lane(next_anchor.x, next_anchor.width, mirror));
                        let end_width = f64::from(next_anchor.width.clamp(1, FIELD_LANES));
                        let span = (next_anchor.tick.0 - n.tick.0).max(1);
                        let mut left_pts = Vec::with_capacity(next_idx - idx + 1);
                        let mut right_pts = Vec::with_capacity(next_idx - idx + 1);
                        let mut ctrl_heights = Vec::with_capacity(next_idx - idx + 1);
                        left_pts.push([n_lane, 0.0]);
                        right_pts.push([n_lane + n_width, 0.0]);
                        ctrl_heights.push(f64::from(n_height));
                        for ctrl in &chain[idx + 1..next_idx] {
                            let o = (f64::from(ctrl.tick.0 - n.tick.0) / f64::from(span)).clamp(0.0, 1.0);
                            let c_lane = f64::from(mirror_lane(ctrl.x, ctrl.width, mirror));
                            let c_width = f64::from(ctrl.width.clamp(1, FIELD_LANES));
                            let center = c_lane + c_width * 0.5;
                            let half = f64::midpoint(n_width, (end_width - n_width) * o);
                            left_pts.push([center - half, o]);
                            right_pts.push([center + half, o]);
                            ctrl_heights.push(f64::from(default_air_long_height(ctrl.height)));
                        }
                        left_pts.push([end_lane, 1.0]);
                        right_pts.push([end_lane + end_width, 1.0]);
                        ctrl_heights.push(f64::from(default_air_long_height(next_anchor.height)));
                        let steps = (span / 30).max(2);
                        let clamp_field = !chart.meta.extended_field;
                        for s in 1..steps {
                            let t = f64::from(s) / f64::from(steps);
                            let l = eval_bezier_2d(&left_pts, t);
                            let r = eval_bezier_2d(&right_pts, t);
                            let tick = n.tick.0 + ((f64::from(span) * l[1]).round() as i32);
                            let (i_lane, i_width) = if clamp_field {
                                let max_lane = f64::from(FIELD_LANES);
                                let left = l[0].clamp(0.0, max_lane - 0.25);
                                let right = r[0].clamp(left + 0.25, max_lane);
                                (left, right - left)
                            } else {
                                (l[0], (r[0] - l[0]).max(0.25))
                            };
                            let i_height = eval_bezier_1d(&ctrl_heights, t).round() as i32;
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
                idx += 1;
            }

            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            let end_no_action = path.last().is_some_and(|p| p.hidden_tail);
            let pj_bpm = chart.meta.progjudge_bpm;
            let pj_aer = chart.meta.progjudge_aer;

            // Exact `chusanApp.exe:0x0122c9f1` / `0x0122d065` (`ProgJudge`) for AirHold/AirSlide:
            // - Segment 0 starts with `skip_first = true`, `cur = seg0_start + step(bpm_at(seg0_start))`.
            // - On a `Step` action node (`AHD`/`ASD`), emit `AirAction`, reset `cur = seg_start + step(...)`,
            //   and reset `skip_first = true`.
            // - On a `Control`/`CurveControl` node (`AHX`/`ASC`/`ASX`), keep `cur` and `skip_first` running.
            // - Tutorial charts drop sustain ticks where scroll speed is `0.0` (`0x012354b0`).
            // - Final `End` emits `AirActionEnd`; `EndNoAction` omits it and applies `PROGJUDGE_AER` cutoff.
            let mut raw_ticks: Vec<(i32, LongTick)> = Vec::new();
            let anchors: Vec<&Note> = chain.iter().copied().filter(|n| n.long_attr != LongAttr::CurveControl).collect();
            if anchors.len() >= 2 {
                let mut cur_tick = anchors[0].tick.0 + combo_step_ticks(bpm_at(&chart.events, anchors[0].tick), pj_bpm, rules);
                let mut skip_first = true;
                for seg_idx in 0..anchors.len() - 1 {
                    let seg_start = anchors[seg_idx];
                    let seg_end = anchors[seg_idx + 1];
                    if seg_idx > 0 && seg_start.long_attr == LongAttr::Step {
                        let a_time = chart.events.seconds_at(seg_start.tick);
                        raw_ticks.push((
                            seg_start.tick.0,
                            LongTick {
                                time: a_time,
                                lane: f64::from(mirror_lane(seg_start.x, seg_start.width, mirror)),
                                width: f64::from(seg_start.width.clamp(1, FIELD_LANES)),
                                height: default_air_long_height(seg_start.height),
                                timeline: seg_start.timeline,
                                note_speed: note_speed_at(seg_start.timeline, seg_start.tick),
                                kind: LongTickKind::AirAction,
                            },
                        ));
                        cur_tick = seg_start.tick.0 + combo_step_ticks(bpm_at(&chart.events, seg_start.tick), pj_bpm, rules);
                        skip_first = true;
                    }
                    while cur_tick < seg_end.tick.0 {
                        if !skip_first {
                            let tutorial_stopped = chart.meta.tutorial
                                && is_strictly_stopped_for_tutorial(&chart.events, note.timeline, cur_tick);
                            if !tutorial_stopped {
                                let t_sec = chart.events.seconds_at(Tick(cur_tick));
                                if let Some((sl, sw, sh)) = CompiledChart::sample_long_at(&path, t_sec) {
                                    raw_ticks.push((
                                        cur_tick,
                                        LongTick {
                                            time: t_sec,
                                            lane: sl,
                                            width: sw,
                                            height: sh.round() as i32,
                                            timeline: note.timeline,
                                            note_speed: note_speed_at(note.timeline, Tick(cur_tick)),
                                            kind: LongTickKind::SustainTick,
                                        },
                                    ));
                                }
                            }
                        }
                        skip_first = false;
                        let step = combo_step_ticks(bpm_at(&chart.events, Tick(cur_tick)), pj_bpm, rules);
                        cur_tick += step;
                    }
                }
                if let Some(end_node) = anchors.last()
                    && end_node.long_attr == LongAttr::End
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
            if end_no_action && pj_aer >= 0.0 {
                // Matches `chusanApp.exe:0x0122d01c` / `0x0122d813`: `PROGJUDGE_AER` cutoff only
                // removes `SustainTick`s before the `AHX`/`ASC`/`ASX` tail, never `AirAction`s.
                raw_ticks.retain(|&(tk, ref lt)| {
                    lt.kind != LongTickKind::SustainTick || {
                        let margin = aer_margin_ticks(bpm_at(&chart.events, Tick(tk)), pj_bpm, pj_aer);
                        tk + margin < end_tick
                    }
                });
            }
            let mut ticks: Vec<LongTick> = raw_ticks.into_iter().map(|(_, lt)| lt).collect();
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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path,
                ticks,
                end_time,
            });
        }
        NoteKind::AirCrush => {
            if note.long_attr != LongAttr::Begin {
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
                if n.long_attr == LongAttr::CurveControl {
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
                    is_end: n.long_attr == LongAttr::End,
                    hidden_tail: false,
                    has_air_child: false,
                });
            }
            let end_tick = path.last().map_or(note.tick.0, |p| p.tick);
            let end_time = path.last().map_or(time, |p| p.time);
            // Color 35 (`CRUSH_COLOUR_NONE`) hides only the trace line (`k.hc`), not judged boxes.
            let head_judged = note.crush_interval > 0;

            let mut ticks = Vec::new();
            if head_judged && note.crush_interval > 0 && note.crush_interval != margrete_model::CRUSH_HEAD_ONLY {
                let mut cur_tick = note.tick.0.saturating_add(note.crush_interval);
                while cur_tick <= end_tick {
                    let t_sec = chart.events.seconds_at(Tick(cur_tick));
                    if let Some((sl, sw, sh)) = CompiledChart::sample_long_at(&path, t_sec) {
                        ticks.push(LongTick {
                            time: t_sec,
                            lane: sl,
                            width: sw,
                            height: sh.round() as i32,
                            timeline: note.timeline,
                            note_speed: note_speed_at(note.timeline, Tick(cur_tick)),
                            kind: LongTickKind::AirCrushTick,
                        });
                    }
                    let Some(next) = cur_tick.checked_add(note.crush_interval) else { break };
                    cur_tick = next;
                }
            }

            let axis = match note.ex_attr {
                ExAttr::AxisY => AirCrushAxis::AxisY,
                ExAttr::AxisZ => AirCrushAxis::AxisZ,
                ExAttr::Trace => AirCrushAxis::Trace,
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
                note_speed: spd,
                ex_head: false,
                ex_dir: Direction::Up,
                no_line: false,
                path,
                ticks,
                end_time,
            });
        }
    }
}

/// Maps unset (`0`) AIR-HOLD / AIR-SLIDE heights to Margrete's standard `80` (`G0 = 8` -> `y = 233`).
#[inline]
const fn default_air_long_height(h: i32) -> i32 {
    if h == 0 { 80 } else { h }
}

/// Evaluates a 1D Bezier curve of arbitrary degree via De Casteljau's algorithm.
fn eval_bezier_1d(pts: &[f64], t: f64) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    if pts.len() == 1 {
        return pts[0];
    }
    let mut work = pts.to_vec();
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
fn eval_bezier_2d(pts: &[[f64; 2]], t: f64) -> [f64; 2] {
    if pts.is_empty() {
        return [0.0, 0.0];
    }
    if pts.len() == 1 {
        return pts[0];
    }
    let mut work = pts.to_vec();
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
    use margrete_model::{NoteSpeedChange, ObjectId, ScrollSpeedChange};

    use super::*;

    #[test]
    fn mirror_flips_lanes_and_directions_as_umiguri_lw() {
        let mut tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 2, 4);
        let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(480), 2, 4);
        air.direction = Direction::UpLeft;
        tap.children.push(air);
        let chart = Chart { notes: vec![tap], ..Chart::default() };

        let compiled = CompiledChart::compile(&chart, true, true);
        assert_eq!(compiled.notes.len(), 2);
        // 16 - 4 - 2 = 10
        assert_eq!(compiled.notes[0].lane, 10);
        assert_eq!(compiled.notes[1].lane, 10);
        assert!(matches!(compiled.notes[1].kind, PlayNoteKind::Air { dir: Direction::UpRight, .. }));
    }

    #[test]
    fn zero_note_speed_entry_is_skipped_like_the_game() {
        let mut chart = Chart::default();
        for (tick, speed) in [(0, 2.0), (960, 0.0), (1920, 0.5)] {
            chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(tick), speed });
        }
        for tick in [480, 1440, 2400] {
            chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(tick), 0, 4));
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
        let mut tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 4, 4);
        let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(480), 4, 4);
        let mut hold = Note::new(NoteKind::AirHold, LongAttr::Begin, Tick(480), 4, 4);
        hold.height = 80;
        let mut hold_end = Note::new(NoteKind::AirHold, LongAttr::End, Tick(960), 4, 4);
        hold_end.height = 80;
        hold.children.push(hold_end);
        air.children.push(hold);
        tap.children.push(air);

        let mut crush = Note::new(NoteKind::AirCrush, LongAttr::Begin, Tick(1440), 2, 6);
        crush.height = 80;
        crush.variation = 0;
        crush.crush_interval = margrete_model::CRUSH_HEAD_ONLY;
        let mut crush_end = Note::new(NoteKind::AirCrush, LongAttr::End, Tick(1920), 6, 4);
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
        let mut slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 2, 4);
        // Leave height == 0 to verify default 80 promotion.
        let mut c1 = Note::new(NoteKind::AirSlide, LongAttr::CurveControl, Tick(720), 6, 4);
        c1.height = 120;
        let mut c2 = Note::new(NoteKind::AirSlide, LongAttr::CurveControl, Tick(960), 10, 4);
        c2.height = 120;
        let mut end = Note::new(NoteKind::AirSlide, LongAttr::End, Tick(1200), 12, 4);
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
        let mut mine = Note::new(NoteKind::Damage, LongAttr::None, Tick(480), -16, 4);
        let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(480), -16, 4);
        air.direction = Direction::DownRight;
        let mut slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), -16, 4);
        slide.height = 80;
        let mut end = Note::new(NoteKind::AirSlide, LongAttr::EndNoAction, Tick(960), -12, 4);
        end.height = 80;
        slide.children.push(end);
        air.children.push(slide);
        mine.children.push(air);

        let mut chart = Chart { notes: vec![mine], ..Chart::default() };
        chart.meta.extended_field = true;
        let compiled = CompiledChart::compile(&chart, false, true);
        assert_eq!(compiled.notes.len(), 3, "Damage + Air + AirSlide must all compile");
        assert!(matches!(compiled.notes[0].kind, PlayNoteKind::Damage));
        assert_eq!(compiled.notes[0].lane, -16);
        assert!(matches!(compiled.notes[1].kind, PlayNoteKind::Air { dir: Direction::DownRight, .. }));
        assert!(matches!(compiled.notes[2].kind, PlayNoteKind::AirSlide { .. }));
    }

    #[test]
    fn air_slide_head_height_propagates_to_parent_air() {
        for (raw_h, expected_h) in [(16, 16), (32, 32), (0, 80), (238, 238), (784, 784)] {
            let mut tap = Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 4, 4);
            let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(480), 4, 4);
            let mut slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 4, 4);
            slide.height = raw_h;
            let mut end = Note::new(NoteKind::AirSlide, LongAttr::End, Tick(960), 8, 4);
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
            assert_eq!(compiled_air.height, expected_h, "raw_h={raw_h}");
        }
    }
}
