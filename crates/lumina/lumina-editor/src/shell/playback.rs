//! Playing the chart: Play > Play from Cursor Position, Play from Start, Play at the set speed,
//! Metronome and Fix Cursor to Bottom (`FUN_1400e1640`, `FUN_1400d18f0`, `FUN_1400d1a40`).
//!
//! The clock, the cues and the sounds are `lumina-playback`'s. This module starts and stops
//! them, drives the clock from a timer as Margrete's 16 ms multimedia timer does, and acts on
//! what the view hears from the player (`FUN_1400dce10`): the view follows the play position
//! (notification 3), the status bar shows the bar, the tempo and the combo (5), and the view
//! scrolls back to the cursor when playback is stopped (6) or ends (7). Every view of the chart
//! hears it (`FUN_1400eb150`), so in a split window both views follow, each with its own zoom.

// Rust guideline compliant 2026-10-09

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{Context, Task, Window};
use chunithm_charting::combo::Rules;
use chunithm_charting::model::{Chart, Note, Tick};
use chunithm_audio::{SoundBank, SoundEffect};
use chunithm_gameplay::SoundEvent;
use lumina_playback::{
    Engine, GameSound, Music, Schedule, Session, Step, Volumes, chunithm_mix_settings,
    umiguri_sound,
};

use super::Shell;
use super::panes::PaneKind;
use crate::layout::bottom_margin;
use crate::settings::Settings;

/// Playback clock poll interval (~120 Hz for smooth 120 FPS UMIGURI viewport pacing).
const TIMER_INTERVAL: Duration = Duration::from_micros(8_333);
/// Period of the regular multimedia timer (64 ticks a second), which `PlayHighResTimer` off
/// leaves for the clock.
const TIMER_STEP: f64 = 0.015_625;
/// The play speed control's range and its position when `PlaybackRate` is outside it
/// (`CMargreteToolbarSliderButton`).
pub(super) const SPEED_RANGE: (i32, i32) = (50, 150);
pub(super) const SPEED_DEFAULT: i32 = 100;
/// `PlaybackRate` is a percentage of the normal speed (`DAT_1403987cc`).
const PERCENT: f32 = 100.0;
/// The volume preferences go from 0 to this, the normal maximum step (`PlayVolumeBGM`,
/// `PlayVolumeNote`, `PlayVolumeMet`).
pub(super) const VOLUME_RANGE: (i32, i32) = (0, 10);
const FULL_VOLUME: f32 = 10.0;
/// Maximum linear amplitude at volume 10/10 (~-9 dB), keeping playback comfortable on desktop
/// audio instead of full-scale 0 dBFS.
const MAX_PLAYBACK_GAIN: f32 = 0.35;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;
/// Milliseconds added before a time is cut to whole ones, against rounding just below one.
const MILLISECOND_GUARD: f64 = 1e-6;
/// How far the speed of a paused playback may be off the set one for it to resume.
const RATE_TOLERANCE: f32 = 1e-4;
/// Milliseconds since the last display refresh within which the display drives the playback and
/// the timer only follows.
const VSYNC_TIMEOUT_MS: u64 = 60;

/// Where a playback starts and at what speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PlayFrom {
    /// Play > Play from Cursor Position (32775), at the normal speed.
    Cursor,
    /// Play > Play from Start (32831), at the normal speed.
    Start,
    /// The Play at Speed button (33020): from the cursor at `PlaybackRate` percent.
    CursorAtSpeed,
}

/// The display refresh period assumed until frames have been timed, in seconds.
const DEFAULT_FRAME_PERIOD: f64 = 1.0 / 120.0;
/// The refresh periods the frame clock accepts, in seconds (30 Hz to 480 Hz).
const FRAME_PERIOD_RANGE: (f64, f64) = (1.0 / 480.0, 1.0 / 30.0);
/// How fast the frame clock's period follows the measured frame interval.
const FRAME_PERIOD_GAIN: f64 = 0.02;
/// How fast the frame clock closes its distance to the real clock, per frame.
const FRAME_PULL_GAIN: f64 = 0.05;
/// The distance to the real clock, in frame periods, past which the frame clock jumps to it.
const FRAME_SNAP_PERIODS: f64 = 4.0;
/// How late a frame callback must be, in frame periods, to count as a skipped refresh. Ordinary
/// delivery jitter stays well under this.
const FRAME_DROP_PERIODS: f64 = 0.85;

/// A clock for animation that advances by one display refresh period per frame.
///
/// The compositor delivers frame callbacks a few milliseconds early or late, while the frames
/// themselves are shown at even intervals. Animating by the time read at each callback turns
/// that delivery jitter into uneven motion; this clock instead steps by the measured refresh
/// period and only drifts gently toward the real clock, so it stays in sync with the audio.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FrameClock {
    period: f64,
    time: f64,
    last_real: f64,
    primed: bool,
}

impl FrameClock {
    pub(crate) fn new(real: f64) -> Self {
        Self::new_with_period(real, DEFAULT_FRAME_PERIOD)
    }

    pub(crate) fn new_with_period(real: f64, period: f64) -> Self {
        Self {
            period,
            time: real,
            last_real: real,
            primed: false,
        }
    }

    pub(crate) fn set_target_period(&mut self, period: f64) {
        let (shortest, longest) = FRAME_PERIOD_RANGE;
        self.period = period.clamp(shortest, longest);
    }

    /// Whether the measured refresh rate is within `tolerance` (a fraction) of `fps`.
    fn runs_at(&self, fps: f64, tolerance: f64) -> bool {
        (self.period * fps - 1.0).abs() < tolerance
    }

    pub(crate) fn tick(&mut self, real: f64) -> f64 {
        let interval = real - self.last_real;
        self.last_real = real;
        let (shortest, longest) = FRAME_PERIOD_RANGE;
        if !self.primed {
            self.primed = true;
            if interval >= shortest && interval <= longest {
                self.period = interval;
            }
            self.time = real;
            return self.time;
        }
        if interval > self.period * FRAME_SNAP_PERIODS {
            self.time = real;
            return self.time;
        }
        let learned =
            (self.period + (interval - self.period) * FRAME_PERIOD_GAIN).clamp(shortest, longest);
        let mut step = learned;
        // A callback this late means the display repeated the previous frame, so the frame being
        // drawn now is shown that many refreshes later: step over them at once instead of
        // trailing the audio and creeping back. Such an interval says nothing about the refresh
        // rate, so the period is left as it was.
        if real - (self.time + step) > learned * FRAME_DROP_PERIODS {
            step = self.period * ((real - self.time) / self.period).round().max(1.0);
        } else {
            self.period = learned;
        }
        self.time += step;
        let error = real - self.time;
        if error.abs() > self.period * FRAME_SNAP_PERIODS {
            self.time = real;
        } else {
            self.time += error * FRAME_PULL_GAIN;
        }
        self.time
    }
}

/// The game's own frame pacing (`chusanApp.exe` `0xdf8770`), used while the display presents at the
/// CHUNITHM frame rate.
///
/// Time is counted in 60 fps frames. Each call steps by one displayed frame (1.0 at 60 fps, 0.5 at
/// 120 fps), skips ahead when frames were dropped, and nudges by 0.01 toward the real clock when it
/// is more than 0.1 off.
#[derive(Debug, Clone, Copy)]
struct GameClock {
    frames: f64,
}

/// Numbers of [`GameClock::tick`] at 120 frames a second, in 60 Hz frames.
mod game_clock_120 {
    /// One displayed frame.
    pub const STEP: f64 = 0.5;
    /// Below this, the clock is ahead of the real one (with one step added), so it holds
    /// or steps back.
    pub const AHEAD_LIMIT: f64 = 0.25;
    /// Rounds the distance to the real clock to whole steps, one step on.
    pub const AHEAD_ROUNDING: f64 = 1.5;
    /// About one step late: the clock takes a step of its own size. Why the game does so is not
    /// known.
    pub const LATE_START: f64 = 0.9;
    pub const LATE_END: f64 = 1.25;
    pub const LATE_STEP: f64 = 0.8;
    /// Frames were dropped when the clock is still further behind than this after its step.
    pub const DROPPED_LIMIT: f64 = 0.75;
}

