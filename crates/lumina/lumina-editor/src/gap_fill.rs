//! Fill Area with Slide of the chart context menu: SLIDEs over the free lanes of a dragged-out
//! area.
//!
//! The area is the last Select-tool drag. Its lanes that no HOLD or SLIDE covers are filled with
//! one SLIDE that follows the edges of those notes: a begin, an end, and invisible control points
//! between. Where a note splits the free lanes in two, it fills the wider part. An empty area gets
//! one SLIDE exactly its size, so a measure-long block needs no measuring by hand.

// Rust guideline compliant 2026-10-09

use std::collections::BTreeSet;
use std::mem;

use chunithm_charting::model::{FIELD_LANES, LongAttribute, Note, NoteKind};

use crate::curved_slide::SampledPoint;

/// Height of a `SLIDE` point; see [`SampledPoint::height`].
const SLIDE_HEIGHT: i32 = 200;

/// The area to fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    /// First lane inside the area and the first lane right of it.
    pub lanes: (i32, i32),
    /// First and last tick of the area.
    pub ticks: (i32, i32),
}

/// A HOLD or SLIDE as its `(tick, x, width)` nodes, curve control points left out.
type Obstacle = Vec<(i32, i32, i32)>;

/// The SLIDE filling the lanes of `area` that no HOLD or SLIDE of `notes` covers, as its
/// points in tick order; more than one only where every lane of the area is covered for a while. The gaps are measured at every `snap` step and wherever a node
/// of a long note lies.
#[must_use]
pub fn fill(notes: &[Note], area: Area, snap: i32) -> Vec<Vec<SampledPoint>> {
    let low = area.lanes.0.clamp(0, FIELD_LANES);
    let high = area.lanes.1.clamp(low, FIELD_LANES);
    let (start, end) = (
        area.ticks.0.min(area.ticks.1),
        area.ticks.0.max(area.ticks.1),
    );
    if high <= low || end <= start {
        return Vec::new();
    }
    let obstacles: Vec<Obstacle> = notes
        .iter()
        .filter(|root| matches!(root.kind, NoteKind::Hold | NoteKind::Slide))
        .map(|root| {
            std::iter::once(root)
                .chain(&root.children)
                .filter(|n| n.long_attribute != LongAttribute::CurveControl)
                .map(|n| (n.tick.0, n.x, n.width))
                .collect::<Obstacle>()
        })
        .filter(|nodes| {
            let (first, last) = (
                nodes.first().map_or(0, |n| n.0),
                nodes.last().map_or(0, |n| n.0),
            );
            nodes.len() >= 2 && first <= end && last >= start
        })
        .collect();

    let mut ticks: BTreeSet<i32> = (start..end)
        .step_by(usize::try_from(snap.max(1)).unwrap_or(1))
        .collect();
    ticks.insert(end);
    for nodes in &obstacles {
        for &(tick, ..) in nodes {
            ticks.insert(tick);
        }
        // A tick either side of the ends, so the gap changes at once where a note starts or stops.
        if let (Some(first), Some(last)) = (nodes.first(), nodes.last()) {
            ticks.insert(first.0 - 1);
            ticks.insert(last.0 + 1);
        }
    }
    let ticks = ticks.into_iter().filter(|&t| (start..=end).contains(&t));

    // One slide follows the gap: from the gap it covered, it takes the free run it overlaps most,
    // or the widest when the gap jumps across a note, so it keeps one begin and one end with only
    // invisible control points between. It ends only where no lane of the area is free.
    let mut slides = Vec::new();
    let mut current: Vec<SampledPoint> = Vec::new();
    for tick in ticks {
        let runs = free_runs(&obstacles, low, high, tick);
        let overlap = |&(x, width): &(i32, i32)| {
            current.last().map_or(0, |last| {
                (last.x + last.width).min(x + width) - last.x.max(x)
            })
        };
        let best = runs
            .iter()
            .copied()
            .filter(|run| overlap(run) > 0)
            .max_by_key(|run| (overlap(run), run.1))
            .or_else(|| runs.iter().copied().max_by_key(|run| run.1));
        match best {
            Some(run) => current.push(point(run, tick)),
            None => slides.push(mem::take(&mut current)),
        }
    }
    slides.push(current);
    slides
        .into_iter()
        .filter(|s| s.len() >= 2)
        .map(|s| simplify(&s))
        .collect()
}

/// A SLIDE point over `(x, width)` at `tick`.
fn point((x, width): (i32, i32), tick: i32) -> SampledPoint {
    SampledPoint {
        x,
        width,
        tick,
        height: SLIDE_HEIGHT,
        step: false,
    }
}

/// The `(x, width)` runs of lanes in `low..high` that no obstacle covers at `tick`.
#[expect(clippy::cast_possible_truncation, reason = "lanes are small")]
fn free_runs(obstacles: &[Obstacle], low: i32, high: i32, tick: i32) -> Vec<(i32, i32)> {
    let mut free = [true; FIELD_LANES as usize];
    for nodes in obstacles {
        let Some((left, width)) = span_in(nodes, tick) else {
            continue;
        };
        let from = (left.floor() as i32).max(low);
        let to = ((left + width).ceil() as i32).min(high);
        for lane in from..to {
            free[lane as usize] = false;
        }
    }
    let mut runs = Vec::new();
    let mut lane = low;
    while lane < high {
        if free[lane as usize] {
            let begin = lane;
            while lane < high && free[lane as usize] {
                lane += 1;
            }
            runs.push((begin, lane - begin));
        } else {
            lane += 1;
        }
    }
    runs
}

