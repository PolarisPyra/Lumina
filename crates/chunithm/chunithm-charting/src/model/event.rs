//! Timing and editor events stored in the `evnt` block.

// Rust guideline compliant 2026-10-09

use chunithm_notes::{ObjectId, TICKS_PER_BAR, Tick};

use crate::model::metadata::DEFAULT_BPM;
/// One beat is a quarter of a bar.
const BARS_PER_BEAT: f64 = 0.25;
/// Tempos are in beats per minute.
const SECONDS_PER_MINUTE: f64 = 60.0;

/// A time signature that takes effect at the start of `bar`.
#[derive(Debug, Clone, Copy)]
pub struct TimeSignature {
    /// Which event this is; see [`ObjectId`].
    pub id: ObjectId,
    /// Bar index (0-based).
    pub bar: i32,
    /// Beats per bar.
    pub numerator: i32,
    /// Beat unit (4 = quarter note).
    pub denominator: i32,
}

/// A tempo change.
#[derive(Debug, Clone, Copy)]
pub struct BpmChange {
    /// Which event this is; see [`ObjectId`].
    pub id: ObjectId,
    /// Where the tempo changes.
    pub tick: Tick,
    /// Beats per minute.
    pub bpm: f64,
}

/// A note-speed change (`SPDMOD` step change when `duration == 0`, or CHUNITHM `.c2s` `DCM`
/// interval `[tick, tick + duration)` when `duration > 0`).
#[derive(Debug, Clone, Copy)]
pub struct NoteSpeedChange {
    /// Which event this is; see [`ObjectId`].
    pub id: ObjectId,
    /// Where the change starts.
    pub tick: Tick,
    /// Interval duration in model ticks (`0` = step change lasting until the next event;
    /// `> 0` = CHUNITHM `DCM` interval `[tick, tick + duration)` evaluated via `0x012336c0`).
    pub duration: i32,
    /// Speed multiplier.
    pub speed: f64,
}

/// A scroll-speed change on one timeline (`TIL`).
#[derive(Debug, Clone, Copy)]
pub struct ScrollSpeedChange {
    /// Which event this is; see [`ObjectId`].
    pub id: ObjectId,
    /// Timeline id (0 = main unless `ChartMetadata::main_timeline` says otherwise).
    pub timeline: i32,
    /// Where the change applies.
    pub tick: Tick,
    /// Speed multiplier (may be negative or zero).
    pub speed: f64,
}

/// Equal when the fields are, whatever the ids.
impl PartialEq for TimeSignature {
    fn eq(&self, other: &Self) -> bool {
        self.bar == other.bar && self.numerator == other.numerator && self.denominator == other.denominator
    }
}

impl Eq for TimeSignature {}

/// Equal when the fields are, whatever the ids.
impl PartialEq for BpmChange {
    fn eq(&self, other: &Self) -> bool {
        self.tick == other.tick && self.bpm == other.bpm
    }
}

/// Equal when the fields are, whatever the ids.
impl PartialEq for NoteSpeedChange {
    fn eq(&self, other: &Self) -> bool {
        self.tick == other.tick && self.duration == other.duration && self.speed == other.speed
    }
}

/// Equal when the fields are, whatever the ids.
impl PartialEq for ScrollSpeedChange {
    fn eq(&self, other: &Self) -> bool {
        self.timeline == other.timeline && self.tick == other.tick && self.speed == other.speed
    }
}

/// A named, coloured position marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bookmark {
    /// Stable identifier (UUID text).
    pub id: String,
    /// Marked position.
    pub tick: Tick,
    /// Display name.
    pub name: String,
    /// Colour as `0xRRGGBB`.
    pub color: u32,
}

/// A reference image overlaid on the editor grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceImage {
    /// Position of the image's bottom edge.
    pub tick: Tick,
    /// Length of the image in ticks; the hit test measures its bar with it (`FUN_14001b550`).
    pub parameter: i32,
    /// Image path.
    pub path: String,
}

