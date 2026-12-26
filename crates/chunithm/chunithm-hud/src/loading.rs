//! Loads the SurfRide projects, their textures and the bitmap fonts from the game folder.

use chunithm_avatar::DefaultAccessories;
use chunithm_surfride::model::SurfRideProject;
use chunithm_surfride::player::{MaskedCropKey, OPAQUE_ALPHA_THRESHOLD, RGBA_ALPHA_CHANNEL, RGBA_BYTES_PER_PIXEL};
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

const MAXIMUM_TEXTURE_MIP_LEVELS: usize = 3;

const RESULT_00_LAYERS: &[&str] = &["L_Result_BG", "L_Result_success", "L_Result_chara"];
const RESULT_01_LAYERS: &[&str] = &[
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
];
const RESULT_01_MASK_LAYERS: &[&str] = &[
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
];
const RESULT_02_LAYERS: &[&str] = &[
    "L_Result_base",
    "L_Result_map_common",
    "L_Result_BlockStock",
    "L_Result_step",
    "L_Result_clear_bonus",
    "L_Result_map_character_info",
];
const RESULT_05_LAYERS: &[&str] = &["L_Result_gauge_eff"];

/// Lazily loaded result-screen SurfRide projects and their result-only textures.
#[derive(Debug, Default)]
pub(crate) struct ResultHudData {
    pub(crate) common_background: Option<SurfRideProject>,
    pub(crate) result_00: Option<SurfRideProject>,
    pub(crate) result_01: Option<SurfRideProject>,
    pub(crate) result_02: Option<SurfRideProject>,
    pub(crate) result_05: Option<SurfRideProject>,
    pub(crate) textures: HashMap<String, GpuTexture>,
    pub(crate) texture_has_alpha: HashMap<String, bool>,
    pub(crate) masked_cpu_textures: HashMap<String, Arc<Texture>>,
}

/// Loaded SurfRide projects and their companion `texture/*.dds` atlases from a CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmSurfRideHud {
    pub(crate) data_directory: PathBuf,
    search_directories: Vec<PathBuf>,
    pub playing_00: SurfRideProject,
    pub playing_01: Option<SurfRideProject>,
    pub player_data: Option<SurfRideProject>,
    pub avatar_position: Option<SurfRideProject>,
    pub trophy_rank: Option<SurfRideProject>,
    pub version_logo: Option<SurfRideProject>,
    pub(crate) common_movie: OnceLock<Option<SurfRideProject>>,
    pub(crate) result_hud: OnceLock<ResultHudData>,
    pub(crate) textures: HashMap<String, GpuTexture>,
    pub(crate) texture_has_alpha: HashMap<String, bool>,
    pub(crate) masked_cpu_textures: HashMap<String, Arc<Texture>>,
    pub(crate) masked_textures: Mutex<HashMap<MaskedCropKey, GpuTexture>>,
    /// What the avatar wears in the slots without an equipped accessory.
    pub(crate) default_accessories: DefaultAccessories,
    /// Authentic SEGA Kaku Gothic DB bitmap fonts (`A000/font/RFO_SEGAKAKUGOTHIC_DB_*pt.rfz`).
    pub(crate) rfo_fonts: Option<Arc<chunithm_fennel::RfoFontPack>>,
}

fn load_srd(path: PathBuf) -> Option<SurfRideProject> {
    let bytes = std::fs::read(&path).ok()?;
    SurfRideProject::parse(&bytes)
}

fn collect_layer_textures(project: &SurfRideProject, layer_names: &[&str], out: &mut Vec<String>) {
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
}

fn collect_mask_textures(
    project: &SurfRideProject,
    layer_names: &[&str],
    cpu_textures: &HashMap<String, Arc<Texture>>,
    masked_cpu_textures: &mut HashMap<String, Arc<Texture>>,
) {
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
}

struct DecodedHudTexture {
    name: String,
    gpu: GpuTexture,
    cpu: Arc<Texture>,
    has_alpha: bool,
}

