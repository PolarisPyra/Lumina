//! Tempo maps and timescale groups.
//!
//! [`Tempo`] turns beats into seconds. A [`Timeline`] is one timescale group:
//! a chain of speed changes that turns seconds into scroll distance. The
//! timeline is a port of the reference engine's `timescale` module, using
//! plain `f64` positions and walking runs instead of a Fenwick index.

// Rust guideline compliant 2026-10-09

use std::fmt;

use crate::ease::Ease;
use crate::integral::{integrate, integrate_eased, speed_at};
use crate::kinds::Transition;

/// The tempo used when a level has no usable BPM change.
pub const DEFAULT_BPM: f64 = 120.0;

/// Beats per measure used when a BPM change names no meter.
pub const DEFAULT_METER: f64 = 4.0;

const SECONDS_PER_MINUTE: f64 = 60.0;

/// Distances are clamped to this magnitude, as in the reference engine.
const DISTANCE_LIMIT: f64 = 1e20;

/// Scroll speeds never get closer to zero than this, so widths stay finite.
const MIN_SCROLL_SPEED: f64 = 1e-4;

/// One tempo segment: from `beat` on, the tempo is `bpm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoPoint {
    /// The beat where this tempo starts.
    pub beat: f64,
    /// Beats per minute.
    pub bpm: f64,
    /// Seconds at `beat`.
    pub time: f64,
}

/// A piecewise-constant tempo map.
///
/// Before the first change the first tempo is extrapolated back to beat 0,
/// which sits at time 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Tempo {
    points: Vec<TempoPoint>,
}

impl Tempo {
    /// Builds a map from `(beat, bpm)` pairs in any order.
    ///
    /// Pairs with a non-finite beat or a BPM that is not positive and finite
    /// are dropped. With nothing left the map holds [`DEFAULT_BPM`].
    pub fn new(changes: impl IntoIterator<Item = (f64, f64)>) -> Self {
        let mut raw: Vec<(f64, f64)> = changes
            .into_iter()
            .filter(|&(beat, bpm)| beat.is_finite() && bpm.is_finite() && bpm > 0.0)
            .collect();
        raw.sort_by(|a, b| a.0.total_cmp(&b.0));
        if raw.is_empty() {
            raw.push((0.0, DEFAULT_BPM));
        }
        let mut points = Vec::with_capacity(raw.len());
        let (first_beat, first_bpm) = raw[0];
        let mut time = first_beat * SECONDS_PER_MINUTE / first_bpm;
        let mut previous = (first_beat, first_bpm);
        for (beat, bpm) in raw {
            time += (beat - previous.0) * SECONDS_PER_MINUTE / previous.1;
            points.push(TempoPoint { beat, bpm, time });
            previous = (beat, bpm);
        }
        Self { points }
    }

    /// The tempo changes, sorted by beat.
    #[must_use]
    pub fn points(&self) -> &[TempoPoint] {
        &self.points
    }

    /// The segment that holds `beat`, or the first one before it.
    fn by_beat(&self, beat: f64) -> &TempoPoint {
        let index = self.points.partition_point(|p| p.beat <= beat);
        &self.points[index.saturating_sub(1)]
    }

    /// The segment that holds `time`, or the first one before it.
    fn by_time(&self, time: f64) -> &TempoPoint {
        let index = self.points.partition_point(|p| p.time <= time);
        &self.points[index.saturating_sub(1)]
    }

    /// Seconds at `beat`.
    #[must_use]
    pub fn time(&self, beat: f64) -> f64 {
        let p = self.by_beat(beat);
        p.time + (beat - p.beat) * SECONDS_PER_MINUTE / p.bpm
    }

    /// The beat at `time` seconds.
    #[must_use]
    pub fn beat(&self, time: f64) -> f64 {
        let p = self.by_time(time);
        p.beat + (time - p.time) * p.bpm / SECONDS_PER_MINUTE
    }

