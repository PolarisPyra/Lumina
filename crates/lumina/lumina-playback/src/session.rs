//! The clock of a playback and the cues it fires (`FUN_14000b470`, the 16 ms timer).
//!
//! A [`Session`] knows nothing of time itself: the caller passes the milliseconds since
//! playback started, and gets back what to sound and what changed.

// Rust guideline compliant 2026-10-09

use crate::schedule::{Action, Schedule};

/// Milliseconds in a second (`DAT_140398740`).
const MILLISECONDS: f64 = 1000.0;
/// How often the view is redrawn during playback with `PlayHighPerformance` on, in seconds
/// (`DAT_140398628`).
const REFRESH_INTERVAL: f64 = 0.03;

/// What the status bar shows during playback.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Status {
    /// The bar of the last beat, from 0.
    pub bar: i32,
    /// The beat of the last beat in its bar, from 0.
    pub beat: i32,
    /// The tempo.
    pub bpm: f64,
    /// The combo so far.
    pub combo: i32,
}

/// What one tick of the clock does.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate thing to do, as Margrete's timer has them"
)]
pub struct Step {
    /// The time of the chart, in seconds.
    pub time: f64,
    /// Play the tap sound once, however many taps came due.
    pub tap: bool,
    /// The chart time of the first tap that came due, in seconds: when the tap sound starts.
    pub tap_time: f64,
    /// Play the metronome.
    pub metronome: bool,
    /// The chart time of the first sounding beat that came due, in seconds.
    pub metronome_time: f64,
    /// Start the music.
    pub music: bool,
    /// The status changed (Margrete's notification 5).
    pub status_changed: bool,
    /// Redraw the view at the time (notification 3).
    pub refresh: bool,
    /// The end has been reached: playback stops (notifications 2 and 7).
    pub finished: bool,
}

/// A playback in progress.
#[derive(Debug, Clone)]
pub struct Session {
    schedule: Schedule,
    /// Index of the next unfired cue in `schedule.cues` (sorted by `time`).
    next_cue: usize,
    rate: f32,
    click_first_bar: bool,
    status: Status,
    /// When the view was last redrawn, in seconds since the start.
    last_refresh: f64,
}

impl Session {
    /// Starts the clock of `schedule` at the speed `rate` (1 is normal speed).
    ///
    /// `click_first_bar` sounds the metronome in the first bar even when it is off: Margrete
    /// does so for a chart with "Use click" on and "Start offset" off.
    #[must_use]
    pub fn new(schedule: Schedule, rate: f32, click_first_bar: bool) -> Self {
        let last_refresh = -schedule.start_time;
        Self {
            schedule,
            next_cue: 0,
            rate,
            click_first_bar,
            status: Status::default(),
            last_refresh,
        }
    }

    /// The status bar's values.
    #[must_use]
    pub fn status(&self) -> Status {
        self.status
    }