/// Numbers of [`GameClock::tick`] at 60 frames a second, in frames.
mod game_clock_60 {
    /// One displayed frame.
    pub const STEP: f64 = 1.0;
    /// Below this, the clock is ahead of the real one (with one step added), so it holds
    /// or steps back.
    pub const AHEAD_LIMIT: f64 = 0.5;
    /// Rounds the distance to the real clock to whole steps, one step on.
    pub const AHEAD_ROUNDING: f64 = 1.5;
    /// Frames were dropped when the clock is still further behind than this after its step.
    pub const DROPPED_LIMIT: f64 = 1.5;
}
impl GameClock {
    /// How far the refresh rate may be off the game's before this clock takes over. Its nudge of
    /// 0.01 per 0.5 frame step corrects 2%; past that it would skip frames regularly.
    const ENTER_TOLERANCE: f64 = 0.02;
    /// How far the refresh rate may drift before this clock hands back, wider than
    /// `ENTER_TOLERANCE` so measurement noise does not switch clocks back and forth.
    const LEAVE_TOLERANCE: f64 = 0.05;
    /// Frames in a millisecond (`ms * 0.06`).
    const FRAMES_PER_MS: f64 = 0.06;
    /// Frames this clock may be off the real one before it is nudged, and the nudge.
    const NUDGE_TOLERANCE: f64 = 0.1;
    const NUDGE: f64 = 0.01;

    fn new(seconds: f64) -> Self {
        Self {
            frames: Self::target(seconds),
        }
    }

    /// The real clock in frames; the game reads it in whole milliseconds.
    fn target(seconds: f64) -> f64 {
        (seconds * MILLISECONDS_PER_SECOND + MILLISECOND_GUARD).floor() * Self::FRAMES_PER_MS
    }

    fn tick(&mut self, real_seconds: f64, fps: lumina_play_settings::ChunithmFps) -> f64 {
        let target = Self::target(real_seconds);
        let mut behind = target - self.frames;
        if fps == lumina_play_settings::ChunithmFps::Fps120 {
            if behind + game_clock_120::STEP < game_clock_120::AHEAD_LIMIT {
                self.frames += (2.0 * behind + game_clock_120::AHEAD_ROUNDING).floor() * game_clock_120::STEP;
            } else if (game_clock_120::LATE_START..game_clock_120::LATE_END).contains(&behind) {
                self.frames += game_clock_120::LATE_STEP;
            } else {
                behind -= game_clock_120::STEP;
                self.frames += if behind > game_clock_120::DROPPED_LIMIT {
                    (2.0 * behind + 0.5).floor() * game_clock_120::STEP
                } else {
                    game_clock_120::STEP
                };
            }
        } else if behind + game_clock_60::STEP < game_clock_60::AHEAD_LIMIT {
            self.frames += (behind + game_clock_60::AHEAD_ROUNDING).floor();
        } else {
            behind -= game_clock_60::STEP;
            self.frames += if behind > game_clock_60::DROPPED_LIMIT {
                (behind + 0.5).floor()
            } else {
                game_clock_60::STEP
            };
        }
        if (self.frames - target).abs() > Self::NUDGE_TOLERANCE {
            self.frames += if target > self.frames { Self::NUDGE } else { -Self::NUDGE };
        }
        self.frames / (Self::FRAMES_PER_MS * MILLISECONDS_PER_SECOND)
    }
}

/// How the playback clock is tied to the music.
///
/// The game holds the chart until the audio renderer reports a music position above zero, starts the
/// chart from that position, and runs on elapsed time from there (`0xdf51a0`, `0xdf3ec0`). Starting
/// the clock on its own would turn the output's start-up delay into a chart offset.
#[derive(Debug, Clone, Copy, PartialEq)]
enum MusicSync {
    /// No music, or it has ended: the clock runs freely.
    Free,
    /// The clock runs up to `hold` seconds and stands there until the music passes `past_ms`.
    Waiting { hold: f64, past_ms: u64 },
    /// The clock was set from the music position and runs on elapsed time.
    Locked,
}

/// A playback clock in real seconds since the start, before the playback rate.
#[derive(Debug, Clone, Copy)]
struct PlayClock {
    /// When the current stretch of elapsed time began.
    started: Instant,
    /// The clock's value at `started`.
    offset: f64,
    /// The clock's value at which the prepared music's first sample plays.
    music_start: f64,
    rate: f64,
    sync: MusicSync,
}

impl PlayClock {
    /// Keeps the held clock from landing just short of the music cue through rounding.
    const CUE_EPSILON: f64 = 1e-9;

    /// A clock starting now. `music_start` is when the prepared music starts, if there is any.
    fn new(now: Instant, music_start: Option<f64>, rate: f32) -> Self {
        let sync = music_start.map_or(MusicSync::Free, |start| MusicSync::Waiting {
            hold: start + Self::CUE_EPSILON,
            past_ms: 0,
        });
        Self {
            started: now,
            offset: 0.0,
            music_start: music_start.unwrap_or(0.0),
            rate: f64::from(rate),
            sync,
        }
    }

    fn running(&self, now: Instant) -> f64 {
        self.offset + now.saturating_duration_since(self.started).as_secs_f64()
    }

    /// Real seconds since the start.
    fn elapsed(&self, now: Instant) -> f64 {
        match self.sync {
            MusicSync::Waiting { hold, .. } => self.running(now).min(hold),
            MusicSync::Free | MusicSync::Locked => self.running(now),
        }
    }

    /// Whether the clock is standing still for the music.
    fn is_held(&self, now: Instant) -> bool {
        matches!(self.sync, MusicSync::Waiting { hold, .. } if self.running(now) >= hold)
    }

    /// Reads the music position (`Engine::music_progress_ms`) and sets the clock from it once.
    fn follow_music(&mut self, now: Instant, progress_ms: Option<u64>) {
        let MusicSync::Waiting { past_ms, .. } = self.sync else {
            return;
        };
        match progress_ms {
            None => {
                self.offset = self.elapsed(now);
                self.started = now;
                self.sync = MusicSync::Free;
            }
            #[expect(
                clippy::cast_precision_loss,
                reason = "music lengths fit within 52 bits"
            )]
            Some(ms) if ms > past_ms => {
                self.offset = self.music_start + ms as f64 / MILLISECONDS_PER_SECOND / self.rate;
                self.started = now;
                self.sync = MusicSync::Locked;
            }
            Some(_) => {}
        }
    }

    /// When the clock reads `real` seconds, as an instant no later than `now` plus `ahead`.
    ///
    /// Sound effects are started at this instant (`Engine::play_chunithm_sound_at`), so a cue that
    /// came due between two steps sounds at its own time instead of at the step's.
    fn instant_of(&self, real: f64, now: Instant, ahead: Duration) -> Instant {
        let at = real - self.offset;
        let at = if at >= 0.0 {
            self.started
                .checked_add(Duration::from_secs_f64(at))
                .unwrap_or(now)
        } else {
            self.started
                .checked_sub(Duration::from_secs_f64(-at))
                .unwrap_or(self.started)
        };
        at.min(now + ahead)
    }

    /// Stops the clock at its value now.
    fn pause(&mut self, now: Instant) {
        self.offset = self.elapsed(now);
        self.started = now;
    }

    /// Runs a paused clock again; music that was playing has to move on first.
    fn resume(&mut self, now: Instant, progress_ms: Option<u64>) {
        self.started = now;
        if self.sync == MusicSync::Locked {
            self.sync = progress_ms.map_or(MusicSync::Free, |past_ms| MusicSync::Waiting {
                hold: self.offset,
                past_ms,
            });
        }
    }
}

/// How far ahead of the real clock the game view's frame may be shown and still have its sounds
/// start with it, rather than now; the frame clock leads the real one by under a frame.
const FRAME_LEAD: Duration = Duration::from_millis(17);

/// The instants the sounds of one playback step fell due.
#[derive(Debug, Clone, Copy)]
struct CueInstants {
    /// The first tap cue.
    tap: Instant,
    /// The first sounding metronome beat.
    metronome: Instant,
    /// The game view's frame, whose sound effects all start together as the game's do.
    frame: Instant,
}

/// When the music of `schedule` starts, in real seconds since the start of a playback at `rate`
/// with `pre_roll` seconds of intro; `None` when `engine` has none prepared.
fn music_start(schedule: &Schedule, engine: &Engine, pre_roll: f64, rate: f32) -> Option<f64> {
    engine.music_progress_ms()?;
    schedule
        .music_time()
        .map(|time| pre_roll + (time - schedule.start_time) / f64::from(rate))
}

