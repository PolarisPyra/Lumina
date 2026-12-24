//! Loads the SurfRide projects, their textures and the bitmap fonts from the game folder.

use chunithm_avatar::DefaultAccessories;
use chunithm_surfride::model::SurfRideProject;
use chunithm_surfride::player::{MaskedCropKey, OPAQUE_ALPHA_THRESHOLD, RGBA_ALPHA_CHANNEL, RGBA_BYTES_PER_PIXEL};
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

const MAXIMUM_TEXTURE_MIP_LEVELS: usize = 3;

/// Loaded SurfRide projects and their companion `texture/*.dds` atlases from a CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmSurfRideHud {
    pub playing_00: SurfRideProject,
    pub playing_01: Option<SurfRideProject>,
    pub player_data: Option<SurfRideProject>,
    pub avatar_position: Option<SurfRideProject>,
    pub trophy_rank: Option<SurfRideProject>,
    pub version_logo: Option<SurfRideProject>,
    pub common_background: Option<SurfRideProject>,
    pub common_movie: Option<SurfRideProject>,
    pub result_00: Option<SurfRideProject>,
    pub result_01: Option<SurfRideProject>,
    pub result_02: Option<SurfRideProject>,
    pub result_05: Option<SurfRideProject>,
    pub(crate) textures: HashMap<String, GpuTexture>,
    pub(crate) texture_has_alpha: HashMap<String, bool>,
    pub(crate) masked_cpu_textures: HashMap<String, Arc<Texture>>,
    pub(crate) masked_textures: Mutex<HashMap<MaskedCropKey, GpuTexture>>,
    /// What the avatar wears in the slots without an equipped accessory.
    pub(crate) default_accessories: DefaultAccessories,
    /// Authentic SEGA Kaku Gothic DB bitmap fonts (`A000/font/RFO_SEGAKAKUGOTHIC_DB_*pt.rfz`).
    pub(crate) rfo_fonts: Option<Arc<crate::bitmap_font::RfoFontPack>>,
}

