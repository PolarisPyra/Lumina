//! Playing the chart: Play > Play from Cursor Position, Play from Start, Play at the set speed,
//! Metronome and Fix Cursor to Bottom (`FUN_1400e1640`, `FUN_1400d18f0`, `FUN_1400d1a40`).
//!
//! The clock, the cues and the sounds are `margrete-audio`'s. This module starts and stops
//! them, drives the clock from a timer as Margrete's 16 ms multimedia timer does, and acts on
//! what the view hears from the player (`FUN_1400dce10`): the view follows the play position
//! (notification 3), the status bar shows the bar, the tempo and the combo (5), and the view
//! scrolls back to the cursor when playback is stopped (6) or ends (7). Every view of the chart
//! hears it (`FUN_1400eb150`), so in a split window both views follow, each with its own zoom.

// Rust guideline compliant 2026-10-09

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{Context, Task, Window};
use margrete_audio::{Engine, Music, Schedule, Session, Volumes};
use margrete_edit::combo::Rules;
use margrete_model::{Chart, Note, Tick};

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
        Self { period, time: real, last_real: real, primed: false }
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
        self.period = (self.period + (interval - self.period) * FRAME_PERIOD_GAIN).clamp(shortest, longest);
        self.time += self.period;
        let error = real - self.time;
        if error.abs() > self.period * FRAME_SNAP_PERIODS {
            self.time = real;
        } else {
            self.time += error * FRAME_PULL_GAIN;
        }
        self.time
    }
}

/// A playback in progress.
#[derive(Debug)]
pub(super) struct Playback {
    session: Session,
    started: Instant,
    last_step: Instant,
    /// Smooths the time the 3D view animates by while display frames drive the playback.
    frame_clock: FrameClock,
    /// Most recent vsync-driven `advance_playback_frame` call, so the 120 Hz timer avoids
    /// redundant off-vsync repaints and double `step_umiguri` updates while the window presents.
    last_vsync: Option<Instant>,
    /// Playback start time in seconds (for sub-millisecond 120 FPS visual interpolation).
    start_secs: f64,
    /// Pre-chart intro lead-in duration (seconds) before `start_secs` and audio begin (used for
    /// CHUNITHM's State 1 skill cut-in and State 2 `L_Playing_start` track banner on start-of-chart
    /// playback).
    pre_roll_secs: f64,
    /// Playback speed multiplier (`1.0` for normal speed).
    rate: f32,
    /// Current playback time in seconds (sub-ms precision for smooth 120 FPS rendering).
    time: f64,
    /// The tick the view shows the play line at (`DAT_1404067f0`, view state `+0x2c`).
    tick: i32,
    /// `PlayHighResTimer`: whether the clock is read in full precision. Off, Margrete reads the
    /// regular multimedia timer, which only ticks every 15.6 ms.
    high_res: bool,
    /// Reads the clock; dropping it stops the timer.
    _timer: Task<()>,
}

impl Playback {
    /// Live monotonic playback time in `f64` seconds (independent of timer tick quantization),
    /// or the time of the last tick of the regular multimedia timer.
    pub(super) fn current_secs(&self) -> f64 {
        let active_elapsed = (self.started.elapsed().as_secs_f64() - self.pre_roll_secs).max(0.0);
        let exact = self.start_secs + active_elapsed * f64::from(self.rate);
        if self.high_res { exact } else { (exact / TIMER_STEP).floor() * TIMER_STEP }
    }

