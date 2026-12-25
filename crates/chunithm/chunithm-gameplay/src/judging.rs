//! The judge of CHUNITHM, rebuilt from `chusanApp.exe`.
//!
//! Everything here counts in frames of a sixtieth of a second, as the game does (`0xb55890`).
//! Notes join the running ones shortly before their time, are judged in the order of the chart and
//! leave when nothing is left to judge.

use std::sync::Arc;

use chunithm_charting::playback::{CompiledChart, CompiledNote, LongTick, LongTickKind, PlayNoteKind};
use chunithm_game_data::judge_timing::{AirInputKind, JudgeTiming};
use lumina_play_settings::PlaySettings;

use crate::effects::{HitEffectKind, glow_for_judge};
use crate::engine::{GameEngine, TickHit};
use crate::frame_timing::FRAMES_PER_SECOND;
use crate::judgment::{Judgment, TimingDetail};
use crate::note_judge::{JudgeCue, JudgeFrame, JudgeSound, LoopCue, NoteJudge};
use crate::note_state::{note_is_permanently_done, sustain_state};
use crate::sound_event::SoundEvent;

mod air;
mod air_long;
mod evaluation;
mod flick;
mod ground_long;
mod keep;
mod ladder;
mod mine;
mod sensors;
mod slide_zone;
mod tap;
#[cfg(test)]
mod tests;
mod windows;

use air::AirAttempt;
use air_long::AirLong;
use evaluation::{Evaluation, Grade};
use flick::Flick;
use ground_long::GroundLong;
use ladder::Ladder;
use mine::Mine;
use sensors::Sensors;
use tap::LaneOwners;
use windows::{WindowPlan, air_input_kind};

/// A note is running from this many frames before its time on (`0xb53e70`).
const LEAD_FRAMES: f32 = 30.0;

/// The part of the field on which a note is running whatever its time, in the game's units of length.
mod shown_field {
    /// Where the judgment line is.
    pub(super) const JUDGMENT_LINE: f64 = -65.0;
    /// Length of a note progress of one.
    pub(super) const PROGRESS_LENGTH: f64 = 400.0;
    /// How far from the origin the field is shown.
    pub(super) const REACH: f64 = 550.0;
}

fn frames(seconds: f64) -> f32 {
    (seconds * FRAMES_PER_SECOND) as f32
}

/// What the notes need to know about the current frame.
struct Frame<'a> {
    chart: &'a CompiledChart,
    timing: &'a JudgeTiming,
    plan: &'a WindowPlan,
    /// The chart time, and that of the frame before.
    current: f32,
    previous: f32,
    /// How much later than written every note is judged.
    judge_offset: f32,
    auto_play: bool,
}

impl Frame<'_> {
    /// When autoplay presses a note, from the time of the note.
    fn autoplay_start(&self) -> f32 {
        self.judge_offset + self.timing.offsets.autoplay
    }
}

/// Where the notes write what became of them.
struct Report<'a> {
    engine: &'a mut GameEngine,
    sounds: &'a mut Vec<JudgeSound>,
    engine_sounds: &'a mut Vec<SoundEvent>,
    settings: &'a PlaySettings,
}

impl Report<'_> {
    /// The judgment of a note, or of the head of a long.
    fn judge(&mut self, note: &CompiledNote, evaluation: Evaluation, is_air: bool, effect: HitEffectKind) {
        let judgment = evaluation.grade().judgment();
        self.engine.record_judge(note, judgment, evaluation.detail(), is_air, effect, self.settings, self.engine_sounds);
    }

    /// The judgment of one tick of a long.
    fn tick(&mut self, note: &CompiledNote, tick: &LongTick, grade: Grade, detail: TimingDetail, effect: HitEffectKind) {
        self.engine.record_tick_judge(
            tick.width.mul_add(0.5, tick.lane),
            tick.width,
            tick.height,
            !matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide),
            note.kind == PlayNoteKind::Slide,
            grade.judgment(),
            detail,
            effect,
            self.settings,
            self.engine_sounds,
        );
    }

    /// The judgment of a ground note that shows at `lane_center` instead of in its middle.
    fn hit_at(&mut self, note: &CompiledNote, lane_center: f64, note_category: u8, effect: HitEffectKind, judgment: Judgment) {
        let hit = TickHit { lane_center, width: f64::from(note.width), height: note.height, is_air: false, note_category };
        self.engine.record_hit(hit, judgment, TimingDetail::Exact, effect, false, self.settings, self.engine_sounds);
    }

    fn sound(&mut self, cue: JudgeCue, grade: Grade) {
        self.sounds.push(JudgeSound::Graded(cue, grade.judgment()));
    }

    fn light(&mut self, lane: i32, width: i32, judgment: Judgment) {
        self.engine.set_lane_glow(lane, width, glow_for_judge(judgment));
    }
}

