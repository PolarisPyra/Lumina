//! One CHUNITHM frame: stage, notefield, notes, hit effects and play interface in draw order.

use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};
use chunithm_play::input::{InputState, LANE_COUNT};
use chunithm_play::{ChartInformation, PlaySession, HitEffectKind, LaneGlowKind, should_spawn_note, sustain_state};
use chunithm_acroarts::{paint_stage_scene, paint_stage_scene_dynamic, paint_stage_scene_static};
use chunithm_surfride::SurfRideTextSlot;
use lumina_graphics::raster::Framebuffer;
use lumina_play_settings::PlaySettings;

use crate::air_crush::{paint_air_crush_boxes, paint_air_crush_trace};
use crate::air_notes::{
    paint_air_action_boxes, paint_air_action_ground, paint_air_arrow, paint_air_long_body, paint_air_long_post,
    paint_air_slide_shadows,
};
use crate::assets::hit_effect_scenes::ChunithmEffectPack;
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::assets::runtime_pack::ChunithmRuntimePack;
use crate::assets::stage::LoadedStage;
use crate::counters::paint_chunithm_combo;
use crate::field::{
    paint_bar_lines, paint_chunithm_field_lines, paint_chunithm_field_static, paint_chunithm_judge_line,
    paint_chunithm_touch_keybeams, paint_field_wall,
};
use crate::ground_notes::{paint_ground_long_body, paint_ground_notes};
use crate::hit_effects::{
    paint_chunithm_air_hold_bar, paint_chunithm_air_line, paint_chunithm_damage_background,
    paint_chunithm_extap_background, paint_hit_effects, paint_judge_popups, paint_slide_sustain_effect,
};
use crate::play_interface::paint_chunithm_hud;
use crate::scroll_range::{CHUNITHM_PROGRESS_AIR_MIN, CHUNITHM_PROGRESS_MIN};

/// `BgStageObject` loads `st_` at load state 3 (`0x00d8653f`) and starts it at state 4
/// (`0x00d8656b`) with vfn `0xc0(-1)`, the file's default motion. Nothing calls setMotion on
/// `Impl+0xcc` afterwards, so gauge, clear, song end and full combo never change the stage
/// animation. Its clock is one 60 fps frame per 1/60 s from load (`0x0060e390`; 120 Hz mode steps
/// 2.0 every other tick via `0x018614bc`), with no link to BPM or music time; looping and
/// cross-fades are authored in the file.
const STAGE_MOTION: Option<usize> = None;

/// Stage line color used when the catalog has no entry for the selected stage.
const DEFAULT_LINE_COLOR: &str = "White";
/// 64-bit FNV-1a.
mod fnv_hash {
    pub(super) const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325_u64;
    pub(super) const PRIME: u64 = 0x0100_0000_01b3;
}

/// Part of every key of the static stage picture, `STAGE_CH` in ASCII.
const STATIC_STAGE_KEY_SALT: u64 = 0x5354_4147_455f_4348;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

/// The random seed of an ExTAP background tells note centers this fraction of a lane apart.
const SEED_STEPS_PER_LANE: f64 = 16.0;

/// The note cull window of `chusanApp.exe` (`0x00b53700` and `0x00b53a00`), in cabinet units and 60 fps frames.
mod cull {
    /// Distance a note travels in one unit of scroll progress.
    pub(super) const FIELD_LENGTH: f64 = 400.0;
    /// Note speed at scroll speed 1.
    pub(super) const UNITS_PER_SECOND: f64 = 90.0;
    pub(super) const UNITS_PER_FRAME: f64 = 1.5;
    pub(super) const LEAD_DISTANCE: f64 = 485.0;
    pub(super) const SMALLEST_LEAD_FRAMES: f64 = 30.0;
    pub(super) const TAIL_DISTANCE: f64 = -105.0;
    /// The tail never ends later than this.
    pub(super) const SMALLEST_TAIL_FRAMES: f64 = -10.0;
}

/// Everything the note layers share for one frame.
struct NoteFrame<'a> {
    chart: &'a CompiledChart,
    engine: &'a PlaySession,
    playfield: &'a ChunithmPlayfieldTexture,
    models: &'a ChunithmNoteModels,
    visual_time: f64,
    high_division: f64,
    wall_progress: f64,
}

