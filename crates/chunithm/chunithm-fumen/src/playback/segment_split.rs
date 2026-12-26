//! Splits a note's path segment where it crosses the judgment line.

use super::{CompiledChart, PathNode};
/// Segments up to this long are not split, in seconds.
const SHORTEST_SPLIT_SECONDS: f64 = 1e-6;

/// One or two sub-segments produced by splitting a path segment `(a, b)` at `t = visual_time` (`pg = 0.0`).
///
/// Matches `chusanApp.exe` `AirSlide` (`0x00c4076e..0x00c409d5`) and `AirLadder`
/// (`0x00c42da2..0x00c42f96`): when a segment straddles `visual_time` under a scroll-speed
/// modifier (`SFL`), past vertices scroll at `1.0x` (`apply_past = 0`) while future vertices
/// scroll at the integrated `SFL` rate. Splitting at `raw_dt = 0` (`ratio = (visual_time - a.time)
/// / (b.time - a.time)`, `pg_mid = 0.0`) preserves exact lane/width/height at the judgment plane.
#[derive(Debug, Clone, Copy)]
pub struct SplitSegment {
    pub pg0: f64,
    pub l0: f64,
    pub w0: f64,
    pub y0: f64,
    pub t0: f64,
    pub pg1: f64,
    pub l1: f64,
    pub w1: f64,
    pub y1: f64,
    pub t1: f64,
    pub starts_at_a: bool,
}

/// Splits the path segment `(a, b)` at `visual_time`; returns the pieces and how many are used.
#[must_use]
pub fn split_path_segment_at_judge(
    chart: &CompiledChart,
    a: PathNode,
    b: PathNode,
    y_a: f64,
    y_b: f64,
    visual_time: f64,
    high_division: f64,
) -> ([SplitSegment; 2], usize) {
    let progress_a = chart.note_progress(a.timeline, a.note_speed, visual_time, a.time, high_division);
    let progress_b = chart.note_progress(b.timeline, b.note_speed, visual_time, b.time, high_division);
    let delta_time = b.time - a.time;
    if a.time < visual_time && b.time > visual_time && delta_time > SHORTEST_SPLIT_SECONDS {
        let ratio = ((visual_time - a.time) / delta_time).clamp(0.0, 1.0);
        let l_mid = a.lane + (b.lane - a.lane) * ratio;
        let w_mid = a.width + (b.width - a.width) * ratio;
        let y_mid = y_a + (y_b - y_a) * ratio;
        let past = SplitSegment {
            pg0: progress_a,
            l0: a.lane,
            w0: a.width,
            y0: y_a,
            t0: a.time,
            pg1: 0.0,
            l1: l_mid,
            w1: w_mid,
            y1: y_mid,
            t1: visual_time,
            starts_at_a: true,
        };
        let future = SplitSegment {
            pg0: 0.0,
            l0: l_mid,
            w0: w_mid,
            y0: y_mid,
            t0: visual_time,
            pg1: progress_b,
            l1: b.lane,
            w1: b.width,
            y1: y_b,
            t1: b.time,
            starts_at_a: false,
        };
        ([past, future], 2)
    } else {
        let single = SplitSegment {
            pg0: progress_a,
            l0: a.lane,
            w0: a.width,
            y0: y_a,
            t0: a.time,
            pg1: progress_b,
            l1: b.lane,
            w1: b.width,
            y1: y_b,
            t1: b.time,
            starts_at_a: true,
        };
        ([single, single], 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Chart, ObjectId, ScrollSpeedChange, Tick};

    #[test]
    fn split_path_segment_splits_at_judge_plane_under_sfl() {
        let mut chart = Chart::new_default();
        chart.events.scroll_speeds.push(ScrollSpeedChange {
            id: ObjectId::new(),
            tick: Tick(0),
            timeline: 0,
            speed: 0.05,
        });
        let compiled = CompiledChart::compile(&chart, false, true);
        let a = PathNode {
            tick: 0,
            time: 1.0,
            lane: 2.0,
            width: 2.0,
            height: 80,
            timeline: 0,
            note_speed: 1.0,
            is_action_or_relay: false,
            is_end: false,
            hidden_tail: false,
            has_air_child: false,
        };
        let b = PathNode {
            tick: 1920,
            time: 3.0,
            lane: 10.0,
            width: 2.0,
            height: 240,
            timeline: 0,
            note_speed: 1.0,
            is_action_or_relay: false,
            is_end: true,
            hidden_tail: false,
            has_air_child: false,
        };
        // At visual_time = 2.0 (exact midpoint in time), past scrolls at 1.0x (`progress_a = -1.0`)
        // while future scrolls at 0.05x (`progress_b = +0.05`). Splitting at `t = visual_time` must
        // put the midpoint at `pg = 0.0`, `lane = 6.0`, `y = midpoint(y_a, y_b)`.
        let y_a = 160.0;
        let y_b = 480.0;
        let (pieces, count) = split_path_segment_at_judge(&compiled, a, b, y_a, y_b, 2.0, 1.0);
        assert_eq!(count, 2);
        assert!((pieces[0].pg0 - (-1.0)).abs() < 1e-6);
        assert!((pieces[0].pg1 - 0.0).abs() < 1e-9);
        assert!((pieces[0].l1 - 6.0).abs() < 1e-6);
        assert!((pieces[0].y1 - f64::midpoint(y_a, y_b)).abs() < 1e-6);
        assert!(pieces[0].starts_at_a);

        assert!((pieces[1].pg0 - 0.0).abs() < 1e-9);
        assert!((pieces[1].pg1 - 0.05).abs() < 1e-6);
        assert!((pieces[1].l0 - 6.0).abs() < 1e-6);
        assert!((pieces[1].y0 - f64::midpoint(y_a, y_b)).abs() < 1e-6);
        assert!(!pieces[1].starts_at_a);

        // Regression: when clipping active air/ground ribbons at `clip_lo = 0.0`, the past piece
        // (`pg0 = -1.0, pg1 = 0.0`) must be rejected by `pg0 <= clip_lo && pg1 <= clip_lo` so it
        // never leaks past the judge line to the bottom of the screen.
        let clip_low = 0.0;
        let clip_high = 1.0;
        let past_skipped = (pieces[0].pg0 <= clip_low && pieces[0].pg1 <= clip_low)
            || (pieces[0].pg0 >= clip_high && pieces[0].pg1 >= clip_high);
        let future_skipped = (pieces[1].pg0 <= clip_low && pieces[1].pg1 <= clip_low)
            || (pieces[1].pg0 >= clip_high && pieces[1].pg1 >= clip_high);
        assert!(past_skipped, "past piece ending at pg=0.0 must be skipped at clip_lo=0.0");
        assert!(!future_skipped, "future piece starting at pg=0.0 must remain visible");
    }
}