    /// The speed of the clock.
    #[must_use]
    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// The schedule being played.
    #[must_use]
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Fires every cue due `elapsed_ms` milliseconds after the start.
    ///
    /// `metronome` is whether Play > Metronome is on, and `high_performance` the preference
    /// that redraws the view at most every [`REFRESH_INTERVAL`].
    ///
    /// # Examples
    ///
    /// ```
    /// use lumina_playback::{Schedule, Session};
    /// use chunithm_charting::combo::Rules;
    /// use chunithm_charting::model::{Chart, Tick};
    ///
    /// let schedule = Schedule::new(&Chart::new_default(), Tick(0), Rules::Current, None);
    /// let mut session = Session::new(schedule, 1.0, false);
    /// let step = session.advance(16, false, true);
    /// assert_eq!(session.status().bpm, 120.0);
    /// assert!(step.status_changed && !step.finished);
    /// assert!(session.advance(1000, false, true).finished);
    /// ```
    pub fn advance(&mut self, elapsed_ms: i64, metronome: bool, high_performance: bool) -> Step {
        #[expect(
            clippy::cast_precision_loss,
            reason = "playback durations fit within 52 bits"
        )]
        self.advance_seconds(
            elapsed_ms as f64 / MILLISECONDS,
            metronome,
            high_performance,
        )
    }

    /// Advances from the exact chart seek point without rounding the clock to milliseconds.
    pub fn advance_seconds(
        &mut self,
        elapsed: f64,
        metronome: bool,
        high_performance: bool,
    ) -> Step {
        let time = self.schedule.start_time + elapsed * f64::from(self.rate);
        let mut step = Step {
            time,
            ..Step::default()
        };
        while let Some(cue) = self.schedule.cues.get(self.next_cue) {
            if cue.time > time {
                break;
            }
            self.next_cue += 1;
            match cue.action {
                Action::Tap => {
                    if !step.tap {
                        step.tap_time = cue.time;
                    }
                    step.tap = true;
                }
                Action::Beat { bar, beat } => {
                    self.status.bar = bar;
                    self.status.beat = beat;
                    let sound = metronome || (self.click_first_bar && bar == 0);
                    if sound && !step.metronome {
                        step.metronome_time = cue.time;
                    }
                    step.metronome |= sound;
                    step.status_changed = true;
                }
                Action::Tempo(bpm) => {
                    self.status.bpm = bpm;
                    step.status_changed = true;
                }
                Action::Combo => {
                    self.status.combo += 1;
                    step.status_changed = true;
                }
                Action::Music => step.music = true,
            }
        }
        step.finished = self.schedule.end <= time;
        let since_refresh = elapsed - self.last_refresh;
        if !high_performance || REFRESH_INTERVAL <= since_refresh {
            step.refresh = true;
            self.last_refresh = elapsed;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use chunithm_charting::combo::Rules;
    use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};

    use super::Session;
    use crate::schedule::{Music, Schedule};

    fn chart_with_taps(ticks: &[i32]) -> Chart {
        let mut chart = Chart::new_default();
        for &tick in ticks {
            chart
                .notes
                .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(tick), 0, 4));
        }
        chart
    }

    #[test]
    fn cues_fire_once_when_their_time_comes() {
        let chart = chart_with_taps(&[960, 961]);
        let mut session = Session::new(
            Schedule::new(&chart, Tick(0), Rules::Current, None),
            1.0,
            false,
        );
        assert!(!session.advance(900, false, true).tap);
        let step = session.advance(1002, false, true);
        assert!(step.tap);
        assert_eq!(session.status().combo, 2);
        assert!(!session.advance(1100, false, true).tap);
    }

    #[test]
    fn a_step_reports_when_its_first_tap_and_beat_fell_due() {
        let chart = chart_with_taps(&[960, 1440]);
        let mut session = Session::new(
            Schedule::new(&chart, Tick(0), Rules::Current, None),
            1.0,
            false,
        );
        let _ = session.advance(600, true, true);
        // Both taps (1 s and 1.5 s) and the beats at 1 s and 1.5 s come due in one late step.
        let step = session.advance(1600, true, true);
        assert!(step.tap && step.metronome);
        assert_eq!(step.tap_time, chart.events.seconds_at(Tick(960)));
        assert_eq!(step.metronome_time, chart.events.seconds_at(Tick(960)));
    }

    #[test]
    fn tempo_and_tap_share_a_submillisecond_boundary() {
        use chunithm_charting::model::{BpmChange, ObjectId};
        let mut chart = chart_with_taps(&[481, 961]);
        chart.events.bpm_changes.push(BpmChange {
            id: ObjectId::new(),
            tick: Tick(481),
            bpm: 240.0,
        });
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        let mut session = Session::new(schedule, 1.0, false);
        let change = chart.events.seconds_at(Tick(481));
        assert!(!session.advance_seconds(change - 0.000_001, false, true).tap);
        assert_eq!(session.status().bpm, 120.0);
        assert!(session.advance_seconds(change, false, true).tap);
        assert_eq!(session.status().bpm, 240.0);
        assert!(session.advance_seconds(change + 0.25, false, true).tap);
    }

    #[test]
    fn fractional_seek_fires_music_and_tap_at_the_start() {
        let chart = chart_with_taps(&[481]);
        let schedule = Schedule::new(
            &chart,
            Tick(481),
            Rules::Current,
            Some(Music { length: 5.0 }),
        );
        let mut session = Session::new(schedule, 1.0, false);
        let step = session.advance_seconds(0.0, false, true);
        assert!(step.music && step.tap);
        assert_eq!(step.time, chart.events.seconds_at(Tick(481)));
    }

    #[test]
    fn the_rate_scales_the_clock_from_the_start_time() {
        let chart = chart_with_taps(&[3840]);
        let schedule = Schedule::new(&chart, Tick(1920), Rules::Current, None);
        let mut session = Session::new(schedule, 0.5, false);
        assert_eq!(session.advance(0, false, true).time, 2.0);
        assert_eq!(session.advance(2000, false, true).time, 3.0);
    }

    #[test]
    fn the_metronome_sounds_when_on_or_in_the_first_bar_with_click() {
        let chart = Chart::new_default();
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        let mut session_off = Session::new(schedule.clone(), 1.0, false);
        assert!(!session_off.advance(0, false, true).metronome);
        let mut session_on = Session::new(schedule.clone(), 1.0, false);
        let beat0 = session_on.advance(0, true, true);
        assert!(beat0.metronome);
        let beat1 = session_on.advance(500, true, true);
        assert!(beat1.metronome);
        let mut click = Session::new(schedule, 1.0, true);
        let first = click.advance(0, false, true);
        assert!(first.metronome);
        assert_eq!((click.status().bar, click.status().beat), (0, 0));
    }

    #[test]
    fn the_view_is_redrawn_every_30_ms_with_high_performance() {
        let chart = Chart::new_default();
        let mut session = Session::new(
            Schedule::new(&chart, Tick(0), Rules::Current, None),
            1.0,
            false,
        );
        // Margrete takes the start as the last redraw, less the start time (0 here).
        assert!(!session.advance(16, false, true).refresh);
        assert!(session.advance(32, false, true).refresh);
        assert!(!session.advance(48, false, true).refresh);
        assert!(session.advance(50, false, false).refresh);
    }

    #[test]
    fn playback_ends_at_the_music_length_when_it_is_longer() {
        let chart = Chart::new_default();
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, Some(Music { length: 5.0 }));
        let mut session = Session::new(schedule, 1.0, false);
        let step = session.advance(0, false, true);
        assert!(step.music);
        assert!(!session.advance(4999, false, true).finished);
        assert!(session.advance(5000, false, true).finished);
    }
}