/// Renders the complete playfield and play interface into `framebuffer` and returns the text the interface
/// leaves to the window's text system.
pub fn render_scene(
    framebuffer: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
) -> Vec<SurfRideTextSlot> {
    framebuffer.begin_frame();
    framebuffer.set_chunithm_playfield_mode(true);
    let database = &pack.game_data.database;
    let playfield = pack.playfield_texture();
    let models = pack.note_models();
    let effect = if settings.acroarts_effect_enabled {
        let needs_effects = pack.effect_if_loaded().is_some()
            || engine.playing
            || !engine.flashes.is_empty()
            || !engine.popups.is_empty()
            || engine.air_hold_active
            || engine.air_line_alpha > 0.005
            || engine.active_ground_long_lanes != 0
            || engine.lane_glows.iter().any(|g| g.kind != LaneGlowKind::None)
            || (0..LANE_COUNT).any(|lane| input.lane_held(lane));
        needs_effects.then(|| pack.effect())
    } else {
        None
    };
    let effect = effect.as_deref();
    let line_color = pack
        .game_data
        .catalog
        .find_stage(&settings.stage_id)
        .map_or(DEFAULT_LINE_COLOR, |stage| stage.line_color.as_str());
    let animation_time = engine.animation_time as f32;
    let frame = NoteFrame {
        chart,
        engine,
        playfield: &playfield,
        models: &models,
        // The game's own `JudgeTiming.ini` `[OFFSET] DRAW` (retail `0`) shifts the visual clock.
        visual_time: engine.current_time + settings.visual_offset_seconds() - database.draw_offset_seconds(),
        // Scroll rate from `PlayOptionSpeedTableRecord.bin`.
        high_division: database.high_speed_divisor(settings.scroll_speed),
        wall_progress: database.field_wall_progress(settings.field_wall),
    };

    if let Some(stage) = pack.load_stage(&settings.stage_id) {
        prepare_static_stage(framebuffer, &stage, settings);
        if settings.show_result_overlay && engine.result_ready_age.is_some() {
            framebuffer.clear_transparent();
            return paint_play_interface(framebuffer, pack, information, engine, settings);
        }
        paint_stage(framebuffer, pack, &stage, effect, information, engine, settings);
    }
    paint_chunithm_field_lines(framebuffer, line_color, &playfield, settings, frame.wall_progress);
    // The game builds the wall at every step, the default `-460` included (`0x00d810d0`).
    let wall_texture = pack.load_field_wall_texture(&settings.field_wall_id);
    paint_field_wall(framebuffer, frame.wall_progress, wall_texture.as_ref());

    paint_bar_lines(framebuffer, chart, frame.visual_time, frame.high_division, frame.wall_progress, &models, line_color, settings, animation_time);
    // `LayerTableRecord.bin`: `KeyBeam` (prio 12) draws before `GoalLine` (prio 13).
    if let Some(effect) = effect {
        paint_chunithm_touch_keybeams(framebuffer, effect, engine, input);
    }
    paint_chunithm_judge_line(framebuffer, &models, animation_time);
    paint_chunithm_combo(framebuffer, &playfield, Some(&models), engine, settings);

    let mut visible = std::mem::take(&mut framebuffer.visible_scratch);
    let draw_offset_frames = f64::from(database.default_judge_timing.offsets.draw);
    let (tail_progress, _) = cull_window(frame.high_division, draw_offset_frames);
    let near_progress = tail_progress.min(CHUNITHM_PROGRESS_MIN);
    collect_visible_notes(&frame, draw_offset_frames, &mut visible);
    paint_ground_layers(framebuffer, &frame, &visible, near_progress, settings);
    paint_air_layers(framebuffer, &frame, effect, &visible, near_progress);
    if let Some(effect) = effect {
        paint_slide_sustain_effect(framebuffer, effect, chart, engine, &visible, frame.visual_time);
    }
    framebuffer.visible_scratch = visible;

    if let Some(effect) = effect {
        paint_hit_effects(framebuffer, effect, engine);
        paint_chunithm_air_line(framebuffer, effect, engine);
        paint_judge_popups(framebuffer, effect, database, engine, settings);
    }
    paint_play_interface(framebuffer, pack, information, engine, settings)
}

fn paint_play_interface(
    framebuffer: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    information: &ChartInformation,
    engine: &PlaySession,
    settings: &PlaySettings,
) -> Vec<SurfRideTextSlot> {
    let jacket = framebuffer.custom_jacket.clone();
    let track_number = framebuffer.track_number;
    paint_chunithm_hud(framebuffer, pack, information, engine, settings, jacket.as_ref(), track_number).unwrap_or_default()
}

