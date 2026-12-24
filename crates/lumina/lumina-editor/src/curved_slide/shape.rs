//! Whole-curve shape operations of the Curved SLIDE editor: the wave preset, flips, stretches,
//! extending, and fitting fewer notes to an existing slide.

// Rust guideline compliant 2026-10-09

use chunithm_charting::model::{Note, NoteKind};

use super::{Anchor, CONTROL_LANE_LIMIT, CurvePreset, CurvedSlide, LANES, StepMode};

/// Lanes a simplified slide's edges may stray from the notes it replaces.
const SIMPLIFY_TOLERANCE: f32 = 1.0;

impl CurvedSlide {
    /// Reshapes the curve into a wave of `delta` more half-waves (fewer when negative), at
    /// least one, swinging between the first anchor's lane and the second's.
    ///
    /// Widths and heights taper from the first anchor to the last, and every half-wave gets an
    /// S-curve.
    #[expect(clippy::cast_precision_loss, reason = "ticks and lanes are small")]
    pub fn wave(&mut self, delta: i32) {
        let n = self.anchors.len() as i32;
        let (first, last) = (
            self.anchors[0].clone(),
            self.anchors[self.anchors.len() - 1].clone(),
        );
        let span = last.tick - first.tick;
        let halves = (n - 1 + delta).max(1).min(span.abs().max(1));
        let swing = self.anchors[1].x;
        self.anchors = (0..=halves)
            .map(|k| {
                let f = k as f32 / halves as f32;
                let lerp = |a: i32, b: i32| (a as f32 + (b - a) as f32 * f).round() as i32;
                let width = lerp(first.width, last.width).clamp(1, LANES);
                let x = if k % 2 == 0 { first.x } else { swing };
                Anchor {
                    tick: if k == halves {
                        last.tick
                    } else {
                        first.tick + lerp(0, span)
                    },
                    x: x.clamp(0, LANES - width),
                    width,
                    height: lerp(first.height, last.height),
                    handle_in: (0.0, 0.0),
                    handle_out: (0.0, 0.0),
                    smooth: true,
                    width_out: 0.0,
                    width_in: 0.0,
                }
            })
            .collect();
        self.apply_preset(CurvePreset::SCurve);
    }

    /// Mirrors the curve and its copies across the 16-lane field center.
    pub fn flip_lanes(&mut self) {
        for a in &mut self.anchors {
            a.x = (LANES - a.x - a.width).clamp(0, LANES - a.width);
            a.handle_in.0 = -a.handle_in.0;
            a.handle_out.0 = -a.handle_out.0;
        }
        for copy in &mut self.copies {
            copy.offset.dx = (-copy.offset.dx.0, -copy.offset.dx.1);
        }
        self.invalidate();
    }

    /// Reverses the curve in time, mapping each tick `t` to `sum - t`; `sum` is the begin plus
    /// the end tick to reverse a slide in place.
    pub fn reverse_time(&mut self, sum: i32) {
        self.anchors.reverse();
        for a in &mut self.anchors {
            a.tick = sum - a.tick;
            let (h_in, h_out) = (a.handle_in, a.handle_out);
            a.handle_in = (h_out.0, -h_out.1);
            a.handle_out = (h_in.0, -h_in.1);
            std::mem::swap(&mut a.width_in, &mut a.width_out);
        }
        for copy in &mut self.copies {
            copy.offset.delta_time = -copy.offset.delta_time;
            copy.offset.dx = (copy.offset.dx.1, copy.offset.dx.0);
        }
        self.invalidate();
    }

    /// Stretches the curve away from `origin` `(tick, lane)` by `scale` `(lanes, ticks)`; a
    /// tick scale above zero keeps the anchors in order.
    #[expect(clippy::cast_precision_loss, reason = "ticks and lanes are small")]
    pub fn scale(&mut self, origin: (i32, f32), (sx, sy): (f32, f32)) {
        let ascending = self.end_tick() >= self.begin_tick();
        let mut previous: Option<i32> = None;
        for a in &mut self.anchors {
            let mut tick = origin.0 + ((a.tick - origin.0) as f32 * sy).round() as i32;
            if let Some(previous) = previous {
                tick = if ascending {
                    tick.max(previous + 1)
                } else {
                    tick.min(previous - 1)
                };
            }
            previous = Some(tick);
            let center = origin.1 + (a.center().0 - origin.1) * sx;
            a.tick = tick;
            a.x = ((center - a.width as f32 * 0.5).round() as i32).clamp(0, LANES - a.width);
            let limit = |h: (f32, f32)| {
                (
                    (h.0 * sx).clamp(-CONTROL_LANE_LIMIT, CONTROL_LANE_LIMIT),
                    h.1 * sy,
                )
            };
            a.handle_in = limit(a.handle_in);
            a.handle_out = limit(a.handle_out);
        }
        for segment in 0..self.anchors.len() - 1 {
            self.clamp_segment_handles(segment);
        }
        for copy in &mut self.copies {
            copy.offset.delta_time = (copy.offset.delta_time as f32 * sy).round() as i32;
            let (d0, d1) = copy.offset.dx;
            copy.offset.dx = (
                (d0 as f32 * sx).round() as i32,
                (d1 as f32 * sx).round() as i32,
            );
        }
        self.invalidate();
    }

