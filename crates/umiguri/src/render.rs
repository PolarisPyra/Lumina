//! Authentic UMIGURI NEXT 3D playfield renderer for GPUI (`game_pretty.js` `Bi()` / `Fi()`).
//!
//! Renders the complete textured 3D scene using UMIGURI's extracted DDS textures (`natsukawa.una`
//! & `core/textures/fieldBg*.dds`) into a perspective-correct BGRA8 [`Framebuffer`], composites it
//! into GPUI via [`Window::paint_image`], and overlays the UMIGURI play-mode top header HUD
//! (difficulty tag, title/artist, 10-block clear gauge, score, rank, JC/J/A/M counters).

#![expect(clippy::cast_possible_truncation, reason = "world coordinates and colors convert to f32 pixels/channels")]
#![expect(clippy::cast_precision_loss, reason = "note/lane indices and counts are small")]
#![expect(clippy::too_many_arguments, reason = "3D pass helpers take framebuffer, assets, chart, timing, and state")]

use std::f32::consts::PI;
use std::sync::OnceLock;

use gpui::{
    App, Bounds, ContentMask, Font, FontWeight, Hsla, Pixels, Point, SharedString, TextRun, Window, fill,
    font, point, px, rgba, size,
};
use margrete_model::{CRUSH_COLOUR_NONE, Difficulty, Direction};

use crate::assets::UmiguriAssets;
use crate::camera::{
    AIR_BASE_Y, FIELD_HALF_WIDTH, FIELD_LANE_WIDTH, FIELD_RAIL_HALF_WIDTH, FIELD_Z_FAR, FIELD_Z_NEAR,
    FIELD_Z_SPAN, air_height_to_y, chu_air_height_to_y, lane_center_x, lane_left_x, slant_j,
};
use crate::chart::{CompiledChart, CompiledNote, PathNode, PlayNoteKind};
use crate::dds::WrapMode;
use crate::engine::{
    GameEngine, HitEffectKind, HitFlash, Judgment, LaneGlowKind, NoteState, PopupEvent,
    TimingDetail,
};
use crate::input::InputState;
use crate::raster::{BlendMode, Framebuffer, GpuTexture, HudTextCache, RendererCache, TraceSeg, Vertex};
use crate::settings::{FieldInfo, SkinMode, UmiguriSettings};
use crate::surfride::SurfRideTextSlot;

/// Visible scroll progress range (`Pg ∈ [-0.0625, 0.84]`, `game_pretty.js` line 178806).
const PG_MIN: f64 = -0.0625;
const PG_AIR_MIN: f64 = -0.25;
/// CHUNITHM deck near edge (`CHU_FIELD_Z_NEAR = +240.0` in Lumina 16x playfield units, matching
/// `deck_z_clip = (-6961.0, 241.0)` in `acroarts/player.rs`). Clamping ground notes to `CHU_PG_MIN`
/// guarantees missed or negative-`SFL` ground notes never render past the bottom edge of the deck.
/// For 3D Air ribbons (`JointAirSlide` `0x00c4076e` & `AirLadder` `0x00c42da2`), `chusanApp.exe`
/// clips at `Z_cab = +50.0` (`+115.0` cab = `+1840.0` Lumina past `Z_judge = -65.0`), so elevated
/// AirHold/AirSlide ribbons continue seamlessly past the green Air Judgment Line down to the
/// ground judge line and camera near plane.
const CHU_PG_MIN: f64 = -240.0 / 6400.0;
const CHU_PG_AIR_MIN: f64 = -1840.0 / 6400.0;
const PG_MAX: f64 = 0.84;

/// Ground note Z thickness (`R0 = 108.56`, half = `54.28`).
const NOTE_HALF_Z: f32 = 54.28;

/// UMIGURI width bucket table (`ni`, line 177629): maps lane width `1..=16` to `{1,2,3,4,6,8,16}`.
const WIDTH_BUCKET: [u8; 17] = [0, 1, 2, 3, 4, 6, 6, 8, 8, 8, 8, 16, 16, 16, 16, 16, 16];

/// UMIGURI air width ratio table (`Kt`, line 177548).
const AIR_WIDTH_RATIO: [f32; 17] = [
    0.0, 0.4, 0.5, 0.63, 0.69, 0.7, 0.7, 0.73, 0.75, 0.765, 0.78, 0.795, 0.81, 0.825, 0.84, 0.855, 0.87,
];

/// Song metadata shown in UMIGURI's play-mode top header HUD.
#[derive(Debug, Clone)]
pub struct ChartMeta {
    pub title: String,
    pub artist: String,
    pub difficulty: Difficulty,
    pub level: String,
    pub we_attribute: String,
}

impl Default for ChartMeta {
    fn default() -> Self {
        Self {
            title: String::from("Untitled"),
            artist: String::new(),
            difficulty: Difficulty::Master,
            level: String::new(),
            we_attribute: String::new(),
        }
    }
}

fn static_base_key(fb: &Framebuffer, settings: &UmiguriSettings, difficulty: Difficulty) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for v in [
        u64::from(fb.width),
        u64::from(fb.height),
        difficulty as u64,
        u64::from(settings.field_color),
        settings.field_lines as u64,
        settings.field_line_color as u64,
        settings.field_bg_theme as u64,
        u64::from(settings.field_wall),
    ] {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h | 1
}

/// Renders UMIGURI's complete 3D playfield into `fb` without touching GPUI.
pub fn render_3d_scene(
    fb: &mut Framebuffer,
    chart: &CompiledChart,
    meta: &ChartMeta,
    engine: &GameEngine,
    input: &InputState,
    settings: &UmiguriSettings,
) {
    let _ = render_3d_scene_with_text(fb, chart, meta, engine, input, settings);
}

/// Renders the complete 3D playfield + HUD into `fb` and returns any SurfRide GPUI text slots
/// (empty when using the built-in UMIGURI skin).
#[expect(clippy::too_many_lines, reason = "orchestrates UMIGURI and CHUNITHM 3D scene pass draw order")]
pub fn render_3d_scene_with_text(
    fb: &mut Framebuffer,
    chart: &CompiledChart,
    meta: &ChartMeta,
    engine: &GameEngine,
    input: &InputState,
    settings: &UmiguriSettings,
) -> Vec<SurfRideTextSlot> {
    let assets = UmiguriAssets::get();
    fb.begin_frame();
    let chu_pack = if settings.skin_mode == SkinMode::ChunithmData {
        crate::chunithm_fs::get_or_load_pack(&settings.chunithm_data_dir)
    } else {
        None
    };
    // CHUNITHM mode also applies the game's own `JudgeTiming.ini` `[OFFSET] DRAW` (retail `0`).
    let visual_time = engine.current_time + settings.visual_offset_secs()
        - chu_pack.as_deref().map_or(0.0, |pack| pack.db.draw_offset_secs());
    // CHUNITHM mode scrolls at the game's own rate from `PlayOptionSpeedTableRecord.bin`; the
    // UMIGURI skin keeps UMIGURI's curve.
    let hi_div = chu_pack
        .as_deref()
        .map_or_else(|| settings.hi_speed_divisor(), |pack| pack.db.hi_speed_divisor(settings.scroll_speed));
    let air_clip_lo = if chu_pack.is_some() { CHU_PG_AIR_MIN } else { PG_AIR_MIN };
    let wall_pg = if let Some(pack) = chu_pack.as_deref() {
        pack.db.field_wall_progress(settings.field_wall)
    } else {
        settings.field_wall_progress().min(PG_MAX)
    };
    fb.set_chunithm_playfield_mode(chu_pack.is_some());
    let chu_pf = chu_pack.as_ref().map(|p| p.playfield_tex());
    let chu_models = chu_pack.as_ref().map(|p| p.note_models());
    let chu_vfx = if settings.acro_vfx_enabled {
        chu_pack.as_ref().map(|p| p.vfx())
    } else {
        None
    };
    let z_span = if chu_pack.is_some() {
        crate::chunithm_skin::CHU_FIELD_Z_SPAN
    } else {
        FIELD_Z_SPAN
    };
    let stage_line_color = chu_pack
        .as_deref()
        .and_then(|p| p.catalog.find_stage(&settings.stage_id))
        .map_or("White", |e| e.line_color.as_str());

    // 1–4. Stage backdrop, playfield base/rails, and lane divider lines.
    if let Some(pack) = chu_pack.as_deref() {
        let stage = pack.load_stage(&settings.stage_id);

        if let Some(st) = &stage {
            let max_alt = st.stage_scene.nodes.iter().map(|n| n.alt_motions.len()).max().unwrap_or(0);
            let stage_motion = if engine.song_finish_age.is_some() && max_alt >= 2 {
                Some(2)
            } else if engine.display_gauge >= 3.0 && max_alt >= 1 {
                Some(1)
            } else {
                None
            };
            let split = st.stage_split(stage_motion);
            let fever = engine.display_gauge >= 3.0;
            let st_time = engine.anim_time.max(0.0) as f32;

            let mut sh = 0xcbf2_9ce4_8422_2325_u64;
            for b in st.id.bytes() {
                sh ^= u64::from(b);
                sh = sh.wrapping_mul(0x0100_0000_01b3);
            }
            for v in [
                u64::from(fb.width),
                u64::from(fb.height),
                u64::from(settings.field_color),
                stage_motion.map_or(0_u64, |m| (m as u64) + 1),
                u64::from(split.can_split),
                0x5354_4147_455f_4348,
            ] {
                sh ^= v;
                sh = sh.wrapping_mul(0x0100_0000_01b3);
            }
            let stage_key = sh | 1;
            if !fb.has_static_base(stage_key) {
                if split.can_split {
                    crate::acroarts::paint_stage_scene_static(fb, &st.stage_scene, split, stage_motion);
                }
                fb.capture_static_sky();
                fb.clear_transparent();
                if !st.notefield_animated {
                    crate::chunithm_skin::paint_chunithm_field_static(fb, st, settings, 0.0, false);
                }
                fb.capture_static_field(stage_key);
            }
            if settings.show_result_overlay && engine.result_ready_age.is_some() {
                fb.clear_transparent();
                let jacket_clone = fb.custom_jacket.clone();
                let track_num = fb.track_number;
                return crate::chunithm_skin::paint_chunithm_hud(
                    fb,
                    pack,
                    meta,
                    engine,
                    settings,
                    jacket_clone.as_ref(),
                    track_num,
                )
                .unwrap_or_default();
            }
            if split.can_split {
                fb.blit_static_sky();
                crate::acroarts::paint_stage_scene_dynamic(fb, &st.stage_scene, split, st_time, stage_motion);
            } else {
                crate::acroarts::paint_stage_scene(fb, &st.stage_scene, st_time, stage_motion);
            }
            // Non-arcade opt-in: composite a pre-song intro movie (`A000/movie/*.enc` via
            // `CHU_UI_Common_movie_00.srd`) over the 3D stage during playback. In `chusanApp.exe`,
            // `PartyMovie` (`0xdf1e90`) plays `MOVIE_Melodiniq` (3998) / `MOVIE_Younithm` (3999)
            // before `LoadMusic`, and `GameSetup_InitStart` (`0xdf20e1`) stops it (`setState(3)`)
            // before gameplay starts, so `bga_movie_enabled` defaults to `false`.
            if settings.bga_movie_enabled
                && engine.playing
                && engine.current_time >= 0.0
                && let Some(movie) = pack.catalog.find_movie_for_title(&meta.title)
                && let Some(frame_tex) = crate::bga_movie::sample_global_bga_frame(&movie.usm_path, engine.current_time)
                && let Some(hud) = pack.hud()
            {
                let vp = [0.0, 0.0, fb.width as f32, fb.height as f32];
                hud.render_bga_movie(fb, vp, &frame_tex, engine.current_time as f32);
            }
            if let Some(vfx) = chu_vfx.as_deref() {
                for f in &engine.flashes {
                    match f.kind {
                        HitEffectKind::ExTap(dir) if !settings.extap_effect_off => {
                            let spawn_ms = ((engine.current_time - f.age) * 1000.0).round() as i64 as u32;
                            let seed = spawn_ms ^ (f.lane_center * 16.0) as i32 as u32;
                            crate::chunithm_skin::paint_chunithm_extap_bg(fb, vfx, dir, f.judgment, f.age as f32, seed);
                        }
                        HitEffectKind::Damage => crate::chunithm_skin::paint_chunithm_damage_bg(fb, vfx, f.age as f32),
                        _ => {}
                    }
                }
            }
            if st.notefield_animated {
                crate::chunithm_skin::paint_chunithm_field_static(fb, st, settings, st_time, fever);
            } else {
                fb.blit_static_field();
                if fever {
                    crate::chunithm_skin::paint_fever_rail_pulse_public(fb, &st.notefield, st_time);
                }
            }
        }
        if let Some(pf) = chu_pf.as_deref() {
            crate::chunithm_skin::paint_chunithm_field_lines(fb, stage_line_color, pf, settings, wall_pg);
        }
        // The game builds the wall at every step, the default `-460` included (`0x00d810d0`).
        let wall_tex = pack.load_field_wall_tex(&settings.field_wall_id);
        paint_field_wall(fb, wall_pg, z_span, true, wall_tex.as_ref());
    } else {
        // Pure built-in UMIGURI sky + plates + 3D tile grid + static field cache.
        let base_key = static_base_key(fb, settings, meta.difficulty);
        if !fb.has_static_base(base_key) {
            paint_background_sky(fb, meta.difficulty);
            fb.capture_static_sky();

            fb.clear_transparent();
            paint_field_static(fb, settings, meta.difficulty);
            paint_field_lines(fb, settings, meta.difficulty, wall_pg);
            if settings.field_wall > 0 {
                paint_field_wall(fb, wall_pg, z_span, false, None);
            }
            fb.capture_static_field(base_key);
        }
        fb.blit_static_sky();
        paint_background_plates(fb, meta.difficulty, engine.anim_time as f32);

        // Behind-field pass (rendered BEFORE `blit_static_field()` so the playfield occludes it, matching
        // UMIGURI's stencil `NOTEQUAL 1` for the 24x24 3D background tile grid + `k.gc` ExTAP/Damage VFX).
        fb.set_bg_camera(true);
        paint_background_tile_grid(fb, meta.difficulty, engine.anim_time as f32);
        fb.set_bg_camera(false);
        paint_behind_field_fx(fb, assets, engine);

        fb.blit_static_field();
    }

    // Exact UMIGURI playfield draw order (`6889-6895`):
    // divider lines -> measure lines (`k.Dl`) -> judgment line (`k.Ul`) -> lane glows (`k.zl`) -> combo (`k.Ol`).
    paint_bar_lines(
        fb,
        chart,
        visual_time,
        hi_div,
        wall_pg,
        z_span,
        chu_models.as_deref(),
        stage_line_color,
        settings,
        engine.anim_time as f32,
    );

    if let Some(models) = chu_models.as_deref() {
        // `LayerTableRecord.bin`: `KeyBeam` (prio 12) draws before `GoalLine` (prio 13).
        if let Some(vfx) = chu_vfx.as_deref() {
            crate::chunithm_skin::paint_chunithm_touch_keybeams(fb, vfx, engine, input);
        } else {
            paint_lane_glows(fb, engine, input, true);
        }
        crate::chunithm_skin::paint_chunithm_judge_line(fb, models, engine.anim_time as f32);
    } else {
        paint_judgment_line(fb, assets);
        paint_lane_glows(fb, engine, input, false);
    }

    if let Some(pf) = chu_pf.as_deref() {
        crate::chunithm_skin::paint_chunithm_combo(fb, pf, chu_models.as_deref(), engine, settings);
    } else {
        paint_field_combo(fb, assets, engine, settings);
    }

    // Visibility culling into reusable `visible_scratch`:
    // - Standard charts: O(log N + visible) via `active_note_range` (uses `prefix_max_end_time`).
    // - `TIL`/`SPDMOD` charts: exact per-note progress-span check (also keeps active held long notes).
    let mut visible = std::mem::take(&mut fb.visible_scratch);
    visible.clear();
    if chart.has_scroll_mods {
        let clip_lo = air_clip_lo - 0.05;
        let clip_hi = wall_pg + 0.05;
        for (idx, note) in chart.notes.iter().enumerate() {
            if engine.states[idx].long_state == 1 {
                visible.push(idx);
                continue;
            }
            let head_pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
            let mut min_pg = head_pg;
            let mut max_pg = head_pg;
            if note.path.is_empty() {
                if note.end_time > note.time {
                    let end_pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.end_time, hi_div);
                    min_pg = min_pg.min(end_pg);
                    max_pg = max_pg.max(end_pg);
                }
            } else {
                for p in &note.path {
                    let pg = chart.note_progress(p.timeline, p.note_speed, visual_time, p.time, hi_div);
                    min_pg = min_pg.min(pg);
                    max_pg = max_pg.max(pg);
                }
            }
            if max_pg >= clip_lo && min_pg <= clip_hi {
                visible.push(idx);
            }
        }
    } else {
        let min_vis_time = visual_time + air_clip_lo * hi_div - 0.1;
        let max_vis_time = visual_time + wall_pg * hi_div + 0.1;
        let range = chart.active_note_range(min_vis_time, max_vis_time);
        for idx in range {
            if chart.notes[idx].end_time >= min_vis_time {
                visible.push(idx);
            }
        }
    }

    // 6. Ground long-note bodies (HOLD first, then SLIDE — `k.ec`).
    for &idx in &visible {
        let note = &chart.notes[idx];
        if note.kind == PlayNoteKind::Hold {
            paint_ground_long_body(fb, assets, chu_pf.as_deref(), chart, note, engine.states[idx].long_state, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
        }
    }
    for &idx in &visible {
        let note = &chart.notes[idx];
        if note.kind == PlayNoteKind::Slide {
            paint_ground_long_body(fb, assets, chu_pf.as_deref(), chart, note, engine.states[idx].long_state, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
        }
    }

    // 7. Ground note caps (CHUNITHM 3D `ntt_*_{01..16}.svo` + `.uvc`, or UMIGURI `txTap.dds`).
    paint_ground_notes(
        fb,
        assets,
        chu_models.as_deref(),
        chu_pf.as_deref(),
        chart,
        engine,
        &visible,
        visual_time,
        hi_div,
        wall_pg,
        z_span,
        settings.extap_effect_off,
        engine.anim_time as f32,
    );

    // 8. ExTAP idle aura (`txExTapEffect.dds`) & DAMAGE thunder (`fxDamageThunder.dds`) for UMIGURI skin
    // (CHUNITHM 3D `.svo` models already include animated ExTap aura and Damage sparks via `.uvc`).
    if chu_models.is_none() {
        paint_ground_idle_fx(fb, assets, chart, engine, &visible, visual_time, hi_div, wall_pg, z_span);
    }

    // Sort visible notes back-to-front by head `Pg` descending for painter's-order 3D Air passes.
    let mut air_order = std::mem::take(&mut fb.sort_scratch);
    air_order.clear();
    for &idx in &visible {
        let note = &chart.notes[idx];
        if matches!(
            note.kind,
            PlayNoteKind::Air { .. }
                | PlayNoteKind::AirHold { .. }
                | PlayNoteKind::AirSlide { .. }
                | PlayNoteKind::AirCrush { .. }
        ) {
            let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
            air_order.push((pg, idx));
        }
    }
    air_order.sort_by(|a, b| b.0.total_cmp(&a.0));

    // 9a. AirNotesShadow (Layer 22, prio 28): AirHold/AirSlide ground shadow (`chu_notes_fieldjoint_v10.dds`
    // in CHUNITHM, or UMIGURI AirSlide ground shadow `k.dc`) + AirAction ground shadows (`ntt_ahsdw`).
    for &(_, idx) in &air_order {
        let note = &chart.notes[idx];
        let st = &engine.states[idx];
        let draw_shadow = if chu_pack.is_some() {
            matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
        } else {
            matches!(note.kind, PlayNoteKind::AirSlide { .. })
        };
        if draw_shadow && st.long_state < 5 {
            paint_air_slide_shadows(fb, chu_pf.as_deref(), chart, note, visual_time, hi_div, wall_pg, z_span);
        }
    }
    for &(_, idx) in &air_order {
        let note = &chart.notes[idx];
        let st = &engine.states[idx];
        if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
            paint_air_action_ground(
                fb,
                assets,
                chu_models.as_deref(),
                chart,
                note,
                st,
                visual_time,
                hi_div,
                wall_pg,
                z_span,
                engine.anim_time,
            );
        }
    }

    if chu_pack.is_some() {
        // Exact `LayerTableRecord.bin` order:
        // Layer 23 (`AirNotesLeg`, prio 29) -> Layer 24 (`AirNotes`, prio 30) -> Layer 25 (`AirNotesRing`, prio 31).
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_long_post(fb, assets, chu_pf.as_deref(), chart, note, st.long_state, visual_time, hi_div, wall_pg, z_span);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_long_body(fb, assets, chu_pf.as_deref(), chart, note, st.long_state, visual_time, hi_div, wall_pg, z_span);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::AirCrush { color, axis, .. } = note.kind {
                paint_air_crush_trace(fb, assets, chu_pf.as_deref(), chart, note, color, axis, visual_time, hi_div, wall_pg, z_span);
            }
        }
        if engine.air_hold_active
            && let Some(vfx) = chu_vfx.as_deref()
        {
            crate::chunithm_skin::paint_chunithm_air_hold_bar(fb, vfx, engine.anim_time as f32);
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::Air { down, dir, inverted, .. } = note.kind
                && engine.states[idx].judgment.is_none()
            {
                paint_air_arrow(fb, assets, chu_models.as_deref(), chart, note, down, dir, inverted, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_action_boxes(fb, assets, chu_models.as_deref(), chart, note, st, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::AirCrush { head_judged, .. } = note.kind {
                paint_air_crush_boxes(fb, assets, chu_models.as_deref(), chart, note, &engine.states[idx], head_judged, visual_time, hi_div, wall_pg, z_span, engine.anim_time as f32);
            }
        }
    } else {
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_long_body(fb, assets, chu_pf.as_deref(), chart, note, st.long_state, visual_time, hi_div, wall_pg, z_span);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_long_post(fb, assets, chu_pf.as_deref(), chart, note, st.long_state, visual_time, hi_div, wall_pg, z_span);
            }
        }

        // 9b. Active Air-Hold judge line (`txAirHoldJudgeLine.dds`, `k.Jl`).
        if engine.air_hold_active {
            paint_air_hold_judge_line(fb, assets);
        }

        // 10a. Air-Crush traces (`txAirTrace.dds`).
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::AirCrush { color, axis, .. } = note.kind {
                paint_air_crush_trace(fb, assets, chu_pf.as_deref(), chart, note, color, axis, visual_time, hi_div, wall_pg, z_span);
            }
        }

        // 11. Air Arrows (UMIGURI `txAirUp/Down/R`).
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::Air { down, dir, inverted, .. } = note.kind
                && engine.states[idx].judgment.is_none()
            {
                paint_air_arrow(fb, assets, chu_models.as_deref(), chart, note, down, dir, inverted, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
            }
        }

        // 9c. AirHold bodies and 3D AirAction boxes + top walls.
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. }) && st.long_state < 5 {
                paint_air_long_body(fb, assets, chu_pf.as_deref(), chart, note, st.long_state, visual_time, hi_div, wall_pg, z_span);
            }
        }
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            let st = &engine.states[idx];
            if matches!(note.kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. }) && st.long_state < 5 {
                paint_air_action_boxes(fb, assets, chu_models.as_deref(), chart, note, st, visual_time, hi_div, wall_pg, z_span, engine.anim_time);
            }
        }

        // 10b. Air-Crush 3D beveled boxes.
        for &(_, idx) in &air_order {
            let note = &chart.notes[idx];
            if let PlayNoteKind::AirCrush { head_judged, .. } = note.kind {
                paint_air_crush_boxes(fb, assets, chu_models.as_deref(), chart, note, &engine.states[idx], head_judged, visual_time, hi_div, wall_pg, z_span, engine.anim_time as f32);
            }
        }
    }
    fb.sort_scratch = air_order;

    let is_chu = chu_pack.is_some();
    paint_slide_sustain_fx(fb, assets, is_chu, chu_vfx.as_deref(), chart, engine, &visible, visual_time);
    fb.visible_scratch = visible;
    paint_hit_effects(fb, assets, is_chu, chu_vfx.as_deref(), engine);
    if let Some(vfx) = chu_vfx.as_deref() {
        crate::chunithm_skin::paint_chunithm_air_line(
            fb,
            vfx,
            air_line_visibility(engine),
            engine.air_hold_active,
            engine.air_hand_height,
            engine.anim_time as f32,
        );
    }

    paint_judge_popups(
        fb,
        assets,
        is_chu,
        chu_vfx.as_deref(),
        chu_pack.as_deref().map(|p| p.db.as_ref()),
        engine,
        settings,
    );

    if !is_chu {
        paint_air_position_and_grid(fb, assets, engine);
    }

    if let Some(pack) = chu_pack.as_deref() {
        let jacket_clone = fb.custom_jacket.clone();
        let track_num = fb.track_number;
        return crate::chunithm_skin::paint_chunithm_hud(
            fb,
            pack,
            meta,
            engine,
            settings,
            jacket_clone.as_ref(),
            track_num,
        )
        .unwrap_or_default();
    }
    paint_hud_sprites(fb, assets, meta, engine, settings);
    Vec::new()
}

fn frame_cache_key(
    fb_w: u32,
    fb_h: u32,
    chart: &CompiledChart,
    meta: &ChartMeta,
    engine: &GameEngine,
    input: &InputState,
    settings: &UmiguriSettings,
    jacket_key: u64,
    track_number: u8,
) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(u64::from(fb_w));
    mix(u64::from(fb_h));
    mix(std::ptr::from_ref(chart) as u64);
    mix(meta.difficulty as u64);
    mix(jacket_key);
    mix(u64::from(track_number));
    for b in meta.level.bytes() {
        mix(u64::from(b));
    }
    mix((engine.current_time + settings.visual_offset_secs()).to_bits());
    mix(engine.anim_time.to_bits());
    mix(u64::from(engine.playing));
    mix(engine.clear_reached_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.song_finish_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.result_ready_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.skill_mid_cutin_age.map_or(u64::MAX, f64::to_bits));
    mix(engine.summary.combo as u64);
    mix(engine.summary.max_combo as u64);
    mix(u64::from(engine.display_score_u32()));
    mix(engine.summary.justice_critical as u64);
    mix(engine.summary.justice as u64);
    mix(engine.summary.attack as u64);
    mix(engine.summary.miss as u64);
    let (g_blocks, g_partial) = engine.display_gauge_parts();
    mix(u64::from(g_blocks));
    mix(u64::from(g_partial.to_bits()));
    mix(engine.flashes.len() as u64);
    mix(engine.popups.len() as u64);
    mix(u64::from(settings.scroll_speed));
    mix(u64::from(settings.field_wall));
    mix(u64::from(settings.field_color));
    mix(settings.field_lines as u64);
    mix(settings.field_line_color as u64);
    mix(settings.field_bg_theme as u64);
    mix(settings.field_info as u64);
    mix(settings.judge_pos as u64);
    mix(u64::from(settings.mirror));
    mix(u64::from(settings.auto_play));
    mix(settings.skin_mode as u64);
    mix(u64::from(settings.acro_vfx_enabled));
    mix(u64::from(settings.skip_entry_anim));
    mix(u64::from(settings.extap_effect_off));
    mix(u64::from(settings.small_field_counter));
    mix(u64::from(settings.bga_movie_enabled));
    mix(u64::from(settings.gauge_set_id));
    mix(u64::from(settings.result_page));
    mix(u64::from(settings.player_level));
    mix(u64::from(settings.player_rating_x100));
    mix(u64::from(settings.player_overpower_x100));
    mix(u64::from(settings.player_overpower_pct_x100));
    for s in [
        settings.chunithm_data_dir.as_str(),
        settings.stage_id.as_str(),
        settings.frame_id.as_str(),
        settings.nameplate_id.as_str(),
        settings.field_wall_id.as_str(),
        settings.trophy_primary_id.as_str(),
        settings.trophy_secondary_id.as_str(),
        settings.character_id.as_str(),
        settings.skill_id.as_str(),
        settings.avatar_wear_id.as_str(),
        settings.avatar_head_id.as_str(),
        settings.avatar_face_id.as_str(),
        settings.avatar_skin_id.as_str(),
        settings.avatar_item_id.as_str(),
        settings.avatar_front_id.as_str(),
        settings.avatar_back_id.as_str(),
        settings.player_team.as_str(),
        settings.player_name.as_str(),
        meta.title.as_str(),
        meta.artist.as_str(),
    ] {
        for b in s.bytes() {
            mix(u64::from(b));
        }
        mix(0xff);
    }
    mix(u64::from(engine.active_ground_long_lanes));
    let mut lane_mask = 0u32;
    for lane in 0..16 {
        if input.lane_held(lane) || engine.lane_glows[lane].kind != LaneGlowKind::None {
            lane_mask |= 1 << lane;
        }
    }
    if input.air_held() {
        lane_mask |= 1 << 16;
    }
    if engine.air_hold_active {
        lane_mask |= 1 << 17;
    }
    mix(u64::from(lane_mask));
    mix(engine.air_hand_y.map_or(0, f64::to_bits));
    mix(u64::from(engine.air_hand_height.map_or(0, f32::to_bits)));
    mix(u64::from(engine.air_line_alpha.to_bits()));
    h | 1
}

/// Visibility of CHUNITHM's green AIR string line (`EF_Airhold_Float`): active only during
/// AIR-HOLD / AIR-SLIDE notes (`KeyBeamManager::update` @ `0xb59dd3`, where standalone AIR-UP /
/// AIR-DOWN and AIR-CRUSH / `AirLadderNote` never activate the air judge line), fading out over
/// the 5-frame color ramp.
fn air_line_visibility(engine: &GameEngine) -> f32 {
    const HOLD_SEC: f64 = 0.1;
    const FADE_SEC: f64 = 5.0 / 60.0;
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
        .map(|f| (1.0 - (f.age - HOLD_SEC).max(0.0) / FADE_SEC).clamp(0.0, 1.0) as f32)
        .fold(held, f32::max)
}

/// The centered 16:9 playfield inside the available panel bounds.
#[must_use]
pub fn fit_16_9(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    let bw = f32::from(bounds.size.width).max(1.0);
    let bh = f32::from(bounds.size.height).max(1.0);
    let (w, h) = if bw * 9.0 > bh * 16.0 { (bh * 16.0 / 9.0, bh) } else { (bw, bw * 9.0 / 16.0) };
    let origin = gpui::point(bounds.origin.x + gpui::px((bw - w) * 0.5), bounds.origin.y + gpui::px((bh - h) * 0.5));
    Bounds::new(origin, gpui::size(gpui::px(w), gpui::px(h)))
}

fn snap_to_device_pixels(fitted: Bounds<Pixels>, scale: f32, fb_w: u32, fb_h: u32) -> Bounds<Pixels> {
    let scale = scale.max(f32::EPSILON);
    let (w, h) = (fb_w as f32, fb_h as f32);
    let cx = (f32::from(fitted.origin.x) + f32::from(fitted.size.width) * 0.5) * scale;
    let cy = (f32::from(fitted.origin.y) + f32::from(fitted.size.height) * 0.5) * scale;
    let (x0, y0) = ((cx - w * 0.5).round(), (cy - h * 0.5).round());
    let origin = gpui::point(gpui::px(x0 / scale), gpui::px(y0 / scale));
    Bounds::new(origin, gpui::size(gpui::px(w / scale), gpui::px(h / scale)))
}