/// Draws the parts of the stage and notefield that never move, once per stage, size and field color.
fn prepare_static_stage(framebuffer: &mut Framebuffer, stage: &LoadedStage, settings: &PlaySettings) {
    let split = stage.stage_split();
    let mut hash = fnv_hash::OFFSET_BASIS;
    for byte in stage.id.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(fnv_hash::PRIME);
    }
    for value in [
        u64::from(framebuffer.width),
        u64::from(framebuffer.height),
        u64::from(settings.field_color),
        u64::from(split.can_split),
        STATIC_STAGE_KEY_SALT,
    ] {
        hash ^= value;
        hash = hash.wrapping_mul(fnv_hash::PRIME);
    }
    let key = hash | 1;
    if framebuffer.has_static_base(key) {
        return;
    }
    if split.can_split {
        paint_stage_scene_static(framebuffer, &stage.stage_scene, split, STAGE_MOTION);
    }
    framebuffer.capture_static_sky();
    framebuffer.clear_transparent();
    if !stage.notefield_animated {
        paint_chunithm_field_static(framebuffer, stage, settings, 0.0);
    }
    framebuffer.capture_static_field(key);
}

/// Stage, optional intro movie, background hit effects and notefield.
fn paint_stage(
    framebuffer: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    stage: &LoadedStage,
    effect: Option<&ChunithmEffectPack>,
    information: &ChartInformation,
    engine: &PlaySession,
    settings: &PlaySettings,
) {
    let split = stage.stage_split();
    let stage_time = engine.animation_time.max(0.0) as f32;
    if split.can_split {
        framebuffer.blit_static_sky();
        paint_stage_scene_dynamic(framebuffer, &stage.stage_scene, split, stage_time, STAGE_MOTION);
    } else {
        paint_stage_scene(framebuffer, &stage.stage_scene, stage_time, STAGE_MOTION);
    }
    paint_intro_movie(framebuffer, pack, information, engine, settings);
    if let Some(effect) = effect {
        paint_background_hit_effects(framebuffer, effect, engine, settings);
    }
    if stage.notefield_animated {
        paint_chunithm_field_static(framebuffer, stage, settings, stage_time);
    } else {
        framebuffer.blit_static_field();
    }
}

/// Non-arcade opt-in: composite a pre-song intro movie (`A000/movie/*.enc` via
/// `CHU_UI_Common_movie_00.srd`) over the 3D stage during playback. In `chusanApp.exe`,
/// `PartyMovie` (`0xdf1e90`) plays `MOVIE_Melodiniq` (3998) / `MOVIE_Younithm` (3999) before
/// `LoadMusic`, and `GameSetup_InitStart` (`0xdf20e1`) stops it (`setState(3)`) before gameplay
/// starts, so `bga_movie_enabled` defaults to `false`.
fn paint_intro_movie(
    framebuffer: &mut Framebuffer,
    pack: &ChunithmRuntimePack,
    information: &ChartInformation,
    engine: &PlaySession,
    settings: &PlaySettings,
) {
    if settings.bga_movie_enabled
        && engine.playing
        && engine.current_time >= 0.0
        && let Some(movie) = pack.game_data.catalog.find_movie_for_title(&information.title)
        && let Some(movie_frame) = chunithm_movie::sample_global_bga_frame(&movie.usm_path, engine.current_time)
        && let Some(interface) = pack.hud()
    {
        let viewport = [0.0, 0.0, framebuffer.width as f32, framebuffer.height as f32];
        interface.render_bga_movie(framebuffer, viewport, &movie_frame, engine.current_time as f32);
    }
}

/// ExTAP and DAMAGE effects that play behind the notefield.
fn paint_background_hit_effects(
    framebuffer: &mut Framebuffer,
    effect: &ChunithmEffectPack,
    engine: &PlaySession,
    settings: &PlaySettings,
) {
    for flash in &engine.flashes {
        match flash.kind {
            HitEffectKind::ExTap(direction) if !settings.extap_effect_off => {
                let spawn_milliseconds = ((engine.current_time - flash.age) * MILLISECONDS_PER_SECOND).round() as i64 as u32;
                let seed = spawn_milliseconds ^ (flash.lane_center * SEED_STEPS_PER_LANE) as i32 as u32;
                paint_chunithm_extap_background(framebuffer, effect, direction, flash.judgment, flash.age as f32, seed);
            }
            HitEffectKind::Damage => paint_chunithm_damage_background(framebuffer, effect, flash.age as f32),
            _ => {}
        }
    }
}

const fn is_air_long(kind: PlayNoteKind) -> bool {
    matches!(kind, PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. })
}

