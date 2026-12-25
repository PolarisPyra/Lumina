//! The judged points of a chart, which make up its combo.
//!
//! Margrete counts one combo per judged point. Playback adds one to the status bar's combo at
//! the time of each point. Margrete has two builders: one for charts in compatibility mode
//! (`FUN_14004b1e0`) and one for the UMIGURI NEXT format (`FUN_14004beb0`). They differ in how
//! they space the ticks of long notes. `docs/combo.md` describes both.

// Rust guideline compliant 2026-10-09

use std::collections::HashSet;
use std::fmt;

use chunithm_notes::{
    LongTickKind, generate_air_long_ticks, generate_ground_long_ticks, has_air_child, progress_judge_step_ticks,
};

use crate::model::{Chart, DEFAULT_BPM, LongAttribute, Note, NoteKind, TICKS_PER_BEAT, Tick};

/// Which combo-counting rule set to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rules {
    /// Margrete's compatibility-mode builder (`FUN_14004b1e0`).
    Legacy,
    /// Margrete's UMIGURI NEXT builder (`FUN_14004beb0`).
    Current,
    /// Exact retail `chusanApp.exe` `ProgJudge` builder (`0x0122b7e0`, `0x01234160`, `0x012354b0`).
    Chunithm,
}

impl Rules {
    /// The builder Margrete picks for `chart`.
    ///
    /// The legacy one is for charts in compatibility mode (`ex_version < 1`), unless the
    /// `ForceFixedJudgment` preference is on (`FUN_14000a830`).
    #[must_use]
    pub fn for_chart(chart: &Chart, force_fixed_judgment: bool) -> Self {
        if chart.metadata.ex_version < 1 && !force_fixed_judgment { Self::Legacy } else { Self::Current }
    }
}

/// Ticks of every judged point of `chart`, in ascending order.
///
/// Points at the same tick are all kept: each one is a combo.
///
/// # Examples
///
/// ```
/// use chunithm_charting::combo::{Rules, combo_ticks};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
/// chart.notes.push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 4, 4));
/// assert_eq!(combo_ticks(&chart, Rules::Current), [Tick(0), Tick(480)]);
/// ```
#[must_use]
pub fn combo_ticks(chart: &Chart, rules: Rules) -> Vec<Tick> {
    combo_points(chart, rules).into_iter().map(|point| point.tick).collect()
}

/// One judged point, as Margrete's builders record it (`docs/combo.md` §1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    /// When the point is judged.
    pub tick: Tick,
    /// The note's kind; for a tick between the points of a long note, the kind of its begin.
    /// [`NoteKind::AirCrush`] for every point of an AIR-CRUSH.
    pub kind: NoteKind,
    /// The note's role in its long note; [`LongAttribute::None`] for a tick between points and
    /// [`LongAttribute::Step`] for every point of an AIR-CRUSH.
    pub long_attribute: LongAttribute,
    /// Whether the point is a tick between the points of a long note rather than a note.
    pub injected: bool,
}

/// Every judged point of `chart`, in ascending order of tick.
///
/// # Examples
///
/// ```
/// use chunithm_charting::combo::{Rules, combo_points};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(0), 0, 4);
/// hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(480), 0, 4));
/// chart.notes.push(hold);
/// let points = combo_points(&chart, Rules::Current);
/// assert_eq!(points.iter().filter(|point| point.injected).count(), 1);
/// ```
#[must_use]
pub fn combo_points(chart: &Chart, rules: Rules) -> Vec<Point> {
    let mut points = Vec::with_capacity(chart.notes.len());
    Builder { chart, rules, out: &mut points }.list(&chart.notes);
    points.sort_by_key(|point| point.tick);
    points
}