impl ChunithmSurfRideHud {
    /// Loads the gameplay HUD `.srd` files and every texture atlas referenced by their `TEXL`
    /// tables from `<data_directory>/surfboard/`.
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path) -> Option<Self> {
        let surfboard = data_directory.join("surfboard");
        let p00_path = surfboard.join("play/musicInfo/CHU_UI_Playing_00_v10.srd");
        let p00_bytes = std::fs::read(&p00_path).ok()?;
        let playing_00 = SurfRideProject::parse(&p00_bytes)?;

        let playing_01 = std::fs::read(surfboard.join("play/musicInfoChara/CHU_UI_Playing_01_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let player_data = std::fs::read(surfboard.join("common/playerData/CHU_UI_PlayerData_00_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let avatar_position = std::fs::read(surfboard.join("common/commonAvatar/CHU_UI_Common_Avatar_Position_00.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let trophy_rank = std::fs::read(surfboard.join("common/trophyRank/CHU_UI_Character_title_rank_00_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let version_logo = std::fs::read(surfboard.join("common/versionLogo/CHU_UI_Common_VersionLogo_00.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let common_background = std::fs::read(surfboard.join("common/commonBackGround/CHU_UI_Common_BK_00_v11.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let common_movie = std::fs::read(surfboard.join("common/movie/CHU_UI_Common_movie_00.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let result_00 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_00_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let result_01 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_01_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let result_02 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_02_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));
        let result_05 = std::fs::read(surfboard.join("play/result/CHU_UI_Result_05_v10.srd"))
            .ok()
            .and_then(|b| SurfRideProject::parse(&b));

        let default_accessories = DefaultAccessories::load(data_directory);

        let mut textures = HashMap::new();
        let search_directories = [
            surfboard.join("texture"),
            surfboard.join("play/musicInfo/texture"),
            surfboard.join("play/musicInfoChara/texture"),
            surfboard.join("play/result/texture"),
            surfboard.join("common/playerData/texture"),
            surfboard.join("common/commonAvatar/texture"),
            surfboard.join("common/trophyRank/texture"),
            surfboard.join("common/versionLogo/texture"),
            surfboard.join("common/commonBackGround/texture"),
            surfboard.join("common/texture"),
            surfboard.join("play/texture"),
            data_directory.join("dds"),
        ];

        // Load only textures actually referenced by the gameplay layers we render, keeping load
        // time fast and VRAM usage minimal.
        let mut needed: Vec<String> = Vec::new();
        let collect_layer_texture = |project: &SurfRideProject, layer_names: &[&str], out: &mut Vec<String>| {
            for &lname in layer_names {
                let Some((_, layer)) = project.find_layer(lname) else { continue };
                for cast in &layer.casts {
                    match &cast.data {
                        chunithm_surfride::model::SurfRideCastData::Image(image) => {
                            for crop_reference in image.crops0.iter().chain(image.crops1.iter()) {
                                if let Some((tn, _)) = project.resolve_crop(*crop_reference) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        chunithm_surfride::model::SurfRideCastData::Slice(slice_data) => {
                            for crop_reference in &slice_data.crops {
                                if let Some((tn, _)) = project.resolve_crop(*crop_reference) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        chunithm_surfride::model::SurfRideCastData::Number(number) => {
                            for crop_reference in &number.crops {
                                if let Some((tn, _)) = project.resolve_crop(*crop_reference) {
                                    out.push(tn.to_owned());
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        };

        collect_layer_texture(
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
            collect_layer_texture(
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
        if let Some(player_data_project) = &player_data {
            collect_layer_texture(player_data_project, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"], &mut needed);
        }
        if let Some(project) = &avatar_position {
            collect_layer_texture(
                project,
                &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00", "L_Mask_UpperBody"],
                &mut needed,
            );
        }
        if let Some(project) = &trophy_rank {
            collect_layer_texture(
                project,
                &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"],
                &mut needed,
            );
        }
        if let Some(project) = &version_logo {
            collect_layer_texture(project, &["L_CHU_UI_Common_VersionLogo_00"], &mut needed);
        }
        if let Some(common_background) = &common_background {
            collect_layer_texture(common_background, &["L_Background_Default"], &mut needed);
        }
        if let Some(common_movie_project) = &common_movie {
            collect_layer_texture(common_movie_project, &["L_Common_movie_00"], &mut needed);
        }
        if let Some(r00) = &result_00 {
            collect_layer_texture(r00, &["L_Result_BG", "L_Result_success", "L_Result_chara"], &mut needed);
        }
        if let Some(r01) = &result_01 {
            collect_layer_texture(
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
                    "L_Result_sco_notes",
                    "L_Result_sco_notes_body",
                    "L_Result_sco_notes_percentage_body",
                    "L_Result_chara_flv",
                    "L_Result_player_info",
                    "L_Skill_num_gauge",
                    "L_SkillData",
                ],
                &mut needed,
            );
        }
        if let Some(r02) = &result_02 {
            collect_layer_texture(
                r02,
                &[
                    "L_Result_base",
                    "L_Result_map_common",
                    "L_Result_BlockStock",
                    "L_Result_step",
                    "L_Result_clear_bonus",
                    "L_Result_map_character_info",
                ],
                &mut needed,
            );
        }
        if let Some(r05) = &result_05 {
            collect_layer_texture(r05, &["L_Result_gauge_eff"], &mut needed);
        }

        needed.sort();
        needed.dedup();

        let mut cpu_textures: HashMap<String, Arc<Texture>> = HashMap::new();
        for texture_name in needed {
            let dds_file = format!("{texture_name}.dds");
            for directory in &search_directories {
                let path = directory.join(&dds_file);
                if path.is_file()
                    && let Ok(bytes) = std::fs::read(&path)
                        && Texture::dds_dimensions(&bytes).is_some() {
                            let cpu_texture = Arc::new(Texture::from_dds_mips(&bytes, MAXIMUM_TEXTURE_MIP_LEVELS));
                            textures.insert(texture_name.clone(), GpuTexture::from_texture(Arc::clone(&cpu_texture)));
                            cpu_textures.insert(texture_name.clone(), cpu_texture);
                            break;
                        }
            }
        }

        let mut texture_has_alpha: HashMap<String, bool> = HashMap::with_capacity(cpu_textures.len());
        for (name, texture) in &cpu_textures {
            let has_a = texture.rgba.as_chunks::<RGBA_BYTES_PER_PIXEL>().0.iter().any(|px| px[RGBA_ALPHA_CHANNEL] < OPAQUE_ALPHA_THRESHOLD);
            texture_has_alpha.insert(name.clone(), has_a);
        }

        let mut masked_cpu_textures: HashMap<String, Arc<Texture>> = HashMap::new();
        let masked_textures: HashMap<MaskedCropKey, GpuTexture> = HashMap::new();
        let mut bake_layer_masks = |project: &SurfRideProject, layer_names: &[&str]| {
            for &lname in layer_names {
                let Some((_, layer)) = project.find_layer(lname) else { continue };
                for cast in &layer.casts {
                    let chunithm_surfride::model::SurfRideCastData::Image(image) = &cast.data else { continue };
                    if image.crops0.is_empty() || image.crops1.is_empty() {
                        continue;
                    }
                    for &c0 in &image.crops0 {
                        let Some((t0_name, _)) = project.resolve_crop(c0) else { continue };
                        let Some(t0_cpu) = cpu_textures.get(t0_name) else { continue };
                        masked_cpu_textures.entry(t0_name.to_owned()).or_insert_with(|| Arc::clone(t0_cpu));
                    }
                    for &c1 in &image.crops1 {
                        let Some((t1_name, _)) = project.resolve_crop(c1) else { continue };
                        let Some(t1_cpu) = cpu_textures.get(t1_name) else { continue };
                        masked_cpu_textures.entry(t1_name.to_owned()).or_insert_with(|| Arc::clone(t1_cpu));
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
        if let Some(player_data_project) = &player_data {
            bake_layer_masks(player_data_project, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"]);
        }
        if let Some(project) = &avatar_position {
            bake_layer_masks(project, &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00"]);
        }
        if let Some(project) = &trophy_rank {
            bake_layer_masks(project, &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"]);
        }
        if let Some(common_background) = &common_background {
            bake_layer_masks(common_background, &["L_Background_Default"]);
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
                    "L_Result_sco_notes",
                    "L_Result_sco_notes_body",
                    "L_Result_sco_notes_percentage_body",
                    "L_Result_chara_flv",
                    "L_Result_player_info",
                    "L_Skill_num_gauge",
                ],
            );
        }
        if let Some(r02) = &result_02 {
            bake_layer_masks(
                r02,
                &[
                    "L_Result_base",
                    "L_Result_map_common",
                    "L_Result_BlockStock",
                    "L_Result_step",
                    "L_Result_clear_bonus",
                    "L_Result_map_character_info",
                ],
            );
        }
        if let Some(r05) = &result_05 {
            bake_layer_masks(r05, &["L_Result_gauge_eff"]);
        }

        let rfo_fonts = crate::bitmap_font::RfoFontPack::load_from_data_directory(data_directory).map(Arc::new);

        Some(Self {
            playing_00,
            playing_01,
            player_data,
            avatar_position,
            trophy_rank,
            version_logo,
            common_background,
            common_movie,
            result_00,
            result_01,
            result_02,
            result_05,
            textures,
            texture_has_alpha,
            masked_cpu_textures,
            masked_textures: Mutex::new(masked_textures),
            default_accessories,
            rfo_fonts,
        })
    }
}
