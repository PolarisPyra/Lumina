//! What happens when during playback: the list of cues Margrete builds when playback starts
//! (`FUN_14000a830`).
//!
//! Each cue is a time in seconds from the start of the chart and an [`Action`]. The list holds,
//! in this order: a tap sound for each note (`FUN_14000b020`), a combo step for each judged
//! point, the tempo of the chart and its changes, the beats of the metronome and the start of
//! the music. The first three are sorted by time; the rest are appended unsorted, which does
//! not matter, as every cue is checked on every tick of the clock.

// Rust guideline compliant 2026-10-09

use chunithm_charting::combo::{Rules, combo_ticks};
use chunithm_charting::model::{
    CRUSH_HEAD_ONLY, Chart, DEFAULT_BPM, Events, LongAttribute, Note, NoteKind, TICKS_PER_BAR, Tick,
};

/// The time of the cue of the chart's first tempo, before anything else (`DAT_140398818`).
const FIRST_TEMPO_TIME: f64 = -1.0;
/// How long playback goes on after the last sorted cue, in seconds (`DAT_140398678`).
const END_MARGIN: f64 = 1.0;
/// Beats in a bar before the first time signature.
const DEFAULT_NUMERATOR: i32 = 4;

/// What a cue does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// Play the tap sound (entry type 0).
    Tap,
    /// A beat of the metronome (type 1): the status bar shows the bar and the beat, both from 0,
    /// and the metronome may sound.
    Beat {
        /// The bar.
        bar: i32,
        /// The beat in the bar.
        beat: i32,
    },
    /// The tempo becomes this many beats per minute (type 2).
    Tempo(f64),
    /// One more combo (type 3).
    Combo,
    /// Start the music (type 4).
    Music,
}

/// An action at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    /// Seconds from the start of the chart.
    pub time: f64,
    /// What happens.
    pub action: Action,
}

/// The music of a chart, as playback starts it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Music {
    /// The length of the audio in seconds.
    pub length: f64,
}

/// Everything playback does from a tick on.
#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    /// The cues.
    pub cues: Vec<Cue>,
    /// When playback stops by itself, in seconds from the start of the chart.
    pub end: f64,
    /// Where the music starts playing from, in seconds of the audio; `None` without music.
    pub music_position: Option<f64>,
    /// The time of the start tick, in seconds from the start of the chart, where the clock starts.
    pub start_time: f64,
}

impl Schedule {
    /// When the music starts, in seconds from the start of the chart; `None` without music.
    #[must_use]
    pub fn music_time(&self) -> Option<f64> {
        self.cues
            .iter()
            .find(|cue| cue.action == Action::Music)
            .map(|cue| cue.time)
    }