/// A running note.
#[derive(Debug, Clone)]
enum Progress {
    /// TAP and EXTAP.
    Press,
    Ground(GroundLong),
    Flick(Flick),
    Mine(Mine),
    Air(AirAttempt),
    AirLong(AirLong),
    Ladder(Ladder),
}

/// The windows of a chart, and what they were made from.
#[derive(Debug, Clone)]
struct PreparedPlan {
    timing: Arc<JudgeTiming>,
    judge_offset: f32,
    note_count: usize,
    windows: WindowPlan,
}

/// CHUNITHM's rules for when and how a note is judged.
#[derive(Debug, Clone)]
pub struct ChunithmJudge {
    prepared: Option<PreparedPlan>,
    sensors: Sensors,
    /// The running notes by their number, in the order of the chart.
    running: Vec<(usize, Progress)>,
    /// The first note whose time is still too far off.
    next: usize,
    /// HOLDs and FLICKs from `next` on. It matters to them if they are shown, and so running, early.
    waiting: Vec<usize>,
    previous: Option<f32>,
    /// The way autoplay slashes the next FLICK. The game sets it anew with every FLICK it creates.
    slashes_left: bool,
}

impl Default for ChunithmJudge {
    fn default() -> Self {
        Self {
            prepared: None,
            sensors: Sensors::default(),
            running: Vec::new(),
            next: 0,
            waiting: Vec::new(),
            previous: None,
            slashes_left: true,
        }
    }
}

/// The chart time in frames while the music is at `time_seconds` (`0xb55890`).
fn chart_clock(timing: &JudgeTiming, time_seconds: f64, settings: &PlaySettings) -> f32 {
    timing.offsets.music + frames(time_seconds) - settings.play_timing_offset_frames()
}

/// Whether the head or the end of `note` is on the field (`0xb53e70`).
fn is_shown(engine: &GameEngine, chart: &CompiledChart, note: &CompiledNote, visual_time: f64) -> bool {
    let end = note.path.last().map(|node| (node.timeline, node.time));
    [Some((note.timeline, note.time)), end].into_iter().flatten().any(|(timeline, time)| {
        let progress = chart.note_progress(timeline, note.note_speed, visual_time, time, engine.high_speed_divisor());
        progress.mul_add(-shown_field::PROGRESS_LENGTH, shown_field::JUDGMENT_LINE).abs() <= shown_field::REACH
    })
}

impl ChunithmJudge {
    /// Works the windows out again if the chart, the rules or the offset are others than before.
    fn prepare(&mut self, engine: &GameEngine, chart: &CompiledChart, judge_offset: f32) {
        let timing = engine.judge_timing();
        let is_current = self.prepared.as_ref().is_some_and(|prepared| {
            Arc::ptr_eq(&prepared.timing, timing)
                && prepared.judge_offset.to_bits() == judge_offset.to_bits()
                && prepared.note_count == chart.notes.len()
        });
        if is_current {
            return;
        }
        if self.prepared.as_ref().is_none_or(|prepared| prepared.note_count != chart.notes.len()) {
            self.restart(chart);
        }
        self.prepared = Some(PreparedPlan {
            timing: Arc::clone(timing),
            judge_offset,
            note_count: chart.notes.len(),
            windows: WindowPlan::new(chart, timing, judge_offset),
        });
    }

    fn restart(&mut self, chart: &CompiledChart) {
        *self = Self {
            waiting: (0..chart.notes.len())
                .filter(|&index| matches!(chart.notes[index].kind, PlayNoteKind::Hold | PlayNoteKind::Flick(_)))
                .collect(),
            ..Self::default()
        };
    }

