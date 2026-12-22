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
use std::sync::{Arc, Mutex};

use crate::dds::Texture;
use crate::raster::{Framebuffer, GpuTexture};

use super::model::SrdProject;
use super::player::{
    MaskedCropKey, NumberOverride, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver,
    TextureOverride, bake_masked_crop, render_layer, render_layer_with_overlay,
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
    /// Equipped skill display name for the cut-in and result screen skill card.
    pub skill_name: &'a str,
    /// Raw CHUNITHM skill description (supports `$c[RRGGBBAA]...$c` color spans and `$n` line breaks).
    pub skill_detail: &'a str,
    /// `PAT_version` crop index (`0..=6`; `0` hides the version corner badge).
    pub skill_version: i32,
    /// Whether the skill displays the limit-counter frame (`DIS_PAT_skill_limit`).
    pub skill_use_limit: bool,
    /// Limit count shown in `DIS_NUM_limit` (`0` with `skill_use_limit` displays `DIS_infinity`).
    pub skill_use_num: u32,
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

/// Exact pre-chart intro timeline derived from `PlayMusicInfoObject` State 1 (skill cut-in) and
/// State 2 (`L_Playing_start` track banner) in `chusanApp.exe`, combined with the loaded `.srd`
/// animation lengths. Chart time runs from `-total_dur` to `0.0` before gameplay (State 3) begins.
#[derive(Debug, Clone, Copy)]
pub struct PreChartIntroTimeline {
    /// Offset from intro start (`song_time == -total_dur`) when `L_Playing_skill_*` begins (`0.5s`).
    pub skill_start: f32,
    /// Duration of `L_Playing_skill_character::A_skill_window_in` in seconds (`0.0` without a skill).
    pub skill_dur: f32,
    /// Offset from intro start when `L_Playing_start::A_in` begins.
    pub start_banner_start: f32,
    /// Duration of `L_Playing_start::A_in` in seconds.
    pub start_in_dur: f32,
    /// Hold duration between `L_Playing_start::A_in` and `A_out` (`0.5s` in `chusanApp.exe:0xD1C630`).
    pub start_hold_dur: f32,
    /// Duration of `L_Playing_start::A_out` in seconds.
    pub start_out_dur: f32,
    /// Total pre-chart intro duration in seconds.
    pub total_dur: f32,
}

/// Loaded SurfRide projects and their companion `texture/*.dds` atlases from a CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmSurfRideHud {
    pub playing_00: SrdProject,
    pub playing_01: Option<SrdProject>,
    pub player_data: Option<SrdProject>,
    pub avatar_pos: Option<SrdProject>,
    pub trophy_rank: Option<SrdProject>,
    pub version_logo: Option<SrdProject>,
    pub transition: Option<SrdProject>,
    pub common_bk: Option<SrdProject>,
    pub result_00: Option<SrdProject>,
    pub result_01: Option<SrdProject>,
    pub result_05: Option<SrdProject>,
    textures: HashMap<String, GpuTexture>,
    masked_cpu_textures: HashMap<String, Arc<Texture>>,
    masked_textures: Mutex<HashMap<MaskedCropKey, GpuTexture>>,
    /// Official default avatar accessory textures (`01100001`..=`01700001`, indexed `0..7`) matching
    /// `AvatarController::init` (`cat * 100_000 + 1_000_001`) in `chusanApp.exe`.
    default_avatar_accessories: [Option<GpuTexture>; 7],
    /// Authentic SEGA Kaku Gothic DB bitmap fonts (`A000/font/RFO_SEGAKAKUGOTHIC_DB_*pt.rfz`).
    rfo_fonts: Option<Arc<crate::rfo_font::RfoFontPack>>,
}

impl ChunithmSurfRideHud {
    #[must_use]
    pub const fn has_result_srd(&self) -> bool {
        self.result_00.is_some() && self.result_01.is_some()
    }

    /// Computes the exact pre-chart intro phase boundaries for `PlayMusicInfoObject` State 1 & 2.
    #[must_use]
    pub fn pre_chart_intro_timeline(&self, has_skill: bool) -> PreChartIntroTimeline {
        const PRE_SKILL_PAUSE: f32 = 0.5;
        const POST_SKILL_PAUSE: f32 = 0.5;
        const START_HOLD_PAUSE: f32 = 0.5;

        let (skill_start, skill_dur, start_banner_start) = if has_skill {
            let max_f = self
                .playing_00
                .find_layer("L_Playing_skill_character")
                .map_or(200.0, |(_, l)| anim_max_frame(l, "A_skill_window_in").max(60.0));
            let dur = max_f / 60.0;
            (PRE_SKILL_PAUSE, dur, PRE_SKILL_PAUSE + dur + POST_SKILL_PAUSE)
        } else {
            (0.0, 0.0, 0.0)
        };

        let (start_in_dur, start_out_dur) = self
            .playing_00
            .find_layer("L_Playing_start")
            .map_or((1.0, 0.75), |(_, l)| {
                let in_f = anim_max_frame(l, "A_in").max(20.0);
                let out_f = anim_max_frame(l, "A_out").max(20.0);
                (in_f / 60.0, out_f / 60.0)
            });

        let total_dur = start_banner_start + start_in_dur + START_HOLD_PAUSE + start_out_dur;
        PreChartIntroTimeline {
            skill_start,
            skill_dur,
            start_banner_start,
            start_in_dur,
            start_hold_dur: START_HOLD_PAUSE,
            start_out_dur,
            total_dur,
        }
    }

