//! Hit effects, sustain effects, the AIR line and judgment popups.

use chunithm_charting::model::{DEFAULT_AIR_LONG_HEIGHT, Direction};
use chunithm_charting::playback::{CompiledChart, PlayNoteKind};
use chunithm_game_data::database::ChunithmDatabase;
use chunithm_gameplay::{GameEngine, HitEffectKind, Judgment, PopupEvent, TimingDetail, sustain_state};
use chunithm_scenes::{paint_air_float_scene, paint_effect_instance_on_lane, paint_effect_instance_seeded, paint_effect_instance_tagged};
use crate::assets::hit_effect_scenes::{ChunithmEffectPack, WIDEST_NOTE_WIDTH};
use crate::field::{CABINET_MODEL_SCALE, KEY_BEAM_HEIGHT, PLAYFIELD_UNITS_PER_CABINET_UNIT};
use lumina_graphics::camera::{chunithm_air_crush_bar_y, chunithm_air_height_to_y, lane_center_x, lane_left_x};
use lumina_graphics::raster::Framebuffer;
use lumina_play_settings::PlaySettings;
/// Sideways scale of the tap bomb, whose 8-unit spawn box spans two lanes.
mod tap_bomb_width {
    pub(super) const SCALE_PER_LANE: f32 = 0.5;
    pub(super) const SMALLEST_SCALE: f32 = 0.5;
    pub(super) const LARGEST_SCALE: f32 = 8.0;
}

/// Sideways scale of the DAMAGE lightning.
mod damage_width {
    pub(super) const SCALE_PER_LANE: f32 = 0.25;
    pub(super) const SMALLEST_SCALE: f32 = 0.25;
    pub(super) const LARGEST_SCALE: f32 = 4.0;
}

/// CHUNITHM AcroArts container tags of the judgments.
mod judgment_container_tag {
    pub(super) const JUSTICE_CRITICAL: i32 = 110;
    pub(super) const JUSTICE: i32 = 120;
    pub(super) const ATTACK: i32 = 130;
    pub(super) const MISS: i32 = 140;
}

/// What FAST and LATE add to the judgment's container tag in the judgment popup.
const FAST_TAG_OFFSET: i32 = 1;
const LATE_TAG_OFFSET: i32 = 2;

const MISS_BOMB_ALPHA: f32 = 0.6;

/// Heights of the effects over the field, in playfield units. Key beams use [`KEY_BEAM_HEIGHT`].
mod effect_height {
    pub(super) const REACTION: f32 = 3.0;
    pub(super) const TAP_BOMB: f32 = 4.0;
    pub(super) const FLICK_BOMB: f32 = 5.0;
    pub(super) const EXTAP: f32 = 6.0;
    pub(super) const AIR_BOMB: f32 = 120.0;
    pub(super) const SLIDE_SUSTAIN: f32 = 4.0;
}

/// Lanes `exnt_nml` is authored for.
const EXTAP_EFFECT_LANES: f32 = 4.0;

/// Sideways scale of `exnt_nml` per lane covered, the usual 16x at its authored 4 lanes.
const EXTAP_EFFECT_SCALE_PER_LANE: f32 = 4.0;

/// Height of an effect or popup whose note stores none.
const STANDARD_AIR_HEIGHT: i32 = DEFAULT_AIR_LONG_HEIGHT;

/// Container tag of `EF_AirHold_Section_*` (`EffectManager::0xb44b80`).
const AIR_HOLD_SECTION_TAG: i32 = 100;

/// Container tag of `EF_AirBounce_KeyBeam` (`EffectManager::0xb44cb0`).
const BOUNCE_BEAM_TAG: i32 = 400;

/// Height of `EF_AirBounce_KeyBeam` in cabinet units (`0xc1792f1b`).
const BOUNCE_BEAM_CABINET_Y: f32 = -15.574;

