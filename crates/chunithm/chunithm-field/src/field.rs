//! Notefield, divider lines, measure lines, judgment line, touch beams and field wall.

use chunithm_fumen::playback::CompiledChart;
use chunithm_play::{PlaySession, LaneGlowKind};
use chunithm_play::input::{InputState, LANE_COUNT};
use chunithm_acroarts::{paint_notefield_scene, paint_svo_model_at, paint_effect_instance_tagged};
use crate::assets::hit_effect_scenes::ChunithmEffectPack;
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::assets::stage::LoadedStage;
use lumina_graphics::camera::{FIELD_LANE_WIDTH, lane_center_x, lane_left_x};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, Framebuffer, GpuTexture, Vertex};
use lumina_play_settings::{FieldLineColor, PlaySettings};

/// CHUNITHM 1:1 track depth span under `nf_gamecamera.afb * 16.0` (`27.5°` FOV, `Z_judge = 0`).
pub(crate) const CHUNITHM_FIELD_Z_SPAN: f64 = 6400.0;

pub(crate) const CHUNITHM_FIELD_Z_NEAR: f32 = 240.0;

pub(crate) const CHUNITHM_FIELD_Z_FAR: f32 = -6960.0;
/// Lumina playfield units per CHUNITHM cabinet unit: the scale of every note model and effect scene.
pub(crate) const PLAYFIELD_UNITS_PER_CABINET_UNIT: f32 = 16.0;

/// [`PLAYFIELD_UNITS_PER_CABINET_UNIT`] on all three axes.
pub(crate) const CABINET_MODEL_SCALE: [f32; 3] = [PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT, PLAYFIELD_UNITS_PER_CABINET_UNIT];

/// Lanes across the field, which the divider lines split evenly.
const LANES_ACROSS_FIELD: f64 = 16.0;

/// Height of a measure line over the field, in playfield units.
const BAR_LINE_HEIGHT: f32 = 0.3;

/// Measure lines this far outside the visible time range are still looked at when no scroll
/// modifiers are active.
const BAR_LINE_TIME_MARGIN_SECONDS: f64 = 0.05;

/// `BarLineUpdate` (`chusanApp.exe:0x00dfa5f0..0x00dfa7ab`) cabinet-Z bounds and cap.
mod bar_line_bounds {
    pub(super) const JUDGMENT_Z: f64 = -65.0;
    pub(super) const FIELD_SPAN: f64 = 400.0;
    /// Far bound `0x1954574` (`-550.0` cabinet units).
    pub(super) const MIN_Z: f64 = -550.0;
    /// Near bound `0x1954578` (`+40.0` cabinet units).
    pub(super) const MAX_Z: f64 = 40.0;
    /// Maximum bar lines submitted per frame (`0x1965018`).
    pub(super) const MAX_VISIBLE: usize = 512;
}

/// Height of the judgment line model over the field, in playfield units.
const JUDGE_LINE_HEIGHT: f32 = 0.5;

/// Fade-in of a touch beam, the 3 frames in which `tag=140` of `CHU_EF_Tap_KeyBeam_v10.afb` goes `0 -> 0.588`.
const TOUCH_FADE_IN_SECONDS: f32 = 0.05;

/// Glows and beams at or below this alpha are not drawn.
const SMALLEST_VISIBLE_ALPHA: f32 = 0.002;

/// Height of a key beam over the field, in playfield units.
pub(crate) const KEY_BEAM_HEIGHT: f32 = 1.5;

/// Scene time a held touch beam is drawn at, just below the 3-frame wrap boundary of `tag=140`.
/// With `looping = true` and the fade-in in the tint, the beam ramps smoothly and stays solid while held.
const KEY_BEAM_HELD_ELAPSED_SECONDS: f32 = 0.0499;

/// The white touch beam in `CHU_EF_Tap_KeyBeam_v10.afb` (`node[5]`).
const KEY_BEAM_TOUCH_TAG: i32 = 140;

/// The plain lane glow of a pressed key.
mod lane_glow {
    pub(super) const ALPHA: f32 = 0.5;
    /// Playfield Z of the end toward the player, where the glow has its full alpha.
    pub(super) const NEAR_Z: f32 = 90.0;
    /// Playfield Z of the far end, where the glow has faded out.
    pub(super) const FAR_Z: f32 = -960.0;
}