    /// The speed the playback runs at, as a percentage of the normal speed.
    pub(super) fn rate_percent(&self) -> i32 {
        #[expect(clippy::cast_possible_truncation, reason = "the rate is between 0.5 and 1.5")]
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
    #[expect(clippy::cast_precision_loss, reason = "the preferences go from 0 to 10")]
    let volume = |value: i32| (value.clamp(VOLUME_RANGE.0, VOLUME_RANGE.1) as f32 / FULL_VOLUME) * MAX_PLAYBACK_GAIN;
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
    chart_path.and_then(Path::parent).map(|dir| dir.join(path))
}

/// Where the play speed control shows `playback_rate`: at it when it is in the control's range,
/// else in the middle, where the control is set when it is made.
pub(super) fn speed_position(playback_rate: i32) -> i32 {
    if (SPEED_RANGE.0..=SPEED_RANGE.1).contains(&playback_rate) { playback_rate } else { SPEED_DEFAULT }
}

/// Extra tail after the last note (in seconds) when playing with audio loaded, giving the full
/// CHUNITHM celebration + result screen sequence time to play out without cutting off early.
const NOTE_TAIL_SECS: f64 = 14.0;

/// Highest tick reached by any note or child note (including unjudged `AIR-CRUSH` traces).
fn last_note_tick(notes: &[Note]) -> i32 {
    notes.iter().map(|n| n.tick.0.max(last_note_tick(&n.children))).max().unwrap_or(0)
}

/// Computes the playback end time in seconds so playback never stops prematurely after half a
/// measure on empty charts, short preset-only charts, or charts with unjudged `AIR-CRUSH` traces.
///
/// - Without music loaded, playback runs until the user presses Space / Stop (`f64::INFINITY`).
/// - With music loaded, playback runs at least through the full audio duration and all notes
///   (including `AIR-CRUSH` traces) plus [`NOTE_TAIL_SECS`], and never ends immediately if started
///   at or past the end of the audio.
fn playback_end_secs(chart: &Chart, start: Tick, schedule_end: f64, music_length: Option<f64>) -> f64 {
    let Some(audio_len) = music_length else { return f64::INFINITY };
    let last_note_secs = chart.events.seconds_at(Tick(last_note_tick(&chart.notes).max(0)));
    let start_secs = chart.events.seconds_at(Tick(start.0.max(0)));
    let end = schedule_end.max(audio_len).max(last_note_secs + NOTE_TAIL_SECS);
    if start_secs >= end { f64::INFINITY } else { end }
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

    /// Current playback time in seconds while playing, else the cursor's time in seconds.
    pub(super) fn playback_seconds(&self) -> f64 {
        self.playback
            .as_ref()
            .map_or_else(|| self.chart.events.seconds_at(Tick(self.cursor.max(0))), Playback::current_secs)
    }

    /// The tick of the play line while playing, else `cursor`: every view of the chart shows
    /// the play line (`FUN_1400eb150`).
    pub(super) fn line_tick_at(&self, cursor: i32) -> i32 {
        self.playback.as_ref().map_or(cursor, |playback| playback.tick)
    }

    /// One of the play commands (`FUN_1400e1640`).
    ///
    /// Play from Cursor Position and Play at Speed stop a playback in progress. Otherwise a
    /// chart that was never saved first gets the notice that its music cannot play, unless it
    /// was told not to show again; playback starts once the notice is closed.
    pub(super) fn play(&mut self, from: PlayFrom, cx: &mut Context<Self>) {
        if from != PlayFrom::Start && self.playing() {
            self.stop_playback();
            self.each_view(|this| this.keep_in_view(this.cursor));
            return;
        }
        if self.path.is_none() && self.music_path().is_none() && !self.settings.hide_unsaved_notice {
            self.notice = Some(from);
            return;
        }
        self.start_playback(from, cx);
    }

    /// The music file (`FUN_14000a5a0`): an absolute `bgm_file` directly, or a relative one
    /// next to the chart's file.
    pub(super) fn music_path(&self) -> Option<PathBuf> {
        resolve_music_path(self.path.as_deref(), &self.chart.meta.bgm_file)
    }

    pub(super) fn prewarm_audio(&mut self, cx: &mut Context<Self>) {
        if self.engine.is_some() {
            self.ensure_chunithm_se(cx);
            return;
        }
        let vols = volumes(&self.settings);
        let chu_dir = (self.settings.umiguri.skin_mode == umiguri::SkinMode::ChunithmData
            && !self.settings.umiguri.chunithm_data_dir.is_empty())
        .then(|| PathBuf::from(&self.settings.umiguri.chunithm_data_dir));
        let task = cx.background_executor().spawn(async move {
            let mut engine = Engine::open(vols);
            if let Some(dir) = chu_dir
                && let Some(bank) = margrete_audio::ChunithmSeBank::load(&dir)
            {
                engine.install_chunithm_se(bank);
            }
            engine
        });
        cx.spawn(async move |this, cx| {
            let engine = task.await;
            let _ = this.update(cx, |this, _| {
                if this.engine.is_none() {
                    this.engine = Some(engine);
                }
            });
        })
        .detach();
    }

    pub(super) fn ensure_chunithm_se(&mut self, cx: &mut Context<Self>) {
        if self.settings.umiguri.skin_mode != umiguri::SkinMode::ChunithmData
            || self.settings.umiguri.chunithm_data_dir.is_empty()
        {
            return;
        }
        let dir = PathBuf::from(&self.settings.umiguri.chunithm_data_dir);
        if self.engine.as_ref().is_some_and(|e| e.has_chunithm_se_for(&dir)) {
            return;
        }
        let task = cx.background_executor().spawn(async move { margrete_audio::ChunithmSeBank::load(&dir) });
        cx.spawn(async move |this, cx| {
            if let Some(bank) = task.await {
                let _ = this.update(cx, |this, _| {
                    if let Some(engine) = &mut this.engine {
                        engine.install_chunithm_se(bank);
                    }
                });
            }
        })
        .detach();
    }

    /// Starts playing (`FUN_1400d18f0`, `FUN_14000a830`); Play from Start first stops a
    /// playback in progress.
    ///
    /// The sound output is opened on the first playback. Margrete opens BASS as it starts;
    /// the port waits so that a window that never plays does not hold the device.
    pub(super) fn start_playback(&mut self, from: PlayFrom, cx: &mut Context<Self>) {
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
        let settings = &self.settings;
        let engine = self.engine.get_or_insert_with(|| Engine::open(volumes(settings)));
        let length = engine.load_music(music.as_deref());
        let rules = Rules::for_chart(&self.chart, settings.force_fixed_judgment);
        let mut schedule = Schedule::new(&self.chart, Tick(start), rules, length.map(|length| Music { length }));
        schedule.end = playback_end_secs(&self.chart, Tick(start), schedule.end, length);
        if let Some(position) = schedule.music_position {
            engine.prepare_music(position, rate);
        }
        let meta = &self.chart.meta;
        let session = Session::new(schedule, rate, meta.use_click && !meta.start_offset);
        let timer = Self::every(TIMER_INTERVAL, cx, Self::advance_playback);
        let now = Instant::now();
        let start_secs = self.chart.events.seconds_at(Tick(start.max(0)));
        let pre_roll_secs = if start == 0
            && self.panes.is_visible(PaneKind::Umiguri)
            && self.loop_a.is_none()
        {
            umiguri::pre_chart_intro_secs(&self.settings.umiguri)
        } else {
            0.0
        };
        let initial_visual_time = start_secs - pre_roll_secs;
        let target_period = 1.0 / self.settings.umiguri.chunithm_fps.as_f64();
        self.playback = Some(Playback {
            session,
            started: now,
            last_step: now,
            frame_clock: FrameClock::new_with_period(0.0, target_period),
            last_vsync: None,
            start_secs,
            pre_roll_secs,
            rate,
            time: initial_visual_time,
            tick: start,
            high_res: self.settings.play_high_res_timer,
            _timer: timer,
        });
        self.sync_umiguri_seek(initial_visual_time);
        self.ensure_chunithm_se(cx);
        self.prewarm_chunithm_chart_assets(cx);
    }

    fn prewarm_chunithm_chart_assets(&self, cx: &mut Context<Self>) {
        if self.settings.umiguri.skin_mode != umiguri::SkinMode::ChunithmData
            || self.settings.umiguri.chunithm_data_dir.is_empty()
        {
            return;
        }
        let dir = self.settings.umiguri.chunithm_data_dir.clone();
        let plan = {
            let pane = self.panes.umiguri.borrow();
            umiguri::chunithm_fs::collect_chart_prewarm_plan(&pane.compiled)
        };
        cx.background_executor()
            .spawn(async move {
                if let Some(pack) = umiguri::chunithm_fs::get_or_load_pack(&dir) {
                    pack.prewarm_plan(&plan);
                }
            })
            .detach();
    }

    /// Stops the playback in progress, if any (`FUN_1400d1a40`, notification 2).
    pub(super) fn stop_playback(&mut self) {
        if self.playback.take().is_some()
            && let Some(engine) = &mut self.engine
        {
            engine.stop_music();
        }
        let cursor_secs = self.chart.events.seconds_at(Tick(self.cursor.max(0)));
        self.sync_umiguri_seek(cursor_secs);
    }

    /// A tick of the timer (`FUN_14000b470`).
    fn advance_playback(&mut self, cx: &mut Context<Self>) {
        let vsync_driving = self.panes.is_visible(PaneKind::Umiguri)
            && self
                .playback
                .as_ref()
                .and_then(|p| p.last_vsync)
                .is_some_and(|t| t.elapsed() < Duration::from_millis(60));
        let due_for_fps = self.visual_frame_due();
        let repaint = self.step_playback(!vsync_driving && due_for_fps, false);
        if repaint && (!vsync_driving || self.playback.is_none()) {
            cx.notify();
        }
    }

    /// Returns whether enough wall-clock time has elapsed for the configured CHUNITHM frame rate
    /// (`60 FPS` vs `120 FPS`). Uses a 15 ms threshold in 60 FPS mode so 60 Hz displays never drop
    /// a vblank while 120 Hz displays cleanly present every second vblank.
    fn visual_frame_due(&self) -> bool {
        if self.settings.umiguri.chunithm_fps != umiguri::ChunithmFps::Fps60 {
            return true;
        }
        self.playback
            .as_ref()
            .is_none_or(|p| p.last_step.elapsed() >= Duration::from_millis(15))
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
            let due = self.visual_frame_due();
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
    #[allow(clippy::too_many_lines, reason = "steps audio cues, 3D gameplay view, A-B loop, and timeline playhead")]
    fn step_playback(&mut self, update_umiguri: bool, on_frame: bool) -> bool {
        let (metronome, high_performance) = (self.metronome, self.settings.play_high_performance);
        let umiguri_open = self.panes.is_visible(PaneKind::Umiguri);
        let (step, dt, visual_time) = {
            let Some(playback) = &mut self.playback else { return false };
            let now = Instant::now();
            let elapsed_dur = now.duration_since(playback.started);
            let real = elapsed_dur.as_secs_f64();
            let step = if real < playback.pre_roll_secs {
                margrete_audio::Step {
                    time: playback.start_secs - playback.pre_roll_secs + real,
                    ..margrete_audio::Step::default()
                }
            } else {
                let active_ms = ((real - playback.pre_roll_secs) * 1000.0).floor().max(0.0) as u128;
                let elapsed = i64::try_from(active_ms).unwrap_or(i64::MAX);
                playback.session.advance(elapsed, metronome, high_performance)
            };
            // Audio cues above follow the real clock; the picture follows the frame clock.
            // Only the step that feeds the 3D view moves its time: while frames drive, the timer
            // still runs for the audio cues and must not pull the picture onto the real clock.
            let (dt, visual_time) = if update_umiguri {
                let shown = if on_frame { playback.frame_clock.tick(real) } else { real };
                // Monotonic `f64` clock free of 1ms / `f32` quantization jitter.
                let raw_visual = if shown < playback.pre_roll_secs {
                    playback.start_secs - playback.pre_roll_secs + shown
                } else {
                    playback.start_secs + (shown - playback.pre_roll_secs) * f64::from(playback.rate)
                };
                let visual_time = raw_visual.max(playback.time);
                let dt = if on_frame {
                    let denom = if shown < playback.pre_roll_secs { 1.0 } else { f64::from(playback.rate) };
                    (visual_time - playback.time) / denom
                } else {
                    now.duration_since(playback.last_step).as_secs_f64()
                };
                playback.last_step = now;
                playback.time = visual_time;
                (dt, visual_time)
            } else {
                (0.0, playback.time)
            };
            (step, dt, visual_time)
        };
        if let Some(engine) = &self.engine {
            if step.tap && !umiguri_open {
                engine.tap();
            }
            if step.metronome {
                engine.metronome_beat(step.metronome_accent);
            }
            if step.music {
                engine.play_music();
            }
        }
        if umiguri_open && update_umiguri {
            let sounds = self.step_umiguri(visual_time, dt);
            if !sounds.is_empty()
                && let Some(engine) = &self.engine
            {
                let master = volumes(&self.settings).tap;
                let u = &self.settings.umiguri;
                let use_chunithm = u.skin_mode == umiguri::SkinMode::ChunithmData;
                let mut played_mask = 0u32;
                for ev in sounds {
                    let (kind, vol) = match ev {
                        umiguri::SoundEvent::Guide | umiguri::SoundEvent::JudgeAlert => {
                            (margrete_audio::UmiguriSe::Guide, u.vol_guide)
                        }
                        umiguri::SoundEvent::Tap => (margrete_audio::UmiguriSe::Tap, u.vol_tap),
                        umiguri::SoundEvent::ExTap => (margrete_audio::UmiguriSe::ExTap, u.vol_extap),
                        umiguri::SoundEvent::Flick => (margrete_audio::UmiguriSe::Flick, u.vol_flick),
                        umiguri::SoundEvent::SlideStep => (margrete_audio::UmiguriSe::SlideStep, u.vol_slide),
                        umiguri::SoundEvent::AirUp => (margrete_audio::UmiguriSe::Air, u.vol_air),
                        umiguri::SoundEvent::AirDown => (margrete_audio::UmiguriSe::AirDown, u.vol_air),
                        umiguri::SoundEvent::AirHold => (margrete_audio::UmiguriSe::AirHold, u.vol_air),
                        umiguri::SoundEvent::AirAction => (margrete_audio::UmiguriSe::AirAction, u.vol_air),
                        umiguri::SoundEvent::AirCrush => (margrete_audio::UmiguriSe::AirCrush, u.vol_air),
                        umiguri::SoundEvent::Attack => (margrete_audio::UmiguriSe::Attack, u.vol_tap),
                        umiguri::SoundEvent::Miss => (margrete_audio::UmiguriSe::Miss, u.vol_tap),
                        umiguri::SoundEvent::Damage => (margrete_audio::UmiguriSe::Damage, u.vol_tap),
                    };
                    let bit = 1u32 << kind.index();
                    if (played_mask & bit) != 0 {
                        continue;
                    }
                    played_mask |= bit;
                    let gain = master * (f32::from(vol) / 10.0);
                    if !use_chunithm || !engine.play_chunithm_se(kind, gain) {
                        engine.play_umiguri_se(kind, gain);
                    }
                }
            }
        }
        if step.refresh || (umiguri_open && update_umiguri) {
            let tick_time = if umiguri_open && update_umiguri { visual_time } else { step.time };
            let tick = self.chart.events.tick_at_seconds(tick_time.max(0.0)).0;
            let changed = self.playback.as_mut().is_some_and(|playback| {
                let diff = playback.tick != tick;
                playback.tick = tick;
                diff
            });
            if changed || step.refresh {
                self.each_view(|this| this.follow(tick));
            }
        }
        if let (Some(a), Some(b)) = (self.loop_a, self.loop_b)
            && a < b
        {
            let b_secs = self.chart.events.seconds_at(Tick(b.max(0)));
            if visual_time >= b_secs {
                let a_tick = Tick(a.max(0));
                let a_secs = self.chart.events.seconds_at(a_tick);
                let rate = self.playback.as_ref().map_or(1.0, |p| p.rate);
                let rules = Rules::for_chart(&self.chart, self.settings.force_fixed_judgment);
                let length = self.engine.as_ref().and_then(Engine::music_length);
                let mut schedule = Schedule::new(&self.chart, a_tick, rules, length.map(|length| Music { length }));
                schedule.end = playback_end_secs(&self.chart, a_tick, schedule.end, length);
                if let Some(engine) = &mut self.engine {
                    engine.stop_music();
                    if let Some(position) = schedule.music_position {
                        engine.prepare_music(position, rate);
                    }
                }
                let now = Instant::now();
                if let Some(playback) = &mut self.playback {
                    playback.session = Session::new(schedule, rate, self.chart.meta.use_click && !self.chart.meta.start_offset);
                    playback.started = now;
                    playback.last_step = now;
                    playback.frame_clock = FrameClock::new(0.0);
                    playback.start_secs = a_secs;
                    playback.pre_roll_secs = 0.0;
                    playback.time = a_secs;
                    playback.tick = a_tick.0;
                }
                self.sync_umiguri_seek(a_secs);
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
        if let Some(scroll) = scroll_keeping(tick, (layout.bottom_tick, layout.top_tick()), bottom_margin(self.zoom)) {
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

    /// Applies the current BGM, note SE and metronome volume settings to the open audio engine.
    pub(super) fn apply_volumes(&mut self) {
        let vols = volumes(&self.settings);
        if let Some(engine) = &mut self.engine {
            engine.set_volumes(vols);
        }
    }

    /// Plays a one-shot preview of the hitsound (Note SE) at the current volume.
    pub(super) fn preview_tap(&mut self) {
        let vols = volumes(&self.settings);
        let engine = self.engine.get_or_insert_with(|| Engine::open(vols));
        engine.set_volumes(vols);
        engine.tap();
    }

    /// Plays a one-shot preview of the metronome sound at the current volume.
    pub(super) fn preview_metronome(&mut self) {
        let vols = volumes(&self.settings);
        let engine = self.engine.get_or_insert_with(|| Engine::open(vols));
        engine.set_volumes(vols);
        engine.metronome_beat(true);
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        FrameClock, MAX_PLAYBACK_GAIN, SPEED_DEFAULT, resolve_music_path, scroll_keeping, speed_position, volumes,
    };
    use crate::settings::Settings;

    #[test]
    fn the_speed_control_shows_the_middle_for_a_rate_outside_its_range() {
        assert_eq!(speed_position(0), SPEED_DEFAULT);
        assert_eq!(speed_position(50), 50);
        assert_eq!(speed_position(151), SPEED_DEFAULT);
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

        let custom =
            volumes(&Settings { play_volume_bgm: 5, play_volume_note: 0, play_volume_met: 99, ..Settings::default() });
        assert!((custom.music - MAX_PLAYBACK_GAIN * 0.5).abs() < 1e-6);
        assert_eq!(custom.tap, 0.0);
        assert!((custom.metronome - MAX_PLAYBACK_GAIN).abs() < 1e-6);
    }

    #[test]
    fn resolve_music_path_accepts_absolute_paths_without_a_saved_chart() {
        assert_eq!(resolve_music_path(None, "/music/song.flac"), Some(Path::new("/music/song.flac").to_path_buf()));
        assert_eq!(resolve_music_path(None, "song.flac"), None);
        assert_eq!(
            resolve_music_path(Some(Path::new("/charts/a.mgxc")), "song.flac"),
            Some(Path::new("/charts/song.flac").to_path_buf())
        );
    }

    #[test]
    fn playback_does_not_stop_prematurely_on_short_or_air_crush_only_chart() {
        use margrete_audio::{Music, Schedule, Session};
        use margrete_edit::combo::Rules;
        use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};

        use super::playback_end_secs;

        // Chart with only an unjudged AIR-CRUSH trace at measure 2 (tick 1920..2400).
        // `Schedule::new` alone gives `end = 1.0s` (half a measure at 120 BPM) because unjudged
        // AIR-CRUSH notes emit no tap/combo cues.
        let mut chart = Chart::new_default();
        let mut crush = Note::new(NoteKind::AirCrush, LongAttr::Begin, Tick(1920), 6, 2);
        crush.children.push(Note::new(NoteKind::AirCrush, LongAttr::End, Tick(2400), 8, 2));
        chart.notes.push(crush);

        // Without music loaded, playback continues smoothly past measure 1 & 2 until stopped.
        let mut sched = Schedule::new(&chart, Tick(0), Rules::Current, None);
        sched.end = playback_end_secs(&chart, Tick(0), sched.end, None);
        let mut session = Session::new(sched, 1.0, false);
        assert!(!session.advance(1_000, false, true).finished, "must not stop after half a measure");
        assert!(!session.advance(5_000, false, true).finished, "must keep playing through & past measure 2");
        assert!(!session.advance(30_000, false, true).finished);

        // With short 2.0s audio loaded, playback still covers the AIR-CRUSH at 2.5s + tail.
        let mut sched_audio = Schedule::new(&chart, Tick(0), Rules::Current, Some(Music { length: 2.0 }));
        sched_audio.end = playback_end_secs(&chart, Tick(0), sched_audio.end, Some(2.0));
        assert!(sched_audio.end >= 6.5);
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
                assert!((real - time).abs() < period, "the clock strays from the real one at frame {frame}");
            }
            previous = time;
        }
        assert!(worst < period * 0.05, "steps vary by {worst} s");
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