/// All events of a chart, grouped by kind in `.mgxc` write order.
#[derive(Debug, Default, PartialEq)]
pub struct Events {
    /// Bars that carry a breaking marker (`mbkm`), as 0-based bar indices like
    /// [`TimeSignature::bar`]; Insert > Breaking Marker toggles the cursor's bar
    /// (`FUN_1400c9f00`).
    pub breaking_markers: Vec<i32>,
    /// Bookmarks (`bmrk`).
    pub bookmarks: Vec<Bookmark>,
    /// Reference images (`rimg`).
    pub reference_images: Vec<ReferenceImage>,
    /// Time signatures (`beat`).
    pub time_signatures: Vec<TimeSignature>,
    /// Tempo changes (`bpm `).
    pub bpm_changes: Vec<BpmChange>,
    /// Scroll-speed changes (`til `).
    pub scroll_speeds: Vec<ScrollSpeedChange>,
    /// Note-speed changes (`smod`).
    pub note_speeds: Vec<NoteSpeedChange>,
    /// Raw CHUNITHM `.c2s` `MET` events `(tick, numerator, denominator)` preserving `MET ... 0`
    /// barline suppression and exact fixed-grid measure resets (`chusanApp.exe:0x0122992c`).
    pub c2s_met_events: Vec<(Tick, i32, i32)>,
    /// CHUNITHM `.c2s` `CLK_DEF` duration scaled into model ticks (`1920` = 1 bar = 4 beats in 4/4,
    /// `chusanApp.exe:0x0122a6b0`). `None` for non-`.c2s` charts.
    pub c2s_clock_definition_ticks: Option<i32>,
    /// Explicit CHUNITHM `.c2s` `CLK <bar> <tick>` metronome click positions.
    pub c2s_clock_ticks: Vec<Tick>,
}

impl Clone for Events {
    fn clone(&self) -> Self {
        Self {
            breaking_markers: self.breaking_markers.clone(),
            bookmarks: self.bookmarks.clone(),
            reference_images: self.reference_images.clone(),
            time_signatures: self.time_signatures.clone(),
            bpm_changes: self.bpm_changes.clone(),
            scroll_speeds: self.scroll_speeds.clone(),
            note_speeds: self.note_speeds.clone(),
            c2s_met_events: self.c2s_met_events.clone(),
            c2s_clock_definition_ticks: self.c2s_clock_definition_ticks,
            c2s_clock_ticks: self.c2s_clock_ticks.clone(),
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.breaking_markers.clone_from(&source.breaking_markers);
        self.bookmarks.clone_from(&source.bookmarks);
        self.reference_images.clone_from(&source.reference_images);
        self.time_signatures.clone_from(&source.time_signatures);
        self.bpm_changes.clone_from(&source.bpm_changes);
        self.scroll_speeds.clone_from(&source.scroll_speeds);
        self.note_speeds.clone_from(&source.note_speeds);
        self.c2s_met_events.clone_from(&source.c2s_met_events);
        self.c2s_clock_definition_ticks = source.c2s_clock_definition_ticks;
        self.c2s_clock_ticks.clone_from(&source.c2s_clock_ticks);
    }
}

impl Events {
    /// Tick at which `bar` starts under the chart's time signatures.
    ///
    /// Bars before the first time signature are 4/4. Each later bar is
    /// `TICKS_PER_BAR * numerator / denominator` ticks long, and the sum is truncated to a whole
    /// tick, as in Margrete (`FUN_14000fe20`). The time signatures must be sorted by bar.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{Events, ObjectId, TimeSignature, Tick};
    ///
    /// let mut events = Events::default();
    /// events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 });
    /// assert_eq!(events.bar_tick(1), Tick(1920));
    /// assert_eq!(events.bar_tick(3), Tick(1920 + 2 * 1440));
    /// ```
    #[must_use]
    pub fn bar_tick(&self, bar: i32) -> Tick {
        let mut ticks = 0.0;
        let mut ratio = 1.0;
        let mut last_bar = 0;
        for time_signature in self.time_signatures.iter().take_while(|time_signature| time_signature.bar <= bar) {
            ticks += f64::from((time_signature.bar - last_bar) * TICKS_PER_BAR) * ratio;
            ratio = f64::from(time_signature.numerator) / f64::from(time_signature.denominator);
            last_bar = time_signature.bar;
        }
        Tick((f64::from((bar - last_bar) * TICKS_PER_BAR) * ratio + ticks) as i32)
    }