/// The counts Tools > Calculate Combo reports (`FUN_1400e1880`).
///
/// Its [`Display`](fmt::Display) is the report's text after its title, one count per line.
///
/// # Examples
///
/// ```
/// use chunithm_charting::combo::{ComboCount, Rules, combo_points};
/// use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};
///
/// let mut chart = Chart::new_default();
/// chart.notes.push(Note::new(NoteKind::Flick, LongAttribute::None, Tick(0), 0, 4));
/// let count = ComboCount::of(&combo_points(&chart, Rules::Current));
/// assert_eq!(count.to_string().lines().last(), Some("FLICK: 1"));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ComboCount {
    /// Every point.
    pub total: usize,
    /// TAP, ExTAP and DAMAGE notes, and the begins of HOLDs and SLIDEs.
    pub tap: usize,
    /// The other points of HOLDs, including the ticks between them.
    pub hold: usize,
    /// The ticks between the points of HOLDs.
    pub hold_injected: usize,
    /// The other points of SLIDEs, including the ticks between them.
    pub slide: usize,
    /// The ticks between the points of SLIDEs.
    pub slide_injected: usize,
    /// AIRs, and the points of AIR-HOLDs, AIR-SLIDEs and AIR-CRUSHes.
    pub air: usize,
    /// The ticks between the points of AIR-HOLDs and AIR-SLIDEs.
    pub air_injected: usize,
    /// FLICKs.
    pub flick: usize,
}

impl ComboCount {
    /// Counts `points` by kind like Margrete does.
    #[must_use]
    pub fn of(points: &[Point]) -> Self {
        let mut count = Self { total: points.len(), ..Self::default() };
        for point in points {
            let injected = usize::from(point.injected);
            match point.kind {
                NoteKind::Tap | NoteKind::ExTap | NoteKind::Damage => count.tap += 1,
                NoteKind::Flick => count.flick += 1,
                NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide if point.long_attribute == LongAttribute::Begin => {
                    count.tap += 1;
                }
                NoteKind::Hold | NoteKind::HeavenHold => count.hold += 1,
                NoteKind::Slide => count.slide += 1,
                NoteKind::Air | NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush => count.air += 1,
                NoteKind::Click | NoteKind::AirString | NoteKind::Reserved12 | NoteKind::Reserved13 => {}
            }
            match point.kind {
                NoteKind::Hold | NoteKind::HeavenHold => count.hold_injected += injected,
                NoteKind::Slide => count.slide_injected += injected,
                NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush => count.air_injected += injected,
                _ => {}
            }
        }
        count
    }
}

impl fmt::Display for ComboCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "TOTAL: {}", self.total)?;
        writeln!(f, "------")?;
        writeln!(f, "TAP: {}", self.tap)?;
        writeln!(f, "HOLD: {} (inj: {})", self.hold, self.hold_injected)?;
        writeln!(f, "SLIDE: {} (inj: {})", self.slide, self.slide_injected)?;
        writeln!(f, "AIR: {} (inj: {})", self.air, self.air_injected)?;
        write!(f, "FLICK: {}", self.flick)
    }
}

struct Builder<'a> {
    chart: &'a Chart,
    rules: Rules,
    out: &'a mut Vec<Point>,
}