/// A playback in progress.
#[derive(Debug)]
pub(super) struct Playback {
    session: Session,
    clock: PlayClock,
    last_step: Instant,
    /// Smooths the time the 3D view animates by while display frames drive the playback.
    frame_clock: FrameClock,
    /// Replaces `frame_clock` for the CHUNITHM view on a display running at the game's frame rate.
    game_clock: Option<GameClock>,
    /// Phase-locked wall-clock deadline for the next 3D visual frame in 60 FPS mode.
    next_visual_frame: Instant,
    /// Last applied CHUNITHM FPS target so mid-playback changes resync `frame_clock`.
    target_fps: lumina_play_settings::ChunithmFps,
    /// Most recent vsync-driven `advance_playback_frame` call, so the 120 Hz timer avoids
    /// redundant off-vsync repaints and double `step_umiguri` updates while the window presents.
    last_vsync: Option<Instant>,
    /// Playback start time in seconds (for sub-millisecond 120 FPS visual interpolation).
    start_seconds: f64,
    /// Pre-chart intro lead-in duration (seconds) before `start_seconds` and audio begin (used for
    /// CHUNITHM's State 1 skill cut-in and State 2 `L_Playing_start` track banner on start-of-chart
    /// playback).
    pre_roll_seconds: f64,
    /// Playback speed multiplier (`1.0` for normal speed).
    rate: f32,
    /// Current playback time in seconds (sub-ms precision for smooth 120 FPS rendering).
    time: f64,
    /// The tick the view shows the play line at (`DAT_1404067f0`, view state `+0x2c`).
    tick: i32,
    /// `PlayHighResTimer`: whether the clock is read in full precision. Off, Margrete reads the
    /// regular multimedia timer, which only ticks every 15.6 ms.
    high_resolution: bool,
    /// Reads the clock; dropping it stops the timer.
    _timer: Task<()>,
}

/// A paused playback session frozen at its exact audio sample and visual/scene timestamp.
#[derive(Debug)]
pub(super) struct PausedPlayback {
    session: Session,
    /// The playback clock, stopped at the moment of pause.
    clock: PlayClock,
    start_seconds: f64,
    pre_roll_seconds: f64,
    rate: f32,
    /// Exact frozen visual/song time in seconds (including negative pre-roll intro time).
    time: f64,
    /// Cursor tick synced at pause time; moving the cursor away invalidates the paused session.
    cursor_tick: i32,
    chart_version: u64,
    mirror: bool,
    fixed_judgment: bool,
    loop_a: Option<i32>,
    loop_b: Option<i32>,
}

impl PausedPlayback {
    /// The frozen status bar readouts (COMBO, BPM, bar : beat) captured when paused.
    pub(super) fn status_texts(&self) -> [String; 3] {
        let status = self.session.status();
        [
            format!("COMBO {}", status.combo),
            format!("BPM {:.2}", status.bpm),
            format!("{} : {}", status.bar + 1, status.beat + 1),
        ]
    }
}

impl Playback {
    /// Live monotonic playback time in `f64` seconds (independent of timer tick quantization),
    /// including negative pre-roll intro time, or the time of the last tick of the regular
    /// multimedia timer.
    pub(super) fn current_seconds(&self) -> f64 {
        let elapsed = self.clock.elapsed(Instant::now());
        if elapsed < self.pre_roll_seconds {
            return self.start_seconds - self.pre_roll_seconds + elapsed;
        }
        let active_elapsed = elapsed - self.pre_roll_seconds;
        let exact = self.start_seconds + active_elapsed * f64::from(self.rate);
        if self.high_resolution {
            exact
        } else {
            (exact / TIMER_STEP).floor() * TIMER_STEP
        }
    }

    /// The speed the playback runs at, as a percentage of the normal speed.
    pub(super) fn rate_percent(&self) -> i32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the rate is between 0.5 and 1.5"
        )]
        let percent = (self.rate * PERCENT).round() as i32;
        percent
    }

    /// The texts of the status bar's COMBO, BPM and bar panes (`FUN_1400dce10` case 5).
    pub(super) fn status_texts(&self) -> [String; 3] {
        let status = self.session.status();
        [
            format!("COMBO {}", status.combo),
            format!("BPM {:.2}", status.bpm),
            format!("{} : {}", status.bar + 1, status.beat + 1),
        ]
    }
}

/// The volumes of the preferences, scaled from `0..=10` into `0.0..=MAX_PLAYBACK_GAIN`.
pub(super) fn volumes(settings: &Settings) -> Volumes {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the preferences go from 0 to 10"
    )]
    let volume = |value: i32| {
        (value.clamp(VOLUME_RANGE.0, VOLUME_RANGE.1) as f32 / FULL_VOLUME) * MAX_PLAYBACK_GAIN
    };
    Volumes {
        music: volume(settings.play_volume_bgm),
        tap: volume(settings.play_volume_note),
        metronome: volume(settings.play_volume_met),
    }
}

/// Clamped volume step (`0..=10`).
pub(super) fn volume_position(value: i32) -> i32 {
    value.clamp(VOLUME_RANGE.0, VOLUME_RANGE.1)
}

/// Resolves `bgm_file` against `chart_path`: an absolute path (such as one chosen via
/// File > Import Music) works even before the chart is saved; a relative path resolves next
/// to the chart's file (`FUN_14000a5a0`).
pub(super) fn resolve_music_path(chart_path: Option<&Path>, bgm_file: &str) -> Option<PathBuf> {
    if bgm_file.is_empty() {
        return None;
    }
    let path = Path::new(bgm_file);
    if path.is_absolute() {
        return Some(path.to_path_buf());
    }
    chart_path.and_then(Path::parent).map(|directory| directory.join(path))
}

/// Where the play speed control shows `playback_rate`: at it when it is in the control's range,
/// else in the middle, where the control is set when it is made.
pub(super) fn speed_position(playback_rate: i32) -> i32 {
    if (SPEED_RANGE.0..=SPEED_RANGE.1).contains(&playback_rate) {
        playback_rate
    } else {
        SPEED_DEFAULT
    }
}

/// Extra tail after the last note (in seconds) when playing with audio loaded, giving the full
/// CHUNITHM celebration + result screen sequence time to play out without cutting off early.
const NOTE_TAIL_SECONDS: f64 = 14.0;

/// Highest tick reached by any note or child note (including unjudged `AIR-CRUSH` traces).
fn last_note_tick(notes: &[Note]) -> i32 {
    notes
        .iter()
        .map(|n| n.tick.0.max(last_note_tick(&n.children)))
        .max()
        .unwrap_or(0)
}

/// Computes the playback end time in seconds so playback never stops prematurely after half a
/// measure on empty charts, short preset-only charts, or charts with unjudged `AIR-CRUSH` traces.
///
/// - Without music loaded, playback runs until the user presses Space / Stop (`f64::INFINITY`).
/// - With music loaded, playback runs at least through the full audio duration and all notes
///   (including `AIR-CRUSH` traces) plus [`NOTE_TAIL_SECONDS`], and never ends immediately if started
///   at or past the end of the audio.
fn playback_end_seconds(
    chart: &Chart,
    start: Tick,
    schedule_end: f64,
    music_length: Option<f64>,
) -> f64 {
    let Some(audio_length) = music_length else {
        return f64::INFINITY;
    };
    let audio_end = chart.metadata.bgm_offset + audio_length;
    let last_note_seconds = chart
        .events
        .seconds_at(Tick(last_note_tick(&chart.notes).max(0)));
    let start_seconds = chart.events.seconds_at(Tick(start.0.max(0)));
    let end = schedule_end
        .max(audio_end + NOTE_TAIL_SECONDS)
        .max(last_note_seconds + NOTE_TAIL_SECONDS);
    if start_seconds >= end {
        f64::INFINITY
    } else {
        end
    }
}

/// Computes the cursor tick to keep when pausing playback at `paused_seconds`.
fn paused_cursor_tick(chart: &Chart, paused_seconds: f64) -> i32 {
    chart.events.tick_at_seconds(paused_seconds.max(0.0)).0.max(0)
}

/// The scroll that keeps `tick` in view, if it is within `margin` of an edge of the view
/// showing `bottom..=top` (`FUN_1400dce10` cases 3, 6 and 7).
fn scroll_keeping(tick: i32, (bottom, top): (i32, i32), margin: i32) -> Option<i32> {
    (tick - margin <= bottom || top <= tick + margin).then_some(tick - margin)
}

impl Shell {
    /// Whether a chart is playing (view state `+0x30`).
    pub(super) fn playing(&self) -> bool {
        self.playback.is_some()
    }