    /// Adds an anchor past the end as far as the last segment is long, at the end's lane, and
    /// makes the old end a smooth anchor through which the curve continues.
    #[expect(clippy::cast_precision_loss, reason = "ticks are small")]
    pub fn extend(&mut self) {
        let n = self.anchors.len();
        let span = self.anchors[n - 1].tick - self.anchors[n - 2].tick;
        let end = &mut self.anchors[n - 1];
        end.smooth = true;
        end.handle_out = (-end.handle_in.0, -end.handle_in.1);
        let next = Anchor {
            tick: end.tick + span,
            handle_in: (0.0, -span as f32 * 0.5),
            handle_out: (0.0, 0.0),
            width_out: 0.0,
            width_in: 0.0,
            ..end.clone()
        };
        self.anchors.push(next);
        self.clamp_segment_handles(n - 1);
        self.invalidate();
    }

    /// The curve fitted to the slide `note` when it takes fewer notes and keeps both edges
    /// within a lane of the notes in `note`; steps follow the snap interval `snap`.
    ///
    /// Returns `None` for an `AIR-SLIDE` whose heights vary, which the fit would flatten.
    #[must_use]
    pub fn simplify(note: &Note, snap: i32) -> Option<Self> {
        let all = || std::iter::once(note).chain(&note.children);
        if note.kind == NoteKind::AirSlide && all().any(|n| n.height != note.height) {
            return None;
        }
        let mut slide = Self::from_note(note)?;
        if slide.step_mode == StepMode::Snap && slide.step_interval.is_none() {
            slide.step_interval = Some(snap);
        }
        let interval = slide.step_interval.unwrap_or(snap);
        let points = slide.sample_elements(interval);
        if points.len() > note.children.len() {
            return None;
        }
        let old: Vec<(i32, i32, i32)> = all().map(|n| (n.tick.0, n.x, n.width)).collect();
        let new: Vec<(i32, i32, i32)> = points.iter().map(|p| (p.tick, p.x, p.width)).collect();
        if !(follows(&old, &new) && follows(&new, &old)) {
            return None;
        }
        slide.elements = Some(points.into());
        slide.last_snap = interval;
        Some(slide)
    }
}

/// Whether the slide through `points` `(tick, x, width)` keeps both edges within
/// `SIMPLIFY_TOLERANCE` lanes of the slide through `other` at each of its ticks.
#[expect(clippy::cast_precision_loss, reason = "lanes are small")]
fn follows(points: &[(i32, i32, i32)], other: &[(i32, i32, i32)]) -> bool {
    points.iter().all(|&(tick, x, width)| {
        span_in(other, tick).is_some_and(|(left, w)| {
            (left - x as f32).abs() <= SIMPLIFY_TOLERANCE
                && (left + w - (x + width) as f32).abs() <= SIMPLIFY_TOLERANCE
        })
    })
}

/// The `(left lane, width)` the slide `note` covers at `tick`, interpolated between its notes.
#[must_use]
pub fn slide_span_at(note: &Note, tick: i32) -> Option<(f32, f32)> {
    let points: Vec<(i32, i32, i32)> = std::iter::once(note)
        .chain(&note.children)
        .map(|n| (n.tick.0, n.x, n.width))
        .collect();
    span_in(&points, tick)
}