pub fn paint_game_view(
    bounds: Bounds<Pixels>,
    chart: &CompiledChart,
    meta: &ChartMeta,
    engine: &GameEngine,
    input: &InputState,
    settings: &UmiguriSettings,
    focused: bool,
    cache: &mut RendererCache,
    window: &mut Window,
    cx: &mut App,
) {
    let outer = bounds;
    let fitted = fit_16_9(outer);
    let scale = window.scale_factor();
    let fb_w = (f32::from(fitted.size.width) * scale).round().clamp(16.0, 7680.0) as u32;
    let fb_h = (fb_w * 9 / 16).max(9);
    let bounds = snap_to_device_pixels(fitted, scale, fb_w, fb_h);
    let (fb_w, fb_h) = if cache.freeze_size && !cache.last_meshes.is_empty() { cache.last_fb() } else { (fb_w, fb_h) };

    let key = frame_cache_key(
        fb_w,
        fb_h,
        chart,
        meta,
        engine,
        input,
        settings,
        cache.jacket_key,
        cache.track_number,
    );
    let meshes = if cache.last_frame_key == key && !cache.last_meshes.is_empty() {
        cache.last_meshes.clone()
    } else {
        let fb = cache.fb.get_or_insert_with(|| Framebuffer::new(fb_w, fb_h));
        fb.recycle_layers(std::mem::take(&mut cache.prev_meshes));
        fb.resize(fb_w, fb_h);
        fb.set_jacket(cache.custom_jacket.clone(), cache.jacket_key);
        fb.set_track_number(cache.track_number);

        let text_slots = render_3d_scene_with_text(fb, chart, meta, engine, input, settings);
        let next = fb.finish_layers();
        cache.prev_meshes = std::mem::take(&mut cache.last_meshes);
        cache.last_meshes.clone_from(&next);
        cache.last_surfride_text = text_slots;
        cache.last_frame_key = key;
        cache.set_last_fb((fb_w, fb_h));
        next
    };

    let (eff_w, eff_h) = cache.last_fb();
    window.paint_quad(fill(outer, gpui::black()));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for mesh in meshes {
            window.paint_mesh(bounds, mesh);
        }
        if settings.skin_mode == SkinMode::ChunithmData && !cache.last_surfride_text.is_empty() {
            crate::chunithm_skin::paint_surfride_text_slots(
                bounds,
                eff_w,
                eff_h,
                &cache.last_surfride_text,
                engine.anim_time as f32,
                &mut cache.hud_text_cache,
                window,
                cx,
            );
        } else {
            paint_play_header_hud(bounds, meta, chart.end_time, engine, settings, focused, &mut cache.hud_text_cache, window, cx);
        }
    });
}

// ---------------------------------------------------------------------------
// 1. Background & Field Base
// ---------------------------------------------------------------------------

fn paint_background_sky(fb: &mut Framebuffer, difficulty: Difficulty) {
    if difficulty == Difficulty::WorldsEnd {
        // `_default_we` (`b.le` 180040..180056): pure black background.
        fb.clear_corner_gradient([0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]);
    } else {
        // Exact `_default_umiguri_new` 4-corner diagonal gradient (`b.Ec` 179835..179875):
        // TL `[46, 24, 104]`, TR `[139, 22, 93]`, BL `[85, 43, 61]`, BR `[248, 149, 49]`.
        fb.clear_corner_gradient([46, 24, 104], [139, 22, 93], [85, 43, 61], [248, 149, 49]);
    }
}

fn paint_background_plates(fb: &mut Framebuffer, difficulty: Difficulty, anim_time: f32) {
    if difficulty == Difficulty::WorldsEnd {
        return;
    }
    // 8 static-position pulsing `bg_plates` (`b.Ec`): equal horizontal bands with downward sweeping pulse wave.
    let h = fb.height as f32;
    let band_h = h / 8.0;
    for i in 0..8 {
        let fi = i as f32;
        let phase = (anim_time - 0.5 * fi).rem_euclid(4.0);
        let pulse = (1.0 - phase * 0.5).max(0.0);
        let opacity = pulse * (1.0 - fi / 8.0) * 0.75;
        if opacity <= 0.004 {
            continue;
        }
        let y0 = (fi * band_h).floor() as i32;
        let y1 = ((fi + 1.0) * band_h).ceil() as i32;
        fb.fill_2d_plate_sky(y0, y1, [138, 26, 176], 0.25 * opacity, opacity);
    }
}

/// Deterministic fast hash in `[0, 1)` for procedural UMIGURI background tiles and VFX particles.
#[inline]
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00ff_ffff) as f32 / 16_777_216.0
}

#[derive(Clone, Copy)]
struct BgTile {
    x_center: f32,
    h0: f32,
    off_t: f32,
    bob_freq: f32,
    off_y: f32,
    normal_alpha: f32,
}

fn bg_tile_table() -> &'static [BgTile; 576] {
    static TABLE: OnceLock<[BgTile; 576]> = OnceLock::new();
    TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let idx = i as u32;
            let col = idx % 24;
            let h0 = hash01(idx.wrapping_mul(0x9e37_79b9) ^ 0x1234_5678);
            let off_t = hash01(idx ^ 0x517c_c1b7) * 4.0;
            let spd = 0.8 + hash01(idx ^ 0x243f_6a88) * 1.4;
            let off_y = (hash01(idx ^ 0x85a3_08d3) - 0.5) * 12.0;
            let edge_fade = (1.0 - ((col as f32 / 12.0) - 1.0).abs()).clamp(0.0, 1.0);
            BgTile {
                x_center: (col as f32 - 11.5) * 60.0,
                h0,
                off_t,
                bob_freq: (PI * 0.5) / spd,
                off_y,
                normal_alpha: 0.125 * edge_fade,
            }
        })
    })
}

fn paint_background_tile_grid(fb: &mut Framebuffer, difficulty: Difficulty, anim_time: f32) {
    // Exact `b.Ec` / `b.le` 24x24 scrolling & bobbing 3D tile grid (`fov=75°`, `eye=(0,200,700)`, `target=(0,0,470)`).
    const AREA: f32 = 1440.0;
    const HALF_TILE: f32 = 27.5;
    let tiles = bg_tile_table();
    let is_we = difficulty == Difficulty::WorldsEnd;
    let glitch_t = (anim_time * 12.0) as u32;
    let base_z_shift = anim_time * 25.0;

    for row in 0..24_u32 {
        let z_center = (base_z_shift + row as f32 * 60.0).rem_euclid(AREA) - 600.0;
        if z_center > 650.0 {
            continue;
        }
        let row_base = (row * 24) as usize;
        for col in 0..24_usize {
            let idx = (row_base + col) as u32;
            let tile = tiles[row_base + col];
            if is_we {
                if tile.h0 > 0.75 {
                    continue;
                }
            } else if tile.normal_alpha <= 0.004 {
                continue;
            }
            let bob = if tile.h0 < 0.75 {
                4.0 * ((anim_time + tile.off_t) * tile.bob_freq).sin() + tile.off_y
            } else {
                0.0
            };
            let color = if is_we {
                let gh = hash01(idx ^ glitch_t.wrapping_mul(0x27d4_eb2d));
                let a = (0.18 + 0.32 * gh).clamp(0.0, 0.5);
                if gh < 0.25 {
                    let hue = hash01(idx.wrapping_add(glitch_t)) * 6.0;
                    let r = ((hue - 3.0).abs() - 1.0).clamp(0.0, 1.0);
                    let g = (2.0 - (hue - 2.0).abs()).clamp(0.0, 1.0);
                    let b = (2.0 - (hue - 4.0).abs()).clamp(0.0, 1.0);
                    [r, g, b, a]
                } else {
                    [0.35, 0.28, 0.45, a * 0.5]
                }
            } else {
                [111.0 / 255.0, 38.0 / 255.0, 158.0 / 255.0, tile.normal_alpha]
            };
            let quad = [
                Vertex::with_color([tile.x_center - HALF_TILE, bob, z_center - HALF_TILE], [0.0, 0.0], color),
                Vertex::with_color([tile.x_center + HALF_TILE, bob, z_center - HALF_TILE], [1.0, 0.0], color),
                Vertex::with_color([tile.x_center + HALF_TILE, bob, z_center + HALF_TILE], [1.0, 1.0], color),
                Vertex::with_color([tile.x_center - HALF_TILE, bob, z_center + HALF_TILE], [0.0, 1.0], color),
            ];
            fb.draw_quad_solid(quad, BlendMode::Alpha);
        }
    }
}

fn paint_field_static(
    fb: &mut Framebuffer,
    settings: &UmiguriSettings,
    difficulty: Difficulty,
) {
    let bg_tex = UmiguriAssets::decode_field_bg(settings.field_bg_theme, difficulty);
    let z_near = FIELD_Z_NEAR as f32;
    let z_far = FIELD_Z_FAR as f32;
    let half = FIELD_HALF_WIDTH as f32;
    let rail = FIELD_RAIL_HALF_WIDTH as f32;
    let white = [1.0, 1.0, 1.0, 1.0];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Exact 3-slice field quad `J.Ho` (`177904..177953`):
    // Left rail `[-579, -512]` U `[0, 0.0625]`, Center `[-512, 512]` U `[0.0625, 0.9375]`, Right `[512, 579]` U `[0.9375, 1]`.
    // V = 1.0 at `Z = -5120` (far), V = 0.0 at `Z = +200` (near).
    // Rendered with mip-selected bilinear filtering (baked once into `static_field` at 0 ms/frame).
    let slices = [
        (-rail, -half, 0.0_f32, 0.0625_f32),
        (-half, half, 0.0625_f32, 0.9375_f32),
        (half, rail, 0.9375_f32, 1.0_f32),
    ];
    for (x0, x1, u0, u1) in slices {
        let quad = [
            Vertex::new([x0, 0.0, z_far], [u0, 1.0]),
            Vertex::new([x1, 0.0, z_far], [u1, 1.0]),
            Vertex::new([x1, 0.0, z_near], [u1, 0.0]),
            Vertex::new([x0, 0.0, z_near], [u0, 0.0]),
        ];
        fb.draw_quad_textured_bilinear(quad, bg_tex, clamp, BlendMode::Alpha, white);
    }

    // `fieldColor` darkness overlay (`J.No`, `177889..177904`).
    let dark_a = settings.field_darkness();
    if dark_a > 0.005 {
        let c = [0.0, 0.0, 0.0, dark_a];
        let quad = [
            Vertex::with_color([-half, 0.0, z_far], [0.0, 0.0], c),
            Vertex::with_color([half, 0.0, z_far], [1.0, 0.0], c),
            Vertex::with_color([half, 0.0, z_near], [1.0, 1.0], c),
            Vertex::with_color([-half, 0.0, z_near], [0.0, 1.0], c),
        ];
        fb.draw_quad_solid(quad, BlendMode::Alpha);
    }
}

fn paint_lane_glows(fb: &mut Framebuffer, engine: &GameEngine, input: &InputState, skip_judge_beam: bool) {
    // Active key touch & judgment lane glow beams (`k.zl`, `J.Oo`/`J.Vo`: Z `[-960, +90]` touch, `[-960, 0]` judge).
    // Suppressed on lanes covered by an active ground HOLD/SLIDE sustain (`active_ground_long_lanes`),
    // matching both UMIGURI and `chusanApp.exe:0x00b5a610..0x00b5a632` (`KeyBeamManager::update`).
    for lane in 0..16 {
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
                let ramp = (glow.age as f32 / 0.05).clamp(0.0, 1.0);
                (1.0, 1.0, 1.0, 0.5 * ramp, 90.0_f32)
            }
            LaneGlowKind::JusticeCritical if !skip_judge_beam => {
                let fade = (1.0 - glow.age as f32 / 0.14).clamp(0.0, 1.0);
                (1.0, 0.88, 0.35, 0.48 * fade, 0.0)
            }
            LaneGlowKind::Justice if !skip_judge_beam => {
                let fade = (1.0 - glow.age as f32 / 0.14).clamp(0.0, 1.0);
                (1.0, 0.58, 0.16, 0.42 * fade, 0.0)
            }
            LaneGlowKind::Attack if !skip_judge_beam => {
                let fade = (1.0 - glow.age as f32 / 0.14).clamp(0.0, 1.0);
                (0.22, 0.86, 0.32, 0.38 * fade, 0.0)
            }
            _ if held => (1.0, 1.0, 1.0, 0.5, 90.0),
            _ => continue,
        };
        if alpha <= 0.002 {
            continue;
        }
        let near_c = [r, g, b, alpha];
        let far_c = [r, g, b, 0.0];
        let quad = [
            Vertex::with_color([x0, 0.0, -960.0], [0.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, -960.0], [1.0, 0.0], far_c),
            Vertex::with_color([x1, 0.0, z_near], [1.0, 1.0], near_c),
            Vertex::with_color([x0, 0.0, z_near], [0.0, 1.0], near_c),
        ];
        fb.draw_quad_solid(quad, BlendMode::Additive);
    }
}

fn paint_field_lines(
    fb: &mut Framebuffer,
    settings: &UmiguriSettings,
    difficulty: Difficulty,
    wall_pg: f64,
) {
    let divs = settings.field_lines.divisions();
    if divs <= 1 {
        return;
    }
    let tex = UmiguriAssets::decode_field_line(settings.field_line_color, difficulty);
    let hw = settings.field_lines.half_width() as f32;
    let step = 16.0 / divs as f64;
    // Clip far extent to `field_wall` when lane cover is active (`k.Hl` depth-occludes `k.Pl`).
    let z_far = if settings.field_wall > 0 {
        (-3840.0_f32).max((-wall_pg * FIELD_Z_SPAN) as f32)
    } else {
        -3840.0_f32
    };
    // Exact `J.Uo` (`6250`): `0..=divs` including outer `-512`/`+512` edges, `Z = [z_far, +100]`,
    // rendered with analytical sub-pixel AA so center & diagonal lines never vanish in the distance.
    for i in 0..=divs {
        let x = lane_left_x(i as f64 * step) as f32;
        fb.draw_field_line_aa(x, hw, z_far, 100.0, tex);
    }
}

#[expect(clippy::too_many_arguments, reason = "barline rendering supports both UMIGURI AA lines and CHUNITHM SVO barlines")]
fn paint_bar_lines(
    fb: &mut Framebuffer,
    chart: &CompiledChart,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    stage_line_color: &str,
    settings: &UmiguriSettings,
    anim_time: f32,
) {
    let half = FIELD_HALF_WIDTH as f32;
    let bars = if chart.has_scroll_mods {
        chart.bar_lines.as_slice()
    } else {
        let min_t = visual_time - 0.05;
        let max_t = visual_time + wall_pg * hi_div + 0.05;
        let start = chart.bar_lines.partition_point(|b| b.time < min_t);
        let end = chart.bar_lines.partition_point(|b| b.time <= max_t);
        &chart.bar_lines[start..end]
    };
    let edge_c = [0.68, 0.62, 0.92, 0.55];
    let mid_c = [0.92, 0.90, 1.0, 0.85];
    for bar in bars {
        let pg = chart.bar_progress(bar.time, visual_time, hi_div);
        if pg <= 0.004 || pg > wall_pg {
            continue;
        }
        let z = (-pg * z_span) as f32;
        if let Some(models) = chu_models {
            crate::chunithm_skin::paint_chunithm_bar_line(fb, models, stage_line_color, settings, z, wall_pg, anim_time);
        } else {
            fb.draw_3d_hline_aa(half, z, edge_c, mid_c);
        }
    }
}

fn paint_judgment_line(fb: &mut Framebuffer, assets: &'static UmiguriAssets) {
    let half = FIELD_HALF_WIDTH as f32;
    let quad = [
        Vertex::new([-half, 0.0, -30.0], [0.0, 0.0]),
        Vertex::new([half, 0.0, -30.0], [1.0, 0.0]),
        Vertex::new([half, 0.0, 30.0], [1.0, 1.0]),
        Vertex::new([-half, 0.0, 30.0], [0.0, 1.0]),
    ];
    fb.draw_quad_textured(quad, &assets.judge_line, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
}

// ---------------------------------------------------------------------------
// 2. On-Field Combo (`txComboFont.dds`, 1024x512, `k.Ol`)
// ---------------------------------------------------------------------------

fn combo_digit_rect(d: u8) -> [f32; 4] {
    const RECTS: [[f32; 4]; 10] = [
        [8.0, 8.0, 177.0, 133.0],
        [201.0, 8.0, 177.0, 133.0],
        [394.0, 8.0, 177.0, 133.0],
        [587.0, 8.0, 177.0, 133.0],
        [780.0, 8.0, 177.0, 133.0],
        [8.0, 157.0, 177.0, 133.0],
        [201.0, 157.0, 177.0, 133.0],
        [394.0, 157.0, 177.0, 133.0],
        [587.0, 157.0, 177.0, 133.0],
        [780.0, 157.0, 177.0, 133.0],
    ];
    RECTS[(d as usize).min(9)]
}

/// Formats an unsigned integer into a stack-allocated ASCII digit buffer (zero allocation).
fn fmt_u32_stack(mut v: u32, buf: &mut [u8; 10]) -> &[u8] {
    if v == 0 {
        buf[9] = b'0';
        return &buf[9..10];
    }
    let mut pos = 10usize;
    while v > 0 && pos > 0 {
        pos -= 1;
        buf[pos] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    &buf[pos..10]
}

#[expect(clippy::too_many_lines, reason = "handles all FieldInfo modes and exact UMIGURI ii combo digit offsets")]
fn paint_field_combo(fb: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine, settings: &UmiguriSettings) {
    // "combo" label glyphs (`c, o, m, b, o`) at Z = -920.
    const LABEL_RECTS: [[f32; 4]; 5] = [
        [113.0, 306.0, 89.0, 67.0], // c
        [323.0, 306.0, 89.0, 67.0], // o
        [218.0, 306.0, 89.0, 67.0], // m
        [8.0, 306.0, 89.0, 67.0],   // b
        [323.0, 306.0, 89.0, 67.0], // o
    ];
    const LABEL_X: [f32; 5] = [-0.468_75, -0.242_187_5, 0.0, 0.226_562_5, 0.4375];
    // Exact UMIGURI `ii` digit offsets for 1..5 digit combo numbers.
    const OX_1: [f32; 1] = [0.0];
    const OX_2: [f32; 2] = [-0.273_437_5, 0.273_437_5];
    const OX_3: [f32; 3] = [-0.53, 0.0, 0.53];
    const OX_4: [f32; 4] = [-0.75, -0.25, 0.25, 0.75];
    const OX_5: [f32; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];

    let (value, show_combo_label, tint) = match settings.field_info {
        FieldInfo::Off => return,
        FieldInfo::Combo => {
            if engine.summary.combo < 5 {
                return;
            }
            (engine.summary.combo.min(99_999) as u32, true, [1.0, 1.0, 1.0, 1.0])
        }
        FieldInfo::ScorePlus => (engine.summary.score, false, [0.84, 0.96, 1.0, 0.92]),
        FieldInfo::ScoreMinus => (engine.summary.forecast_score, false, [1.0, 0.88, 0.62, 0.92]),
        FieldInfo::BorderS
        | FieldInfo::BorderSPlus
        | FieldInfo::BorderSS
        | FieldInfo::BorderSSPlus
        | FieldInfo::BorderSSS
        | FieldInfo::BorderSSSPlus => {
            let target = match settings.field_info {
                FieldInfo::BorderS => 975_000,
                FieldInfo::BorderSPlus => 990_000,
                FieldInfo::BorderSS => 1_000_000,
                FieldInfo::BorderSSPlus => 1_005_000,
                FieldInfo::BorderSSS => 1_007_500,
                _ => 1_009_000,
            };
            if engine.summary.forecast_score >= target {
                (engine.summary.forecast_score - target, false, [0.58, 1.0, 0.74, 0.92])
            } else {
                (target - engine.summary.forecast_score, false, [1.0, 0.44, 0.44, 0.92])
            }
        }
    };

    let mut digit_buf = [0u8; 10];
    let digits = fmt_u32_stack(value, &mut digit_buf);
    let len = digits.len();
    let digit_scale = match len {
        1..=5 => 1.0_f32,
        6 => 0.76,
        _ => 0.66,
    };

    // 200ms pop-in animation (`178642..178647`).
    let pop_t = (engine.summary.combo_pop_age as f32).clamp(0.0, 0.2);
    let pop = if pop_t < 0.2 {
        if pop_t < 0.1 {
            -((PI * 10.0 * pop_t).cos() - 1.0) * 0.5
        } else {
            1.0 - (-((PI * (10.0 * pop_t - 1.0)).cos() - 1.0) * 0.5)
        }
    } else {
        0.0
    };

    let sx = 1.98 * digit_scale * (1.0 + 0.10 * pop);
    let sz = 1.30 * digit_scale * (1.0 + 0.15 * pop);
    let z_base = -600.0 - 18.0 * pop;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    // Use `txComboChainFont.dds` when showing an All-Justice combo chain (>= 50) if its atlas matches `txComboFont`.
    let combo_tex: &'static GpuTexture = if show_combo_label
        && engine.summary.miss == 0
        && engine.summary.attack == 0
        && engine.summary.combo >= 50
        && assets.combo_chain_font.dimensions() == assets.combo_font.dimensions()
    {
        &assets.combo_chain_font
    } else {
        &assets.combo_font
    };

    // Note: `txComboFont.dds` is stored bottom-up (vertically flipped), so V is `1.0 - y / 512.0`.
    if show_combo_label {
        for (rect, &lx) in LABEL_RECTS.iter().zip(&LABEL_X) {
            let cx = lx * 512.0;
            let hw = rect[2] * 0.5 * 1.45;
            let h_z = (rect[3] / 0.7) * 2.0;
            let u0 = rect[0] / 1024.0;
            let u1 = (rect[0] + rect[2] - 1.0) / 1024.0;
            let v_far = 1.0 - rect[1] / 512.0;
            let v_near = 1.0 - (rect[1] + rect[3] - 1.0) / 512.0;
            let quad = [
                Vertex::new([cx - hw, 0.0, -920.0 - h_z], [u0, v_far]),
                Vertex::new([cx + hw, 0.0, -920.0 - h_z], [u1, v_far]),
                Vertex::new([cx + hw, 0.0, -920.0], [u1, v_near]),
                Vertex::new([cx - hw, 0.0, -920.0], [u0, v_near]),
            ];
            fb.draw_quad_textured(quad, combo_tex, clamp, BlendMode::Alpha, tint);
        }
    }

    let half_span = (len.saturating_sub(1) as f32) * 0.5;
    let fallback_step = if len == 6 { 0.39_f32 } else { 0.34_f32 };
    for (idx, &ch) in digits.iter().enumerate() {
        let rect = combo_digit_rect(ch.saturating_sub(b'0'));
        let ox = match len {
            1 => OX_1[idx],
            2 => OX_2[idx],
            3 => OX_3[idx],
            4 => OX_4[idx],
            5 => OX_5[idx],
            _ => (idx as f32 - half_span) * fallback_step,
        };
        let cx = ox * 512.0;
        let hw = rect[2] * 0.5 * sx;
        let h_z = (rect[3] / 0.7) * sz;
        let u0 = rect[0] / 1024.0;
        let u1 = (rect[0] + rect[2] - 1.0) / 1024.0;
        let v_far = 1.0 - rect[1] / 512.0;
        let v_near = 1.0 - (rect[1] + rect[3] - 1.0) / 512.0;
        let quad = [
            Vertex::new([cx - hw, 0.0, z_base - h_z], [u0, v_far]),
            Vertex::new([cx + hw, 0.0, z_base - h_z], [u1, v_far]),
            Vertex::new([cx + hw, 0.0, z_base], [u1, v_near]),
            Vertex::new([cx - hw, 0.0, z_base], [u0, v_near]),
        ];
        fb.draw_quad_textured(quad, combo_tex, clamp, BlendMode::Alpha, tint);
    }
}

// ---------------------------------------------------------------------------
// 3. HOLD & SLIDE Long Bodies (`txHoldBg`, `txSlideBg`, `txSlideActive`, `txSlideCenter`)
// ---------------------------------------------------------------------------

#[expect(clippy::too_many_arguments, reason = "ground long-note ribbon rendering across UMIGURI and CHUNITHM skins")]
fn paint_ground_long_body(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    anim_time: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let is_slide = note.kind == PlayNoteKind::Slide;
    let active = long_state == 1;
    let missed = long_state == 2 || long_state == 3;
    if !(active || long_state == 0 || missed) {
        return;
    }
    let repeat = (WrapMode::Repeat, WrapMode::Repeat);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    if let Some(pf) = chu_pf {
        // Exact `chusanApp.exe` `JointHold` (`0x00c3fa35..0xc462c8`) & `JointSlide`
        // (`0x00c3fb78..0xc48660`):
        // - Mesh 0 (`chu_notes_{hold,slide}joint_v10.dds`): `BlendMode::Additive` (mode 4),
        //   `WrapMode::Clamp` U/V, per-relay-span `V ∈ [0.0, 1.0]` proportional to `|dpg|`,
        //   normal/active RGBA `(1,1,1,1)` or missed `(0.4,0.4,0.4,1)`, active brightness pulse
        //   `1.5 + 0.25 * sin(2π * fract(anim_time * 3.0))` (`1.25..1.75`), and 3-strip X
        //   subdivision `[-hw, -0.7*hw, +0.7*hw, +hw]` (`U = 0, 0.15, 0.85, 1.0`) for Slide.
        // - Mesh 1 (`chu_notes_slide_line_v10.dds`, skipped if `note.no_line`): `BlendMode::Alpha`
        //   (mode 3), `hw = 32.0`, `U ∈ [0, 1]`, `V = span V`, `[1; 4]`.
        // - Mesh 2 (`chu_notes_slidejoint_effect_v10.dds`, active only): `BlendMode::Alpha`
        //   (mode 3), full width, `U ∈ [0, 1]`, `V = span V`, `[1, 1, 1, 32/255]`.
        let Some(bg_tex) = (if is_slide { pf.slide_joint.as_ref() } else { pf.hold_joint.as_ref() }) else {
            return;
        };
        let seg_count = note.path.len() - 1;
        let mut seg_uvs: Vec<(f64, f64)> = vec![(0.0, 1.0); seg_count];
        let mut span_start = 0usize;
        for seg_idx in 0..seg_count {
            let is_span_end = seg_idx + 1 == seg_count || note.path[seg_idx + 1].is_action_or_relay;
            if is_span_end {
                let mut total_dpg = 0.0_f64;
                for k in span_start..=seg_idx {
                    let a = note.path[k];
                    let b = note.path[k + 1];
                    let pga = chart.note_progress(a.timeline, a.note_speed, visual_time, a.time, hi_div);
                    let pgb = chart.note_progress(b.timeline, b.note_speed, visual_time, b.time, hi_div);
                    total_dpg += (pgb - pga).abs();
                }
                let inv_total = 1.0 / total_dpg.max(1e-5);
                let mut cum = 0.0_f64;
                for (offset, uv_slot) in seg_uvs[span_start..=seg_idx].iter_mut().enumerate() {
                    let k = span_start + offset;
                    let a = note.path[k];
                    let b = note.path[k + 1];
                    let pga = chart.note_progress(a.timeline, a.note_speed, visual_time, a.time, hi_div);
                    let pgb = chart.note_progress(b.timeline, b.note_speed, visual_time, b.time, hi_div);
                    let v0 = (cum * inv_total).clamp(0.0, 1.0);
                    cum += (pgb - pga).abs();
                    let v1 = (cum * inv_total).clamp(0.0, 1.0);
                    *uv_slot = (v0, v1);
                }
                span_start = seg_idx + 1;
            }
        }

        let base_rgb = if missed { 102.0_f32 / 255.0 } else { 1.0_f32 };
        let pulse = if active {
            let phase = (anim_time as f32 * 3.0).fract();
            1.5 + 0.25 * (phase * std::f32::consts::TAU).sin()
        } else {
            1.0_f32
        };
        let bg_tint = [base_rgb * pulse, base_rgb * pulse, base_rgb * pulse, 1.0];
        let clip_lo = if active { 0.0 } else { CHU_PG_MIN };
        let clip_hi = wall_pg;

        for (seg_idx, seg) in note.path.windows(2).enumerate().rev() {
            let a = seg[0];
            let b = seg[1];
            let (seg_v0, seg_v1) = seg_uvs[seg_idx];
            let (pieces, count) = split_path_segment_at_judge(chart, a, b, 0.0, 0.0, visual_time, hi_div);
            let dt_seg = (b.time - a.time).max(1e-9);
            for piece in pieces[..count].iter().rev() {
                let mut pg0 = piece.pg0;
                let mut pg1 = piece.pg1;
                if (pg0 <= clip_lo && pg1 <= clip_lo) || (pg0 >= clip_hi && pg1 >= clip_hi) {
                    continue;
                }
                let mut l0 = piece.l0;
                let mut w0 = piece.w0;
                let mut v0 = seg_v0 + (seg_v1 - seg_v0) * ((piece.t0 - a.time) / dt_seg).clamp(0.0, 1.0);
                let mut l1 = piece.l1;
                let mut w1 = piece.w1;
                let mut v1 = seg_v0 + (seg_v1 - seg_v0) * ((piece.t1 - a.time) / dt_seg).clamp(0.0, 1.0);

                if pg0 < clip_lo && pg1 > clip_lo {
                    let t = (clip_lo - pg0) / (pg1 - pg0);
                    l0 += (l1 - l0) * t;
                    w0 += (w1 - w0) * t;
                    v0 += (v1 - v0) * t;
                    pg0 = clip_lo;
                } else if pg1 < clip_lo && pg0 > clip_lo {
                    let t = (clip_lo - pg0) / (pg1 - pg0);
                    l1 = l0 + (l1 - l0) * t;
                    w1 = w0 + (w1 - w0) * t;
                    v1 = v0 + (v1 - v0) * t;
                    pg1 = clip_lo;
                }
                if pg1 > clip_hi && pg0 < clip_hi {
                    let t = (clip_hi - pg0) / (pg1 - pg0);
                    l1 = l0 + (l1 - l0) * t;
                    w1 = w0 + (w1 - w0) * t;
                    v1 = v0 + (v1 - v0) * t;
                    pg1 = clip_hi;
                } else if pg0 > clip_hi && pg1 < clip_hi {
                    let t = (clip_hi - pg0) / (pg1 - pg0);
                    l0 += (l1 - l0) * t;
                    w0 += (w1 - w0) * t;
                    v0 += (v1 - v0) * t;
                    pg0 = clip_hi;
                }
                if (pg1 - pg0).abs() <= 1e-6 {
                    continue;
                }

                let z0 = (-pg0 * z_span) as f32;
                let z1 = (-pg1 * z_span) as f32;
                let x0_l = lane_left_x(l0) as f32;
                let x0_r = lane_left_x(l0 + w0) as f32;
                let x1_l = lane_left_x(l1) as f32;
                let x1_r = lane_left_x(l1 + w1) as f32;
                let bv0 = v0 as f32;
                let bv1 = v1 as f32;

                if is_slide {
                    let us: [f32; 4] = [0.0, 0.15, 0.85, 1.0];
                    let c0 = f32::midpoint(x0_l, x0_r);
                    let c1 = f32::midpoint(x1_l, x1_r);
                    let hw0 = (x0_r - x0_l) * 0.5;
                    let hw1 = (x1_r - x1_l) * 0.5;
                    let x0_pts = [x0_l, c0 - hw0 * 0.7, c0 + hw0 * 0.7, x0_r];
                    let x1_pts = [x1_l, c1 - hw1 * 0.7, c1 + hw1 * 0.7, x1_r];
                    for s in 0..3 {
                        let strip = [
                            Vertex::new([x1_pts[s], 0.0, z1], [us[s], bv1]),
                            Vertex::new([x1_pts[s + 1], 0.0, z1], [us[s + 1], bv1]),
                            Vertex::new([x0_pts[s + 1], 0.0, z0], [us[s + 1], bv0]),
                            Vertex::new([x0_pts[s], 0.0, z0], [us[s], bv0]),
                        ];
                        fb.draw_quad_textured(strip, bg_tex, clamp, BlendMode::Additive, bg_tint);
                    }
                    if !note.no_line
                        && let Some(line_tex) = pf.slide_line.as_ref()
                    {
                        let lquad = [
                            Vertex::new([c1 - 32.0, 0.0, z1], [0.0, bv1]),
                            Vertex::new([c1 + 32.0, 0.0, z1], [1.0, bv1]),
                            Vertex::new([c0 + 32.0, 0.0, z0], [1.0, bv0]),
                            Vertex::new([c0 - 32.0, 0.0, z0], [0.0, bv0]),
                        ];
                        fb.draw_quad_textured(lquad, line_tex, clamp, BlendMode::Alpha, [1.0; 4]);
                    }
                    if active
                        && let Some(eff_tex) = pf.slide_joint_effect.as_ref()
                    {
                        let equad = [
                            Vertex::new([x1_l, 0.0, z1], [0.0, bv1]),
                            Vertex::new([x1_r, 0.0, z1], [1.0, bv1]),
                            Vertex::new([x0_r, 0.0, z0], [1.0, bv0]),
                            Vertex::new([x0_l, 0.0, z0], [0.0, bv0]),
                        ];
                        fb.draw_quad_textured(
                            equad,
                            eff_tex,
                            clamp,
                            BlendMode::Alpha,
                            [1.0, 1.0, 1.0, 32.0 / 255.0],
                        );
                    }
                } else {
                    let bg_quad = [
                        Vertex::new([x1_l, 0.0, z1], [0.0, bv1]),
                        Vertex::new([x1_r, 0.0, z1], [1.0, bv1]),
                        Vertex::new([x0_r, 0.0, z0], [1.0, bv0]),
                        Vertex::new([x0_l, 0.0, z0], [0.0, bv0]),
                    ];
                    fb.draw_quad_textured(bg_quad, bg_tex, clamp, BlendMode::Additive, bg_tint);
                }
            }
        }
        return;
    }

    let opacity = if active || long_state == 0 { 1.0_f32 } else { 0.375_f32 };
    let pulse = if active {
        (0.12 * (anim_time as f32 * PI * 5.0 - PI * 0.5).sin() + 1.05).clamp(0.92, 1.18)
    } else {
        1.0
    };
    let bg_tex = if is_slide { &*assets.slide_bg } else { &*assets.hold_bg };
    let active_tex = &*assets.slide_active;
    let center_tex = &*assets.slide_center;
    let t_start = note.path.first().map_or(0.0, |p| p.time);
    let t_end = note.path.last().map_or(t_start + 1.0, |p| p.time);
    let total_dur = (t_end - t_start).max(1e-4);

    let clip_lo = if active { 0.0 } else { PG_MIN };
    let clip_hi = wall_pg;

    for seg in note.path.windows(2).rev() {
        let a = seg[0];
        let b = seg[1];
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, 0.0, 0.0, visual_time, hi_div);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_lo && pg1 <= clip_lo) || (pg0 >= clip_hi && pg1 >= clip_hi) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut t0 = piece.t0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut t1 = piece.t1;

            // Clip symmetrically against `[clip_lo, clip_hi]` so reversed segments under negative
            // `SFL` stay cleanly inside the playfield rather than leaking past the wall/deck edge.
            if pg0 < clip_lo && pg1 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                t0 += (t1 - t0) * t;
                pg0 = clip_lo;
            } else if pg1 < clip_lo && pg0 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                t1 = t0 + (t1 - t0) * t;
                pg1 = clip_lo;
            }
            if pg1 > clip_hi && pg0 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                t1 = t0 + (t1 - t0) * t;
                pg1 = clip_hi;
            } else if pg0 > clip_hi && pg1 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                t0 += (t1 - t0) * t;
                pg0 = clip_hi;
            }
            if (pg1 - pg0).abs() <= 1e-6 {
                continue;
            }

            let z0 = (-pg0 * z_span) as f32;
            let z1 = (-pg1 * z_span) as f32;
            let x0_l = lane_left_x(l0) as f32;
            let x0_r = lane_left_x(l0 + w0) as f32;
            let x1_l = lane_left_x(l1) as f32;
            let x1_r = lane_left_x(l1 + w1) as f32;
            let v0 = (1.0 - (t0 - t_start) / total_dur).clamp(0.0, 1.0) as f32;
            let v1 = (1.0 - (t1 - t_start) / total_dur).clamp(0.0, 1.0) as f32;
            let bg_quad = [
                Vertex::new([x1_l, 0.0, z1], [0.0, 1.0 - v1]),
                Vertex::new([x1_r, 0.0, z1], [1.0, 1.0 - v1]),
                Vertex::new([x0_r, 0.0, z0], [1.0, 1.0 - v0]),
                Vertex::new([x0_l, 0.0, z0], [0.0, 1.0 - v0]),
            ];

            fb.draw_quad_textured(bg_quad, bg_tex, repeat, BlendMode::Alpha, [pulse, pulse, pulse, opacity]);

            if is_slide && active {
                let act_quad = [
                    Vertex::new([x1_l, 0.0, z1], [0.0, v1]),
                    Vertex::new([x1_r, 0.0, z1], [1.0, v1]),
                    Vertex::new([x0_r, 0.0, z0], [1.0, v0]),
                    Vertex::new([x0_l, 0.0, z0], [0.0, v0]),
                ];
                fb.draw_quad_textured(act_quad, active_tex, clamp, BlendMode::Alpha, [1.0; 4]);
            }

            if is_slide && !note.no_line {
                let c0 = f32::midpoint(x0_l, x0_r);
                let c1 = f32::midpoint(x1_l, x1_r);
                let cquad = [
                    Vertex::new([c1 - 34.0, 0.0, z1], [0.0, 0.0]),
                    Vertex::new([c1 + 34.0, 0.0, z1], [1.0, 0.0]),
                    Vertex::new([c0 + 34.0, 0.0, z0], [1.0, 1.0]),
                    Vertex::new([c0 - 34.0, 0.0, z0], [0.0, 1.0]),
                ];
                fb.draw_quad_textured(cquad, center_tex, clamp, BlendMode::Alpha, [1.0; 4]);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Ground Note Caps (`txTap.dds`, 2048x1024, exact `ri` table & `k.$l()` order)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum TapSprite {
    HoldEnd,
    SlideRelay,
    AirEnd,
    HoldStart,
    SlideStart,
    Tap,
    Flick,
    ExTap,
    Damage,
}

/// Returns `[u0, v0, u1, v1]` in `txTap.dds` (`2048x1024`) from UMIGURI's exact `ri` pixel table (`177630..177694`).
fn tap_atlas_uv(sprite: TapSprite, lane_width: i32) -> [f32; 4] {
    let bucket = WIDTH_BUCKET[lane_width.clamp(1, 16) as usize];
    let (px, py, pw): (f32, f32, f32) = match (sprite, bucket) {
        (TapSprite::AirEnd, 16) => (8.0, 8.0, 1024.0),
        (TapSprite::AirEnd, 8) => (1048.0, 8.0, 512.0),
        (TapSprite::AirEnd, 6) => (1576.0, 8.0, 384.0),
        (TapSprite::AirEnd, 4) => (1336.0, 888.0, 256.0),
        (TapSprite::AirEnd, 3) => (1608.0, 728.0, 192.0),
        (TapSprite::AirEnd, 2) => (1880.0, 408.0, 128.0),
        (TapSprite::AirEnd, _) => (1976.0, 8.0, 64.0),

        (TapSprite::Damage, 16) => (8.0, 88.0, 1024.0),
        (TapSprite::Damage, 8) => (1048.0, 88.0, 512.0),
        (TapSprite::Damage, 6) => (1576.0, 88.0, 384.0),
        (TapSprite::Damage, 4) => (1608.0, 408.0, 256.0),
        (TapSprite::Damage, 3) => (1336.0, 808.0, 192.0),
        (TapSprite::Damage, 2) => (1608.0, 888.0, 128.0),
        (TapSprite::Damage, _) => (1976.0, 88.0, 64.0),

        (TapSprite::Flick, 16) => (8.0, 168.0, 1024.0),
        (TapSprite::Flick, 8) => (1048.0, 168.0, 512.0),
        (TapSprite::Flick, 6) => (1576.0, 168.0, 384.0),
        (TapSprite::Flick, 4) => (1336.0, 408.0, 256.0),
        (TapSprite::Flick, 3) => (1544.0, 808.0, 192.0),
        (TapSprite::Flick, 2) => (1320.0, 488.0, 128.0),
        (TapSprite::Flick, _) => (1976.0, 168.0, 64.0),

        (TapSprite::HoldEnd, 16) => (8.0, 248.0, 1024.0),
        (TapSprite::HoldEnd, 8) => (1048.0, 248.0, 512.0),
        (TapSprite::HoldEnd, 6) => (1576.0, 248.0, 384.0),
        (TapSprite::HoldEnd, 4) => (1064.0, 408.0, 256.0),
        (TapSprite::HoldEnd, 3) => (1816.0, 488.0, 192.0),
        (TapSprite::HoldEnd, 2) => (1320.0, 568.0, 128.0),
        (TapSprite::HoldEnd, _) => (1976.0, 248.0, 64.0),

        (TapSprite::HoldStart, 16) => (8.0, 328.0, 1024.0),
        (TapSprite::HoldStart, 8) => (1048.0, 328.0, 512.0),
        (TapSprite::HoldStart, 6) => (1576.0, 328.0, 384.0),
        (TapSprite::HoldStart, 4) => (1048.0, 488.0, 256.0),
        (TapSprite::HoldStart, 3) => (1816.0, 568.0, 192.0),
        (TapSprite::HoldStart, 2) => (1464.0, 488.0, 128.0),
        (TapSprite::HoldStart, _) => (1976.0, 328.0, 64.0),

        (TapSprite::SlideRelay, 16) => (8.0, 408.0, 1024.0),
        (TapSprite::SlideRelay, 8) => (8.0, 728.0, 512.0),
        (TapSprite::SlideRelay, 6) => (536.0, 808.0, 384.0),
        (TapSprite::SlideRelay, 4) => (1048.0, 568.0, 256.0),
        (TapSprite::SlideRelay, 3) => (1320.0, 648.0, 192.0),
        (TapSprite::SlideRelay, 2) => (1464.0, 568.0, 128.0),
        (TapSprite::SlideRelay, _) => (1944.0, 648.0, 64.0),

        (TapSprite::SlideStart, 16) => (8.0, 488.0, 1024.0),
        (TapSprite::SlideStart, 8) => (8.0, 808.0, 512.0),
        (TapSprite::SlideStart, 6) => (536.0, 888.0, 384.0),
        (TapSprite::SlideStart, 4) => (1048.0, 648.0, 256.0),
        (TapSprite::SlideStart, 3) => (1528.0, 648.0, 192.0),
        (TapSprite::SlideStart, 2) => (1608.0, 488.0, 128.0),
        (TapSprite::SlideStart, _) => (1752.0, 888.0, 64.0),

        (TapSprite::Tap, 16) => (8.0, 568.0, 1024.0),
        (TapSprite::Tap, 8) => (8.0, 888.0, 512.0),
        (TapSprite::Tap, 6) => (936.0, 808.0, 384.0),
        (TapSprite::Tap, 4) => (1064.0, 728.0, 256.0),
        (TapSprite::Tap, 3) => (1736.0, 648.0, 192.0),
        (TapSprite::Tap, 2) => (1608.0, 568.0, 128.0),
        (TapSprite::Tap, _) => (1832.0, 888.0, 64.0),

        (TapSprite::ExTap, 16) => (8.0, 648.0, 1024.0),
        (TapSprite::ExTap, 8) => (536.0, 728.0, 512.0),
        (TapSprite::ExTap, 6) => (936.0, 888.0, 384.0),
        (TapSprite::ExTap, 4) => (1336.0, 728.0, 256.0),
        (TapSprite::ExTap, 3) => (1816.0, 728.0, 192.0),
        (TapSprite::ExTap, 2) => (1752.0, 808.0, 128.0),
        (TapSprite::ExTap, _) => (1896.0, 808.0, 64.0),
    };
    [px / 2048.0, (py + 1.0) / 1024.0, (px + pw) / 2048.0, (py + 64.0) / 1024.0]
}

fn draw_tap_cap(fb: &mut Framebuffer, tex: &'static GpuTexture, lane: f64, width: f64, pg: f64, z_span: f64, sprite: TapSprite) {
    let x0 = lane_left_x(lane) as f32;
    let x1 = lane_left_x(lane + width) as f32;
    let z = (-pg * z_span) as f32;
    let [u0, v0, u1, v1] = tap_atlas_uv(sprite, width.round() as i32);
    let quad = [
        Vertex::new([x0, 0.0, z - NOTE_HALF_Z], [u0, v0]),
        Vertex::new([x1, 0.0, z - NOTE_HALF_Z], [u1, v0]),
        Vertex::new([x1, 0.0, z + NOTE_HALF_Z], [u1, v1]),
        Vertex::new([x0, 0.0, z + NOTE_HALF_Z], [u0, v1]),
    ];
    fb.draw_quad_textured(quad, tex, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
}

#[expect(clippy::too_many_arguments, reason = "ground note caps support CHUNITHM 3D SVOs and UMIGURI atlas fallback")]
fn paint_ground_notes(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    extap_effect_off: bool,
    anim_time: f32,
) {
    // Collect visible ground caps with exact `k.$l()` layer priority (0..7), width (16..1), and sub-order.
    let pg_min = if chu_models.is_some() || chu_pf.is_some() { CHU_PG_MIN } else { PG_MIN };
    let mut caps = std::mem::take(&mut fb.caps_scratch);
    caps.clear();
    for &idx in visible {
        let note = &chart.notes[idx];
        let st = &engine.states[idx];
        match note.kind {
            PlayNoteKind::Hold => {
                if st.long_state < 5
                    && let Some(last) = note.path.last()
                {
                    let pg = chart.note_progress(last.timeline, last.note_speed, visual_time, last.time, hi_div);
                    if last.has_air_child {
                        if (0.0..=wall_pg).contains(&pg) {
                            caps.push((2, last.width.round() as i32, 0, last.lane, last.width, pg, TapSprite::AirEnd as u8));
                        }
                    } else if pg > pg_min && pg <= wall_pg {
                        caps.push((0, last.width.round() as i32, 0, last.lane, last.width, pg, TapSprite::HoldEnd as u8));
                    }
                }
                if st.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                    if pg > pg_min && pg <= wall_pg {
                        let (layer, sub, sp) = if note.ex_head { (6, 0, TapSprite::ExTap) } else { (3, 0, TapSprite::HoldStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, sp as u8));
                    }
                }
            }
            PlayNoteKind::Slide => {
                if st.long_state < 5 {
                    for node in note.path.iter().skip(1) {
                        if !node.is_action_or_relay {
                            continue;
                        }
                        // Intermediate relay caps (`!node.is_end`) disappear once passed at the
                        // judgment line; end caps stay visible until `st.long_state == 5` (or
                        // `pg < 0` when `has_air_child`), matching `chusanApp.exe` `SlideNote::v[8]`
                        // (`0xc4b0b0..0xc4b195`) even when `note.ticks` is empty or stripped near
                        // an AIR child (`chart.rs`).
                        if !node.is_end && visual_time > node.time {
                            continue;
                        }
                        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, hi_div);
                        if node.has_air_child {
                            if (0.0..=wall_pg).contains(&pg) {
                                caps.push((2, node.width.round() as i32, 0, node.lane, node.width, pg, TapSprite::AirEnd as u8));
                            }
                        } else if (node.is_end && pg > pg_min && pg <= wall_pg)
                            || (!node.is_end && (0.0..=wall_pg).contains(&pg))
                        {
                            caps.push((1, node.width.round() as i32, 0, node.lane, node.width, pg, TapSprite::SlideRelay as u8));
                        }
                    }
                }
                if st.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                    if pg > pg_min && pg <= wall_pg {
                        let (layer, sub, sp) = if note.ex_head { (6, 0, TapSprite::ExTap) } else { (3, 1, TapSprite::SlideStart) };
                        caps.push((layer, note.width, sub, f64::from(note.lane), f64::from(note.width), pg, sp as u8));
                    }
                }
            }
            PlayNoteKind::Tap => {
                if st.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                    if pg > pg_min && pg <= wall_pg {
                        caps.push((5, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Tap as u8));
                    }
                }
            }
            PlayNoteKind::Flick(_) => {
                if st.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                    if pg > pg_min && pg <= wall_pg {
                        caps.push((5, note.width, 1, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Flick as u8));
                    }
                }
            }
            PlayNoteKind::ExTap(_) => {
                if st.judgment.is_none() {
                    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                    if pg > pg_min && pg <= wall_pg {
                        caps.push((6, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::ExTap as u8));
                    }
                }
            }
            PlayNoteKind::Damage if st.judgment.is_none() => {
                let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
                if pg > pg_min && pg <= wall_pg {
                    caps.push((7, note.width, 0, f64::from(note.lane), f64::from(note.width), pg, TapSprite::Damage as u8));
                }
            }
            _ => {}
        }
    }

    caps.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2)));
    for &(_, _, _, lane, width, pg, sp_id) in &caps {
        let sprite = match sp_id {
            0 => TapSprite::HoldEnd,
            1 => TapSprite::SlideRelay,
            2 => TapSprite::AirEnd,
            3 => TapSprite::HoldStart,
            4 => TapSprite::SlideStart,
            5 => TapSprite::Tap,
            6 => TapSprite::Flick,
            7 => TapSprite::ExTap,
            _ => TapSprite::Damage,
        };
        if let (Some(models), Some(pf)) = (chu_models, chu_pf) {
            crate::chunithm_skin::draw_chunithm_tap_cap(
                fb,
                models,
                pf,
                lane,
                width,
                pg,
                wall_pg,
                sp_id,
                extap_effect_off,
                anim_time,
            );
        } else {
            draw_tap_cap(fb, &assets.tap, lane, width, pg, z_span, sprite);
        }
    }
    fb.caps_scratch = caps;
}