    /// The tick of the play line while playing, else of the active view's cursor.
    pub(super) fn line_tick(&self) -> i32 {
        self.line_tick_at(self.cursor)
    }

    /// Current playback time in seconds while playing or paused, else the cursor's time in seconds.
    pub(super) fn playback_seconds(&self) -> f64 {
        if let Some(playback) = &self.playback {
            return if self.panes.is_visible(PaneKind::Umiguri) {
                playback.time
            } else {
                playback.current_seconds()
            };
        }
        if let Some(paused) = &self.paused_playback {
            return paused.time;
        }
        self.chart.events.seconds_at(Tick(self.cursor.max(0)))
    }

    /// The tick of the play line while playing, else `cursor`: every view of the chart shows
    /// the play line (`FUN_1400eb150`).
    pub(super) fn line_tick_at(&self, cursor: i32) -> i32 {
        self.playback
            .as_ref()
            .map_or(cursor, |playback| playback.tick)
    }

    /// Checks whether a paused playback session is still valid for the current cursor, chart
    /// revision, and playback flags; discards it (and silences its paused audio/BGA) if not.
    pub(super) fn sync_paused_playback_validity(&mut self) {
        let valid = self.paused_playback.as_ref().is_some_and(|paused| {
            self.cursor == paused.cursor_tick
                && self.chart_version() == paused.chart_version
                && self.settings.umiguri.mirror == paused.mirror
                && self.settings.force_fixed_judgment == paused.fixed_judgment
                && self.loop_a == paused.loop_a
                && self.loop_b == paused.loop_b
        });
        if !valid && self.paused_playback.is_some() {
            self.discard_paused_playback();
        }
    }

    /// Discards any frozen paused playback session, stopping its paused audio/SE/BGA and exiting
    /// the playing scene state without moving the cursor.
    pub(super) fn discard_paused_playback(&mut self) {
        if self.paused_playback.take().is_some() {
            if let Some(engine) = &mut self.engine {
                engine.stop_music();
            }
            chunithm_movies::stop_global_bga();
            self.panes.umiguri.borrow_mut().engine.playing = false;
        }
    }

    /// One of the play commands (`FUN_1400e1640`).
    ///
    /// Play from Cursor Position and Play at Speed pause a playback in progress in place, keeping
    /// both audio and scene visuals frozen at the exact paused moment so pressing Play again
    /// resumes cleanly from the same frame and sample.
    /// Otherwise a chart that was never saved first gets the notice that its music cannot play,
    /// unless it was told not to show again; playback starts once the notice is closed.
    pub(super) fn play(&mut self, from: PlayFrom, context: &mut Context<Self>) {
        if from != PlayFrom::Start && self.playing() {
            self.pause_playback();
            return;
        }
        if from != PlayFrom::Start {
            self.sync_paused_playback_validity();
            #[expect(clippy::cast_precision_loss, reason = "the rate is a percentage")]
            let active_rate = speed_position(self.settings.playback_rate) as f32 / PERCENT;
            if self
                .paused_playback
                .as_ref()
                .is_some_and(|p| (p.rate - active_rate).abs() < RATE_TOLERANCE)
            {
                self.resume_playback(context);
                return;
            }
        }
        if self.path.is_none() && self.music_path().is_none() && !self.settings.hide_unsaved_notice
        {
            self.notice = Some(from);
            return;
        }
        self.start_playback(from, context);
    }

    /// Freezes playback at the exact current audio sample and visual/scene frame without resetting
    /// gameplay state, VFX, intro/result scenes, or audio decoders.
    pub(super) fn pause_playback(&mut self) {
        let Some(playback) = self.playback.take() else {
            return;
        };
        let mut clock = playback.clock;
        clock.pause(Instant::now());
        let paused_seconds = playback.time;
        let paused_tick = paused_cursor_tick(&self.chart, paused_seconds);
        if let Some(engine) = &self.engine {
            engine.pause_playback();
        }
        chunithm_movies::set_global_bga_paused(true);
        self.panes.umiguri.borrow_mut().input.clear();
        self.each_view(|this| this.cursor = paused_tick);
        self.each_view(|this| this.keep_in_view(this.cursor));
        self.paused_playback = Some(PausedPlayback {
            session: playback.session,
            clock,
            start_seconds: playback.start_seconds,
            pre_roll_seconds: playback.pre_roll_seconds,
            rate: playback.rate,
            time: paused_seconds,
            cursor_tick: paused_tick,
            chart_version: self.chart_version(),
            mirror: self.settings.umiguri.mirror,
            fixed_judgment: self.settings.force_fixed_judgment,
            loop_a: self.loop_a,
            loop_b: self.loop_b,
        });
    }

    /// Resumes a frozen [`PausedPlayback`] session from its exact paused frame and audio sample.
    fn resume_playback(&mut self, context: &mut Context<Self>) {
        let Some(paused) = self.paused_playback.take() else {
            return;
        };
        self.cancel_drag();
        let timer = Self::every(TIMER_INTERVAL, context, Self::advance_playback);
        let now = Instant::now();
        let target_period = 1.0 / self.settings.umiguri.chunithm_fps.as_f64();
        let mut clock = paused.clock;
        clock.resume(
            now,
            self.engine.as_ref().and_then(Engine::music_progress_ms),
        );
        self.playback = Some(Playback {
            session: paused.session,
            clock,
            last_step: now,
            frame_clock: FrameClock::new_with_period(clock.offset, target_period),
            game_clock: None,
            next_visual_frame: now,
            target_fps: self.settings.umiguri.chunithm_fps,
            last_vsync: None,
            start_seconds: paused.start_seconds,
            pre_roll_seconds: paused.pre_roll_seconds,
            rate: paused.rate,
            time: paused.time,
            tick: paused.cursor_tick,
            high_resolution: self.settings.play_high_resolution_timer,
            _timer: timer,
        });
        if let Some(engine) = &self.engine {
            engine.resume_playback();
        }
        chunithm_movies::set_global_bga_paused(false);
    }

    /// The music file (`FUN_14000a5a0`): an absolute `bgm_file` directly, or a relative one
    /// next to the chart's file.
    pub(super) fn music_path(&self) -> Option<PathBuf> {
        resolve_music_path(self.path.as_deref(), &self.chart.metadata.bgm_file)
    }

    pub(super) fn prewarm_audio(&mut self, context: &mut Context<Self>) {
        if self.engine.is_some() {
            self.ensure_chunithm_sounds(context);
            return;
        }
        let volumes = volumes(&self.settings);
        let mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        let chunithm_directory = (self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData
            && !self.settings.umiguri.chunithm_data_directory.is_empty())
        .then(|| PathBuf::from(&self.settings.umiguri.chunithm_data_directory));
        let task = context.background_executor().spawn(async move {
            let mut engine = Engine::open(volumes);
            engine.set_chunithm_mix(mix_settings);
            if let Some(directory) = chunithm_directory
                && let Some(bank) = SoundBank::load(&directory)
            {
                engine.install_chunithm_sounds(bank);
            }
            engine
        });
        context.spawn(async move |this, cx| {
            let engine = task.await;
            let _ = this.update(cx, |this, _| {
                if this.engine.is_none() {
                    this.engine = Some(engine);
                    this.apply_volumes();
                }
            });
        })
        .detach();
    }

    pub(super) fn ensure_chunithm_sounds(&mut self, context: &mut Context<Self>) {
        if self.settings.umiguri.skin_mode != lumina_play_settings::SkinMode::ChunithmData
            || self.settings.umiguri.chunithm_data_directory.is_empty()
        {
            return;
        }
        let directory = PathBuf::from(&self.settings.umiguri.chunithm_data_directory);
        if self
            .engine
            .as_ref()
            .is_some_and(|e| e.has_chunithm_sounds_from(&directory))
        {
            return;
        }
        let task = context
            .background_executor()
            .spawn(async move { SoundBank::load(&directory) });
        context.spawn(async move |this, cx| {
            if let Some(bank) = task.await {
                let _ = this.update(cx, |this, _| {
                    let mix_settings = chunithm_mix_settings(&this.settings.umiguri);
                    if let Some(engine) = &mut this.engine {
                        engine.set_chunithm_mix(mix_settings);
                        engine.install_chunithm_sounds(bank);
                    }
                });
            }
        })
        .detach();
    }

