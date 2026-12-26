//! Automatic category ducking: `chu.acf`'s `ReactTable` lowers one category while a cue of
//! another plays, such as the music under a voice line.

// Rust guideline compliant 2026-12-24

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use lumina_audio::OUTPUT_RATE;

use crate::acf::{AcfReact, CATEGORY_BGM, CATEGORY_MUSIC, CATEGORY_SOUND_EFFECT};

/// The `hold_type` of a rule that holds for its own `hold_ms` rather than for the length of the cue.
const HOLD_FOR_FIXED_TIME: u8 = 1;
const MILLISECONDS_PER_SECOND: u64 = 1000;

/// Lock-free trigger slot for one destination category (`CATEGORY_BGM` or `CATEGORY_SOUND_EFFECT`) driven by
/// `chu.acf` `ReactTable` automatic category ducking rules.
#[derive(Debug)]
pub(crate) struct DuckSlot {
    triggers: AtomicU64,
    cleared: AtomicU64,
    level_bits: AtomicU32,
    decrease_ms: AtomicU32,
    hold_ms: AtomicU32,
    increase_ms: AtomicU32,
}

impl DuckSlot {
    pub(crate) fn new() -> Self {
        Self {
            triggers: AtomicU64::new(0),
            cleared: AtomicU64::new(0),
            level_bits: AtomicU32::new(1.0_f32.to_bits()),
            decrease_ms: AtomicU32::new(0),
            hold_ms: AtomicU32::new(0),
            increase_ms: AtomicU32::new(0),
        }
    }

    pub(crate) fn trigger(&self, level: f32, decrease_ms: u32, hold_ms: u32, increase_ms: u32) {
        self.level_bits
            .store(level.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.decrease_ms.store(decrease_ms, Ordering::Relaxed);
        self.hold_ms.store(hold_ms, Ordering::Relaxed);
        self.increase_ms.store(increase_ms, Ordering::Relaxed);
        self.triggers.fetch_add(1, Ordering::Release);
    }

    pub(crate) fn clear(&self) {
        // Record which trigger was cleared. A trigger after this one must
        // survive even if the audio thread observes both in the same frame.
        self.cleared
            .store(self.triggers.load(Ordering::Acquire), Ordering::Release);
    }
}

/// Shared lock-free ducking bus for `CATEGORY_BGM`/`CATEGORY_MUSIC` and `CATEGORY_SOUND_EFFECT` destination categories.
#[derive(Debug)]
pub(crate) struct Ducking {
    pub(crate) music: Arc<DuckSlot>,
    pub(crate) effects: Arc<DuckSlot>,
}

impl Ducking {
    pub(crate) fn new() -> Self {
        Self {
            music: Arc::new(DuckSlot::new()),
            effects: Arc::new(DuckSlot::new()),
        }
    }

    pub(crate) fn trigger_react(&self, react: &AcfReact, cue_duration_ms: u32) {
        let hold_ms = if react.hold_type == HOLD_FOR_FIXED_TIME {
            u32::from(react.hold_ms)
        } else {
            cue_duration_ms
        };
        match react.destination_category {
            CATEGORY_BGM | CATEGORY_MUSIC => {
                self.music.trigger(
                    react.level,
                    u32::from(react.decrement_ms),
                    hold_ms,
                    u32::from(react.increment_ms),
                );
            }
            CATEGORY_SOUND_EFFECT => {
                self.effects.trigger(
                    react.level,
                    u32::from(react.decrement_ms),
                    hold_ms,
                    u32::from(react.increment_ms),
                );
            }
            _ => {}
        }
    }

    pub(crate) fn clear_all(&self) {
        self.music.clear();
        self.effects.clear();
    }

