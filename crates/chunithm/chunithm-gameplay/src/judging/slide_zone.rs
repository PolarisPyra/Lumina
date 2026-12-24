//! Which lanes hold a SLIDE at a moment (`0xb4f750`).

use chunithm_charting::playback::{CompiledNote, PathNode};
use chunithm_game_data::judge_timing::{JudgeTiming, LANE_COUNT, SlideArea};

use super::frames;

/// What a lane is to a SLIDE, in the order in which one segment outweighs another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) enum Zone {
    /// Not part of it.
    #[default]
    Outside,
    /// A finger may arrive, but does not hold it yet.
    TriggerFast,
    /// A finger may still be there, but does not hold it any more.
    TriggerLate,
    /// A finger holds it.
    Area,
}

/// One end of a segment: its lanes, its time and the settings for its width.
struct Edge<'a> {
    left: f32,
    right: f32,
    /// How far fingers may be off on each side.
    margin: f32,
    time: f32,
    area: &'a SlideArea,
}

impl<'a> Edge<'a> {
    fn new(node: &PathNode, timing: &'a JudgeTiming, judge_offset: f32) -> Self {
        let left = node.lane.round() as f32;
        let width = node.width.round() as f32;
        let area = timing.slide_area(width as usize);
        Self { left, right: left + width, margin: (area.width - width) * 0.5, time: frames(node.time) + judge_offset, area }
    }

    /// How far `centre` is from the edge a finger moving to it leaves by.
    fn distance(&self, centre: f32, leaves_left: bool) -> f32 {
        (centre - if leaves_left { self.left - self.margin } else { self.right + self.margin }).abs()
    }

    fn covers(&self, lane: f32) -> bool {
        self.left <= lane && lane < self.right
    }
}

/// The zone of every lane at `current`, a time in frames.
pub(super) fn slide_zones(note: &CompiledNote, timing: &JudgeTiming, judge_offset: f32, current: f32) -> [Zone; LANE_COUNT] {
    let mut zones = [Zone::default(); LANE_COUNT];
    for pair in note.path.windows(2) {
        let start = Edge::new(&pair[0], timing, judge_offset);
        if start.time + start.area.trigger_fast > current {
            break;
        }
        let end = Edge::new(&pair[1], timing, judge_offset);
        if end.time + end.area.trigger_late < current {
            continue;
        }
        for (lane, zone) in zones.iter_mut().enumerate() {
            let lane = lane as f32;
            if lane >= start.left.min(end.left) && lane < start.right.max(end.right) {
                *zone = (*zone).max(zone_of(&start, &end, lane, current));
            }
        }
    }
    zones
}

/// The zone of `lane` in the segment from `start` to `end`. A lane one end does not cover opens or
/// closes when the edge of the segment passes it.
fn zone_of(start: &Edge<'_>, end: &Edge<'_>, lane: f32, current: f32) -> Zone {
    let centre = lane + 0.5;
    let passing = |from: f32, to: f32, leaves_left: bool| {
        let from_start = start.distance(centre, leaves_left);
        let from_end = end.distance(centre, leaves_left);
        let total = from_start + from_end;
        (from_end / total).mul_add(from, from_start / total * to)
    };
    let (mut trigger_fast, mut area_fast) = (start.time + start.area.trigger_fast, start.time + start.area.area_fast);
    if !start.covers(lane) {
        let leaves_left = lane < start.left;
        trigger_fast = passing(trigger_fast, end.time + end.area.trigger_fast, leaves_left);
        area_fast = passing(area_fast, end.time + end.area.area_fast, leaves_left);
    }
    let (mut trigger_late, mut area_late) = (end.time + end.area.trigger_late, end.time + end.area.area_late);
    if !end.covers(lane) {
        let leaves_left = lane < end.left;
        trigger_late = passing(start.time + start.area.trigger_late, trigger_late, leaves_left);
        area_late = passing(start.time + start.area.area_late, area_late, leaves_left);
    }
    if current < trigger_fast || current > trigger_late {
        Zone::Outside
    } else if current < area_fast {
        Zone::TriggerFast
    } else if current <= area_late {
        Zone::Area
    } else {
        Zone::TriggerLate
    }
}