#[expect(clippy::too_many_arguments, reason = "ground idle VFX takes chart, engine, and Z-span")]
fn paint_ground_idle_fx(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
) {
    // Exact `J.ol` / `J.ll` 12-point left rounded-pill perimeter profile (`178484..178516`).
    const PILL_PROFILE: [[f32; 2]; 12] = [
        [27.0 / 64.0, 59.0 / 64.0],
        [22.0 / 64.0, 58.0 / 64.0],
        [18.0 / 64.0, 57.0 / 64.0],
        [13.0 / 64.0, 55.0 / 64.0],
        [8.0 / 64.0, 52.0 / 64.0],
        [4.5 / 64.0, 48.0 / 64.0],
        [4.5 / 64.0, 16.0 / 64.0],
        [8.0 / 64.0, 12.0 / 64.0],
        [13.0 / 64.0, 9.0 / 64.0],
        [18.0 / 64.0, 7.0 / 64.0],
        [22.0 / 64.0, 6.0 / 64.0],
        [27.0 / 64.0, 5.0 / 64.0],
    ];
    let roll = -(engine.anim_time as f32 * 1.25).rem_euclid(1.0);
    let wrap_ex = (WrapMode::Clamp, WrapMode::Repeat);
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    // `k.Ql()` DAMAGE idle thunder (`fxDamageThunder.dds` DXT5 at 30 FPS, Alpha blend).
    let dmg_frame = ((engine.anim_time * 30.0) as usize) % 16;
    let bolt_col = (dmg_frame % 8) as f32;
    let bolt_u0 = bolt_col / 8.0 + 0.001;
    let bolt_u1 = (bolt_col + 1.0) / 8.0 - 0.001;
    let top_y_ex = 36.0_f32;
    let top_dz_ex = slant_j(f64::from(top_y_ex)) as f32;

    for &idx in visible {
        let note = &chart.notes[idx];
        let st = &engine.states[idx];
        if st.judgment.is_some() {
            continue;
        }
        let is_ex = matches!(note.kind, PlayNoteKind::ExTap(_))
            || (matches!(note.kind, PlayNoteKind::Hold | PlayNoteKind::Slide) && note.ex_head);
        if is_ex {
            let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
            if pg > PG_MIN && pg <= wall_pg {
                let x0 = lane_left_x(f64::from(note.lane)) as f32;
                let x1 = lane_left_x(f64::from(note.lane + note.width)) as f32;
                let z_center = (-pg * z_span) as f32;
                // Build 24 closed perimeter vertices around the rounded note cap.
                let mut ring = [[0.0_f32; 2]; 24];
                for (k, &[xf, zf]) in PILL_PROFILE.iter().enumerate() {
                    let pz = z_center + (zf - 0.5) * -108.56;
                    ring[k] = [x0 + 64.0 * xf, pz];
                    ring[23 - k] = [x1 - 64.0 * xf, pz];
                }
                let c_top = [1.0, 1.0, 1.0, 0.0];
                let c_bot = [1.0, 1.0, 1.0, 1.0];
                for k in 0..24 {
                    let a = ring[k];
                    let b = ring[(k + 1) % 24];
                    let quad = [
                        Vertex::with_color([a[0], top_y_ex, a[1] + top_dz_ex], [0.5, 0.68 + roll], c_top),
                        Vertex::with_color([b[0], top_y_ex, b[1] + top_dz_ex], [0.5, 0.68 + roll], c_top),
                        Vertex::with_color([b[0], 0.0, b[1]], [0.5, 0.5 + roll], c_bot),
                        Vertex::with_color([a[0], 0.0, a[1]], [0.5, 0.5 + roll], c_bot),
                    ];
                    fb.draw_quad_textured(quad, &assets.ex_tap_effect, wrap_ex, BlendMode::Additive, [1.0; 4]);
                }
            }
        } else if note.kind == PlayNoteKind::Damage {
            let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
            if pg > PG_MIN && pg <= wall_pg {
                let x0 = lane_left_x(f64::from(note.lane)) as f32;
                let x1 = lane_left_x(f64::from(note.lane + note.width)) as f32;
                let z_center = (-pg * z_span) as f32;
                let z_bot = z_center + 92.0 / 3.0;
                let z_top = z_center - 20.0;
                // Pass 1: full-width vertical tilted blue bolt (`8-col`, `v = [0.0..0.5]`, Alpha).
                let bolt_quad = [
                    Vertex::new([x0, 60.0, z_top], [bolt_u0, 0.0]),
                    Vertex::new([x1, 60.0, z_top], [bolt_u1, 0.0]),
                    Vertex::new([x1, 2.0, z_bot], [bolt_u1, 0.5]),
                    Vertex::new([x0, 2.0, z_bot], [bolt_u0, 0.5]),
                ];
                fb.draw_quad_textured(bolt_quad, &assets.fx_damage_thunder, clamp, BlendMode::Alpha, [1.0; 4]);

                // Pass 2: per-lane cyan sparks (`16-col`, skip `f > 7`, `y = 20..60`, `v = [0.75..1.0]`, Alpha).
                for l_off in 0..note.width {
                    let f = (dmg_frame + (note.lane + l_off) as usize * 3) % 16;
                    if f > 7 {
                        continue;
                    }
                    let su0 = f as f32 / 16.0 + 0.001;
                    let su1 = (f + 1) as f32 / 16.0 - 0.001;
                    let lx0 = lane_left_x(f64::from(note.lane + l_off)) as f32;
                    let lx1 = lx0 + FIELD_LANE_WIDTH as f32;
                    let spark_quad = [
                        Vertex::new([lx0, 60.0, z_top], [su0, 0.75]),
                        Vertex::new([lx1, 60.0, z_top], [su1, 0.75]),
                        Vertex::new([lx1, 20.0, z_center + 10.0], [su1, 1.0]),
                        Vertex::new([lx0, 20.0, z_center + 10.0], [su0, 1.0]),
                    ];
                    fb.draw_quad_textured(spark_quad, &assets.fx_damage_thunder, clamp, BlendMode::Alpha, [1.0; 4]);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 5. AIR-HOLD / AIR-SLIDE / AIR-ACTION / AIR LINES (`txAirHold*`, `txAirActionBox`)
// ---------------------------------------------------------------------------

fn is_air_action_judged(note: &CompiledNote, st: &NoteState, action: &PathNode) -> bool {
    if st.long_state == 5 {
        return true;
    }
    if st.next_tick >= note.ticks.len() {
        return true;
    }
    // Check if the matching tick in `note.ticks` has been judged (either sequentially or out-of-order).
    if let Some(ti) = note.ticks.iter().position(|t| (t.time - action.time).abs() <= 1e-4) {
        return st.is_tick_judged(ti);
    }
    note.ticks[st.next_tick].time > action.time + 1e-4
}

/// One or two sub-segments produced by splitting a path segment `(a, b)` at `t = visual_time` (`pg = 0.0`).
///
/// Matches `chusanApp.exe` `AirSlide` (`0x00c4076e..0x00c409d5`) and `AirLadder`
/// (`0x00c42da2..0x00c42f96`): when a segment straddles `visual_time` under a scroll-speed
/// modifier (`SFL`), past vertices scroll at `1.0x` (`apply_past = 0`) while future vertices
/// scroll at the integrated `SFL` rate. Splitting at `raw_dt = 0` (`ratio = (visual_time - a.time)
/// / (b.time - a.time)`, `pg_mid = 0.0`) preserves exact lane/width/height at the judgment plane.
#[derive(Debug, Clone, Copy)]
struct SplitSeg {
    pg0: f64,
    l0: f64,
    w0: f64,
    y0: f64,
    t0: f64,
    pg1: f64,
    l1: f64,
    w1: f64,
    y1: f64,
    t1: f64,
    starts_at_a: bool,
}

fn split_path_segment_at_judge(
    chart: &CompiledChart,
    a: PathNode,
    b: PathNode,
    y_a: f64,
    y_b: f64,
    visual_time: f64,
    hi_div: f64,
) -> ([SplitSeg; 2], usize) {
    let pg_a = chart.note_progress(a.timeline, a.note_speed, visual_time, a.time, hi_div);
    let pg_b = chart.note_progress(b.timeline, b.note_speed, visual_time, b.time, hi_div);
    let dt = b.time - a.time;
    if a.time < visual_time && b.time > visual_time && dt > 1e-6 {
        let ratio = ((visual_time - a.time) / dt).clamp(0.0, 1.0);
        let l_mid = a.lane + (b.lane - a.lane) * ratio;
        let w_mid = a.width + (b.width - a.width) * ratio;
        let y_mid = y_a + (y_b - y_a) * ratio;
        let past = SplitSeg {
            pg0: pg_a,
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
        let future = SplitSeg {
            pg0: 0.0,
            l0: l_mid,
            w0: w_mid,
            y0: y_mid,
            t0: visual_time,
            pg1: pg_b,
            l1: b.lane,
            w1: b.width,
            y1: y_b,
            t1: b.time,
            starts_at_a: false,
        };
        ([past, future], 2)
    } else {
        let single = SplitSeg {
            pg0: pg_a,
            l0: a.lane,
            w0: a.width,
            y0: y_a,
            t0: a.time,
            pg1: pg_b,
            l1: b.lane,
            w1: b.width,
            y1: y_b,
            t1: b.time,
            starts_at_a: true,
        };
        ([single, single], 1)
    }
}

fn paint_air_slide_shadows(
    fb: &mut Framebuffer,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    note: &CompiledNote,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let clip_hi = wall_pg;
    let is_chu = chu_pf.is_some();
    let clip_lo = if is_chu { CHU_PG_MIN } else { PG_MIN };
    let chu_tex = chu_pf.and_then(|pf| pf.field_joint.as_ref());
    if is_chu && chu_tex.is_none() {
        return;
    }
    let sh = [0.0, 0.0, 0.0, 0.45];
    let chu_tint = [1.0, 1.0, 1.0, 64.0_f32 / 255.0];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    for seg in note.path.windows(2).rev() {
        let a = seg[0];
        let b = seg[1];
        let y_a = if is_chu { chu_air_height_to_y(a.height) } else { air_height_to_y(a.height) };
        let y_b = if is_chu { chu_air_height_to_y(b.height) } else { air_height_to_y(b.height) };
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, hi_div);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_lo && pg1 <= clip_lo) || (pg0 >= clip_hi && pg1 >= clip_hi) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;
            if pg0 < clip_lo && pg1 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_lo;
            } else if pg1 < clip_lo && pg0 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_lo;
            }
            if pg1 > clip_hi && pg0 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_hi;
            } else if pg0 > clip_hi && pg1 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_hi;
            }
            if (pg1 - pg0).abs() <= 1e-6 {
                continue;
            }
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;
            if let Some(tex) = chu_tex {
                // Exact `chusanApp.exe:0x00c4139d..0x00c413ed` height-tapered ground shadow ratio:
                // `0.75` at `y_cab <= 0`, linearly down to `0.65` at `y_cab >= 15.574`.
                let ratio = |y_lum: f64| -> f32 {
                    let y_cab = (y_lum / 16.0) as f32;
                    (1.0 - y_cab * 0.064_209_6).clamp(0.0, 1.0) * 0.1 + 0.65
                };
                let hw0 = (w0 as f32 * 64.0 * ratio(y0)) * 0.5;
                let hw1 = (w1 as f32 * 64.0 * ratio(y1)) * 0.5;
                let sq = [
                    Vertex::new([c1 - hw1, 0.0, (-pg1 * z_span) as f32], [0.0, 0.0]),
                    Vertex::new([c1 + hw1, 0.0, (-pg1 * z_span) as f32], [1.0, 0.0]),
                    Vertex::new([c0 + hw0, 0.0, (-pg0 * z_span) as f32], [1.0, 1.0]),
                    Vertex::new([c0 - hw0, 0.0, (-pg0 * z_span) as f32], [0.0, 1.0]),
                ];
                fb.draw_quad_textured(sq, tex, clamp, BlendMode::Alpha, chu_tint);
            } else {
                let taper0 = (-0.25 * (y0 / 466.0) + 1.0).clamp(0.5, 1.0) as f32;
                let taper1 = (-0.25 * (y1 / 466.0) + 1.0).clamp(0.5, 1.0) as f32;
                let hw0 = (w0 as f32 * 64.0 * 0.734_375 * taper0) * 0.5;
                let hw1 = (w1 as f32 * 64.0 * 0.734_375 * taper1) * 0.5;
                let sq = [
                    Vertex::with_color([c1 - hw1, 0.0, (-pg1 * z_span) as f32], [0.0, 0.0], sh),
                    Vertex::with_color([c1 + hw1, 0.0, (-pg1 * z_span) as f32], [1.0, 0.0], sh),
                    Vertex::with_color([c0 + hw0, 0.0, (-pg0 * z_span) as f32], [1.0, 1.0], sh),
                    Vertex::with_color([c0 - hw0, 0.0, (-pg0 * z_span) as f32], [0.0, 1.0], sh),
                ];
                fb.draw_quad_solid(sq, BlendMode::Alpha);
            }
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "air action ground shadow and glow beam parameters")]
fn paint_air_action_ground(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    chart: &CompiledChart,
    note: &CompiledNote,
    st: &NoteState,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    anim_time: f64,
) {
    let pg_min = if chu_models.is_some() { CHU_PG_MIN } else { PG_MIN };
    let roll = -(anim_time as f32 * 0.5).rem_euclid(1.0);
    let wrap_bot = (WrapMode::Clamp, WrapMode::Repeat);

    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, st, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, hi_div);
        if pg <= pg_min || pg > wall_pg {
            continue;
        }
        if let Some(models) = chu_models {
            crate::chunithm_skin::draw_chunithm_air_action_shadow(
                fb,
                models,
                node.lane,
                node.width,
                node.height,
                pg,
                wall_pg,
                anim_time as f32,
            );
            continue;
        }
        let w_lanes = node.width.round() as i32;
        let cx = lane_center_x(node.lane, node.width) as f32;
        let x0 = lane_left_x(node.lane) as f32 + 4.0;
        let x1 = lane_left_x(node.lane + node.width) as f32 - 4.0;
        let y_mid = air_height_to_y(node.height) as f32;
        let y_bot = y_mid - 6.0;
        let z_base = (-pg * z_span) as f32;
        let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;

        // Ground shadow (`J.Yo`: width `64 * Le * Kt[Le]`, `Z ∈ [-23, +23]`, `[0, 0, 0, 0.75]`).
        let ratio = AIR_WIDTH_RATIO[w_lanes.clamp(1, 16) as usize];
        let sh_hw = (64.0 * node.width as f32 * ratio) * 0.5;
        let sh = [0.0, 0.0, 0.0, 0.75];
        fb.draw_quad_solid(
            [
                Vertex::with_color([cx - sh_hw, 0.0, z_base - 23.0], [0.0, 0.0], sh),
                Vertex::with_color([cx + sh_hw, 0.0, z_base - 23.0], [1.0, 0.0], sh),
                Vertex::with_color([cx + sh_hw, 0.0, z_base + 23.0], [1.0, 1.0], sh),
                Vertex::with_color([cx - sh_hw, 0.0, z_base + 23.0], [0.0, 1.0], sh),
            ],
            BlendMode::Alpha,
        );

        // Scrolling bottom glow beam (`txAirActionEffectBottom.dds`, `J.ul`, additive):
        // top at box bottom (`x0..x1`, `α = 0.375`, `v = 2.0 + roll`) to ground (`(64*Le-8)*Kt`, `α = 0.0625`, `v = 0.0 + roll`).
        let bot_hw = ((x1 - x0) * ratio) * 0.5;
        fb.draw_quad_textured(
            [
                Vertex::with_color([x0, y_bot, z_bot], [0.0, 2.0 + roll], [1.0, 1.0, 1.0, 0.375]),
                Vertex::with_color([x1, y_bot, z_bot], [1.0, 2.0 + roll], [1.0, 1.0, 1.0, 0.375]),
                Vertex::with_color([cx + bot_hw, 0.0, z_base], [1.0, roll], [1.0, 1.0, 1.0, 0.0625]),
                Vertex::with_color([cx - bot_hw, 0.0, z_base], [0.0, roll], [1.0, 1.0, 1.0, 0.0625]),
            ],
            &assets.air_action_fx_bottom,
            wrap_bot,
            BlendMode::Additive,
            [1.0; 4],
        );
    }
}

