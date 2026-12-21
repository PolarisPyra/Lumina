//! CHUNITHM gameplay HUD driven directly by official SEGA SurfRide `.srd` files.
//!
//! Renders the 4 official gameplay HUD SurfRide projects loaded from the user's CHUNITHM data
//! directory (`App/data/surfboard/`):
//! - `play/musicInfo/CHU_UI_Playing_00_v10.srd`:
//!   - `L_Playing_difficulty` (top difficulty wing banners, judgment bar + zero covers, shadow)
//!   - `L_Playing_gauge` + `L_Playing_gauge_stock_box` (gray back-meter, animated blue/gold fill,
//!     glowing leading-edge tip, `DMY_Frame` frame overlay, 12 clear gauge stock blocks, MAX COMBO
//!     and SCORE `CNUM` counters)
//!   - `L_Playing_music` (speed/mirror header, jacket, title/artist text slots, level + plus, track)
//! - `play/musicInfoChara/CHU_UI_Playing_01_v10.srd`:
//!   - `L_Playing_character` + `L_SkillData` (character portrait frame + skill icon; `L_Playing_Avatar`
//!     is intentionally skipped).
//! - `common/playerData/CHU_UI_PlayerData_00_v10.srd`:
//!   - `L_Playing_player` + `L_CHU_UI_Common_Rating_00` (nameplate, trophy, character icon, player
//!     name, level, colored rating `CNUM`, optional team bar).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::dds::Texture;
use crate::raster::{Framebuffer, GpuTexture};

use super::model::SrdProject;
use super::player::{
    NumberOverride, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver, TextureOverride, render_layer,
};

/// Live gameplay state fed into [`ChunithmSurfRideHud::render`] each frame.
#[derive(Debug)]
pub struct ChunithmHudState<'a> {
    /// Difficulty index (`0`=Basic, `1`=Advanced, `2`=Expert, `3`=Master, `4`=Ultima, `5`=World's End).
    pub difficulty: usize,
    pub level_text: &'a str,
    pub we_attribute: &'a str,
    /// Track number (`1..=99`).
    pub track_number: u32,
    /// Chart title and artist.
    pub title: &'a str,
    pub artist: &'a str,
    /// Scroll speed (`0.0` or `>= 100.0` triggers `SONIC`).
    pub scroll_speed: f32,
    pub is_sonic: bool,
    pub mirror: bool,
    /// Live gameplay counters.
    pub current_combo: u32,
    pub max_combo: u32,
    pub total_notes: u32,
    pub score: u32,
    pub justice_critical: u32,
    pub justice: u32,
    pub attack: u32,
    pub miss: u32,
    /// Gauge progress in gauge-blocks (`0.0..=12.0`; `>= 3.0` is CLEAR, `3.0` = 3 filled blocks).
    /// Fractional part drives the live horizontal fill bar (`0.0..=1.0`).
    pub gauge_blocks: f32,
    /// Player profile display settings.
    pub player_name: &'a str,
    pub player_team: &'a str,
    pub player_level: u32,
    pub player_rating: f32,
    /// Optional text trophy label (used when `trophy_tex` is `None`).
    pub trophy_text: &'a str,
    /// Trophy rarity tier (`0..=10`) for text trophies.
    pub trophy_rare_type: u32,
    /// Optional `DIS_skill` crop index inside `CHU_UI_SkillData_00.dds` (e.g. `0..=16`).
    pub skill_crop_idx: Option<i32>,
    /// Equipped skill display name for the result screen skill card.
    pub skill_name: &'a str,
    /// Optional runtime texture overrides loaded from the CHUNITHM folder (or chart jacket).
    pub frame_tex: Option<&'a GpuTexture>,
    pub nameplate_tex: Option<&'a GpuTexture>,
    pub trophy_tex: Option<&'a GpuTexture>,
    pub chara_bust_tex: Option<&'a GpuTexture>,
    pub chara_icon_tex: Option<&'a GpuTexture>,
    pub skill_tex: Option<&'a GpuTexture>,
    pub jacket_tex: Option<&'a GpuTexture>,
    pub show_avatar: bool,
    pub show_result_overlay: bool,
    pub anim_time: f32,
    pub song_time: f32,
    pub playing: bool,
    pub fast: u32,
    pub late: u32,
    pub is_full_combo: bool,
    pub is_all_justice: bool,
    pub is_all_justice_critical: bool,
    pub last_gauge_stock_idx: Option<u8>,
    pub last_gauge_stock_age: f32,
    pub clear_reached_age: Option<f32>,
    pub song_finish_age: Option<f32>,
    pub last_skill_age: Option<f32>,
    pub last_hit_age: f32,
    pub last_miss_age: f32,
}