fn decode_hud_textures_parallel(
    needed: &[String],
    search_directories: &[PathBuf],
) -> (HashMap<String, GpuTexture>, HashMap<String, Arc<Texture>>, HashMap<String, bool>) {
    if needed.is_empty() {
        return (HashMap::new(), HashMap::new(), HashMap::new());
    }
    let worker_count = std::thread::available_parallelism()
        .map_or(4, std::num::NonZeroUsize::get)
        .min(needed.len())
        .max(1);
    let chunk_size = needed.len().div_ceil(worker_count);

    let decoded: Vec<DecodedHudTexture> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for chunk in needed.chunks(chunk_size) {
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for texture_name in chunk {
                    let dds_file = format!("{texture_name}.dds");
                    for directory in search_directories {
                        let path = directory.join(&dds_file);
                        if path.is_file()
                            && let Ok(bytes) = std::fs::read(&path)
                            && Texture::dds_dimensions(&bytes).is_some()
                        {
                            let cpu = Arc::new(Texture::from_dds_mips(&bytes, MAXIMUM_TEXTURE_MIP_LEVELS));
                            let has_alpha = cpu
                                .rgba
                                .as_chunks::<RGBA_BYTES_PER_PIXEL>()
                                .0
                                .iter()
                                .any(|px| px[RGBA_ALPHA_CHANNEL] < OPAQUE_ALPHA_THRESHOLD);
                            let gpu = GpuTexture::from_texture(Arc::clone(&cpu));
                            local.push(DecodedHudTexture { name: texture_name.clone(), gpu, cpu, has_alpha });
                            break;
                        }
                    }
                }
                local
            }));
        }
        let mut all = Vec::with_capacity(needed.len());
        for handle in handles {
            if let Ok(part) = handle.join() {
                all.extend(part);
            }
        }
        all
    });

    let mut textures = HashMap::with_capacity(decoded.len());
    let mut cpu_textures = HashMap::with_capacity(decoded.len());
    let mut texture_has_alpha = HashMap::with_capacity(decoded.len());
    for item in decoded {
        textures.insert(item.name.clone(), item.gpu);
        cpu_textures.insert(item.name.clone(), item.cpu);
        texture_has_alpha.insert(item.name, item.has_alpha);
    }
    (textures, cpu_textures, texture_has_alpha)
}