#[expect(clippy::too_many_arguments, reason = "air hold/slide ground post supports UMIGURI and CHUNITHM textures")]
fn paint_air_long_post(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
) {
    let Some(first) = note.path.first() else {
        return;
    };
    let inverted = matches!(note.kind, PlayNoteKind::AirHold { inverted: true } | PlayNoteKind::AirSlide { inverted: true });
    let is_slide = matches!(note.kind, PlayNoteKind::AirSlide { .. });
    let active = if is_slide { long_state == 1 || long_state == 2 } else { long_state == 1 };
    let (center_tex, is_chu_line) = if let Some(pf) = chu_pf {
        let Some(t) = (if inverted { pf.airhold_line_pink.as_ref() } else { pf.airhold_line.as_ref() }) else {
            return;
        };
        (t, true)
    } else if inverted {
        (&*assets.air_hold_center_r, false)
    } else {
        (&*assets.air_hold_center, false)
    };
    let line_hw = if is_chu_line { 31.36_f32 } else { 34.0_f32 };
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Ground post (`k.uc`, `J.$o`, `txAirHoldCenter/R` or CHUNITHM `ntt_ahline*.dds`, Alpha only):
    // ALWAYS at head `(first.lane, first.width, transZ = -(Pg|Og)*z_span)`.
    // - CHUNITHM AirHold (`0x00c5f4fe`) draws the standalone `ntt_ahline` SVO model at alpha `1.0`.
    // - CHUNITHM AirSlide (`JointAirSlide::update`, `0x00c40131..0x00c402bc`, `type == 8` Segment 0)
    //   prepends a vertical Layer 2 (`ntt_ahline*.dds`) quad of half-width `1.96` (`31.36` Lumina
    //   units) from `y0 = 0.0` (ground; `NoteBase::offset_y` `+0xa0` is only ever non-zero under
    //   unused `HeavenHoldNote`/`HHD`) to the head height, using alpha `0xff` when unjudged/active
    //   and `0x80` when missed (`0x00c40fb1`, `long_state == 3`).
    // - In CHUNITHM (`JointAirSlide` `0x00c4076e`), near clip is `Z_cab = +50.0` (`CHU_PG_AIR_MIN`).
    let post_alpha = if is_chu_line && is_slide && long_state == 3 {
        128.0_f32 / 255.0
    } else {
        1.0_f32
    };
    let post_min = if is_chu_line {
        CHU_PG_AIR_MIN
    } else if active {
        0.0
    } else {
        PG_AIR_MIN
    };
    let pg = chart.note_progress(first.timeline, first.note_speed, visual_time, first.time, hi_div);
    if pg > post_min && pg <= wall_pg {
        let y_top = if is_chu_line { chu_air_height_to_y(first.height) } else { air_height_to_y(first.height) } as f32;
        if y_top <= 1e-4 {
            return;
        }
        let cx = lane_center_x(first.lane, first.width) as f32;
        let z = (-pg * z_span) as f32;
        let z_top = if is_chu_line { z } else { z + slant_j(f64::from(y_top)) as f32 };
        let post = [
            Vertex::new([cx - line_hw, y_top, z_top], [0.0, 0.0]),
            Vertex::new([cx + line_hw, y_top, z_top], [1.0, 0.0]),
            Vertex::new([cx + line_hw, 0.0, z], [1.0, 1.0]),
            Vertex::new([cx - line_hw, 0.0, z], [0.0, 1.0]),
        ];
        fb.draw_quad_textured(post, center_tex, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, post_alpha]);
    }
}

#[expect(clippy::too_many_arguments, reason = "air hold/slide 3D ribbon supports UMIGURI and CHUNITHM textures")]
fn paint_air_long_body(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    note: &CompiledNote,
    long_state: u8,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
) {
    if note.path.len() < 2 {
        return;
    }
    let inverted = matches!(note.kind, PlayNoteKind::AirHold { inverted: true } | PlayNoteKind::AirSlide { inverted: true });
    let is_slide = matches!(note.kind, PlayNoteKind::AirSlide { .. });
    // Exact UMIGURI `k._c` opacities (Alpha only, NO additive/pulse):
    // Active: (0.35, 1.0), Unjudged: (0.125, 1.0), Missed/Released: (0.0, 0.5).
    // For AirSlide (`t0`), BOTH `long_state == 1` and `long_state == 2` are active; only `3` is missed!
    let active = if is_slide { long_state == 1 || long_state == 2 } else { long_state == 1 };
    let missed = if is_slide { long_state == 3 } else { long_state == 2 || long_state == 3 };
    let cover_alpha = if active { 0.35_f32 } else if missed { 0.0 } else { 0.125 };
    let center_a = if missed { 0.5_f32 } else { 1.0 };

    let (cover_tex, is_chu_cover, center_tex, is_chu_line) = if let Some(pf) = chu_pf {
        let Some(cov) = (if inverted { pf.airhold_roof_pink.as_ref() } else { pf.airhold_roof.as_ref() }) else {
            return;
        };
        let Some(ctr) = (if inverted { pf.airhold_line_pink.as_ref() } else { pf.airhold_line.as_ref() }) else {
            return;
        };
        (cov, true, ctr, true)
    } else if inverted {
        (&*assets.air_hold_cover_r, false, &*assets.air_hold_center_r, false)
    } else {
        (&*assets.air_hold_cover, false, &*assets.air_hold_center, false)
    };
    let line_hw = if is_chu_line { 31.36_f32 } else { 34.0_f32 };
    let cover_blend = BlendMode::Alpha;
    let eff_cover_alpha = if is_chu_cover {
        // Exact `chusanApp.exe:0x00c40f87..0x00c40fe7` AirHold/AirSlide roof vertex alpha:
        // active `0x50/255`, unjudged `0x1b/255`, missed `0x03/255`.
        if active {
            80.0_f32 / 255.0
        } else if missed {
            3.0_f32 / 255.0
        } else {
            27.0_f32 / 255.0
        }
    } else {
        cover_alpha
    };
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let repeat = (WrapMode::Repeat, WrapMode::Repeat);
    let clip_hi = wall_pg;
    // Exact `chusanApp.exe:0x00c4076e..0x00c409d5` (`JointAirSlide::update`): splits straddling
    // segments at `Z_judge = -65.0` (`pg = 0.0`) and KEEPS BOTH PIECES clipped to `[-600.0, +50.0]`
    // cabinet (`[CHU_PG_AIR_MIN, wall_pg]`), so active AirHold/AirSlide ribbons continue seamlessly
    // past the green Air Judgment Line down toward the gold ground judge line & camera near plane.
    let clip_lo = if is_chu_line {
        CHU_PG_AIR_MIN
    } else if active {
        0.0
    } else {
        PG_AIR_MIN
    };

    // 3D ribbon segments (`k._c` / `chusanApp.exe:0x00c3ffa0`), split at `t = visual_time` (`pg = 0`)
    // and iterated far-to-near so `SFL` speed discontinuities bend cleanly at the judgment plane.
    for (seg_idx, seg) in note.path.windows(2).enumerate().rev() {
        let a = seg[0];
        let b = seg[1];
        let y_a = if is_chu_line { chu_air_height_to_y(a.height) } else { air_height_to_y(a.height) };
        let y_b = if is_chu_line { chu_air_height_to_y(b.height) } else { air_height_to_y(b.height) };
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, hi_div);
        for piece in pieces[..count].iter().rev() {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= clip_lo && pg1 <= clip_lo) || (pg0 >= clip_hi && pg1 >= clip_hi) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;

            if pg0 < clip_lo && pg1 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_lo;
            } else if pg1 < clip_lo && pg0 > clip_lo {
                let t = (clip_lo - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_lo;
            }
            if pg1 > clip_hi && pg0 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_hi;
            } else if pg0 > clip_hi && pg1 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_hi;
            }
            if (pg1 - pg0).abs() <= 1e-6 {
                continue;
            }

            let z0 = if is_chu_line { (-pg0 * z_span) as f32 } else { (-pg0 * z_span + slant_j(y0)) as f32 };
            let z1 = if is_chu_line { (-pg1 * z_span) as f32 } else { (-pg1 * z_span + slant_j(y1)) as f32 };
            let c0 = lane_center_x(l0, w0) as f32;
            let c1 = lane_center_x(l1, w1) as f32;

            let draw_cover = |fb: &mut Framebuffer| {
                if eff_cover_alpha <= 0.01 {
                    return;
                }
                let cover_hw = |w: f64| -> f32 {
                    let ratio = if is_chu_cover {
                        // `chusanApp.exe:0x00c40f87`: AirHold/AirSlide roof width ratio `0.75`.
                        0.75_f32
                    } else if is_slide {
                        0.734_375_f32
                    } else {
                        AIR_WIDTH_RATIO[(w.round() as i32).clamp(1, 16) as usize].min(0.734_375)
                    };
                    (w as f32 * 64.0 * ratio) * 0.5
                };
                let hw0 = cover_hw(w0);
                let hw1 = cover_hw(w1);
                // UMIGURI `J.wl.colors`: AirHold start-segment cover tapers alpha from `0.0` at the head edge.
                if !is_slide && seg_idx == 0 && piece.starts_at_a {
                    let far_c = [1.0, 1.0, 1.0, eff_cover_alpha];
                    let near_c = [1.0, 1.0, 1.0, 0.0];
                    let quad = [
                        Vertex::with_color([c1 - hw1, y1 as f32, z1], [0.0, 0.0], far_c),
                        Vertex::with_color([c1 + hw1, y1 as f32, z1], [1.0, 0.0], far_c),
                        Vertex::with_color([c0 + hw0, y0 as f32, z0], [1.0, 1.0], near_c),
                        Vertex::with_color([c0 - hw0, y0 as f32, z0], [0.0, 1.0], near_c),
                    ];
                    fb.draw_quad_textured(quad, cover_tex, repeat, cover_blend, [1.0; 4]);
                } else {
                    let quad = [
                        Vertex::new([c1 - hw1, y1 as f32, z1], [0.0, 0.0]),
                        Vertex::new([c1 + hw1, y1 as f32, z1], [1.0, 0.0]),
                        Vertex::new([c0 + hw0, y0 as f32, z0], [1.0, 1.0]),
                        Vertex::new([c0 - hw0, y0 as f32, z0], [0.0, 1.0]),
                    ];
                    fb.draw_quad_textured(quad, cover_tex, repeat, cover_blend, [1.0, 1.0, 1.0, eff_cover_alpha]);
                }
            };

            let draw_center = |fb: &mut Framebuffer| {
                let cquad = [
                    Vertex::new([c1 - line_hw, y1 as f32, z1], [0.0, 0.0]),
                    Vertex::new([c1 + line_hw, y1 as f32, z1], [1.0, 0.0]),
                    Vertex::new([c0 + line_hw, y0 as f32, z0], [1.0, 1.0]),
                    Vertex::new([c0 - line_hw, y0 as f32, z0], [0.0, 1.0]),
                ];
                fb.draw_quad_textured(cquad, center_tex, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, center_a]);
            };

            // CHUNITHM & UMIGURI AirSlide draw Cover then Center so the glowing center beam stays crisp on top;
            // UMIGURI AirHold (`ue`) draws Center then Cover.
            if is_slide || is_chu_line {
                draw_cover(fb);
                draw_center(fb);
            } else {
                draw_center(fb);
                draw_cover(fb);
            }
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "air action boxes support CHUNITHM 3D SVOs and UMIGURI box fallback")]
fn paint_air_action_boxes(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    chart: &CompiledChart,
    note: &CompiledNote,
    st: &NoteState,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    anim_time: f64,
) {
    let pg_min = if chu_models.is_some() { CHU_PG_MIN } else { PG_MIN };
    for node in note.path.iter().skip(1).rev() {
        if !node.is_action_or_relay || node.hidden_tail || is_air_action_judged(note, st, node) {
            continue;
        }
        let pg = chart.note_progress(node.timeline, node.note_speed, visual_time, node.time, hi_div);
        if pg <= pg_min || pg > wall_pg {
            continue;
        }
        if let Some(models) = chu_models {
            crate::chunithm_skin::draw_chunithm_air_action(
                fb,
                models,
                node.lane,
                node.width,
                node.height,
                pg,
                wall_pg,
                anim_time as f32,
            );
        } else {
            paint_air_action_box(fb, assets, node, pg, z_span, anim_time);
        }
    }
}

#[expect(clippy::too_many_lines, reason = "draws 4 textured 3D box faces plus 4 scrolling aura walls")]
fn paint_air_action_box(fb: &mut Framebuffer, assets: &'static UmiguriAssets, node: &PathNode, pg: f64, z_span: f64, anim_time: f64) {
    let w_lanes = node.width.round() as i32;
    let bucket = WIDTH_BUCKET[w_lanes.clamp(1, 16) as usize];
    let (px0, py0, px1, py1): (f32, f32, f32, f32) = match bucket {
        1 => (712.0, 68.0, 776.0, 132.0),
        2 => (648.0, 136.0, 776.0, 200.0),
        3 => (516.0, 68.0, 708.0, 132.0),
        4 => (388.0, 136.0, 644.0, 200.0),
        6 => (0.0, 136.0, 384.0, 200.0),
        8 => (0.0, 68.0, 512.0, 132.0),
        _ => (0.0, 0.0, 1024.0, 64.0),
    };
    let u0 = px0 / 1024.0;
    let u1 = px1 / 1024.0;
    let v0 = py0 / 256.0;
    let v1 = py1 / 256.0;
    let du = 6.0 / 1024.0;
    let dv = 6.0 / 256.0;

    let x0 = lane_left_x(node.lane) as f32 + 4.0;
    let x1 = lane_left_x(node.lane + node.width) as f32 - 4.0;
    let y_mid = air_height_to_y(node.height) as f32;
    let y_top = y_mid + 12.0;
    let y_bot = y_mid - 6.0;
    let z_base = (-pg * z_span) as f32;
    let z_top = z_base + slant_j(f64::from(y_top)) as f32;
    let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    // Exact `J.io` Left 3D side face (`X = x0`, `Z = ±40`, V runs along Z).
    fb.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - 40.0], [u0 + du, v0]),
            Vertex::new([x0, y_top, z_top + 40.0], [u0 + du, v1 - dv]),
            Vertex::new([x0, y_bot, z_bot + 40.0], [u0, v1 - dv]),
            Vertex::new([x0, y_bot, z_bot - 40.0], [u0, v0]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Exact `J.io` Right 3D side face (`X = x1`, `Z = ±40`, V runs along Z).
    fb.draw_quad_textured(
        [
            Vertex::new([x1, y_top, z_top + 40.0], [u1 - du, v1 - dv]),
            Vertex::new([x1, y_top, z_top - 40.0], [u1 - du, v0]),
            Vertex::new([x1, y_bot, z_bot - 40.0], [u1, v0]),
            Vertex::new([x1, y_bot, z_bot + 40.0], [u1, v1 - dv]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Top face (`Y = y_top`, `Z = ±40`).
    fb.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - 40.0], [u0 + du, v0]),
            Vertex::new([x1, y_top, z_top - 40.0], [u1 - du, v0]),
            Vertex::new([x1, y_top, z_top + 40.0], [u1 - du, v1 - dv]),
            Vertex::new([x0, y_top, z_top + 40.0], [u0 + du, v1 - dv]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Front face (`Z = +40`).
    fb.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top + 40.0], [u0 + du, v1 - dv]),
            Vertex::new([x1, y_top, z_top + 40.0], [u1 - du, v1 - dv]),
            Vertex::new([x1, y_bot, z_bot + 40.0], [u1 - du, v1]),
            Vertex::new([x0, y_bot, z_bot + 40.0], [u0 + du, v1]),
        ],
        &assets.air_action_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );

    // Exact `J.cl` 4-wall rising additive glow aura (`txAirActionEffectTop.dds`, inset 6 units, height +20, V [0..0.5], alpha 0->1).
    let ax0 = x0 + 6.0;
    let ax1 = x1 - 6.0;
    let y_aura = y_top + 20.0;
    let z_aura = z_base + slant_j(f64::from(y_aura)) as f32;
    let roll = (anim_time as f32 * 2.5).rem_euclid(1.0);
    let wrap_top = (WrapMode::Clamp, WrapMode::Repeat);
    let c_top = [1.0, 1.0, 1.0, 0.0];
    let c_bot = [1.0, 1.0, 1.0, 1.0];
    let walls = [
        // Back wall
        [
            Vertex::with_color([ax0, y_aura, z_aura - 34.0], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura - 34.0], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top - 34.0], [1.0, 0.5 + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top - 34.0], [0.0, 0.5 + roll], c_bot),
        ],
        // Left wall
        [
            Vertex::with_color([ax0, y_aura, z_aura - 34.0], [0.0, roll], c_top),
            Vertex::with_color([ax0, y_aura, z_aura + 34.0], [1.0, roll], c_top),
            Vertex::with_color([ax0, y_top, z_top + 34.0], [1.0, 0.5 + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top - 34.0], [0.0, 0.5 + roll], c_bot),
        ],
        // Right wall
        [
            Vertex::with_color([ax1, y_aura, z_aura + 34.0], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura - 34.0], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top - 34.0], [1.0, 0.5 + roll], c_bot),
            Vertex::with_color([ax1, y_top, z_top + 34.0], [0.0, 0.5 + roll], c_bot),
        ],
        // Front wall
        [
            Vertex::with_color([ax0, y_aura, z_aura + 34.0], [0.0, roll], c_top),
            Vertex::with_color([ax1, y_aura, z_aura + 34.0], [1.0, roll], c_top),
            Vertex::with_color([ax1, y_top, z_top + 34.0], [1.0, 0.5 + roll], c_bot),
            Vertex::with_color([ax0, y_top, z_top + 34.0], [0.0, 0.5 + roll], c_bot),
        ],
    ];
    for wall in walls {
        fb.draw_quad_textured(wall, &assets.air_action_fx_top, wrap_top, BlendMode::Additive, [1.0; 4]);
    }
}

fn paint_air_hold_judge_line(fb: &mut Framebuffer, assets: &'static UmiguriAssets) {
    let y = AIR_BASE_Y as f32;
    let quad = [
        Vertex::new([-900.0, y, -111.0], [0.0, 1.0]),
        Vertex::new([900.0, y, -111.0], [1.0, 1.0]),
        Vertex::new([900.0, y, -39.0], [1.0, 0.0]),
        Vertex::new([-900.0, y, -39.0], [0.0, 0.0]),
    ];
    fb.draw_quad_textured(
        quad,
        &assets.air_hold_judge_line,
        (WrapMode::Clamp, WrapMode::Clamp),
        BlendMode::Additive,
        [1.0, 1.0, 1.0, 0.625],
    );
}