/// `EF_AirBounce_KeyBeam` is drawn at least this long.
const SHORTEST_BOUNCE_BEAM_SECONDS: f32 = 0.05;

const SLIDE_SUSTAIN_ALPHA: f32 = 0.85;

/// Height of `CHU_EF_Airhold_Keep_v10.afb` in cabinet units.
const AIR_HOLD_BAR_CABINET_Y: f32 = 15.574;

/// Container tag of `CHU_EF_Airhold_Keep_v10.afb`.
const AIR_HOLD_BAR_TAG: i32 = 1000;

/// The AIR line is not drawn at or below this visibility.
const SMALLEST_LINE_VISIBILITY: f32 = 0.001;

/// Hand height over the infrared bars of the AIR towers, for the AIR line.
mod hand_height {
    /// The standard `c2s` height `80` maps to [`STANDARD_MILLIMETRES`].
    pub(super) const MILLIMETRES_PER_HEIGHT_UNIT: f32 = 0.875;
    pub(super) const LOWEST_MILLIMETRES: f32 = 55.0;
    pub(super) const HIGHEST_MILLIMETRES: f32 = 230.0;
    /// Lowest red bar (`tag 2000`), used when no hand height is known.
    pub(super) const STANDARD_MILLIMETRES: i32 = 70;
}

/// Record IDs of `NotesEffectTableRecord.bin`.
mod notes_effect_record {
    pub(super) const TAP: u32 = 0;
    pub(super) const EXTAP: u32 = 1;
    pub(super) const HOLD_SLIDE_TICK: u32 = 4;
    pub(super) const FLICK: u32 = 6;
    pub(super) const AIR_UP: u32 = 7;
    pub(super) const AIR_DOWN: u32 = 8;
    pub(super) const AIR_HOLD_TICK: u32 = 10;
    pub(super) const AIR_SLIDE_TICK: u32 = 11;
    pub(super) const AIR_ACTION: u32 = 12;
    pub(super) const AIR_ACTION_END: u32 = 13;
    pub(super) const AIR_HOLD_END: u32 = 14;
    pub(super) const DAMAGE: u32 = 15;
    pub(super) const AIR_CRUSH: u32 = 18;
}

/// Z offsets of the judgment popup in cabinet units, negative away from the player.
mod popup_cabinet_z {
    /// Offsets by note kind.
    pub(super) const AIR_ARROW: f32 = -30.0;
    pub(super) const AIR_LONG_AND_DAMAGE: f32 = -40.0;
    /// Offsets by the player's judgment position, used without `PlayOptionJudgePosTableRecord.bin`.
    pub(super) const POSITION_MIDDLE: f32 = -40.0;
    pub(super) const POSITION_TOP: f32 = -80.0;
    pub(super) const POSITION_SKY: f32 = -100.0;
}

/// The tap bomb's spark spray runs along the lane (local -y, see
/// `paint_effect_instance_on_lane`). The game's lane is deeper than its x scale, so stretch the
/// spray along the lane to reach the combo counter like on the cabinet (IRIS OUT capture).
pub(crate) const TAP_BOMB_LANE_STRETCH: f32 = 4.0;

/// Tap spark spray scale for a note `width` lanes wide: the bomb's 8-unit spawn box spans two
/// lanes at the standard 16x VFX scale, and the cabinet fills the note's width with sparks.
pub(crate) fn tap_bomb_scale(width: f64) -> [f32; 3] {
    let x = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width as f32 * tap_bomb_width::SCALE_PER_LANE).clamp(tap_bomb_width::SMALLEST_SCALE, tap_bomb_width::LARGEST_SCALE);
    [x, PLAYFIELD_UNITS_PER_CABINET_UNIT * TAP_BOMB_LANE_STRETCH, PLAYFIELD_UNITS_PER_CABINET_UNIT]
}