    /// Beats per minute at `beat`.
    #[must_use]
    pub fn bpm(&self, beat: f64) -> f64 {
        self.by_beat(beat).bpm
    }
}

impl Default for Tempo {
    fn default() -> Self {
        Self::new([])
    }
}

/// One timescale change as written in a level.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Change {
    /// Where the change starts, in beats.
    pub beat: f64,
    /// The note speed multiplier.
    pub scale: f64,
    /// A jump in scroll position, in beats at the local tempo.
    pub skip: f64,
    /// How the speed eases into the next change's speed.
    pub ease: Ease,
    /// Whether this change scrolls by timescale or by scroll speed.
    pub transition: Transition,
    /// Whether notes are hidden while this change is active.
    pub hide: bool,
}

/// Why a timescale group cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimelineError {
    /// A value is not finite, or the ease overshoots.
    Value,
    /// A change starts before the one it follows.
    Order,
}

impl fmt::Display for TimelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Value => "a timescale change has an invalid value",
            Self::Order => "timescale changes are out of order",
        })
    }
}

impl std::error::Error for TimelineError {}

/// A timescale change with its derived timing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    /// The change as written.
    pub change: Change,
    /// Seconds where the change starts.
    pub start: f64,
    /// Seconds where the next change starts, or `start` for the last one.
    pub end: f64,
    /// The skip converted to seconds.
    skip: f64,
    /// Scroll position at `start`, after the skip.
    position: f64,
    /// Total scroll skip up to here, in scroll-speed seconds.
    scroll_skip: f64,
    /// The first marker of this marker's run of equal transitions.
    run: usize,
    /// The first marker of the next run, if any.
    run_end: Option<usize>,
}

/// Note-distance changes across a sequence of runs.
///
/// Distances at the two boundaries satisfy
/// `D(left, hit) = forward + ratio * D(right, hit)`.
#[derive(Clone, Copy, Debug)]
struct RunSummary {
    ratio: f64,
    forward: f64,
    backward: f64,
}

impl RunSummary {
    const IDENTITY: Self = Self {
        ratio: 1.0,
        forward: 0.0,
        backward: 0.0,
    };

    fn then(self, other: Self) -> Self {
        Self {
            ratio: self.ratio * other.ratio,
            forward: self.forward + self.ratio * other.forward,
            backward: other.backward + self.backward / other.ratio,
        }
    }
}

/// Clamps a scroll speed away from zero, keeping its sign.
fn scroll_speed(value: f64) -> f64 {
    if value < 0.0 {
        value.min(-MIN_SCROLL_SPEED)
    } else {
        value.max(MIN_SCROLL_SPEED)
    }
}

/// A timescale group: speed changes that map seconds to scroll distance.
///
/// Positions are referred to by marker index; `None` means before the first
/// marker, where the speed is 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    markers: Vec<Marker>,
    has_scroll: bool,
}

impl Timeline {
    /// A group with no changes, where distance is plain time.
    #[must_use]
    pub fn identity() -> Self {
        Self::default()
    }

    /// Builds a group from its changes in chain order.
    ///
    /// # Errors
    ///
    /// Returns [`TimelineError::Value`] for non-finite values or overshooting
    /// eases, and [`TimelineError::Order`] when a change starts before the one
    /// it follows.
    pub fn new(changes: &[Change], tempo: &Tempo) -> Result<Self, TimelineError> {
        let mut markers: Vec<Marker> = Vec::with_capacity(changes.len());
        let mut has_scroll = false;
        for &change in changes {
            let valid = change.beat.is_finite()
                && change.scale.is_finite()
                && change.skip.is_finite()
                && change.ease.overshoot() == 0.0;
            if !valid {
                return Err(TimelineError::Value);
            }
            let start = tempo.time(change.beat);
            if markers.last().is_some_and(|m| start < m.start) {
                return Err(TimelineError::Order);
            }
            if let Some(last) = markers.last_mut() {
                last.end = start;
            }
            has_scroll |= change.transition == Transition::Scroll;
            markers.push(Marker {
                change,
                start,
                end: start,
                skip: change.skip * SECONDS_PER_MINUTE / tempo.bpm(change.beat),
                position: 0.0,
                scroll_skip: 0.0,
                run: 0,
                run_end: None,
            });
        }
        let mut timeline = Self {
            markers,
            has_scroll,
        };
        timeline.prepare();
        Ok(timeline)
    }