    /// Applies the official default avatar accessory overrides (`AvatarController::setAccessories`
    /// in `chusanApp.exe`) onto a referenced `L_Common_Avatar_00` cast (`LINK_ref_Avatar` or
    /// `LINK_ref_Avatar_00`). Hides empty/unused placeholder accessory casts (`PAT_FaceCover`,
    /// `PAT_item00`, `PAT_item01`, `PAT_back`, and `DMY_Front_Item`) so placeholder balloons,
    /// wisps, glasses, and the front banner never appear in gameplay.
    fn apply_default_avatar_accessories<'a>(&'a self, ov: &mut SurfRideOverrides<'a>, ref_cast: &str) {
        let scope = |cast: &str| (ref_cast.to_owned(), cast.to_owned());
        if let Some(wear) = &self.default_avatar_accessories[0] {
            ov.scoped_textures.insert(scope("PAT_Wear"), TextureOverride { tex: wear, src: None });
        }
        if let Some(head) = &self.default_avatar_accessories[1] {
            ov.scoped_textures.insert(scope("PAT_Head"), TextureOverride { tex: head, src: None });
        }
        if let Some(skin) = &self.default_avatar_accessories[3] {
            for cast in ["PAT_Skin", "PAT_Skin_Foot_00", "PAT_Skin_Foot_01"] {
                ov.scoped_textures.insert(scope(cast), TextureOverride { tex: skin, src: None });
            }
        }
        // Categories 3 (FaceCover), 5 (Item L/R), 6 (Front — explicitly NULL in gameplay), and
        // 7 (Back) default to empty transparent slots (`01300001`, `01500001`, `01600001`, `01700001`).
        for cast in ["PAT_FaceCover", "PAT_item00", "PAT_item01", "DMY_Front_Item", "PAT_back"] {
            ov.scoped_visible.insert(scope(cast), false);
        }
    }
    /// Applies the official `L_SkillData` icon overrides (`chusanApp.exe:0xc750f0`) onto a
    /// referenced skill icon cast (`LINK_ref_skill` or `LINK_ref_skillData`):
    /// - switches between `DIS_skill` and `DIS_PAT_skill_limit` based on `skill_use_limit`
    /// - populates `DIS_NUM_limit` or `DIS_infinity` when `skill_use_limit` is enabled
    /// - sets `PAT_version` when `skill_version > 0`
    /// - hides `C_SkillSeedData_control` (seed-only sub-tree).
    fn apply_skill_data_overrides<'a>(
        ov: &mut SurfRideOverrides<'a>,
        ref_cast: &str,
        state: &ChunithmHudState<'a>,
    ) {
        let scope = |cast: &str| (ref_cast.to_owned(), cast.to_owned());
        ov.scoped_visible.insert(scope("C_SkillSeedData_control"), false);

        if let Some(skill) = state.skill_tex {
            ov.scoped_textures.insert(scope("DIS_skill"), TextureOverride { tex: skill, src: None });
            ov.scoped_visible.insert(scope("DIS_skill"), true);
            ov.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
            ov.scoped_visible.insert(scope("DIS_NUM_limit"), false);
            ov.scoped_visible.insert(scope("DIS_infinity"), false);
        } else if let Some(crop_idx) = state.skill_crop_idx {
            if state.skill_use_limit {
                ov.scoped_visible.insert(scope("DIS_skill"), false);
                ov.scoped_visible.insert(scope("DIS_PAT_skill_limit"), true);
                ov.scoped_crop_idx0.insert(scope("DIS_PAT_skill_limit"), crop_idx);
                if state.skill_use_num > 0 {
                    ov.scoped_visible.insert(scope("DIS_NUM_limit"), true);
                    ov.scoped_numbers
                        .insert(scope("DIS_NUM_limit"), NumberOverride::Int(u64::from(state.skill_use_num)));
                    ov.scoped_visible.insert(scope("DIS_infinity"), false);
                } else {
                    ov.scoped_visible.insert(scope("DIS_NUM_limit"), false);
                    ov.scoped_visible.insert(scope("DIS_infinity"), true);
                }
            } else {
                ov.scoped_visible.insert(scope("DIS_skill"), true);
                ov.scoped_crop_idx0.insert(scope("DIS_skill"), crop_idx);
                ov.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
                ov.scoped_visible.insert(scope("DIS_NUM_limit"), false);
                ov.scoped_visible.insert(scope("DIS_infinity"), false);
            }
        } else {
            ov.scoped_visible.insert(scope("DIS_skill"), false);
            ov.scoped_visible.insert(scope("DIS_PAT_skill_limit"), false);
            ov.scoped_visible.insert(scope("DIS_NUM_limit"), false);
            ov.scoped_visible.insert(scope("DIS_infinity"), false);
        }

        let has_skill = state.skill_tex.is_some() || state.skill_crop_idx.is_some();
        if has_skill && state.skill_version > 0 {
            ov.scoped_visible.insert(scope("PAT_version"), true);
            ov.scoped_crop_idx0.insert(scope("PAT_version"), state.skill_version.clamp(0, 6));
        } else {
            ov.scoped_visible.insert(scope("PAT_version"), false);
        }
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
        let avatar_pos = std::fs::read(surfboard.join("common/commonAvatar/CHU_UI_Common_Avatar_Position_00.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let trophy_rank = std::fs::read(surfboard.join("common/trophyRank/CHU_UI_Character_title_rank_00_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let version_logo = std::fs::read(surfboard.join("common/versionLogo/CHU_UI_Common_VersionLogo_00.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));
        let transition = std::fs::read(surfboard.join("common/transition/CHU_UI_Transition_00_v10.srd"))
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
        let result_05 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_05_v10.srd"))
            .ok()
            .and_then(|b| SrdProject::parse(&b));

        // Load the 7 official default avatar accessory textures (`01100001`..=`01700001`) from
        // `A000/avatarAccessory/`, matching `AvatarController::init` (`cat * 100_000 + 1_000_001`).
        let default_avatar_accessories: [Option<GpuTexture>; 7] = std::array::from_fn(|idx| {
            let cat = idx + 1;
            let id = cat * 100_000 + 1_000_001;
            let path = data_dir
                .join("A000/avatarAccessory")
                .join(format!("avatarAccessory{id:08}"))
                .join(format!("CHU_UI_Avatar_Tex_{id:08}.dds"));
            let bytes = std::fs::read(&path).ok()?;
            Texture::dds_dimensions(&bytes)?;
            Some(GpuTexture::from_texture(Arc::new(Texture::from_dds_mips(&bytes, 3))))
        });

        let mut textures = HashMap::new();
        let search_dirs = [
            surfboard.join("texture"),
            surfboard.join("play/musicInfo/texture"),
            surfboard.join("play/musicInfoChara/texture"),
            surfboard.join("play/result/texture"),
            surfboard.join("common/playerData/texture"),
            surfboard.join("common/commonAvatar/texture"),
            surfboard.join("common/trophyRank/texture"),
            surfboard.join("common/versionLogo/texture"),
            surfboard.join("common/transition/texture"),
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
                "L_Playing_skill_background",
                "L_Playing_skill_background_3D",
                "L_Playing_skill_character",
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
        if let Some(ap) = &avatar_pos {
            collect_layer_tex(
                ap,
                &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00", "L_Mask_UpperBody"],
                &mut needed,
            );
        }
        if let Some(tr) = &trophy_rank {
            collect_layer_tex(
                tr,
                &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"],
                &mut needed,
            );
        }
        if let Some(vl) = &version_logo {
            collect_layer_tex(vl, &["L_CHU_UI_Common_VersionLogo_00"], &mut needed);
        }
        if let Some(tn) = &transition {
            collect_layer_tex(tn, &["L_Transition_eff"], &mut needed);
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
        if let Some(r05) = &result_05 {
            collect_layer_tex(r05, &["L_Result_gauge_eff"], &mut needed);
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

        let mut masked_cpu_textures: HashMap<String, Arc<Texture>> = HashMap::new();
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
                        masked_cpu_textures.entry(t0_name.to_owned()).or_insert_with(|| Arc::clone(t0_cpu));
                        for &c1 in &img.crops1 {
                            let Some((t1_name, r1)) = proj.resolve_crop(c1) else { continue };
                            let Some(t1_cpu) = cpu_textures.get(t1_name) else { continue };
                            masked_cpu_textures.entry(t1_name.to_owned()).or_insert_with(|| Arc::clone(t1_cpu));
                            let key = MaskedCropKey::new(t0_name, r0, t1_name, r1, additive, img.crop1_blend);
                            if masked_textures.contains_key(&key) {
                                continue;
                            }
                            if let Some(baked) = bake_masked_crop(t0_cpu, r0, t1_cpu, r1, additive, img.crop1_blend) {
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
                "L_Playing_skill_background",
                "L_Playing_skill_background_3D",
                "L_Playing_skill_character",
                "L_Common_Avatar_00",
            ],
        );
        if let Some(p01) = &playing_01 {
            bake_layer_masks(p01, &["L_Playing_character", "L_SkillData", "L_Playing_Avatar", "L_Common_Avatar_00"]);
        }
        if let Some(pd) = &player_data {
            bake_layer_masks(pd, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"]);
        }
        if let Some(ap) = &avatar_pos {
            bake_layer_masks(ap, &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00"]);
        }
        if let Some(tr) = &trophy_rank {
            bake_layer_masks(tr, &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"]);
        }
        if let Some(tn) = &transition {
            bake_layer_masks(tn, &["L_Transition_eff"]);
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
        if let Some(r05) = &result_05 {
            bake_layer_masks(r05, &["L_Result_gauge_eff"]);
        }

        let rfo_fonts = crate::rfo_font::RfoFontPack::load_from_data_dir(data_dir).map(Arc::new);

        Some(Self {
            playing_00,
            playing_01,
            player_data,
            avatar_pos,
            trophy_rank,
            version_logo,
            transition,
            common_bk,
            result_00,
            result_01,
            result_05,
            textures,
            masked_cpu_textures,
            masked_textures: Mutex::new(masked_textures),
            default_avatar_accessories,
            rfo_fonts,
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
        let has_skill = state.skill_crop_idx.is_some() || state.skill_tex.is_some();
        let intro = self.pre_chart_intro_timeline(has_skill);
        let intro_elapsed = if state.playing && state.song_time < 0.0 {
            let elapsed = state.song_time + intro.total_dur;
            (elapsed >= 0.0).then_some(elapsed)
        } else {
            None
        };
        // In `PlayMusicInfoObject`, `L_Playing_character` and `L_Playing_Avatar` stay hidden
        // during State 1 (the skill cut-in) and animate in starting at State 2 (`L_Playing_start`).
        let in_skill_cutin = intro_elapsed.is_some_and(|e| e < intro.start_banner_start);

        if in_result && let Some(finish_age) = state.song_finish_age {
            self.render_result_screen(fb, viewport, state, finish_age - phase1_dur, &mut text_slots);
        }

        // 0. Pre-chart skill activation cut-in (`PlayMusicInfoObject` State 1 in `chusanApp.exe`:
        //    `L_Playing_skill_background` + `_3D` + `_character` with `A_skill_window_in`).
        //    Drawn BEFORE the top HUD (`L_Playing_difficulty`, `L_Playing_gauge`, `L_Playing_music`,
        //    `L_Playing_player`) matching the `.srd` layer order so the top HUD always sits on top.
        if !in_result
            && has_skill
            && let Some(elapsed) = intro_elapsed
            && elapsed >= intro.skill_start
            && elapsed < intro.skill_start + intro.skill_dur
        {
            let skill_f = (elapsed - intro.skill_start) * 60.0;
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_background") {
                let ov = SurfRideOverrides::default();
                let max_f = anim_max_frame(layer, "A_skill_window_in").max(200.0);
                if skill_f < max_f {
                    render_layer(
                        fb,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &ov,
                        &mut text_slots,
                    );
                }
            }
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_background_3D") {
                let ov = SurfRideOverrides::default();
                let max_f = anim_max_frame(layer, "A_skill_window_in").max(190.0);
                if skill_f < max_f {
                    render_layer(
                        fb,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &ov,
                        &mut text_slots,
                    );
                }
            }
            if let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_skill_character") {
                let mut ov = SurfRideOverrides::default();
                if let Some(bust) = state.chara_bust_tex {
                    ov.textures.insert("DMY_character_main".into(), TextureOverride { tex: bust, src: None });
                }
                Self::apply_skill_data_overrides(&mut ov, "LINK_ref_skillData", state);
                ov.texts.insert("TXT_skill_name".into(), state.skill_name.to_owned());
                ov.texts.insert("TXT_skill_detail".into(), state.skill_detail.to_owned());
                let max_f = anim_max_frame(layer, "A_skill_window_in").max(200.0);
                if skill_f < max_f {
                    render_layer(
                        fb,
                        &self.playing_00,
                        [scene.width, scene.height],
                        layer,
                        Some("A_skill_window_in"),
                        skill_f,
                        viewport,
                        self,
                        &ov,
                        &mut text_slots,
                    );
                }
            }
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
            // Shift `T_music_artist` (`Y = [143, 159]`) below the `PAT_base_right` divider line
            // (`Y = 146`) so it sits cleanly in the `[150, 166]` artist strip aligned with the
            // jacket bottom (`Y = 167`).
            ov.pos_offset.insert("T_music_artist".into(), [0.0, 7.0]);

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

        // 4. `L_Playing_character` + `L_SkillData` (hidden during State 1 skill cut-in and on the
        //    result screen; animates in with `A_in_1` starting at State 2 `L_Playing_start`).
        if !in_result
            && !in_skill_cutin
            && let Some(p01) = &self.playing_01
            && let Some((scene, layer)) = p01.find_layer("L_Playing_character")
        {
            let mut ov = SurfRideOverrides::default();
            if let Some(bust) = state.chara_bust_tex {
                ov.textures.insert("C_character_bust".into(), TextureOverride { tex: bust, src: None });
            }
            Self::apply_skill_data_overrides(&mut ov, "LINK_ref_skill", state);
            let in_max = anim_max_frame(layer, "A_in_1").max(20.0);
            let chara_frame = if let Some(elapsed) = intro_elapsed {
                ((elapsed - intro.start_banner_start) * 60.0).clamp(0.0, in_max)
            } else {
                in_max
            };
            render_layer(
                fb,
                p01,
                [scene.width, scene.height],
                layer,
                Some("A_in_1"),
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
            && !in_skill_cutin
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
            } else if let Some(elapsed) = intro_elapsed {
                let banner_t = elapsed - intro.start_banner_start;
                let start_max = av_layer.map_or(50.0, |l| anim_max_frame(l, "019_Play_Start_00").max(1.0));
                let intro_f = banner_t * 60.0;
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
            self.apply_default_avatar_accessories(&mut ov, "LINK_ref_Avatar");
            let (wrapper_anim, wrapper_frame) = if let Some(finish_age) = state.song_finish_age {
                let max_f = anim_max_frame(layer, "A_Avatar_out").max(80.0);
                ("A_Avatar_out", (finish_age * 60.0).min(max_f))
            } else if let Some(elapsed) = intro_elapsed
                && elapsed >= intro.start_banner_start
            {
                let max_f = anim_max_frame(layer, "A_Avatar_in").max(35.0);
                let in_f = (elapsed - intro.start_banner_start) * 60.0;
                if in_f < max_f {
                    ("A_Avatar_in", in_f)
                } else {
                    ("A_Avatar_loop", loop_anim_frame(layer, "A_Avatar_loop", state.anim_time))
                }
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
                // Hide ticket/emblem overlays for a clean chart preview, while driving authentic
                // rating aura & sparkle casts (`C_rating_eff`, `C_rainbow_eff`, `C_rating_eff_top`).
                ov.visible.insert("C_ticket".into(), false);
                ov.visible.insert("C_emblem".into(), false);
                ov.visible.insert("C_OM_emblem".into(), false);
                ov.visible.insert("C_star".into(), false);
                ov.visible.insert("C_no_disp".into(), false);
                ov.visible.insert("C_player_level_num".into(), true);
                ov.numbers.insert("C_player_level_num".into(), NumberOverride::Int(u64::from(state.player_level)));

                let has_rating_aura = state.player_rating >= 13.25;
                ov.visible.insert("C_rating_eff".into(), has_rating_aura);
                ov.visible.insert("C_rainbow_eff".into(), state.player_rating >= 17.0);
                ov.visible.insert("C_rating_eff_top".into(), state.player_rating >= 15.25);
                ov.visible.insert("C_rating_eff_top_up".into(), state.player_rating >= 17.0);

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

                if has_rating_aura {
                    let eff_tier_frame = rating_to_aura_tier_frame(state.player_rating);
                    let loop_frame = loop_anim_frame(layer, "A_rating_color_ef_loop", state.anim_time);
                    render_layer_with_overlay(
                        fb,
                        pd,
                        [scene.width, scene.height],
                        layer,
                        Some("A_rating_change_eff"),
                        eff_tier_frame,
                        Some(("A_rating_color_ef_loop", loop_frame)),
                        viewport,
                        self,
                        &ov,
                        &mut text_slots,
                    );
                } else {
                    render_layer(
                        fb,
                        pd,
                        [scene.width, scene.height],
                        layer,
                        Some("A_level_disp"),
                        1.0,
                        viewport,
                        self,
                        &ov,
                        &mut text_slots,
                    );
                }

                // Trophy special shimmer & rotating star overlays (`CHU_UI_Character_title_rank_00_v10`).
                let has_trophy = state.trophy_tex.is_some() || !state.trophy_text.trim().is_empty();
                if has_trophy
                    && state.trophy_rare_type >= 3
                    && let Some(tr) = &self.trophy_rank
                    && let Some((tx, ty, tw, th)) = trophy_cast_scene_rect(layer)
                {
                    let vp_sx = viewport[2] / scene.width.max(1.0);
                    let vp_sy = viewport[3] / scene.height.max(1.0);
                    let screen_cx = viewport[0] + tx * vp_sx;
                    let screen_cy = viewport[1] + ty * vp_sy;
                    let screen_w = tw * vp_sx;
                    let screen_h = th * vp_sy;
                    let trophy_vp = [
                        screen_cx,
                        screen_cy,
                        screen_w * (1920.0 / 608.0),
                        screen_h * (1080.0 / 72.0),
                    ];
                    if let Some((tsc, tly)) = tr.find_layer("L_title_sp_effect_cmn") {
                        let mut tov = SurfRideOverrides::default();
                        tov.visible.insert("C_effect_sp_head".into(), false);
                        tov.visible.insert("C_effect_cmn_head".into(), true);
                        let lf = loop_anim_frame(tly, "A_loop", state.anim_time);
                        render_layer(
                            fb,
                            tr,
                            [tsc.width, tsc.height],
                            tly,
                            Some("A_loop"),
                            lf,
                            trophy_vp,
                            self,
                            &tov,
                            &mut text_slots,
                        );
                    }
                    if state.trophy_rare_type >= 4
                        && let Some((tsc, tly)) = tr.find_layer("L_title_sp_effect_00")
                    {
                        let tov = SurfRideOverrides::default();
                        let lf = loop_anim_frame(tly, "A_loop", state.anim_time);
                        render_layer(
                            fb,
                            tr,
                            [tsc.width, tsc.height],
                            tly,
                            Some("A_loop"),
                            lf,
                            trophy_vp,
                            self,
                            &tov,
                            &mut text_slots,
                        );
                    }
                    if state.trophy_rare_type >= 5
                        && let Some((tsc, tly)) = tr.find_layer("L_title_sp_effect_01")
                    {
                        let tov = SurfRideOverrides::default();
                        let lf = loop_anim_frame(tly, "A_loop", state.anim_time);
                        render_layer(
                            fb,
                            tr,
                            [tsc.width, tsc.height],
                            tly,
                            Some("A_loop"),
                            lf,
                            trophy_vp,
                            self,
                            &tov,
                            &mut text_slots,
                        );
                    }
                }
            }

        // 5b. Pre-chart track start banner (`PlayMusicInfoObject` State 2 in `chusanApp.exe`:
        //     `L_Playing_start::A_in` -> 500 ms hold -> `A_out`).
        if !in_result
            && let Some(elapsed) = intro_elapsed
            && elapsed >= intro.start_banner_start
            && let Some((scene, layer)) = self.playing_00.find_layer("L_Playing_start")
        {
            let banner_t = elapsed - intro.start_banner_start;
            let hold_end = intro.start_in_dur + intro.start_hold_dur;
            if banner_t < hold_end + intro.start_out_dur {
                let mut ov = SurfRideOverrides::default();
                ov.crop_idx0.insert("PAT_difficulty".into(), diff_crop);
                ov.crop_idx0.insert("C_start_tracks_num".into(), (state.track_number.saturating_sub(1).min(8)) as i32);
                ov.numbers.insert("NUM_ClearBlock".into(), NumberOverride::Int(3));
                ov.visible.insert("C_start_course_condition_head".into(), false);
                let (anim, frame) = if banner_t < hold_end {
                    let max_f = anim_max_frame(layer, "A_in").max(20.0);
                    ("A_in", (banner_t * 60.0).min(max_f))
                } else {
                    let max_f = anim_max_frame(layer, "A_out").max(20.0);
                    ("A_out", ((banner_t - hold_end) * 60.0).min(max_f))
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
            self.apply_default_avatar_accessories(&mut ov, "LINK_ref_Avatar_00");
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

        // 3D transition shutter wipe (`L_Transition_eff`) bridging gameplay into the result screen.
        if state.show_result_overlay
            && let Some(finish_age) = state.song_finish_age
            && let Some(tn) = &self.transition
            && let Some((scene, layer)) = tn.find_layer("L_Transition_eff")
        {
            let wipe_start = (phase1_dur - 0.16).max(0.0);
            let wipe_dur = 0.34_f32;
            if finish_age >= wipe_start && finish_age <= wipe_start + wipe_dur {
                let max_f = anim_max_frame(layer, "A_in_01").max(20.0);
                let wf = ((finish_age - wipe_start) / wipe_dur).clamp(0.0, 1.0) * max_f;
                let ov = SurfRideOverrides::default();
                render_layer(
                    fb,
                    tn,
                    [scene.width, scene.height],
                    layer,
                    Some("A_in_01"),
                    wf,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }
        }

        if let Some(fonts) = &self.rfo_fonts {
            for slot in &mut text_slots {
                if fonts.draw_text_slot(fb, viewport, slot, state.anim_time) {
                    slot.rendered_by_rfo = true;
                }
            }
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
                    ov.visible.insert("L_verop_logo".into(), self.version_logo.is_some());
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

                // Result skill card (`L_Result_player_info` + `L_Skill_num_gauge` + `L_SkillData`).
                if (state.skill_crop_idx.is_some() || state.skill_tex.is_some() || !state.skill_name.is_empty())
                    && let Some((scene, layer)) = r01.find_layer("L_Result_player_info")
                {
                    let mut ov = SurfRideOverrides::default();
                    Self::apply_skill_data_overrides(&mut ov, "LINK_ref_skillData", state);
                    ov.scoped_visible.insert(("C_SkillResult_ref".into(), "C_skill_num_minus".into()), false);
                    ov.scoped_visible.insert(("C_SkillResult_ref".into(), "C_death".into()), false);
                    ov.scoped_visible.insert(("C_SkillResult_ref".into(), "C_skill_num_plus".into()), true);
                    let skill_bonus = (state.gauge_blocks * 1000.0).round().max(0.0) as u64;
                    ov.scoped_numbers.insert(
                        ("C_SkillResult_ref".into(), "C_skill_num_plus".into()),
                        NumberOverride::Int(skill_bonus),
                    );
                    ov.texts.insert("TXT_skill_name".into(), state.skill_name.to_owned());
                    ov.texts.insert("TXT_skill_detail".into(), state.skill_detail.to_owned());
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

        // Phase 2 clear gauge burst effect (`L_Result_gauge_eff` in `CHU_UI_Result_05_v10.srd`).
        if cleared
            && let Some(r05) = &self.result_05
            && let Some((scene, layer)) = r05.find_layer("L_Result_gauge_eff")
        {
            let max_f = anim_max_frame(layer, "A_Block_inout").max(175.0);
            if res_frame < max_f {
                let ov = SurfRideOverrides::default();
                render_layer(
                    fb,
                    r05,
                    [scene.width, scene.height],
                    layer,
                    Some("A_Block_inout"),
                    res_frame,
                    viewport,
                    self,
                    &ov,
                    text_slots,
                );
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
    ) -> Option<GpuTexture> {
        self.resolve_masked_crop_mode(tex0, crop0, tex1, crop1, additive, 1)
    }

    fn resolve_masked_crop_mode(
        &self,
        tex0: &str,
        crop0: [f32; 4],
        tex1: &str,
        crop1: [f32; 4],
        additive: bool,
        crop1_blend: i16,
    ) -> Option<GpuTexture> {
        let key = MaskedCropKey::new(tex0, crop0, tex1, crop1, additive, crop1_blend);
        if let Ok(cache) = self.masked_textures.lock()
            && let Some(hit) = cache.get(&key)
        {
            return Some(hit.clone());
        }
        let (t0, t1) = (self.masked_cpu_textures.get(tex0)?, self.masked_cpu_textures.get(tex1)?);
        let baked = bake_masked_crop(t0, crop0, t1, crop1, additive, crop1_blend)?;
        if let Ok(mut cache) = self.masked_textures.lock() {
            if cache.len() >= 512 {
                cache.clear();
            }
            cache.insert(key, baked.clone());
        }
        Some(baked)
    }

    fn resolve_project(&self, scene_name: &str) -> Option<&SrdProject> {
        let matches = |p: &SrdProject| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name);
        if matches(&self.playing_00) {
            Some(&self.playing_00)
        } else if self.playing_01.as_ref().is_some_and(matches) {
            self.playing_01.as_ref()
        } else if self.player_data.as_ref().is_some_and(matches) {
            self.player_data.as_ref()
        } else if self.avatar_pos.as_ref().is_some_and(matches) {
            self.avatar_pos.as_ref()
        } else if self.trophy_rank.as_ref().is_some_and(matches) {
            self.trophy_rank.as_ref()
        } else if self.version_logo.as_ref().is_some_and(matches) {
            self.version_logo.as_ref()
        } else if self.transition.as_ref().is_some_and(matches) {
            self.transition.as_ref()
        } else if self.common_bk.as_ref().is_some_and(matches) {
            self.common_bk.as_ref()
        } else if self.result_00.as_ref().is_some_and(matches) {
            self.result_00.as_ref()
        } else if self.result_01.as_ref().is_some_and(matches) {
            self.result_01.as_ref()
        } else if self.result_05.as_ref().is_some_and(matches) {
            self.result_05.as_ref()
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

/// Maps CHUNITHM player rating to `L_Playing_player :: A_rating_change_eff` tier frame (`0..=5`).
#[must_use]
fn rating_to_aura_tier_frame(rating: f32) -> f32 {
    if rating >= 18.0 {
        5.0
    } else if rating >= 17.0 {
        4.0
    } else if rating >= 16.0 {
        3.0
    } else if rating >= 15.25 {
        2.0
    } else if rating >= 14.5 {
        1.0
    } else {
        0.0
    }
}

/// Computes `(center_x, center_y, width, height)` in scene pixels for `C_player_character_title_rank`
/// inside `L_Playing_player` by accumulating its ancestor `TRS2` transforms.
fn trophy_cast_scene_rect(layer: &super::model::SrdLayer) -> Option<(f32, f32, f32, f32)> {
    let target_idx = layer.casts.iter().position(|c| c.name == "C_player_character_title_rank")?;
    let mut parent = vec![None; layer.casts.len()];
    for (p_idx, cast) in layer.casts.iter().enumerate() {
        let mut child = cast.first_child;
        let mut guard = 0usize;
        while child >= 0 && (child as usize) < layer.casts.len() && guard < layer.casts.len() {
            let c_idx = child as usize;
            parent[c_idx] = Some(p_idx);
            child = layer.casts[c_idx].next_sibling;
            guard += 1;
        }
    }
    let mut chain = Vec::new();
    let mut cur = Some(target_idx);
    while let Some(idx) = cur {
        chain.push(idx);
        cur = parent[idx];
    }
    chain.reverse();
    let mut wx = 0.0_f32;
    let mut wy = 0.0_f32;
    let mut sx = 1.0_f32;
    let mut sy = 1.0_f32;
    for idx in chain {
        let tr = &layer.casts[idx].transform;
        wx += tr.pos[0] * sx;
        wy += tr.pos[1] * sy;
        sx *= tr.scale[0];
        sy *= tr.scale[1];
    }
    let super::model::SrdCastData::Image(img) = &layer.casts[target_idx].data else {
        return None;
    };
    let w = (img.width * sx).abs();
    let h = (img.height * sy).abs();
    if w < 1.0 || h < 1.0 {
        return None;
    }
    Some((wx, wy, w, h))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn test_hud_state<'a>(song_time: f32, clear_reached_age: Option<f32>) -> ChunithmHudState<'a> {
        ChunithmHudState {
            difficulty: 3,
            level_text: "14",
            we_attribute: "",
            track_number: 1,
            title: "Test Track",
            artist: "Test Artist",
            scroll_speed: 10.0,
            is_sonic: false,
            mirror: false,
            current_combo: 10,
            max_combo: 10,
            total_notes: 100,
            score: 500_000,
            justice_critical: 10,
            justice: 0,
            attack: 0,
            miss: 0,
            gauge_blocks: 3.5,
            player_name: "Polaris",
            player_team: "",
            player_level: 71,
            player_rating: 9.89,
            trophy_text: "",
            trophy_rare_type: 0,
            skill_crop_idx: Some(6),
            skill_name: "【HARD】オーバージャッジ",
            skill_detail: "ゲージ上昇UP $c[0000FFFF](230.00%)$c$nMISS判定10回で強制終了",
            skill_version: 5,
            skill_use_limit: true,
            skill_use_num: 10,
            frame_tex: None,
            nameplate_tex: None,
            trophy_tex: None,
            chara_bust_tex: None,
            chara_icon_tex: None,
            skill_tex: None,
            jacket_tex: None,
            show_avatar: true,
            show_result_overlay: false,
            anim_time: 1.0,
            song_time,
            playing: true,
            fast: 0,
            late: 0,
            is_full_combo: false,
            is_all_justice: false,
            is_all_justice_critical: false,
            last_gauge_stock_idx: None,
            last_gauge_stock_age: 10.0,
            clear_reached_age,
            song_finish_age: None,
            last_hit_age: 10.0,
            last_miss_age: 10.0,
        }
    }

    #[test]
    fn gameplay_avatar_and_pre_chart_skill_cut_in_match_arcade_parity() {
        let data_dir = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
        if !data_dir.join("surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd").is_file() {
            return;
        }
        let hud = ChunithmSurfRideHud::load_from_data_dir(data_dir).expect("HUD loads from CHUNITHM data dir");

        // 1. Default avatar accessories (Wear=0, Head=1, Skin=3) loaded from A000/avatarAccessory/.
        assert!(hud.default_avatar_accessories[0].is_some(), "default Wear texture should load");
        assert!(hud.default_avatar_accessories[1].is_some(), "default Head texture should load");
        assert!(hud.default_avatar_accessories[3].is_some(), "default Skin texture should load");

        // 2. Gameplay `L_Playing_Avatar::LINK_ref_Avatar` uses its own `CHU_UI_Common_Avatar_01`
        //    (not `CHU_UI_Common_Avatar_00` with the lobby cover aura).
        let p01 = hud.playing_01.as_ref().expect("CHU_UI_Playing_01_v10 loaded");
        let (_, av_layer) = p01.find_layer("L_Playing_Avatar").expect("L_Playing_Avatar exists");
        let ref_cast = av_layer.casts.iter().find(|c| c.name == "LINK_ref_Avatar").expect("LINK_ref_Avatar exists");
        let super::super::model::SrdCastData::Reference(ref r) = ref_cast.data else {
            panic!("LINK_ref_Avatar must be a Reference cast");
        };
        assert_ne!(r.scene_name, "CHU_UI_Common_Avatar_00", "gameplay avatar must not rewrite to lobby cover-aura scene");

        // 3. Pre-chart timeline runs State 1 (skill cut-in) -> State 2 (L_Playing_start) -> t = 0.0.
        let with_skill = hud.pre_chart_intro_timeline(true);
        let no_skill = hud.pre_chart_intro_timeline(false);
        assert!(with_skill.skill_dur > 1.0, "skill cut-in duration should come from A_skill_window_in");
        assert!(with_skill.start_banner_start > with_skill.skill_start + with_skill.skill_dur);
        assert!(with_skill.total_dur > no_skill.total_dur);
        assert_eq!(no_skill.skill_dur, 0.0);

        // 4. Skill cut-in emits `TXT_skill_name` during pre-chart State 1, NEVER mid-song at CLEAR.
        let mut fb = Framebuffer::new(960, 540);
        let vp = [0.0, 0.0, 960.0, 540.0];

        fb.begin_frame();
        let mid_song = test_hud_state(12.0, Some(0.5));
        let mid_slots = hud.render(&mut fb, vp, &mid_song);
        assert!(
            !mid_slots.iter().any(|s| s.cast_name == "TXT_skill_name"),
            "skill cut-in must not trigger mid-song when CLEAR is reached"
        );
        let _ = fb.finish_frame();

        fb.begin_frame();
        let pre_chart_t = -with_skill.total_dur + with_skill.skill_start + 1.5;
        let pre_state = test_hud_state(pre_chart_t, None);
        let pre_slots = hud.render(&mut fb, vp, &pre_state);
        assert!(
            pre_slots.iter().any(|s| s.cast_name == "TXT_skill_name"),
            "skill cut-in must trigger during pre-chart State 1 before notes begin"
        );
        assert!(
            pre_slots.iter().any(|s| s.cast_name == "TXT_skill_detail" && s.text.contains("MISS")),
            "skill cut-in must emit real TXT_skill_detail during State 1"
        );
        let _ = fb.finish_frame();

        // 5. Avatar and character card stay hidden during State 1 and appear in State 2.
        let mut fb_state1 = Framebuffer::new(960, 540);
        fb_state1.begin_frame();
        let mut s1 = test_hud_state(-with_skill.total_dur + 0.1, None);
        s1.show_avatar = true;
        let _ = hud.render(&mut fb_state1, vp, &s1);
        let s1_mesh = fb_state1.finish_frame();
        let mut rgba = vec![0u8; 960 * 540 * 4];
        let mut zbuf = vec![0.0f32; 960 * 540];
        let mut tcache = Vec::new();
        crate::raster::rasterize_mesh_rgba(&s1_mesh, 960, 540, &mut rgba, &mut zbuf, &mut tcache);
        let avatar_luma_state1 = sample_rect_max_luma(&rgba, 960, 540, 20, 360, 140, 520);
        assert_eq!(avatar_luma_state1, 0, "avatar must remain hidden during State 1 before State 2");

        let mut fb_state2 = Framebuffer::new(960, 540);
        fb_state2.begin_frame();
        let s2 = test_hud_state(-with_skill.total_dur + with_skill.start_banner_start + 0.6, None);
        let _ = hud.render(&mut fb_state2, vp, &s2);
        let s2_mesh = fb_state2.finish_frame();
        crate::raster::rasterize_mesh_rgba(&s2_mesh, 960, 540, &mut rgba, &mut zbuf, &mut tcache);
        let avatar_luma_state2 = sample_rect_max_luma(&rgba, 960, 540, 20, 360, 140, 520);
        assert!(avatar_luma_state2 > 128, "avatar must appear during State 2 ARE YOU READY?");
    }

    fn sample_rect_max_luma(rgba: &[u8], w: u32, h: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> u8 {
        let mut max_v = 0u8;
        for y in y0.min(h)..y1.min(h) {
            for x in x0.min(w)..x1.min(w) {
                let idx = ((y * w + x) * 4) as usize;
                if idx + 2 < rgba.len() {
                    max_v = max_v.max(rgba[idx]).max(rgba[idx + 1]).max(rgba[idx + 2]);
                }
            }
        }
        max_v
    }
}