/// Maps a judgment to CHUNITHM AcroArts container tag (`110` JC, `120` Justice, `130` Attack, `140` Miss).
#[inline]
pub(crate) const fn judgment_tag(j: Judgment) -> i32 {
    match j {
        Judgment::JusticeCritical => judgment_container_tag::JUSTICE_CRITICAL,
        Judgment::Justice => judgment_container_tag::JUSTICE,
        Judgment::Attack => judgment_container_tag::ATTACK,
        Judgment::Miss => judgment_container_tag::MISS,
    }
}

/// Draws the DAMAGE note's backdrop lightning flash behind the deck.
pub(crate) fn paint_chunithm_damage_background(framebuffer: &mut Framebuffer, effect: &ChunithmEffectPack, age_seconds: f32) {
    if let Some(scene) = &effect.damage_lightning_background {
        paint_effect_instance_tagged(framebuffer, scene, [0.0, 0.0, 0.0], [PLAYFIELD_UNITS_PER_CABINET_UNIT; 3], age_seconds, [1.0; 4], false, None, None);
    }
}

/// Scale of the ExTap background scenes: the usual VFX root scale (one lane = 4 units).
///
/// Checked against cabinet footage: the `nml` walls stand about `±62 × 16` from the field center,
/// reach about half way up the lane and grow (`+4` scale per frame from 2 units) to full-screen
/// streaks within ~6 frames.
pub(crate) const EXTAP_BACKGROUND_SCALE: f32 = 16.0;

/// Sideways scale of the ExTap background: the cabinet's `nml` walls rise about 1.55 deck
/// half-widths from the field center (`62 × 12.8 ≈ 795` world units, the deck half-width being 512).
pub(crate) const EXTAP_BACKGROUND_WALL_SPREAD: f32 = 12.8;

/// ExTap background (`chu_ef_exbg_*`), painted after the stage and before the deck covers it.
///
/// The scenes are centered on the field at the judgment line, not at the note: `nml`/`down`
/// are two dotted walls (`±62`, tilted `∓3°`) whose height grows every frame so their dots
/// stretch into the rising streaks seen on both sides of the deck; `horizontal*` sit up the
/// lane (`Z = -300`), and `center`/`rot*` are a radial sweep or swirl behind the field.
/// They only play for JUSTICE CRITICAL (their tag-110 group). `seed` is unique per hit.
pub(crate) fn paint_chunithm_extap_background(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    direction: Direction,
    judgment: Judgment,
    age_seconds: f32,
    seed: u32,
) {
    if let Some(scene) = effect.extap_background_for(direction) {
        paint_effect_instance_seeded(framebuffer, scene, [0.0; 3], [EXTAP_BACKGROUND_WALL_SPREAD, EXTAP_BACKGROUND_SCALE, EXTAP_BACKGROUND_SCALE], age_seconds, [1.0; 4], Some(judgment_tag(judgment)), seed);
    }
}