/// The `(left lane, width)` the slide through `points` `(tick, x, width)` covers at `tick`.
#[expect(clippy::cast_precision_loss, reason = "ticks and lanes are small")]
fn span_in(points: &[(i32, i32, i32)], tick: i32) -> Option<(f32, f32)> {
    points.windows(2).find_map(|pair| {
        let [(t0, x0, w0), (t1, x1, w1)] = *pair else {
            return None;
        };
        if !(t0.min(t1) <= tick && tick <= t0.max(t1)) {
            return None;
        }
        let f = if t1 == t0 {
            1.0
        } else {
            (tick - t0) as f32 / (t1 - t0) as f32
        };
        Some((
            x0 as f32 + (x1 - x0) as f32 * f,
            w0 as f32 + (w1 - w0) as f32 * f,
        ))
    })
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::{LongAttribute, Tick};

    use super::super::SampledPoint;
    use super::*;

    fn point(tick: i32, x: i32, width: i32, long_attribute: LongAttribute) -> Note {
        let mut note = Note::new(NoteKind::Slide, long_attribute, Tick(tick), x, width);
        note.height = 200;
        note
    }

    fn sampled(slide: &CurvedSlide) -> Vec<SampledPoint> {
        slide.sample_elements(480)
    }

    #[test]
    fn wave_adds_and_removes_half_waves() {
        let mut slide = CurvedSlide::new(0);
        slide.wave(1);
        let xs: Vec<i32> = slide.anchors.iter().map(|a| a.x).collect();
        assert_eq!(xs, [0, 12, 0]);
        assert_eq!(
            slide.anchors.iter().map(|a| a.tick).collect::<Vec<_>>(),
            [0, 240, 480]
        );
        slide.wave(2);
        assert_eq!(slide.anchors.len(), 5);
        slide.wave(-10);
        assert_eq!(slide.anchors.len(), 2);
    }

    #[test]
    fn flip_and_reverse_are_their_own_inverse() {
        let mut slide = CurvedSlide::new(0);
        slide.wave(2);
        slide.add_copy();
        let original = slide.clone();
        slide.flip_lanes();
        assert_eq!(
            slide.anchors[0].x,
            LANES - original.anchors[0].x - original.anchors[0].width
        );
        assert_eq!(slide.copies[0].offset.dx, (-4, -4));
        slide.flip_lanes();
        assert_eq!(slide, original);
        slide.reverse_time(480);
        assert_eq!(slide.anchors[0].tick, 0);
        assert_eq!(
            slide.anchors[0].x,
            original.anchors[original.anchors.len() - 1].x
        );
        slide.reverse_time(480);
        assert_eq!(slide, original);
    }

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test lanes are small")]
    fn reversed_curve_samples_the_same_path_backwards() {
        let mut slide = CurvedSlide::new(0);
        let forward = sampled(&slide);
        slide.reverse_time(480);
        let backward: Vec<(i32, i32, i32)> = sampled(&slide)
            .iter()
            .map(|p| (p.tick, p.x, p.width))
            .collect();
        for p in &forward {
            let (left, _) = span_in(&backward, 480 - p.tick).unwrap();
            assert!((left - p.x as f32).abs() <= 1.0, "{p:?}");
        }
    }

    #[test]
    fn scale_doubles_length_and_keeps_order() {
        let mut slide = CurvedSlide::new(0);
        slide.wave(1);
        slide.scale((0, 2.0), (1.0, 2.0));
        assert_eq!(
            slide.anchors.iter().map(|a| a.tick).collect::<Vec<_>>(),
            [0, 480, 960]
        );
        slide.scale((0, 2.0), (1.0, 0.0001));
        assert_eq!(
            slide.anchors.iter().map(|a| a.tick).collect::<Vec<_>>(),
            [0, 1, 2]
        );
    }

    #[test]
    fn extend_continues_from_the_end() {
        let mut slide = CurvedSlide::new(0);
        slide.extend();
        let end = &slide.anchors[2];
        assert_eq!((end.tick, end.x, end.width), (960, 12, 4));
        assert!(slide.anchors[1].smooth);
        assert_eq!(slide.anchors[1].handle_out, (0.0, 240.0));
    }

    #[test]
    fn span_interpolates_between_notes() {
        let mut note = point(0, 0, 4, LongAttribute::Begin);
        note.children = vec![point(480, 8, 2, LongAttribute::End)];
        assert_eq!(slide_span_at(&note, 240), Some((4.0, 3.0)));
        assert_eq!(slide_span_at(&note, 481), None);
    }

    #[test]
    fn simplify_takes_fewer_notes_within_a_lane() {
        // A straight run drawn with a note every 40 ticks.
        let mut note = point(0, 2, 4, LongAttribute::Begin);
        note.children = (1..=12)
            .map(|i| point(i * 40, 2, 4, LongAttribute::Control))
            .collect();
        note.children.last_mut().unwrap().long_attribute = LongAttribute::End;
        let slide = CurvedSlide::simplify(&note, 480).expect("a straight line simplifies");
        assert!(slide.elements().len() < 13);
        assert_eq!(slide.replacing, Some(note.id));
        // Two notes cannot get fewer.
        let mut short = point(0, 0, 4, LongAttribute::Begin);
        short.children = vec![point(480, 8, 4, LongAttribute::End)];
        assert!(CurvedSlide::simplify(&short, 480).is_none());
    }
}