    /// Fills in positions, scroll skips and runs.
    fn prepare(&mut self) {
        let mut run = 0;
        for i in 0..self.markers.len() {
            let skip = self.markers[i].skip;
            let scroll = skip / scroll_speed(self.markers[i].change.scale);
            let (position, scroll_skip) = match i.checked_sub(1) {
                None => (self.markers[i].start + skip, scroll),
                Some(p) => {
                    let prior = &self.markers[p];
                    let area = self.integral(Some(p), prior.start, prior.end, true);
                    (prior.position + area + skip, prior.scroll_skip + scroll)
                }
            };
            if i > 0 && self.markers[i].change.transition != self.markers[run].change.transition {
                self.markers[run].run_end = Some(i);
                run = i;
            }
            let marker = &mut self.markers[i];
            marker.position = position;
            marker.scroll_skip = scroll_skip;
            marker.run = run;
        }
    }

    /// The markers in chain order.
    #[must_use]
    pub fn markers(&self) -> &[Marker] {
        &self.markers
    }

    /// The last marker that has started by `now`.
    #[must_use]
    pub fn locate(&self, now: f64) -> Option<usize> {
        self.markers
            .partition_point(|m| m.start <= now)
            .checked_sub(1)
    }

    /// The next marker's speed, when the marker eases toward it.
    fn target_speed(&self, at: usize) -> Option<f64> {
        self.markers.get(at + 1).map(|m| m.change.scale)
    }

    /// The scroll distance covered by marker `at` from `left` to `right`.
    fn integral(&self, at: Option<usize>, left: f64, right: f64, compact: bool) -> f64 {
        let Some(at) = at else { return right - left };
        let m = &self.markers[at];
        let Some(v1) = self.target_speed(at) else {
            return m.change.scale * (right - left);
        };
        let integrate = if compact { integrate_eased } else { integrate };
        integrate(
            m.change.scale,
            v1,
            m.change.ease,
            m.start,
            m.end,
            left,
            right,
        )
    }

    /// The note speed at `now` within marker `at`.
    fn speed_in(&self, at: Option<usize>, now: f64) -> f64 {
        let Some(at) = at else { return 1.0 };
        let m = &self.markers[at];
        match self.target_speed(at) {
            None => m.change.scale,
            Some(v1) => speed_at(m.change.scale, v1, m.change.ease, m.start, m.end, now),
        }
    }

    /// The note speed at `now`.
    #[must_use]
    pub fn speed(&self, now: f64) -> f64 {
        self.speed_in(self.locate(now), now)
    }

    /// Whether notes are hidden at `now`.
    #[must_use]
    pub fn hides_notes(&self, now: f64) -> bool {
        self.locate(now)
            .is_some_and(|i| self.markers[i].change.hide)
    }

    /// The scroll position at `now` within marker `at`.
    fn coordinate(&self, at: Option<usize>, now: f64) -> f64 {
        let Some(at) = at else { return now };
        let m = &self.markers[at];
        // Integrate from the nearer endpoint to reduce rounding near a hit.
        match self.markers.get(at + 1) {
            Some(next) if now - m.start > m.end - now => {
                next.position - next.skip - self.integral(Some(at), now, m.end, true)
            }
            _ => m.position + self.integral(Some(at), m.start, now, true),
        }
    }