pub(crate) fn paint_chunithm_flash_effect(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    kind: HitEffectKind,
    judgment: Judgment,
    lane_center: f64,
    width: f64,
    height: i32,
    age_seconds: f32,
) -> bool {
    let cx = lane_center_x(lane_center - width * 0.5, width) as f32;
    let tag = judgment_tag(judgment);
    let s16 = CABINET_MODEL_SCALE;
    let keybeam_scale = [width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32 * PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT];
    // The bomb's per-judgment colors come from its particle variant (`tap_variant`);
    // only dim the (variant-less) miss case.
    let tint = match judgment {
        Judgment::Miss => [1.0, 1.0, 1.0, MISS_BOMB_ALPHA],
        _ => [1.0; 4],
    };

    match kind {
        HitEffectKind::Tap => {
            let mut drew = false;
            if let Some(scene) = &effect.tap_keybeam {
                paint_effect_instance_tagged(framebuffer, scene, [cx, KEY_BEAM_HEIGHT, 0.0], keybeam_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(scene) = &effect.tap_reaction {
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::REACTION, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(scene) = &effect.tap_bomb {
                paint_effect_instance_on_lane(framebuffer, scene, [cx, effect_height::TAP_BOMB, 0.0], tap_bomb_scale(width), age_seconds, tint, Some(tag));
                drew = true;
            }
            drew
        }
        HitEffectKind::ExTap(_) => {
            let mut drew = false;
            if let Some(scene) = &effect.tap_keybeam {
                paint_effect_instance_tagged(framebuffer, scene, [cx, KEY_BEAM_HEIGHT, 0.0], keybeam_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            // `NotesEffectTableRecord[1]` (`Chara`) spawns `EF_Tap_reaction` (`24`) alongside
            // `EF_Chara_Notes` (`22`).
            if let Some(scene) = &effect.tap_reaction {
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::REACTION, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(scene) = &effect.extap_note {
                // `exnt_nml` is authored for a 4-lane note (its bubble columns are 15 units wide)
                // and only has a JUSTICE CRITICAL group. Wider notes repeat it every ~4 lanes, as on
                // the cabinet, so the bubbles keep their shape instead of stretching across the deck.
                let lanes = width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32;
                let copies = (lanes / EXTAP_EFFECT_LANES).round().max(1.0);
                let copy_lanes = lanes / copies;
                let exnt_scale = [copy_lanes * EXTAP_EFFECT_SCALE_PER_LANE, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT];
                for i in 0..copies as u32 {
                    let x = cx + (i as f32 + 0.5 - copies * 0.5) * copy_lanes * lumina_graphics::camera::FIELD_LANE_WIDTH as f32;
                    paint_effect_instance_tagged(framebuffer, scene, [x, effect_height::EXTAP, 0.0], exnt_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                }
                drew = true;
            }
            drew
        }
        HitEffectKind::FlickLeft | HitEffectKind::FlickRight => {
            // `chusanApp.exe:0x00b45339` / `0x00b454e0` / `0x00b47698`: `FlickRight` (`0x0f`)
            // mirrors the flick reaction and bomb horizontally (`scale.x *= -1.0`).
            let flick_scale = if kind == HitEffectKind::FlickRight { [-PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT] } else { s16 };
            let mut drew = false;
            if let Some(scene) = &effect.tap_keybeam {
                paint_effect_instance_tagged(framebuffer, scene, [cx, KEY_BEAM_HEIGHT, 0.0], keybeam_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(scene) = &effect.flick_reaction {
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::REACTION, 0.0], flick_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some(scene) = &effect.flick_bomb {
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::FLICK_BOMB, 0.0], flick_scale, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            drew
        }
        HitEffectKind::HoldSlideTick => {
            // Each hold/slide tick replays the tap spark spray across the held width, which is
            // what builds the rising gold columns over held notes on the cabinet (IRIS OUT capture).
            if let Some(scene) = &effect.tap_bomb {
                paint_effect_instance_on_lane(framebuffer, scene, [cx, effect_height::TAP_BOMB, 0.0], tap_bomb_scale(width), age_seconds, tint, Some(tag));
            }
            true
        }
        HitEffectKind::AirUp => {
            // `chusanApp.exe:0x00b45202..0x00b45324`: pick smallest bucket `bw >= width` and scale
            // horizontally by `width / bw`.
            if let Some((bw, scene)) = effect.air_up_bomb_for(width) {
                let sx = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32 / f32::from(bw));
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::AIR_BOMB, 0.0], [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT], age_seconds, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirDown => {
            if let Some((bw, scene)) = effect.air_down_bomb_for(width) {
                let sx = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32 / f32::from(bw));
                paint_effect_instance_tagged(framebuffer, scene, [cx, effect_height::AIR_BOMB, 0.0], [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT], age_seconds, [1.0; 4], false, Some(tag), None);
                true
            } else {
                false
            }
        }
        HitEffectKind::AirAction => {
            // Exact `chusanApp.exe` (`AirHoldNote:0xc5ef9f..0xc5f01c`, `AirSlideNote:0xc63279..0xc6334c`,
            // `NotesEffectTableRecord[12]`):
            // 1. `EF_Tap_Bomb` (`23`) at `(cx, y_action, 0)` with uniform `16x` scale.
            // 2. `EffectManager::0xb44b80` (`EF_AirHold_Section_*`, tag `100`) at `(cx, y_action, 0)`
            //    with X scale `16 * (width / bw)` (`0x1954210`).
            // 3. `EffectManager::0xb44cb0` (`EF_AirBounce_KeyBeam`, tag `400`) at
            //    `(cx, -15.574 * 16, 0)` with uniform `16x` scale (`0xc1792f1b = -15.574`).
            let y = chunithm_air_height_to_y(if height > 0 { height } else { STANDARD_AIR_HEIGHT }) as f32;
            let mut drew = false;
            if let Some(scene) = &effect.tap_bomb {
                paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some((bw, scene)) = effect.air_hold_section_for(width) {
                let sx = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32 / f32::from(bw));
                paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT], age_seconds, [1.0; 4], false, Some(AIR_HOLD_SECTION_TAG), None);
                drew = true;
            }
            if let Some(scene) = &effect.air_bounce_keybeam
                && age_seconds <= scene.duration_seconds.max(SHORTEST_BOUNCE_BEAM_SECONDS)
            {
                paint_effect_instance_tagged(
                    framebuffer,
                    scene,
                    [cx, BOUNCE_BEAM_CABINET_Y * PLAYFIELD_UNITS_PER_CABINET_UNIT, 0.0],
                    s16,
                    age_seconds,
                    [1.0; 4],
                    false,
                    Some(BOUNCE_BEAM_TAG),
                    None,
                );
                drew = true;
            }
            drew
        }
        HitEffectKind::AirActionEnd => {
            // Exact `chusanApp.exe` (`NotesEffectTableRecord[13]` + `0xb44b80` + `0xb44cb0`):
            // `EF_AirBounce_BombFin` (`45`), `EF_AirHold_Section_*` (tag `100`), and
            // `EF_AirBounce_KeyBeam` (tag `400` at `Y = -15.574 * 16`).
            let y = chunithm_air_height_to_y(if height > 0 { height } else { STANDARD_AIR_HEIGHT }) as f32;
            let mut drew = false;
            if let Some(scene) = &effect.air_bounce_fin {
                paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
                drew = true;
            }
            if let Some((bw, scene)) = effect.air_hold_section_for(width) {
                let sx = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width.clamp(1.0, WIDEST_NOTE_WIDTH) as f32 / f32::from(bw));
                paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT], age_seconds, [1.0; 4], false, Some(AIR_HOLD_SECTION_TAG), None);
                drew = true;
            }
            if let Some(scene) = &effect.air_bounce_keybeam
                && age_seconds <= scene.duration_seconds.max(SHORTEST_BOUNCE_BEAM_SECONDS)
            {
                paint_effect_instance_tagged(
                    framebuffer,
                    scene,
                    [cx, BOUNCE_BEAM_CABINET_Y * PLAYFIELD_UNITS_PER_CABINET_UNIT, 0.0],
                    s16,
                    age_seconds,
                    [1.0; 4],
                    false,
                    Some(BOUNCE_BEAM_TAG),
                    None,
                );
                drew = true;
            }
            drew
        }
        HitEffectKind::AirHoldEnd | HitEffectKind::AirSlideTick => {
            // `chusanApp.exe`: `EndNoAction` spawns no end bomb, and `AirSlideNote:0xc6312c`
            // (`NotesEffectTableRecord[11]`) has bomb ID `0` (only `EF_Tap_text` popup).
            true
        }
        HitEffectKind::AirHoldTick => {
            // Exact `chusanApp.exe` (`AirHoldNote:0xc5eebb`, `NotesEffectTableRecord[10]`):
            // `EF_Tap_Bomb` (`23`) at `(cx, y_hold, 0)` with uniform `16x` scale.
            let y = chunithm_air_height_to_y(if height > 0 { height } else { STANDARD_AIR_HEIGHT }) as f32;
            if let Some(scene) = &effect.tap_bomb {
                paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
            }
            true
        }
        HitEffectKind::AirCrush => {
            // Exact `chusanApp.exe` (`AirLadderNote:0xc4e95f`, `NotesEffectTableRecord[18]` = `60`,
            // `EffectManager::0xb451c0`): `CHU_EF_AirLad_Bombfin_v10.afb` at the step's
            // `(cx, bar_y, 0)` with uniform `[16, 16, 16]` scale (no horizontal width stretch).
            let Some(scene) = &effect.air_crush_fin else { return false };
            let y = chunithm_air_crush_bar_y(if height > 0 { height } else { STANDARD_AIR_HEIGHT }) as f32;
            paint_effect_instance_tagged(framebuffer, scene, [cx, y, 0.0], s16, age_seconds, [1.0; 4], false, Some(tag), None);
            true
        }
        HitEffectKind::Damage => {
            let Some(scene) = &effect.damage_lightning else { return false };
            let sx = PLAYFIELD_UNITS_PER_CABINET_UNIT * (width as f32 * damage_width::SCALE_PER_LANE).clamp(damage_width::SMALLEST_SCALE, damage_width::LARGEST_SCALE);
            paint_effect_instance_tagged(framebuffer, scene, [cx, 0.0, 0.0], [sx, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT], age_seconds, [1.0; 4], false, None, None);
            true
        }
    }
}

pub(crate) fn paint_hit_effects(framebuffer: &mut Framebuffer, effect: &ChunithmEffectPack, engine: &GameEngine) {
    for flash in &engine.flashes {
        paint_chunithm_flash_effect(
            framebuffer,
            effect,
            flash.kind,
            flash.judgment,
            flash.lane_center,
            flash.width,
            flash.height,
            flash.age as f32,
        );
    }
}

/// Sustain effect under every held ground SLIDE.
pub(crate) fn paint_slide_sustain_effect(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
) {
    let Some(scene) = effect.hold_keep.as_ref() else {
        return;
    };
    for &index in visible {
        let note = &chart.notes[index];
        let note_state = &engine.states[index];
        // `NotesEffectTableRecord.bin` assigns `keep = 44` (`CHU_EF_Slide_Keep_v10.afb`) only to
        // Slide / SlideChain / SlideEnd; Hold / HoldEnd have `keep = 0` (no sustain keep VFX).
        if note.kind != PlayNoteKind::Slide || note_state.long_state != sustain_state::HELD {
            continue;
        }
        let Some((lane, width, _)) = note.sample_path_at(visual_time) else { continue };
        let cx = lane_center_x(lane, width) as f32;

        /// 40 frames at 60 fps.
        const KEEP_CYCLE_SECONDS: f32 = 40.0 / 60.0;
        let t = (engine.animation_time as f32).rem_euclid(KEEP_CYCLE_SECONDS);
        chunithm_scenes::paint_effect_instance_tagged(
            framebuffer,
            scene,
            [cx, effect_height::SLIDE_SUSTAIN, 0.0],
            CABINET_MODEL_SCALE,
            t,
            [1.0, 1.0, 1.0, SLIDE_SUSTAIN_ALPHA],
            true,
            None,
            None,
        );
    }
}

/// Renders CHUNITHM's full-width AirHold active judge-line bar (`CHU_EF_Airhold_Keep_v10.afb`)
/// at the exact `KeyBeamManager::update` (`chusanApp.exe:0x00b59c36..0x00b59d64`) transform:
/// `(0.0, 15.574 * 16.0, 0.0)`, scale `[16, 16, 16]`, `tag = 1000`, `loop = true`.
pub(crate) fn paint_chunithm_air_hold_bar(framebuffer: &mut Framebuffer, effect: &ChunithmEffectPack, animation_time: f32) {
    if let Some(scene) = &effect.air_hold_keep {
        paint_effect_instance_tagged(
            framebuffer,
            scene,
            [0.0, AIR_HOLD_BAR_CABINET_Y * PLAYFIELD_UNITS_PER_CABINET_UNIT, 0.0],
            CABINET_MODEL_SCALE,
            animation_time,
            [1.0; 4],
            true,
            Some(AIR_HOLD_BAR_TAG),
            None,
        );
    }
}

/// Visibility of CHUNITHM's green AIR string line (`EF_Airhold_Float`): active only during
/// AIR-HOLD / AIR-SLIDE notes (`KeyBeamManager::update` @ `0xb59dd3`, where standalone AIR-UP /
/// AIR-DOWN and AIR-CRUSH / `AirLadderNote` never activate the air judge line), fading out over
/// the 5-frame color ramp.
pub(crate) fn air_line_visibility(engine: &GameEngine) -> f32 {
    const HOLD_SECONDS: f64 = 0.1;
    const FADE_SECONDS: f64 = 5.0 / 60.0;
    let held = if engine.air_hold_active { engine.air_line_alpha.max(0.0) } else { 0.0 };
    engine
        .flashes
        .iter()
        .filter(|f| {
            matches!(
                f.kind,
                HitEffectKind::AirAction | HitEffectKind::AirActionEnd | HitEffectKind::AirHoldEnd
            )
        })
        .map(|f| (1.0 - (f.age - HOLD_SECONDS).max(0.0) / FADE_SECONDS).clamp(0.0, 1.0) as f32)
        .fold(held, f32::max)
}

pub(crate) fn paint_chunithm_air_line(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    visibility: f32,
    active: bool,
    air_hand_height: Option<f32>,
    animation_time: f32,
) {
    if visibility <= SMALLEST_LINE_VISIBILITY {
        return;
    }
    let Some(scene) = &effect.air_float else { return };
    // Map standard `c2s` Air height (`80` = `5.0`) to `70 mm` (lowest red IR bar `tag 2000`),
    // scaling proportionally across higher `AirSlide` heights (`55..=230 mm`).
    let ir_height_mm = air_hand_height
        .map(|h| (h * hand_height::MILLIMETRES_PER_HEIGHT_UNIT).round().clamp(hand_height::LOWEST_MILLIMETRES, hand_height::HIGHEST_MILLIMETRES) as i32)
        .or_else(|| active.then_some(hand_height::STANDARD_MILLIMETRES));
    paint_air_float_scene(framebuffer, scene, visibility, active, ir_height_mm, animation_time);
}

/// Renders one CHUNITHM floating judgment popup using `CHU_EF_Tap_text_v10.afb` /
/// `CHU_EF_Tap_textAirAction_v10.afb` at exact `16.0` scale, driven dynamically by
/// `NotesEffectTableRecord.bin` and `PlayOptionJudgePosTableRecord.bin`.
pub(crate) fn paint_chunithm_judge_popup(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    database: Option<&chunithm_game_data::database::ChunithmDatabase>,
    popup: &PopupEvent,
    settings: &PlaySettings,
) -> bool {
    if !popup.show_judge {
        return false;
    }
    // Dynamically look up `NotesEffectTableRecord.bin` record ID for this note event (`26` = AirAction text).
    let effect_record_id: u32 = match popup.effect_kind {
        HitEffectKind::Tap => notes_effect_record::TAP,
        HitEffectKind::ExTap(_) => notes_effect_record::EXTAP,
        HitEffectKind::HoldSlideTick => notes_effect_record::HOLD_SLIDE_TICK,
        HitEffectKind::FlickLeft | HitEffectKind::FlickRight => notes_effect_record::FLICK,
        HitEffectKind::AirUp => notes_effect_record::AIR_UP,
        HitEffectKind::AirDown => notes_effect_record::AIR_DOWN,
        HitEffectKind::AirHoldTick => notes_effect_record::AIR_HOLD_TICK,
        HitEffectKind::AirSlideTick => notes_effect_record::AIR_SLIDE_TICK,
        HitEffectKind::AirAction => notes_effect_record::AIR_ACTION,
        HitEffectKind::AirActionEnd => notes_effect_record::AIR_ACTION_END,
        HitEffectKind::AirHoldEnd => notes_effect_record::AIR_HOLD_END,
        HitEffectKind::Damage => notes_effect_record::DAMAGE,
        HitEffectKind::AirCrush => notes_effect_record::AIR_CRUSH,
    };
    let use_air_text = database
        .and_then(|d| d.notes_effect_uses_air_text(effect_record_id))
        .unwrap_or(matches!(
            popup.effect_kind,
            HitEffectKind::AirUp | HitEffectKind::AirDown | HitEffectKind::AirAction | HitEffectKind::AirActionEnd
        ));
    let scene = if use_air_text {
        effect.air_action_text.as_ref().or(effect.tap_text.as_ref())
    } else {
        effect.tap_text.as_ref()
    };
    let Some(scene) = scene else { return false };

    let base_tag = judgment_tag(popup.judgment);
    let tag = if popup.show_fast_late && popup.judgment != Judgment::Miss {
        match popup.detail {
            TimingDetail::Fast => base_tag + FAST_TAG_OFFSET,
            TimingDetail::Late => base_tag + LATE_TAG_OFFSET,
            TimingDetail::Exact => base_tag,
        }
    } else {
        base_tag
    };

    let x = lane_left_x(popup.lane_center) as f32;
    let y = if popup.is_air {
        chunithm_air_height_to_y(if popup.height > 0 { popup.height } else { STANDARD_AIR_HEIGHT }) as f32 * 0.5
    } else {
        0.0
    };
    let effect_z_offset = match popup.effect_kind {
        HitEffectKind::AirUp | HitEffectKind::AirDown => popup_cabinet_z::AIR_ARROW * PLAYFIELD_UNITS_PER_CABINET_UNIT,
        HitEffectKind::AirHoldTick
        | HitEffectKind::AirSlideTick
        | HitEffectKind::AirAction
        | HitEffectKind::Damage => popup_cabinet_z::AIR_LONG_AND_DAMAGE * PLAYFIELD_UNITS_PER_CABINET_UNIT,
        _ => 0.0,
    };
    let option_z_offset = database.map_or_else(
        || match settings.judge_position {
            lumina_play_settings::JudgePosition::Bottom => 0.0,
            lumina_play_settings::JudgePosition::Middle => popup_cabinet_z::POSITION_MIDDLE * PLAYFIELD_UNITS_PER_CABINET_UNIT,
            lumina_play_settings::JudgePosition::Top => popup_cabinet_z::POSITION_TOP * PLAYFIELD_UNITS_PER_CABINET_UNIT,
            lumina_play_settings::JudgePosition::Sky => popup_cabinet_z::POSITION_SKY * PLAYFIELD_UNITS_PER_CABINET_UNIT,
        },
        |d| d.judge_position_world_z(settings.judge_position as usize),
    );
    let z = effect_z_offset + option_z_offset;
    paint_effect_instance_tagged(
        framebuffer,
        scene,
        [x, y, z],
        CABINET_MODEL_SCALE,
        popup.age as f32,
        [1.0; 4],
        false,
        Some(tag),
        None,
    );
    true
}

pub(crate) fn paint_judge_popups(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    database: &ChunithmDatabase,
    engine: &GameEngine,
    settings: &PlaySettings,
) {
    for (air, behind) in [(true, true), (false, true), (true, false), (false, false)] {
        for popup in engine.popups.iter().filter(|popup| popup.is_air == air && popup.behind == behind) {
            paint_chunithm_judge_popup(framebuffer, effect, Some(database), popup, settings);
        }
    }
}