    /// Lets the notes run whose time comes or that are on the field.
    fn start_notes(&mut self, frame: &Frame<'_>, report: &mut Report<'_>) {
        let chart = frame.chart;
        while let Some(note) = chart.notes.get(self.next) {
            if frames(note.time) - frame.current >= LEAD_FRAMES {
                break;
            }
            self.start(frame, self.next, report);
            self.next += 1;
        }
        let visual_time = f64::from(frame.current - frame.timing.offsets.draw) / FRAMES_PER_SECOND;
        let mut waiting = std::mem::take(&mut self.waiting);
        waiting.retain(|&index| {
            if index < self.next {
                return false;
            }
            let shown = is_shown(report.engine, chart, &chart.notes[index], visual_time);
            if shown {
                self.start(frame, index, report);
            }
            !shown
        });
        self.waiting = waiting;
    }

    fn start(&mut self, frame: &Frame<'_>, index: usize, report: &mut Report<'_>) {
        let note = &frame.chart.notes[index];
        let note_state = &report.engine.states[index];
        let Err(position) = self.running.binary_search_by_key(&index, |&(running, _)| running) else { return };
        if note_is_permanently_done(note, note_state) {
            return;
        }
        // After a jump into the middle of a long it goes on as if it had been held all along.
        let is_held = note_state.long_state == sustain_state::HELD;
        let mut looping = None;
        let progress = match note.kind {
            PlayNoteKind::Tap | PlayNoteKind::ExTap(_) => Progress::Press,
            PlayNoteKind::Hold | PlayNoteKind::Slide => {
                looping = tap::long_cue(note.kind).filter(|_| frames(note.end_time - note.time) > tap::SHORT_LONG_FRAMES);
                Progress::Ground(GroundLong::new(frame, &self.sensors, index, note, is_held))
            }
            PlayNoteKind::Flick(_) => {
                self.slashes_left = true;
                Progress::Flick(Flick::default())
            }
            PlayNoteKind::Damage => Progress::Mine(Mine::default()),
            PlayNoteKind::Air { .. } => Progress::Air(AirAttempt::default()),
            PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                looping = Some(LoopCue::AirHold);
                Progress::AirLong(AirLong::new(frame, index, note, is_held))
            }
            PlayNoteKind::AirCrush { .. } => Progress::Ladder(Ladder::new(note)),
        };
        if let Some(cue) = looping.filter(|_| is_held) {
            let judgment = note_state.judgment.unwrap_or(Judgment::JusticeCritical);
            report.sounds.push(JudgeSound::LongStart { note: index as u32, cue, judgment });
        }
        self.running.insert(position, (index, progress));
    }

    /// Finds out which note each lane belongs to in this frame.
    fn lane_owners(&self, frame: &Frame<'_>, engine: &GameEngine) -> LaneOwners {
        let mut owners = LaneOwners::default();
        for (index, progress) in &self.running {
            let is_open = match progress {
                Progress::Press => true,
                Progress::Ground(_) => engine.states[*index].judgment.is_none(),
                Progress::Flick(flick) => !flick.is_pressed(),
                _ => false,
            };
            if is_open {
                owners.claim(frame, *index, &frame.chart.notes[*index]);
            }
        }
        owners
    }

    fn step_notes(&mut self, frame: &Frame<'_>, report: &mut Report<'_>) {
        let owners = self.lane_owners(frame, report.engine);
        let Self { running, sensors, slashes_left, .. } = self;
        running.retain_mut(|(index, progress)| {
            let index = *index;
            let note = &frame.chart.notes[index];
            match progress {
                Progress::Press => tap::step(frame, sensors, &owners, index, note, report),
                Progress::Ground(long) => {
                    if report.engine.states[index].judgment.is_none() {
                        tap::step(frame, sensors, &owners, index, note, report);
                    }
                    long.step(frame, sensors, index, note, report);
                }
                Progress::Flick(flick) => flick.step(frame, sensors, index, note, slashes_left, report),
                Progress::Mine(mine) => mine.step(frame, sensors, index, note, report),
                Progress::Air(attempt) => {
                    if let PlayNoteKind::Air { down, seat, chains_air_long, .. } = note.kind {
                        air::step(attempt, frame, sensors, index, note, (down, seat, chains_air_long), report);
                    }
                }
                Progress::AirLong(long) => long.step(frame, sensors, index, note, report),
                Progress::Ladder(ladder) => {
                    let head_judged = matches!(note.kind, PlayNoteKind::AirCrush { head_judged: true, .. });
                    ladder.step(frame, sensors, index, note, head_judged, report);
                }
            }
            !note_is_permanently_done(note, &report.engine.states[index])
        });
    }
}