/// Renders UMIGURI's horizontal Air Position Line (`txAirHoldPositionLine.dds`) and 5-plane
/// height-responsive Air Grid (`txAirHoldGrid.dds`), matching `k.Wl` (`game_pretty.js` 178705..178717).
fn paint_air_position_and_grid(fb: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine) {
    let vis = engine.air_line_alpha;
    if vis <= 0.005 && !engine.air_hold_active {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let hand_y = engine.air_hand_y.unwrap_or(AIR_BASE_Y);
    let norm_h = ((hand_y - AIR_BASE_Y) / 100.0).clamp(-1.0, 1.0) as f32;

    // 5 horizontal `txAirHoldGrid` planes (`plane = 0..5`, `step = plane - 2`, Y = 50*step + 233):
    // ONLY drawn when `engine.air_hold_active` is `true`, gated by UMIGURI's `r[0..5]` intervals.
    if engine.air_hold_active {
        for plane in 0..5_i32 {
            let visible = match plane {
                0 | 1 => (-1.0..0.0).contains(&norm_h),
                2 => (-0.25..0.25).contains(&norm_h),
                _ => norm_h > 0.0 && norm_h <= 1.0,
            };
            if !visible {
                continue;
            }
            let step = (plane - 2) as f32;
            let alpha = (1.25 * (1.0 - (norm_h - step * 0.5).abs() / 0.6).max(0.0)).clamp(0.0, 1.0);
            if alpha <= 0.01 {
                continue;
            }
            let plane_y = 50.0 * step + AIR_BASE_Y as f32;
            let z_c = slant_j(f64::from(plane_y)) as f32;
            let [cr, cg, cb] = match plane {
                0 | 1 => [1.0_f32, 0.0, 0.25],
                2 => [0.0, 1.0, 0.25],
                _ => [0.12, 0.5, 1.0],
            };
            let quad = [
                Vertex::new([-640.0, plane_y, z_c - 35.0], [0.0, 1.0]),
                Vertex::new([640.0, plane_y, z_c - 35.0], [1.0, 1.0]),
                Vertex::new([640.0, plane_y, z_c + 35.0], [1.0, 0.0]),
                Vertex::new([-640.0, plane_y, z_c + 35.0], [0.0, 0.0]),
            ];
            fb.draw_quad_textured(quad, &assets.air_hold_grid, clamp, BlendMode::Additive, [cr, cg, cb, alpha]);
        }
    }

    // Active `txAirHoldPositionLine` horizontal laser clamped to grid height `AIR_BASE_Y + 100 * norm_h`, full `vis`.
    if vis > 0.005 {
        let y_pos = AIR_BASE_Y as f32 + 100.0 * norm_h;
        let z_pos = slant_j(f64::from(y_pos)) as f32;
        let [pr, pg, pb] = if norm_h < 0.0 { [0.75_f32, 0.16, 0.0] } else { [0.16, 0.75, 0.35] };
        let pos_quad = [
            Vertex::new([-512.0, y_pos, z_pos - 28.0], [0.0, 1.0]),
            Vertex::new([512.0, y_pos, z_pos - 28.0], [1.0, 1.0]),
            Vertex::new([512.0, y_pos, z_pos + 28.0], [1.0, 0.0]),
            Vertex::new([-512.0, y_pos, z_pos + 28.0], [0.0, 0.0]),
        ];
        fb.draw_quad_textured(
            pos_quad,
            &assets.air_hold_position_line,
            clamp,
            BlendMode::Additive,
            [pr, pg, pb, vis.clamp(0.0, 1.0)],
        );
    }
}

// ---------------------------------------------------------------------------
// 6. AIR-CRUSH (`txAirTrace`, `txAirCrushBox`, `txAirCrushTop0/1`, `txAirCrushEffect`)
// ---------------------------------------------------------------------------

#[inline]
fn dist_sq3(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Computes camera-facing unit perpendicular `normalize(cross(seg_dir, view_dir))` for an
/// Air-Crush trace ribbon from the active camera eye, preserving `(±1, 0, 0)` for Z-running traces
/// while giving horizontal XY-plane strokes full perpendicular thickness.
#[inline]
fn air_trace_unit_perp(p0: [f32; 3], p1: [f32; 3], eye: [f32; 3]) -> [f32; 3] {
    let seg = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let view = [
        f32::midpoint(p0[0], p1[0]) - eye[0],
        f32::midpoint(p0[1], p1[1]) - eye[1],
        f32::midpoint(p0[2], p1[2]) - eye[2],
    ];
    let cx = seg[1] * view[2] - seg[2] * view[1];
    let cy = seg[2] * view[0] - seg[0] * view[2];
    let cz = seg[0] * view[1] - seg[1] * view[0];
    let len = (cx * cx + cy * cy + cz * cz).sqrt();
    if len > 1e-4 {
        let inv = 1.0 / len;
        [cx * inv, cy * inv, cz * inv]
    } else {
        [1.0, 0.0, 0.0]
    }
}

/// Computes mitered joint half-width offset between two consecutive trace perpendiculars.
/// Returns `Some(miter_offset)` (clamped to `<= 2.0 * hw`) when the corner can be seamlessly
/// mitered, or `None` when an extreme foldback (`dot < -0.2`) needs a bevel fill instead.
#[inline]
fn air_trace_miter_offset(perp_a: [f32; 3], perp_b: [f32; 3], hw: f32) -> Option<[f32; 3]> {
    if dot3(perp_a, perp_b) < -0.2 {
        return None;
    }
    let sx = perp_a[0] + perp_b[0];
    let sy = perp_a[1] + perp_b[1];
    let sz = perp_a[2] + perp_b[2];
    let len = (sx * sx + sy * sy + sz * sz).sqrt();
    if len <= 1e-4 {
        return None;
    }
    let m = [sx / len, sy / len, sz / len];
    let denom = dot3(m, perp_b).max(0.5);
    let scale = (hw / denom).min(2.0 * hw);
    Some([m[0] * scale, m[1] * scale, m[2] * scale])
}

/// Applies seamless mitered joints across consecutive connected segments (and closing seam if looped),
/// populating `bevels` with any bevel-fill triangles needed for extreme hairpin corners (`dot < -0.2`).
fn apply_trace_miters(
    segs: &mut [TraceSeg],
    hw: f32,
    bevels: &mut Vec<([f32; 3], [f32; 3], [f32; 3])>,
) {
    bevels.clear();
    let n = segs.len();
    if n < 2 {
        return;
    }
    let mut join = |a: &mut TraceSeg, b: &mut TraceSeg| {
        if dist_sq3(a.p1, b.p0) >= 1e-2 {
            return;
        }
        if let Some(m) = air_trace_miter_offset(a.perp, b.perp, hw) {
            a.off1 = m;
            b.off0 = m;
        } else {
            let p = a.p1;
            bevels.push((
                p,
                [p[0] + a.off1[0], p[1] + a.off1[1], p[2] + a.off1[2]],
                [p[0] + b.off0[0], p[1] + b.off0[1], p[2] + b.off0[2]],
            ));
            bevels.push((
                p,
                [p[0] - a.off1[0], p[1] - a.off1[1], p[2] - a.off1[2]],
                [p[0] - b.off0[0], p[1] - b.off0[1], p[2] - b.off0[2]],
            ));
        }
    };
    for i in 0..n - 1 {
        let (left, right) = segs.split_at_mut(i + 1);
        join(&mut left[i], &mut right[0]);
    }
    if n >= 3 {
        let (first_slice, rest) = segs.split_at_mut(1);
        join(&mut rest[rest.len() - 1], &mut first_slice[0]);
    }
}

#[expect(clippy::too_many_arguments, reason = "air crush trace ribbon parameters")]
fn paint_air_crush_trace(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_pf: Option<&crate::chunithm_fs::ChunithmPlayfieldTex>,
    chart: &CompiledChart,
    note: &CompiledNote,
    color_idx: u8,
    axis: crate::chart::AirCrushAxis,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
) {
    if color_idx == CRUSH_COLOUR_NONE || note.path.len() < 2 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let (trace_tex, v_row) = if let Some(pf) = chu_pf {
        let Some(tex) = pf.airlad_line.as_ref() else {
            return;
        };
        let row: u8 = match color_idx {
            1..=13 => 16 - color_idx,
            14 => 0,
            _ => 2,
        };
        (tex, (f32::from(row) + 0.5) / 16.0)
    } else {
        let v = if color_idx == 34 {
            0.968_75_f32
        } else {
            (1.0 - f32::from(color_idx) / 16.0 - 0.031_25).clamp(0.0, 1.0)
        };
        (&*assets.air_trace, v)
    };
    // `chusanApp.exe:0x00c415cd..0x00c41c30` (`AirLadderLine`):
    // - `DEF` (`0`): ±X ribbon, `hw = 1.96` (`DEF`) / `0.98` (colored) cabinet units (* 16.0 = 31.36 / 15.68).
    // - `AxisY` (`1`): ±Y ribbon, same `hw`.
    // - `AxisZ` (`2`): ±Z ribbon with `3.0x` multiplier (`0x00c41aee`).
    // - `Trace` (`3`): thin camera-facing ribbon, `hw = 0.5` cabinet units (`8.0` Lumina units, `0x00c41629`).
    let hw = if chu_pf.is_some() {
        if axis == crate::chart::AirCrushAxis::Trace {
            8.0_f32
        } else if color_idx == 0 {
            31.36_f32
        } else {
            15.68_f32
        }
    } else if axis == crate::chart::AirCrushAxis::Trace {
        5.0_f32
    } else if color_idx == 0 {
        14.0_f32
    } else {
        7.0_f32
    };
    let fixed_axis_off: Option<[f32; 3]> = match axis {
        crate::chart::AirCrushAxis::AxisY => Some([0.0, hw, 0.0]),
        crate::chart::AirCrushAxis::AxisZ => Some([0.0, 0.0, hw * 3.0]),
        crate::chart::AirCrushAxis::Default if chu_pf.is_some() => Some([hw, 0.0, 0.0]),
        _ => None,
    };
    let clip_hi = wall_pg;

    // Exact `chusanApp.exe:0x00c42da2..0x00c42f96` (`AirLadder::update`): splits straddling trace
    // segments at `Z_judge = -65.0` (`pg = 0.0`) and keeps both pieces clipped to `Z_cab = +50.0`
    // (`CHU_PG_AIR_MIN`).
    let air_min = if chu_pf.is_some() { CHU_PG_AIR_MIN } else { PG_AIR_MIN };
    let (eye, _) = fb.active_camera_eye_target();
    let mut segs = std::mem::take(&mut fb.trace_segs_scratch);
    segs.clear();
    for seg in note.path.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let y_a = if chu_pf.is_some() { chu_air_height_to_y(a.height) } else { air_height_to_y(a.height) };
        let y_b = if chu_pf.is_some() { chu_air_height_to_y(b.height) } else { air_height_to_y(b.height) };
        let (pieces, count) = split_path_segment_at_judge(chart, a, b, y_a, y_b, visual_time, hi_div);
        for piece in &pieces[..count] {
            let mut pg0 = piece.pg0;
            let mut pg1 = piece.pg1;
            if (pg0 <= air_min && pg1 <= air_min) || (pg0 >= clip_hi && pg1 >= clip_hi) {
                continue;
            }
            let mut l0 = piece.l0;
            let mut w0 = piece.w0;
            let mut y0 = piece.y0;
            let mut l1 = piece.l1;
            let mut w1 = piece.w1;
            let mut y1 = piece.y1;
            if pg0 < air_min && pg1 > air_min {
                let t = (air_min - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = air_min;
            } else if pg1 < air_min && pg0 > air_min {
                let t = (air_min - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = air_min;
            }
            if pg1 > clip_hi && pg0 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l1 = l0 + (l1 - l0) * t;
                w1 = w0 + (w1 - w0) * t;
                y1 = y0 + (y1 - y0) * t;
                pg1 = clip_hi;
            } else if pg0 > clip_hi && pg1 < clip_hi {
                let t = (clip_hi - pg0) / (pg1 - pg0);
                l0 += (l1 - l0) * t;
                w0 += (w1 - w0) * t;
                y0 += (y1 - y0) * t;
                pg0 = clip_hi;
            }
            let p0 = [
                lane_center_x(l0, w0) as f32,
                y0 as f32,
                if chu_pf.is_some() { (-pg0 * z_span) as f32 } else { (-pg0 * z_span + slant_j(y0)) as f32 },
            ];
            let p1 = [
                lane_center_x(l1, w1) as f32,
                y1 as f32,
                if chu_pf.is_some() { (-pg1 * z_span) as f32 } else { (-pg1 * z_span + slant_j(y1)) as f32 },
            ];
            if dist_sq3(p0, p1) < 1e-4 {
                continue;
            }
            if let Some(off) = fixed_axis_off {
                segs.push(TraceSeg { p0, p1, perp: [0.0, 0.0, 0.0], off0: off, off1: off });
            } else {
                let perp = air_trace_unit_perp(p0, p1, eye);
                let off = [perp[0] * hw, perp[1] * hw, perp[2] * hw];
                segs.push(TraceSeg { p0, p1, perp, off0: off, off1: off });
            }
        }
    }
    if segs.is_empty() {
        fb.trace_segs_scratch = segs;
        return;
    }

    let mut bevels = std::mem::take(&mut fb.trace_bevels_scratch);
    bevels.clear();
    if fixed_axis_off.is_none() {
        apply_trace_miters(&mut segs, hw, &mut bevels);
    }
    for &(a, b, c) in &bevels {
        let tri = [
            Vertex::new(a, [0.5, v_row]),
            Vertex::new(b, [0.5, v_row]),
            Vertex::new(c, [0.5, v_row]),
        ];
        fb.draw_tri_textured(tri, trace_tex, clamp, BlendMode::Alpha, [1.0; 4]);
    }

    // Draw far-to-near with seamless mitered shared corner vertices.
    for s in segs.iter().rev() {
        let quad = [
            Vertex::new([s.p1[0] - s.off1[0], s.p1[1] - s.off1[1], s.p1[2] - s.off1[2]], [0.0, v_row]),
            Vertex::new([s.p1[0] + s.off1[0], s.p1[1] + s.off1[1], s.p1[2] + s.off1[2]], [1.0, v_row]),
            Vertex::new([s.p0[0] + s.off0[0], s.p0[1] + s.off0[1], s.p0[2] + s.off0[2]], [1.0, v_row]),
            Vertex::new([s.p0[0] - s.off0[0], s.p0[1] - s.off0[1], s.p0[2] - s.off0[2]], [0.0, v_row]),
        ];
        fb.draw_quad_textured(quad, trace_tex, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    fb.trace_bevels_scratch = bevels;
    fb.trace_segs_scratch = segs;
}

#[expect(clippy::too_many_arguments, reason = "air crush boxes support CHUNITHM SVOs and UMIGURI box fallback")]
fn paint_air_crush_boxes(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    chart: &CompiledChart,
    note: &CompiledNote,
    st: &NoteState,
    head_judged: bool,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    anim_time: f32,
) {
    // Draw interval ticks back-to-front, then head box (`note.path[0]`).
    let pg_min = if chu_models.is_some() { CHU_PG_MIN } else { PG_MIN };
    for (ti, tk) in note.ticks.iter().enumerate().rev() {
        if ti < st.next_tick {
            continue;
        }
        let pg = chart.note_progress(tk.timeline, tk.note_speed, visual_time, tk.time, hi_div);
        if pg <= pg_min || pg > wall_pg {
            continue;
        }
        if let Some(models) = chu_models {
            crate::chunithm_skin::draw_chunithm_air_crush_bar(fb, models, tk.lane, tk.width, tk.height, pg, wall_pg, false, anim_time);
        } else {
            paint_air_crush_box(fb, assets, tk.lane, tk.width, tk.height, pg, z_span, false);
        }
    }
    if head_judged
        && st.judgment.is_none()
        && let Some(head) = note.path.first()
    {
        let pg = chart.note_progress(head.timeline, head.note_speed, visual_time, head.time, hi_div);
        if pg > pg_min && pg <= wall_pg {
            if let Some(models) = chu_models {
                crate::chunithm_skin::draw_chunithm_air_crush_bar(fb, models, head.lane, head.width, head.height, pg, wall_pg, true, anim_time);
            } else {
                paint_air_crush_box(fb, assets, head.lane, head.width, head.height, pg, z_span, true);
            }
        }
    }
}

#[expect(clippy::too_many_lines, clippy::too_many_arguments, reason = "draws UMIGURI's 16-vert chamfered AirCrush box, top overlay, and 4-wall head glow frustum")]
fn paint_air_crush_box(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    lane: f64,
    width: f64,
    height: i32,
    pg: f64,
    z_span: f64,
    is_head: bool,
) {
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let x0 = lane_left_x(lane) as f32 + 4.0;
    let x1 = lane_left_x(lane + width) as f32 - 4.0;
    let ix0 = x0 + 5.0;
    let ix1 = x1 - 5.0;
    let y_mid = air_height_to_y(height) as f32;
    let y_top = y_mid + 5.333_36;
    let y_bot = y_mid - 2.666_64;
    let z_base = (-pg * z_span) as f32;
    let z_top = z_base + slant_j(f64::from(y_top)) as f32;
    let z_bot = z_base + slant_j(f64::from(y_bot)) as f32;

    // Exact `k.ac(1)` chamfered box (`txAirCrushBox` 64x64): Left, Right, Front + 4 top bevel quads.
    // Left side face
    fb.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top - 40.0], [0.0, 0.0]),
            Vertex::new([x0, y_top, z_top + 40.0], [0.093_75, 0.0]),
            Vertex::new([x0, y_bot, z_bot + 40.0], [0.093_75, 1.0]),
            Vertex::new([x0, y_bot, z_bot - 40.0], [0.0, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // Right side face
    fb.draw_quad_textured(
        [
            Vertex::new([x1, y_top, z_top + 40.0], [0.906_25, 0.0]),
            Vertex::new([x1, y_top, z_top - 40.0], [1.0, 0.0]),
            Vertex::new([x1, y_bot, z_bot - 40.0], [1.0, 1.0]),
            Vertex::new([x1, y_bot, z_bot + 40.0], [0.906_25, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );
    // 4 top bevel quads (back, front, left, right) around inner `[ix0..ix1] x [±35]`.
    let bevels = [
        [
            Vertex::new([x0, y_top, z_top - 40.0], [0.0, 0.0]),
            Vertex::new([x1, y_top, z_top - 40.0], [1.0, 0.0]),
            Vertex::new([ix1, y_top, z_top - 35.0], [0.906_25, 0.093_75]),
            Vertex::new([ix0, y_top, z_top - 35.0], [0.093_75, 0.093_75]),
        ],
        [
            Vertex::new([ix0, y_top, z_top + 35.0], [0.093_75, 0.8125]),
            Vertex::new([ix1, y_top, z_top + 35.0], [0.906_25, 0.8125]),
            Vertex::new([x1, y_top, z_top + 40.0], [1.0, 0.906_25]),
            Vertex::new([x0, y_top, z_top + 40.0], [0.0, 0.906_25]),
        ],
        [
            Vertex::new([x0, y_top, z_top - 40.0], [0.0, 0.0]),
            Vertex::new([ix0, y_top, z_top - 35.0], [0.093_75, 0.093_75]),
            Vertex::new([ix0, y_top, z_top + 35.0], [0.093_75, 0.8125]),
            Vertex::new([x0, y_top, z_top + 40.0], [0.0, 0.906_25]),
        ],
        [
            Vertex::new([ix1, y_top, z_top - 35.0], [0.906_25, 0.093_75]),
            Vertex::new([x1, y_top, z_top - 40.0], [1.0, 0.0]),
            Vertex::new([x1, y_top, z_top + 40.0], [1.0, 0.906_25]),
            Vertex::new([ix1, y_top, z_top + 35.0], [0.906_25, 0.8125]),
        ],
    ];
    for q in bevels {
        fb.draw_quad_textured(q, &assets.air_crush_box, clamp, BlendMode::Alpha, [1.0; 4]);
    }
    // Front face
    fb.draw_quad_textured(
        [
            Vertex::new([x0, y_top, z_top + 40.0], [0.093_75, 0.8125]),
            Vertex::new([x1, y_top, z_top + 40.0], [0.906_25, 0.8125]),
            Vertex::new([x1, y_bot, z_bot + 40.0], [0.906_25, 1.0]),
            Vertex::new([x0, y_bot, z_bot + 40.0], [0.093_75, 1.0]),
        ],
        &assets.air_crush_box,
        clamp,
        BlendMode::Alpha,
        [1.0; 4],
    );

    // Inner top overlay (`txAirCrushTop0` α=1.0 for head, `txAirCrushTop1` α=0.75 for ticks):
    // BOTH use `U: [-0.125*Le, 1+0.125*Le]`, `V: [0.09375, 0.8125]`, wrap `(Clamp, Clamp)`.
    let u_pad = 0.125 * width as f32;
    let top_quad = [
        Vertex::new([ix0, y_top + 0.5, z_top - 35.0], [-u_pad, 0.093_75]),
        Vertex::new([ix1, y_top + 0.5, z_top - 35.0], [1.0 + u_pad, 0.093_75]),
        Vertex::new([ix1, y_top + 0.5, z_top + 35.0], [1.0 + u_pad, 0.8125]),
        Vertex::new([ix0, y_top + 0.5, z_top + 35.0], [-u_pad, 0.8125]),
    ];
    if is_head {
        fb.draw_quad_textured(top_quad, &assets.air_crush_top0, clamp, BlendMode::Alpha, [1.0; 4]);

        // Exact `k.oc` 4-wall frustum (`txAirCrushEffect`, Additive, α=1.0):
        // outer ring `(Y = y_mid + 16.6667, X = [x0-10..x1+10], Z = [z_outer-265..z_outer+60], V = 0.0)`
        // down to inner top `(Y = y_mid + 6.6667, X = [ix0..ix1], Z = [z_inner-35..z_inner+35], V = 0.75)`, `U = [0.25, 0.75]`.
        let y_out = y_mid + 16.666_7;
        let y_in = y_mid + 6.666_7;
        let z_out = z_base + slant_j(f64::from(y_out)) as f32;
        let z_in = z_base + slant_j(f64::from(y_in)) as f32;
        let ox0 = x0 - 10.0;
        let ox1 = x1 + 10.0;
        let frustum = [
            // Back wall
            [
                Vertex::new([ox0, y_out, z_out - 265.0], [0.25, 0.0]),
                Vertex::new([ox1, y_out, z_out - 265.0], [0.75, 0.0]),
                Vertex::new([ix1, y_in, z_in - 35.0], [0.75, 0.75]),
                Vertex::new([ix0, y_in, z_in - 35.0], [0.25, 0.75]),
            ],
            // Front wall
            [
                Vertex::new([ox0, y_out, z_out + 60.0], [0.25, 0.0]),
                Vertex::new([ox1, y_out, z_out + 60.0], [0.75, 0.0]),
                Vertex::new([ix1, y_in, z_in + 35.0], [0.75, 0.75]),
                Vertex::new([ix0, y_in, z_in + 35.0], [0.25, 0.75]),
            ],
            // Left wall
            [
                Vertex::new([ox0, y_out, z_out - 265.0], [0.25, 0.0]),
                Vertex::new([ox0, y_out, z_out + 60.0], [0.75, 0.0]),
                Vertex::new([ix0, y_in, z_in + 35.0], [0.75, 0.75]),
                Vertex::new([ix0, y_in, z_in - 35.0], [0.25, 0.75]),
            ],
            // Right wall
            [
                Vertex::new([ox1, y_out, z_out + 60.0], [0.25, 0.0]),
                Vertex::new([ox1, y_out, z_out - 265.0], [0.75, 0.0]),
                Vertex::new([ix1, y_in, z_in - 35.0], [0.75, 0.75]),
                Vertex::new([ix1, y_in, z_in + 35.0], [0.25, 0.75]),
            ],
        ];
        for wall in frustum {
            fb.draw_quad_textured(wall, &assets.air_crush_effect, clamp, BlendMode::Additive, [1.0; 4]);
        }
    } else {
        fb.draw_quad_textured(top_quad, &assets.air_crush_top1, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, 0.75]);
    }
}

// ---------------------------------------------------------------------------
// 7. AIR Arrows (`txAirUp/Down/R` + additive `txAirUpFx/DownFx/R`)
// ---------------------------------------------------------------------------

#[expect(clippy::too_many_arguments, reason = "air arrow rendering supports CHUNITHM 3D SVOs and UMIGURI chevron fallback")]
fn paint_air_arrow(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    chu_models: Option<&crate::chunithm_fs::ChunithmNoteModels>,
    chart: &CompiledChart,
    note: &CompiledNote,
    down: bool,
    dir: Direction,
    inverted: bool,
    visual_time: f64,
    hi_div: f64,
    wall_pg: f64,
    z_span: f64,
    anim_time: f64,
) {
    const YT_HALF: f32 = 445.44;
    // Exact past-judge clip: `-0.25 < Pg < 0.84` in UMIGURI (`game_pretty.js:9465`),
    // `-0.125 < Pg <= wall_pg` in CHUNITHM (`+50.0` cabinet units in `chusanApp.exe`).
    let air_min = if chu_models.is_some() { CHU_PG_AIR_MIN } else { PG_AIR_MIN };
    let pg = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, hi_div);
    if pg <= air_min || pg > wall_pg {
        return;
    }
    if let Some(models) = chu_models {
        crate::chunithm_skin::draw_chunithm_air_arrow(
            fb,
            models,
            f64::from(note.lane),
            f64::from(note.width),
            note.height,
            pg,
            wall_pg,
            down,
            dir,
            inverted,
            anim_time as f32,
        );
        return;
    }
    let w_lanes = note.width.clamp(1, 16) as usize;
    let half_w = 64.0 * w_lanes as f32 * AIR_WIDTH_RATIO[w_lanes] * 0.5;
    let cx = lane_center_x(f64::from(note.lane), f64::from(note.width)) as f32;
    let base_z = (-pg * z_span) as f32;

    // Exact UMIGURI diagonal slant (`177783..177839`):
    // UpRight | DownLeft => +150, UpLeft | DownRight => -150 (DownLeft leans top-right so bottom points down-left).
    let slant_x: f32 = match dir {
        Direction::Left | Direction::UpLeft | Direction::DownRight => -150.0,
        Direction::Right | Direction::UpRight | Direction::DownLeft => 150.0,
        _ => 0.0,
    };
    let is_diag = slant_x.abs() > 1.0;
    let h_scale = if note.height > 0 { note.height as f32 / 80.0 } else { 1.0 };
    let y0 = if is_diag { 16.0 * h_scale } else { 0.0_f32 };
    let y_span = AIR_BASE_Y as f32 * h_scale;

    // Exact UMIGURI scroll speed (`k.lc` 179036/179045): `o = 2 * t`, `roll = o / (down ? +1.9 : -0.8)`.
    let roll = if down {
        (2.0 * anim_time as f32 / 1.9).rem_euclid(1.0)
    } else {
        -(2.0 * anim_time as f32 / 0.8).rem_euclid(1.0)
    };
    // Exact UMIGURI inverted (`Jg === 1`) texture swap (`179045`):
    // (down=false, inv=true) -> air_down_r + air_down_fx_r; (down=true, inv=true) -> air_up_r + air_up_fx_r.
    let (body_tex, fx_tex) = match (down, inverted) {
        (true, false) => (&assets.air_down, &assets.air_down_fx),
        (true, true) => (&assets.air_up_r, &assets.air_up_fx_r),
        (false, false) => (&assets.air_up, &assets.air_up_fx),
        (false, true) => (&assets.air_down_r, &assets.air_down_fx_r),
    };
    let wrap = (WrapMode::MirroredRepeat, WrapMode::Repeat);

    // Exact UMIGURI flat-top/flat-bottom sheared parallelogram (`177783..177839`):
    // Left half `[x_left..x_mid]` and Right half `[x_mid..x_right]`, with UV V-shear creating the 36°->18° chevron (`^`/`v`).
    let x_left = -half_w;
    let x_right = half_w;
    let x_mid = (slant_x / 900.0) * x_right * if down && is_diag { -1.0 } else { 1.0 };
    let u_left_center = (x_mid - x_left) / YT_HALF;
    let u_right_center = (x_right - x_mid) / YT_HALF;

    let sin_ang = if w_lanes > 8 {
        0.587_785_25 + (0.309_017 - 0.587_785_25) * ((w_lanes - 8) as f32 / 8.0)
    } else {
        0.587_785_25
    };
    let t_shear = sin_ang * x_right / 233.0;
    let b_center = if down { 0.0_f32 } else { 1.0_f32 };
    let b_outer = 1.0 - b_center;

    let bot_opacity = if is_diag { 0.0_f32 } else { 1.0_f32 };
    // 3 vertical strips for smooth `$e` top/bottom alpha fade: [0..0.20], [0.20..0.72], [0.72..1.0].
    let strips: [(f32, f32, f32, f32); 3] = [
        (0.0, 0.20, bot_opacity, 1.0),
        (0.20, 0.72, 1.0, 1.0),
        (0.72, 1.0, 1.0, 0.0),
    ];

    let pt = |x_rel: f32, v_mesh: f32| -> [f32; 3] {
        let py = y0 + y_span * v_mesh;
        [cx + x_rel + slant_x * v_mesh, py, base_z + slant_j(f64::from(py)) as f32]
    };

    // Pass 1 (Alpha): scrolling `body_tex` chevron + pinstripe tail.
    // Pass 2 (Additive): `fx_tex` colored glow on the exact same mesh, UVs, and `roll`.
    for (tex, blend) in [(body_tex, BlendMode::Alpha), (fx_tex, BlendMode::Additive)] {
        for &(vm0, vm1, a0, a1) in &strips {
            let c0 = [1.0, 1.0, 1.0, a0];
            let c1 = [1.0, 1.0, 1.0, a1];
            let v_out_0 = vm0 - t_shear * b_outer + roll;
            let v_out_1 = vm1 - t_shear * b_outer + roll;
            let v_ctr_0 = vm0 - t_shear * b_center + roll;
            let v_ctr_1 = vm1 - t_shear * b_center + roll;

            let left_quad = [
                Vertex::with_color(pt(x_left, vm1), [0.0, v_out_1], c1),
                Vertex::with_color(pt(x_mid, vm1), [u_left_center, v_ctr_1], c1),
                Vertex::with_color(pt(x_mid, vm0), [u_left_center, v_ctr_0], c0),
                Vertex::with_color(pt(x_left, vm0), [0.0, v_out_0], c0),
            ];
            let right_quad = [
                Vertex::with_color(pt(x_mid, vm1), [u_right_center, v_ctr_1], c1),
                Vertex::with_color(pt(x_right, vm1), [0.0, v_out_1], c1),
                Vertex::with_color(pt(x_right, vm0), [0.0, v_out_0], c0),
                Vertex::with_color(pt(x_mid, vm0), [u_right_center, v_ctr_0], c0),
            ];
            fb.draw_quad_textured(left_quad, tex, wrap, blend, [1.0; 4]);
            fb.draw_quad_textured(right_quad, tex, wrap, blend, [1.0; 4]);
        }
    }
}

// ---------------------------------------------------------------------------
// 8. Field Wall Shutter (`txFieldWall.dds`, `J.Hs`)
// ---------------------------------------------------------------------------

fn paint_field_wall(
    fb: &mut Framebuffer,
    wall_pg: f64,
    z_span: f64,
    is_chu: bool,
    chu_wall_tex: Option<&GpuTexture>,
) {
    // `chusanApp.exe:0x00d810d0`: the CHUNITHM wall quad is `x = ±36`, `y = 0..54` cabinet units
    // (`16` Lumina units each). Its top edge is above the camera eye, so it hides all that is behind.
    let rail = if is_chu { 576.0 } else { FIELD_RAIL_HALF_WIDTH as f32 };
    let z_wall = (-wall_pg * z_span) as f32;
    let y_top = if is_chu { 864.0_f32 } else { 1158.0_f32 };
    // CHUNITHM air notes are vertical (`z_top = z_wall`); UMIGURI applies `slant_j`.
    let z_top = if is_chu { z_wall } else { z_wall + slant_j(f64::from(y_top)) as f32 };
    if let Some(wall_tex) = chu_wall_tex {
        // Official CHUNITHM `A000/ddsFieldWall/CHU_UI_Fieldwall_*.dds` artwork spans the full curtain.
        let quad = [
            Vertex::new([-rail, y_top, z_top], [0.0, 0.0]),
            Vertex::new([rail, y_top, z_top], [1.0, 0.0]),
            Vertex::new([rail, 0.0, z_wall], [1.0, 1.0]),
            Vertex::new([-rail, 0.0, z_wall], [0.0, 1.0]),
        ];
        fb.draw_quad_textured_bilinear(quad, wall_tex, (WrapMode::Clamp, WrapMode::Clamp), BlendMode::Alpha, [1.0; 4]);
        return;
    }
    let field_wall = UmiguriAssets::decode_field_wall();
    let quad = [
        Vertex::new([-rail, y_top, z_top], [0.0, 0.0]),
        Vertex::new([rail, y_top, z_top], [5.333_33, 0.0]),
        Vertex::new([rail, 0.0, z_wall], [5.333_33, 5.333_33]),
        Vertex::new([-rail, 0.0, z_wall], [0.0, 5.333_33]),
    ];
    fb.draw_quad_textured_bilinear(quad, field_wall, (WrapMode::Repeat, WrapMode::Repeat), BlendMode::Alpha, [1.0; 4]);
}

// ---------------------------------------------------------------------------
// 9. Hit Effects & Active Slide Sustain (`fxTap*`, `fxSlideThunder`, `fxAir`, `fxAirActionRing`)
// ---------------------------------------------------------------------------

fn judge_tint(j: Judgment) -> [f32; 3] {
    match j {
        Judgment::JusticeCritical => [1.0, 1.0, 1.0],
        Judgment::Justice => [228.0 / 255.0, 122.0 / 255.0, 0.0],
        Judgment::Attack => [32.0 / 255.0, 189.0 / 255.0, 27.0 / 255.0],
        Judgment::Miss => [0.6, 0.6, 0.6],
    }
}

#[expect(clippy::too_many_arguments, reason = "slide sustain FX parameters")]
fn paint_slide_sustain_fx(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    is_chu: bool,
    chu_vfx: Option<&crate::chunithm_fs::ChunithmVfxPack>,
    chart: &CompiledChart,
    engine: &GameEngine,
    visible: &[usize],
    visual_time: f64,
) {
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let frame = ((engine.anim_time * 60.0) as usize) % 30;
    let col = (frame % 6) as f32;
    let row = (frame / 6) as f32;
    let u0 = col / 6.0 + 0.001;
    let u1 = (col + 1.0) / 6.0 - 0.001;
    let v0 = 1.0 - (row + 1.0) / 5.0 + 0.001;
    let v1 = 1.0 - row / 5.0 - 0.001;

    for &idx in visible {
        let note = &chart.notes[idx];
        let st = &engine.states[idx];
        // `NotesEffectTableRecord.bin` assigns `keep = 44` (`CHU_EF_Slide_Keep_v10.afb`) only to
        // Slide / SlideChain / SlideEnd; Hold / HoldEnd have `keep = 0` (no sustain keep VFX).
        if note.kind != PlayNoteKind::Slide || st.long_state != 1 {
            continue;
        }
        let Some((lane, width, _)) = note.sample_path_at(visual_time) else { continue };
        let cx = lane_center_x(lane, width) as f32;

        if is_chu {
            if let Some(sc) = chu_vfx.and_then(|v| v.hold_keep.as_ref()) {
                const KEEP_CYCLE_SEC: f32 = 40.0 / 60.0;
                let t = (engine.anim_time as f32).rem_euclid(KEEP_CYCLE_SEC);
                crate::acroarts::paint_vfx_instance_tagged(
                    fb,
                    sc,
                    [cx, 4.0, 0.0],
                    [16.0, 16.0, 16.0],
                    t,
                    [1.0, 1.0, 1.0, 0.85],
                    true,
                    None,
                    None,
                );
            }
            continue;
        }

        // Blue sustain glow ball (`fxBall.dds`, `[0.09804, 0.27059, 0.54118]`, `1024x640` footprint).
        let ball_half_x = 360.0_f32;
        let ball_half_z = 220.0_f32;
        fb.draw_quad_textured(
            [
                Vertex::new([cx - ball_half_x, 1.0, -ball_half_z], [0.0, 0.0]),
                Vertex::new([cx + ball_half_x, 1.0, -ball_half_z], [1.0, 0.0]),
                Vertex::new([cx + ball_half_x, 1.0, ball_half_z], [1.0, 1.0]),
                Vertex::new([cx - ball_half_x, 1.0, ball_half_z], [0.0, 1.0]),
            ],
            &assets.fx_ball,
            clamp,
            BlendMode::Additive,
            [0.098_04, 0.270_59, 0.541_18, 0.72],
        );

        let hw = 160.0_f32;
        let hz = 108.8_f32;
        let quad = [
            Vertex::new([cx - hw, 2.0, -hz], [u0, v0]),
            Vertex::new([cx + hw, 2.0, -hz], [u1, v0]),
            Vertex::new([cx + hw, 2.0, hz], [u1, v1]),
            Vertex::new([cx - hw, 2.0, hz], [u0, v1]),
        ];
        fb.draw_quad_textured(quad, &assets.fx_slide_thunder, clamp, BlendMode::Additive, [1.0; 4]);
    }
}

/// UMIGURI `case 6` (`179522`): HOLD/SLIDE sustain tick spawns only `fxStar` sparkles.
fn paint_hold_slide_tick_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= 24.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let st = (frames / 24.0).clamp(0.0, 1.0);
    let sa = (1.0 - st).powi(2) * 0.9;
    let spread = (f.width as f32 * 24.0).max(52.0);
    for (i, dir) in [-1.0_f32, -0.38, 0.38, 1.0].iter().enumerate() {
        let sx = cx + dir * spread * (0.35 + 0.75 * st);
        let sy = (75.0 + (i % 2) as f32 * 38.0) * (1.0 - (1.0 - st).powi(2));
        let sz = slant_j(f64::from(sy)) as f32;
        let r = 18.0 * (1.0 - 0.45 * st);
        fb.draw_quad_textured(
            [
                Vertex::new([sx - r, sy + r, sz], [0.0, 0.0]),
                Vertex::new([sx + r, sy + r, sz], [1.0, 0.0]),
                Vertex::new([sx + r, sy - r, sz], [1.0, 1.0]),
                Vertex::new([sx - r, sy - r, sz], [0.0, 1.0]),
            ],
            &assets.fx_star,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, sa],
        );
    }
}

fn air_aurora_tint(j: Judgment) -> [f32; 3] {
    match j {
        Judgment::JusticeCritical => [1.0, 1.0, 0.125],
        Judgment::Justice => [1.0, 0.55, 0.0],
        Judgment::Attack => [0.1, 0.85, 1.0],
        Judgment::Miss => [0.6, 0.6, 0.6],
    }
}

/// Behind-field VFX (`k.gc`, `179577..179706`) rendered BEFORE `fb.blit_static_field()` so the
/// opaque playfield occludes them (matching UMIGURI's WebGL stencil `NOTEQUAL 1`).
#[expect(clippy::too_many_lines, clippy::many_single_char_names, reason = "renders all 8 directional ExTAP behind-field patterns and Damage lightning bolts")]
fn paint_behind_field_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, engine: &GameEngine) {
    const PALETTE: [[f32; 3]; 5] = [
        [0.5, 0.875, 1.0],
        [1.0, 0.5, 0.875],
        [0.25, 1.0, 0.25],
        [0.0, 0.0, 1.0],
        [1.0, 0.25, 1.0],
    ];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);

    for f in &engine.flashes {
        let frames = (f.age * 60.0) as f32;
        let seed = ((f.lane_center * 100.0) as u32).wrapping_mul(0x9e37_79b9) ^ (f.width as u32);
        match f.kind {
            HitEffectKind::ExTap(dir) => {
                if frames >= 30.0 {
                    continue;
                }
                let prog = (frames / 30.0).clamp(0.0, 1.0);
                match dir {
                    Direction::Up | Direction::Down => {
                        let moving_down = dir == Direction::Down;
                        // Vertical side streaks on left (`x = -532 - v`) and right (`x = 532 + v`), 15f life in 30f.
                        for side in [-1.0_f32, 1.0] {
                            for i in 0..48_u32 {
                                let h0 = hash01(seed ^ i.wrapping_mul(0x27d4_eb2d) ^ if side < 0.0 { 1 } else { 2 });
                                let t0 = h0 * 0.5;
                                let local = (prog - t0) * 2.0;
                                if !(0.0..=1.0).contains(&local) {
                                    continue;
                                }
                                let v_off = hash01(seed ^ i.wrapping_mul(0x1656_67b1)) * 200.0;
                                let z0 = 150.0 - hash01(seed ^ i.wrapping_mul(0x9e37_79b9)) * 1920.0;
                                let x = side * (532.0 + v_off);
                                let h_len = (700.0 + 200.0 * hash01(seed ^ i)) * (1.0 - (1.0 - local).powi(2));
                                let y0 = if moving_down { 1200.0 - local * 1400.0 } else { -200.0 + local * 1400.0 };
                                let y1 = y0 + h_len;
                                let z_bot = (-100.0 / 233.0) * y0 + z0;
                                let z_top = (-100.0 / 233.0) * y1 + z0;
                                let [r, g, b] = if i < 12 { PALETTE[(i as usize) % 5] } else { [1.0, 1.0, 1.0] };
                                let a = (1.0 - (local * PI * 0.5).sin()).max(0.0) * 0.85;
                                fb.draw_quad_textured(
                                    [
                                        Vertex::new([x - 34.0, y1, z_top], [0.0, 0.0]),
                                        Vertex::new([x + 34.0, y1, z_top], [1.0, 0.0]),
                                        Vertex::new([x + 34.0, y0, z_bot], [1.0, 1.0]),
                                        Vertex::new([x - 34.0, y0, z_bot], [0.0, 1.0]),
                                    ],
                                    &assets.fx_ex_tap_bg_line,
                                    clamp,
                                    BlendMode::Additive,
                                    [r, g, b, a],
                                );
                            }
                        }
                    }
                    Direction::Center => {
                        // Radial streaks shooting inward from `r = 2200` at `z = slant_j(y) - 1280`.
                        for i in 0..80_u32 {
                            let h0 = hash01(seed ^ i.wrapping_mul(0x27d4_eb2d));
                            let t0 = h0 * 0.45;
                            let local = ((prog - t0) / 0.55).clamp(0.0, 1.0);
                            if prog < t0 || prog > t0 + 0.55 {
                                continue;
                            }
                            let ang = hash01(seed ^ i.wrapping_mul(0x85eb_ca6b)) * PI * 2.0;
                            let (sa, ca) = ang.sin_cos();
                            let r_out = 2200.0 * (1.0 - local * 0.75);
                            let r_in = (r_out - 520.0).max(120.0);
                            let x0 = ca * r_in;
                            let y0 = 260.0 + sa * r_in * 0.65;
                            let x1 = ca * r_out;
                            let y1 = 260.0 + sa * r_out * 0.65;
                            let px = -sa * 40.0;
                            let py = ca * 40.0;
                            let z0 = slant_j(f64::from(y0)) as f32 - 1280.0;
                            let z1 = slant_j(f64::from(y1)) as f32 - 1280.0;
                            let [r, g, b] = if i < 20 { PALETTE[(i as usize) % 5] } else { [1.0, 1.0, 1.0] };
                            let a = (1.0 - local.powi(2)) * 0.85;
                            fb.draw_quad_textured(
                                [
                                    Vertex::new([x1 - px, y1 - py, z1], [0.0, 0.0]),
                                    Vertex::new([x1 + px, y1 + py, z1], [1.0, 0.0]),
                                    Vertex::new([x0 + px, y0 + py, z0], [1.0, 1.0]),
                                    Vertex::new([x0 - px, y0 - py, z0], [0.0, 1.0]),
                                ],
                                &assets.fx_ex_tap_bg_line,
                                clamp,
                                BlendMode::Additive,
                                [r, g, b, a],
                            );
                        }
                    }
                    Direction::RotateLeft | Direction::RotateRight => {
                        // Rotating ring mesh (`±π * u`, `y = 190`, `z = -1400 * ease(u) - 400`, `a = 1 - u^3`).
                        let sign = if dir == Direction::RotateLeft { -1.0_f32 } else { 1.0_f32 };
                        let ease = 1.0 - (1.0 - prog).powi(3);
                        let a = (1.0 - prog.powi(3)).max(0.0) * 0.9;
                        let z_ring = -1400.0 * ease - 200.0;
                        let rot = sign * PI * prog;
                        let segs = 24_u32;
                        let rad = 980.0_f32;
                        for s in 0..segs {
                            let ang0 = rot + (s as f32 / segs as f32) * PI * 2.0;
                            let ang1 = rot + ((s + 1) as f32 / segs as f32) * PI * 2.0;
                            let x0 = ang0.cos() * rad;
                            let y0 = 190.0 + ang0.sin() * rad * 0.65;
                            let x1 = ang1.cos() * rad;
                            let y1 = 190.0 + ang1.sin() * rad * 0.65;
                            let [r, g, b] = PALETTE[(s as usize) % 5];
                            fb.draw_quad_textured(
                                [
                                    Vertex::new([x0, y0, z_ring - 160.0], [0.0, 0.0]),
                                    Vertex::new([x1, y1, z_ring - 160.0], [1.0, 0.0]),
                                    Vertex::new([x1, y1, z_ring + 160.0], [1.0, 1.0]),
                                    Vertex::new([x0, y0, z_ring + 160.0], [0.0, 1.0]),
                                ],
                                &assets.fx_ex_tap_bg_line,
                                clamp,
                                BlendMode::Additive,
                                [r, g, b, a],
                            );
                        }
                    }
                    _ => {
                        // `InOut` / `OutIn` / `Left` / `Right`: horizontal side streaks (20f life in 30f, `h = 90`).
                        let inward = matches!(dir, Direction::OutIn);
                        let only_left = dir == Direction::Left;
                        let only_right = dir == Direction::Right;
                        for side in [-1.0_f32, 1.0] {
                            if (only_left && side > 0.0) || (only_right && side < 0.0) {
                                continue;
                            }
                            for i in 0..40_u32 {
                                let h0 = hash01(seed ^ i.wrapping_mul(0x27d4_eb2d) ^ if side < 0.0 { 3 } else { 4 });
                                let t0 = h0 * 0.34;
                                let local = (prog - t0) / 0.66;
                                if !(0.0..=1.0).contains(&local) {
                                    continue;
                                }
                                let y = 40.0 + hash01(seed ^ i.wrapping_mul(0x1656_67b1)) * 780.0;
                                let z = -200.0 - hash01(seed ^ i.wrapping_mul(0x9e37_79b9)) * 1600.0;
                                let len = (1800.0 + 600.0 * hash01(seed ^ i)) * (1.0 - (1.0 - local).powi(2));
                                let x_start = if inward {
                                    side * (2000.0 - local * 1500.0)
                                } else {
                                    side * (520.0 + local * 900.0)
                                };
                                let x_end = x_start + side * len * if inward { -0.45 } else { 0.45 };
                                let [r, g, b] = if i < 10 { PALETTE[(i as usize) % 5] } else { [1.0, 1.0, 1.0] };
                                let a = (1.0 - local.powi(2)) * 0.85;
                                fb.draw_quad_textured(
                                    [
                                        Vertex::new([x_start, y + 45.0, z], [0.0, 0.0]),
                                        Vertex::new([x_end, y + 45.0, z], [0.0, 1.0]),
                                        Vertex::new([x_end, y - 45.0, z], [1.0, 1.0]),
                                        Vertex::new([x_start, y - 45.0, z], [1.0, 0.0]),
                                    ],
                                    &assets.fx_ex_tap_bg_line,
                                    clamp,
                                    BlendMode::Additive,
                                    [r, g, b, a],
                                );
                            }
                        }
                    }
                }
            }
            HitEffectKind::Damage => {
                // `k.gc(Rn)`: 5x1 behind-field `fxDamage.dds` radial lightning bolts + 3600x3200 pink `fxBall` (15f).
                if frames >= 15.0 {
                    continue;
                }
                let t = (frames / 15.0).clamp(0.0, 1.0);
                let a = (1.0 - t.powi(2)).max(0.0);
                fb.draw_quad_textured(
                    [
                        Vertex::new([-1800.0, 1600.0, -1280.0], [0.0, 0.0]),
                        Vertex::new([1800.0, 1600.0, -1280.0], [1.0, 0.0]),
                        Vertex::new([1800.0, -1600.0, -1280.0], [1.0, 1.0]),
                        Vertex::new([-1800.0, -1600.0, -1280.0], [0.0, 1.0]),
                    ],
                    &assets.fx_ball,
                    clamp,
                    BlendMode::Additive,
                    [1.0, 0.12, 0.45, a * 0.65],
                );
                let f_idx = frames as u32;
                for b_i in 0..2_u32 {
                    let cell = ((f_idx + b_i * 2) % 5) as f32;
                    let u0 = cell / 5.0 + 0.002;
                    let u1 = (cell + 1.0) / 5.0 - 0.002;
                    let ang = hash01(seed ^ f_idx.wrapping_mul(0x27d4_eb2d) ^ b_i) * PI * 2.0;
                    let (sa, ca) = ang.sin_cos();
                    let r_out = 1600.0_f32;
                    let x1 = ca * r_out;
                    let y1 = 260.0 + sa * r_out * 0.7;
                    let px = -sa * 90.0;
                    let py = ca * 90.0;
                    let z0 = slant_j(260.0) as f32 - 1280.0;
                    let z1 = slant_j(f64::from(y1)) as f32 - 1280.0;
                    fb.draw_quad_textured(
                        [
                            Vertex::new([x1 - px, y1 - py, z1], [u0, 0.0]),
                            Vertex::new([x1 + px, y1 + py, z1], [u1, 0.0]),
                            Vertex::new([px, 260.0 + py, z0], [u1, 1.0]),
                            Vertex::new([-px, 260.0 - py, z0], [u0, 1.0]),
                        ],
                        &assets.fx_damage,
                        clamp,
                        BlendMode::Additive,
                        [1.0, 0.45, 0.75, a],
                    );
                }
            }
            _ => {}
        }
    }
}

#[expect(clippy::too_many_lines, reason = "renders all 6 layered UMIGURI TAP hit effect quads")]
fn paint_tap_hit_fx(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    f: &HitFlash,
    cx: f32,
    frames: f32,
    include_stars: bool,
) {
    if frames >= 30.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let t = (frames / 30.0).clamp(0.0, 1.0);
    let ease_out = 1.0 - (1.0 - t).powi(3);

    // `fxTapBg` (352x160 on XZ).
    let bg_a = if frames < 4.0 { frames / 4.0 } else { (1.0 - (frames - 4.0) / 26.0).max(0.0) };
    let bg_half_x = 176.0 * 1.25 * ease_out;
    let bg_half_z = 80.0 * 0.875 * ease_out;
    fb.draw_quad_textured(
        [
            Vertex::new([cx - bg_half_x, 1.0, -bg_half_z], [0.0, 0.0]),
            Vertex::new([cx + bg_half_x, 1.0, -bg_half_z], [1.0, 0.0]),
            Vertex::new([cx + bg_half_x, 1.0, bg_half_z], [1.0, 1.0]),
            Vertex::new([cx - bg_half_x, 1.0, bg_half_z], [0.0, 1.0]),
        ],
        &assets.fx_tap_bg,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, bg_a],
    );

    // `fxTapWave` (judge-tinted expanding ring on XZ).
    if frames < 26.0 {
        let wt = (frames / 26.0).clamp(0.0, 1.0);
        let s = 0.6 * (1.0 - (1.0 - wt).powi(2)) + 0.5;
        let wa = if wt < 0.4 { 1.0 } else { (1.0 - ((wt - 0.4) / 0.6).powi(2)).max(0.0) };
        let hw = 176.0 * 0.55 * s;
        let hz = 80.0 * 0.80 * s;
        fb.draw_quad_textured(
            [
                Vertex::new([cx - hw, 4.0, -hz], [0.0, 0.0]),
                Vertex::new([cx + hw, 4.0, -hz], [1.0, 0.0]),
                Vertex::new([cx + hw, 4.0, hz], [1.0, 1.0]),
                Vertex::new([cx - hw, 4.0, hz], [0.0, 1.0]),
            ],
            &assets.fx_tap_wave,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, wa],
        );
    }

    // `fxTapRing` (26f rotating inner ring `rotate(120° * t)` on XZ).
    if frames < 26.0 {
        let rt = (frames / 26.0).clamp(0.0, 1.0);
        let rad = 95.0 * (0.45 + 0.75 * (1.0 - (1.0 - rt).powi(2)));
        let ra = (1.0 - rt.powi(2)).max(0.0) * 0.85;
        let ang = rt * (120.0_f32.to_radians());
        let (sa, ca) = ang.sin_cos();
        let rot = |dx: f32, dz: f32| -> [f32; 3] { [cx + dx * ca - dz * sa, 3.0, (dx * sa + dz * ca) * 0.6] };
        fb.draw_quad_textured(
            [
                Vertex::new(rot(-rad, -rad), [0.0, 0.0]),
                Vertex::new(rot(rad, -rad), [1.0, 0.0]),
                Vertex::new(rot(rad, rad), [1.0, 1.0]),
                Vertex::new(rot(-rad, rad), [0.0, 1.0]),
            ],
            &assets.fx_tap_ring,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, ra],
        );
    }

    // `fxTapCore` (bright center burst).
    let core_a = if t < 0.4 { 1.0 } else { (1.0 - ((t - 0.4) / 0.6).powi(2)).max(0.0) };
    let core_half_x = 176.0 * 0.875;
    let core_half_z = 80.0 * 1.25;
    fb.draw_quad_textured(
        [
            Vertex::new([cx - core_half_x, 2.0, -core_half_z], [0.0, 0.0]),
            Vertex::new([cx + core_half_x, 2.0, -core_half_z], [1.0, 0.0]),
            Vertex::new([cx + core_half_x, 2.0, core_half_z], [1.0, 1.0]),
            Vertex::new([cx - core_half_x, 2.0, core_half_z], [0.0, 1.0]),
        ],
        &assets.fx_tap_core,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, core_a],
    );

    // `fxTapGlowing` (vertical tilted 260x280 flash for first 12 frames; uncompressed DDS -> V-flipped).
    if frames < 12.0 {
        let gt = (frames / 12.0).clamp(0.0, 1.0);
        let gs = 1.0 - (1.0 - (frames / 4.0).min(1.0)).powi(3);
        let ga = (1.0 - gt.powi(3)).max(0.0);
        let hw = 130.0 * gs;
        let h_y = 280.0 * gs;
        let z_top = -100.0 / AIR_BASE_Y as f32 * h_y;
        fb.draw_quad_textured(
            [
                Vertex::new([cx - hw, h_y, z_top], [0.0, 1.0]),
                Vertex::new([cx + hw, h_y, z_top], [1.0, 1.0]),
                Vertex::new([cx + hw, 0.0, 0.0], [1.0, 0.0]),
                Vertex::new([cx - hw, 0.0, 0.0], [0.0, 0.0]),
            ],
            &assets.fx_tap_glowing,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, ga],
        );
    }

    // Rising `fxStar` sparkles (30f, skipped for ExTAP `k.vc(2)`).
    if include_stars {
        let st = (frames / 30.0).clamp(0.0, 1.0);
        let sa = (1.0 - st).powi(2) * 0.9;
        let spread = (f.width as f32 * 24.0).max(52.0);
        for i in 0..8_u32 {
            let dir = (i as f32 / 3.5) - 1.0;
            let sx = cx + dir * spread * (0.35 + 0.85 * st);
            let sy = (65.0 + (i % 3) as f32 * 34.0) * (1.0 - (1.0 - st).powi(2));
            let sz = slant_j(f64::from(sy)) as f32;
            let r = match i % 3 {
                0 => 10.0,
                1 => 15.0,
                _ => 22.0,
            } * (1.0 - 0.4 * st);
            fb.draw_quad_textured(
                [
                    Vertex::new([sx - r, sy + r, sz], [0.0, 0.0]),
                    Vertex::new([sx + r, sy + r, sz], [1.0, 0.0]),
                    Vertex::new([sx + r, sy - r, sz], [1.0, 1.0]),
                    Vertex::new([sx - r, sy - r, sz], [0.0, 1.0]),
                ],
                &assets.fx_star,
                clamp,
                BlendMode::Additive,
                [jr, jg, jb, sa],
            );
        }
    }
}

