//! What the ground slider and the AIR beams report, sampled once a frame (`0xc6aa90`).

use std::collections::VecDeque;

use chunithm_data::judge_timing::{AirInputKind, JudgeTiming, LANE_COUNT};

use super::frames;
use crate::input::{AIR_SENSOR_COUNT, GROUND_SENSOR_COUNT, InputState};

/// Sensors on top of each other in one lane.
const ROWS: usize = GROUND_SENSOR_COUNT / LANE_COUNT;
/// Both sensors of the first lane.
const LANE_MASK: u32 = (1 << ROWS) - 1;
/// AIR samples kept. The longest look back is 15 frames, so this is enough up to 1000 frames a second.
const AIR_HISTORY: usize = 256;
/// A hand cannot move further than this in one sample; the game takes such a jump for noise.
const MAX_HAND_STEP: i32 = 50;
/// Input kinds with settings of their own; one more tells whether a hand is in the air at all.
const MOVING_KINDS: usize = AirInputKind::Ladder as usize;

/// Movement within one sample that counts as a raised hand.
const HAND_MOVE: i32 = 25;

/// Both sensors of `lane`.
pub(super) const fn lane_sensors(lane: usize) -> u32 {
    LANE_MASK << (lane * ROWS)
}

/// Hand heights the game reads off the beams.
mod hand_height {
    /// No beam is cut and the hand was not high up before.
    pub(super) const DOWN: i32 = 65;
    /// No beam is cut because the hand went over the highest.
    pub(super) const ABOVE: i32 = 215;
    /// The hand must have been this high to have gone over the highest beam.
    pub(super) const NEAR_TOP: i32 = 140;
    pub(super) const LOWEST_BEAM: i32 = 75;
    pub(super) const LOWEST_TWO_BEAMS: i32 = 95;
    pub(super) const HIGHEST_BEAM: i32 = 205;
    pub(super) const HIGHEST_TWO_BEAMS: i32 = 185;
    pub(super) const FIRST_BEAM: f32 = 90.0;
    pub(super) const BEAM_DISTANCE: f32 = 20.0;
}

#[derive(Debug, Clone, Copy)]
struct AirSample {
    beams: u8,
    height: i32,
    /// Change of height since the sample before.
    step: i32,
    /// Whether a note was listening to the beams.
    used: bool,
    seconds: f64,
}

/// The sensors of the current frame and what is remembered of those before. A ground sensor is bit
/// `lane * 2 + row`.
#[derive(Debug, Clone, Default)]
pub(super) struct Sensors {
    step: u64,
    held: u32,
    held_before: u32,
    /// Sensors a HOLD or SLIDE took, this frame and the frame before.
    used: u32,
    /// The last frame each sensor was free to start holding a long note.
    freed: [u64; GROUND_SENSOR_COUNT],
    disabled_beams: u8,
    air: VecDeque<AirSample>,
    fired: [bool; MOVING_KINDS],
    hand_raised: bool,
}

impl Sensors {
    /// Reads the input of a new frame that comes `seconds` after the last.
    pub(super) fn sample(&mut self, input: &InputState, timing: &JudgeTiming, seconds: f64) {
        self.step += 1;
        self.held_before = self.held;
        self.held = (0..GROUND_SENSOR_COUNT).filter(|&sensor| input.held(sensor)).fold(0, |bits, sensor| bits | 1 << sensor);
        let free = self.free_sensors();
        for (sensor, freed) in self.freed.iter_mut().enumerate() {
            if free & (1 << sensor) != 0 {
                *freed = self.step;
            }
        }
        self.used = 0;
        self.sample_air(input.air_beams(), timing, seconds);
    }

    /// The number of the current frame.
    pub(super) const fn step(&self) -> u64 {
        self.step
    }

    pub(super) const fn lane_held(&self, lane: usize) -> bool {
        self.held & lane_sensors(lane) != 0
    }

    pub(super) const fn sensor_held(&self, lane: usize, row: usize) -> bool {
        self.held & (1 << (lane * ROWS + row)) != 0
    }

    /// Whether `lane` was touched just now: it was not held at all the frame before.
    pub(super) const fn lane_pressed(&self, lane: usize) -> bool {
        self.lane_held(lane) && self.held_before & lane_sensors(lane) == 0
    }

    /// The sensors that may start holding a long note: those let go, or already holding one.
    pub(super) fn free_sensors(&self) -> u32 {
        (0..LANE_COUNT).fold(0, |bits, lane| {
            let mask = lane_sensors(lane);
            let holding = self.held & self.used & mask != 0;
            bits | (mask & if holding { self.held } else { !self.held })
        })
    }

    /// The sensors that were free at some time since frame `step`.
    pub(super) fn freed_since(&self, step: u64) -> u32 {
        self.freed.iter().enumerate().filter(|&(_, &freed)| freed >= step).fold(0, |bits, (sensor, _)| bits | 1 << sensor)
    }

    /// Holds a long note with the held ones of `sensors` in `lane`. Returns whether there are any.
    pub(super) const fn hold_with(&mut self, lane: usize, sensors: u32) -> bool {
        let holding = self.held & sensors & lane_sensors(lane);
        self.used |= holding;
        holding != 0
    }