impl NoteJudge for ChunithmJudge {
    fn clone_box(&self) -> Box<dyn NoteJudge> {
        Box::new(self.clone())
    }

    fn judge_time(&self, engine: &GameEngine, time_seconds: f64, settings: &PlaySettings) -> f64 {
        let clock = chart_clock(engine.judge_timing(), time_seconds, settings);
        f64::from(clock - settings.judge_timing_offset_frames()) / FRAMES_PER_SECOND
    }

    fn click_time(&self, engine: &GameEngine, time_seconds: f64, settings: &PlaySettings) -> f64 {
        let timing = engine.judge_timing();
        f64::from(chart_clock(timing, time_seconds, settings) - timing.offsets.answer) / FRAMES_PER_SECOND
    }

    /// The game keeps a click of its own for heads, for steps and for AIR (`0xb525b0`).
    fn layers_clicks(&self) -> bool {
        true
    }

    fn last_autoplay_judgment(&self, engine: &GameEngine, chart: &CompiledChart) -> f64 {
        let timing = engine.judge_timing();
        let air = |kind: AirInputKind| timing.air.offset + timing.air_window(kind).offset;
        chart
            .notes
            .iter()
            .filter_map(|note| {
                let head = match note.kind {
                    PlayNoteKind::Air { down, seat, .. } => Some(air(air_input_kind(down, seat))),
                    PlayNoteKind::AirCrush { head_judged: true, .. } => Some(air(AirInputKind::Ladder)),
                    PlayNoteKind::AirCrush { .. } | PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => None,
                    PlayNoteKind::Damage => Some(timing.mine.offset + timing.offsets.autoplay),
                    _ => Some(timing.offsets.autoplay),
                };
                let last = note.ticks.last().map(|tick| {
                    let offset = match (note.kind, tick.kind) {
                        (PlayNoteKind::Hold | PlayNoteKind::Slide, _) => 0.0,
                        (_, LongTickKind::AirCrushTick) => air(AirInputKind::Ladder),
                        (_, LongTickKind::AirAction | LongTickKind::AirActionEnd) => air(AirInputKind::Action),
                        _ => timing.air_hold.offset,
                    };
                    tick.time + f64::from(offset) / FRAMES_PER_SECOND
                });
                let head = head.map(|offset| note.time + f64::from(offset) / FRAMES_PER_SECOND);
                head.into_iter().chain(last).reduce(f64::max)
            })
            .fold(0.0, f64::max)
    }

    fn seek(&mut self, _engine: &GameEngine, chart: &CompiledChart) {
        self.restart(chart);
    }

    fn step(
        &mut self,
        engine: &mut GameEngine,
        frame: &JudgeFrame<'_>,
        sounds: &mut Vec<JudgeSound>,
        engine_sounds: &mut Vec<SoundEvent>,
    ) {
        let judge_offset = frame.settings.judge_timing_offset_frames();
        self.prepare(engine, frame.chart, judge_offset);
        let Some(PreparedPlan { timing, windows, .. }) = self.prepared.take() else { return };
        let current = chart_clock(&timing, frame.time_seconds, frame.settings);
        let previous = self.previous.replace(current).unwrap_or(current);
        self.sensors.sample(frame.input, &timing, frame.delta_time);
        let now = Frame {
            chart: frame.chart,
            timing: &timing,
            plan: &windows,
            current,
            previous,
            judge_offset,
            auto_play: frame.settings.auto_play,
        };
        let mut report = Report { engine, sounds, engine_sounds, settings: frame.settings };
        self.start_notes(&now, &mut report);
        self.step_notes(&now, &mut report);
        self.prepared = Some(PreparedPlan { timing, judge_offset, note_count: frame.chart.notes.len(), windows });
    }
}