fn paint_extap_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= 30.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let seed = ((f.lane_center * 100.0) as u32).wrapping_mul(0x9e37_79b9) ^ (f.width as u32);

    // 1. Pink `fxBall` burst (`g < 15`, fixed 512x384, `[0.71765, 0.10588, 0.56078]`).
    // 2. `fxExTapFront` Central Pillar (`g < 15`, `w = lerp(60, 140, g/15)`, `h = 700`, `z_top = O(700) = -300.4`).
    if frames < 15.0 {
        let t = (frames / 15.0).clamp(0.0, 1.0);
        let ba = if frames < 3.0 { frames / 3.0 } else { (1.0 - (frames - 3.0) / 12.0).max(0.0) };
        fb.draw_quad_textured(
            [
                Vertex::new([cx - 256.0, 3.0, -192.0], [0.0, 0.0]),
                Vertex::new([cx + 256.0, 3.0, -192.0], [1.0, 0.0]),
                Vertex::new([cx + 256.0, 3.0, 192.0], [1.0, 1.0]),
                Vertex::new([cx - 256.0, 3.0, 192.0], [0.0, 1.0]),
            ],
            &assets.fx_ball,
            clamp,
            BlendMode::Additive,
            [0.717_65, 0.105_88, 0.560_78, ba],
        );

        let p_hw = f32::midpoint(60.0, 80.0 * t);
        let p_h = 700.0_f32;
        let z_top = (-100.0 / 233.0) * p_h;
        let pa = (1.0 - ((1.0 - t) * PI * 0.5).cos()).clamp(0.0, 1.0);
        fb.draw_quad_textured(
            [
                Vertex::new([cx - p_hw, p_h, z_top], [0.0, 0.0]),
                Vertex::new([cx + p_hw, p_h, z_top], [0.5, 0.0]),
                Vertex::new([cx + p_hw, 0.0, 0.0], [0.5, 1.0]),
                Vertex::new([cx - p_hw, 0.0, 0.0], [0.0, 1.0]),
            ],
            &assets.fx_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, pa],
        );
    }

    // 3. 45 rising thin lines (`fxExTapFront`, `g < 30`, `u = [0.9375..1.0], v = [0..1]`).
    let prog = (frames / 30.0).clamp(0.0, 1.0);
    for i in 0..45_u32 {
        let t0 = hash01(seed ^ i.wrapping_mul(0x27d4_eb2d)) * 0.5;
        let local = (prog - t0) * 2.0;
        if !(0.0..=1.0).contains(&local) {
            continue;
        }
        let x = cx + (hash01(seed ^ i.wrapping_mul(0x1656_67b1)) * 140.0 - 70.0);
        let sy = hash01(seed ^ i.wrapping_mul(0x85eb_ca6b)) * 60.0;
        let y0 = sy + local * 800.0;
        let y1 = y0 + 350.0;
        let z0 = (-100.0 / 233.0) * y0;
        let z1 = (-100.0 / 233.0) * y1;
        let a = (1.0 - (local * PI * 0.5).sin()).max(0.0);
        fb.draw_quad_textured(
            [
                Vertex::new([x - 3.5, y1, z1], [0.9375, 0.0]),
                Vertex::new([x + 3.5, y1, z1], [1.0, 0.0]),
                Vertex::new([x + 3.5, y0, z0], [1.0, 1.0]),
                Vertex::new([x - 3.5, y0, z0], [0.9375, 1.0]),
            ],
            &assets.fx_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, a],
        );
    }

    // 4. Full Tap burst `G(g, d)` WITHOUT `fxStar`.
    paint_tap_hit_fx(fb, assets, f, cx, frames, false);

    // 5. 8 floating hollow-circle particles (`fxExTapFront`, `g < 30`, `u = [0.625..0.75], v = [0.875..1.0]`).
    let ca = 0.1875 * (1.0 - prog.powi(3)).max(0.0);
    for i in 0..8_u32 {
        let x = cx + (hash01(seed ^ i.wrapping_mul(0x517c_c1b7)) * 80.0 - 40.0);
        let y = 30.0 + hash01(seed ^ i.wrapping_mul(0x243f_6a88)) * 480.0 + 20.0 * prog;
        let z = slant_j(f64::from(y)) as f32 + 8.0;
        fb.draw_quad_textured(
            [
                Vertex::new([x - 16.0, y + 16.0, z], [0.625, 0.875]),
                Vertex::new([x + 16.0, y + 16.0, z], [0.75, 0.875]),
                Vertex::new([x + 16.0, y - 16.0, z], [0.75, 1.0]),
                Vertex::new([x - 16.0, y - 16.0, z], [0.625, 1.0]),
            ],
            &assets.fx_ex_tap_front,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, ca],
        );
    }
}

/// UMIGURI's flick-FX slant (`O(y) = -100/233 * y`), steeper than [`slant_j`].
fn slant_o(y: f32) -> f32 {
    (-100.0 / 233.0) * y
}

/// Draws a UMIGURI-ordered quad (`v0` TL, `v1` TR, `v2` BL, `v3` BR; triangles `0,1,2` / `2,1,3`).
fn draw_js_quad(fb: &mut Framebuffer, tex: &'static GpuTexture, q: [Vertex; 4], tint: [f32; 4]) {
    fb.draw_quad_textured(
        [q[0], q[1], q[3], q[2]],
        tex,
        (WrapMode::Clamp, WrapMode::Clamp),
        BlendMode::Additive,
        tint,
    );
}

/// One `fxStar` particle of UMIGURI's flick burst.
#[derive(Clone, Copy)]
struct FlickStar {
    begin: f32,
    x: f32,
    y: f32,
    speed: f32,
}

/// Exact port of UMIGURI's FLICK hit effect (effect kinds 3 = left, 4 = right; 60 frames).
///
/// UVs are converted with `v = 1 - v_js` because `dds.rs` keeps rows in file order.
#[expect(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::similar_names,
    reason = "transcribes UMIGURI's 5-batch FLICK hit effect verbatim, keeping its variable names"
)]
fn paint_flick_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32, left: bool) {
    let g = frames;
    if !(0.0..60.0).contains(&g) {
        return;
    }
    let d = cx;
    let dir = if left { -1.0_f32 } else { 1.0_f32 };
    let u: [f32; 4] = std::array::from_fn(|i| d + dir * (-60.0 + 40.0 * i as f32));
    let white = |a: f32| [1.0, 1.0, 1.0, a];
    let flick = &assets.fx_flick;

    // Seeded particle table (UMIGURI rolls `Math.random()` once when the effect spawns).
    let mut seed = ((f.lane_center * 100.0) as u32).wrapping_mul(0x9e37_79b9)
        ^ (f.width as u32).wrapping_mul(0x85eb_ca6b);
    let mut rnd = || {
        seed = seed.wrapping_add(0x6d2b_79f5);
        hash01(seed)
    };
    let mut stars = [FlickStar { begin: 0.0, x: 0.0, y: 0.0, speed: 0.0 }; 60];
    let mut si = 0usize;
    for i in 0..4 {
        let n = (2 * (3 * (3 - i) + 9)) as f32;
        for _ in 0..12 {
            let begin = n + (12.0 * rnd()).floor();
            let x = u[i as usize] + rnd() * 80.0 - 40.0;
            let y = 12.0 * rnd();
            let speed = 0.5 * rnd() + 0.5;
            stars[si] = FlickStar { begin, x, y, speed };
            si += 1;
        }
    }
    for _ in 0..12 {
        let begin = 18.0 + (12.0 * rnd()).floor();
        let x = u[0] + rnd() * 40.0 - 20.0;
        let y = 12.0 * rnd();
        let speed = 0.5 * rnd() + 1.0;
        stars[si] = FlickStar { begin, x, y, speed };
        si += 1;
    }

    // Batch 1: `fxFlick` pillars (`v_js 0..0.2421875`), front sweep and horizontal streaks.
    let mut e = 0.0_f32;
    for (t, &x) in u.iter().enumerate() {
        let n = 3.0 * t as f32;
        if g < n || g >= n + 30.0 {
            continue;
        }
        e = (g - n) / 30.0;
        let i = 160.0 - 40.0 * e.powi(5);
        let a = slant_o(i);
        draw_js_quad(
            fb,
            flick,
            [
                Vertex::new([x - 40.0, i, a], [1.0, 0.757_812_5]),
                Vertex::new([x + 40.0, i, a], [0.0, 0.757_812_5]),
                Vertex::new([x - 40.0, 0.0, 0.0], [1.0, 1.0]),
                Vertex::new([x + 40.0, 0.0, 0.0], [0.0, 1.0]),
            ],
            white(1.0 - e),
        );
    }
    if g < 30.0 {
        let mut i = 50.0_f32;
        let mut a = slant_o(i);
        let l = (1.0 - (g / 25.0).powi(5)).max(0.0);
        let mut s = u[0];
        let streak = |fb: &mut Framebuffer, i: f32, a: f32, s: f32, color: [f32; 4]| {
            let o = 0.125 * (s - u[0]).abs();
            let (x0, x1) = if left {
                (s - 90.0, u[0] + 90.0 + o)
            } else {
                (u[0] - 90.0 - o, s + 90.0)
            };
            draw_js_quad(
                fb,
                flick,
                [
                    Vertex::with_color([x0, i, a], [0.0, 0.507_812_5], color),
                    Vertex::with_color([x1, i, a], [1.0, 0.507_812_5], color),
                    Vertex::with_color([x0, -i, -a], [0.0, 0.75], color),
                    Vertex::with_color([x1, -i, -a], [1.0, 0.75], color),
                ],
                [1.0; 4],
            );
        };
        for pass in 0..2 {
            // Front sweep (`v_js 0.7421875..1`); the second pass mirrors it below the judge line
            // using the `i`/`a` left over from the streak loop, as UMIGURI does.
            let (top_y, top_z) = if pass == 0 {
                (i, a)
            } else {
                (-0.5 * i, -0.5 * a)
            };
            let k = (g / 15.0).min(1.0);
            let (xs, us) = if left {
                let s = (u[0] - 10.0) + ((u[3] - 40.0) - (u[0] - 10.0)) * k;
                ([s + 30.0, u[0] + 30.0, s, u[0]], [0.0, 1.0])
            } else {
                let s = (u[0] + 10.0) + ((u[3] + 40.0) - (u[0] + 10.0)) * k;
                ([u[0] - 30.0, s - 30.0, u[0], s], [1.0, 0.0])
            };
            draw_js_quad(
                fb,
                flick,
                [
                    Vertex::with_color([xs[0], top_y, top_z], [us[0], 0.257_812_5], white(0.0)),
                    Vertex::with_color([xs[1], top_y, top_z], [us[1], 0.257_812_5], white(0.0)),
                    Vertex::with_color([xs[2], 0.0, 0.0], [us[0], 0.0], white(l)),
                    Vertex::with_color([xs[3], 0.0, 0.0], [us[1], 0.0], white(l)),
                ],
                [1.0; 4],
            );
            // Horizontal streaks (`v_js 0.25..0.4921875`) at +-40 and +-80.
            for k in 0..2 {
                i = 40.0 + 40.0 * k as f32;
                a = slant_o(i);
                s = u[0] + (u[3] - u[0]) * e.min(1.0);
                streak(fb, i, a, s, white(0.5 * l));
            }
        }
        // Blue outer streak at +-110.
        let l2 = if e <= 0.75 {
            0.75
        } else {
            0.75 * (1.0 - (e - 0.75) / 0.25)
        };
        streak(fb, 110.0, slant_o(110.0), s, [0.0, 0.0, 1.0, l2]);
    }

    // Batch 2: `fxTapWave` rings, 4 per pillar.
    for (pi, &x) in u.iter().enumerate() {
        let n = 3.0 * pi as f32;
        for t in 0..4 {
            let e = ((g - n - 4.0 * t as f32) / 30.0).clamp(0.0, 1.0);
            if e <= 0.0 || e >= 1.0 {
                continue;
            }
            let o = 1.5 * (1.0 - (1.0 - e).powi(3));
            let l = (1.0 - e).powi(2);
            let r = 45.0 * o;
            draw_js_quad(
                fb,
                &assets.fx_tap_wave,
                [
                    Vertex::new([x - r, 1.0, -r], [0.0, 1.0]),
                    Vertex::new([x + r, 1.0, -r], [1.0, 1.0]),
                    Vertex::new([x - r, 1.0, r], [0.0, 0.0]),
                    Vertex::new([x + r, 1.0, r], [1.0, 0.0]),
                ],
                white((2.0 * l).min(1.0)),
            );
        }
    }

    // Batch 3: `fxTapBg` floor glow.
    if g < 30.0 {
        let k = 1.0 - (1.0 - g / 30.0).powi(3);
        let hx = 176.0 * 1.25 * k;
        let hz = 80.0 * 0.875 * k;
        let op = if g < 4.0 {
            g / 4.0
        } else {
            (1.0 - (g - 4.0) / 26.0).max(0.0)
        };
        draw_js_quad(
            fb,
            &assets.fx_tap_bg,
            [
                Vertex::new([d - hx, 1.0, -hz], [0.0, 1.0]),
                Vertex::new([d + hx, 1.0, -hz], [1.0, 1.0]),
                Vertex::new([d - hx, 1.0, hz], [0.0, 0.0]),
                Vertex::new([d + hx, 1.0, hz], [1.0, 0.0]),
            ],
            white(op),
        );
    }

    // Batch 4: `fxTapGlowing` fan.
    if g < 15.0 {
        let op = (std::f32::consts::FRAC_PI_2 * (g / 15.0)).cos();
        let top_z = slant_o(280.0);
        draw_js_quad(
            fb,
            &assets.fx_tap_glowing,
            [
                Vertex::new([d - 130.0, 280.0, top_z], [0.0, 0.0]),
                Vertex::new([d + 130.0, 280.0, top_z], [1.0, 0.0]),
                Vertex::new([d - 130.0, 0.0, 0.0], [0.0, 1.0]),
                Vertex::new([d + 130.0, 0.0, 0.0], [1.0, 1.0]),
            ],
            white(op),
        );
    }

    // Batch 5: falling cyan `fxStar` particles.
    for p in &stars {
        if g < p.begin || g >= p.begin + 30.0 {
            continue;
        }
        let e = (g - p.begin) / 30.0;
        let y = -80.0 * e * p.speed + 30.0 - p.y;
        let (y_top, y_bot) = (10.0 + y, y - 10.0);
        let (z_top, z_bot) = (
            slant_j(f64::from(y_top)) as f32,
            slant_j(f64::from(y_bot)) as f32,
        );
        draw_js_quad(
            fb,
            &assets.fx_star,
            [
                Vertex::new([p.x - 10.0, y_top, z_top], [0.0, 0.0]),
                Vertex::new([p.x + 10.0, y_top, z_top], [1.0, 0.0]),
                Vertex::new([p.x - 10.0, y_bot, z_bot], [0.0, 1.0]),
                Vertex::new([p.x + 10.0, y_bot, z_bot], [1.0, 1.0]),
            ],
            [0.25, 0.75, 1.0, 0.75 * (1.0 - e.powi(3))],
        );
    }
}

#[expect(clippy::too_many_lines, reason = "renders UMIGURI Air Up/Down hit VFX using horizontal 4-cell fxAir.dds and tiled fxAirAurora.dds")]
fn paint_air_arrow_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, flash: &HitFlash, cx: f32, frames: f32, down: bool) {
    if frames >= 30.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [cr, cg, cb] = air_aurora_tint(flash.judgment);
    let i_prog = (frames / 30.0).clamp(0.0, 1.0);
    let d_fade = (1.0 - (((i_prog / 0.6 - 0.375).clamp(0.0, 1.0)) * PI * 0.5).sin()).max(0.0);
    let w_lanes = flash.width.clamp(1.0, 16.0) as f32;
    let hw = 64.0 * w_lanes * 0.95 * 0.5;
    let seed = ((flash.lane_center * 100.0) as u32).wrapping_mul(0x9e37_79b9);

    // 1. Tiled `fxAirAurora.dds` modulated with `fxAirAuroraColor.dds` horizontal gradient (`(Repeat, Clamp)`).
    let sample_aurora_grad = |u: f32| -> [f32; 3] {
        let px = assets.fx_air_aurora_color.cpu().sample(u, 0.5, WrapMode::Clamp, WrapMode::Clamp);
        [
            cr * (0.45 + 0.55 * f32::from(px[0]) / 255.0),
            cg * (0.45 + 0.55 * f32::from(px[1]) / 255.0),
            cb * (0.45 + 0.55 * f32::from(px[2]) / 255.0),
        ]
    };
    let n_h = if down {
        466.0 * (1.0 - (1.0 - i_prog).powi(2))
    } else {
        233.0 * 1.6 * (1.0 - (1.0 - i_prog).powi(3))
    };
    let y_bot = -0.375 * n_h;
    let y_top = n_h;
    let z_bot = (-100.0 / 233.0) * y_bot;
    let z_top = (-100.0 / 233.0) * y_top;
    let u_scroll = 0.25 * i_prog;
    let aur_l = sample_aurora_grad(0.15);
    let aur_r = sample_aurora_grad(0.85);
    let aur_a = 0.45 * d_fade;
    fb.draw_quad_textured(
        [
            Vertex::with_color([cx - hw, y_top, z_top], [u_scroll, 1.0], [aur_l[0], aur_l[1], aur_l[2], aur_a]),
            Vertex::with_color([cx + hw, y_top, z_top], [w_lanes * 0.25 + u_scroll, 1.0], [aur_r[0], aur_r[1], aur_r[2], aur_a]),
            Vertex::with_color([cx + hw, y_bot, z_bot], [w_lanes * 0.25 + u_scroll, 0.0], [aur_r[0], aur_r[1], aur_r[2], aur_a]),
            Vertex::with_color([cx - hw, y_bot, z_bot], [u_scroll, 0.0], [aur_l[0], aur_l[1], aur_l[2], aur_a]),
        ],
        &assets.fx_air_aurora,
        (WrapMode::Repeat, WrapMode::Clamp),
        BlendMode::Additive,
        [1.0; 4],
    );

    // 2. Air Down (`case 8`, `i_prog >= 0.125`) Slam Wave — `fxAir.dds` Cell 0 (`u = [0.0..0.248046875]`).
    if down && i_prog >= 0.125 {
        let slam_y = (1.0 - (4.0 * i_prog).min(1.0).powi(4)) * 291.25 - 0.1875 * 291.25;
        let k = (i_prog - 0.125) / 0.875;
        let slam_a = if k < 0.125 {
            0.625 * ((k / 0.125) * PI * 0.5).sin()
        } else {
            0.625 * (1.0 - (((k - 0.125) / 0.25).clamp(0.0, 1.0) * PI * 0.5).sin())
        };
        if slam_a > 0.005 {
            let z_s0 = (-100.0 / 233.0) * slam_y;
            let z_s1 = (-100.0 / 233.0) * 291.25;
            fb.draw_quad_textured(
                [
                    Vertex::new([cx - hw, 291.25, z_s1], [0.0, 1.0]),
                    Vertex::new([cx + hw, 291.25, z_s1], [0.248_046_88, 1.0]),
                    Vertex::new([cx + hw, slam_y, z_s0], [0.248_046_88, 0.0]),
                    Vertex::new([cx - hw, slam_y, z_s0], [0.0, 0.0]),
                ],
                &assets.fx_air,
                clamp,
                BlendMode::Additive,
                [cr, cg, cb, slam_a],
            );
        }
    }

    // 3. Vertical Streaks — `fxAir.dds` Cell 2 (`u = [0.501953125..0.748046875]`), streak color `_`.
    let streak_count = (w_lanes as u32 * 4).clamp(12, 32);
    let e_fade = (1.0 - i_prog.powi(2)).max(0.0);
    for idx in 0..streak_count {
        let h0 = hash01(seed ^ idx.wrapping_mul(0x27d4_eb2d));
        let h1 = hash01(seed ^ idx.wrapping_mul(0x1656_67b1));
        let ox = cx + (h0 * 2.0 - 1.0) * hw;
        let sc = sample_aurora_grad(h0);
        let y_prog = if down { 1.0 - (1.0 - i_prog).powi(2) } else { 1.0 - (1.0 - i_prog).powi(3) };
        let y0 = if down { 360.0 * (1.0 - y_prog) + h1 * 80.0 } else { 30.0 + y_prog * 280.0 + h1 * 60.0 };
        let y1 = y0 + 95.0 + h1 * 70.0;
        let sw = 6.0 + w_lanes * 0.6;
        let z0 = (-100.0 / 233.0) * y0;
        let z1 = (-100.0 / 233.0) * y1;
        let top_a = if down { 0.25 * e_fade } else { 0.85 * e_fade };
        let bot_a = if down { 1.0 * e_fade } else { 0.85 * e_fade };
        fb.draw_quad_textured(
            [
                Vertex::with_color([ox - sw, y1, z1], [0.501_953_1, 1.0], [sc[0], sc[1], sc[2], top_a]),
                Vertex::with_color([ox + sw, y1, z1], [0.748_046_9, 1.0], [sc[0], sc[1], sc[2], top_a]),
                Vertex::with_color([ox + sw, y0, z0], [0.748_046_9, 0.0], [sc[0], sc[1], sc[2], bot_a]),
                Vertex::with_color([ox - sw, y0, z0], [0.501_953_1, 0.0], [sc[0], sc[1], sc[2], bot_a]),
            ],
            &assets.fx_air,
            clamp,
            BlendMode::Additive,
            [1.0; 4],
        );
    }

    // 4. Radial Orbs — `fxAir.dds` Cell 1 (`u = [0.251953125..0.498046875]`), `8 * clamp(w, 3, 14)` randomized orbs
    // with separate softer orb color `f` modulated by `fxAirAuroraColor`.
    let orb_count = 8 * (w_lanes.round() as u32).clamp(3, 14);
    let orb_max_y = 466.0 * (1.0 - (1.0 - i_prog).powi(2)) * 0.468_75;
    let orb_tint = [
        (cr * 0.75 + 0.25).min(1.0),
        (cg * 0.82 + 0.18).min(1.0),
        (cb * 0.90 + 0.10).min(1.0),
    ];
    for idx in 0..orb_count {
        let h0 = hash01(seed ^ idx.wrapping_mul(0x85eb_ca6b));
        let h1 = hash01(seed ^ idx.wrapping_mul(0xc2b2_ae35));
        let h2 = hash01(seed ^ idx.wrapping_mul(0x27d4_eb2f));
        let ox = cx + (h0 * 2.0 - 1.0) * hw * 0.95;
        let py = (0.12 + 0.88 * h1) * orb_max_y;
        let pz = (-100.0 / 233.0) * py;
        let r_x = 18.0 + h2 * 22.0;
        let r_y = r_x * 1.15;
        let oc = sample_aurora_grad(h0);
        fb.draw_quad_textured(
            [
                Vertex::new([ox - r_x, py + r_y, pz], [0.251_953_12, 1.0]),
                Vertex::new([ox + r_x, py + r_y, pz], [0.498_046_88, 1.0]),
                Vertex::new([ox + r_x, py - r_y, pz], [0.498_046_88, 0.0]),
                Vertex::new([ox - r_x, py - r_y, pz], [0.251_953_12, 0.0]),
            ],
            &assets.fx_air,
            clamp,
            BlendMode::Additive,
            [orb_tint[0] * oc[0], orb_tint[1] * oc[1], orb_tint[2] * oc[2], 0.32 * d_fade],
        );
    }

    // 5. Sparkle Stars (`i_prog < 0.75 && frames > 1`) — `fxAir.dds` Cell 3 (`u = [0.751953125..1.0]`).
    if i_prog < 0.75 && frames > 1.0 {
        let star_a = (1.0 - ((i_prog / 0.75) * PI * 0.5).sin()).max(0.0);
        let star_count = (w_lanes as u32 * 2).clamp(4, 16);
        for idx in 0..star_count {
            let h0 = hash01(seed ^ idx.wrapping_mul(0x517c_c1b7));
            let h1 = hash01(seed ^ idx.wrapping_mul(0x243f_6a88));
            let ox = cx + (h0 * 2.0 - 1.0) * hw;
            let py = 40.0 + h1 * 280.0 + (if down { -60.0 } else { 60.0 }) * i_prog;
            let pz = (-100.0 / 233.0) * py;
            fb.draw_quad_textured(
                [
                    Vertex::new([ox - 24.0, py + 28.0, pz], [0.751_953_1, 1.0]),
                    Vertex::new([ox + 24.0, py + 28.0, pz], [1.0, 1.0]),
                    Vertex::new([ox + 24.0, py - 28.0, pz], [1.0, 0.0]),
                    Vertex::new([ox - 24.0, py - 28.0, pz], [0.751_953_1, 0.0]),
                ],
                &assets.fx_air,
                clamp,
                BlendMode::Additive,
                [cr, cg, cb, star_a],
            );
        }
    }
}

