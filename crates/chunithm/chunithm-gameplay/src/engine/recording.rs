//! Writing a judgment into the score, the effects and the sounds.

use chunithm_charting::model::FIELD_LANES;
use chunithm_charting::playback::{CompiledNote, PlayNoteKind};
use crate::effects::{HitEffectKind, HitFlash, LaneGlowKind, PopupEvent};
use crate::judgment::{Judgment, TimingDetail};
use crate::score::note_category;
use crate::sound_event::SoundEvent;
use lumina_play_settings::{JudgeDetail, JudgeSoundEffectCondition, PlaySettings};
use super::{GameEngine, JUSTICE_CRITICAL_FLASH_COLOR, MAX_FLASHES};

/// The last row of `ScoreSummary::by_note_type` (FLICK).
const LAST_NOTE_CATEGORY: usize = 4;
/// Popups alive at once. Chusan `EffectManager@projView` (`0x19543e8`) caps the `Text` `EffList`
/// pool at 24 entries.
const MAX_POPUPS: usize = 24;

const JUSTICE_FLASH_COLOR: u32 = 0xFF_8C1A;
const ATTACK_FLASH_COLOR: u32 = 0x28_D440;
/// A MISS only flashes when a DAMAGE note was touched.
const DAMAGE_FLASH_COLOR: u32 = 0xFF_3880;
/// Where a judged note or long-note tick sits on the field.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TickHit {
    pub(crate) lane_center: f64,
    pub(crate) width: f64,
    pub(crate) height: i32,
    pub(crate) is_air: bool,
    pub(crate) note_category: u8,
}

impl GameEngine {
    pub(super) fn emit_ground_hit_sound_effect(&self, j: Judgment, is_ex: bool, sounds: &mut Vec<SoundEvent>) {
        let _ = self;
        match j {
            Judgment::JusticeCritical | Judgment::Justice => {
                sounds.push(SoundEvent::Tap);
                if is_ex {
                    sounds.push(SoundEvent::ExTap);
                }
            }
            Judgment::Attack => sounds.push(SoundEvent::Attack),
            Judgment::Miss => sounds.push(SoundEvent::Miss),
        }
    }

    pub(crate) fn set_lane_glow(&mut self, lane: i32, width: i32, kind: LaneGlowKind) {
        let start = lane.clamp(0, FIELD_LANES) as usize;
        let end = (lane + width).clamp(0, FIELD_LANES) as usize;
        if start < end {
            for slot in &mut self.lane_glows[start..end] {
                slot.kind = kind;
                slot.age = 0.0;
            }
        }
    }

    #[expect(clippy::too_many_arguments, reason = "forwards note geometry, judgment, and hit effect kind")]
    pub(crate) fn record_judge(
        &mut self,
        note: &CompiledNote,
        j: Judgment,
        detail: TimingDetail,
        is_air: bool,
        effect: HitEffectKind,
        settings: &PlaySettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let center = f64::from(note.lane) + f64::from(note.width) * 0.5;
        let chains_air_long = matches!(note.kind, PlayNoteKind::Air { chains_air_long: true, .. });
        let note_category = match note.kind {
            PlayNoteKind::Tap | PlayNoteKind::ExTap(_) | PlayNoteKind::Damage => note_category::TAP,
            PlayNoteKind::Hold => note_category::HOLD,
            PlayNoteKind::Slide => note_category::SLIDE,
            PlayNoteKind::Air { .. }
            | PlayNoteKind::AirHold { .. }
            | PlayNoteKind::AirSlide { .. }
            | PlayNoteKind::AirCrush { .. } => note_category::AIR,
            PlayNoteKind::Flick(_) => note_category::FLICK,
        };
        let hit = TickHit { lane_center: center, width: f64::from(note.width), height: note.height, is_air, note_category };
        self.record_hit(hit, j, detail, effect, chains_air_long, settings, sounds);
    }

    #[expect(clippy::too_many_arguments, reason = "records judgment counters, popup, flash, and alert SE")]
    pub(crate) fn record_tick_judge(
        &mut self,
        lane_center: f64,
        width: f64,
        height: i32,
        is_air: bool,
        is_slide: bool,
        j: Judgment,
        detail: TimingDetail,
        effect: HitEffectKind,
        settings: &PlaySettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let note_category = if is_air {
            note_category::AIR
        } else if is_slide {
            note_category::SLIDE
        } else {
            note_category::HOLD
        };
        let hit = TickHit { lane_center, width, height, is_air, note_category };
        self.record_hit(hit, j, detail, effect, false, settings, sounds);
    }