    /// The cues of playing `chart` from `start`, with `music` when its audio could be opened.
    ///
    /// `rules` picks how the combo is counted ([`Rules::for_chart`]). Tap sounds and combo
    /// steps before `start` are kept or left out as Margrete does: every combo step is kept,
    /// so the combo counts up at once to where playback starts, while tap sounds and beats
    /// before `start` are left out.
    ///
    /// # Examples
    ///
    /// ```
    /// use lumina_playback::{Action, Schedule};
    /// use chunithm_charting::combo::Rules;
    /// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
    ///
    /// let mut chart = Chart::new_default();
    /// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(1920), 0, 4));
    /// let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
    /// // At 120 BPM a bar lasts two seconds; playback ends a second after the last sorted cue.
    /// assert!(schedule.cues.contains(&lumina_playback::Cue { time: 2.0, action: Action::Tap }));
    /// assert_eq!(schedule.end, 3.0);
    /// ```
    #[must_use]
    pub fn new(chart: &Chart, start: Tick, rules: Rules, music: Option<Music>) -> Self {
        let events = &chart.events;
        let mut cues = Vec::new();
        add_taps(&chart.notes, start, events, &mut cues);
        cues.extend(combo_ticks(chart, rules).into_iter().map(|tick| Cue {
            time: events.seconds_at(tick),
            action: Action::Combo,
        }));
        cues.push(Cue {
            time: FIRST_TEMPO_TIME,
            action: Action::Tempo(DEFAULT_BPM),
        });
        cues.extend(events.bpm_changes.iter().map(|change| Cue {
            time: events.seconds_at(change.tick),
            action: Action::Tempo(change.bpm),
        }));
        cues.sort_by(|a, b| a.time.total_cmp(&b.time));
        let last = cues.last().map_or(0.0, |cue| cue.time);
        let mut end = last + END_MARGIN;
        if let Some(music) = music
            && end <= music.length
        {
            end = music.length;
        }
        add_beats(events, start, end, &mut cues);
        let start_time = events.seconds_at(start);
        let music_position = music.map(|_| {
            let offset = chart.metadata.bgm_offset;
            // Margrete waits until `offset - start_time` when the chart starts before the music
            // (`FUN_14000a830`), which brings it in early by `start_time`. The port keeps it in
            // sync with the notes instead.
            let time = offset.max(start_time);
            cues.push(Cue {
                time,
                action: Action::Music,
            });
            (start_time - offset).max(0.0)
        });
        // Keep the full schedule sorted by time so `Session::advance` consumes cues in $O(1)$
        // amortized time with a monotonic cursor instead of scanning the entire schedule per tick.
        cues.sort_by(|a, b| a.time.total_cmp(&b.time));
        Self {
            cues,
            end,
            music_position,
            start_time,
        }
    }
}

/// Adds a tap sound for each note of `notes` from `start` on, and for the notes attached to
/// them (`FUN_14000b020`).
///
/// A note before `start` is skipped with what is attached to it, unless something is. An
/// AIR-CRUSH sounds at its head when it has no interval, or at every interval up to its last
/// point, and what is attached to it is not looked at. Control points, curve controls and ends
/// without an action of long notes are skipped with what is attached to them.
fn add_taps(notes: &[Note], start: Tick, events: &Events, cues: &mut Vec<Cue>) {
    let mut tap = |tick: Tick| {
        cues.push(Cue {
            time: events.seconds_at(tick),
            action: Action::Tap,
        });
    };
    let mut nested = Vec::new();
    for note in notes {
        if note.children.is_empty() && note.tick < start {
            continue;
        }
        if note.kind == NoteKind::AirCrush {
            if note.crush_interval == CRUSH_HEAD_ONLY {
                if start <= note.tick {
                    tap(note.tick);
                }
            } else if let Some(last) = note.children.last().map(|end| end.tick)
                && note.crush_interval > 0
            {
                // Margrete steps by the interval as it is; a negative one would never end, so
                // the port sounds nothing for it, as for an interval of 0.
                let mut tick = note.tick.0;
                while tick <= last.0 {
                    if start.0 <= tick {
                        tap(Tick(tick));
                    }
                    let Some(next) = tick.checked_add(note.crush_interval) else {
                        break;
                    };
                    tick = next;
                }
            }
            continue;
        }
        let long = matches!(
            note.kind,
            NoteKind::Hold
                | NoteKind::Slide
                | NoteKind::AirHold
                | NoteKind::AirSlide
                | NoteKind::Reserved12
        );
        if long
            && matches!(
                note.long_attribute,
                LongAttribute::Control | LongAttribute::CurveControl | LongAttribute::EndNoAction
            )
        {
            continue;
        }
        if start <= note.tick {
            tap(note.tick);
        }
        nested.push(note);
    }
    // Margrete recurses right after each note; the cues are sorted later, so the order does
    // not matter.
    for note in nested {
        add_taps(&note.children, start, events, cues);
    }
}