fn paint_air_action_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32, is_end: bool, z_span: f64) {
    if frames >= 60.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let y = air_height_to_y(if f.height == 0 { 80 } else { f.height }) as f32;
    let z = slant_j(f64::from(y)) as f32;
    let seed = ((f.lane_center * 100.0) as u32).wrapping_mul(0x9e37_79b9);

    // Expanding pure white `fxAirActionRing` + green `fxBall` (`[0.10588, 1.0, 0.13725]`).
    if frames < 30.0 {
        let t = (frames / 30.0).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - t).powi(3);
        let r_x = (f.width as f32 * 40.0).max(96.0) * ease;
        let r_z = 100.0 * ease;
        let alpha = if frames < 6.0 { 0.9 * (frames / 5.0).min(1.0) } else { 0.9 * (1.0 - (frames - 6.0) / 24.0).powi(2) };
        fb.draw_quad_textured(
            [
                Vertex::new([cx - r_x, y, z - r_z], [0.0, 0.0]),
                Vertex::new([cx + r_x, y, z - r_z], [1.0, 0.0]),
                Vertex::new([cx + r_x, y, z + r_z], [1.0, 1.0]),
                Vertex::new([cx - r_x, y, z + r_z], [0.0, 1.0]),
            ],
            &assets.fx_air_action_ring,
            clamp,
            BlendMode::Additive,
            [1.0, 1.0, 1.0, alpha],
        );
        let br = 120.0 * (0.5 + 0.65 * ease);
        fb.draw_quad_textured(
            [
                Vertex::new([cx - br, y, z - br * 0.7], [0.0, 0.0]),
                Vertex::new([cx + br, y, z - br * 0.7], [1.0, 0.0]),
                Vertex::new([cx + br, y, z + br * 0.7], [1.0, 1.0]),
                Vertex::new([cx - br, y, z + br * 0.7], [0.0, 1.0]),
            ],
            &assets.fx_ball,
            clamp,
            BlendMode::Additive,
            [0.105_88, 1.0, 0.137_25, alpha * 0.72],
        );
    }

    // `fxAirActionFeedback` beam shooting down track (Normal/Alpha blend, 128x1000, full 60f).
    let ft = (frames / 60.0).clamp(0.0, 1.0);
    let fb_z = z - ft * z_span as f32;
    let fb_a = (1.0 - ft).powi(2) * 0.85;
    fb.draw_quad_textured(
        [
            Vertex::new([cx - 64.0, y, fb_z - 500.0], [0.0, 0.0]),
            Vertex::new([cx + 64.0, y, fb_z - 500.0], [1.0, 0.0]),
            Vertex::new([cx + 64.0, y, fb_z + 500.0], [1.0, 1.0]),
            Vertex::new([cx - 64.0, y, fb_z + 500.0], [0.0, 1.0]),
        ],
        &assets.fx_air_action_feedback,
        clamp,
        BlendMode::Alpha,
        [0.45, 1.0, 0.55, fb_a],
    );

    // Final AIR-ACTION end radial burst (`fxAirActionEndBlur` + 50 rotating radial `fxAirActionEnd` rays).
    if is_end && frames < 28.0 {
        let et = (frames / 28.0).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - et).powi(3);
        let ea = (1.0 - et.powi(2)).max(0.0) * 0.9;
        let br = 160.0 * (0.4 + 0.9 * ease);
        fb.draw_quad_textured(
            [
                Vertex::new([cx - br, y + br * 0.5, z], [0.0, 0.0]),
                Vertex::new([cx + br, y + br * 0.5, z], [1.0, 0.0]),
                Vertex::new([cx + br, y - br * 0.5, z], [1.0, 1.0]),
                Vertex::new([cx - br, y - br * 0.5, z], [0.0, 1.0]),
            ],
            &assets.fx_air_action_end_blur,
            clamp,
            BlendMode::Additive,
            [0.5, 0.87, 0.4, ea * 0.8],
        );
        for idx in 0..50_u32 {
            let h0 = hash01(seed ^ idx.wrapping_mul(0x27d4_eb2d));
            let h1 = hash01(seed ^ idx.wrapping_mul(0x1656_67b1));
            let theta = (idx as f32 / 50.0) * 2.0 * PI + (h0 - 0.5) * 0.14 + frames * (0.015 + 0.02 * h1);
            let (sin_t, cos_t) = theta.sin_cos();
            let r_in = 18.0 + 36.0 * ease;
            let r_out = (110.0 + 130.0 * h1) * (0.35 + 0.75 * ease);
            let rw = 6.0 + 6.0 * h0;
            let px = -sin_t * rw;
            let py = cos_t * rw * 0.55;
            let x0 = cx + cos_t * r_in;
            let y0 = y + sin_t * r_in * 0.55;
            let x1 = cx + cos_t * r_out;
            let y1 = y + sin_t * r_out * 0.55;
            fb.draw_quad_textured(
                [
                    Vertex::new([x1 - px, y1 - py, z], [0.0, 1.0]),
                    Vertex::new([x1 + px, y1 + py, z], [1.0, 1.0]),
                    Vertex::new([x0 + px, y0 + py, z], [1.0, 0.0]),
                    Vertex::new([x0 - px, y0 - py, z], [0.0, 0.0]),
                ],
                &assets.fx_air_action_end,
                clamp,
                BlendMode::Additive,
                [0.75, 1.0, 0.65, ea * 0.45],
            );
        }
    }
}

fn paint_air_hold_tick_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, flash: &HitFlash, cx: f32, frames: f32) {
    if frames >= 30.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [cr, cg, cb] = air_aurora_tint(flash.judgment);
    let prog = (frames / 30.0).clamp(0.0, 1.0);
    let alpha = (1.0 - prog.powi(2)).max(0.0);
    let hw = (flash.width as f32 * 32.0).max(64.0);
    let base_y = air_height_to_y(if flash.height == 0 { 80 } else { flash.height }) as f32;
    let seed = ((flash.lane_center * 100.0) as u32).wrapping_mul(0x85eb_ca6b);
    // UMIGURI `z(11)`: 30f burst of 40 rotating multi-size `fxStar` particles at `air_y`.
    for idx in 0..40_u32 {
        let h0 = hash01(seed ^ idx.wrapping_mul(0x27d4_eb2d));
        let h1 = hash01(seed ^ idx.wrapping_mul(0x1656_67b1));
        let h2 = hash01(seed ^ idx.wrapping_mul(0xc2b2_ae35));
        let dir = h0 * 2.0 - 1.0;
        let sx = cx + dir * hw * (0.15 + 1.05 * prog) + (h1 - 0.5) * 32.0;
        let sy = base_y + (12.0 + h1 * 88.0) * prog + (h2 - 0.5) * 24.0;
        let sz = slant_j(f64::from(sy.max(0.0))) as f32;
        let sr = (10.0 + h2 * 16.0) * (1.0 - 0.45 * prog);
        let rot = h0 * 2.0 * PI + (if idx % 2 == 0 { 1.0 } else { -1.0 }) * frames * (0.12 + 0.14 * h1);
        let (s, c) = rot.sin_cos();
        let rx = |lx: f32, ly: f32| -> [f32; 3] { [sx + lx * c - ly * s, sy + lx * s + ly * c, sz] };
        fb.draw_quad_textured(
            [
                Vertex::new(rx(-sr, sr), [0.0, 0.0]),
                Vertex::new(rx(sr, sr), [1.0, 0.0]),
                Vertex::new(rx(sr, -sr), [1.0, 1.0]),
                Vertex::new(rx(-sr, -sr), [0.0, 1.0]),
            ],
            &assets.fx_star,
            clamp,
            BlendMode::Additive,
            [cr, cg, cb, alpha * (0.45 + 0.45 * h2)],
        );
    }
}

fn paint_air_crush_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, f: &HitFlash, cx: f32, frames: f32) {
    if frames >= 24.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let [jr, jg, jb] = judge_tint(f.judgment);
    let y = air_height_to_y(f.height) as f32;
    // UMIGURI AirCrush hit VFX Z offset (`slant_j(y) - 500.0`).
    let z = slant_j(f64::from(y)) as f32 - 500.0;
    let hw = (f.width as f32 * 38.0).max(96.0);

    // 15f 8x5 `fxAirCrush` spritesheet (`frame = floor(2.66667 * g)`, bottom-row-first `v1 = 1 - floor(k/8)/5`).
    if frames < 15.0 {
        let idx = ((frames * 2.666_67) as usize).min(39);
        let col = (idx % 8) as f32;
        let row = (idx / 8) as f32;
        let u0 = col / 8.0 + 0.001;
        let u1 = (col + 1.0) / 8.0 - 0.001;
        let v0 = 1.0 - (row + 1.0) / 5.0 + 0.001;
        let v1 = 1.0 - row / 5.0 - 0.001;
        let hh = 128.0_f32;
        fb.draw_quad_textured(
            [
                Vertex::new([cx - hw, y + hh, z], [u0, v0]),
                Vertex::new([cx + hw, y + hh, z], [u1, v0]),
                Vertex::new([cx + hw, y - hh * 0.4, z], [u1, v1]),
                Vertex::new([cx - hw, y - hh * 0.4, z], [u0, v1]),
            ],
            &assets.fx_air_crush,
            clamp,
            BlendMode::Additive,
            [jr, jg, jb, 0.95],
        );

        // 15f rotating `fxAirCrushBreak` shards (`v = [0.75..1.0]`, Alpha).
        let st = (frames / 15.0).clamp(0.0, 1.0);
        let sa = (1.0 - st).powi(2) * 0.95;
        for dir in [-1.0_f32, 1.0] {
            let sx = cx + dir * (hw * 0.78) * st;
            let sy = y + 85.0 * st - 48.0 * st * st;
            let sz = slant_j(f64::from(sy.max(0.0))) as f32 - 500.0;
            let sr = 26.0 * (1.0 - 0.30 * st);
            let rot = dir * frames * 0.24;
            let (sin_r, cos_r) = rot.sin_cos();
            let rx = |lx: f32, ly: f32| -> [f32; 3] { [sx + lx * cos_r - ly * sin_r, sy + lx * sin_r + ly * cos_r, sz] };
            fb.draw_quad_textured(
                [
                    Vertex::new(rx(-sr, sr), [0.0, 0.75]),
                    Vertex::new(rx(sr, sr), [0.25, 0.75]),
                    Vertex::new(rx(sr, -sr), [0.25, 1.0]),
                    Vertex::new(rx(-sr, -sr), [0.0, 1.0]),
                ],
                &assets.fx_air_crush_break,
                clamp,
                BlendMode::Alpha,
                [1.0, 0.92, 0.72, sa],
            );
        }
    }

    // `fxAirCrushBreak` vertical streaks (`u = [0..0.125]`, Additive).
    let bt = (frames / 24.0).clamp(0.0, 1.0);
    let ba = (1.0 - bt).powi(2) * 0.9;
    for dir in [-1.0_f32, 1.0] {
        let kx = cx + dir * (hw * 0.35);
        fb.draw_quad_textured(
            [
                Vertex::new([kx - 14.0, y + 120.0 * bt + 40.0, z], [0.0, 0.0]),
                Vertex::new([kx + 14.0, y + 120.0 * bt + 40.0, z], [0.125, 0.0]),
                Vertex::new([kx + 14.0, y - 20.0, z], [0.125, 0.75]),
                Vertex::new([kx - 14.0, y - 20.0, z], [0.0, 0.75]),
            ],
            &assets.fx_air_crush_break,
            clamp,
            BlendMode::Additive,
            [1.0, 0.92, 0.72, ba],
        );
    }
}

fn paint_damage_hit_fx(fb: &mut Framebuffer, assets: &'static UmiguriAssets, _f: &HitFlash, cx: f32, frames: f32) {
    if frames >= 30.0 {
        return;
    }
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    let t = (frames / 30.0).clamp(0.0, 1.0);
    let a = (1.0 - t.powi(2)).max(0.0);

    // 30-frame 15x2 `fxDamageFront` spritesheet (`195x700` at `y = -20`, bottom-row-first: `r=0 -> [0.5..1.0]`, `r=1 -> [0..0.5]`).
    let idx = (frames as usize).min(29);
    let col = (idx % 15) as f32;
    let row = (idx / 15) as f32;
    let u0 = col / 15.0 + 0.0005;
    let u1 = (col + 1.0) / 15.0 - 0.0005;
    let v0 = if row < 0.5 { 0.5005 } else { 0.0005 };
    let v1 = if row < 0.5 { 0.9995 } else { 0.4995 };
    let y0 = -20.0_f32;
    let y1 = y0 + 700.0;
    let z0 = slant_j(f64::from(y0)) as f32;
    let z1 = slant_j(f64::from(y1)) as f32;
    fb.draw_quad_textured(
        [
            Vertex::new([cx - 97.5, y1, z1], [u0, v0]),
            Vertex::new([cx + 97.5, y1, z1], [u1, v0]),
            Vertex::new([cx + 97.5, y0, z0], [u1, v1]),
            Vertex::new([cx - 97.5, y0, z0], [u0, v1]),
        ],
        &assets.fx_damage_front,
        clamp,
        BlendMode::Additive,
        [1.0, 1.0, 1.0, a],
    );
}

fn paint_hit_effects(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    is_chu: bool,
    chu_vfx: Option<&crate::chunithm_fs::ChunithmVfxPack>,
    engine: &GameEngine,
) {
    for f in &engine.flashes {
        if is_chu {
            if let Some(vfx) = chu_vfx {
                crate::chunithm_skin::paint_chunithm_flash_vfx(
                    fb,
                    vfx,
                    f.kind,
                    f.judgment,
                    f.lane_center,
                    f.width,
                    f.height,
                    f.age as f32,
                );
            }
            continue;
        }
        let z_span = if fb.is_chunithm_playfield_mode() {
            crate::chunithm_skin::CHU_FIELD_Z_SPAN
        } else {
            FIELD_Z_SPAN
        };
        let frames = (f.age * 60.0) as f32;
        let cx = lane_center_x(f.lane_center - f.width * 0.5, f.width) as f32;
        match f.kind {
            HitEffectKind::Tap => paint_tap_hit_fx(fb, assets, f, cx, frames, true),
            HitEffectKind::HoldSlideTick => paint_hold_slide_tick_fx(fb, assets, f, cx, frames),
            HitEffectKind::ExTap(_) => paint_extap_hit_fx(fb, assets, f, cx, frames),
            HitEffectKind::FlickLeft => paint_flick_hit_fx(fb, assets, f, cx, frames, true),
            HitEffectKind::FlickRight => paint_flick_hit_fx(fb, assets, f, cx, frames, false),
            HitEffectKind::AirUp => paint_air_arrow_hit_fx(fb, assets, f, cx, frames, false),
            HitEffectKind::AirDown => paint_air_arrow_hit_fx(fb, assets, f, cx, frames, true),
            HitEffectKind::AirAction => paint_air_action_hit_fx(fb, assets, f, cx, frames, false, z_span),
            HitEffectKind::AirActionEnd => paint_air_action_hit_fx(fb, assets, f, cx, frames, true, z_span),
            // UMIGURI draws nothing when an AIR long ends without an AIR-ACTION.
            HitEffectKind::AirHoldEnd => {}
            HitEffectKind::AirHoldTick | HitEffectKind::AirSlideTick => {
                paint_air_hold_tick_fx(fb, assets, f, cx, frames);
            }
            HitEffectKind::AirCrush => paint_air_crush_hit_fx(fb, assets, f, cx, frames),
            HitEffectKind::Damage => paint_damage_hit_fx(fb, assets, f, cx, frames),
        }
    }
}

// ---------------------------------------------------------------------------
// 10. Floating Judgment Popups (`txJudgeAnswer.dds`, 1024x1024, `k.Xl`)
// ---------------------------------------------------------------------------

fn judge_answer_rect(j: Judgment, detail: TimingDetail, show_judge: bool, show_fl: bool, is_air: bool) -> Option<[f32; 4]> {
    let fl = if show_fl { detail } else { TimingDetail::Exact };
    if is_air {
        Some(match (show_judge, j, fl) {
            (true, Judgment::JusticeCritical, TimingDetail::Exact) => [560.0, 272.0, 176.0, 146.0],
            (true, Judgment::JusticeCritical, TimingDetail::Late) => [392.0, 669.0, 176.0, 146.0],
            (true, Judgment::JusticeCritical, TimingDetail::Fast) => [584.0, 596.0, 176.0, 146.0],
            (true, Judgment::Justice, TimingDetail::Exact) => [200.0, 831.0, 176.0, 146.0],
            (true, Judgment::Justice, TimingDetail::Late) => [8.0, 669.0, 176.0, 146.0],
            (true, Judgment::Justice, TimingDetail::Fast) => [200.0, 669.0, 176.0, 146.0],
            (true, Judgment::Attack, TimingDetail::Exact) => [836.0, 170.0, 176.0, 146.0],
            (true, Judgment::Attack, TimingDetail::Late) => [836.0, 8.0, 176.0, 146.0],
            (true, Judgment::Attack, TimingDetail::Fast) => [560.0, 434.0, 176.0, 146.0],
            (true, Judgment::Miss, _) => [8.0, 831.0, 176.0, 146.0],
            (false, _, TimingDetail::Late) => [392.0, 831.0, 176.0, 146.0],
            (false, _, TimingDetail::Fast) => [584.0, 758.0, 176.0, 146.0],
            (false, _, TimingDetail::Exact) => return None,
        })
    } else {
        Some(match (show_judge, j, fl) {
            (true, Judgment::JusticeCritical, TimingDetail::Exact) => [8.0, 405.0, 260.0, 116.0],
            (true, Judgment::JusticeCritical, TimingDetail::Late) => [284.0, 140.0, 260.0, 116.0],
            (true, Judgment::JusticeCritical, TimingDetail::Fast) => [284.0, 272.0, 260.0, 117.0],
            (true, Judgment::Justice, TimingDetail::Exact) => [284.0, 405.0, 260.0, 116.0],
            (true, Judgment::Justice, TimingDetail::Late) => [8.0, 272.0, 260.0, 116.0],
            (true, Judgment::Justice, TimingDetail::Fast) => [284.0, 8.0, 260.0, 116.0],
            (true, Judgment::Attack, TimingDetail::Exact) => [8.0, 8.0, 260.0, 116.0],
            (true, Judgment::Attack, TimingDetail::Late) => [560.0, 8.0, 260.0, 116.0],
            (true, Judgment::Attack, TimingDetail::Fast) => [560.0, 140.0, 260.0, 116.0],
            (true, Judgment::Miss, _) => [8.0, 140.0, 260.0, 116.0],
            (false, _, TimingDetail::Late) => [8.0, 537.0, 260.0, 116.0],
            (false, _, TimingDetail::Fast) => [284.0, 537.0, 260.0, 116.0],
            (false, _, TimingDetail::Exact) => return None,
        })
    }
}

fn ease_circ_out(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0) - 1.0;
    (1.0 - u * u).max(0.0).sqrt()
}

fn paint_judge_popups(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    is_chu: bool,
    chu_vfx: Option<&crate::chunithm_fs::ChunithmVfxPack>,
    chu_db: Option<&crate::chunithm_db::ChunithmDatabase>,
    engine: &GameEngine,
    settings: &UmiguriSettings,
) {
    for (air, behind) in [(true, true), (false, true), (true, false), (false, false)] {
        for p in engine.popups.iter().filter(|p| p.is_air == air && p.behind == behind) {
            if is_chu {
                if let Some(vfx) = chu_vfx {
                    crate::chunithm_skin::paint_chunithm_judge_popup(fb, vfx, chu_db, p, settings);
                }
                continue;
            }
            paint_judge_popup(fb, assets, p, settings);
        }
    }
}

fn paint_judge_popup(fb: &mut Framebuffer, assets: &'static UmiguriAssets, popup: &PopupEvent, settings: &UmiguriSettings) {
    let frame = (popup.age * 60.0) as f32;
    if frame >= 30.0 {
        return;
    }
    let Some([px, py, pw, ph]) =
        judge_answer_rect(popup.judgment, popup.detail, popup.show_judge, popup.show_fast_late, popup.is_air)
    else {
        return;
    };
    let base_z = settings.judge_pos.world_z() as f32;
    let x = lane_left_x(popup.lane_center) as f32;
    // `(E0 * G0 / 16) * 0.5`, with `G0 = height / 10`.
    let h_off = 466.0 * (popup.height as f32 / 160.0) * 0.5;
    let (w_half, h_half, y_center, alpha, z_off) = if popup.is_air {
        let y_pos = if frame <= 8.0 {
            123.0 + 120.0 * ease_circ_out(frame / 8.0)
        } else if frame >= 19.0 {
            let u = ((frame - 19.0) / 10.0).clamp(0.0, 1.0);
            243.0 + 80.0 * (1.0 - (1.0 - u).powi(2))
        } else {
            243.0
        } + h_off;
        let fade = if frame <= 10.0 {
            ease_circ_out(frame / 10.0)
        } else if frame >= 21.0 {
            let u = (frame - 21.0) / 8.0;
            1.0 - (1.0 - (1.0 - u).powi(3))
        } else {
            1.0
        };
        let behind = if popup.behind { 120.0 } else { 0.0 };
        let depth = -160.0 - behind + base_z;
        (158.4 * 0.5, 131.069 * 0.85 * 0.5, y_pos, fade, depth)
    } else {
        let y_pos = 113.0 * ease_circ_out(frame / 30.0) + 120.0 + h_off;
        let fade = if frame <= 20.0 {
            ease_circ_out(frame / 20.0)
        } else {
            // `1 - Ql((r - 20) / 9)`; `Ql` is unclamped, so the last frame keeps a sliver of alpha.
            let u = (frame - 20.0) / 9.0 - 1.0;
            1.0 - (1.0 - u * u).max(0.0).sqrt()
        };
        let behind = if popup.behind { 280.0 } else { 0.0 };
        let depth = base_z - behind;
        (175.5 * 0.5, 78.3 * 0.85 * 0.5, y_pos, fade, depth)
    };

    let y_top = y_center + h_half;
    let y_bot = y_center - h_half;
    let z_top = (-100.0 / 233.0) * y_top + z_off;
    let z_bot = (-100.0 / 233.0) * y_bot + z_off;
    let u0 = px / 1024.0;
    let u1 = (px + pw) / 1024.0;
    let v0 = py / 1024.0;
    let v1 = (py + ph) / 1024.0;

    let quad = [
        Vertex::new([x - w_half, y_top, z_top], [u0, v0]),
        Vertex::new([x + w_half, y_top, z_top], [u1, v0]),
        Vertex::new([x + w_half, y_bot, z_bot], [u1, v1]),
        Vertex::new([x - w_half, y_bot, z_bot], [u0, v1]),
    ];
    let clamp = (WrapMode::Clamp, WrapMode::Clamp);
    fb.draw_quad_textured(quad, &assets.judge_answer, clamp, BlendMode::Alpha, [1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0)]);
}

// ---------------------------------------------------------------------------
// 11. Authentic UMIGURI Play-Mode Top Header HUD (`playerHeader.rsb`)
// ---------------------------------------------------------------------------

/// Virtual layout mapping from UMIGURI's 1920×1080 `playerHeader.rsb` space to the 16:9 viewport.
#[derive(Clone, Copy)]
struct HudLayout {
    scale: f32,
}

impl HudLayout {
    fn for_size(w: f32, _h: f32) -> Self {
        Self { scale: w / 1920.0 }
    }

    #[inline]
    fn x(self, vx: f32) -> f32 {
        vx * self.scale
    }

    #[inline]
    fn y(self, vy: f32) -> f32 {
        vy * self.scale
    }

    #[inline]
    fn s(self, v: f32) -> f32 {
        v * self.scale
    }

    #[inline]
    fn rect(self, vx: f32, vy: f32, vw: f32, vh: f32) -> (f32, f32, f32, f32) {
        (self.x(vx), self.y(vy), self.s(vw), self.s(vh))
    }
}

/// Exact `txPlayerHeader.dds` sprite rectangles extracted from `playerHeader.rsb` (static bake layer).
const SPR_FRAME_SHADOW: (f32, f32, f32, f32) = (1886.0, 106.0, 72.0, 100.0);
const SPR_STATUS_BAR: (f32, f32, f32, f32) = (580.0, 1390.0, 1274.0, 36.0);
const SPR_GAUGE_BLOCK_FAILED: (f32, f32, f32, f32) = (1966.0, 106.0, 70.0, 48.0);
const SPR_GAUGE_BLOCK_CLEAR: (f32, f32, f32, f32) = (1886.0, 214.0, 70.0, 48.0);
const SPR_GAUGE_BLOCK_EMPTY: (f32, f32, f32, f32) = (1886.0, 270.0, 70.0, 48.0);
const SPR_GAUGE_BLOCK_CLEAR_POS: (f32, f32, f32, f32) = (4.0, 1496.0, 57.0, 19.0);
const SPR_JUDGE_OFF: (f32, f32, f32, f32) = (69.0, 1496.0, 52.0, 16.0);
const SPR_JUDGE_ON: (f32, f32, f32, f32) = (1991.0, 66.0, 52.0, 16.0);
const SPR_JUDGE_DOT: (f32, f32, f32, f32) = (2008.0, 875.0, 4.0, 16.0);
const SPR_JUDGE_SONIC: (f32, f32, f32, f32) = (129.0, 1496.0, 52.0, 16.0);
const SPR_LV_PLUS: (f32, f32, f32, f32) = (2021.0, 653.0, 19.0, 19.0);
const SPR_WE_STAR: (f32, f32, f32, f32) = (2024.0, 368.0, 15.0, 14.0);
const SPR_TRACK_1: (f32, f32, f32, f32) = (1862.0, 814.0, 13.0, 22.0);

const SPR_NUM_JUDGE: [(f32, f32, f32, f32); 10] = [
    (1904.0, 869.0, 10.0, 16.0),
    (1958.0, 893.0, 10.0, 16.0),
    (1940.0, 893.0, 10.0, 16.0),
    (1922.0, 893.0, 10.0, 16.0),
    (1862.0, 902.0, 10.0, 16.0),
    (1866.0, 280.0, 10.0, 16.0),
    (1904.0, 893.0, 10.0, 16.0),
    (2026.0, 901.0, 10.0, 16.0),
    (2008.0, 901.0, 10.0, 16.0),
    (1883.0, 897.0, 10.0, 16.0),
];

const SPR_NUM_BLOCK: [(f32, f32, f32, f32); 10] = [
    (2024.0, 336.0, 20.0, 24.0),
    (2021.0, 423.0, 20.0, 24.0),
    (2021.0, 455.0, 20.0, 24.0),
    (2021.0, 487.0, 20.0, 24.0),
    (2021.0, 519.0, 20.0, 24.0),
    (2021.0, 551.0, 20.0, 24.0),
    (2021.0, 583.0, 20.0, 24.0),
    (509.0, 1496.0, 20.0, 24.0),
    (537.0, 1496.0, 20.0, 24.0),
    (2021.0, 391.0, 20.0, 24.0),
];

const SPR_NUM_LV: [(f32, f32, f32, f32); 10] = [
    (1886.0, 821.0, 30.0, 40.0),
    (1924.0, 817.0, 30.0, 40.0),
    (2007.0, 769.0, 30.0, 40.0),
    (1931.0, 721.0, 30.0, 40.0),
    (1886.0, 773.0, 30.0, 40.0),
    (1931.0, 769.0, 30.0, 40.0),
    (2007.0, 721.0, 30.0, 40.0),
    (1969.0, 721.0, 30.0, 40.0),
    (1969.0, 769.0, 30.0, 40.0),
    (1962.0, 817.0, 30.0, 40.0),
];

const fn header_base_y(diff: Difficulty) -> f32 {
    match diff {
        Difficulty::Basic => 1192.0,
        Difficulty::Advanced => 4.0,
        Difficulty::Expert => 202.0,
        Difficulty::Master => 400.0,
        Difficulty::Ultima => 796.0,
        Difficulty::WorldsEnd => 994.0,
    }
}

/// Blits a right-aligned string of `numJudge` sprites (`0-9` and `.`).
fn blit_judge_number(
    fb: &mut Framebuffer,
    tex: &GpuTexture,
    digits: &[(f32, f32, f32, f32); 10],
    dot: (f32, f32, f32, f32),
    layout: HudLayout,
    right_vx: f32,
    vy: f32,
    text: &str,
) {
    let mut cursor = right_vx;
    for ch in text.chars().rev() {
        let spr = match ch {
            '0'..='9' => digits[(ch as u8 - b'0') as usize],
            '.' => dot,
            _ => continue,
        };
        cursor -= spr.2;
        fb.blit_2d_sprite(tex, spr, layout.rect(cursor, vy, spr.2, spr.3), [1.0; 4], BlendMode::Alpha);
    }
}

/// Blits a right-aligned string of `numFrame` sprites (`0-9` and `,`).
fn blit_frame_number(
    fb: &mut Framebuffer,
    tex: &GpuTexture,
    digits: &[(f32, f32, f32, f32); 10],
    comma: (f32, f32, f32, f32),
    layout: HudLayout,
    right_vx: f32,
    vy: f32,
    text: &str,
) {
    let mut cursor = right_vx;
    for ch in text.chars().rev() {
        let (spr, adv) = match ch {
            '0'..='9' => (digits[(ch as u8 - b'0') as usize], 21.0),
            ',' => (comma, 11.0),
            _ => continue,
        };
        cursor -= adv;
        let x_draw = cursor - (spr.2 - adv) * 0.5;
        fb.blit_2d_sprite(tex, spr, layout.rect(x_draw, vy, spr.2, spr.3), [1.0; 4], BlendMode::Alpha);
    }
}

fn hud_static_key(fb: &Framebuffer, meta: &ChartMeta, settings: &UmiguriSettings) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(u64::from(fb.width));
    mix(u64::from(fb.height));
    mix(meta.difficulty as u64);
    mix(fb.jacket_key);
    mix(u64::from(fb.track_number));
    for b in meta.level.bytes() {
        mix(u64::from(b));
    }
    mix(u64::from(settings.scroll_speed));
    mix(u64::from(settings.mirror));
    h | 1
}