    /// The scroll position at `now`.
    #[must_use]
    pub fn position(&self, now: f64) -> f64 {
        self.coordinate(self.locate(now), now)
    }

    /// The first marker of the run holding `at`.
    fn run(&self, at: Option<usize>) -> Option<usize> {
        at.map(|i| self.markers[i].run)
    }

    /// Whether marker `at` scrolls by scroll speed.
    fn is_scroll(&self, at: Option<usize>) -> bool {
        at.is_some_and(|i| self.markers[i].change.transition == Transition::Scroll)
    }

    /// Scroll-speed seconds from `now` in `at` to `end` in `end_at`.
    fn scroll_width(&self, at: Option<usize>, now: f64, end_at: Option<usize>, end: f64) -> f64 {
        let skip = |i: Option<usize>| i.map_or(0.0, |i| self.markers[i].scroll_skip);
        end - now + (skip(end_at) - skip(at))
    }

    /// The distance change across one piece of a single run.
    fn piece_summary(
        &self,
        at: Option<usize>,
        start: f64,
        end_at: Option<usize>,
        end: f64,
    ) -> RunSummary {
        if self.is_scroll(at) {
            let left = scroll_speed(self.speed_in(at, start));
            let right = scroll_speed(self.speed_in(end_at, end));
            let width = self.scroll_width(at, start, end_at, end);
            RunSummary {
                ratio: left / right,
                forward: left * width,
                backward: right * width,
            }
        } else {
            let distance = self.coordinate(end_at, end) - self.coordinate(at, start);
            RunSummary {
                ratio: 1.0,
                forward: distance,
                backward: distance,
            }
        }
    }

    /// The distance across runs with different transitions.
    fn mixed_run_distance(
        &self,
        at: Option<usize>,
        now: f64,
        target: Option<usize>,
        hit: f64,
    ) -> f64 {
        let ordinal = |i: Option<usize>| i.map_or(0, |i| i + 1);
        let reverse = now > hit || (now.total_cmp(&hit).is_eq() && ordinal(at) > ordinal(target));
        let (mut left_at, mut left, right_at, right) = if reverse {
            (target, hit, at, now)
        } else {
            (at, now, target, hit)
        };
        let target_run = self.run(right_at);
        let mut total = RunSummary::IDENTITY;
        while self.run(left_at) != target_run {
            let boundary = match self.run(left_at) {
                None => 0,
                Some(run) => match self.markers[run].run_end {
                    Some(end) => end,
                    None => break,
                },
            };
            let boundary_time = self.markers[boundary].start;
            total = total.then(self.piece_summary(left_at, left, Some(boundary), boundary_time));
            left_at = Some(boundary);
            left = boundary_time;
        }
        total = total.then(self.piece_summary(left_at, left, right_at, right));
        if reverse {
            -total.backward
        } else {
            total.forward
        }
    }