/// `chusanApp.exe:0x00d810d0`: the CHUNITHM wall quad is `x = ±36`, `y = 0..54` cabinet units
/// (`16` Lumina units each). Its top edge is above the camera eye, so it hides all that is behind.
const FIELD_WALL_HALF_WIDTH: f32 = 576.0;

const FIELD_WALL_HEIGHT: f32 = 864.0_f32;

pub(crate) fn paint_chunithm_field_static(framebuffer: &mut Framebuffer, stage: &LoadedStage, settings: &PlaySettings, animation_time: f32) {
    // No gauge reaction: `BgStageObject` has no colour sync or gauge hook on `nf_` (`+0xdc`), which gets
    // one track-100 setMotion at load (`0x00d85f69`) and nothing after.
    if let Some(notefield_scene) = &stage.notefield_scene {
        paint_notefield_scene(framebuffer, notefield_scene, animation_time, settings.field_color);
    }
}

/// Resolves the active CHUNITHM field/barline color key (`purple`, `white`, `yellow`, etc.).
pub(crate) fn resolve_line_color_key<'a>(stage_line_color: &'a str, settings: &PlaySettings) -> &'a str {
    let raw = match settings.field_line_color {
        FieldLineColor::Auto => stage_line_color,
        FieldLineColor::Purple => "purple",
        FieldLineColor::Blue => "blue",
        FieldLineColor::White => "white",
        FieldLineColor::Green => "green",
        FieldLineColor::Lime => "olive",
        FieldLineColor::Orange => "orange",
        FieldLineColor::Red => "red",
        FieldLineColor::Skyblue => "skyblue",
        FieldLineColor::Yellow => "yellow",
    };
    if raw.eq_ignore_ascii_case("lime") || raw.eq_ignore_ascii_case("olive") {
        "olive"
    } else if raw.eq_ignore_ascii_case("cyan") || raw.eq_ignore_ascii_case("aqua") || raw.eq_ignore_ascii_case("skyblue") {
        "skyblue"
    } else if raw.eq_ignore_ascii_case("violet") || raw.eq_ignore_ascii_case("purple") {
        "purple"
    } else if raw.eq_ignore_ascii_case("gold") || raw.eq_ignore_ascii_case("yellow") {
        "yellow"
    } else if raw.eq_ignore_ascii_case("blue") {
        "blue"
    } else if raw.eq_ignore_ascii_case("green") {
        "green"
    } else if raw.eq_ignore_ascii_case("orange") {
        "orange"
    } else if raw.eq_ignore_ascii_case("red") {
        "red"
    } else if raw.eq_ignore_ascii_case("navy") {
        "navy"
    } else {
        "white"
    }
}

/// Draws CHUNITHM stage-colored lane divider lines (`chu_notesfield_line_*_{02,04,08,16}_v10.svo`),
/// extending from the top HUD bar (`Z = -6960`) past the judge line to the bottom edge (`Z = +240`).
pub(crate) fn paint_chunithm_field_lines(
    framebuffer: &mut Framebuffer,
    stage_line_color: &str,
    playfield: &ChunithmPlayfieldTexture,
    settings: &PlaySettings,
    wall_progress: f64,
) -> bool {
    let divisions = settings.field_lines.divisions();
    if divisions <= 1 {
        return true;
    }
    let color_key = resolve_line_color_key(stage_line_color, settings);
    let Some(texture) = playfield.field_line_for(color_key, divisions) else {
        return false;
    };
    let half_width = settings.field_lines.half_width() as f32;
    let step = LANES_ACROSS_FIELD / divisions as f64;
    // The wall stands at every step (`0x00d810d0`), so the dividers always end at it.
    let z_far = CHUNITHM_FIELD_Z_FAR.max((-wall_progress * CHUNITHM_FIELD_Z_SPAN) as f32);
    for i in 0..=divisions {
        let x = lane_left_x(i as f64 * step) as f32;
        framebuffer.draw_field_line_aa(x, half_width, z_far, CHUNITHM_FIELD_Z_NEAR, texture);
    }
    true
}