    /// Synchronously ensures the CHUNITHM SE bank (`chu.acf` / `chu.acb` / `systemvoice0001.acb`)
    /// is installed on `self.engine` before immediate playback or preview when `ChunithmData` mode
    /// is active, so playback never misses initial cues.
    fn ensure_chunithm_sounds_now(&mut self) {
        if self.settings.umiguri.skin_mode != lumina_play_settings::SkinMode::ChunithmData
            || self.settings.umiguri.chunithm_data_directory.is_empty()
        {
            return;
        }
        let directory = PathBuf::from(&self.settings.umiguri.chunithm_data_directory);
        if self
            .engine
            .as_ref()
            .is_some_and(|e| e.has_chunithm_sounds_from(&directory))
        {
            return;
        }
        let volumes = volumes(&self.settings);
        let mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        let engine = self.engine.get_or_insert_with(|| Engine::open(volumes));
        engine.set_chunithm_mix(mix_settings);
        if let Some(bank) = SoundBank::load(&directory) {
            engine.install_chunithm_sounds(bank);
        }
    }

    /// Starts playing (`FUN_1400d18f0`, `FUN_14000a830`); Play from Start first stops a
    /// playback in progress.
    ///
    /// The sound output is opened on the first playback. Margrete opens BASS as it starts;
    /// the port waits so that a window that never plays does not hold the device.
    pub(super) fn start_playback(&mut self, from: PlayFrom, context: &mut Context<Self>) {
        self.stop_playback();
        // Notification 1.
        self.cancel_drag();
        #[expect(clippy::cast_precision_loss, reason = "the rate is a percentage")]
        let active_rate = speed_position(self.settings.playback_rate) as f32 / PERCENT;
        let (start, rate) = match from {
            PlayFrom::Cursor | PlayFrom::CursorAtSpeed => (self.cursor, active_rate),
            PlayFrom::Start => (0, active_rate),
        };
        let music = self.music_path();
        self.ensure_chunithm_sounds_now();
        let settings = &self.settings;
        let mix_settings = chunithm_mix_settings(&settings.umiguri);
        let engine = self
            .engine
            .get_or_insert_with(|| Engine::open(volumes(settings)));
        engine.set_chunithm_mix(mix_settings);
        let length = engine.load_music(music.as_deref());
        let rules = Rules::for_chart(&self.chart, settings.force_fixed_judgment);
        let mut schedule = Schedule::new(
            &self.chart,
            Tick(start),
            rules,
            length.map(|length| Music { length }),
        );
        schedule.end = playback_end_seconds(&self.chart, Tick(start), schedule.end, length);
        if let Some(position) = schedule.music_position {
            engine.prepare_music(position, rate);
        }
        let metadata = &self.chart.metadata;
        let click_first_bar = metadata.use_click && !metadata.start_offset;
        let timer = Self::every(TIMER_INTERVAL, context, Self::advance_playback);
        let start_seconds = self.chart.events.seconds_at(Tick(start.max(0)));
        let pre_roll_seconds =
            if start == 0 && self.panes.is_visible(PaneKind::Umiguri) && self.loop_a.is_none() {
                chunithm_gameplay::pre_chart_intro_seconds(&self.settings.umiguri)
            } else {
                0.0
            };
        let initial_visual_time = start_seconds - pre_roll_seconds;
        let music_start = self
            .engine
            .as_ref()
            .and_then(|engine| music_start(&schedule, engine, pre_roll_seconds, rate));
        let session = Session::new(schedule, rate, click_first_bar);
        let now = Instant::now();
        let target_period = 1.0 / self.settings.umiguri.chunithm_fps.as_f64();
        self.playback = Some(Playback {
            session,
            clock: PlayClock::new(now, music_start, rate),
            last_step: now,
            frame_clock: FrameClock::new_with_period(0.0, target_period),
            game_clock: None,
            next_visual_frame: now,
            target_fps: self.settings.umiguri.chunithm_fps,
            last_vsync: None,
            start_seconds,
            pre_roll_seconds,
            rate,
            time: initial_visual_time,
            tick: start,
            high_resolution: self.settings.play_high_resolution_timer,
            _timer: timer,
        });
        chunithm_movies::set_global_bga_paused(false);
        let bgm_end = length.map(|length| self.chart.metadata.bgm_offset + length);
        self.panes.umiguri.borrow_mut().engine.set_bgm_end(bgm_end);
        self.sync_umiguri_seek(initial_visual_time);
        self.ensure_chunithm_sounds(context);
        self.prewarm_chunithm_chart_assets(context);
    }

    fn prewarm_chunithm_chart_assets(&self, context: &mut Context<Self>) {
        if self.settings.umiguri.skin_mode != lumina_play_settings::SkinMode::ChunithmData
            || self.settings.umiguri.chunithm_data_directory.is_empty()
        {
            return;
        }
        let directory = self.settings.umiguri.chunithm_data_directory.clone();
        let stage_id = self.settings.umiguri.stage_id.clone();
        let plan = {
            let pane = self.panes.umiguri.borrow();
            chunithm_rendering::assets::prewarm_plan::collect_chart_prewarm_plan(&pane.compiled)
        };
        context.background_executor()
            .spawn(async move {
                if let Some(pack) = chunithm_rendering::get_or_load_pack(&directory) {
                    pack.prewarm_plan(&plan);
                    let _ = pack.load_stage(&stage_id);
                }
            })
            .detach();
    }

    /// Stops the playback in progress (or any paused playback session), if any (`FUN_1400d1a40`,
    /// notification 2).
    pub(super) fn stop_playback(&mut self) {
        let had_active = self.playback.take().is_some();
        let had_paused = self.paused_playback.take().is_some();
        if (had_active || had_paused)
            && let Some(engine) = &mut self.engine
        {
            engine.stop_music();
        }
        if had_active || had_paused {
            chunithm_movies::stop_global_bga();
        }
        self.panes.umiguri.borrow_mut().engine.playing = false;
        let cursor_seconds = self.chart.events.seconds_at(Tick(self.cursor.max(0)));
        self.sync_umiguri_seek(cursor_seconds);
    }

    /// A tick of the timer (`FUN_14000b470`).
    fn advance_playback(&mut self, context: &mut Context<Self>) {
        let vsync_driving = self.panes.is_visible(PaneKind::Umiguri)
            && self
                .playback
                .as_ref()
                .and_then(|p| p.last_vsync)
                .is_some_and(|t| t.elapsed() < Duration::from_millis(VSYNC_TIMEOUT_MS));
        let due_for_fps = !vsync_driving && self.consume_visual_frame_due();
        let repaint = self.step_playback(due_for_fps, false);
        if repaint && (!vsync_driving || self.playback.is_none()) {
            context.notify();
        }
    }

    /// Returns whether the next visual frame is due for the configured CHUNITHM frame rate
    /// (`60 FPS` vs `120 FPS`) and advances the phase-locked deadline when due.
    ///
    /// - `120 FPS`: runs on every vsync callback (zero artificial throttling).
    /// - `60 FPS`: uses a phase-locked 16.667 ms accumulator with a 3 ms early-vblank tolerance
    ///   so 60 Hz displays never drop a vblank, 120 Hz displays present cleanly every 2nd vblank
    ///   without drift, and 144 Hz displays average 60.0 FPS instead of stalling at 48 FPS.
    fn consume_visual_frame_due(&mut self) -> bool {
        const PERIOD_60: Duration = Duration::from_nanos(16_666_667);
        const VBLANK_TOLERANCE: Duration = Duration::from_millis(3);
        let target_fps = self.settings.umiguri.chunithm_fps;
        let Some(playback) = &mut self.playback else {
            return true;
        };
        let now = Instant::now();
        if playback.target_fps != target_fps {
            playback.target_fps = target_fps;
            playback
                .frame_clock
                .set_target_period(1.0 / target_fps.as_f64());
            playback.next_visual_frame = now;
        }
        if target_fps != lumina_play_settings::ChunithmFps::Fps60 {
            playback.next_visual_frame = now;
            return true;
        }
        if now + VBLANK_TOLERANCE < playback.next_visual_frame {
            return false;
        }
        let next = playback.next_visual_frame + PERIOD_60;
        playback.next_visual_frame = if next + PERIOD_60 <= now {
            now + PERIOD_60
        } else {
            next
        };
        true
    }