    /// The scroll distance from `now` to a note hit at `hit`.
    ///
    /// The note reaches the judge line when this is zero. Positive values mean
    /// the note is still approaching.
    #[must_use]
    pub fn distance(&self, now: f64, hit: f64) -> f64 {
        let at = self.locate(now);
        let target = self.locate(hit);
        let value = if self.has_scroll && self.run(at) != self.run(target) {
            self.mixed_run_distance(at, now, target, hit)
        } else if self.is_scroll(at) {
            scroll_speed(self.speed_in(at, now)) * self.scroll_width(at, now, target, hit)
        } else if at == target {
            self.integral(at, now, hit, false)
        } else {
            self.coordinate(target, hit) - self.coordinate(at, now)
        };
        value.clamp(-DISTANCE_LIMIT, DISTANCE_LIMIT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
    }

    fn change(beat: f64, scale: f64) -> Change {
        Change {
            beat,
            scale,
            ..Change::default()
        }
    }

    #[test]
    fn tempo_round_trips() {
        let tempo = Tempo::new([(8.0, 60.0), (0.0, 120.0)]);
        assert!(close(tempo.time(8.0), 4.0));
        assert!(close(tempo.time(10.0), 6.0));
        assert!(close(tempo.time(-2.0), -1.0));
        for beat in [-3.0, 0.0, 3.5, 8.0, 20.0] {
            assert!(close(tempo.beat(tempo.time(beat)), beat));
        }
        assert!(close(Tempo::new([(0.0, -5.0)]).bpm(3.0), DEFAULT_BPM));
    }

    #[test]
    fn identity_is_time() {
        let line = Timeline::identity();
        assert!(close(line.distance(1.0, 3.5), 2.5));
        assert!(close(line.distance(3.5, 1.0), -2.5));
    }

    #[test]
    fn constant_scale_and_skip() {
        let tempo = Tempo::new([(0.0, 60.0)]);
        let mut fast = change(2.0, 2.0);
        fast.skip = 1.0;
        let line = Timeline::new(&[change(0.0, 1.0), fast], &tempo).unwrap();
        // 1 s at speed 1, a 1 s skip, then 1 s at speed 2.
        assert!(close(line.distance(1.0, 3.0), 1.0 + 1.0 + 2.0));
        assert!(close(line.distance(2.5, 3.0), 1.0));
        assert!(close(line.position(3.0), 2.0 + 1.0 + 2.0));
    }

    #[test]
    fn eased_distance_matches_numeric_integral() {
        let tempo = Tempo::new([(0.0, 60.0)]);
        let mut a = change(0.0, 0.5);
        a.ease = Ease::InOutSine;
        let line = Timeline::new(&[a, change(4.0, 3.0)], &tempo).unwrap();
        let n = 40_000;
        let sum: f64 = (0..n)
            .map(|i| line.speed(0.5 + 5.0 * (f64::from(i) + 0.5) / f64::from(n)))
            .sum::<f64>()
            * 5.0
            / f64::from(n);
        assert!((line.distance(0.5, 5.5) - sum).abs() < 1e-6);
        assert!(close(line.distance(5.5, 0.5), -line.distance(0.5, 5.5)));
    }

    #[test]
    fn scroll_runs_join_continuously() {
        let tempo = Tempo::new([(0.0, 60.0)]);
        let mut scroll = change(2.0, 2.0);
        scroll.transition = Transition::Scroll;
        let line = Timeline::new(&[change(0.0, 1.0), scroll, change(4.0, 1.0)], &tempo).unwrap();
        // A scroll run moves notes at the current speed for the remaining time.
        assert!(close(line.distance(2.5, 3.0), 1.0));
        // Crossing runs chains each run's distance at its boundary.
        let near = line.distance(1.999_999, 5.0);
        let at = line.distance(2.0, 5.0);
        assert!((near - at).abs() < 1e-4, "{near} vs {at}");
        assert!(line.distance(0.0, 5.0) > line.distance(1.0, 5.0));
    }

    #[test]
    fn rejects_bad_changes() {
        let tempo = Tempo::default();
        assert_eq!(
            Timeline::new(&[change(4.0, 1.0), change(2.0, 1.0)], &tempo),
            Err(TimelineError::Order)
        );
        let mut back = change(0.0, 1.0);
        back.ease = Ease::InBack;
        assert_eq!(Timeline::new(&[back], &tempo), Err(TimelineError::Value));
        assert!(Timeline::new(&[change(f64::NAN, 1.0)], &tempo).is_err());
    }

    #[test]
    fn hides_notes_while_active() {
        let tempo = Tempo::new([(0.0, 60.0)]);
        let mut hide = change(1.0, 1.0);
        hide.hide = true;
        let line = Timeline::new(&[hide, change(2.0, 1.0)], &tempo).unwrap();
        assert!(!line.hides_notes(0.5));
        assert!(line.hides_notes(1.5));
        assert!(!line.hides_notes(2.5));
    }
}