/// Returns the world-Z clip slab `(z_far, z_near)` for CHUNITHM 3D SVO notes & barlines,
/// keeping geometry strictly inside the deck (`[-wall_progress * CHUNITHM_FIELD_Z_SPAN, +240.0]`).
#[inline]
pub(crate) fn chunithm_note_z_clip(wall_progress: f64) -> (f32, f32) {
    let z_far = ((-wall_progress * CHUNITHM_FIELD_Z_SPAN) as f32).max(CHUNITHM_FIELD_Z_FAR);
    (z_far, CHUNITHM_FIELD_Z_NEAR)
}

/// Draws one CHUNITHM measure barline using `chu_barline_{color}_v10.svo`.
pub(crate) fn paint_chunithm_bar_line(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    stage_line_color: &str,
    settings: &PlaySettings,
    z: f32,
    wall_progress: f64,
    animation_time: f32,
) -> bool {
    let color_key = resolve_line_color_key(stage_line_color, settings);
    let Some(svo) = models.barline(color_key) else {
        return false;
    };
    paint_svo_model_at(
        framebuffer,
        svo,
        None,
        [0.0, BAR_LINE_HEIGHT, z],
        [0.0; 3],
        CABINET_MODEL_SCALE,
        [1.0; 4],
        animation_time,
        Some(chunithm_note_z_clip(wall_progress)),
    );
    true
}

pub(crate) fn paint_bar_lines(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
    models: &ChunithmNoteModels,
    stage_line_color: &str,
    settings: &PlaySettings,
    animation_time: f32,
) {
    // `BarLineUpdate` (`chusanApp.exe:0x00dfa5f0..0x00dfa7ab`):
    // iterates strictly future bars (`bar.time > visual_time`, `edi = current_bar_idx + 1`),
    // evaluates `soflan` (`apply_past = 0`, `use_dcm = 0`), and keeps bars with
    // `-550.0 <= Z_cab <= +40.0` (up to `512` per frame). `paint_chunithm_bar_line` clips to
    // the deck/wall slab via `chunithm_note_z_clip(wall_progress)`.
    let start = chart.bar_lines.partition_point(|b| b.time <= visual_time);
    let bars = if chart.has_scroll_modifiers {
        &chart.bar_lines[start..]
    } else {
        let max_t = visual_time + wall_progress * high_division + BAR_LINE_TIME_MARGIN_SECONDS;
        let end = chart.bar_lines.partition_point(|b| b.time <= max_t).max(start);
        &chart.bar_lines[start..end]
    };
    let mut drawn = 0usize;
    for bar in bars {
        let pg = chart.bar_progress(bar.time, visual_time, high_division);
        let z_cab = pg.mul_add(-bar_line_bounds::FIELD_SPAN, bar_line_bounds::JUDGMENT_Z);
        if !(bar_line_bounds::MIN_Z..=bar_line_bounds::MAX_Z).contains(&z_cab) || pg > wall_progress {
            continue;
        }
        let z = (-pg * CHUNITHM_FIELD_Z_SPAN) as f32;
        paint_chunithm_bar_line(framebuffer, models, stage_line_color, settings, z, wall_progress, animation_time);
        drawn += 1;
        if drawn >= bar_line_bounds::MAX_VISIBLE {
            break;
        }
    }
}

pub(crate) fn paint_chunithm_judge_line(
    framebuffer: &mut Framebuffer,
    models: &ChunithmNoteModels,
    animation_time: f32,
) -> bool {
    let Some(svo) = models.goalline() else {
        return false;
    };
    paint_svo_model_at(framebuffer, svo, None, [0.0, JUDGE_LINE_HEIGHT, 0.0], [0.0; 3], CABINET_MODEL_SCALE, [1.0; 4], animation_time, None);
    true
}