/// Duration (in seconds) of Phase 1 (in-gameplay `FULL COMBO` / `ALL JUSTICE` banner) before
/// transitioning to Phase 2 (`L_Background_Default` + `L_Result_BG` + `L_Result_success`).
#[must_use]
pub const fn result_phase1_duration(is_all_justice: bool, is_full_combo: bool) -> f32 {
    if is_all_justice || is_full_combo {
        3.6
    } else {
        0.8
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MaskedCropKey {
    tex0: String,
    crop0: [i32; 4],
    tex1: String,
    crop1: [i32; 4],
    additive: bool,
}

impl MaskedCropKey {
    fn new(tex0: &str, crop0: [f32; 4], tex1: &str, crop1: [f32; 4], additive: bool) -> Self {
        Self {
            tex0: tex0.to_owned(),
            crop0: crop0.map(|v| v.round() as i32),
            tex1: tex1.to_owned(),
            crop1: crop1.map(|v| v.round() as i32),
            additive,
        }
    }
}

/// Loaded SurfRide projects and their companion `texture/*.dds` atlases from a CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmSurfRideHud {
    pub playing_00: SrdProject,
    pub playing_01: Option<SrdProject>,
    pub player_data: Option<SrdProject>,
    pub common_bk: Option<SrdProject>,
    pub result_00: Option<SrdProject>,
    pub result_01: Option<SrdProject>,
    textures: HashMap<String, GpuTexture>,
    masked_textures: HashMap<MaskedCropKey, GpuTexture>,
}

impl ChunithmSurfRideHud {
    #[must_use]
    pub const fn has_result_srd(&self) -> bool {
        self.result_00.is_some() && self.result_01.is_some()
    }
    /// Loads the gameplay HUD `.srd` files and every texture atlas referenced by their `TEXL`
    /// tables from `<data_dir>/surfboard/`.
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path) -> Option<Self> {
        let surfboard = data_dir.join("surfboard");
        let p00_path = surfboard.join("play/musicInfo/CHU_UI_Playing_00_v10.srd");
        let p00_bytes = std::fs::read(&p00_path).ok()?;
        let playing_00 = SrdProject::parse(&p00_bytes)?;

        let playing_01 = std::fs::read(surfboard.join("play/musicInfoChara/CHU_UI_Playing_01_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let player_data = std::fs::read(surfboard.join("common/playerData/CHU_UI_PlayerData_00_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let common_bk = std::fs::read(surfboard.join("common/commonBackGround/CHU_UI_Common_BK_00_v11.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let result_00 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_00_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let result_01 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_01_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));

        let mut textures = HashMap::new();
        let search_dirs = [
            surfboard.join("texture"),
            surfboard.join("play/musicInfo/texture"),
            surfboard.join("play/musicInfoChara/texture"),
            surfboard.join("play/result/texture"),
            surfboard.join("common/playerData/texture"),
            surfboard.join("common/commonBackGround/texture"),
            surfboard.join("common/texture"),
            surfboard.join("play/texture"),
            data_dir.join("dds"),
        ];

        // Load only textures actually referenced by the gameplay layers we render, keeping load
        // time fast and VRAM usage minimal.
        let mut needed: Vec<String> = Vec::new();
        let collect_layer_tex = |proj: &SrdProject, layer_names: &[&str], out: &mut Vec<String>| {
            for &lname in layer_names {
                let Some((_, layer)) = proj.find_layer(lname) else { continue };
                for cast in &layer.casts {
                    match &cast.data {
                        super::model::SrdCastData::Image(img) => {
                            for cr in img.crops0.iter().chain(img.crops1.iter()) {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        super::model::SrdCastData::Slice(sl) => {
                            for cr in &sl.crops {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        super::model::SrdCastData::Number(num) => {
                            for cr in &num.crops {
                                if let Some((tn, _)) = proj.resolve_crop(*cr) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        };

        collect_layer_tex(
            &playing_00,
            &[
                "L_Playing_difficulty",
                "L_Playing_gauge",
                "L_Playing_gauge_stock_box",
                "L_Playing_music",
                "L_Playing_start",
                "L_Playing_clear",
                "L_Common_Avatar_00",
            ],
            &mut needed,
        );
        if let Some(p01) = &playing_01 {
            collect_layer_tex(
                p01,
                &[
                    "L_Playing_character",
                    "L_SkillData",
                    "L_Playing_Avatar",
                    "L_Common_Avatar_00",
                    "L_Mask_UpperBody",
                ],
                &mut needed,
            );
        }
        if let Some(pd) = &player_data {
            collect_layer_tex(pd, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"], &mut needed);
        }
        if let Some(bk) = &common_bk {
            collect_layer_tex(bk, &["L_Background_Default"], &mut needed);
        }
        if let Some(r00) = &result_00 {
            collect_layer_tex(r00, &["L_Result_BG", "L_Result_success", "L_Result_chara"], &mut needed);
        }
        if let Some(r01) = &result_01 {
            collect_layer_tex(
                r01,
                &[
                    "L_Result_sco_score",
                    "L_Result_score",
                    "L_Result_score_Mask",
                    "L_Result_sco_combo",
                    "L_Result_sco_judge",
                    "L_Result_sco_award",
                    "L_Result_sco_rank",
                    "L_Result_rank",
                    "L_Result_sco_clear",
                    "L_Result_sco_rating",
                    "L_Result_sco_ver_overpower",
                    "L_Result_chara_flv",
                    "L_Result_player_info",
                    "L_Skill_num_gauge",
                ],
                &mut needed,
            );
        }

        needed.sort();
        needed.dedup();

        let mut cpu_textures: HashMap<String, Arc<Texture>> = HashMap::new();
        for tex_name in needed {
            let dds_file = format!("{tex_name}.dds");
            for dir in &search_dirs {
                let path = dir.join(&dds_file);
                if path.is_file()
                    && let Ok(bytes) = std::fs::read(&path)
                        && Texture::dds_dimensions(&bytes).is_some() {
                            let cpu_tex = Arc::new(Texture::from_dds_mips(&bytes, 3));
                            textures.insert(tex_name.clone(), GpuTexture::from_texture(Arc::clone(&cpu_tex)));
                            cpu_textures.insert(tex_name.clone(), cpu_tex);
                            break;
                        }
            }
        }

        let mut masked_textures: HashMap<MaskedCropKey, GpuTexture> = HashMap::new();
        let mut bake_layer_masks = |proj: &SrdProject, layer_names: &[&str]| {
            for &lname in layer_names {
                let Some((_, layer)) = proj.find_layer(lname) else { continue };
                for cast in &layer.casts {
                    let super::model::SrdCastData::Image(img) = &cast.data else { continue };
                    if img.crops0.is_empty() || img.crops1.is_empty() {
                        continue;
                    }
                    let additive = img.blend_mode() == super::model::SrdBlendMode::Additive;
                    for &c0 in &img.crops0 {
                        let Some((t0_name, r0)) = proj.resolve_crop(c0) else { continue };
                        let Some(t0_cpu) = cpu_textures.get(t0_name) else { continue };
                        for &c1 in &img.crops1 {
                            let Some((t1_name, r1)) = proj.resolve_crop(c1) else { continue };
                            let Some(t1_cpu) = cpu_textures.get(t1_name) else { continue };
                            let key = MaskedCropKey::new(t0_name, r0, t1_name, r1, additive);
                            if masked_textures.contains_key(&key) {
                                continue;
                            }
                            if let Some(baked) = bake_masked_crop(t0_cpu, r0, t1_cpu, r1, additive) {
                                masked_textures.insert(key, baked);
                            }
                        }
                    }
                }
            }
        };

        bake_layer_masks(
            &playing_00,
            &[
                "L_Playing_difficulty",
                "L_Playing_gauge",
                "L_Playing_gauge_stock_box",
                "L_Playing_music",
                "L_Playing_start",
                "L_Playing_clear",
                "L_Common_Avatar_00",
            ],
        );
        if let Some(p01) = &playing_01 {
            bake_layer_masks(p01, &["L_Playing_character", "L_SkillData", "L_Playing_Avatar", "L_Common_Avatar_00"]);
        }
        if let Some(pd) = &player_data {
            bake_layer_masks(pd, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"]);
        }
        if let Some(bk) = &common_bk {
            bake_layer_masks(bk, &["L_Background_Default"]);
        }
        if let Some(r00) = &result_00 {
            bake_layer_masks(r00, &["L_Result_BG", "L_Result_success", "L_Result_chara"]);
        }
        if let Some(r01) = &result_01 {
            bake_layer_masks(
                r01,
                &[
                    "L_Result_sco_score",
                    "L_Result_score",
                    "L_Result_sco_combo",
                    "L_Result_sco_judge",
                    "L_Result_sco_award",
                    "L_Result_sco_rank",
                    "L_Result_rank",
                    "L_Result_sco_clear",
                    "L_Result_sco_rating",
                    "L_Result_sco_ver_overpower",
                    "L_Result_chara_flv",
                    "L_Result_player_info",
                    "L_Skill_num_gauge",
                ],
            );
        }

        Some(Self {
            playing_00,
            playing_01,
            player_data,
            common_bk,
            result_00,
            result_01,
            textures,
            masked_textures,
        })
    }

    /// Renders all gameplay HUD layers onto `fb` and returns screen-space text slots for GPUI.
    pub fn render(
        &self,
        fb: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
    ) -> Vec<SurfRideTextSlot> {
        let mut text_slots = Vec::new();
        let diff_crop = map_difficulty_to_srd_crop(state.difficulty);
        let phase1_dur = result_phase1_duration(state.is_all_justice, state.is_full_combo);
        let in_result = state.song_finish_age.is_some_and(|age| state.show_result_overlay && age >= phase1_dur);

        if in_result && let Some(finish_age) = state.song_finish_age {
            self.render_result_screen(fb, viewport, state, finish_age - phase1_dur, &mut text_slots);
        }

        // 1. `L_Playing_difficulty`: top wing banners, judgment header bar, shadow, zero covers.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_difficulty") {
            let mut ov = SurfRideOverrides::default();
            ov.crop_idx0.insert("PAT_base_left".into(), diff_crop);
            ov.crop_idx0.insert("PAT_base_right".into(), diff_crop);
            ov.numbers.insert("NUM_jctirical".into(), NumberOverride::Int(u64::from(state.justice_critical)));
            ov.numbers.insert("NUM_ctirical".into(), NumberOverride::Int(u64::from(state.justice)));
            ov.numbers.insert("NUM_attack".into(), NumberOverride::Int(u64::from(state.attack)));
            ov.numbers.insert("NUM_miss".into(), NumberOverride::Int(u64::from(state.miss)));
            // `DIS_*_zero` black rects hide zero judgment counts just like the real arcade client.
            ov.visible.insert("DIS_jctirical_zero".into(), state.justice_critical == 0);
            ov.visible.insert("DIS_ctirical_zero".into(), state.justice == 0);
            ov.visible.insert("DIS_attack_zero".into(), state.attack == 0);
            ov.visible.insert("DIS_miss_zero".into(), state.miss == 0);
            let loop_frame = loop_anim_frame(layer, "A_loop", state.anim_time);
            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                loop_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 2. `L_Playing_gauge`: back-meter (`GrayBase`), animated gauge bar (`C_gauge_body_00` +
        //    `C_gauge_eff_00`), `DMY_Frame` art overlay, 12 stock blocks, MAX COMBO & SCORE `CNUM`.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_gauge") {
            let mut ov = SurfRideOverrides::default();
            let total_blocks = state.gauge_blocks.clamp(0.0, 12.0);
            let filled_stocks = (total_blocks.floor() as usize).min(12);
            let clear_threshold = 3usize;
            let cleared = filled_stocks >= clear_threshold;
            let bar_frac = if filled_stocks >= 12 || (total_blocks >= 1.0 && total_blocks.fract() < 0.001) {
                1.0
            } else {
                total_blocks.fract().clamp(0.0, 1.0)
            };
            let gauge_frame = bar_frac * 1000.0;

            let clear_flash_active = state.clear_reached_age.is_some_and(|a| a < 1.2);
            ov.crop_idx0.insert("C_gauge_body_00".into(), i32::from(cleared));
            ov.fill_ratio_x.insert("C_gauge_body_00".into(), bar_frac);
            ov.visible.insert("C_gauge_body_00".into(), bar_frac > 0.002);
            ov.visible.insert("C_gauge_eff_00".into(), bar_frac > 0.01 && bar_frac < 0.995);
            ov.visible.insert("C_gauge_body_effect".into(), clear_flash_active);
            ov.crop_idx0.insert("C_gauge_body_effect".into(), i32::from(cleared));
            ov.fill_ratio_x.insert("C_gauge_body_effect".into(), bar_frac);

            let show_clear_banner = cleared;
            ov.visible.insert("C_gauge_result_txt_head".into(), false);
            ov.visible.insert("C_gauge_box_success_action_head".into(), show_clear_banner);
            ov.visible.insert("C_result_max_flash_head".into(), filled_stocks >= 12);

            if let Some(frame) = state.frame_tex {
                ov.textures.insert("DMY_Frame".into(), TextureOverride { tex: frame, src: None });
            }

            // Configure all 12 visible stock boxes (`C_gauge_stock_ref_00..11`).
            // `C_gauge_stock_box` starts at scale 0 in `A_loop`; playing the official fill-in
            // animation at its end frame (`11.0`) scales filled blocks to `(1, 1)` cleanly.
            for i in 0..12usize {
                let rname = format!("C_gauge_stock_ref_{i:02}");
                let is_clear_zone = i >= clear_threshold;
                let is_filled = i < filled_stocks;
                let is_fresh = state.last_gauge_stock_idx == Some(i as u8) && state.last_gauge_stock_age < 0.45;
                if is_filled {
                    let anim_name = if is_clear_zone {
                        "A_gauge_stock_success_in"
                    } else {
                        "A_gauge_stock_normal_in"
                    };
                    let stock_frame = if is_fresh {
                        (state.last_gauge_stock_age * 60.0).clamp(0.0, 11.0)
                    } else {
                        11.0
                    };
                    ov.ref_anims.insert(rname.clone(), (anim_name.into(), stock_frame));
                }
                ov.scoped_visible.insert((rname.clone(), "C_gauge_empty".into()), false);
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_frame".into()), true);
                ov.scoped_crop_idx0
                    .insert((rname.clone(), "C_gauge_stock_frame".into()), i32::from(is_clear_zone));
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_box".into()), is_filled);
                ov.scoped_crop_idx0
                    .insert((rname.clone(), "C_gauge_stock_box".into()), i32::from(is_clear_zone));
                ov.scoped_visible.insert((rname.clone(), "C_gauge_stock_box1".into()), false);
                ov.scoped_visible
                    .insert((rname.clone(), "DIS_clear_flag".into()), i == clear_threshold);
                ov.scoped_visible.insert((rname.clone(), "C_eff".into()), is_filled && is_fresh);
                ov.scoped_visible.insert((rname.clone(), "NUM_Block_normal".into()), false);
                ov.scoped_visible.insert((rname.clone(), "NUM_Block_success".into()), false);
            }

            ov.numbers.insert("C_combo_num".into(), NumberOverride::Int(u64::from(state.max_combo)));
            ov.numbers.insert("C_score_num".into(), NumberOverride::Int(u64::from(state.score)));

            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_gauge_up"),
                gauge_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 3. `L_Playing_music`: speed/mirror, jacket, title/artist, level + plus, track number.
        if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_music") {
            let mut ov = SurfRideOverrides::default();
            ov.visible.insert("DIS_sonic".into(), state.is_sonic);
            ov.visible.insert("NUM_speed".into(), !state.is_sonic);
            ov.numbers.insert(
                "NUM_speed".into(),
                NumberOverride::FixedDecimal { value: state.scroll_speed.clamp(0.5, 25.0), frac_digits: 2 },
            );
            ov.crop_idx0.insert("PAT_mirror".into(), i32::from(state.mirror));

            if let Some(jacket) = state.jacket_tex {
                ov.textures.insert("C_music_jacket_body".into(), TextureOverride { tex: jacket, src: None });
            }
            ov.texts.insert("T_music_title".into(), state.title.to_owned());
            ov.texts.insert("T_music_artist".into(), state.artist.to_owned());

            let (lvl_num, has_plus) = parse_level_display(state.level_text);
            let is_we = state.difficulty == 5;
            ov.visible.insert("C_level_nomal".into(), !is_we);
            ov.visible.insert("C_level_we".into(), is_we);
            ov.visible.insert("DIS_level_LV".into(), false);
            ov.numbers.insert("C_music_level_normal_num".into(), NumberOverride::Int(lvl_num));
            ov.visible.insert("C_plus".into(), has_plus && !is_we);
            if is_we {
                let stars = state
                    .level_text
                    .chars()
                    .find(char::is_ascii_digit)
                    .and_then(|c| c.to_digit(10))
                    .unwrap_or(1)
                    .clamp(1, 5) as i32;
                let crop_count = layer
                    .casts
                    .iter()
                    .find(|c| c.name == "C_music_box_jacket_level_box_WE_level")
                    .and_then(|c| match &c.data {
                        super::model::SrdCastData::Image(img) => Some(img.crops0.len() as i32),
                        _ => None,
                    })
                    .unwrap_or(10);
                let we_crop = if crop_count >= 10 {
                    (stars * 2 - 1).clamp(0, crop_count - 1)
                } else {
                    (stars - 1).clamp(0, (crop_count - 1).max(0))
                };
                ov.crop_idx0.insert("C_music_box_jacket_level_box_WE_level".into(), we_crop);
                ov.texts.insert("T_music_box_jacket_level_world_end".into(), state.we_attribute.to_owned());
            }
            ov.numbers.insert("C_track_num".into(), NumberOverride::Int(u64::from(state.track_number.max(1))));

            let loop_frame = loop_anim_frame(layer, "A_loop", state.anim_time);
            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                loop_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 4. `L_Playing_character` + `L_SkillData` (skipped on the result screen, which renders
        //    the full-height character on the right + skill result card, and no bottom-left avatar).
        if !in_result
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_character") {
                let mut ov = SurfRideOverrides::default();
                if let Some(bust) = state.chara_bust_tex {
                    ov.textures.insert("C_character_bust".into(), TextureOverride { tex: bust, src: None });
                }
                if let Some(skill) = state.skill_tex {
                    ov.scoped_textures.insert(
                        ("LINK_ref_skill".into(), "DIS_skill".into()),
                        TextureOverride { tex: skill, src: None },
                    );
                } else if let Some(crop_idx) = state.skill_crop_idx {
                    ov.scoped_crop_idx0.insert(("LINK_ref_skill".into(), "DIS_skill".into()), crop_idx);
                } else {
                    // Explicit "none" skill hides the skill icon slot cleanly.
                    ov.scoped_visible.insert(("LINK_ref_skill".into(), "DIS_skill".into()), false);
                }
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "DIS_PAT_skill_limit".into()), false);
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "PAT_version".into()), false);
                ov.scoped_visible.insert(("LINK_ref_skill".into(), "C_SkillSeedData_control".into()), false);

                let (chara_anim, chara_frame) = if let Some(age) = state.last_skill_age {
                    if age < 0.7 {
                        ("A_start_skill_in", (age * 60.0).min(42.0))
                    } else if age < 1.2 {
                        ("A_start_skill_out", ((age - 0.7) * 60.0).min(30.0))
                    } else {
                        ("A_in_1", 20.0)
                    }
                } else {
                    ("A_in_1", 20.0)
                };
                render_layer(
                    fb,
                    p01,
                    [scene.width, scene.height],
                    layer,
                    Some(chara_anim),
                    chara_frame,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }

        let in_clear_celebration = state.song_finish_age.is_some_and(|a| a < phase1_dur)
            && (state.is_all_justice || state.is_full_combo);

        if !in_result
            && !in_clear_celebration
            && state.show_avatar
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_Avatar")
        {
            let mut ov = SurfRideOverrides::default();
            let av_layer = p01.find_layer("L_Common_Avatar_00").map(|(_, l)| l);
            let miss_max_f = av_layer.map_or(60.0, |l| anim_max_frame(l, "017_Miss_00").max(1.0));
            let miss_dur = miss_max_f / 60.0;
            let (avatar_motion, avatar_frame) = if let Some(finish_age) = state.song_finish_age {
                let anim = if state.is_all_justice {
                    "026_AJ_00"
                } else if state.is_full_combo {
                    "027_FC_00"
                } else if state.gauge_blocks >= 3.0 {
                    "002_Joy_00"
                } else {
                    "029_Failure_00"
                };
                let frame = if anim == "002_Joy_00" {
                    av_layer.map_or(0.0, |l| loop_anim_frame(l, anim, finish_age))
                } else {
                    (finish_age * 60.0).max(0.0)
                };
                (anim, frame)
            } else if !state.playing {
                let anim = "001_Default_loop";
                let frame = av_layer.map_or(0.0, |l| loop_anim_frame(l, anim, state.anim_time));
                (anim, frame)
            } else if state.song_time < 0.0 {
                let intro_f = (state.song_time + 2.2) * 60.0;
                let start_max = av_layer.map_or(50.0, |l| anim_max_frame(l, "019_Play_Start_00").max(1.0));
                if intro_f >= 0.0 && intro_f < start_max {
                    ("019_Play_Start_00", intro_f)
                } else {
                    let anim = "001_Default_loop";
                    let frame = av_layer.map_or(0.0, |l| loop_anim_frame(l, anim, state.anim_time));
                    (anim, frame)
                }
            } else if state.miss > 0 && state.last_miss_age < miss_dur {
                ("017_Miss_00", (state.last_miss_age * 60.0).clamp(0.0, miss_max_f))
            } else {
                let combo_pct = if state.total_notes > 0 {
                    (u64::from(state.current_combo) * 100) / u64::from(state.total_notes)
                } else {
                    0
                };
                let anim = if combo_pct >= 75 {
                    "014_Play_02"
                } else if combo_pct >= 50 {
                    "013_Play_01"
                } else if combo_pct >= 25 {
                    "008_Play_00"
                } else {
                    "030_Play_04"
                };
                let frame = av_layer.map_or(0.0, |l| loop_anim_frame(l, anim, state.anim_time));
                (anim, frame)
            };
            ov.ref_anims.insert("LINK_ref_Avatar".into(), (avatar_motion.into(), avatar_frame));
            let (wrapper_anim, wrapper_frame) = if let Some(finish_age) = state.song_finish_age {
                let max_f = anim_max_frame(layer, "A_Avatar_out").max(80.0);
                ("A_Avatar_out", (finish_age * 60.0).min(max_f))
            } else if state.playing && state.song_time < 0.0 && state.song_time >= -2.2 {
                let max_f = anim_max_frame(layer, "A_Avatar_in").max(35.0);
                ("A_Avatar_in", ((state.song_time + 2.2) * 60.0).min(max_f))
            } else {
                ("A_Avatar_loop", loop_anim_frame(layer, "A_Avatar_loop", state.anim_time))
            };
            render_layer(
                fb,
                p01,
                [scene.width, scene.height],
                layer,
                Some(wrapper_anim),
                wrapper_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        // 5. `L_Playing_player` + `L_CHU_UI_Common_Rating_00`.
        if let Some(pd) = &self.player_data
            && let Some((scene, layer)) = pd.find_layer("L_Playing_player") {
                let mut ov = SurfRideOverrides::default();
                if let Some(np) = state.nameplate_tex {
                    ov.textures.insert("C_nameplate_dummy".into(), TextureOverride { tex: np, src: None });
                }
                if let Some(trophy) = state.trophy_tex {
                    // Dual-row `608x148` trophy atlases pack the primary banner in the top `608x72`.
                    let src = (trophy.height > 100 && trophy.width >= 500).then_some((0.0, 0.0, trophy.width as f32, 72.0));
                    ov.textures.insert(
                        "C_player_character_title_rank".into(),
                        TextureOverride { tex: trophy, src },
                    );
                    ov.visible.insert("C_player_character_title_rank".into(), true);
                } else if !state.trophy_text.trim().is_empty() {
                    // Use the built-in rarity plate crop on `C_player_character_title_rank` for text trophies.
                    ov.visible.insert("C_player_character_title_rank".into(), true);
                    ov.crop_idx0.insert(
                        "C_player_character_title_rank".into(),
                        (state.trophy_rare_type as i32).clamp(0, 10),
                    );
                } else {
                    ov.visible.insert("C_player_character_title_rank".into(), false);
                }
                if let Some(icon) = state.chara_icon_tex {
                    ov.textures.insert("C_character_dmy".into(), TextureOverride { tex: icon, src: None });
                }

                ov.texts.insert("T_player_name".into(), state.player_name.to_owned());
                let team_trimmed = state.player_team.trim();
                ov.visible.insert("C_teamemblem".into(), !team_trimmed.is_empty());
                ov.texts.insert("T_team_name".into(), team_trimmed.to_owned());
                // Hide ticket/emblem/rating-up sparkle overlays for a clean chart preview.
                ov.visible.insert("C_ticket".into(), false);
                ov.visible.insert("C_emblem".into(), false);
                ov.visible.insert("C_OM_emblem".into(), false);
                ov.visible.insert("C_rating_eff_top_up".into(), false);
                ov.visible.insert("C_star".into(), false);
                ov.visible.insert("C_no_disp".into(), false);
                ov.visible.insert("C_player_level_num".into(), true);
                ov.numbers.insert("C_player_level_num".into(), NumberOverride::Int(u64::from(state.player_level)));

                // Drive `L_CHU_UI_Common_Rating_00` color tier via `A_rating_change_color`.
                let tier_frame = rating_to_color_frame(state.player_rating);
                ov.ref_anims
                    .insert("LINK_Ref_player_rating".into(), ("A_rating_change_color".into(), tier_frame));
                let r_ov = NumberOverride::FixedDecimal { value: state.player_rating.max(0.0), frac_digits: 2 };
                for num_name in [
                    "C_player_rating_num_co",
                    "C_player_rating_num_br",
                    "C_player_rating_num_si",
                    "C_player_rating_num_go",
                    "C_player_rating_num_pl",
                    "C_player_rating_num_rainbow",
                    "C_player_rating_num_kiwami",
                ] {
                    ov.scoped_numbers.insert(("LINK_Ref_player_rating".into(), num_name.into()), r_ov);
                }

                let (player_anim, player_frame) = if state.player_rating >= 16.0 {
                    ("A_rating_color_ef_loop", loop_anim_frame(layer, "A_rating_color_ef_loop", state.anim_time))
                } else {
                    ("A_level_disp", 1.0)
                };
                render_layer(
                    fb,
                    pd,
                    [scene.width, scene.height],
                    layer,
                    Some(player_anim),
                    player_frame,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }

        if state.playing && state.song_time < 0.0 && state.song_time >= -2.2
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_start")
        {
            let start_t = state.song_time + 2.2;
            let mut ov = SurfRideOverrides::default();
            ov.crop_idx0.insert("PAT_difficulty".into(), diff_crop);
            ov.crop_idx0.insert("C_start_tracks_num".into(), (state.track_number.saturating_sub(1).min(8)) as i32);
            ov.numbers.insert("NUM_ClearBlock".into(), NumberOverride::Int(3));
            ov.visible.insert("C_start_course_condition_head".into(), false);
            let (anim, frame) = if start_t < 1.35 {
                let max_f = anim_max_frame(layer, "A_in").max(60.0);
                ("A_in", (start_t * 60.0).min(max_f))
            } else {
                let max_f = anim_max_frame(layer, "A_out").max(45.0);
                ("A_out", ((start_t - 1.35) * 60.0).min(max_f))
            };
            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some(anim),
                frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        if !in_result
            && let Some(finish_age) = state.song_finish_age
            && finish_age < phase1_dur
            && (state.is_all_justice || state.is_full_combo)
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_clear")
        {
            let mut ov = SurfRideOverrides::default();
            let (anim, av_motion) = if state.is_all_justice {
                ("A_perfect_action", "026_AJ_00")
            } else {
                ("A_fullcombo_action", "027_FC_00")
            };
            let clear_frame = (finish_age * 60.0).min(anim_max_frame(layer, anim).max(120.0));
            ov.ref_anims.insert("LINK_ref_Avatar_00".into(), (av_motion.into(), (finish_age * 60.0).max(0.0)));
            if !state.show_avatar {
                ov.visible.insert("Avatar_POS_head".into(), false);
            }
            render_layer(
                fb,
                &self.playing_00,
                [scene.width, scene.height],
                layer,
                Some(anim),
                clear_frame,
                viewport,
                self,
                &ov,
                &mut text_slots,
            );
        }

        text_slots
    }

    fn render_result_screen(
        &self,
        fb: &mut Framebuffer,
        viewport: [f32; 4],
        state: &ChunithmHudState<'_>,
        res_age: f32,
        text_slots: &mut Vec<SurfRideTextSlot>,
    ) {
        let cleared = state.gauge_blocks >= 3.0;
        let res_frame = (res_age * 60.0).max(0.0);

        // Full-screen authentic CHUNITHM common background (`L_Background_Default`) replacing
        // the 3D gameplay stage across both Phase 2 (CLEAR celebration) and Phase 3 (result cards).
        if let Some(bk) = &self.common_bk
            && let Some((scene, layer)) = bk.find_layer("L_Background_Default")
        {
            let ov = SurfRideOverrides::default();
            let bg_loop = loop_anim_frame(layer, "A_loop", state.anim_time);
            render_layer(
                fb,
                bk,
                [scene.width, scene.height],
                layer,
                Some("A_loop"),
                bg_loop,
                viewport,
                self,
                &ov,
                text_slots,
            );
        }

        // Phase 2 & 3 backdrop: `L_Result_BG` plays from frame 0 (narrow horizontal band during
        // `C L E A R` -> white flash at 60..80 -> expands to full 650px result backdrop at 100..150).
        if let Some(r00) = &self.result_00 {
            if let Some((scene, layer)) = r00.find_layer("L_Result_BG") {
                let ov = SurfRideOverrides::default();
                let (anim, bg_end) = if cleared {
                    ("A_success_00_in", 150.0_f32)
                } else {
                    ("A_failed_in", 130.0_f32)
                };
                render_layer(
                    fb,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some(anim),
                    res_frame.min(bg_end),
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
            }

            // Phase 3 right-side character (`L_Result_chara`) uses its native 60fps timeline
            // (`A_in_0` keyframes at `[0, 150, 170]`), sliding in cleanly right as `L_Result_BG`
            // finishes expanding at frame 150.
            if res_frame >= 150.0
                && let Some((scene, layer)) = r00.find_layer("L_Result_chara")
            {
                let mut ov = SurfRideOverrides::default();
                if let Some(bust) = state.chara_bust_tex {
                    ov.textures.insert("C_chara_body".into(), TextureOverride { tex: bust, src: None });
                }
                ov.visible.insert("C_emote_body".into(), false);
                let max_f = anim_max_frame(layer, "A_in_0").max(170.0);
                render_layer(
                    fb,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some("A_in_0"),
                    res_frame.min(max_f),
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
            }
        }

        // Phase 3 staggered result cards (`CHU_UI_Result_01_v10`), paced to the arcade 60fps
        // SurfRide timeline and evaluated smoothly at 120 FPS.
        if let Some(r01) = &self.result_01 {
            // 1. SCORE card enters first after `L_Result_BG` finishes expanding (`res_frame >= 155`).
            if res_frame >= 155.0
                && let Some((scene, layer)) = r01.find_layer("L_Result_sco_score")
            {
                let score_f = res_frame - 155.0;
                let mut ov = SurfRideOverrides::default();
                let show_new_record = state.score > 0;
                ov.visible.insert("C_new_base_v250".into(), show_new_record);
                let score_num = NumberOverride::Int(u64::from(state.score));
                let score_tier = if state.score >= 1_007_500 {
                    "NUM_Score_Platinum"
                } else if state.score >= 1_000_000 {
                    "NUM_Score_Gold"
                } else if state.score >= 975_000 {
                    "NUM_Score_Silver"
                } else if state.score >= 900_000 {
                    "NUM_Score_Broze"
                } else {
                    "NUM_Score_Normal"
                };
                for n in [
                    "NUM_Score_Normal",
                    "NUM_Score_Broze",
                    "NUM_Score_Silver",
                    "NUM_Score_Gold",
                    "NUM_Score_Platinum",
                ] {
                    ov.scoped_visible.insert(("LINK_ref_Result_socre".into(), n.into()), n == score_tier);
                    ov.scoped_numbers.insert(("LINK_ref_Result_socre".into(), n.into()), score_num);
                }
                ov.scoped_visible
                    .insert(("LINK_ref_Result_socre".into(), "C_high_score_head".into()), show_new_record);
                ov.scoped_numbers
                    .insert(("LINK_ref_Result_socre".into(), "C_high_score_num".into()), score_num);
                ov.scoped_visible
                    .insert(("LINK_ref_Result_socre".into(), "C_high_socre_num_difference".into()), false);
                ov.scoped_visible
                    .insert(("LINK_ref_Result_socre".into(), "C_high_socre_same_plate1".into()), false);
                ov.scoped_visible
                    .insert(("LINK_ref_Result_socre".into(), "C_score_new_record".into()), show_new_record);
                let sc_max = r01.find_layer("L_Result_score").map_or(40.0, |(_, l)| anim_max_frame(l, "A_score_in").max(40.0));
                ov.ref_anims.insert("LINK_ref_Result_socre".into(), ("A_score_in".into(), score_f.min(sc_max)));
                if show_new_record && score_f >= sc_max {
                    let nr_max = r01
                        .find_layer("L_Result_score")
                        .map_or(100.0, |(_, l)| anim_max_frame(l, "A_score_new_record").max(100.0));
                    ov.ref_overlay_anims.insert(
                        "LINK_ref_Result_socre".into(),
                        ("A_score_new_record".into(), (score_f - sc_max).min(nr_max)),
                    );
                }
                let max_f = anim_max_frame(layer, "A_score_in").max(5.0);
                render_layer(
                    fb,
                    r01,
                    [scene.width, scene.height],
                    layer,
                    Some("A_score_in"),
                    score_f.min(max_f),
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
            }

            // 2. RANK card + glowing swirl & rank stamp (`res_frame >= 205`), looping cleanly
            //    after the entrance animation finishes.
            if res_frame >= 205.0
                && let Some((scene, layer)) = r01.find_layer("L_Result_sco_rank")
            {
                let rank_f = res_frame - 205.0;
                let mut ov = SurfRideOverrides::default();
                ov.visible.insert("new_base".into(), false);
                ov.scoped_visible.insert(("LINK_ref_Result_rank".into(), "C_BG_control_00".into()), false);
                ov.scoped_visible.insert(("LINK_ref_Result_rank".into(), "Cast_17211".into()), false);
                let rank_anim = score_to_rank_anim(state.score);
                let rk_max = r01.find_layer("L_Result_rank").map_or(60.0, |(_, l)| anim_max_frame(l, rank_anim).max(60.0));
                if rank_f <= rk_max {
                    ov.ref_anims.insert("LINK_ref_Result_rank".into(), (rank_anim.into(), rank_f));
                } else {
                    let loop_anim = score_to_rank_loop_anim(state.score);
                    let lp_max = r01.find_layer("L_Result_rank").map_or(120.0, |(_, l)| anim_max_frame(l, loop_anim).max(1.0));
                    ov.ref_anims.insert(
                        "LINK_ref_Result_rank".into(),
                        (loop_anim.into(), (rank_f - rk_max).rem_euclid(lp_max)),
                    );
                }
                let max_f = anim_max_frame(layer, "A_score_in").max(5.0);
                render_layer(
                    fb,
                    r01,
                    [scene.width, scene.height],
                    layer,
                    Some("A_score_in"),
                    rank_f.min(max_f),
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
            }

            // 3. CLEAR card (left) + MAX COMBO card (right) + JUDGE (`res_frame >= 290`).
            if res_frame >= 290.0 {
                let combo_f = res_frame - 290.0;
                let filled_stocks = (state.gauge_blocks.floor() as u64).min(12);
                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_clear") {
                    let mut ov = SurfRideOverrides::default();
                    ov.numbers.insert("C_score_max_clear_num_top".into(), NumberOverride::Int(filled_stocks));
                    ov.numbers.insert("C_score_max_clear_num_bottom".into(), NumberOverride::Int(3));
                    ov.visible.insert("DIS_clear_hyphen".into(), false);
                    let max_f = anim_max_frame(layer, "A_score_in").max(30.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        combo_f.min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_combo") {
                    let mut ov = SurfRideOverrides::default();
                    ov.numbers.insert("C_score_max_combo_num".into(), NumberOverride::Int(u64::from(state.max_combo)));
                    let max_f = anim_max_frame(layer, "A_score_in").max(30.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        combo_f.min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_judge") {
                    let mut ov = SurfRideOverrides::default();
                    ov.scoped_numbers.insert(
                        ("C_judge_00".into(), "C_judge_00_num".into()),
                        NumberOverride::Int(u64::from(state.justice_critical)),
                    );
                    ov.scoped_numbers.insert(
                        ("C_judge_01".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.justice)),
                    );
                    ov.scoped_numbers.insert(
                        ("C_judge_02".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.attack)),
                    );
                    ov.scoped_numbers.insert(
                        ("C_judge_03".into(), "C_judge_01_num".into()),
                        NumberOverride::Int(u64::from(state.miss)),
                    );
                    ov.numbers.insert("NUM_Fast".into(), NumberOverride::Int(u64::from(state.fast)));
                    ov.numbers.insert("NUM_Late".into(), NumberOverride::Int(u64::from(state.late)));
                    let max_f = anim_max_frame(layer, "A_score_in").max(17.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        combo_f.min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }

                if res_frame >= 325.0
                    && let Some((scene, layer)) = r01.find_layer("L_Result_sco_award")
                {
                    let award_f = res_frame - 325.0;
                    // Left lamp: CLEAR / skill clear badge over `L_Result_sco_clear`.
                    if cleared {
                        let mut ov = SurfRideOverrides::default();
                        ov.visible.insert("C_sco_new".into(), false);
                        ov.visible.insert("C_sco_full_chain_head".into(), false);
                        ov.visible.insert("C_sco_full_chain_OM_head".into(), false);
                        ov.visible.insert("C_sco_award_all_AJC_pos".into(), false);
                        ov.visible.insert("C_sco_award_all_perfect_pos".into(), false);
                        ov.visible.insert("C_sco_award_all_full_combo_pos".into(), false);
                        let max_f = anim_max_frame(layer, "A_in_clear").max(63.0);
                        render_layer(
                            fb,
                            r01,
                            [scene.width, scene.height],
                            layer,
                            Some("A_in_clear"),
                            award_f.min(max_f),
                            viewport,
                            self,
                            &ov,
                            text_slots,
                        );
                    }

                    // Right lamp: AJC / ALL JUSTICE / FULL COMBO badge over `L_Result_sco_combo`.
                    let right_award = if state.is_all_justice_critical {
                        Some("A_in_AJC")
                    } else if state.is_all_justice {
                        Some("A_in_perfect")
                    } else if state.is_full_combo {
                        Some("A_in_fullcombo")
                    } else {
                        None
                    };
                    if let Some(award_anim) = right_award {
                        let mut ov = SurfRideOverrides::default();
                        ov.visible.insert("C_sco_new".into(), false);
                        ov.visible.insert("C_sco_clear_head".into(), false);
                        ov.visible.insert("C_sco_full_chain_head".into(), false);
                        ov.visible.insert("C_sco_full_chain_OM_head".into(), false);
                        let max_f = anim_max_frame(layer, award_anim).max(73.0);
                        render_layer(
                            fb,
                            r01,
                            [scene.width, scene.height],
                            layer,
                            Some(award_anim),
                            award_f.min(max_f),
                            viewport,
                            self,
                            &ov,
                            text_slots,
                        );
                    }
                }
            }

            // 4. RATING + VERSION OVER POWER + CHARACTER RANK (`res_frame >= 370`).
            if res_frame >= 370.0 {
                let detail_f = res_frame - 370.0;
                let active_tier = rating_to_result_cast_name(state.player_rating);

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_rating") {
                    let mut ov = SurfRideOverrides::default();
                    let r_ov = NumberOverride::FixedDecimal { value: state.player_rating.max(0.0), frac_digits: 2 };
                    for cast_name in RESULT_RATING_TIERS {
                        ov.visible.insert(cast_name.into(), cast_name == active_tier);
                        ov.numbers.insert(cast_name.into(), r_ov);
                    }
                    ov.visible.insert("C_hide".into(), false);
                    ov.visible.insert("C_rating_arrow".into(), false);
                    ov.visible.insert("L_Result_sco_rating_small_num".into(), false);
                    let max_f = anim_max_frame(layer, "A_score_in").max(10.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        detail_f.min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }

                if let Some((scene, layer)) = r01.find_layer("L_Result_sco_ver_overpower") {
                    let mut ov = SurfRideOverrides::default();
                    let bonus = if state.is_all_justice_critical {
                        1.25_f32
                    } else if state.is_all_justice {
                        1.0_f32
                    } else if state.is_full_combo {
                        0.5_f32
                    } else {
                        0.0_f32
                    };
                    let op_val = (state.player_rating.max(0.0) * 5.0 + bonus).max(0.0);
                    let op_ov = NumberOverride::FixedDecimal { value: op_val, frac_digits: 2 };
                    for cast_name in RESULT_RATING_TIERS {
                        ov.visible.insert(cast_name.into(), cast_name == active_tier);
                        ov.numbers.insert(cast_name.into(), op_ov);
                    }
                    ov.visible.insert("L_Result_sco_percent_font_head".into(), false);
                    ov.visible.insert("L_Result_sco_rating_small_num".into(), false);
                    ov.visible.insert("C_rating_arrow".into(), false);
                    ov.visible.insert("C_hide".into(), false);
                    ov.visible.insert("L_verop_logo".into(), false);
                    let max_f = anim_max_frame(layer, "A_score_in").max(30.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        detail_f.min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }

                if let Some((scene, layer)) = r01.find_layer("L_Result_chara_flv") {
                    let mut ov = SurfRideOverrides::default();
                    ov.visible.insert("DIS_max".into(), false);
                    ov.visible.insert("C_arrow".into(), false);
                    ov.visible.insert("NUM_chara_flvgauge_up".into(), false);
                    ov.numbers.insert("NUM_chara_flvgauge".into(), NumberOverride::Int(u64::from(state.player_level.max(1))));
                    ov.crop_idx0.insert("C_chara_flvgauge_body".into(), 1);
                    ov.width.insert("C_chara_flvgauge_body".into(), 364.0);
                    ov.fill_ratio_x
                        .insert("C_chara_flvgauge_body".into(), (state.gauge_blocks / 12.0).clamp(0.15, 1.0));
                    ov.texts.insert("TXT_charal_name".into(), String::new());
                    let max_f = anim_max_frame(layer, "A_score_in").max(150.0);
                    render_layer(
                        fb,
                        r01,
                        [scene.width, scene.height],
                        layer,
                        Some("A_score_in"),
                        (detail_f + 135.0).min(max_f),
                        viewport,
                        self,
                        &ov,
                        text_slots,
                    );
                }
            }
        }

        // Phase 2 clear/fail banner (`L_Result_success`): plays on its own from frame 0 and exits
        // completely once `A_success_00_in` (121f) / `A_failed_in` (100f) finishes.
        if let Some(r00) = &self.result_00
            && let Some((scene, layer)) = r00.find_layer("L_Result_success")
        {
            let anim = if cleared { "A_success_00_in" } else { "A_failed_in" };
            let max_f = anim_max_frame(layer, anim).max(100.0);
            if res_frame < max_f {
                let mut ov = SurfRideOverrides::default();
                ov.visible.insert("C_Tournament".into(), false);
                render_layer(
                    fb,
                    r00,
                    [scene.width, scene.height],
                    layer,
                    Some(anim),
                    res_frame,
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
            }
        }
    }
}

impl SurfRideTextureResolver for ChunithmSurfRideHud {
    fn resolve_texture(&self, name: &str) -> Option<&GpuTexture> {
        self.textures.get(name)
    }

    fn resolve_masked_crop(
        &self,
        tex0: &str,
        crop0: [f32; 4],
        tex1: &str,
        crop1: [f32; 4],
        additive: bool,
    ) -> Option<&GpuTexture> {
        let key = MaskedCropKey::new(tex0, crop0, tex1, crop1, additive);
        self.masked_textures.get(&key)
    }

    fn resolve_project(&self, scene_name: &str) -> Option<&SrdProject> {
        if self.playing_00.name == scene_name || self.playing_00.scenes.iter().any(|s| s.name == scene_name) {
            Some(&self.playing_00)
        } else if self.playing_01.as_ref().is_some_and(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name)) {
            self.playing_01.as_ref()
        } else if self.player_data.as_ref().is_some_and(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name)) {
            self.player_data.as_ref()
        } else if self.common_bk.as_ref().is_some_and(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name)) {
            self.common_bk.as_ref()
        } else if self.result_00.as_ref().is_some_and(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name)) {
            self.result_00.as_ref()
        } else if self.result_01.as_ref().is_some_and(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name)) {
            self.result_01.as_ref()
        } else {
            None
        }
    }
}

fn anim_max_frame(layer: &super::model::SrdLayer, anim_name: &str) -> f32 {
    layer
        .anim_index_by_name
        .get(anim_name)
        .and_then(|&idx| layer.animations.get(idx))
        .map_or(0.0, super::model::SrdAnimation::max_frame)
}

fn loop_anim_frame(layer: &super::model::SrdLayer, anim_name: &str, anim_time: f32) -> f32 {
    let max_f = anim_max_frame(layer, anim_name);
    if max_f > 1.0 {
        (anim_time * 60.0).rem_euclid(max_f)
    } else {
        0.0
    }
}

const fn score_to_rank_loop_anim(score: u32) -> &'static str {
    if score >= 975_000 {
        "A_loop_sss"
    } else if score >= 900_000 {
        "A_loop_aaa"
    } else {
        "A_loop_bbb"
    }
}

const fn score_to_rank_anim(score: u32) -> &'static str {
    if score >= 1_009_000 {
        "A_in_sss_plus"
    } else if score >= 1_007_500 {
        "A_in_sss"
    } else if score >= 1_005_000 {
        "A_in_ss_plus"
    } else if score >= 1_000_000 {
        "A_in_ss"
    } else if score >= 990_000 {
        "A_in_s_plus"
    } else if score >= 975_000 {
        "A_in_s"
    } else if score >= 950_000 {
        "A_in_aaa"
    } else if score >= 925_000 {
        "A_in_aa"
    } else if score >= 900_000 {
        "A_in_a"
    } else if score >= 800_000 {
        "A_in_bbb"
    } else if score >= 700_000 {
        "A_in_bb"
    } else if score >= 600_000 {
        "A_in_b"
    } else if score >= 500_000 {
        "A_in_c"
    } else {
        "A_in_d"
    }
}

/// Maps Lumina difficulty (`0..=5`) to SurfRide `PAT_base_left`/`PAT_base_right` crop indices.
/// In `CHU_UI_playing_00_v11`: 0=Basic(green), 1=Advanced(orange), 2=Expert(red), 3=Master(purple),
/// 4=Ultima(crimson/black), 5=World's End(rainbow).
#[must_use]
const fn map_difficulty_to_srd_crop(diff: usize) -> i32 {
    match diff {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => 5,
    }
}

/// Parses `"14+"`, `"15"`, `"13.7"` into `(integer_level, has_plus)`.
#[must_use]
fn parse_level_display(level_text: &str) -> (u64, bool) {
    let trimmed = level_text.trim();
    let has_plus = trimmed.ends_with('+');
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    let num = digits.parse::<u64>().unwrap_or(14);
    (num, has_plus)
}

/// Maps CHUNITHM player rating to `L_CHU_UI_Common_Rating_00 :: A_rating_change_color` frame index.
#[must_use]
fn rating_to_color_frame(rating: f32) -> f32 {
    if rating >= 18.0 {
        10.0
    } else if rating >= 17.0 {
        9.0
    } else if rating >= 16.0 {
        8.0
    } else if rating >= 15.25 {
        7.0
    } else if rating >= 14.5 {
        6.0
    } else if rating >= 13.25 {
        5.0
    } else if rating >= 12.0 {
        4.0
    } else if rating >= 10.0 {
        3.0
    } else if rating >= 7.0 {
        2.0
    } else if rating >= 4.0 {
        1.0
    } else {
        0.0
    }
}

const RESULT_RATING_TIERS: [&str; 11] = [
    "L_Result_sco_rating_num_co_bule",
    "L_Result_sco_rating_num_co_green",
    "L_Result_sco_rating_num_co_orange",
    "L_Result_sco_rating_num_co_red",
    "L_Result_sco_rating_num_co_purple",
    "L_Result_sco_rating_num_br",
    "L_Result_sco_rating_num_si",
    "L_Result_sco_rating_num_go",
    "L_Result_sco_rating_num_pl",
    "L_Result_sco_rating_num_rainbow",
    "L_Result_sco_rating_num_kiwami",
];

fn sample_crop_bilinear(tex: &Texture, crop: [f32; 4], u: f32, v: f32) -> [f32; 4] {
    let tw = tex.width.max(1) as f32;
    let th = tex.height.max(1) as f32;
    let cx0 = crop[0].clamp(0.0, tw - 1.0);
    let cy0 = crop[1].clamp(0.0, th - 1.0);
    let cx1 = crop[2].clamp(cx0 + 1.0, tw);
    let cy1 = crop[3].clamp(cy0 + 1.0, th);
    let fx = (cx0 + u * (cx1 - cx0) - 0.5).clamp(cx0, cx1 - 1.0);
    let fy = (cy0 + v * (cy1 - cy0) - 0.5).clamp(cy0, cy1 - 1.0);
    let x0 = fx.floor() as u32;
    let y0 = fy.floor() as u32;
    let x1 = (x0 + 1).min((cx1.ceil() as u32).saturating_sub(1)).min(tex.width - 1);
    let y1 = (y0 + 1).min((cy1.ceil() as u32).saturating_sub(1)).min(tex.height - 1);
    let tx = (fx - x0 as f32).clamp(0.0, 1.0);
    let ty = (fy - y0 as f32).clamp(0.0, 1.0);
    let px = |x: u32, y: u32| -> [f32; 4] {
        let i = ((y as usize) * (tex.width as usize) + (x as usize)) * 4;
        [
            f32::from(tex.rgba[i]) / 255.0,
            f32::from(tex.rgba[i + 1]) / 255.0,
            f32::from(tex.rgba[i + 2]) / 255.0,
            f32::from(tex.rgba[i + 3]) / 255.0,
        ]
    };
    let p00 = px(x0, y0);
    let p10 = px(x1, y0);
    let p01 = px(x0, y1);
    let p11 = px(x1, y1);
    std::array::from_fn(|c| {
        let top = p00[c] + (p10[c] - p00[c]) * tx;
        let bot = p01[c] + (p11[c] - p01[c]) * tx;
        top + (bot - top) * ty
    })
}

fn bake_masked_crop(
    tex0: &Texture,
    crop0: [f32; 4],
    tex1: &Texture,
    crop1: [f32; 4],
    additive: bool,
) -> Option<GpuTexture> {
    let w0 = (crop0[2] - crop0[0]).round().max(0.0) as u32;
    let h0 = (crop0[3] - crop0[1]).round().max(0.0) as u32;
    let w1 = (crop1[2] - crop1[0]).round().max(0.0) as u32;
    let h1 = (crop1[3] - crop1[1]).round().max(0.0) as u32;
    if w0 == 0 || h0 == 0 || w1 == 0 || h1 == 0 {
        return None;
    }
    let out_w = w0.max(w1).min(512);
    let out_h = h0.max(h1).min(512);

    let x1_start = (crop1[0].floor().max(0.0) as u32).min(tex1.width.saturating_sub(1));
    let y1_start = (crop1[1].floor().max(0.0) as u32).min(tex1.height.saturating_sub(1));
    let x1_end = (crop1[2].ceil().max(0.0) as u32).min(tex1.width);
    let y1_end = (crop1[3].ceil().max(0.0) as u32).min(tex1.height);
    let mut c1_has_alpha = false;
    'scan: for y in y1_start..y1_end {
        let row = (y as usize) * (tex1.width as usize);
        for x in x1_start..x1_end {
            if tex1.rgba[(row + x as usize) * 4 + 3] < 250 {
                c1_has_alpha = true;
                break 'scan;
            }
        }
    }

    let mut rgba = vec![0u8; (out_w as usize) * (out_h as usize) * 4];
    for y in 0..out_h {
        let v = (y as f32 + 0.5) / out_h as f32;
        for x in 0..out_w {
            let u = (x as f32 + 0.5) / out_w as f32;
            let p0 = sample_crop_bilinear(tex0, crop0, u, v);
            let p1 = sample_crop_bilinear(tex1, crop1, u, v);
            let (r, g, b, a) = if additive || c1_has_alpha {
                (p0[0] * p1[0], p0[1] * p1[1], p0[2] * p1[2], p0[3] * p1[3])
            } else {
                let luma = (p1[0] * 0.299 + p1[1] * 0.587 + p1[2] * 0.114).clamp(0.0, 1.0);
                (p0[0], p0[1], p0[2], p0[3] * luma)
            };
            let idx = ((y as usize) * (out_w as usize) + (x as usize)) * 4;
            rgba[idx] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
            rgba[idx + 3] = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }

    Some(GpuTexture::from_texture(Arc::new(Texture::from_rgba_2d(out_w, out_h, rgba))))
}

/// Maps CHUNITHM player rating to the color-tier `CNUM` cast inside `L_Result_sco_rating`.
#[must_use]
fn rating_to_result_cast_name(rating: f32) -> &'static str {
    if rating >= 18.0 {
        "L_Result_sco_rating_num_kiwami"
    } else if rating >= 17.0 {
        "L_Result_sco_rating_num_rainbow"
    } else if rating >= 16.0 {
        "L_Result_sco_rating_num_pl"
    } else if rating >= 15.25 {
        "L_Result_sco_rating_num_go"
    } else if rating >= 14.5 {
        "L_Result_sco_rating_num_si"
    } else if rating >= 13.25 {
        "L_Result_sco_rating_num_br"
    } else if rating >= 12.0 {
        "L_Result_sco_rating_num_co_purple"
    } else if rating >= 10.0 {
        "L_Result_sco_rating_num_co_red"
    } else if rating >= 7.0 {
        "L_Result_sco_rating_num_co_orange"
    } else if rating >= 4.0 {
        "L_Result_sco_rating_num_co_green"
    } else {
        "L_Result_sco_rating_num_co_bule"
    }
}