impl Builder<'_> {
    /// Adds the point of a note.
    fn note(&mut self, note: &Note) {
        self.out.push(Point { tick: note.tick, kind: note.kind, long_attribute: note.long_attribute, injected: false });
    }

    /// Adds ticks between the points of the long note `begin` starts.
    fn injected(&mut self, begin: &Note, ticks: impl IntoIterator<Item = Tick>) {
        self.out.extend(ticks.into_iter().map(|tick| Point {
            tick,
            kind: begin.kind,
            long_attribute: LongAttribute::None,
            injected: true,
        }));
    }

    /// Adds a point of an AIR-CRUSH, which Margrete records as a step whatever the note.
    fn crush(&mut self, tick: Tick) {
        self.out.push(Point { tick, kind: NoteKind::AirCrush, long_attribute: LongAttribute::Step, injected: false });
    }

    /// Adds the points of the notes of one sibling list and, depth first, of their children.
    fn list(&mut self, list: &[Note]) {
        // Unmerged HOLD/SLIDE begin keys in `list`, built lazily on the first mergeable ExTAP.
        // Removing a key marks every HOLD/SLIDE begin at that `(tick, x, width)` as merged,
        // matching Margrete's exact semantics in $O(1)$ per ExTAP instead of $O(N^2)$.
        let mut available_holds: Option<HashSet<(Tick, i32, i32)>> = None;
        for note in list {
            match note.kind {
                NoteKind::Tap | NoteKind::Flick | NoteKind::Damage | NoteKind::Air => self.note(note),
                NoteKind::ExTap => {
                    if self.rules == Rules::Chunithm || !self.merges_ex_tap(note, list, &mut available_holds) {
                        self.note(note);
                    }
                }
                NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide if is_begin(note) => match self.rules {
                    Rules::Legacy => self.legacy_hold(note),
                    Rules::Current => self.current_hold(note),
                    Rules::Chunithm => self.chunithm_hold(note),
                },
                NoteKind::AirHold | NoteKind::AirSlide if is_begin(note) => match self.rules {
                    Rules::Legacy => self.legacy_air_hold(note),
                    Rules::Current => self.current_air_hold(note),
                    Rules::Chunithm => self.chunithm_air_hold(note),
                },
                NoteKind::AirCrush if is_begin(note) => self.air_crush(note),
                _ => {}
            }
            if !note.children.is_empty() {
                self.list(&note.children);
            }
        }
    }

    /// Whether an ExTAP joins a HOLD or SLIDE begin at its place, so that it is not a point of
    /// its own. Every such begin not joined yet is marked joined, not just the first.
    fn merges_ex_tap(
        &self,
        note: &Note,
        list: &[Note],
        available_holds: &mut Option<HashSet<(Tick, i32, i32)>>,
    ) -> bool {
        let metadata = &self.chart.metadata;
        if !(metadata.ex_long || metadata.ex_version > 0) || (self.rules == Rules::Current && has_air(note)) {
            return false;
        }
        let holds = available_holds.get_or_insert_with(|| {
            list.iter()
                .filter(|hold| {
                    matches!(hold.kind, NoteKind::Hold | NoteKind::Slide) && hold.long_attribute == LongAttribute::Begin
                })
                .map(|hold| (hold.tick, hold.x, hold.width))
                .collect()
        });
        holds.remove(&(note.tick, note.x, note.width))
    }

    /// HOLD or SLIDE under the legacy rules: the tempo is read once per segment.
    fn legacy_hold(&mut self, begin: &Note) {
        let Some(end) = begin.children.last() else { return };
        self.note(begin);
        let air = has_air(end);
        let cut = if air {
            let count = begin.children.len();
            let before_end = if count >= 2 { &begin.children[count - 2] } else { begin };
            end.tick.0 - step(self.bpm_at(before_end.tick.0))
        } else {
            end.tick.0
        };
        let mut ticks = Vec::new();
        let mut previous = begin.tick.0;
        for child in begin.children.iter().filter(|child| !is_control(child)) {
            let step = step(self.bpm_at(previous));
            let span = f64::from(child.tick.0 - previous) / f64::from(step);
            let count = if !air || child.tick.0 <= cut {
                self.note(child);
                span.ceil() as i32 - 1
            } else {
                span as i32 - 1
            };
            ticks.extend((1..=count.max(0)).map(|k| Tick(previous + k * step)));
            previous = child.tick.0;
        }
        if !(self.chart.metadata.tutorial && air) {
            self.injected(begin, ticks);
        }
    }

    /// HOLD or SLIDE under the current rules: the tempo is read again at every tick.
    fn current_hold(&mut self, begin: &Note) {
        let Some(end) = begin.children.last() else { return };
        self.note(begin);
        let air = has_air(end);
        let cut = if air { self.cut_before(end) } else { end.tick.0 };
        let mut ticks = Vec::new();
        let mut previous = begin.tick.0;
        for child in begin.children.iter().filter(|child| !is_control(child)) {
            if !air || child.tick.0 <= cut {
                self.note(child);
            }
            self.steps_between(previous, child.tick.0, cut, &mut ticks);
            previous = child.tick.0;
        }
        if !(self.chart.metadata.tutorial && air) {
            self.injected(begin, ticks);
        }
    }

    /// AIR-HOLD or AIR-SLIDE under the legacy rules. The first tick after each point is skipped.
    fn legacy_air_hold(&mut self, begin: &Note) {
        let mut ticks = Vec::new();
        let mut previous = begin.tick.0;
        for child in begin.children.iter().filter(|child| !is_control(child)) {
            let step = step(self.bpm_at(previous));
            let count = (f64::from(child.tick.0 - previous) / f64::from(step)).ceil() as i32 - 1;
            ticks.extend((2..=count).map(|k| Tick(previous + k * step)));
            if matches!(child.long_attribute, LongAttribute::Step | LongAttribute::End) {
                self.note(child);
            }
            previous = child.tick.0;
        }
        self.add_air_ticks(begin, ticks);
    }

    /// AIR-HOLD or AIR-SLIDE under the current rules. The first tick after each point is skipped.
    fn current_air_hold(&mut self, begin: &Note) {
        let Some(end) = begin.children.last() else { return };
        let cut = if end.long_attribute == LongAttribute::EndNoAction { self.cut_before(end) } else { end.tick.0 };
        let mut ticks = Vec::new();
        let mut previous = begin.tick.0;
        for child in begin.children.iter().filter(|child| !is_control(child)) {
            let first = previous + step(self.bpm_at(previous));
            if first < child.tick.0 {
                self.steps_between(first, child.tick.0, cut, &mut ticks);
            }
            if matches!(child.long_attribute, LongAttribute::Step | LongAttribute::End) {
                self.note(child);
            }
            previous = child.tick.0;
        }
        self.add_air_ticks(begin, ticks);
    }

    /// HOLD, HEAVEN-HOLD, or SLIDE under exact retail `chusanApp.exe` `ProgJudge` rules
    /// (`0x0122b8c3`, `0x0122c303`, `0x0122d572..0x0122d7b7`).
    fn chunithm_hold(&mut self, begin: &Note) {
        self.note(begin);
        let mut anchors: Vec<&Note> = Vec::with_capacity(begin.children.len() + 1);
        anchors.push(begin);
        for child in &begin.children {
            if child.kind == begin.kind && child.long_attribute != LongAttribute::CurveControl {
                anchors.push(child);
            }
        }
        let Some(end) = anchors.last().copied() else {
            return;
        };
        let end_has_air = has_air_child(end);
        let pj_bpm = self.chart.metadata.progress_judge_bpm;
        let pj_aer = self.chart.metadata.progress_judge_aer;
        let judges = generate_ground_long_ticks(
            &anchors,
            end_has_air,
            self.chart.metadata.tutorial,
            pj_bpm,
            pj_aer,
            |t| progress_judge_step_ticks(self.bpm_at(t.0), pj_bpm),
            |t| self.bpm_at(t.0),
            |tl, t| self.is_strictly_stopped_for_tutorial(tl, t.0),
        );
        for pt in judges.counted {
            match pt.kind {
                LongTickKind::SustainTick => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::None,
                    injected: true,
                }),
                LongTickKind::SlideRelay => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::Step,
                    injected: false,
                }),
                LongTickKind::GroundTail => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::End,
                    injected: false,
                }),
                _ => {}
            }
        }
    }

    /// AIR-HOLD or AIR-SLIDE under exact retail `chusanApp.exe` `ProgJudge` rules
    /// (`0x0122c9f1`, `0x0122d065`, `0x012354b0`).
    fn chunithm_air_hold(&mut self, begin: &Note) {
        let mut anchors: Vec<&Note> = Vec::with_capacity(begin.children.len() + 1);
        anchors.push(begin);
        for child in &begin.children {
            if child.kind == begin.kind && child.long_attribute != LongAttribute::CurveControl {
                anchors.push(child);
            }
        }
        let pj_bpm = self.chart.metadata.progress_judge_bpm;
        let pj_aer = self.chart.metadata.progress_judge_aer;
        let ticks = generate_air_long_ticks(
            &anchors,
            self.chart.metadata.tutorial,
            pj_bpm,
            pj_aer,
            |t| progress_judge_step_ticks(self.bpm_at(t.0), pj_bpm),
            |t| self.bpm_at(t.0),
            |tl, t| self.is_strictly_stopped_for_tutorial(tl, t.0),
        );
        for pt in ticks {
            match pt.kind {
                LongTickKind::SustainTick => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::None,
                    injected: true,
                }),
                LongTickKind::AirAction => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::Step,
                    injected: false,
                }),
                LongTickKind::AirActionEnd => self.out.push(Point {
                    tick: pt.tick,
                    kind: begin.kind,
                    long_attribute: LongAttribute::End,
                    injected: false,
                }),
                _ => {}
            }
        }
    }

    /// Exact `chusanApp.exe:0x01235500`: tutorial sustain ticks are suppressed ONLY strictly
    /// inside a zero-speed `SFL` interval (`start < tick < end`), never at the start boundary.
    fn is_strictly_stopped_for_tutorial(&self, timeline: i32, tick: i32) -> bool {
        let mut speed = 1.0;
        let mut start_tick = i32::MIN;
        for change in self.chart.events.scroll_speeds.iter().filter(|change| change.timeline == timeline) {
            if tick < change.tick.0 {
                break;
            }
            speed = change.speed;
            start_tick = change.tick.0;
        }
        speed == 0.0 && tick > start_tick
    }

    /// Adds the ticks of an air hold. Tutorial charts skip ticks where its timeline is stopped.
    fn add_air_ticks(&mut self, begin: &Note, ticks: Vec<Tick>) {
        for tick in ticks {
            if !self.chart.metadata.tutorial || self.scroll_speed_at(begin.timeline, tick.0) != 0.0 {
                self.injected(begin, [tick]);
            }
        }
    }

    /// AIR-CRUSH: its head, or one point every `crush_interval` ticks up to its end.
    fn air_crush(&mut self, begin: &Note) {
        let Some(end) = begin.children.last() else { return };
        match begin.crush_interval {
            crate::model::CRUSH_HEAD_ONLY => self.crush(begin.tick),
            // Margrete never finishes a negative interval; the port adds no points instead.
            interval if interval > 0 => {
                let mut tick = Some(begin.tick.0);
                while let Some(at) = tick.filter(|at| *at <= end.tick.0) {
                    self.crush(Tick(at));
                    tick = at.checked_add(interval);
                }
            }
            _ => {}
        }
    }

    /// Adds every tick after `from` and before `to` that is at most `cut`, stepping at the
    /// tempo of each tick.
    fn steps_between(&self, from: i32, to: i32, cut: i32, ticks: &mut Vec<Tick>) {
        let mut tick = from;
        while tick < to {
            tick += step(self.bpm_at(tick));
            if tick < to && tick <= cut {
                ticks.push(Tick(tick));
            }
        }
    }

    /// Where the ticks of a long note stop when its end is not a point of its own: one step,
    /// at the tempo a beat before the end, before it.
    fn cut_before(&self, end: &Note) -> i32 {
        end.tick.0 - step(self.bpm_at(end.tick.0 - TICKS_PER_BEAT))
    }

    /// The tempo at `tick`, counting a change at `tick` itself.
    fn bpm_at(&self, tick: i32) -> f64 {
        let changes = &self.chart.events.bpm_changes;
        let index = changes.partition_point(|change| change.tick.0 <= tick);
        if index == 0 { DEFAULT_BPM } else { changes[index - 1].bpm }
    }

    /// The scroll speed of `timeline` at `tick`, counting a change at `tick` itself.
    fn scroll_speed_at(&self, timeline: i32, tick: i32) -> f64 {
        let mut speed = 1.0;
        for change in self.chart.events.scroll_speeds.iter().filter(|change| change.timeline == timeline) {
            if tick < change.tick.0 {
                break;
            }
            speed = change.speed;
        }
        speed
    }
}