/// Renders retail CHUNITHM manual-touch lane keybeams (`KeyBeamManager::update` @ `chusanApp.exe:0x00b5a4d0..0x00b5a647`):
/// `CHU_EF_Tap_KeyBeam_v10.afb` `node[5]` (`tag = 140`, white touch beam) per held lane, suppressed
/// on lanes covered by an active ground HOLD/SLIDE sustain (`0x00b5a610..0x00b5a632`).
pub(crate) fn paint_chunithm_touch_keybeams(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    engine: &PlaySession,
    input: &chunithm_play::input::InputState,
) {
    let Some(scene) = &effect.tap_keybeam else {
        return;
    };
    for lane in 0..LANE_COUNT {
        if (engine.active_ground_long_lanes & (1u16 << lane)) != 0 {
            continue;
        }
        let glow = engine.lane_glows[lane];
        let ramp = if glow.kind == chunithm_play::LaneGlowKind::Touch {
            (glow.age as f32 / TOUCH_FADE_IN_SECONDS).clamp(0.0, 1.0)
        } else if input.lane_held(lane) {
            1.0
        } else {
            continue;
        };
        if ramp <= SMALLEST_VISIBLE_ALPHA {
            continue;
        }
        let cx = lane_center_x(lane as f64, 1.0) as f32;
        paint_effect_instance_tagged(
            framebuffer,
            scene,
            [cx, KEY_BEAM_HEIGHT, 0.0],
            CABINET_MODEL_SCALE,
            KEY_BEAM_HELD_ELAPSED_SECONDS,
            [1.0, 1.0, 1.0, ramp],
            true,
            Some(KEY_BEAM_TOUCH_TAG),
            None,
        );
    }
}

pub(crate) fn paint_lane_glows(framebuffer: &mut Framebuffer, engine: &PlaySession, input: &InputState) {
    // Active key touch glow beams (Z `[-960, +90]`), drawn while the hit effect scenes are switched off.
    // Suppressed on lanes covered by an active ground HOLD/SLIDE sustain (`active_ground_long_lanes`),
    // matching `chusanApp.exe:0x00b5a610..0x00b5a632` (`KeyBeamManager::update`).
    for lane in 0..LANE_COUNT {
        if (engine.active_ground_long_lanes & (1u16 << lane)) != 0 {
            continue;
        }
        let x0 = lane_left_x(lane as f64) as f32;
        let x1 = x0 + FIELD_LANE_WIDTH as f32;
        let held = input.lane_held(lane);
        let glow = engine.lane_glows[lane];
        let (r, g, b, alpha, z_near) = match glow.kind {
            LaneGlowKind::Touch => {
                // 50ms ramp-in, pure white `[1.0, 1.0, 1.0, 0.5]` held while finger is pressed.
                let ramp = (glow.age as f32 / TOUCH_FADE_IN_SECONDS).clamp(0.0, 1.0);
                (1.0, 1.0, 1.0, lane_glow::ALPHA * ramp, lane_glow::NEAR_Z)
            }
            _ if held => (1.0, 1.0, 1.0, lane_glow::ALPHA, lane_glow::NEAR_Z),
            _ => continue,
        };
        if alpha <= SMALLEST_VISIBLE_ALPHA {
            continue;
        }
        let near_c = [r, g, b, alpha];
        let far_c = [r, g, b, 0.0];
        let quad = [
            Vertex::with_color([x0, 0.0, lane_glow::FAR_Z], [0.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, lane_glow::FAR_Z], [1.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, z_near], [1.0, 1.0], near_c),
            Vertex::with_color([x0, 0.0, z_near], [0.0, 1.0], near_c),
        ];
        framebuffer.draw_quad_solid(quad, BlendMode::Additive);
    }
}

pub(crate) fn paint_field_wall(framebuffer: &mut Framebuffer, wall_progress: f64, wall_texture: Option<&GpuTexture>) {
    let Some(wall_texture) = wall_texture else {
        return;
    };
    let rail = FIELD_WALL_HALF_WIDTH;
    let z_wall = (-wall_progress * CHUNITHM_FIELD_Z_SPAN) as f32;
    let y_top = FIELD_WALL_HEIGHT;
    // Official CHUNITHM `A000/ddsFieldWall/CHU_UI_Fieldwall_*.dds` artwork spans the full curtain.
    let quad = [
        Vertex::new([-rail, y_top, z_wall], [0.0, 0.0]),
        Vertex::new([rail, y_top, z_wall], [1.0, 0.0]),
        Vertex::new([rail, 0.0, z_wall], [1.0, 1.0]),
        Vertex::new([-rail, 0.0, z_wall], [0.0, 1.0]),
    ];
    framebuffer.draw_quad_textured_bilinear(quad, wall_texture, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
}