    /// The bar `tick` falls in, as Margrete finds the bar of the cursor (`FUN_140048d30`).
    ///
    /// The start of each time signature's bar is truncated to a whole tick as the walk adds
    /// them up, and the bar is truncated toward zero. The first tick of a time signature's bar
    /// is counted in the bars before it, which gives that bar unless rounding pulls it below.
    /// The time signatures must be sorted by bar.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{Events, ObjectId, TimeSignature, Tick};
    ///
    /// let mut events = Events::default();
    /// events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 });
    /// assert_eq!(events.bar_at(Tick(1919)), 0);
    /// assert_eq!(events.bar_at(Tick(1920)), 1);
    /// assert_eq!(events.bar_at(Tick(1920 + 1440)), 2);
    /// ```
    #[must_use]
    pub fn bar_at(&self, tick: Tick) -> i32 {
        let mut start = 0;
        let mut ratio = 1.0;
        let mut last_bar = 0;
        for time_signature in &self.time_signatures {
            let next = (f64::from(time_signature.bar - last_bar) * ratio * f64::from(TICKS_PER_BAR) + f64::from(start)) as i32;
            if tick.0 <= next {
                break;
            }
            start = next;
            ratio = f64::from(time_signature.numerator) / f64::from(time_signature.denominator);
            last_bar = time_signature.bar;
        }
        (f64::from(tick.0 - start) / (ratio * f64::from(TICKS_PER_BAR)) + f64::from(last_bar)) as i32
    }

    /// The bar `tick` falls in and its offset in ticks from that bar's start (`FUN_140048df0`).
    ///
    /// The walk over the time signatures is the one of [`Events::bar_at`]; the offset is the
    /// remainder after whole bars of the current length, truncated to whole ticks. Margrete
    /// shows a position as `bar + 1` and the offset, as in `1' 0`. The time signatures must be
    /// sorted by bar.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{Events, ObjectId, TimeSignature, Tick};
    ///
    /// let mut events = Events::default();
    /// events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 });
    /// assert_eq!(events.bar_offset_at(Tick(0)), (0, 0));
    /// assert_eq!(events.bar_offset_at(Tick(1440)), (0, 1440));
    /// assert_eq!(events.bar_offset_at(Tick(1920 + 1440 + 10)), (2, 10));
    /// ```
    #[must_use]
    pub fn bar_offset_at(&self, tick: Tick) -> (i32, i32) {
        let mut start = 0;
        let mut ratio = 1.0;
        let mut last_bar = 0;
        for time_signature in &self.time_signatures {
            let next = (f64::from(time_signature.bar - last_bar) * f64::from(TICKS_PER_BAR) * ratio) as i32 + start;
            if tick.0 <= next {
                break;
            }
            start = next;
            ratio = f64::from(time_signature.numerator) / f64::from(time_signature.denominator);
            last_bar = time_signature.bar;
        }
        let bar = last_bar + (f64::from(tick.0 - start) / f64::from(TICKS_PER_BAR) / ratio) as i32;
        let length = (ratio * f64::from(TICKS_PER_BAR)) as i32;
        // A time signature shorter than one tick (numerator 0) makes Margrete divide by zero;
        // the port reports offset 0 instead.
        let offset = if length == 0 { 0 } else { (tick.0 - start) % length };
        (bar, offset)
    }

    /// Seconds from the start of the chart to `tick` under its tempo changes (`FUN_140048b30`).
    ///
    /// Before the first tempo change the tempo is 120 BPM. A tempo change counts once its tick
    /// is at or before `tick`; the changes must be sorted by tick.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{BpmChange, Events, ObjectId, Tick};
    ///
    /// let mut events = Events::default();
    /// assert_eq!(events.seconds_at(Tick(1920)), 2.0);
    /// events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1920), bpm: 240.0 });
    /// assert_eq!(events.seconds_at(Tick(3840)), 3.0);
    /// ```
    #[must_use]
    pub fn seconds_at(&self, tick: Tick) -> f64 {
        // One beat is a quarter of a bar, so a bar lasts `60 / (bpm / 4)` seconds.
        let bars_per_second = |bpm: f64| bpm * BARS_PER_BEAT / SECONDS_PER_MINUTE;
        let mut bpm = DEFAULT_BPM;
        let mut seconds = 0.0;
        let mut last = 0;
        for change in self.bpm_changes.iter().take_while(|change| change.tick <= tick) {
            seconds += f64::from(change.tick.0 - last) / f64::from(TICKS_PER_BAR) / bars_per_second(bpm);
            bpm = change.bpm;
            last = change.tick.0;
        }
        seconds + f64::from(tick.0 - last) / f64::from(TICKS_PER_BAR) / bars_per_second(bpm)
    }