/// Adds a beat for each beat of each bar from `start` on, up to the bar after the one at `end`.
///
/// The beats are placed with Margrete's own arithmetic, which rounds the start of each bar
/// and each beat to whole ticks.
fn add_beats(events: &Events, start: Tick, end: f64, cues: &mut Vec<Cue>) {
    let bar_length = f64::from(TICKS_PER_BAR);
    let mut numerator = DEFAULT_NUMERATOR;
    let mut ratio = 1.0;
    let mut base = 0;
    let mut bar = 0;
    let mut add_bars = |from: i32, to: i32, numerator: i32, ratio: f64, base: i32| {
        for (bar, offset) in (from..to).zip((0..).step_by(TICKS_PER_BAR as usize)) {
            let offset = f64::from(offset);
            for beat in 0..numerator {
                let bar_start = (offset * ratio + f64::from(base)) as i32;
                let tick = (f64::from(beat) / f64::from(numerator) * bar_length * ratio
                    + f64::from(bar_start)) as i32;
                if start.0 <= tick {
                    cues.push(Cue {
                        time: events.seconds_at(Tick(tick)),
                        action: Action::Beat { bar, beat },
                    });
                }
            }
        }
    };
    for signature in &events.time_signatures {
        if bar < signature.bar {
            add_bars(bar, signature.bar, numerator, ratio, base);
        }
        base = (f64::from((signature.bar - bar) * TICKS_PER_BAR) * ratio + f64::from(base)) as i32;
        numerator = signature.numerator;
        ratio = f64::from(signature.numerator) / f64::from(signature.denominator);
        bar = signature.bar;
    }
    let last = events.bar_at(events.tick_at_seconds(end)) + 1;
    add_bars(bar, last, numerator, ratio, base);
}

#[cfg(test)]
mod tests {
    use chunithm_charting::combo::Rules;
    use chunithm_charting::model::{
        BpmChange, Chart, LongAttribute, Note, NoteKind, ObjectId, Tick, TimeSignature,
    };

    use super::{Action, Cue, Music, Schedule};

    fn actions(schedule: &Schedule, pick: impl Fn(&Action) -> bool) -> Vec<(f64, Action)> {
        schedule
            .cues
            .iter()
            .filter(|cue| pick(&cue.action))
            .map(|cue| (cue.time, cue.action))
            .collect()
    }