    /// Whether the hand made the movement `kind` asks for.
    pub(super) const fn air_fired(&self, kind: AirInputKind) -> bool {
        match kind {
            // An AIR CRUSH is hit by the movement of an AIR ACTION.
            AirInputKind::Ladder => self.fired[AirInputKind::Action as usize],
            _ => self.fired[kind as usize],
        }
    }

    /// Whether the hand is where an AIR HOLD wants it.
    pub(super) const fn hand_raised(&self) -> bool {
        self.hand_raised
    }

    /// Physical IR sensor height in millimetres when at least one AIR beam is currently cut
    /// (`InputManager::getAirHeight` `chusanApp.exe:0x00c6a5d0`), or `None` when no beam is cut.
    pub(super) fn air_height_mm(&self) -> Option<i32> {
        self.air.back().filter(|sample| sample.beams != 0).map(|sample| sample.height)
    }

    /// Notes that a note is listening to the beams, which keeps them switched on.
    pub(super) fn use_air(&mut self) {
        if let Some(sample) = self.air.back_mut() {
            sample.used = true;
        }
    }

    fn sample_air(&mut self, raw: u8, timing: &JudgeTiming, seconds: f64) {
        // The game counts samples at 60 a second, and twice as many at 120.
        let rate = self.samples_per_frame(seconds);
        let samples = |count: i32| (count as f32 * rate).round() as usize;
        self.switch_beams(raw, samples(timing.air.disable_log), (timing.air.disable_limit as f32).mul_add(rate, rate - 1.0).round() as usize);
        let beams = raw & !self.disabled_beams;
        let before = self.air.back().map_or(hand_height::DOWN, |sample| sample.height);
        let height = height_of(beams, before);
        let step = if (height - before).abs() > MAX_HAND_STEP { 0 } else { height - before };
        if self.air.len() == AIR_HISTORY {
            self.air.pop_front();
        }
        self.air.push_back(AirSample { beams: raw, height, step, used: false, seconds });

        let action = timing.air_windows[AirInputKind::Action as usize].motion;
        for (kind, fired) in self.fired.iter_mut().enumerate() {
            *fired = timing.air_windows[kind].motion.or(action).is_some_and(|motion| {
                let steps = self.air.iter().rev().take(samples(motion.log)).map(|sample| sample.step);
                let (up, down) = steps.fold((0, 0), |(up, down), step| (up + step.max(0), down - step.min(0)));
                up + down >= motion.height_absolute || up >= motion.height_up || down >= motion.height_down
            });
        }
        // Moving a hand counts as having it there (kind 7, `0xc6a6e0`).
        let moved: i32 = self.air.iter().rev().take(samples(1)).map(|sample| sample.step.abs()).sum();
        self.hand_raised = (timing.air_hold.height_down..=timing.air_hold.height_up).contains(&height) || moved >= HAND_MOVE;
    }

    /// Switches off beams that are cut all the time without a note asking for it.
    fn switch_beams(&mut self, raw: u8, log: usize, limit: usize) {
        let used = self.air.back().is_some_and(|sample| sample.used);
        for beam in 0..AIR_SENSOR_COUNT {
            let bit = 1u8 << beam;
            let earlier = self.air.iter().rev().take(log.saturating_sub(1)).filter(|sample| sample.beams & bit != 0).count();
            let cut = earlier + usize::from(raw & bit != 0);
            if cut < limit {
                self.disabled_beams &= !bit;
            } else if !used {
                self.disabled_beams |= bit;
            }
        }
    }

    /// Samples in one frame of the game, at least one.
    fn samples_per_frame(&self, seconds: f64) -> f32 {
        let total: f64 = seconds + self.air.iter().map(|sample| sample.seconds).sum::<f64>();
        let mean = frames(total / (self.air.len() + 1) as f64);
        if mean > 0.0 { mean.recip().max(1.0) } else { 1.0 }
    }
}

/// The height of the hand cutting `beams` (bit 0 is the lowest).
fn height_of(beams: u8, before: i32) -> i32 {
    let is_cut = |beam: u8| beams & (1 << beam) != 0;
    let none_cut = |from: u8, to: u8| (from..=to).all(|beam| !is_cut(beam));
    if beams == 0 {
        if before >= hand_height::NEAR_TOP { hand_height::ABOVE } else { hand_height::DOWN }
    } else if is_cut(0) && none_cut(2, 5) {
        if is_cut(1) { hand_height::LOWEST_TWO_BEAMS } else { hand_height::LOWEST_BEAM }
    } else if none_cut(0, 3) && is_cut(5) {
        if is_cut(4) { hand_height::HIGHEST_TWO_BEAMS } else { hand_height::HIGHEST_BEAM }
    } else {
        let cut: Vec<u8> = (0..AIR_SENSOR_COUNT as u8).filter(|&beam| is_cut(beam)).collect();
        let mean = cut.iter().map(|&beam| f32::from(beam)).sum::<f32>() / cut.len() as f32;
        mean.mul_add(hand_height::BEAM_DISTANCE, hand_height::FIRST_BEAM).round() as i32
    }
}