/// CHUNITHM note cull window as `(tail, lead)` scroll progress, straight from `chusanApp.exe`:
/// `0x00b53700` returns the lead in 60 fps frames as `max(485 / (1.5 * speed) - off, 30)` and
/// `0x00b53a00` the tail as `min(-105 / (1.5 * speed) - off, -10)` (`off` = `field + 0x3ac`, the
/// `[OFFSET] DRAW` frames); the game draws a note while `-550 <= Z <= +40`, i.e. `Pg` inside
/// `[tail, lead]`. The frame window converts to `Pg` with the game's own map
/// `Pg = d_frames * 1.5 * speed / 400`, and the visual clock already carries the DRAW shift, so
/// `off` cancels out of both edges. The field wall is a drawn element, not the cull window, and
/// never clips notes here.
fn cull_window(high_division: f64, draw_offset_frames: f64) -> (f64, f64) {
    let speed = cull::FIELD_LENGTH / (cull::UNITS_PER_SECOND * high_division);
    let lead = ((cull::LEAD_DISTANCE / (cull::UNITS_PER_FRAME * speed) - draw_offset_frames).max(cull::SMALLEST_LEAD_FRAMES) + draw_offset_frames) * cull::UNITS_PER_FRAME * speed / cull::FIELD_LENGTH;
    let tail = ((cull::TAIL_DISTANCE / (cull::UNITS_PER_FRAME * speed) - draw_offset_frames).min(cull::SMALLEST_TAIL_FRAMES) + draw_offset_frames) * cull::UNITS_PER_FRAME * speed / cull::FIELD_LENGTH;
    (tail, lead)
}

/// Collects the indices of the notes to draw.
///
/// During active CHUNITHM gameplay, `NotesManager` owns the exact `chusanApp.exe` `NoteMgr`
/// active list (`GamePlay::update` `0x00dfbac0`: `NoteMgr::update` `0x00b55890` runs before
/// `SpawnNotesLoop` `0x00df7ee0`, so newly spawned notes remain hidden on their spawn frame and
/// live notes stay active until `NoteBase::finish` `0x00c58bd0`).
///
/// When paused / scrubbed without a live `NotesManager` step, falls back to the stationary
/// `NoteMgr::shouldSpawnNote` (`0x00b53e70`) head/tail predicate (never inspecting intermediate
/// vertices or straddling spans).
fn collect_visible_notes(frame: &NoteFrame, draw_offset_frames: f64, visible: &mut Vec<usize>) {
    let NoteFrame { chart, engine, visual_time, high_division, .. } = *frame;
    if engine.chunithm_active_visual_notes(visible) {
        return;
    }
    let (tail, lead) = cull_window(high_division, draw_offset_frames);
    // Joint ribbons (`JointHold` `0x00c469fd`, `JointSlide` `0x00c471bc`, `JointAirSlide` `0x00c4076e`)
    // and AIR notes keep the deeper `Z_cab = +50` clip (`CHUNITHM_PROGRESS_AIR_MIN`); single ground
    // caps cull at the `0x00b53a00` tail.
    let near_edge = |kind: PlayNoteKind| {
        if is_air_long(kind) || matches!(kind, PlayNoteKind::Hold | PlayNoteKind::Slide | PlayNoteKind::Air { .. }) {
            CHUNITHM_PROGRESS_AIR_MIN.min(tail)
        } else {
            tail
        }
    };
    visible.clear();
    if chart.has_scroll_modifiers {
        for (index, note) in chart.notes.iter().enumerate() {
            if engine.states[index].long_state == sustain_state::HELD {
                visible.push(index);
                continue;
            }
            if note.end_time < visual_time + near_edge(note.kind) * high_division {
                continue;
            }
            if should_spawn_note(chart, note, visual_time, high_division, draw_offset_frames) {
                visible.push(index);
            }
        }
    } else {
        let earliest = visual_time + tail.min(CHUNITHM_PROGRESS_AIR_MIN) * high_division;
        let latest = visual_time + lead * high_division;
        for index in chart.active_note_range(earliest, latest) {
            let note = &chart.notes[index];
            if note.end_time >= visual_time + near_edge(note.kind) * high_division {
                visible.push(index);
            }
        }
    }
}

#[cfg(test)]
pub(crate) fn collect_visible_note_indices(
    chart: &CompiledChart,
    engine: &PlaySession,
    visual_time: f64,
    high_division: f64,
    draw_offset_frames: f64,
) -> Vec<usize> {
    let playfield = ChunithmPlayfieldTexture::default();
    let models = ChunithmNoteModels::load_from_data_directory(
        std::path::Path::new(""),
        std::sync::Arc::new(chunithm_data::database::ChunithmDatabase::default()),
    );
    let frame = NoteFrame {
        chart,
        engine,
        playfield: &playfield,
        models: &models,
        visual_time,
        high_division,
        wall_progress: 1.0,
    };
    let mut visible = Vec::new();
    collect_visible_notes(&frame, draw_offset_frames, &mut visible);
    visible
}