    /// Advances playback to the current time from inside `render` and asks for the next display
    /// frame. The 120 Hz timer alone beats against a 120 Hz display and drops 10–20% of frames;
    /// stepping once per frame callback keeps playback in lockstep with vsync. The timer still
    /// runs, so audio cues stay on time while the window isn't presenting frames. Only the 3D view
    /// animates every frame; without it the timer's repaints suffice and cost far less CPU.
    pub(super) fn advance_playback_frame(&mut self, window: &mut Window) {
        if self.playback.is_some() && self.panes.is_visible(PaneKind::Umiguri) {
            if let Some(playback) = &mut self.playback {
                playback.last_vsync = Some(Instant::now());
            }
            let due = self.consume_visual_frame_due();
            self.step_playback(due, true);
            if self.playback.is_some() {
                window.request_animation_frame();
            }
        }
    }

    /// Steps audio cues, the 3D view and the play line to now; returns whether to repaint.
    ///
    /// `on_frame` says a display frame callback drives this step, so the 3D view animates by the
    /// frame clock instead of the callback's own, jittery, arrival time.
    #[allow(
        clippy::too_many_lines,
        reason = "steps audio cues, 3D gameplay view, A-B loop, and timeline playhead"
    )]
    fn step_playback(&mut self, update_umiguri: bool, on_frame: bool) -> bool {
        let (metronome, high_performance) = (self.metronome, self.settings.play_high_performance);
        let umiguri_open = self.panes.is_visible(PaneKind::Umiguri);
        let game_fps = (self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData)
            .then_some(self.settings.umiguri.chunithm_fps);
        let music_progress = self.engine.as_ref().and_then(Engine::music_progress_ms);
        let (step, delta_time, visual_time, cue_at) = {
            let Some(playback) = &mut self.playback else {
                return false;
            };
            let now = Instant::now();
            playback.clock.follow_music(now, music_progress);
            let real = playback.clock.elapsed(now);
            let step = if real < playback.pre_roll_seconds {
                Step {
                    time: playback.start_seconds - playback.pre_roll_seconds + real,
                    ..Step::default()
                }
            } else {
                playback.session.advance_seconds(
                    real - playback.pre_roll_seconds,
                    metronome,
                    high_performance,
                )
            };
            // Audio cues above follow the real clock; the picture follows the frame clock.
            // Only the step that feeds the 3D view moves its time: while frames drive, the timer
            // still runs for the audio cues and must not pull the picture onto the real clock.
            let (delta_time, visual_time) = if update_umiguri {
                let shown = if playback.clock.is_held(now) {
                    // The picture stands still with the clock and starts again from here.
                    playback.frame_clock =
                        FrameClock::new_with_period(real, playback.frame_clock.period);
                    playback.game_clock = None;
                    real
                } else if on_frame {
                    let smooth = playback.frame_clock.tick(real);
                    let tolerance = if playback.game_clock.is_some() {
                        GameClock::LEAVE_TOLERANCE
                    } else {
                        GameClock::ENTER_TOLERANCE
                    };
                    match game_fps {
                        Some(fps) if playback.frame_clock.runs_at(fps.as_f64(), tolerance) => {
                            if let Some(clock) = &mut playback.game_clock {
                                clock.tick(real, fps)
                            } else {
                                playback.game_clock = Some(GameClock::new(smooth));
                                smooth
                            }
                        }
                        _ => {
                            playback.game_clock = None;
                            smooth
                        }
                    }
                } else {
                    real
                };
                // Monotonic `f64` clock free of 1ms / `f32` quantization jitter.
                let raw_visual = if shown < playback.pre_roll_seconds {
                    playback.start_seconds - playback.pre_roll_seconds + shown
                } else {
                    playback.start_seconds
                        + (shown - playback.pre_roll_seconds) * f64::from(playback.rate)
                };
                let visual_time = raw_visual.max(playback.time);
                let delta_time = if on_frame {
                    let denominator = if shown < playback.pre_roll_seconds {
                        1.0
                    } else {
                        f64::from(playback.rate)
                    };
                    (visual_time - playback.time) / denominator
                } else {
                    now.duration_since(playback.last_step).as_secs_f64()
                };
                playback.last_step = now;
                playback.time = visual_time;
                (delta_time, visual_time)
            } else {
                (0.0, playback.time)
            };
            // Each sound starts at the instant its cue fell due rather than at this step's: the
            // engine places it that far after the instant in its mix (`Clock::due`), one buffer
            // later, so the latency stays one buffer whatever the step timer's jitter.
            let rate = f64::from(playback.rate);
            let real_of = |time: f64| {
                if time < playback.start_seconds {
                    playback.pre_roll_seconds + time - playback.start_seconds
                } else {
                    playback.pre_roll_seconds + (time - playback.start_seconds) / rate
                }
            };
            let clock = playback.clock;
            let at = |time: f64, ahead: Duration| clock.instant_of(real_of(time), now, ahead);
            let cue_at = CueInstants {
                tap: at(step.tap_time, Duration::ZERO),
                metronome: at(step.metronome_time, Duration::ZERO),
                // The game view's frame may be shown a little ahead of the real clock.
                frame: at(visual_time, FRAME_LEAD),
            };
            (step, delta_time, visual_time, cue_at)
        };
        let use_chunithm = self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData;
        let volumes = volumes(&self.settings);
        if let Some(engine) = &self.engine {
            if step.tap && !umiguri_open {
                if use_chunithm {
                    let gain = volumes.tap
                        * engine.chunithm_playback_gain(SoundEffect::Tap);
                    engine.play_chunithm_sound_at(SoundEffect::Tap, gain, Some(cue_at.tap));
                } else {
                    engine.tap_at(Some(cue_at.tap));
                }
            }
            // The game view sounds the chart's own count-in clicks (`CLK_DEF`) in the first bar.
            let game_counts_in = umiguri_open
                && self.settings.umiguri.volume_guide > 0
                && self
                    .chart
                    .events
                    .c2s_clock_definition_ticks
                    .is_some_and(|ticks| ticks > 0)
                && self
                    .playback
                    .as_ref()
                    .is_some_and(|playback| playback.session.status().bar == 0);
            if step.metronome && !game_counts_in {
                if use_chunithm {
                    let gain = volumes.metronome
                        * engine.chunithm_playback_gain(SoundEffect::Metronome);
                    engine.play_chunithm_sound_at(SoundEffect::Metronome, gain, Some(cue_at.metronome));
                } else {
                    engine.metronome_at(Some(cue_at.metronome));
                }
            }
            if step.music {
                engine.play_music();
            }
        }
        if umiguri_open && update_umiguri {
            let sounds = self.step_umiguri(visual_time, delta_time);
            if !sounds.is_empty()
                && let Some(engine) = &mut self.engine
            {
                let master = volumes.tap;
                let u = &self.settings.umiguri;
                let mut played_mask = 0u64;
                for sound_event in sounds {
                    match sound_event {
                        SoundEvent::ResultBgmStart if use_chunithm => engine.play_result_music(),
                        SoundEvent::ResultBgmStop => engine.stop_result_music(),
                        _ => {}
                    }
                    let Some(sound) = GameSound::of(sound_event, u) else {
                        continue;
                    };
                    let bit = 1u64 << sound.effect.index();
                    if (played_mask & bit) != 0 {
                        continue;
                    }
                    played_mask |= bit;
                    let when = Some(cue_at.frame);
                    if use_chunithm {
                        let gain = master * engine.chunithm_playback_gain(sound.effect);
                        engine.play_chunithm_sound_at(sound.effect, gain, when);
                    } else if let Some(umiguri) = umiguri_sound(sound.effect) {
                        engine.play_umiguri_sound_at(umiguri, master * sound.setting_gain(), when);
                    }
                }
            }
        }
        if step.refresh || (umiguri_open && update_umiguri) {
            let tick_time = if umiguri_open && update_umiguri {
                visual_time
            } else {
                step.time
            };
            let tick = self.chart.events.tick_at_seconds(tick_time.max(0.0)).0;
            let changed = self.playback.as_mut().is_some_and(|playback| {
                let difference = playback.tick != tick;
                playback.tick = tick;
                difference
            });
            if changed || step.refresh {
                self.each_view(|this| this.follow(tick));
            }
        }
        if let (Some(a), Some(b)) = (self.loop_a, self.loop_b)
            && a < b
        {
            let b_seconds = self.chart.events.seconds_at(Tick(b.max(0)));
            if visual_time >= b_seconds {
                let a_tick = Tick(a.max(0));
                let a_seconds = self.chart.events.seconds_at(a_tick);
                let rate = self.playback.as_ref().map_or(1.0, |p| p.rate);
                let rules = Rules::for_chart(&self.chart, self.settings.force_fixed_judgment);
                let length = self.engine.as_ref().and_then(Engine::music_length);
                let mut schedule = Schedule::new(
                    &self.chart,
                    a_tick,
                    rules,
                    length.map(|length| Music { length }),
                );
                schedule.end = playback_end_seconds(&self.chart, a_tick, schedule.end, length);
                if let Some(engine) = &mut self.engine {
                    engine.stop_music();
                    if let Some(position) = schedule.music_position {
                        engine.prepare_music(position, rate);
                    }
                }
                let music_start = self
                    .engine
                    .as_ref()
                    .and_then(|engine| music_start(&schedule, engine, 0.0, rate));
                let now = Instant::now();
                let target_period = 1.0 / self.settings.umiguri.chunithm_fps.as_f64();
                if let Some(playback) = &mut self.playback {
                    playback.session = Session::new(
                        schedule,
                        rate,
                        self.chart.metadata.use_click && !self.chart.metadata.start_offset,
                    );
                    playback.clock = PlayClock::new(now, music_start, rate);
                    playback.game_clock = None;
                    playback.last_step = now;
                    playback.frame_clock = FrameClock::new_with_period(0.0, target_period);
                    playback.next_visual_frame = now;
                    playback.target_fps = self.settings.umiguri.chunithm_fps;
                    playback.start_seconds = a_seconds;
                    playback.pre_roll_seconds = 0.0;
                    playback.time = a_seconds;
                    playback.tick = a_tick.0;
                }
                self.sync_umiguri_seek(a_seconds);
                self.each_view(|this| this.follow(a_tick.0));
                return true;
            }
        }
        if step.finished {
            self.stop_playback();
            // Notification 7.
            self.each_view(|this| this.keep_in_view(this.cursor));
        }
        step.refresh || step.status_changed || step.finished || umiguri_open
    }

    /// Scrolls with the play line (notification 3): with Fix Cursor to Bottom on, the line
    /// stays half a margin above the bottom; otherwise the view jumps when the line nears an
    /// edge.
    fn follow(&mut self, tick: i32) {
        let margin = bottom_margin(self.zoom);
        if self.fix_cursor {
            self.scroll_to(tick - margin / 2);
        } else {
            self.keep_in_view(tick);
        }
    }

    /// Scrolls to show `tick` a margin above the bottom when it is near an edge of the view.
    fn keep_in_view(&mut self, tick: i32) {
        let layout = self.layout();
        if let Some(scroll) = scroll_keeping(
            tick,
            (layout.bottom_tick, layout.top_tick()),
            bottom_margin(self.zoom),
        ) {
            self.scroll_to(scroll);
        }
    }

    /// Updates `PlayVolumeBGM` (`0..=10`) and pushes the new volumes to the audio engine live.
    pub(super) fn set_bgm_volume(&mut self, volume: i32) {
        self.settings.play_volume_bgm = volume_position(volume);
        self.apply_volumes();
    }

    /// Sets `PlaybackRate`, the percentage Play > Play at Speed runs at (`FUN_1400ea200`).
    /// The value is kept within the control's range, since that is the only way it is set.
    pub(super) fn set_playback_rate(&mut self, rate: i32) {
        self.settings.playback_rate = rate.clamp(SPEED_RANGE.0, SPEED_RANGE.1);
    }

    /// Applies the current BGM, note SE, metronome and CHUNITHM AISAC mix settings to the open audio engine.
    pub(super) fn apply_volumes(&mut self) {
        let volumes = volumes(&self.settings);
        let mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        if let Some(engine) = &mut self.engine {
            engine.set_volumes(volumes);
            engine.set_chunithm_mix(mix_settings);
        }
    }

    /// Plays a one-shot preview of the selected CHUNITHM `Options_Tap_Inst` Tap SE variant (`0..=9`).
    pub(super) fn preview_chunithm_tap_sound(&mut self, variant: u8, volume_tap: u8) {
        self.ensure_chunithm_sounds_now();
        let volumes = volumes(&self.settings);
        let mut mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        mix_settings.volume_tap = volume_tap;
        mix_settings.tap_sound_effect_kind = variant;
        let engine = self.engine.get_or_insert_with(|| Engine::open(volumes));
        engine.set_volumes(volumes);
        engine.set_chunithm_mix(mix_settings);
        engine.preview_chunithm_tap_sound(variant, volumes.tap);
    }

    /// Plays a one-shot preview of the hitsound (Note SE) at the current volume.
    /// In `ChunithmData` mode, previews directly from `chu.acb` with zero fallback.
    pub(super) fn preview_tap(&mut self) {
        let use_chunithm = self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData;
        if use_chunithm {
            self.ensure_chunithm_sounds_now();
        }
        let volumes = volumes(&self.settings);
        let tap_variant = self.settings.umiguri.tap_sound_effect_kind;
        let mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        let engine = self.engine.get_or_insert_with(|| Engine::open(volumes));
        engine.set_volumes(volumes);
        engine.set_chunithm_mix(mix_settings);
        if use_chunithm {
            engine.preview_chunithm_tap_sound(tap_variant, volumes.tap);
        } else {
            engine.preview_tap();
        }
    }

    /// Plays a one-shot preview of the metronome sound at the current volume.
    /// In `ChunithmData` mode, previews `CHU_SE_COUNT` directly from `chu.acb` with zero fallback.
    pub(super) fn preview_metronome(&mut self) {
        let use_chunithm = self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData;
        if use_chunithm {
            self.ensure_chunithm_sounds_now();
        }
        let volumes = volumes(&self.settings);
        let mix_settings = chunithm_mix_settings(&self.settings.umiguri);
        let engine = self.engine.get_or_insert_with(|| Engine::open(volumes));
        engine.set_volumes(volumes);
        engine.set_chunithm_mix(mix_settings);
        if use_chunithm {
            engine.preview_chunithm_sound(SoundEffect::Metronome, volumes.metronome);
        } else {
            engine.preview_metronome();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use std::time::{Duration, Instant};

    use super::{
        FrameClock, GameClock, MAX_PLAYBACK_GAIN, MusicSync, PlayClock, SPEED_DEFAULT,
        resolve_music_path, scroll_keeping, speed_position, volumes,
    };
    use crate::settings::Settings;

    #[test]
    fn the_speed_control_shows_the_middle_for_a_rate_outside_its_range() {
        assert_eq!(speed_position(0), SPEED_DEFAULT);
        assert_eq!(speed_position(50), 50);
        assert_eq!(speed_position(151), SPEED_DEFAULT);
    }

    fn after(start: Instant, seconds: f64) -> Instant {
        start + Duration::from_secs_f64(seconds)
    }

    #[test]
    fn the_clock_waits_for_the_music_and_starts_from_its_position() {
        let start = Instant::now();
        let mut clock = PlayClock::new(start, Some(2.0), 1.0);
        clock.follow_music(after(start, 1.0), Some(0));
        assert!((clock.elapsed(after(start, 1.0)) - 1.0).abs() < 1e-9);
        assert!(!clock.is_held(after(start, 1.0)));
        // The music is due at 2 s but the output needs another 300 ms to start.
        clock.follow_music(after(start, 2.3), Some(0));
        assert!(clock.is_held(after(start, 2.3)));
        assert!(
            (2.0..2.000_001).contains(&clock.elapsed(after(start, 2.3))),
            "the cue must be reached"
        );
        clock.follow_music(after(start, 2.31), Some(12));
        assert_eq!(clock.sync, MusicSync::Locked);
        assert!((clock.elapsed(after(start, 2.31)) - 2.012).abs() < 1e-9);
        // From here it runs on elapsed time; later positions do not move it.
        clock.follow_music(after(start, 3.31), Some(5));
        assert!((clock.elapsed(after(start, 3.31)) - 3.012).abs() < 1e-9);
    }

    #[test]
    fn the_music_position_counts_at_the_playback_rate() {
        let start = Instant::now();
        let mut clock = PlayClock::new(start, Some(1.0), 0.5);
        clock.follow_music(after(start, 1.2), Some(100));
        assert!((clock.elapsed(after(start, 1.2)) - 1.2).abs() < 1e-9);
    }

    #[test]
    fn a_resumed_clock_waits_for_the_music_to_move_again() {
        let start = Instant::now();
        let mut clock = PlayClock::new(start, Some(0.0), 1.0);
        clock.follow_music(start, Some(10));
        clock.pause(after(start, 1.0));
        assert!((clock.elapsed(after(start, 1.0)) - 1.01).abs() < 1e-9);
        clock.resume(after(start, 9.0), Some(1_015));
        clock.follow_music(after(start, 9.1), Some(1_015));
        assert!((clock.elapsed(after(start, 9.1)) - 1.01).abs() < 1e-9);
        clock.follow_music(after(start, 9.2), Some(1_020));
        assert!((clock.elapsed(after(start, 9.2)) - 1.02).abs() < 1e-9);
        // Once the music has ended there is nothing to wait for.
        clock.pause(after(start, 9.2));
        clock.resume(after(start, 10.0), None);
        assert_eq!(clock.sync, MusicSync::Free);
        assert!((clock.elapsed(after(start, 11.0)) - 2.02).abs() < 1e-9);
    }

    #[test]
    fn a_clock_whose_music_goes_away_runs_on_from_where_it_stood() {
        let start = Instant::now();
        let mut clock = PlayClock::new(start, Some(1.0), 1.0);
        clock.follow_music(after(start, 5.0), None);
        assert!((clock.elapsed(after(start, 6.0)) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_game_clock_steps_by_whole_frames_and_catches_up_after_drops() {
        use lumina_play_settings::ChunithmFps::{Fps60, Fps120};
        for (fps, rate, step) in [(Fps60, 60.0, 1.0), (Fps120, 120.0, 0.5)] {
            let mut clock = GameClock::new(0.0);
            for frame in 1..=6_000 {
                let before = clock.frames;
                let real = f64::from(frame) / rate;
                clock.tick(real, fps);
                assert!(
                    (clock.frames - before - step).abs() < 0.011,
                    "{fps:?} frame {frame}"
                );
                assert!(
                    (clock.frames - real * 60.0).abs() < 0.2,
                    "{fps:?} frame {frame}"
                );
            }
            // A 200 ms stall is made up within a few frames.
            let mut real = 6_000.0 / rate + 0.2;
            for _ in 0..5 {
                real += 1.0 / rate;
                clock.tick(real, fps);
            }
            assert!(
                (clock.frames - real * 60.0).abs() < 1.1,
                "{fps:?}: {} vs {}",
                clock.frames,
                real * 60.0
            );
        }
    }

    #[test]
    fn the_view_scrolls_only_when_the_tick_nears_an_edge() {
        assert_eq!(scroll_keeping(1000, (0, 3840), 480), None);
        assert_eq!(scroll_keeping(3500, (0, 3840), 480), Some(3020));
        assert_eq!(scroll_keeping(100, (0, 3840), 480), Some(-380));
    }

    #[test]
    fn playback_volumes_respect_quieter_ceiling_and_clamp() {
        let defaults = volumes(&Settings::default());
        assert!((defaults.music - MAX_PLAYBACK_GAIN).abs() < 1e-6);
        assert!((defaults.tap - MAX_PLAYBACK_GAIN).abs() < 1e-6);
        assert!((defaults.metronome - MAX_PLAYBACK_GAIN).abs() < 1e-6);

        let custom = volumes(&Settings {
            play_volume_bgm: 5,
            play_volume_note: 0,
            play_volume_met: 99,
            ..Settings::default()
        });
        assert!((custom.music - MAX_PLAYBACK_GAIN * 0.5).abs() < 1e-6);
        assert_eq!(custom.tap, 0.0);
        assert!((custom.metronome - MAX_PLAYBACK_GAIN).abs() < 1e-6);
    }

    #[test]
    fn resolve_music_path_accepts_absolute_paths_without_a_saved_chart() {
        assert_eq!(
            resolve_music_path(None, "/music/song.flac"),
            Some(Path::new("/music/song.flac").to_path_buf())
        );
        assert_eq!(resolve_music_path(None, "song.flac"), None);
        assert_eq!(
            resolve_music_path(Some(Path::new("/charts/a.mgxc")), "song.flac"),
            Some(Path::new("/charts/song.flac").to_path_buf())
        );
    }

    #[test]
    fn playback_does_not_stop_prematurely_on_short_or_air_crush_only_chart() {
        use lumina_playback::{Music, Schedule, Session};
        use chunithm_charting::combo::Rules;
        use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};

        use super::playback_end_seconds;

        // Chart with only an unjudged AIR-CRUSH trace at measure 2 (tick 1920..2400).
        // `Schedule::new` alone gives `end = 1.0s` (half a measure at 120 BPM) because unjudged
        // AIR-CRUSH notes emit no tap/combo cues.
        let mut chart = Chart::new_default();
        let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(1920), 6, 2);
        crush.children.push(Note::new(
            NoteKind::AirCrush,
            LongAttribute::End,
            Tick(2400),
            8,
            2,
        ));
        chart.notes.push(crush);

        // Without music loaded, playback continues smoothly past measure 1 & 2 until stopped.
        let mut schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        schedule.end = playback_end_seconds(&chart, Tick(0), schedule.end, None);
        let mut session = Session::new(schedule, 1.0, false);
        assert!(
            !session.advance(1_000, false, true).finished,
            "must not stop after half a measure"
        );
        assert!(
            !session.advance(5_000, false, true).finished,
            "must keep playing through & past measure 2"
        );
        assert!(!session.advance(30_000, false, true).finished);

        // With short 2.0s audio loaded, playback still covers the AIR-CRUSH at 2.5s + tail.
        let mut schedule_audio =
            Schedule::new(&chart, Tick(0), Rules::Current, Some(Music { length: 2.0 }));
        schedule_audio.end = playback_end_seconds(&chart, Tick(0), schedule_audio.end, Some(2.0));
        assert!(schedule_audio.end >= 6.5);
    }
    /// Frame callbacks alternately late and early, as measured on a 120 Hz display, must not
    /// show in the animation time: every step stays within a small fraction of a refresh period.
    #[test]
    fn frame_clock_evens_out_callback_jitter() {
        let period = 1.0 / 120.0;
        let mut clock = FrameClock::new(0.0);
        let mut previous = 0.0;
        let mut worst: f64 = 0.0;
        for frame in 1..=600 {
            // Every eighth callback comes 5 ms late; the one after it is on time again.
            let late = if frame % 8 == 0 { 0.005 } else { 0.0 };
            let real = f64::from(frame) * period + late;
            let time = clock.tick(real);
            if frame > 120 {
                worst = worst.max((time - previous - period).abs());
                assert!(
                    (real - time).abs() < period,
                    "the clock strays from the real one at frame {frame}"
                );
            }
            previous = time;
        }
        assert!(worst < period * 0.05, "steps vary by {worst} s");
    }

    #[test]
    fn paused_cursor_tick_retains_current_position_and_clamps_preroll() {
        use chunithm_charting::model::{Chart, Tick};

        use super::paused_cursor_tick;

        // Default chart is 120 BPM (2 beats/sec = 960 ticks/sec).
        let chart = Chart::new_default();
        assert_eq!(paused_cursor_tick(&chart, -2.5), 0);
        assert_eq!(paused_cursor_tick(&chart, 0.0), 0);
        assert_eq!(paused_cursor_tick(&chart, 2.0), 1920);
        let paused = paused_cursor_tick(&chart, 12.5);
        assert_eq!(paused, 12_000);
        assert!((chart.events.seconds_at(Tick(paused)) - 12.5).abs() < 1e-3);
    }

    /// A frame that misses a refresh is shown one period later than usual, so the clock must
    /// step two periods there and carry on evenly, not lag and creep back.
    #[test]
    fn frame_clock_steps_over_a_dropped_frame() {
        let period = 1.0 / 120.0;
        let mut clock = FrameClock::new(0.0);
        let mut real = 0.0;
        let mut previous = 0.0;
        for frame in 1..=400 {
            let dropped = frame == 300;
            real += if dropped { period * 2.0 } else { period };
            let time = clock.tick(real);
            if frame > 120 {
                let expected = if dropped { period * 2.0 } else { period };
                assert!(
                    (time - previous - expected).abs() < period * 0.05,
                    "uneven step at frame {frame}"
                );
                assert!(
                    (real - time).abs() < period * 0.1,
                    "the clock trails the real one at frame {frame}"
                );
            }
            previous = time;
        }
    }

    #[test]
    fn frame_clock_learns_the_refresh_rate_and_restarts_after_a_gap() {
        let period = 1.0 / 60.0;
        let mut clock = FrameClock::new(0.0);
        let mut real = 0.0;
        for _ in 0..600 {
            real += period;
            clock.tick(real);
        }
        assert!((clock.period - period).abs() < period * 0.01);
        assert!((clock.time - real).abs() < period * 0.1);
        real += 2.0;
        assert!((clock.tick(real) - real).abs() < f64::EPSILON);
    }
}