    /// The gain of the music for each frame of the output in turn.
    pub(crate) fn music_gain(&self) -> impl FnMut() -> f32 + Send + use<> {
        let mut envelope = DuckEnvelope::new(Arc::clone(&self.music));
        move || envelope.next_frame(OUTPUT_RATE)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DuckPhase {
    Idle,
    Attack,
    Hold,
    Release,
}

/// Sample-accurate per-frame envelope follower for a [`DuckSlot`] on the audio thread.
pub(crate) struct DuckEnvelope {
    slot: Arc<DuckSlot>,
    last_trigger: u64,
    last_clear: u64,
    current_gain: f32,
    target_level: f32,
    decrease_step: f32,
    increase_step: f32,
    hold_frames: u64,
    phase: DuckPhase,
}

impl DuckEnvelope {
    pub(crate) fn new(slot: Arc<DuckSlot>) -> Self {
        let last_trigger = slot.triggers.load(Ordering::Acquire);
        let last_clear = slot.cleared.load(Ordering::Acquire);
        Self {
            slot,
            last_trigger,
            last_clear,
            current_gain: 1.0,
            target_level: 1.0,
            decrease_step: 0.0,
            increase_step: 1.0,
            hold_frames: 0,
            phase: DuckPhase::Idle,
        }
    }

    #[inline]
    pub(crate) fn next_frame(&mut self, sample_rate: u32) -> f32 {
        let cleared = self.slot.cleared.load(Ordering::Acquire);
        if cleared != self.last_clear {
            self.last_clear = cleared;
            self.last_trigger = cleared;
            self.current_gain = 1.0;
            self.target_level = 1.0;
            self.hold_frames = 0;
            self.phase = DuckPhase::Idle;
        }
        let triggers = self.slot.triggers.load(Ordering::Acquire);
        if triggers != self.last_trigger {
            self.last_trigger = triggers;
            let level =
                f32::from_bits(self.slot.level_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0);
            let decrease_ms = self.slot.decrease_ms.load(Ordering::Relaxed);
            let hold_ms = self.slot.hold_ms.load(Ordering::Relaxed);
            let increase_ms = self.slot.increase_ms.load(Ordering::Relaxed);
            let sample_rate = u64::from(sample_rate.max(1));
            let decrease_frames = (u64::from(decrease_ms) * sample_rate) / MILLISECONDS_PER_SECOND;
            let hold_frames = (u64::from(hold_ms) * sample_rate) / MILLISECONDS_PER_SECOND;
            let increase_frames = (u64::from(increase_ms) * sample_rate) / MILLISECONDS_PER_SECOND;

            self.target_level = level;
            self.hold_frames = hold_frames;
            #[expect(
                clippy::cast_precision_loss,
                reason = "ducking ramp is <= a few seconds"
            )]
            {
                self.increase_step = if increase_frames == 0 {
                    1.0
                } else {
                    (1.0 - level).max(0.0) / increase_frames as f32
                };
                if decrease_frames == 0 || self.current_gain <= level {
                    self.current_gain = self.current_gain.min(level);
                    self.decrease_step = 0.0;
                    self.phase = DuckPhase::Hold;
                } else {
                    self.decrease_step = (level - self.current_gain) / decrease_frames as f32;
                    self.phase = DuckPhase::Attack;
                }
            }
        }
        match self.phase {
            DuckPhase::Idle => 1.0,
            DuckPhase::Attack => {
                self.current_gain += self.decrease_step;
                if self.current_gain <= self.target_level {
                    self.current_gain = self.target_level;
                    self.phase = DuckPhase::Hold;
                }
                self.current_gain
            }
            DuckPhase::Hold => {
                if self.hold_frames > 0 {
                    self.hold_frames -= 1;
                } else {
                    self.phase = DuckPhase::Release;
                }
                self.current_gain
            }
            DuckPhase::Release => {
                self.current_gain += self.increase_step;
                if self.current_gain >= 1.0 {
                    self.current_gain = 1.0;
                    self.phase = DuckPhase::Idle;
                }
                self.current_gain
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{DuckEnvelope, DuckSlot};

    /// One frame per millisecond.
    const RATE: u32 = 1000;

    #[test]
    fn react_ducking_envelopes_duck_and_recover_smoothly() {
        let slot = Arc::new(DuckSlot::new());
        let mut envelope = DuckEnvelope::new(Arc::clone(&slot));
        let mut after = |frames: usize| {
            (0..frames)
                .map(|_| envelope.next_frame(RATE))
                .last()
                .expect("at least one frame")
        };
        assert!((after(2) - 1.0).abs() < 1e-5, "idle");

        // ReactTable[1]: Voice -> BGM (level=0.80, dec=20ms, hold=50ms, inc=100ms).
        slot.trigger(0.80, 20, 50, 100);
        let attack = after(10);
        assert!((attack - 0.90).abs() < 0.02, "mid-attack gain {attack}");
        let held = after(15);
        assert!((held - 0.80).abs() < 1e-4, "held duck gain {held}");
        let recovered = after(200);
        assert!((recovered - 1.0).abs() < 1e-4, "recovered gain {recovered}");

        // ReactTable[3]: Ducking_Count -> BGM (level=0.65, dec=0ms, hold=150ms, inc=100ms).
        slot.trigger(0.65, 0, 150, 100);
        let instant = after(1);
        assert!((instant - 0.65).abs() < 1e-4, "instant attack gain {instant}");
    }
}