/// Ticks between the points of a long note at `bpm`: an eighth of a beat per 60 BPM band.
fn step(bpm: f64) -> i32 {
    match bpm {
        bpm if bpm < 60.0 => 60,
        bpm if bpm < 120.0 => 120,
        bpm if bpm < 240.0 => 240,
        bpm if bpm < 480.0 => 480,
        bpm if bpm < 960.0 => 960,
        // Also NaN, which fails every comparison in Margrete too.
        _ => 1920,
    }
}

fn is_begin(note: &Note) -> bool {
    note.long_attribute == LongAttribute::Begin && !note.children.is_empty()
}

fn is_control(note: &Note) -> bool {
    matches!(note.long_attribute, LongAttribute::Control | LongAttribute::CurveControl)
}

/// Whether an AIR (not an AIR-HOLD, AIR-SLIDE or AIR-CRUSH) is placed on `note`.
fn has_air(note: &Note) -> bool {
    note.children.iter().any(|child| child.kind == NoteKind::Air)
}

#[cfg(test)]
mod tests {
    use crate::model::{BpmChange, ObjectId, ScrollSpeedChange};

    use super::*;

    fn note(kind: NoteKind, long_attribute: LongAttribute, tick: i32) -> Note {
        Note::new(kind, long_attribute, Tick(tick), 0, 4)
    }