    #[expect(clippy::too_many_arguments, reason = "records judgment counters, popup, flash, and alert SE")]
    pub(crate) fn record_hit(
        &mut self,
        hit: TickHit,
        j: Judgment,
        detail: TimingDetail,
        effect: HitEffectKind,
        chains_air_long: bool,
        settings: &PlaySettings,
        sounds: &mut Vec<SoundEvent>,
    ) {
        let TickHit { lane_center, width, height, is_air, note_category } = hit;
        self.summary.judged += 1;
        match j {
            Judgment::JusticeCritical => {
                self.summary.justice_critical += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Justice => {
                self.summary.justice += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Attack => {
                self.summary.attack += 1;
                self.summary.combo += 1;
                self.summary.combo_pop_age = 0.0;
                self.last_hit_age = 0.0;
            }
            Judgment::Miss => {
                self.summary.miss += 1;
                self.summary.combo = 0;
                self.last_miss_age = 0.0;
            }
        }
        self.summary.max_combo = self.summary.max_combo.max(self.summary.combo);
        match detail {
            TimingDetail::Fast => {
                self.summary.fast += 1;
                match j {
                    Judgment::JusticeCritical => self.summary.fast_jc += 1,
                    Judgment::Justice => self.summary.fast_j += 1,
                    Judgment::Attack => self.summary.fast_a += 1,
                    Judgment::Miss => {}
                }
            }
            TimingDetail::Late => {
                self.summary.late += 1;
                match j {
                    Judgment::JusticeCritical => self.summary.late_jc += 1,
                    Judgment::Justice => self.summary.late_j += 1,
                    Judgment::Attack => self.summary.late_a += 1,
                    Judgment::Miss => {}
                }
            }
            TimingDetail::Exact => {}
        }
        let judge_column = match j {
            Judgment::JusticeCritical => 0,
            Judgment::Justice => 1,
            Judgment::Attack => 2,
            Judgment::Miss => 3,
        };
        self.summary.by_note_type[(note_category as usize).min(LAST_NOTE_CATEGORY)][judge_column] += 1;
        self.summary.recompute();

        if self.chunithm_gauge_active && self.summary.total_notes > 0 {
            self.apply_chunithm_hit_gauge_and_skill(j, sounds);
        }

        // `jTimingSeCond` alert SE (`line 8981`).
        let alert = match settings.judge_sound_effect_condition {
            JudgeSoundEffectCondition::Off => false,
            JudgeSoundEffectCondition::BelowMiss => j >= Judgment::Miss,
            JudgeSoundEffectCondition::BelowAttack => j >= Judgment::Attack,
            JudgeSoundEffectCondition::BelowJustice => j >= Judgment::Justice,
        };
        if alert {
            sounds.push(SoundEvent::JudgeAlert);
        }

        // Judgment popup visibility per `judgeAns{Jc,J,A}Details`.
        let rule = match j {
            Judgment::JusticeCritical => settings.judge_jc_details,
            Judgment::Justice => settings.judge_j_details,
            Judgment::Attack => settings.judge_a_details,
            Judgment::Miss => JudgeDetail::Standard,
        };
        let (show_judge, show_fast_late) = match rule {
            JudgeDetail::Standard => (true, false),
            JudgeDetail::AllDetails => (true, detail != TimingDetail::Exact),
            JudgeDetail::FastLateOnly => (false, detail != TimingDetail::Exact),
            JudgeDetail::Off => (false, false),
        };
        if show_judge || show_fast_late {
            // Popup style per UMIGURI's `K(kind, fl, isAir, behind, x, height)` call sites: AIR-HOLD
            // sustain ticks and AIR-CRUSH use the ground popup pushed behind; only AIR-CRUSH keeps its
            // height; AIR-ACTIONs and AIR notes chaining into an air long use the air popup.
            let (popup_air, behind, popup_height) = match effect {
                HitEffectKind::AirHoldTick | HitEffectKind::AirSlideTick => (false, true, 0),
                HitEffectKind::AirCrush => (false, true, height),
                HitEffectKind::AirAction | HitEffectKind::AirActionEnd => (true, true, 0),
                HitEffectKind::AirUp | HitEffectKind::AirDown => (true, chains_air_long, 0),
                _ => (false, false, 0),
            };
            self.popups.push(PopupEvent {
                lane_center,
                is_air: popup_air,
                height: popup_height,
                judgment: j,
                detail,
                show_judge,
                show_fast_late,
                behind,
                air_action: matches!(effect, HitEffectKind::AirAction | HitEffectKind::AirActionEnd),
                effect_kind: effect,
                age: 0.0,
            });
            // Evicts the oldest active popup (`EffList::slot9 @ 0xb44820`).
            if self.popups.len() > MAX_POPUPS {
                self.popups.remove(0);
            }
        }

        // Hit burst flash for non-miss hits (plus DAMAGE shock burst on hit).
        // UMIGURI shows no FLICK burst for ATTACK (`o < _e`).
        let flick_attack = j == Judgment::Attack && matches!(effect, HitEffectKind::FlickLeft | HitEffectKind::FlickRight);
        if (j != Judgment::Miss && !flick_attack) || effect == HitEffectKind::Damage {
            let color = match j {
                Judgment::JusticeCritical => JUSTICE_CRITICAL_FLASH_COLOR,
                Judgment::Justice => JUSTICE_FLASH_COLOR,
                Judgment::Attack => ATTACK_FLASH_COLOR,
                Judgment::Miss => DAMAGE_FLASH_COLOR,
            };
            self.flashes.push(HitFlash { lane_center, width, height, color, judgment: j, is_air, kind: effect, age: 0.0 });
            if self.flashes.len() > MAX_FLASHES {
                self.flashes.remove(0);
            }
        }
    }
}