impl ChunithmSurfRideHud {
    /// Loads the gameplay HUD `.srd` files and their referenced texture atlases in parallel from
    /// `<data_directory>/surfboard/`. Result-screen and movie `.srd` files are loaded lazily.
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path) -> Option<Self> {
        let surfboard = data_directory.join("surfboard");
        let (playing_00, playing_01, player_data, avatar_position, trophy_rank, version_logo, default_accessories, rfo_fonts) =
            std::thread::scope(|scope| {
                let h00 = scope.spawn(|| load_srd(surfboard.join("play/musicInfo/CHU_UI_Playing_00_v10.srd")));
                let h01 = scope.spawn(|| load_srd(surfboard.join("play/musicInfoChara/CHU_UI_Playing_01_v10.srd")));
                let h_pd = scope.spawn(|| load_srd(surfboard.join("common/playerData/CHU_UI_PlayerData_00_v10.srd")));
                let h_av = scope.spawn(|| load_srd(surfboard.join("common/commonAvatar/CHU_UI_Common_Avatar_Position_00.srd")));
                let h_tr = scope.spawn(|| load_srd(surfboard.join("common/trophyRank/CHU_UI_Character_title_rank_00_v10.srd")));
                let h_vl = scope.spawn(|| load_srd(surfboard.join("common/versionLogo/CHU_UI_Common_VersionLogo_00.srd")));
                let h_acc = scope.spawn(|| DefaultAccessories::load(data_directory));
                let h_rfo = scope.spawn(|| chunithm_fennel::RfoFontPack::load_from_data_directory(data_directory).map(Arc::new));
                (
                    h00.join().ok().flatten(),
                    h01.join().ok().flatten(),
                    h_pd.join().ok().flatten(),
                    h_av.join().ok().flatten(),
                    h_tr.join().ok().flatten(),
                    h_vl.join().ok().flatten(),
                    h_acc.join().unwrap_or_default(),
                    h_rfo.join().ok().flatten(),
                )
            });

        let playing_00 = playing_00?;

        let search_directories = vec![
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

        let mut needed: Vec<String> = Vec::new();
        collect_layer_textures(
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
            collect_layer_textures(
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
            collect_layer_textures(player_data_project, &["L_Playing_player", "L_CHU_UI_Common_Rating_00"], &mut needed);
        }
        if let Some(project) = &avatar_position {
            collect_layer_textures(
                project,
                &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00", "L_Mask_UpperBody"],
                &mut needed,
            );
        }
        if let Some(project) = &trophy_rank {
            collect_layer_textures(
                project,
                &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"],
                &mut needed,
            );
        }
        if let Some(project) = &version_logo {
            collect_layer_textures(project, &["L_CHU_UI_Common_VersionLogo_00"], &mut needed);
        }

        needed.sort();
        needed.dedup();

        let (textures, cpu_textures, texture_has_alpha) = decode_hud_textures_parallel(&needed, &search_directories);

        let mut masked_cpu_textures: HashMap<String, Arc<Texture>> = HashMap::new();
        collect_mask_textures(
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
            &cpu_textures,
            &mut masked_cpu_textures,
        );
        if let Some(p01) = &playing_01 {
            collect_mask_textures(
                p01,
                &["L_Playing_character", "L_SkillData", "L_Playing_Avatar", "L_Common_Avatar_00"],
                &cpu_textures,
                &mut masked_cpu_textures,
            );
        }
        if let Some(player_data_project) = &player_data {
            collect_mask_textures(
                player_data_project,
                &["L_Playing_player", "L_CHU_UI_Common_Rating_00"],
                &cpu_textures,
                &mut masked_cpu_textures,
            );
        }
        if let Some(project) = &avatar_position {
            collect_mask_textures(
                project,
                &["L_Common_Avatar_00", "L_Common_Avatar_Cover_Eff_00"],
                &cpu_textures,
                &mut masked_cpu_textures,
            );
        }
        if let Some(project) = &trophy_rank {
            collect_mask_textures(
                project,
                &["L_title_sp_effect_cmn", "L_title_sp_effect_00", "L_title_sp_effect_01"],
                &cpu_textures,
                &mut masked_cpu_textures,
            );
        }

        Some(Self {
            data_directory: data_directory.to_path_buf(),
            search_directories,
            playing_00,
            playing_01,
            player_data,
            avatar_position,
            trophy_rank,
            version_logo,
            common_movie: OnceLock::new(),
            result_hud: OnceLock::new(),
            textures,
            texture_has_alpha,
            masked_cpu_textures,
            masked_textures: Mutex::new(HashMap::new()),
            default_accessories,
            rfo_fonts,
        })
    }

    /// Lazily loads `CHU_UI_Common_movie_00.srd`.
    pub(crate) fn common_movie(&self) -> Option<&SurfRideProject> {
        self.common_movie
            .get_or_init(|| load_srd(self.data_directory.join("surfboard/common/movie/CHU_UI_Common_movie_00.srd")))
            .as_ref()
    }

    /// Lazily loads the result-screen `.srd` projects and their result-only textures in parallel.
    pub(crate) fn result_hud(&self) -> &ResultHudData {
        self.result_hud.get_or_init(|| {
            let surfboard = self.data_directory.join("surfboard");
            let (common_background, result_00, result_01, result_02, result_05) = std::thread::scope(|scope| {
                let h_bg = scope.spawn(|| load_srd(surfboard.join("common/commonBackGround/CHU_UI_Common_BK_00_v11.srd")));
                let h_r0 = scope.spawn(|| load_srd(surfboard.join("play/result/CHU_UI_Result_00_v10.srd")));
                let h_r1 = scope.spawn(|| load_srd(surfboard.join("play/result/CHU_UI_Result_01_v10.srd")));
                let h_r2 = scope.spawn(|| load_srd(surfboard.join("play/result/CHU_UI_Result_02_v10.srd")));
                let h_r5 = scope.spawn(|| load_srd(surfboard.join("play/result/CHU_UI_Result_05_v10.srd")));
                (
                    h_bg.join().ok().flatten(),
                    h_r0.join().ok().flatten(),
                    h_r1.join().ok().flatten(),
                    h_r2.join().ok().flatten(),
                    h_r5.join().ok().flatten(),
                )
            });

            let mut needed = Vec::new();
            if let Some(bg) = &common_background {
                collect_layer_textures(bg, &["L_Background_Default"], &mut needed);
            }
            if let Some(r00) = &result_00 {
                collect_layer_textures(r00, RESULT_00_LAYERS, &mut needed);
            }
            if let Some(r01) = &result_01 {
                collect_layer_textures(r01, RESULT_01_LAYERS, &mut needed);
            }
            if let Some(r02) = &result_02 {
                collect_layer_textures(r02, RESULT_02_LAYERS, &mut needed);
            }
            if let Some(r05) = &result_05 {
                collect_layer_textures(r05, RESULT_05_LAYERS, &mut needed);
            }

            let loaded_gameplay: HashSet<&str> = self.textures.keys().map(String::as_str).collect();
            needed.retain(|name| !loaded_gameplay.contains(name.as_str()));
            needed.sort();
            needed.dedup();

            let (textures, cpu_textures, texture_has_alpha) = decode_hud_textures_parallel(&needed, &self.search_directories);

            let mut masked_cpu_textures = HashMap::new();
            if let Some(bg) = &common_background {
                collect_mask_textures(bg, &["L_Background_Default"], &cpu_textures, &mut masked_cpu_textures);
            }
            if let Some(r00) = &result_00 {
                collect_mask_textures(r00, RESULT_00_LAYERS, &cpu_textures, &mut masked_cpu_textures);
            }
            if let Some(r01) = &result_01 {
                collect_mask_textures(r01, RESULT_01_MASK_LAYERS, &cpu_textures, &mut masked_cpu_textures);
            }
            if let Some(r02) = &result_02 {
                collect_mask_textures(r02, RESULT_02_LAYERS, &cpu_textures, &mut masked_cpu_textures);
            }
            if let Some(r05) = &result_05 {
                collect_mask_textures(r05, RESULT_05_LAYERS, &cpu_textures, &mut masked_cpu_textures);
            }

            ResultHudData {
                common_background,
                result_00,
                result_01,
                result_02,
                result_05,
                textures,
                texture_has_alpha,
                masked_cpu_textures,
            }
        })
    }

    /// Preloads result-screen SurfRide projects and textures in the background.
    pub fn prewarm_result_hud(&self) {
        let _ = self.result_hud();
    }
}