    #[test]
    fn taps_from_the_start_tick_on() {
        let mut chart = Chart::new_default();
        for tick in [0, 960, 1920] {
            chart
                .notes
                .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(tick), 0, 4));
        }
        let schedule = Schedule::new(&chart, Tick(960), Rules::Current, None);
        let taps = actions(&schedule, |action| *action == Action::Tap);
        assert_eq!(taps, [(1.0, Action::Tap), (2.0, Action::Tap)]);
        // Every combo step is kept, even before the start.
        assert_eq!(
            actions(&schedule, |action| *action == Action::Combo).len(),
            3
        );
    }

    #[test]
    fn hold_steps_sound_but_slide_controls_do_not() {
        let mut chart = Chart::new_default();
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 0, 4);
        slide.children.push(Note::new(
            NoteKind::Slide,
            LongAttribute::Control,
            Tick(480),
            0,
            4,
        ));
        slide
            .children
            .push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(960), 0, 4));
        slide
            .children
            .push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1920), 0, 4));
        chart.notes.push(slide);
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        let taps: Vec<f64> = actions(&schedule, |action| *action == Action::Tap)
            .iter()
            .map(|(time, _)| *time)
            .collect();
        assert_eq!(taps, [0.0, 1.0, 2.0]);
    }

    #[test]
    fn a_long_note_before_the_start_still_sounds_its_later_points() {
        let mut chart = Chart::new_default();
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
        hold.children
            .push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1920), 0, 4));
        chart.notes.push(hold);
        let schedule = Schedule::new(&chart, Tick(960), Rules::Current, None);
        assert_eq!(
            actions(&schedule, |action| *action == Action::Tap),
            [(2.0, Action::Tap)]
        );
    }

    #[test]
    fn an_air_crush_sounds_at_each_interval() {
        let mut chart = Chart::new_default();
        let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(0), 0, 4);
        crush.crush_interval = 480;
        crush.children.push(Note::new(
            NoteKind::AirCrush,
            LongAttribute::End,
            Tick(1000),
            0,
            4,
        ));
        chart.notes.push(crush.clone());
        crush.tick = Tick(1920);
        crush.crush_interval = chunithm_charting::model::CRUSH_HEAD_ONLY;
        crush.children[0].tick = Tick(3840);
        chart.notes.push(crush);
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        let taps: Vec<f64> = actions(&schedule, |action| *action == Action::Tap)
            .iter()
            .map(|(time, _)| *time)
            .collect();
        assert_eq!(taps, [0.0, 0.5, 1.0, 2.0]);
    }

    #[test]
    fn tempo_cues_start_with_120_before_the_chart() {
        let mut chart = Chart::new_default();
        chart.events.bpm_changes.push(BpmChange {
            id: ObjectId::new(),
            tick: Tick(1920),
            bpm: 240.0,
        });
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, None);
        let tempos = actions(&schedule, |action| matches!(action, Action::Tempo(_)));
        // The default chart's own 120 at tick 0, then the change at two seconds.
        assert_eq!(
            tempos,
            [
                (-1.0, Action::Tempo(120.0)),
                (0.0, Action::Tempo(120.0)),
                (2.0, Action::Tempo(240.0))
            ]
        );
        assert_eq!(schedule.end, 3.0);
    }

    #[test]
    fn beats_follow_the_time_signatures_up_to_the_bar_after_the_end() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures.push(TimeSignature {
            id: ObjectId::new(),
            bar: 1,
            numerator: 3,
            denominator: 4,
        });
        let schedule = Schedule::new(&chart, Tick(0), Rules::Current, Some(Music { length: 4.0 }));
        let beats = actions(&schedule, |action| matches!(action, Action::Beat { .. }));
        // Four beats in bar 0 and three in bars 1 and 2: the end, 4 s at 120 BPM, is tick 3840,
        // in bar 2 (which starts at tick 3360).
        assert_eq!(beats.len(), 4 + 3 * 2);
        assert_eq!(beats[4], (2.0, Action::Beat { bar: 1, beat: 0 }));
        assert_eq!(beats[5], (2.5, Action::Beat { bar: 1, beat: 1 }));
        assert_eq!(beats[7], (3.5, Action::Beat { bar: 2, beat: 0 }));
        assert_eq!(schedule.end, 4.0);
    }

    #[test]
    fn beats_before_the_start_are_left_out() {
        let mut chart = Chart::new_default();
        // A note at bar 2 keeps playback going past bar 1.
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(3840), 0, 4));
        let schedule = Schedule::new(&chart, Tick(1920 + 480), Rules::Current, None);
        let first = actions(&schedule, |action| matches!(action, Action::Beat { .. }))[0];
        assert_eq!(first, (2.5, Action::Beat { bar: 1, beat: 1 }));
    }

    #[test]
    fn the_music_waits_for_its_offset_from_any_start() {
        let mut chart = Chart::new_default();
        chart.metadata.bgm_offset = 1.5;
        let music = Some(Music { length: 10.0 });
        let from_start = Schedule::new(&chart, Tick(0), Rules::Current, music);
        assert_eq!(from_start.music_position, Some(0.0));
        assert!(from_start.cues.contains(&Cue {
            time: 1.5,
            action: Action::Music
        }));
        // From tick 960 (1 s) the music still starts at 1.5 s (Margrete starts it at 0.5 s).
        let later = Schedule::new(&chart, Tick(960), Rules::Current, music);
        assert!(later.cues.contains(&Cue {
            time: 1.5,
            action: Action::Music
        }));
        // From past the offset, the music starts at once from where the chart is.
        let past = Schedule::new(&chart, Tick(3840), Rules::Current, music);
        assert_eq!(past.music_position, Some(2.5));
        assert!(past.cues.contains(&Cue {
            time: 4.0,
            action: Action::Music
        }));
        assert_eq!(past.start_time, 4.0);
        assert_eq!(past.end, 10.0);
    }
}