/// The `(left lane, width)` the long note through `nodes` covers at `tick`.
#[expect(clippy::cast_precision_loss, reason = "ticks and lanes are small")]
fn span_in(nodes: &[(i32, i32, i32)], tick: i32) -> Option<(f32, f32)> {
    nodes.windows(2).find_map(|pair| {
        let [(t0, x0, w0), (t1, x1, w1)] = *pair else {
            return None;
        };
        if !(t0 <= tick && tick <= t1) {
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

/// `points` less those whose both edges lie on the straight line between their neighbours.
fn simplify(points: &[SampledPoint]) -> Vec<SampledPoint> {
    let mut kept: Vec<SampledPoint> = Vec::with_capacity(points.len());
    for (i, p) in points.iter().enumerate() {
        if let (Some(a), Some(c)) = (kept.last(), points.get(i + 1)) {
            let between = |va: i32, vb: i32, vc: i32| {
                i64::from(vb - va) * i64::from(c.tick - a.tick)
                    == i64::from(vc - va) * i64::from(p.tick - a.tick)
            };
            if between(a.x, p.x, c.x) && between(a.x + a.width, p.x + p.width, c.x + c.width) {
                continue;
            }
        }
        kept.push(*p);
    }
    kept
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::Tick;

    use super::*;

    const AREA: Area = Area {
        lanes: (0, 16),
        ticks: (0, 1920),
    };
    const AREA_TWO_MEASURES: Area = Area {
        lanes: (0, 16),
        ticks: (0, 3840),
    };

    fn long(kind: NoteKind, nodes: &[(i32, i32, i32)]) -> Note {
        let [first, rest @ ..] = nodes else {
            panic!("no nodes")
        };
        let mut root = Note::new(kind, LongAttribute::Begin, Tick(first.0), first.1, first.2);
        for (i, &(tick, x, width)) in rest.iter().enumerate() {
            let attribute = if i + 1 == rest.len() {
                LongAttribute::End
            } else {
                LongAttribute::Control
            };
            root.children
                .push(Note::new(kind, attribute, Tick(tick), x, width));
        }
        root
    }

    fn shape(slide: &[SampledPoint]) -> Vec<(i32, i32, i32)> {
        slide.iter().map(|p| (p.tick, p.x, p.width)).collect()
    }

    #[test]
    fn empty_area_is_one_slide_its_size() {
        let slides = fill(
            &[],
            Area {
                lanes: (4, 12),
                ticks: (960, 2880),
            },
            480,
        );
        assert_eq!(slides.len(), 1);
        assert_eq!(shape(&slides[0]), [(960, 4, 8), (2880, 4, 8)]);
    }

    #[test]
    fn fills_beside_a_hold() {
        let hold = long(NoteKind::Hold, &[(0, 0, 4), (1920, 0, 4)]);
        let slides = fill(&[hold], AREA, 480);
        assert_eq!(slides.len(), 1);
        assert_eq!(shape(&slides[0]), [(0, 4, 12), (1920, 4, 12)]);
    }

    #[test]
    fn fills_between_two_slides_following_their_edges() {
        let left = long(NoteKind::Slide, &[(0, 0, 2), (1920, 4, 2)]);
        let right = long(NoteKind::Slide, &[(0, 14, 2), (1920, 10, 2)]);
        let slides = fill(&[left, right], AREA, 480);
        assert_eq!(slides.len(), 1, "{slides:?}");
        assert_eq!(shape(&slides[0]), [(0, 2, 12), (1920, 6, 4)]);
    }

    #[test]
    fn a_note_in_the_middle_leaves_one_slide_on_one_side() {
        let middle = long(NoteKind::Slide, &[(0, 6, 4), (1920, 6, 4)]);
        let slides = fill(&[middle], AREA, 480);
        assert_eq!(slides.len(), 1, "{slides:?}");
        assert!(
            [0, 10].contains(&slides[0][0].x) && slides[0].iter().all(|p| p.width == 6),
            "{slides:?}"
        );
        assert_eq!(slides[0].len(), 2);
    }

    #[test]
    fn the_gap_narrows_at_once_where_a_hold_starts() {
        let hold = long(NoteKind::Hold, &[(960, 0, 8), (1920, 0, 8)]);
        let slides = fill(&[hold], AREA, 480);
        assert_eq!(slides.len(), 1);
        assert_eq!(
            shape(&slides[0]),
            [(0, 0, 16), (959, 0, 16), (960, 8, 8), (1920, 8, 8)]
        );
    }

    #[test]
    fn a_staircase_gets_one_slide_with_only_control_points_between() {
        let mut notes = Vec::new();
        for half in 0..4 {
            for (k, x) in [0, 4, 12, 8].into_iter().enumerate() {
                let tick = half * 960 + i32::try_from(k).unwrap() * 240;
                notes.push(long(NoteKind::Slide, &[(tick, x, 4), (tick + 240, x, 4)]));
            }
        }
        let slides = fill(&notes, AREA_TWO_MEASURES, 120);
        assert_eq!(slides.len(), 1, "{slides:?}");
        assert_eq!(
            (slides[0][0].tick, slides[0].last().map(|p| p.tick)),
            (0, Some(3840))
        );
    }

    #[test]
    fn every_slide_rises_and_stays_in_the_area() {
        let notes = [
            long(NoteKind::Slide, &[(100, 2, 3), (700, 9, 3), (1500, 1, 5)]),
            long(NoteKind::Hold, &[(480, 12, 2), (1200, 12, 2)]),
        ];
        let area = Area {
            lanes: (1, 15),
            ticks: (0, 1920),
        };
        for slide in fill(&notes, area, 240) {
            assert!(slide.windows(2).all(|w| w[0].tick < w[1].tick), "{slide:?}");
            assert!(
                slide
                    .iter()
                    .all(|p| p.width >= 1 && p.x >= 1 && p.x + p.width <= 15),
                "{slide:?}"
            );
        }
    }
}