    fn long(kind: NoteKind, points: &[(LongAttribute, i32)]) -> Note {
        let mut begin = note(kind, LongAttribute::Begin, 0);
        begin.children = points.iter().map(|&(attribute, tick)| note(kind, attribute, tick)).collect();
        begin
    }

    fn ticks(chart: &Chart, rules: Rules) -> Vec<i32> {
        combo_ticks(chart, rules).into_iter().map(|tick| tick.0).collect()
    }

    #[test]
    fn hold_ticks_every_eighth_at_120_bpm() {
        let mut chart = Chart::new_default();
        chart.notes.push(long(NoteKind::Hold, &[(LongAttribute::End, 1920)]));
        let expected = (0..=1920).step_by(240).collect::<Vec<_>>();
        assert_eq!(ticks(&chart, Rules::Legacy), expected);
        assert_eq!(ticks(&chart, Rules::Current), expected);
    }

    #[test]
    fn control_points_do_not_split_segments() {
        let mut chart = Chart::new_default();
        chart.notes.push(long(NoteKind::Slide, &[(LongAttribute::Control, 100), (LongAttribute::End, 480)]));
        assert_eq!(ticks(&chart, Rules::Current), [0, 240, 480]);
    }

    #[test]
    fn current_rules_read_the_tempo_at_each_tick() {
        let mut chart = Chart::new_default();
        chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(480), bpm: 60.0 });
        chart.notes.push(long(NoteKind::Hold, &[(LongAttribute::End, 960)]));
        assert_eq!(ticks(&chart, Rules::Legacy), [0, 240, 480, 720, 960]);
        assert_eq!(ticks(&chart, Rules::Current), [0, 240, 480, 600, 720, 840, 960]);
    }

    #[test]
    fn air_on_the_end_cuts_the_hold() {
        let mut chart = Chart::new_default();
        let mut hold = long(NoteKind::Hold, &[(LongAttribute::End, 960)]);
        hold.children[0].children.push(note(NoteKind::Air, LongAttribute::None, 960));
        chart.notes.push(hold);
        // The end itself is not a point, but the AIR on it is.
        assert_eq!(ticks(&chart, Rules::Current), [0, 240, 480, 720, 960]);
        assert_eq!(ticks(&chart, Rules::Legacy), [0, 240, 480, 720, 960]);
        chart.metadata.tutorial = true;
        assert_eq!(ticks(&chart, Rules::Current), [0, 960]);
    }

    #[test]
    fn air_holds_skip_the_first_tick() {
        let mut chart = Chart::new_default();
        chart.notes.push(long(NoteKind::AirHold, &[(LongAttribute::End, 1920)]));
        let expected = (480..=1920).step_by(240).collect::<Vec<_>>();
        assert_eq!(ticks(&chart, Rules::Legacy), expected);
        assert_eq!(ticks(&chart, Rules::Current), expected);
    }

    #[test]
    fn tutorial_air_holds_skip_stopped_ticks() {
        let mut chart = Chart::new_default();
        chart.metadata.tutorial = true;
        chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(720), speed: 0.0 });
        chart.notes.push(long(NoteKind::AirHold, &[(LongAttribute::End, 1920)]));
        assert_eq!(ticks(&chart, Rules::Current), [480, 1920]);
    }

    #[test]
    fn ex_tap_merges_with_a_hold_begin() {
        let mut chart = Chart::new_default();
        chart.metadata.ex_version = 0;
        chart.notes.push(note(NoteKind::ExTap, LongAttribute::None, 0));
        chart.notes.push(long(NoteKind::Hold, &[(LongAttribute::End, 240)]));
        assert_eq!(ticks(&chart, Rules::Legacy), [0, 0, 240]);
        chart.metadata.ex_long = true;
        assert_eq!(ticks(&chart, Rules::Legacy), [0, 240]);
        chart.notes[0].children.push(note(NoteKind::Air, LongAttribute::None, 0));
        assert_eq!(ticks(&chart, Rules::Legacy), [0, 0, 240]);
        assert_eq!(ticks(&chart, Rules::Current), [0, 0, 0, 240]);
    }

    #[test]
    fn air_crush_points_and_clicks() {
        let mut chart = Chart::new_default();
        let mut crush = long(NoteKind::AirCrush, &[(LongAttribute::End, 960)]);
        crush.crush_interval = 480;
        chart.notes.push(crush.clone());
        chart.notes.push(note(NoteKind::Click, LongAttribute::None, 100));
        assert_eq!(ticks(&chart, Rules::Current), [0, 480, 960]);
        crush.crush_interval = crate::model::CRUSH_HEAD_ONLY;
        chart.notes[0] = crush.clone();
        assert_eq!(ticks(&chart, Rules::Current), [0]);
        crush.crush_interval = 0;
        chart.notes[0] = crush;
        assert_eq!(ticks(&chart, Rules::Current), Vec::<i32>::new());
    }

    #[test]
    fn rules_follow_the_format() {
        let mut chart = Chart::new_default();
        assert_eq!(Rules::for_chart(&chart, false), Rules::Current);
        chart.metadata.ex_version = 0;
        assert_eq!(Rules::for_chart(&chart, false), Rules::Legacy);
        assert_eq!(Rules::for_chart(&chart, true), Rules::Current);
    }

    #[test]
    fn calculate_combo_counts_begins_as_taps_and_ticks_as_injected() {
        let mut chart = Chart::new_default();
        // Away from the HOLD begin, so that it does not merge with it.
        chart.notes.push(Note::new(NoteKind::ExTap, LongAttribute::None, Tick(0), 8, 4));
        chart.notes.push(note(NoteKind::Damage, LongAttribute::None, 0));
        chart.notes.push(long(NoteKind::Hold, &[(LongAttribute::End, 480)]));
        chart.notes.push(long(NoteKind::Slide, &[(LongAttribute::Step, 480), (LongAttribute::End, 960)]));
        let mut crush = long(NoteKind::AirCrush, &[(LongAttribute::End, 480)]);
        crush.crush_interval = 240;
        chart.notes.push(crush);
        let count = ComboCount::of(&combo_points(&chart, Rules::Current));
        let expected = ComboCount {
            total: 13,
            tap: 4,
            hold: 2,
            hold_injected: 1,
            slide: 4,
            slide_injected: 2,
            air: 3,
            air_injected: 0,
            flick: 0,
        };
        assert_eq!(count, expected);
        assert_eq!(
            count.to_string(),
            "TOTAL: 13\n------\nTAP: 4\nHOLD: 2 (inj: 1)\nSLIDE: 4 (inj: 2)\nAIR: 3 (inj: 0)\nFLICK: 0"
        );
    }
}