    /// Tick reached `seconds` after the start of the chart; the inverse of [`Events::seconds_at`].
    ///
    /// This is how playback turns elapsed time into the play cursor (`FUN_140048bd0`). A tempo
    /// change counts once the time it starts at is at or before `seconds`, and the result is
    /// truncated toward zero. The changes must be sorted by tick.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{BpmChange, Events, ObjectId, Tick};
    ///
    /// let mut events = Events::default();
    /// assert_eq!(events.tick_at_seconds(2.0), Tick(1920));
    /// events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1920), bpm: 240.0 });
    /// assert_eq!(events.tick_at_seconds(3.0), Tick(3840));
    /// assert_eq!(events.tick_at_seconds(-1.0), Tick(-960));
    /// ```
    #[must_use]
    pub fn tick_at_seconds(&self, seconds: f64) -> Tick {
        let bars_per_second = |bpm: f64| bpm * BARS_PER_BEAT / SECONDS_PER_MINUTE;
        let mut bpm = DEFAULT_BPM;
        let mut start = 0.0;
        let mut last = 0;
        for change in &self.bpm_changes {
            let reached = f64::from(change.tick.0 - last) / f64::from(TICKS_PER_BAR) / bars_per_second(bpm) + start;
            if seconds < reached {
                break;
            }
            bpm = change.bpm;
            last = change.tick.0;
            start = reached;
        }
        #[expect(clippy::cast_possible_truncation, reason = "Margrete truncates the tick to an int")]
        Tick(((seconds - start) * f64::from(TICKS_PER_BAR) * bars_per_second(bpm) + f64::from(last)) as i32)
    }

    /// Moves `tick` to the nearest multiple of `snap` ticks counted from the start of its bar.
    ///
    /// This is how Margrete snaps the pointer (`FUN_140010460`). Unlike [`Events::bar_tick`], it
    /// truncates the length of every bar to whole ticks before adding the bars up. The time
    /// signatures must be sorted by bar.
    ///
    /// # Examples
    ///
    /// ```
    /// use chunithm_charting::model::{Events, ObjectId, TimeSignature, Tick};
    ///
    /// let mut events = Events::default();
    /// events.time_signatures.push(TimeSignature { id: ObjectId::new(), bar: 1, numerator: 3, denominator: 4 });
    /// assert_eq!(events.snap_tick(Tick(130), 240), Tick(240));
    /// // The second 3/4 bar starts at tick 3360, which is not a multiple of 960.
    /// assert_eq!(events.snap_tick(Tick(3400), 960), Tick(3360));
    /// assert_eq!(events.snap_tick(Tick(3400), 0), Tick(0));
    /// ```
    ///
    /// A `snap` of 0, which the Snap grid interval dialog gives for a numerator that is not a
    /// positive number, snaps every tick to 0; Margrete converts the same not-a-number to
    /// `i32::MIN` instead.
    #[must_use]
    pub fn snap_tick(&self, tick: Tick, snap: i32) -> Tick {
        let bar_length = |ratio: f64| (ratio * f64::from(TICKS_PER_BAR)).floor();
        let mut start = 0;
        let mut ratio = 1.0;
        let mut last_bar = 0;
        for time_signature in &self.time_signatures {
            let next = (bar_length(ratio) * f64::from(time_signature.bar - last_bar) + f64::from(start)) as i32;
            if tick.0 <= next {
                break;
            }
            start = next;
            ratio = f64::from(time_signature.numerator) / f64::from(time_signature.denominator);
            last_bar = time_signature.bar;
        }
        let length = f64::from(bar_length(ratio) as i32);
        let bar_start = ((f64::from(tick.0 - start) / length).floor() * length + f64::from(start)) as i32;
        let steps = (f64::from(tick.0 - bar_start) / f64::from(snap)).round();
        Tick((f64::from(snap) * steps + f64::from(bar_start)) as i32)
    }
}