fn hud_full_key(static_key: u64, engine: &GameEngine) -> u64 {
    let mut h = static_key;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(engine.summary.justice_critical as u64);
    mix(engine.summary.justice as u64);
    mix(engine.summary.attack as u64);
    mix(engine.summary.miss as u64);
    mix(engine.summary.max_combo as u64);
    mix(u64::from(engine.display_score_u32()));
    let (blocks, partial) = engine.display_gauge_parts();
    mix(u64::from(blocks));
    mix(u64::from(partial.to_bits()));
    h | 1
}

/// Composites UMIGURI's authentic `playerHeader.rsb` DDS sprites using a two-tier cached HUD layer.
#[expect(clippy::too_many_lines, reason = "composites all UMIGURI playerHeader.rsb sprites in exact Z-order")]
fn paint_hud_sprites(
    fb: &mut Framebuffer,
    assets: &'static UmiguriAssets,
    meta: &ChartMeta,
    engine: &GameEngine,
    settings: &UmiguriSettings,
) {
    let static_key = hud_static_key(fb, meta, settings);
    let full_key = hud_full_key(static_key, engine);
    let layout = HudLayout::for_size(fb.width as f32, fb.height as f32);
    let base_y = header_base_y(meta.difficulty);
    let white = [1.0, 1.0, 1.0, 1.0];
    let custom_jacket = fb.custom_jacket.clone();
    let track_number = fb.track_number;

    fb.render_and_composite_hud(
        static_key,
        full_key,
        |fb| {
            let hdr = UmiguriAssets::decode_player_header();
            let hud_frame = UmiguriAssets::decode_hud_frame();

            // 1. Left & right difficulty-colored header bases (`base_<DIFF>` split at x = 578).
            fb.blit_2d_sprite(hdr, (4.0, base_y, 578.0, 190.0), layout.rect(0.0, 0.0, 578.0, 190.0), white, BlendMode::Alpha);
            fb.blit_2d_sprite(hdr, (582.0, base_y, 578.0, 190.0), layout.rect(1342.0, 0.0, 578.0, 190.0), white, BlendMode::Alpha);

            // 2. Center panel drop shadow (`frameShadow`) & pink-to-violet gradient frame (`frame0000.dds`).
            fb.blit_2d_sprite(hdr, SPR_FRAME_SHADOW, layout.rect(555.0, 0.0, 810.0, 198.0), white, BlendMode::Alpha);
            fb.blit_2d_sprite(
                hud_frame,
                (0.0, 0.0, hud_frame.width as f32, hud_frame.height as f32),
                layout.rect(578.0, 35.0, 764.0, 140.0),
                white,
                BlendMode::Alpha,
            );

            // 3. Top black status ticker (`statusBar`: JC | J | A | M + NOTE SPEED | MIRROR).
            fb.blit_2d_sprite(hdr, SPR_STATUS_BAR, layout.rect(578.0, 0.0, 1274.0, 36.0), white, BlendMode::Alpha);

            // Speed & Mirror indicators in `statusBar` (static for a given settings snapshot).
            let spd = settings.scroll_speed_label();
            if spd.eq_ignore_ascii_case("SONIC") {
                fb.blit_2d_sprite(hdr, SPR_JUDGE_SONIC, layout.rect(1524.0, 11.0, 52.0, 16.0), white, BlendMode::Alpha);
            } else {
                blit_judge_number(fb, hdr, &SPR_NUM_JUDGE, SPR_JUDGE_DOT, layout, 1580.0, 12.0, &spd);
            }
            let mirror_spr = if settings.mirror { SPR_JUDGE_ON } else { SPR_JUDGE_OFF };
            fb.blit_2d_sprite(hdr, mirror_spr, layout.rect(1758.0, 11.0, 52.0, 16.0), white, BlendMode::Alpha);

            // Static empty/base gauge blocks + CLEAR marker.
            for i in 0..12u8 {
                let bx = 730.0 - 8.0 + f32::from(i) * 38.0;
                let by = 133.0 - 6.0;
                let bg_spr = if i >= 10 {
                    SPR_GAUGE_BLOCK_EMPTY
                } else if i < 3 {
                    SPR_GAUGE_BLOCK_FAILED
                } else {
                    SPR_GAUGE_BLOCK_CLEAR
                };
                fb.blit_2d_sprite(hdr, bg_spr, layout.rect(bx, by, 70.0, 48.0), white, BlendMode::Alpha);
            }
            fb.blit_2d_sprite(hdr, SPR_GAUGE_BLOCK_CLEAR_POS, layout.rect(730.0 + 118.0, 133.0 - 10.0, 57.0, 19.0), white, BlendMode::Alpha);

            // 8. Right-side Music Info Card: Custom or Dummy Jacket + dynamic Track number + Level digits & `+` (or WE stars).
            let jacket_tex = custom_jacket.as_ref().unwrap_or_else(|| UmiguriAssets::decode_dummy_jacket());
            fb.blit_2d_sprite(
                jacket_tex,
                (0.0, 0.0, jacket_tex.width as f32, jacket_tex.height as f32),
                layout.rect(1376.0, 50.0, 116.0, 116.0),
                white,
                BlendMode::Alpha,
            );
            if track_number <= 1 {
                fb.blit_2d_sprite(hdr, SPR_TRACK_1, layout.rect(1566.0, 46.0, 13.0, 22.0), white, BlendMode::Alpha);
            } else {
                let mut tbuf = [0u8; 10];
                let tbytes = fmt_u32_stack(u32::from(track_number), &mut tbuf);
                for (i, &b) in tbytes.iter().enumerate() {
                    let d = (b - b'0') as usize;
                    let spr = SPR_NUM_BLOCK[d];
                    fb.blit_2d_sprite(
                        hdr,
                        spr,
                        layout.rect(1563.0 + i as f32 * 14.0, 45.0, 15.0, 23.0),
                        white,
                        BlendMode::Alpha,
                    );
                }
            }

            if meta.difficulty == Difficulty::WorldsEnd {
                let stars = meta.level.trim().parse::<usize>().unwrap_or(1).clamp(1, 5);
                for i in 0..stars {
                    fb.blit_2d_sprite(
                        hdr,
                        SPR_WE_STAR,
                        layout.rect(1758.0 + i as f32 * 15.0, 41.0, 15.0, 14.0),
                        white,
                        BlendMode::Alpha,
                    );
                }
            } else if !meta.level.is_empty() {
                let has_plus = meta.level.contains('+');
                let mut digits = [0usize; 4];
                let mut d_len = 0usize;
                for c in meta.level.chars() {
                    if let Some(d) = c.to_digit(10)
                        && d_len < digits.len()
                    {
                        digits[d_len] = d as usize;
                        d_len += 1;
                    }
                }
                if d_len > 0 {
                    let adv = 28.0;
                    let total_w = d_len as f32 * adv;
                    let box_cx = if has_plus { 1787.0 } else { 1793.5 };
                    let start_x = box_cx - total_w * 0.5;
                    for (idx, &d) in digits[..d_len].iter().enumerate() {
                        let spr = SPR_NUM_LV[d];
                        fb.blit_2d_sprite(
                            hdr,
                            spr,
                            layout.rect(start_x + idx as f32 * adv, 69.0, spr.2, spr.3),
                            white,
                            BlendMode::Alpha,
                        );
                    }
                    if has_plus {
                        fb.blit_2d_sprite(hdr, SPR_LV_PLUS, layout.rect(1824.0, 60.0, 19.0, 19.0), white, BlendMode::Alpha);
                    }
                }
            }
        },
        |fb| {
            let dyn_hud = assets.hud_dynamic();
            let dtex = &dyn_hud.tex;

            // 4. Dynamic judgment counts in `statusBar` (`maskJ/A/M` cover unused zero fields).
            let mut buf = [0u8; 10];
            let jc_bytes = fmt_u32_stack(engine.summary.justice_critical.min(99_999) as u32, &mut buf);
            if let Ok(s) = std::str::from_utf8(jc_bytes) {
                blit_judge_number(fb, dtex, &dyn_hud.num_judge, dyn_hud.judge_dot, layout, 812.0, 12.0, s);
            }
            let mask_if_zero = |fb: &mut Framebuffer, count: usize, right_x: f32, mask_rect: (f32, f32, f32, f32)| {
                if count > 0 {
                    let mut b = [0u8; 10];
                    let bytes = fmt_u32_stack(count.min(99_999) as u32, &mut b);
                    if let Ok(s) = std::str::from_utf8(bytes) {
                        blit_judge_number(fb, dtex, &dyn_hud.num_judge, dyn_hud.judge_dot, layout, right_x, 12.0, s);
                    }
                } else {
                    let (mx, my, mw, mh) = layout.rect(mask_rect.0, mask_rect.1, mask_rect.2, mask_rect.3);
                    fb.fill_2d_rect(mx.floor() as i32, my.floor() as i32, (mx + mw).ceil() as i32, (my + mh).ceil() as i32, [0, 0, 0, 255], BlendMode::Alpha);
                }
            };
            mask_if_zero(fb, engine.summary.justice, 986.0, (831.0, 6.0, 161.0, 28.0));
            mask_if_zero(fb, engine.summary.attack, 1154.0, (1003.0, 6.0, 161.0, 28.0));
            mask_if_zero(fb, engine.summary.miss, 1313.0, (1176.0, 6.0, 161.0, 28.0));

            // 5. MAX COMBO & Rolling SCORE in `frame0000` (`numFrame0..9` + `numFrameC`).
            let combo_bytes = fmt_u32_stack(engine.summary.max_combo.min(99_999) as u32, &mut buf);
            if let Ok(s) = std::str::from_utf8(combo_bytes) {
                blit_frame_number(fb, dtex, &dyn_hud.num_frame, dyn_hud.frame_comma, layout, 956.0, 42.0, s);
            }
            let mut sbuf = [0u8; 14];
            let score_str = fmt_score_stack(engine.display_score_u32(), &mut sbuf);
            blit_frame_number(fb, dtex, &dyn_hud.num_frame, dyn_hud.frame_comma, layout, 1228.0, 42.0, score_str);

            // 6. Rolling Clear/Life Gauge Bar (`gaugeBarFailed` cyan when < 4 blocks, `gaugeBarClear` gold when >= 4) + Grid.
            let (blocks, partial) = engine.display_gauge_parts();
            let cleared = blocks >= 4;
            let fill_frac = if blocks >= 10 { 1.0 } else { partial.clamp(0.0, 1.0) };
            if fill_frac > 0.002 {
                let bar_spr = if cleared { dyn_hud.gauge_bar_clear } else { dyn_hud.gauge_bar_failed };
                let src_w = bar_spr.2 * fill_frac;
                fb.blit_2d_sprite(
                    dtex,
                    (bar_spr.0, bar_spr.1, src_w, bar_spr.3),
                    layout.rect(688.0, 79.0, 544.0 * fill_frac, 40.0),
                    white,
                    BlendMode::Alpha,
                );
            }
            fb.blit_2d_sprite(dtex, dyn_hud.gauge_bar_grid, layout.rect(687.0, 78.0, 546.0, 44.0), white, BlendMode::Alpha);

            // 7. Filled Clear Blocks + block number.
            for i in 0..blocks.min(10) {
                let bx = 730.0 - 8.0 + f32::from(i) * 38.0;
                let by = 133.0 - 6.0;
                let fg_spr = if i < 3 { dyn_hud.gauge_block_failed_fg } else { dyn_hud.gauge_block_clear_fg };
                fb.blit_2d_sprite(dtex, fg_spr, layout.rect(bx, by, 70.0, 48.0), white, BlendMode::Alpha);
            }
            if blocks > 0 {
                let b_num = blocks.min(10);
                let num_x = 730.0 + 38.0 * f32::from(b_num) - 25.0 + if cleared { 2.0 } else { 0.0 };
                let num_y = 133.0 + if cleared { 2.0 } else { 8.0 };
                let tint = if cleared { [1.0, 1.0, 0.0, 1.0] } else { [0.0, 1.0, 1.0, 1.0] };
                let num_bytes = fmt_u32_stack(u32::from(b_num), &mut buf);
                let mut cursor = num_x + 20.0;
                for &b in num_bytes.iter().rev() {
                    let d = (b - b'0') as usize;
                    let spr = dyn_hud.num_block[d];
                    cursor -= 17.0;
                    fb.blit_2d_sprite(dtex, spr, layout.rect(cursor, num_y, spr.2, spr.3), tint, BlendMode::Alpha);
                }
            }
        },
    );
}

/// Paints crisp UTF-8 text overlays on top of UMIGURI's `playerHeader.rsb` HUD sprites
/// (scrolling song title/artist marquee and `commonPlayerPlate`-style left player card).
#[expect(clippy::too_many_lines, reason = "renders UMIGURI player plate and marquee title/artist overlays")]
fn paint_play_header_hud(
    bounds: Bounds<Pixels>,
    meta: &ChartMeta,
    _chart_end_time: f64,
    engine: &GameEngine,
    settings: &UmiguriSettings,
    focused: bool,
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
) {
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let ox = f32::from(bounds.origin.x);
    let oy = f32::from(bounds.origin.y);
    let layout = HudLayout::for_size(w, h);

    // 1. Song title & artist inside `headerBaseRight` white info strip (`(1506, 121)` & `(1506, 152)`),
    // with smooth looping marquee scrolling whenever text exceeds the 342px clip width.
    let info_w = layout.s(342.0);
    let info_clip = Bounds::new(
        point(px(ox + layout.x(1504.0)), px(oy + layout.y(115.0))),
        size(px(info_w), px(layout.s(66.0))),
    );
    window.with_content_mask(Some(ContentMask { bounds: info_clip }), |window| {
        let title = if meta.title.is_empty() { "Untitled" } else { meta.title.as_str() };
        paint_marquee_text(
            text_cache,
            window,
            cx,
            point(px(ox + layout.x(1506.0)), px(oy + layout.y(121.0))),
            info_w - layout.s(6.0),
            layout.s(44.0),
            engine.anim_time as f32,
            title,
            layout.s(22.0).max(9.0),
            rgb_a(0x18_1822, 0.98),
            FontWeight::BOLD,
        );
        if !meta.artist.is_empty() {
            paint_marquee_text(
                text_cache,
                window,
                cx,
                point(px(ox + layout.x(1506.0)), px(oy + layout.y(151.0))),
                info_w - layout.s(6.0),
                layout.s(36.0),
                engine.anim_time as f32,
                &meta.artist,
                layout.s(15.5).max(8.0),
                rgb_a(0x52_5664, 0.95),
                FontWeight::MEDIUM,
            );
        }
    });

    // 2. Left-wing UMIGURI `commonPlayerPlate`-style Player Card:
    // Portrait slot on left + title ribbon, nameplate, live rating & rank, and FC/AJ/AutoPlay badge.
    let rank = engine.summary.rank();
    let card_x = ox + layout.x(18.0);
    let card_y = oy + layout.y(14.0);
    let card_w = layout.s(536.0);
    let card_h = layout.s(162.0);
    let bw_px = layout.s(4.0).max(1.5);
    window.paint_quad(fill(
        Bounds::new(point(px(card_x), px(card_y)), size(px(card_w), px(card_h))),
        rgb_a(0x1e_78d8, 0.96),
    ));
    window.paint_quad(fill(
        Bounds::new(point(px(card_x + bw_px), px(card_y + bw_px)), size(px(card_w - bw_px * 2.0), px(card_h - bw_px * 2.0))),
        rgb_a(0xf8_faff, 0.98),
    ));

    // Portrait slot (left side of plate).
    let port_x = card_x + layout.s(14.0);
    let port_y = card_y + layout.s(14.0);
    let port_w = layout.s(112.0);
    let port_h = card_h - layout.s(28.0);
    window.paint_quad(fill(
        Bounds::new(point(px(port_x), px(port_y)), size(px(port_w), px(port_h))),
        rgb_a(0x16_2a48, 0.96),
    ));
    let port_in = layout.s(3.0).max(1.0);
    window.paint_quad(fill(
        Bounds::new(
            point(px(port_x + port_in), px(port_y + port_in)),
            size(px(port_w - port_in * 2.0), px(port_h - port_in * 2.0)),
        ),
        rgb_a(0x22_4c86, 0.96),
    ));
    paint_centered_text(
        text_cache,
        window,
        cx,
        point(px(port_x + port_w * 0.5), px(port_y + port_h * 0.40)),
        rank.label(),
        layout.s(30.0).max(11.0),
        rgb_a(rank.color(), 0.98),
        FontWeight::EXTRA_BOLD,
    );
    paint_centered_text(
        text_cache,
        window,
        cx,
        point(px(port_x + port_w * 0.5), px(port_y + port_h * 0.76)),
        "RANK",
        layout.s(12.5).max(7.5),
        rgb_a(0xc8_dcf6, 0.90),
        FontWeight::BOLD,
    );

    // Right column: title ribbon + FC/AJ/AutoPlay badge + centered player nameplate.
    let col_x = port_x + port_w + layout.s(14.0);
    let col_w = card_x + card_w - col_x - layout.s(16.0);
    let rib_y = card_y + layout.s(16.0);
    let rib_h = layout.s(32.0);
    let (badge_label, badge_bg) = if engine.summary.is_all_justice() {
        ("ALL JUSTICE", 0xd8_8c10)
    } else if engine.summary.is_full_combo() {
        ("FULL COMBO", 0x10_82c8)
    } else if settings.auto_play {
        ("AUTOPLAY", 0x1e_64b4)
    } else if focused {
        ("PLAY MODE", 0x1a_7c46)
    } else {
        ("CLICK TO PLAY", 0x52_5c72)
    };
    window.paint_quad(fill(
        Bounds::new(point(px(col_x), px(rib_y)), size(px(col_w), px(rib_h))),
        rgb_a(0xe8_eef8, 1.0),
    ));
    let badge_w = layout.s(124.0).min(col_w * 0.44);
    window.paint_quad(fill(
        Bounds::new(point(px(col_x + col_w - badge_w), px(rib_y)), size(px(badge_w), px(rib_h))),
        rgb_a(badge_bg, 0.96),
    ));
    paint_left_text(
        text_cache,
        window,
        cx,
        point(px(col_x + layout.s(10.0)), px(rib_y + layout.s(7.0))),
        "UMIGURI PLAYER",
        layout.s(14.0).max(8.0),
        rgb_a(0x3a_4864, 0.95),
        FontWeight::BOLD,
    );
    paint_centered_text(
        text_cache,
        window,
        cx,
        point(px(col_x + col_w - badge_w * 0.5), px(rib_y + rib_h * 0.5)),
        badge_label,
        layout.s(13.5).max(8.0),
        rgb_a(0xff_ffff, 0.98),
        FontWeight::BOLD,
    );

    // Player nameplate vertically balanced in the remaining space below the ribbon.
    paint_left_text(
        text_cache,
        window,
        cx,
        point(px(col_x + layout.s(8.0)), px(card_y + layout.s(80.0))),
        "MARGRETE",
        layout.s(30.0).max(12.0),
        rgb_a(0x16_1c28, 0.98),
        FontWeight::BOLD,
    );
}

#[inline]
fn hud_text_key(text: &str, font_size: f32, color: Hsla, weight: FontWeight) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(u64::from((font_size * 4.0).round().to_bits()));
    mix(u64::from(color.h.to_bits()));
    mix(u64::from(color.s.to_bits()));
    mix(u64::from(color.l.to_bits()));
    mix(u64::from(color.a.to_bits()));
    mix(u64::from(weight.0.to_bits()));
    mix(text.len() as u64);
    for &b in text.as_bytes() {
        mix(u64::from(b));
    }
    h
}

/// Paints left-aligned text, smoothly scrolling horizontally in a seamless marquee loop when wider than `max_w`.
pub(crate) fn paint_marquee_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
    pos: Point<Pixels>,
    max_w: f32,
    speed_px_per_sec: f32,
    anim_time: f32,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let text_w = f32::from(shaped.width);
    if text_w <= max_w || speed_px_per_sec <= 0.1 {
        let _ = shaped.paint(pos, px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
        return;
    }
    let gap = font_size * 2.5;
    let cycle_dist = text_w + gap;
    let pause = 1.5_f32;
    let scroll_dur = cycle_dist / speed_px_per_sec;
    let t = anim_time.rem_euclid(pause + scroll_dur);
    let offset = if t < pause { 0.0 } else { (t - pause) * speed_px_per_sec };
    let _ = shaped.paint(point(pos.x - px(offset), pos.y), px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
    let _ = shaped.paint(point(pos.x - px(offset - cycle_dist), pos.y), px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
}

/// Formats a score with comma separators and no leading zeros (`976,480` or `0`) into a stack buffer.
fn fmt_score_stack(mut score: u32, buf: &mut [u8; 14]) -> &str {
    if score == 0 {
        buf[13] = b'0';
        return std::str::from_utf8(&buf[13..]).expect("ascii");
    }
    let mut pos = buf.len();
    let mut digits = 0u32;
    while score > 0 {
        if digits > 0 && digits.is_multiple_of(3) {
            pos -= 1;
            buf[pos] = b',';
        }
        pos -= 1;
        buf[pos] = b'0' + (score % 10) as u8;
        score /= 10;
        digits += 1;
    }
    std::str::from_utf8(&buf[pos..]).expect("ascii")
}

#[inline]
fn rgb_a(hex: u32, alpha: f32) -> Hsla {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    rgba((hex << 8) | a).into()
}

fn ui_font(weight: FontWeight) -> Font {
    Font { weight, ..font(".SystemUIFont") }
}

pub(crate) fn paint_left_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
    pos: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let _ = shaped.paint(pos, px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
}

pub(crate) fn paint_centered_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
    center: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let origin = point(center.x - shaped.width * 0.5, center.y - px(font_size * 0.5));
    let _ = shaped.paint(origin, px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
}

pub(crate) fn paint_right_text(
    text_cache: &mut HudTextCache,
    window: &mut Window,
    cx: &mut App,
    right_top: Point<Pixels>,
    text: &str,
    font_size: f32,
    color: Hsla,
    weight: FontWeight,
) {
    let key = hud_text_key(text, font_size, color, weight);
    let shaped = text_cache.get_or_shape(key, || {
        let run = TextRun { len: text.len(), font: ui_font(weight), color, background_color: None, underline: None, strikethrough: None };
        window.text_system().shape_line(SharedString::from(text.to_owned()), px(font_size), &[run], None)
    });
    let origin = point(right_top.x - shaped.width, right_top.y);
    let _ = shaped.paint(origin, px(font_size * 1.2), gpui::TextAlign::Left, None, window, cx);
}

#[cfg(test)]
mod tests {
    use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};

    use super::*;

    #[test]
    fn renders_playfield_scene_at_standard_and_docked_aspects() {
        let mut chart = Chart::default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 0, 4));
        chart.notes.push(Note::new(NoteKind::ExTap, LongAttr::None, Tick(720), 6, 4));
        let mut flick = Note::new(NoteKind::Flick, LongAttr::None, Tick(960), 12, 4);
        flick.direction = Direction::UpRight;
        chart.notes.push(flick);
        chart.notes.push(Note::new(NoteKind::Damage, LongAttr::None, Tick(1200), 4, 4));
        let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(480), 4, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(1440), 4, 4));
        chart.notes.push(hold);
        let mut slide = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(480), 10, 4);
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::Step, Tick(960), 6, 4));
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(1440), 12, 4));
        chart.notes.push(slide);
        let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(720), 6, 4);
        air.direction = Direction::Center;
        chart.notes.push(air);
        let mut air_slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 2, 4);
        air_slide.height = 80;
        let mut air_end = Note::new(NoteKind::AirSlide, LongAttr::End, Tick(1440), 10, 4);
        air_end.height = 100;
        air_slide.children.push(air_end);
        chart.notes.push(air_slide);

        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings::default();
        let input = InputState::default();
        engine.seek(&compiled, 0.45);
        engine.air_hold_active = true;
        engine.air_hand_y = Some(AIR_BASE_Y);
        engine.air_line_alpha = 1.0;
        engine.summary.combo = 128;
        engine.anim_time = 1.2;
        let meta = ChartMeta::default();

        for (w, h) in [(960, 540), (720, 720), (460, 720)] {
            let mut fb = Framebuffer::new(w, h);
            render_3d_scene(&mut fb, &compiled, &meta, &engine, &input, &settings);
            assert!(!fb.mesh().vertices.is_empty(), "framebuffer {w}x{h} should have recorded a mesh");
        }
    }

    #[test]
    fn air_trace_mitered_joints_are_seamless_and_clamped() {
        let hw = 14.0_f32;
        let eye = [0.0, 850.0, 850.0];
        // Standard Z-running trace: perpendicular stays purely along world X.
        let p_z = air_trace_unit_perp([0.0, 233.0, -500.0], [0.0, 233.0, -1500.0], eye);
        assert!((p_z[0].abs() - 1.0).abs() < 1e-3);
        assert!(p_z[1].abs() < 1e-3 && p_z[2].abs() < 1e-3);

        // Horizontal XY-plane bar: perpendicular is in YZ instead of collapsing along X.
        let p_h = air_trace_unit_perp([-256.0, 291.25, -1000.0], [256.0, 291.25, -1000.0], eye);
        assert!(p_h[0].abs() < 1e-3);
        assert!(p_h[1].abs() > 0.85);

        // Degenerate zero-length segment falls back cleanly to `[1, 0, 0]`.
        assert_eq!(air_trace_unit_perp([0.0, 200.0, -500.0], [0.0, 200.0, -500.0], eye), [1.0, 0.0, 0.0]);

        // Seamless 90-degree corner: shared vertex offsets match bit-for-bit and stay <= 2*hw.
        let a0 = [-100.0, 200.0, -1000.0];
        let corner = [100.0, 200.0, -1000.0];
        let b1 = [100.0, 380.0, -1000.0];
        let pa = air_trace_unit_perp(a0, corner, eye);
        let pb = air_trace_unit_perp(corner, b1, eye);
        let mut segs = vec![
            TraceSeg { p0: a0, p1: corner, perp: pa, off0: [pa[0] * hw, pa[1] * hw, pa[2] * hw], off1: [pa[0] * hw, pa[1] * hw, pa[2] * hw] },
            TraceSeg { p0: corner, p1: b1, perp: pb, off0: [pb[0] * hw, pb[1] * hw, pb[2] * hw], off1: [pb[0] * hw, pb[1] * hw, pb[2] * hw] },
        ];
        let mut bevels = Vec::new();
        apply_trace_miters(&mut segs, hw, &mut bevels);
        assert!(bevels.is_empty(), "90-degree corner should miter cleanly without bevels");
        assert_eq!(segs[0].off1, segs[1].off0, "shared corner vertices must match identically");
        let miter_len = dot3(segs[0].off1, segs[0].off1).sqrt();
        assert!(miter_len >= hw && miter_len <= 2.0 * hw + 1e-3, "miter length {miter_len} out of bounds");
    }

    #[test]
    fn split_path_segment_splits_at_judge_plane_under_sfl() {
        let mut chart = Chart::new_default();
        chart.events.scroll_speeds.push(margrete_model::ScrollSpeedChange {
            id: margrete_model::ObjectId::new(),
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
        // At visual_time = 2.0 (exact midpoint in time), past scrolls at 1.0x (`pg_a = -1.0`)
        // while future scrolls at 0.05x (`pg_b = +0.05`). Splitting at `t = visual_time` must
        // put the midpoint at `pg = 0.0`, `lane = 6.0`, `y = midpoint(y_a, y_b)`.
        let y_a = chu_air_height_to_y(a.height);
        let y_b = chu_air_height_to_y(b.height);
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
        let clip_lo = 0.0;
        let clip_hi = 1.0;
        let past_skipped = (pieces[0].pg0 <= clip_lo && pieces[0].pg1 <= clip_lo)
            || (pieces[0].pg0 >= clip_hi && pieces[0].pg1 >= clip_hi);
        let future_skipped = (pieces[1].pg0 <= clip_lo && pieces[1].pg1 <= clip_lo)
            || (pieces[1].pg0 >= clip_hi && pieces[1].pg1 >= clip_hi);
        assert!(past_skipped, "past piece ending at pg=0.0 must be skipped at clip_lo=0.0");
        assert!(!future_skipped, "future piece starting at pg=0.0 must remain visible");
    }

    #[test]
    fn air_line_visibility_ignores_standalone_air_up_down() {
        let chart = Chart::new_default();
        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let make_flash = |kind: HitEffectKind| crate::engine::HitFlash {
            lane_center: 8.0,
            width: 4.0,
            height: 80,
            color: 0xFF_00FF00,
            judgment: crate::engine::Judgment::JusticeCritical,
            is_air: true,
            kind,
            age: 0.02,
        };

        // Standalone AirUp, AirDown, and AirCrush must NOT activate the air judge line
        // (`KeyBeamManager::update` @ `0xb59dd3`).
        engine.flashes = vec![
            make_flash(HitEffectKind::AirUp),
            make_flash(HitEffectKind::AirDown),
            make_flash(HitEffectKind::AirCrush),
        ];
        assert_eq!(air_line_visibility(&engine), 0.0);

        // AirAction / AirActionEnd / AirHoldEnd flashes and active air_hold_active DO show it.
        for kind in [
            HitEffectKind::AirAction,
            HitEffectKind::AirActionEnd,
            HitEffectKind::AirHoldEnd,
        ] {
            engine.flashes = vec![make_flash(kind)];
            assert!(air_line_visibility(&engine) > 0.9, "expected visible air line for {kind:?}");
        }
        engine.flashes.clear();
        engine.air_hold_active = true;
        engine.air_line_alpha = 1.0;
        assert_eq!(air_line_visibility(&engine), 1.0);
    }

    #[test]
    fn chunithm_air_slide_emits_stem_and_dims_when_missed() {
        let mut chart = Chart::new_default();
        let mut air_slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 4, 4);
        air_slide.height = 80;
        let mut air_end = Note::new(NoteKind::AirSlide, LongAttr::End, Tick(1440), 8, 4);
        air_end.height = 100;
        air_slide.children.push(air_end);
        chart.notes.push(air_slide);

        let compiled = CompiledChart::compile(&chart, false, true);
        let note = compiled
            .notes
            .iter()
            .find(|n| matches!(n.kind, PlayNoteKind::AirSlide { .. }))
            .expect("compiled AirSlide");
        let assets = UmiguriAssets::get();
        let mut chu_pf = crate::chunithm_fs::ChunithmPlayfieldTex::default();
        let white = crate::raster::GpuTexture::from_texture(std::sync::Arc::new(
            crate::Texture::from_rgba_2d(1, 1, vec![255; 4]),
        ));
        chu_pf.airhold_line = Some(white);

        let render_stem = |long_state: u8| -> Vec<f32> {
            let mut fb = Framebuffer::new(960, 540);
            fb.set_chunithm_playfield_mode(true);
            paint_air_long_post(&mut fb, assets, Some(&chu_pf), &compiled, note, long_state, 0.25, 1.0, 1.0, 5120.0);
            fb.mesh().vertices.iter().map(|v| v.color[3]).collect()
        };

        let active_alphas = render_stem(1);
        assert_eq!(active_alphas.len(), 6, "CHUNITHM AirSlide must emit the 2-triangle vertical stem quad");
        assert!(active_alphas.iter().all(|&a| (a - 1.0).abs() < 1e-6));

        let missed_alphas = render_stem(3);
        assert_eq!(missed_alphas.len(), 6);
        assert!(missed_alphas.iter().all(|&a| (a - 128.0 / 255.0).abs() < 1e-6));

        // Floor-starting AirSlide (`h0 = 1.0`, `height = 16`, `y_top = 0.0`) must not emit a degenerate stem.
        let mut floor_chart = Chart::new_default();
        let mut floor_slide = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(480), 4, 4);
        floor_slide.height = 16;
        let mut floor_end = Note::new(NoteKind::AirSlide, LongAttr::End, Tick(1440), 8, 4);
        floor_end.height = 80;
        floor_slide.children.push(floor_end);
        floor_chart.notes.push(floor_slide);
        let floor_compiled = CompiledChart::compile(&floor_chart, false, true);
        let floor_note = &floor_compiled.notes[0];
        let mut fb = Framebuffer::new(960, 540);
        fb.set_chunithm_playfield_mode(true);
        paint_air_long_post(&mut fb, assets, Some(&chu_pf), &floor_compiled, floor_note, 0, 0.25, 1.0, 1.0, 5120.0);
        assert!(fb.mesh().vertices.is_empty(), "h0 = 1.0 AirSlide must skip zero-height stem quad");
    }
}