/// HOLD bodies, SLIDE bodies, then note caps.
fn paint_ground_layers(
    framebuffer: &mut Framebuffer,
    frame: &NoteFrame,
    visible: &[usize],
    near_progress: f64,
    settings: &PlaySettings,
) {
    let NoteFrame { chart, engine, playfield, models, visual_time, high_division, wall_progress } = *frame;
    for body_kind in [PlayNoteKind::Hold, PlayNoteKind::Slide] {
        for &index in visible {
            let note = &chart.notes[index];
            if note.kind == body_kind {
                let long_state = engine.states[index].long_state;
                paint_ground_long_body(
                    framebuffer, playfield, chart, note, long_state, visual_time, high_division, wall_progress, engine.animation_time,
                );
            }
        }
    }
    paint_ground_notes(
        framebuffer,
        models,
        chart,
        engine,
        visible,
        visual_time,
        high_division,
        wall_progress,
        near_progress,
        settings.extap_effect_off,
        engine.animation_time as f32,
    );
}

/// AIR notes back to front, in `LayerTableRecord.bin` order: `AirNotesShadow` (layer 22, prio 28),
/// `AirNotesLeg` (layer 23, prio 29), `AirNotes` (layer 24, prio 30), `AirNotesRing` (layer 25,
/// prio 31).
fn paint_air_layers(
    framebuffer: &mut Framebuffer,
    frame: &NoteFrame,
    effect: Option<&ChunithmEffectPack>,
    visible: &[usize],
    near_progress: f64,
) {
    let NoteFrame { chart, engine, playfield, models, visual_time, high_division, wall_progress } = *frame;
    let mut air_order = std::mem::take(&mut framebuffer.sort_scratch);
    air_order.clear();
    for &index in visible {
        let note = &chart.notes[index];
        if is_air_long(note.kind) || matches!(note.kind, PlayNoteKind::Air { .. } | PlayNoteKind::AirCrush { .. }) {
            let progress = chart.note_progress(note.timeline, note.note_speed, visual_time, note.time, high_division);
            air_order.push((progress, index));
        }
    }
    air_order.sort_by(|a, b| b.0.total_cmp(&a.0));

    let notes = || air_order.iter().map(|&(_, index)| (&chart.notes[index], &engine.states[index]));
    let long_notes = || notes().filter(|(note, state)| is_air_long(note.kind) && state.long_state < sustain_state::DONE);

    for (note, _) in long_notes() {
        paint_air_slide_shadows(framebuffer, playfield, chart, note, visual_time, high_division, wall_progress);
    }
    for (note, state) in long_notes() {
        paint_air_action_ground(framebuffer, models, chart, note, state, visual_time, high_division, wall_progress, near_progress, engine.animation_time);
    }
    for (note, state) in long_notes() {
        paint_air_long_post(framebuffer, playfield, chart, note, state.long_state, visual_time, high_division, wall_progress);
    }
    for (note, state) in long_notes() {
        paint_air_long_body(framebuffer, playfield, chart, note, state.long_state, visual_time, high_division, wall_progress);
    }
    for (note, _) in notes() {
        if let PlayNoteKind::AirCrush { color, axis, .. } = note.kind {
            paint_air_crush_trace(framebuffer, playfield, chart, note, color, axis, visual_time, high_division, wall_progress);
        }
    }
    if let Some(effect) = effect {
        paint_chunithm_air_hold_bar(framebuffer, effect, engine);
    }
    for (note, state) in notes() {
        if let PlayNoteKind::Air { down, direction, inverted, .. } = note.kind
            && state.judgment.is_none()
        {
            paint_air_arrow(
                framebuffer, models, chart, note, down, direction, inverted, visual_time, high_division, wall_progress, engine.animation_time,
            );
        }
    }
    for (note, state) in long_notes() {
        paint_air_action_boxes(framebuffer, models, chart, note, state, visual_time, high_division, wall_progress, engine.animation_time);
    }
    for (note, state) in notes() {
        if let PlayNoteKind::AirCrush { head_judged, .. } = note.kind {
            paint_air_crush_boxes(
                framebuffer, models, chart, note, state, head_judged, visual_time, high_division, wall_progress, engine.animation_time as f32,
            );
        }
    }
    framebuffer.sort_scratch = air_order;
}
