//! Runtime loader for an external CHUNITHM game data directory.
//!
//! Zero copyrighted CHUNITHM assets are bundled in Lumina. When the user selects
//! [`crate::SkinMode::ChunithmData`] and points Lumina at their own CHUNITHM folder
//! (e.g. `<root>` containing `App/data` + `options/A*`, or directly `<root>/App/data`),
//! this module scans the game's XML catalogs and lazily loads SurfRide HUD `.srd` files,
//! AcroArts stages (`st_*.afb`), notefields (`nf_*.afb`), hit VFX (`CHU_EF_*.afb`),
//! playfield `.svo`/`.dds` note textures, and customization textures directly from disk.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::acroarts::afnc::{AfncNodeKind, AfncTransformChannel};
use crate::acroarts::svo::SvoModel;
use crate::acroarts::uvc::UvcAnim;
use crate::acroarts::{AfncScene, NoteFieldStyle, StageEffectUseList};
use crate::chart::{CompiledChart, PlayNoteKind};
use crate::dds::Texture;
use crate::raster::GpuTexture;
use crate::surfride::ChunithmSurfRideHud;
use margrete_model::Direction;

/// Resolved filesystem roots for a CHUNITHM installation.
#[derive(Debug, Clone)]
pub struct ChunithmRoots {
    /// Path to `App/data` (containing `surfboard/`, `svo/`, `dds/`, `acroarts/`).
    pub data_dir: PathBuf,
    /// Ordered list of option packs (`App/data/A000`, `options/A001`, ...), ascending so later
    /// packs override earlier packs by numeric ID.
    pub packs: Vec<PathBuf>,
}

/// Resolves a user-supplied folder into [`ChunithmRoots`].
///
/// Accepts the top-level game folder (`<root>`), `<root>/App`, or `<root>/App/data`.
#[must_use]
pub fn resolve_chunithm_roots(input: &Path) -> Option<ChunithmRoots> {
    let trimmed = input.to_string_lossy();
    if trimmed.trim().is_empty() {
        return None;
    }

    let candidates = [
        input.join("App/data"),
        input.join("data"),
        input.to_path_buf(),
    ];
    let data_dir = candidates
        .into_iter()
        .find(|d| d.join("surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd").is_file())?;

    let mut packs: Vec<(String, PathBuf)> = Vec::new();
    let collect_a_dirs = |parent: &Path, out: &mut Vec<(String, PathBuf)>| {
        let Ok(rd) = std::fs::read_dir(parent) else { return };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.len() >= 2
                && name.starts_with('A')
                && name[1..].bytes().all(|b| b.is_ascii_digit())
            {
                out.push((name, path));
            }
        }
    };

    // Base packs inside `App/data/A*` (e.g. `A000`).
    collect_a_dirs(&data_dir, &mut packs);

    // Sibling `options/A*` folders at `<root>/options`, `<root>/App/options`, or `<data>/options`.
    let mut option_parents = vec![data_dir.join("options")];
    if let Some(app_dir) = data_dir.parent() {
        option_parents.push(app_dir.join("options"));
        if let Some(root_dir) = app_dir.parent() {
            option_parents.push(root_dir.join("options"));
        }
    }
    for parent in option_parents {
        collect_a_dirs(&parent, &mut packs);
    }

    packs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    packs.dedup_by(|a, b| a.1 == b.1);

    Some(ChunithmRoots {
        data_dir,
        packs: packs.into_iter().map(|(_, p)| p).collect(),
    })
}

/// One discovered CHUNITHM stage from `stage/stage*/Stage.xml`.
#[derive(Debug, Clone)]
pub struct StageEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    pub line_color: String,
    pub stage_afb: PathBuf,
    pub notefield_afb: Option<PathBuf>,
}

/// One discovered Frame or NamePlate from `Frame.xml` / `NamePlate.xml`.
#[derive(Debug, Clone)]
pub struct ImageEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    pub image_path: PathBuf,
}

/// One discovered Trophy from `trophy/trophy*/Trophy.xml`.
#[derive(Debug, Clone)]
pub struct TrophyEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    pub rare_type: u32,
    pub image_path: Option<PathBuf>,
}

/// One discovered Character from `chara/chara*/Chara.xml`.
#[derive(Debug, Clone)]
pub struct CharaEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    pub dds_image_id: i32,
}

/// One discovered CHUNITHM Avatar Accessory from `avatarAccessory/avatarAccessory*/AvatarAccessory.xml`.
#[derive(Debug, Clone)]
pub struct AvatarAccessoryEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    /// Category `1..=7` (`1`=Wear, `2`=Head, `3`=Face, `4`=Skin, `5`=Item, `6`=Front, `7`=Back).
    pub category: u8,
    pub icon_path: Option<PathBuf>,
    pub texture_path: PathBuf,
    pub default_have: bool,
}

/// One discovered BGA Movie from `movie/movie*/Movie.xml`.
#[derive(Debug, Clone)]
pub struct MovieEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    pub usm_path: PathBuf,
}

/// Parsed `gaugeAssist` rule from `SkillSubstanceData` (`type == 0`).
#[derive(Debug, Clone)]
pub struct SkillGaugeAssistRule {
    /// `0` = during gameplay (`scene == 0`), `3` = song end (`scene == 3`).
    pub scene: u8,
    /// Trigger every `combo_num` combo if `> 0`.
    pub combo_num: u32,
    /// `1` = at-or-above `judge_tier`, `3` = at-or-below `judge_tier`, `0` = any / scene trigger.
    pub judge_range: u8,
    /// Minimum/maximum judgment tier (`1`=JC, `2`=Justice, `3`=Attack, `4`=Miss, `0`=any).
    pub judge_tier: u8,
    /// Optional score precondition (`targetType == 12`): `(min_score, exact_match)`.
    pub score_condition: Option<(u32, bool)>,
    /// Flat gauge points added (can be negative, e.g. `-3000` penalty or `+22.5` per JC or `+3500` per 100 combo).
    /// Stored in raw `Skill.xml` hundredths (`valueAddGauge`: `2250` -> `22.50`, `350000` or `3500` -> checked at parse).
    pub value_add_gauge: f64,
    /// Multiplicative gauge gain rate boost in percent (`rateAddGauge`: `17500` -> `175.0%` = `1.75x`, `0` = none).
    pub rate_add_percent: f64,
}

/// Parsed `deathPenalty` rule from `SkillSubstanceData` (`type == 3`).
#[derive(Debug, Clone, Copy)]
pub struct SkillDeathPenaltyRule {
    /// Minimum judgment tier that deducts 1 life (`4` = MISS/Guilty only, `2` = JUSTICE or below, `3` = ATTACK or below).
    pub min_bad_tier: u8,
    /// Maximum allowed bad hits before forced Track Fail (`countNum`).
    pub max_count: u32,
}

/// Complete parsed gameplay mechanics for a CHUNITHM skill from `Skill.xml`.
#[derive(Debug, Clone, Default)]
pub struct SkillRules {
    pub gauge_assists: Vec<SkillGaugeAssistRule>,
    pub death_penalty: Option<SkillDeathPenaltyRule>,
}

/// Parsed `ColorFilter120FPS.afb` (`FilterColor2`) monitor color-compensation parameters.
#[derive(Debug, Clone, Copy)]
pub struct ColorFilter120Params {
    pub gamma_scale: f32,
    pub brightness: f32,
    pub contrast: f32,
}

impl Default for ColorFilter120Params {
    fn default() -> Self {
        Self { gamma_scale: 0.90, brightness: 0.05, contrast: 1.06 }
    }
}

/// One discovered CHUNITHM skill from `skill/skill*/Skill.xml` + `infoTxtFile`.
#[derive(Debug, Clone)]
pub struct SkillEntry {
    pub id: String,
    pub num_id: u32,
    pub name: String,
    /// Crop index inside `CHU_UI_SkillData_00.dds` (`None` hides the skill icon & skips cut-in).
    pub crop_idx: Option<i32>,
    /// `PAT_version` crop index (`0..=6`; `0` is blank transparent).
    pub skill_version: i32,
    /// Whether the skill displays the limit-counter frame (`DIS_PAT_skill_limit`).
    pub use_limit: bool,
    /// Limit count shown in `DIS_NUM_limit` (`0` with `use_limit == true` displays `DIS_infinity`).
    pub use_num: u32,
    /// Raw CHUNITHM skill description (level 1 line from `infoTxtFile`, preserving `$c[RRGGBBAA]...$c` & `$n`).
    pub detail_text: String,
    /// Parsed `SkillSubstanceData` gameplay mechanics (`gaugeAssist`, `deathPenalty`).
    pub rules: SkillRules,
}

/// One playable chart difficulty inside a CHUNITHM [`MusicEntry`].
#[derive(Debug, Clone)]
pub struct FumenEntry {
    pub difficulty: margrete_model::Difficulty,
    pub level_text: String,
    pub chart_constant: f64,
    pub c2s_path: PathBuf,
}

/// One discovered CHUNITHM song from `music/music*/Music.xml`.
#[derive(Debug, Clone)]
pub struct MusicEntry {
    pub id: String,
    pub num_id: u32,
    pub title: String,
    pub sort_name: String,
    pub artist: String,
    pub genre: String,
    pub jacket_path: Option<PathBuf>,
    pub cue_id: u32,
    pub stage_num_id: u32,
    pub we_tag: String,
    pub star_dif_type: u8,
    pub fumens: Vec<FumenEntry>,
}

/// Full scanned metadata catalog from a CHUNITHM folder (`A000` + `options/A*`).
#[derive(Debug, Clone)]
pub struct ChunithmCatalog {
    pub stages: Vec<StageEntry>,
    pub frames: Vec<ImageEntry>,
    pub nameplates: Vec<ImageEntry>,
    pub field_walls: Vec<ImageEntry>,
    pub trophies: Vec<TrophyEntry>,
    pub characters: Vec<CharaEntry>,
    pub skills: Vec<SkillEntry>,
    pub music: Vec<MusicEntry>,
    /// Avatar accessories grouped by category `0..7` (`1`=Wear..`7`=Back).
    pub avatar_accessories: [Vec<AvatarAccessoryEntry>; 7],
    pub movies: Vec<MovieEntry>,
}

impl ChunithmCatalog {
    /// Scans all option packs in `roots` and merges entries by numeric ID.
    #[must_use]
    pub fn scan(roots: &ChunithmRoots) -> Self {
        let mut stages: BTreeMap<u32, StageEntry> = BTreeMap::new();
        let mut frames: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut nameplates: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut field_walls: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut trophies: BTreeMap<u32, TrophyEntry> = BTreeMap::new();
        let mut characters: BTreeMap<u32, CharaEntry> = BTreeMap::new();
        let mut skills_map: BTreeMap<u32, SkillEntry> = BTreeMap::new();
        let mut skill_sort_order: Vec<u32> = Vec::new();
        let mut music: BTreeMap<u32, MusicEntry> = BTreeMap::new();
        let mut avatar_maps: [BTreeMap<u32, AvatarAccessoryEntry>; 7] = std::array::from_fn(|_| BTreeMap::new());
        let mut movies: BTreeMap<u32, MovieEntry> = BTreeMap::new();

        for pack in &roots.packs {
            scan_stages(pack, &mut stages);
            scan_images(pack, "frame", "Frame.xml", &mut frames);
            scan_images(pack, "namePlate", "NamePlate.xml", &mut nameplates);
            scan_images(pack, "ddsFieldWall", "DDSFieldWall.xml", &mut field_walls);
            scan_trophies(pack, &mut trophies);
            scan_characters(pack, &mut characters);
            scan_skills(pack, &mut skills_map);
            if let Some(order) = read_skill_sort_order(pack) {
                skill_sort_order = order;
            }
            scan_music(pack, &mut music);
            scan_avatar_accessories(pack, &mut avatar_maps);
            scan_movies(pack, &mut movies);
        }

        let skills = if skills_map.is_empty() {
            default_skill_catalog()
        } else {
            let mut ordered = Vec::with_capacity(skills_map.len());
            for id in skill_sort_order {
                if let Some(entry) = skills_map.remove(&id) {
                    ordered.push(entry);
                }
            }
            ordered.extend(skills_map.into_values());
            ordered
        };

        Self {
            stages: stages.into_values().collect(),
            frames: frames.into_values().collect(),
            nameplates: nameplates.into_values().collect(),
            field_walls: field_walls.into_values().collect(),
            trophies: trophies.into_values().collect(),
            characters: characters.into_values().collect(),
            skills,
            music: music.into_values().collect(),
            avatar_accessories: avatar_maps.map(|m| m.into_values().collect()),
            movies: movies.into_values().collect(),
        }
    }

    #[must_use]
    pub fn find_field_wall(&self, id: &str) -> Option<&ImageEntry> {
        let trimmed = id.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            return self.field_walls.first();
        }
        self.field_walls
            .iter()
            .find(|w| w.id.eq_ignore_ascii_case(trimmed))
            .or_else(|| self.field_walls.first())
    }

    /// Finds an avatar accessory in slot `cat_idx` (`0..7` for categories `1..=7`).
    #[must_use]
    pub fn find_avatar_accessory(&self, cat_idx: usize, id: &str) -> Option<&AvatarAccessoryEntry> {
        let list = self.avatar_accessories.get(cat_idx)?;
        let trimmed = id.trim();
        if !trimmed.is_empty() {
            if let Some(exact) = list.iter().find(|a| a.id.eq_ignore_ascii_case(trimmed)) {
                return Some(exact);
            }
            if let Ok(num) = trimmed.parse::<u32>()
                && let Some(by_num) = list.iter().find(|a| a.num_id == num)
            {
                return Some(by_num);
            }
        }
        let default_num = (cat_idx as u32 + 1) * 100_000 + 1_000_001;
        list.iter().find(|a| a.num_id == default_num).or_else(|| list.first())
    }

    /// Resolves a BGA [`MovieEntry`] matching a song title (e.g. `"Melodiniq"` -> `MOVIE_Melodiniq`).
    #[must_use]
    pub fn find_movie_for_title(&self, title: &str) -> Option<&MovieEntry> {
        let norm = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        };
        let t_norm = norm(title);
        if t_norm.len() < 3 {
            return None;
        }
        self.movies.iter().find(|m| {
            let m_stem = m.name.strip_prefix("MOVIE_").unwrap_or(&m.name);
            let m_norm = norm(m_stem);
            !m_norm.is_empty() && (t_norm == m_norm || t_norm.contains(&m_norm) || m_norm.contains(&t_norm))
        })
    }

    #[must_use]
    pub fn find_stage(&self, id: &str) -> Option<&StageEntry> {
        self.stages
            .iter()
            .find(|s| s.id == id)
            .or_else(|| self.stages.iter().find(|s| s.id == "stage000012"))
            .or_else(|| self.stages.first())
    }

    #[must_use]
    pub fn find_frame(&self, id: &str) -> Option<&ImageEntry> {
        self.frames
            .iter()
            .find(|f| f.id == id)
            .or_else(|| self.frames.iter().find(|f| f.id == "frame00000005"))
            .or_else(|| self.frames.first())
    }

    #[must_use]
    pub fn find_nameplate(&self, id: &str) -> Option<&ImageEntry> {
        self.nameplates
            .iter()
            .find(|n| n.id == id)
            .or_else(|| self.nameplates.first())
    }

    #[must_use]
    pub fn find_trophy(&self, id: &str) -> Option<&TrophyEntry> {
        if id.is_empty() || id == "none" {
            return None;
        }
        self.trophies.iter().find(|t| t.id == id)
    }

    #[must_use]
    pub fn find_character(&self, id: &str) -> Option<&CharaEntry> {
        self.characters
            .iter()
            .find(|c| c.id == id)
            .or_else(|| self.characters.iter().find(|c| c.id == "chara000000"))
            .or_else(|| self.characters.first())
    }

    #[must_use]
    pub fn find_skill(&self, id: &str) -> Option<&SkillEntry> {
        let trimmed = id.trim();
        if let Some(exact) = self.skills.iter().find(|s| s.id.eq_ignore_ascii_case(trimmed)) {
            return Some(exact);
        }
        if let Ok(num) = trimmed.parse::<u32>()
            && let Some(by_num) = self.skills.iter().find(|s| s.num_id == num)
        {
            return Some(by_num);
        }
        // Map legacy saved category IDs (`"unlimited"`, `"hard"`, `"none"`, ...) to real skills.
        let legacy_match: Option<&SkillEntry> = match trimmed.to_ascii_lowercase().as_str() {
            "" | "none" => self.skills.iter().find(|s| s.num_id == 0 || s.crop_idx.is_none()),
            "boost" => self.skills.iter().find(|s| s.num_id == 104_000).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(3))),
            "combo" => self.skills.iter().find(|s| s.num_id == 104_001).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(4))),
            "hard" => self.skills.iter().find(|s| s.num_id == 104_003).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(6))),
            "brave" => self.skills.iter().find(|s| s.num_id == 104_005).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(16))),
            "absolute" => self.skills.iter().find(|s| s.num_id == 104_006).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(9))),
            "catastrophy" => self.skills.iter().find(|s| s.num_id == 104_007).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(10))),
            "unlimited" => self.skills.iter().find(|s| s.num_id == 100_010).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(11))),
            "unlimited_hard" => self.skills.iter().find(|s| s.num_id == 100_011).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(12))),
            "campaign" => self.skills.iter().find(|s| s.num_id == 100_013).or_else(|| self.skills.iter().find(|s| s.crop_idx == Some(14))),
            _ => None,
        };
        legacy_match
            .or_else(|| self.skills.iter().find(|s| s.crop_idx.is_some()))
            .or_else(|| self.skills.first())
    }

    /// Short human-readable summary for the Preferences status bar.
    #[must_use]
    pub fn summary_text(&self) -> String {
        format!(
            "{} songs, {} stages, {} frames, {} nameplates, {} trophies, {} characters",
            self.music.len(),
            self.stages.len(),
            self.frames.len(),
            self.nameplates.len(),
            self.trophies.len(),
            self.characters.len(),
        )
    }

    #[must_use]
    pub fn find_stage_by_num_id(&self, num_id: u32) -> Option<&StageEntry> {
        self.stages.iter().find(|s| s.num_id == num_id)
    }
}

/// Loaded stage scene + extracted notefield styling + full 3D `nf_*.afb` scene.
#[derive(Debug, Clone)]
pub struct LoadedStage {
    pub id: String,
    pub stage_scene: AfncScene,
    pub notefield: NoteFieldStyle,
    pub notefield_scene: Option<AfncScene>,
    pub stage_vert_count: usize,
    /// Precomputed static/dynamic splits for `motion_index` `None`, `Some(1)`, `Some(2)`.
    pub stage_splits: [crate::acroarts::StageStaticSplit; 3],
    /// Whether `notefield_scene` contains any time-varying animation (otherwise cached once).
    pub notefield_animated: bool,
}

impl LoadedStage {
    #[must_use]
    pub fn stage_split(&self, motion_index: Option<usize>) -> &crate::acroarts::StageStaticSplit {
        match motion_index {
            None => &self.stage_splits[0],
            Some(1) => &self.stage_splits[1],
            Some(_) => &self.stage_splits[2],
        }
    }
}

/// Character portrait pair (`*_01.dds` bust + `*_02.dds` nameplate icon).
#[derive(Debug, Clone)]
pub struct LoadedCharacterTextures {
    pub bust: Option<GpuTexture>,
    pub icon: Option<GpuTexture>,
}

/// Playfield note, rail, combo, and judgment textures loaded from `<data_dir>/{svo,dds,acroarts}/`.
#[derive(Debug, Default)]
pub struct ChunithmPlayfieldTex {
    pub tap: Option<GpuTexture>,
    pub extap: Option<GpuTexture>,
    pub flick: Option<GpuTexture>,
    pub hold: Option<GpuTexture>,
    pub hold_end: Option<GpuTexture>,
    pub slide: Option<GpuTexture>,
    pub slide_end: Option<GpuTexture>,
    pub air_up: Option<GpuTexture>,
    pub air_down: Option<GpuTexture>,
    pub air_action: Option<GpuTexture>,
    pub damage: Option<GpuTexture>,
    pub judge_line: Option<GpuTexture>,
    pub field_lines: HashMap<String, GpuTexture>,
    /// Exact division-matched lane divider profiles (`chu_notesfield_line_{color}_{02,04,08,16}_v10.svo`).
    pub field_lines_by_div: HashMap<(u8, String), GpuTexture>,
    pub field_joint: Option<GpuTexture>,
    pub field_joint_white: Option<GpuTexture>,
    pub hold_joint: Option<GpuTexture>,
    pub slide_joint: Option<GpuTexture>,
    pub slide_line: Option<GpuTexture>,
    pub slide_joint_effect: Option<GpuTexture>,
    pub airhold_joint: Option<GpuTexture>,
    pub airhold_line: Option<GpuTexture>,
    pub airhold_roof: Option<GpuTexture>,
    pub airhold_line_pink: Option<GpuTexture>,
    pub airhold_roof_pink: Option<GpuTexture>,
    pub airhold_line_sky: Option<GpuTexture>,
    pub airhold_roof_sky: Option<GpuTexture>,
    pub airlad_line: Option<GpuTexture>,
    pub airtrain: Option<GpuTexture>,
    pub combo_digits: Option<GpuTexture>,
    pub combo_word: Option<GpuTexture>,
    pub chain_digits: Option<GpuTexture>,
    pub chain_word: Option<GpuTexture>,
    /// `chu_count_number_white_v110.dds`: 10 uniform digit cells shared by the SCORE and BORDER counters.
    pub score_digits: Option<GpuTexture>,
    pub score_comma: Option<GpuTexture>,
    /// `chu_count_text_score_v110.dds` ("SCORE").
    pub score_word: Option<GpuTexture>,
    /// `chu_count_border.dds`: 7 rows (MY BEST, RANK S, SS, SSS, S+, SS+, SSS+).
    pub border_labels: Option<GpuTexture>,
    /// Native AcroArts counter scenes (`chu_count_{combo,score,border,chain}.afb`) for 1:1
    /// digit spacing, alignment, label placement, and T402 UV-crop playback.
    pub combo_scene: Option<Arc<AfncScene>>,
    pub score_scene: Option<Arc<AfncScene>>,
    pub border_scene: Option<Arc<AfncScene>>,
    pub chain_scene: Option<Arc<AfncScene>>,
    /// Compact small-size counter scenes (`chu_count_{combo,score,border}_s.afb`,
    /// resolved via `AcroartsTableRecord.bin` `CountComboS`/`CountScoreS`/`CountBorderS`).
    pub combo_scene_s: Option<Arc<AfncScene>>,
    pub score_scene_s: Option<Arc<AfncScene>>,
    pub border_scene_s: Option<Arc<AfncScene>>,
    /// Parsed `st_effect_use_list.afb` (`AcroartsTableRecord[57]` `FLT_ST_Use`) stage effect registry.
    pub stage_effect_use_list: Option<Arc<StageEffectUseList>>,
    /// Parsed `ColorFilter120FPS.afb` (`FilterColor2`) monitor compensation parameters.
    pub color_filter_120fps: Option<ColorFilter120Params>,
    pub judge_text: Option<GpuTexture>,
    pub dummy_jacket: Option<GpuTexture>,
}

impl ChunithmPlayfieldTex {
    /// Loads CHUNITHM playfield textures from `data_dir`, resolving `.afb` filenames via `db`
    /// (`AcroartsTableRecord.bin`) when present.
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path, db: Option<&crate::chunithm_db::ChunithmDatabase>) -> Self {
        let svo_dir = data_dir.join("svo");
        let dds_dir = data_dir.join("dds");
        let acro_dir = data_dir.join("acroarts");
        let sb_tex_dir = data_dir.join("surfboard/texture");
        let resolve_afb = |key: &str, fallback: &str| -> PathBuf {
            acro_dir.join(db.and_then(|d| d.acroarts_file(key)).unwrap_or(fallback))
        };

        let mut field_lines = HashMap::new();
        let mut field_lines_by_div = HashMap::new();
        for color in ["purple", "blue", "white", "green", "olive", "orange", "red", "skyblue", "yellow", "navy"] {
            for div in [2u8, 4, 8, 16] {
                if let Some(tex) =
                    load_svo_first_texture(&svo_dir.join(format!("chu_notesfield_line_{color}_{div:02}_v10.svo")))
                {
                    let profiled = tex.lane_profile().unwrap_or(tex);
                    if div == 4 {
                        field_lines.insert(color.to_owned(), profiled.clone());
                    }
                    field_lines_by_div.insert((div, color.to_owned()), profiled);
                }
            }
        }

        let combo_scene = load_afb_scene(&resolve_afb("CountCombo", "chu_count_combo.afb"));
        let chain_scene = load_afb_scene(&resolve_afb("CountChain", "chu_count_chain.afb"));
        let judge_scene = load_afb_scene(&resolve_afb("EF_Tap_text", "CHU_EF_Tap_text_v10.afb"));
        let score_scene = load_afb_scene(&resolve_afb("CountScore", "chu_count_score.afb"));
        let border_scene = load_afb_scene(&resolve_afb("CountBorder", "chu_count_border.afb"));
        let combo_scene_s = load_afb_scene(&resolve_afb("CountComboS", "chu_count_combo_s.afb"));
        let score_scene_s = load_afb_scene(&resolve_afb("CountScoreS", "chu_count_score_s.afb"));
        let border_scene_s = load_afb_scene(&resolve_afb("CountBorderS", "chu_count_border_s.afb"));
        let stage_effect_use_list = std::fs::read(resolve_afb("FLT_ST_Use", "st_effect_use_list.afb"))
            .ok()
            .and_then(|raw| StageEffectUseList::parse(&raw))
            .map(Arc::new);
        let color_filter_120fps = parse_color_filter_120fps(&resolve_afb("ColorFilter", "ColorFilter120FPS.afb"));

        Self {
            tap: load_svo_first_texture(&svo_dir.join("ntt_tap_04.svo")),
            extap: load_svo_first_texture(&svo_dir.join("ntt_extap_04.svo")),
            flick: load_svo_first_texture(&svo_dir.join("ntt_flick_04.svo")),
            hold: load_svo_first_texture(&svo_dir.join("ntt_hold_04.svo")),
            hold_end: load_svo_first_texture(&svo_dir.join("ntt_holdend_04.svo")),
            slide: load_svo_first_texture(&svo_dir.join("ntt_slide_04.svo")),
            slide_end: load_svo_first_texture(&svo_dir.join("ntt_slideend_04.svo")),
            air_up: load_svo_first_texture(&svo_dir.join("ntt_airup_04.svo")),
            air_down: load_svo_first_texture(&svo_dir.join("ntt_airdw_04.svo")),
            air_action: load_svo_first_texture(&svo_dir.join("ntt_ahact_04.svo")),
            damage: load_svo_first_texture(&svo_dir.join("ntt_dmg_04.svo")),
            judge_line: load_svo_first_texture(&svo_dir.join("chu_goalline_v10.svo")),
            field_lines,
            field_lines_by_div,
            field_joint: load_dds_texture(&dds_dir.join("chu_notes_fieldjoint_v10.dds")),
            field_joint_white: load_dds_texture(&dds_dir.join("chu_notes_fieldjoint_v10_white_BC1.dds")),
            hold_joint: load_dds_texture(&dds_dir.join("chu_notes_holdjoint_v10.dds")),
            slide_joint: load_dds_texture(&dds_dir.join("chu_notes_slidejoint_v10.dds")),
            slide_line: load_dds_texture(&dds_dir.join("chu_notes_slide_line_v10.dds")),
            slide_joint_effect: load_dds_texture(&dds_dir.join("chu_notes_slidejoint_effect_v10.dds")),
            airhold_joint: load_dds_texture(&dds_dir.join("chu_notes_airhold_slidejoint_v10.dds")),
            airhold_line: load_dds_texture(&dds_dir.join("ntt_ahline.dds")),
            airhold_roof: load_dds_texture(&dds_dir.join("ntt_ahroof.dds")),
            airhold_line_pink: load_dds_texture(&dds_dir.join("ntt_ahline_pink.dds")),
            airhold_roof_pink: load_dds_texture(&dds_dir.join("ntt_ahroof_pink.dds")),
            airhold_line_sky: load_dds_texture(&dds_dir.join("ntt_ahline_sky.dds")),
            airhold_roof_sky: load_dds_texture(&dds_dir.join("ntt_ahroof_sky.dds")),
            airlad_line: load_dds_texture(&dds_dir.join("ntt_airlad_line.dds")),
            airtrain: load_dds_texture(&dds_dir.join("ntt_airtrain_04.dds")),
            combo_digits: combo_scene.as_ref().and_then(|s| s.dds_by_name("number").cloned()),
            combo_word: combo_scene.as_ref().and_then(|s| s.dds_by_name("text").cloned()),
            chain_digits: chain_scene.as_ref().and_then(|s| s.dds_by_name("number").cloned()),
            chain_word: chain_scene.as_ref().and_then(|s| s.dds_by_name("text").cloned()),
            score_digits: score_scene.as_ref().and_then(|s| s.dds_by_name("number_white").cloned()),
            score_comma: score_scene.as_ref().and_then(|s| s.dds_by_name("comma").cloned()),
            score_word: score_scene.as_ref().and_then(|s| s.dds_by_name("text_score").cloned()),
            border_labels: border_scene.as_ref().and_then(|s| s.dds_by_name("chu_count_border.").cloned()),
            combo_scene: combo_scene.map(Arc::new),
            score_scene: score_scene.map(Arc::new),
            border_scene: border_scene.map(Arc::new),
            chain_scene: chain_scene.map(Arc::new),
            combo_scene_s: combo_scene_s.map(Arc::new),
            score_scene_s: score_scene_s.map(Arc::new),
            border_scene_s: border_scene_s.map(Arc::new),
            stage_effect_use_list,
            color_filter_120fps,
            judge_text: judge_scene.as_ref().and_then(|s| s.dds_by_name("textset").cloned()),
            dummy_jacket: load_dds_texture(&sb_tex_dir.join("CHU_UI_Jacket_dummy.dds")),
        }
    }

    /// Resolves a divider line texture by color name and division count (`2`, `4`, `8`, `16`),
    /// falling back to `04` and then `white`/`purple`.
    #[must_use]
    pub fn field_line_for(&self, name: &str, divisions: usize) -> Option<&GpuTexture> {
        let lower = name.trim().to_ascii_lowercase();
        let key = match lower.as_str() {
            "lime" | "olive" => "olive",
            "cyan" | "aqua" | "skyblue" => "skyblue",
            "violet" | "purple" => "purple",
            "gold" | "yellow" => "yellow",
            other => other,
        };
        let div = match divisions {
            2 => 2u8,
            8 => 8,
            16 => 16,
            _ => 4,
        };
        self.field_lines_by_div
            .get(&(div, key.to_owned()))
            .or_else(|| self.field_lines_by_div.get(&(div, "white".to_owned())))
            .or_else(|| self.field_line_by_name(key))
    }

    /// Resolves a divider line texture by color name (case-insensitive), falling back to white/purple.
    #[must_use]
    pub fn field_line_by_name(&self, name: &str) -> Option<&GpuTexture> {
        let lower = name.trim().to_ascii_lowercase();
        let key = match lower.as_str() {
            "lime" | "olive" => "olive",
            "cyan" | "aqua" | "skyblue" => "skyblue",
            "violet" | "purple" => "purple",
            "gold" | "yellow" => "yellow",
            other => other,
        };
        self.field_lines
            .get(key)
            .or_else(|| self.field_lines.get("white"))
            .or_else(|| self.field_lines.get("purple"))
    }
}

/// Official CHUNITHM gameplay hit/hold/judgment AcroArts VFX (`CHU_EF_*.afb`).
#[derive(Debug, Default)]
pub struct ChunithmVfxPack {
    pub tap_bomb: Option<AfncScene>,
    pub tap_reaction: Option<AfncScene>,
    pub tap_keybeam: Option<AfncScene>,
    pub tap_text: Option<AfncScene>,
    pub air_action_text: Option<AfncScene>,
    pub extap_note: Option<AfncScene>,
    /// `chu_ef_exbg_{nml,down,center,horizontalLeft,horizontalRight,horizontalOut,rotLeft,rotRight}`.
    pub extap_bg: [Option<AfncScene>; 8],
    pub flick_bomb: Option<AfncScene>,
    pub flick_reaction: Option<AfncScene>,
    pub hold_keep: Option<AfncScene>,
    /// Width-matched AIR bombs `chu_ef_air_bomb_NN`, keyed by lane width.
    pub air_up_bomb: Vec<(u8, AfncScene)>,
    pub air_down_bomb: Vec<(u8, AfncScene)>,
    /// `chu_ef_airhold_section_NN.afb`: green glow and ring flashed on each held AIR-hold section.
    pub air_hold_section: Vec<(u8, AfncScene)>,
    pub air_action_end: Option<AfncScene>,
    pub air_hold_keep: Option<AfncScene>,
    /// DAMAGE note hit: lightning burst on the lane and its backdrop flash behind the deck.
    pub damage_lightning: Option<AfncScene>,
    pub damage_lightning_bg: Option<AfncScene>,
    /// AIR-CRUSH hit: the ladder bar shattering (`chu_ef_airlad_bombfin`).
    pub air_crush_fin: Option<AfncScene>,
    /// The green AIR string line (`CHU_EF_Airhold_Float_v10`) shown across the screen while hands are up.
    pub air_float: Option<AfncScene>,
    /// AIR-HOLD / AIR-SLIDE end without an AIR-ACTION (`CHU_EF_Airhold_Normal_End_v10`).
    pub air_hold_end: Option<AfncScene>,
    /// Mid-hold AIR-ACTION ("AIR-BOUNCE" in the game's tutorial): judgment text, rising beam,
    /// green burst and the sonic wave (`EF_AirHold_Bounce`, `EF_AirBounce_*`, `EF_AirHold_Sonicwave`).
    pub air_bounce_text: Option<AfncScene>,
    pub air_bounce_keybeam: Option<AfncScene>,
    pub air_bounce_fin: Option<AfncScene>,
    pub air_sonicwave: Option<AfncScene>,
    /// Successful AIR-HOLD finish (`EF_AirHold_Success`, `EF_AirHold_Success_GoalLine`).
    pub air_hold_success: Option<AfncScene>,
    pub air_hold_goalline: Option<AfncScene>,
}

impl ChunithmVfxPack {
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path) -> Self {
        let dir = data_dir.join("acroarts");
        Self {
            tap_bomb: load_afb_scene(&dir.join("CHU_EF_Tap_bomb_v10.afb")),
            tap_reaction: load_afb_scene(&dir.join("CHU_EF_Tap_reaction_v10.afb"))
                .or_else(|| load_afb_scene(&dir.join("CHU_EF_Tap_reaction_v20.afb"))),
            tap_keybeam: load_afb_scene(&dir.join("CHU_EF_Tap_KeyBeam_v10.afb")),
            tap_text: load_afb_scene(&dir.join("CHU_EF_Tap_text_v10.afb")),
            air_action_text: load_afb_scene(&dir.join("CHU_EF_Tap_textAirAction_v10.afb")),
            extap_note: load_afb_scene(&dir.join("chu_ef_exnt_nml.afb")),
            extap_bg: EXBG_VARIANTS.map(|v| {
                let mut sc = load_afb_scene(&dir.join(format!("chu_ef_exbg_{v}.afb")));
                if matches!(v, "nml" | "down") {
                    sc.as_mut().map(turn_exbg_walls_along_lane);
                }
                sc
            }),
            flick_bomb: load_afb_scene(&dir.join("CHU_EF_Flick_bomb_v10.afb")),
            flick_reaction: load_afb_scene(&dir.join("CHU_EF_Flick_reaction_v10.afb"))
                .or_else(|| load_afb_scene(&dir.join("CHU_EF_Flick_reaction_v20.afb"))),
            hold_keep: load_afb_scene(&dir.join("CHU_EF_Slide_Keep_v10.afb")),
            air_up_bomb: load_width_variants(&dir, "chu_ef_air_bomb"),
            air_down_bomb: load_width_variants(&dir, "chu_ef_airdown_bomb"),
            air_hold_section: load_width_variants(&dir, "chu_ef_airhold_section"),
            air_action_end: load_afb_scene(&dir.join("CHU_EF_Airhold_Action_End_v10.afb")),
            air_hold_keep: load_afb_scene(&dir.join("CHU_EF_Airhold_Keep_v10.afb")),
            damage_lightning: load_afb_scene(&dir.join("chu_ef_dmg_notes_lightning_v110.afb")),
            damage_lightning_bg: load_afb_scene(&dir.join("chu_ef_dmg_notes_lightning_bg_v110.afb")),
            air_crush_fin: load_afb_scene(&dir.join("chu_ef_airlad_bombfin.afb")),
            air_float: load_afb_scene(&dir.join("CHU_EF_Airhold_Float_v10.afb")),
            air_hold_end: load_afb_scene(&dir.join("CHU_EF_Airhold_Normal_End_v10.afb")),
            air_bounce_text: load_afb_scene(&dir.join("CHU_EF_Airhold_Bounce_v10.afb")),
            air_bounce_keybeam: load_afb_scene(&dir.join("CHU_EF_AirBounce_KeyBeam_v10.afb")),
            air_bounce_fin: load_afb_scene(&dir.join("CHU_EF_AirBounce_BombFin_v10.afb")),
            air_sonicwave: load_afb_scene(&dir.join("CHU_EF_Airhold_Sonicwave01_v10.afb")),
            air_hold_success: load_afb_scene(&dir.join("CHU_EF_Airhold_Success_v10.afb")),
            air_hold_goalline: load_afb_scene(&dir.join("CHU_EF_Airhold_Success_Goalline_v10.afb")),
        }
    }
}

/// Turns the streak walls of `chu_ef_exbg_nml`/`down` to run along the lane.
///
/// The scenes author each wall as a flat 220×2 sprite in the XY plane, one instance at `x = ±62`
/// (leaning `∓3°`). Cabinet footage shows the game draws them as two curtains on either side of
/// the deck that run from the judgment line up the lane: on the first frame each wall is a line of
/// dots converging on the field's vanishing point, then its height grows (`+4` scale per frame)
/// into vertical streaks. A 90° yaw on the sprite reproduces that; it is appended after the
/// authored channels so their per-channel random draws stay the same.
fn turn_exbg_walls_along_lane(sc: &mut AfncScene) {
    for node in &mut sc.nodes {
        if matches!(node.kind, AfncNodeKind::Sprite3D(_)) {
            node.transform_channels.push(AfncTransformChannel {
                target_id: 0,
                mode: 0,
                channel: 1,
                duration_frames: 60.0,
                fps: 60.0,
                start: [0.0, 90.0, 0.0],
                delta_or_end: [0.0; 3],
                has_end: false,
            });
        }
    }
}

const EXBG_VARIANTS: [&str; 8] =
    ["nml", "down", "center", "horizontalLeft", "horizontalRight", "horizontalOut", "rotLeft", "rotRight"];
const AIR_BOMB_WIDTHS: [u8; 7] = [1, 2, 3, 4, 6, 8, 16];

fn load_width_variants(dir: &Path, stem: &str) -> Vec<(u8, AfncScene)> {
    AIR_BOMB_WIDTHS
        .iter()
        .filter_map(|&w| load_afb_scene(&dir.join(format!("{stem}_{w:02}.afb"))).map(|sc| (w, sc)))
        .collect()
}

/// Selects the smallest width variant `>= width` (falling back to the widest), matching
/// `chusanApp.exe:0x00b4522f..0x00b452c8` (`1, 2, 3, 4, 6, 8, 16`), and returns `(bucket_w, scene)`
/// so callers can apply the exact `width / bucket_w` horizontal scale (`0x00b45320`).
fn ceil_width(variants: &[(u8, AfncScene)], width: f64) -> Option<(u8, &AfncScene)> {
    let w_int = width.ceil().clamp(1.0, 16.0) as u8;
    variants
        .iter()
        .find(|&&(bw, _)| bw >= w_int)
        .or_else(|| variants.last())
        .map(|(bw, sc)| (*bw, sc))
}

impl ChunithmVfxPack {
    /// ExTap background variant for the note's direction.
    #[must_use]
    pub fn extap_bg_for(&self, dir: margrete_model::Direction) -> Option<&AfncScene> {
        use margrete_model::Direction as D;
        let idx = match dir {
            D::Down | D::DownLeft | D::DownRight => 1,
            D::Center => 2,
            D::Left => 3,
            D::Right => 4,
            D::InOut | D::OutIn => 5,
            D::RotateLeft => 6,
            D::RotateRight => 7,
            D::None | D::Auto | D::Up | D::UpLeft | D::UpRight => 0,
        };
        self.extap_bg[idx].as_ref().or(self.extap_bg[0].as_ref())
    }

    #[must_use]
    pub fn air_up_bomb_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_up_bomb, width)
    }

    #[must_use]
    pub fn air_down_bomb_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_down_bomb, width)
    }

    #[must_use]
    pub fn air_hold_section_for(&self, width: f64) -> Option<(u8, &AfncScene)> {
        ceil_width(&self.air_hold_section, width)
    }
}

/// Cached `.svo` model paired with its authored base lane width from `ModelTableRecord.bin`.
type SizedSvoSlot = OnceLock<Option<(Arc<SvoModel>, u32)>>;

/// Lock-free indexed cache of authentic CHUNITHM 3D `.svo` note/field meshes and `.uvc` animations.
#[derive(Debug)]
pub struct ChunithmNoteModels {
    svo_dir: PathBuf,
    db: Arc<crate::chunithm_db::ChunithmDatabase>,
    models: Mutex<HashMap<String, Option<Arc<SvoModel>>>>,
    // Lock-free `[width 0..=16]` tables for hot per-note SVO lookups (zero String alloc / zero Mutex).
    ground_caps: [[SizedSvoSlot; 17]; 9],
    extap_noeff: [SizedSvoSlot; 17],
    air_arrows: [[SizedSvoSlot; 17]; 8],
    ah_sdw: [SizedSvoSlot; 17],
    ah_act: [SizedSvoSlot; 17],
    ah_linetop: OnceLock<Option<Arc<SvoModel>>>,
    ah_linetop_pink: OnceLock<Option<Arc<SvoModel>>>,
    ah_roof_pink: [SizedSvoSlot; 17],
    air_lad: [SizedSvoSlot; 17],
    air_lad_top: [SizedSvoSlot; 17],
    air_lad_grd: SizedSvoSlot,
    air_arch_bar: SizedSvoSlot,
    goalline: OnceLock<Option<Arc<SvoModel>>>,
    barlines: [OnceLock<Option<Arc<SvoModel>>>; 10],
    pub uvc_extap: Option<Arc<UvcAnim>>,
    pub uvc_damage: Option<Arc<UvcAnim>>,
    pub uvc_airup: Option<Arc<UvcAnim>>,
    pub uvc_ahact: Option<Arc<UvcAnim>>,
    pub uvc_ahsdw: Option<Arc<UvcAnim>>,
    pub uvc_airlad: Option<Arc<UvcAnim>>,
    /// Official combo pop curve (`App/data/uvc/chu_mark_number_countup_v10.uvc`, 11f @ 60fps).
    pub uvc_combo_countup: Option<Arc<UvcAnim>>,
}

impl ChunithmNoteModels {
    #[must_use]
    pub fn load_from_data_dir(data_dir: &Path, db: Arc<crate::chunithm_db::ChunithmDatabase>) -> Self {
        let svo_dir = data_dir.join("svo");
        let uvc_dir = data_dir.join("uvc");
        Self {
            svo_dir,
            db,
            models: Mutex::new(HashMap::new()),
            ground_caps: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
            extap_noeff: std::array::from_fn(|_| OnceLock::new()),
            air_arrows: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
            ah_sdw: std::array::from_fn(|_| OnceLock::new()),
            ah_act: std::array::from_fn(|_| OnceLock::new()),
            ah_linetop: OnceLock::new(),
            ah_linetop_pink: OnceLock::new(),
            ah_roof_pink: std::array::from_fn(|_| OnceLock::new()),
            air_lad: std::array::from_fn(|_| OnceLock::new()),
            air_lad_top: std::array::from_fn(|_| OnceLock::new()),
            air_lad_grd: OnceLock::new(),
            air_arch_bar: OnceLock::new(),
            goalline: OnceLock::new(),
            barlines: std::array::from_fn(|_| OnceLock::new()),
            uvc_extap: load_uvc_anim(&uvc_dir.join("ntt_extap_nml.uvc")).map(Arc::new),
            uvc_damage: load_uvc_anim(&uvc_dir.join("ntt_dmg.uvc")).map(Arc::new),
            uvc_airup: load_uvc_anim(&uvc_dir.join("ntt_airup.uvc")).map(Arc::new),
            uvc_ahact: load_uvc_anim(&uvc_dir.join("ntt_ahact.uvc")).map(Arc::new),
            uvc_ahsdw: load_uvc_anim(&uvc_dir.join("ntt_ahsdw.uvc")).map(Arc::new),
            uvc_airlad: load_uvc_anim(&uvc_dir.join("ntt_airlad.uvc")).map(Arc::new),
            uvc_combo_countup: load_uvc_anim(&uvc_dir.join("chu_mark_number_countup_v10.uvc")).map(Arc::new),
        }
    }

    /// Lazily loads `<data_dir>/svo/{stem}.svo` by filename stem (without `.svo`).
    #[must_use]
    pub fn get(&self, stem: &str) -> Option<Arc<SvoModel>> {
        if let Ok(guard) = self.models.lock()
            && let Some(cached) = guard.get(stem)
        {
            return cached.clone();
        }
        let path = self.svo_dir.join(format!("{stem}.svo"));
        let loaded = std::fs::read(&path)
            .ok()
            .and_then(|bytes| SvoModel::parse(&bytes))
            .map(Arc::new);
        if let Ok(mut guard) = self.models.lock() {
            guard.insert(stem.to_owned(), loaded.clone());
        }
        loaded
    }

    /// Loads `<data_dir>/svo/{stem}.svo` paired with its authored base lane width from
    /// `ModelTableRecord.bin` (`chusanApp.exe:0xb55490` / `0xb55500`).
    fn get_sized(&self, stem: &str, requested_width: usize) -> Option<(Arc<SvoModel>, u32)> {
        let model = self.get(stem)?;
        let base_width = self.db.model_base_width(stem, requested_width);
        Some((model, base_width))
    }

    /// Lock-free O(1) lookup for ground note cap `.svo` and its `ModelTableRecord` base width
    /// (`sprite_id` 0..=8, `iw` 1..=16).
    #[inline]
    #[must_use]
    pub fn ground_cap(&self, sprite_id: u8, iw: usize) -> Option<(&SvoModel, u32)> {
        let kind = usize::from(sprite_id.min(8));
        let w = iw.clamp(1, 16);
        self.ground_caps[kind][w]
            .get_or_init(|| {
                let stem = match kind {
                    0 => "ntt_holdend",
                    1 => "ntt_slideend",
                    2 => "ntt_ahtapend",
                    3 => "ntt_hold",
                    4 => "ntt_slide",
                    5 => "ntt_tap",
                    6 => "ntt_flick",
                    7 => "ntt_extap",
                    _ => "ntt_dmg",
                };
                self.get_sized(&format!("{stem}_{w:02}"), w).or_else(|| match kind {
                    1 => self.get_sized(&format!("ntt_slide_{w:02}"), w),
                    2 => self.get_sized(&format!("ntt_holdend_{w:02}"), w),
                    _ => None,
                })
            })
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for air arrow `.svo` and its `ModelTableRecord` base width
    /// (`down`, `is_tilt`, `inverted`, `iw` 1..=16).
    #[inline]
    #[must_use]
    pub fn air_arrow(&self, down: bool, is_tilt: bool, inverted: bool, iw: usize) -> Option<(&SvoModel, u32)> {
        let kind = (usize::from(down) << 2) | (usize::from(is_tilt) << 1) | usize::from(inverted);
        let w = iw.clamp(1, 16);
        self.air_arrows[kind][w]
            .get_or_init(|| {
                let suffix = match (down, inverted) {
                    (false, true) => "_pnk",
                    (true, true) => "_grn",
                    _ => "",
                };
                let prefix = match (down, is_tilt) {
                    (false, false) => "ntt_airup",
                    (false, true) => "ntt_airuptilt",
                    (true, false) => "ntt_airdw",
                    (true, true) => "ntt_airdwtilt",
                };
                self.get_sized(&format!("{prefix}_{w:02}{suffix}"), w)
            })
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirAction shadow/ladder `.svo` (`ntt_ahsdw_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn air_action_shadow(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, 16);
        self.ah_sdw[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahsdw_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirAction step `.svo` (`ntt_ahact_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn air_action(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, 16);
        self.ah_act[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahact_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirCrush bar `.svo` (`ntt_airladtop` / `ntt_airlad`) and base width.
    #[inline]
    #[must_use]
    pub fn air_crush_bar(&self, is_head: bool, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, 16);
        if is_head {
            self.air_lad_top[w]
                .get_or_init(|| {
                    self.get_sized(&format!("ntt_airladtop_{w:02}"), w)
                        .or_else(|| self.get_sized(&format!("ntt_airlad_{w:02}"), w))
                })
                .as_ref()
                .map(|(m, bw)| (m.as_ref(), *bw))
        } else {
            self.air_lad[w]
                .get_or_init(|| self.get_sized(&format!("ntt_airlad_{w:02}"), w))
                .as_ref()
                .map(|(m, bw)| (m.as_ref(), *bw))
        }
    }

    /// Lock-free O(1) lookup for no-effect ExTAP `.svo` (`ntt_extap_noeff_{01..16}`) and base width.
    #[inline]
    #[must_use]
    pub fn extap_noeff(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, 16);
        self.extap_noeff[w]
            .get_or_init(|| self.get_sized(&format!("ntt_extap_noeff_{w:02}"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for AirHold/AirSlide top cap `.svo` (`ntt_ahlinetop[_pink]`).
    #[inline]
    #[must_use]
    pub fn air_hold_line_top(&self, inverted: bool) -> Option<&SvoModel> {
        if inverted {
            self.ah_linetop_pink
                .get_or_init(|| self.get("ntt_ahlinetop_pink"))
                .as_deref()
        } else {
            self.ah_linetop
                .get_or_init(|| self.get("ntt_ahlinetop"))
                .as_deref()
        }
    }

    /// Lock-free O(1) lookup for inverted AirHold/AirSlide 3D roof `.svo` (`ntt_ahroof_{01..16}_pink`) and base width.
    #[inline]
    #[must_use]
    pub fn air_hold_roof_pink(&self, iw: usize) -> Option<(&SvoModel, u32)> {
        let w = iw.clamp(1, 16);
        self.ah_roof_pink[w]
            .get_or_init(|| self.get_sized(&format!("ntt_ahroof_{w:02}_pink"), w))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for ground-level AirLadder bar (`ntt_airladgrd_04.svo`) and base width.
    #[inline]
    #[must_use]
    pub fn air_crush_ground_bar(&self) -> Option<(&SvoModel, u32)> {
        self.air_lad_grd
            .get_or_init(|| self.get_sized("ntt_airladgrd_04", 4))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for decorative AirArch bar (`ntt_airarch_bar.svo`) and base width.
    #[inline]
    #[must_use]
    pub fn air_arch_bar(&self) -> Option<(&SvoModel, u32)> {
        self.air_arch_bar
            .get_or_init(|| self.get_sized("ntt_airarch_bar", 4))
            .as_ref()
            .map(|(m, bw)| (m.as_ref(), *bw))
    }

    /// Lock-free O(1) lookup for `chu_goalline_v10.svo`.
    #[inline]
    #[must_use]
    pub fn goalline(&self) -> Option<&SvoModel> {
        self.goalline
            .get_or_init(|| self.get("chu_goalline_v10"))
            .as_deref()
    }

    /// Lock-free O(1) lookup for `chu_barline_{color_key}_v10.svo`.
    #[inline]
    #[must_use]
    pub fn barline(&self, color_key: &str) -> Option<&SvoModel> {
        let idx = match color_key {
            "purple" => 1,
            "blue" => 2,
            "green" => 3,
            "olive" => 4,
            "orange" => 5,
            "red" => 6,
            "skyblue" => 7,
            "yellow" => 8,
            "navy" => 9,
            _ => 0,
        };
        let key = match idx {
            1 => "purple",
            2 => "blue",
            3 => "green",
            4 => "olive",
            5 => "orange",
            6 => "red",
            7 => "skyblue",
            8 => "yellow",
            9 => "navy",
            _ => "white",
        };
        self.barlines[idx]
            .get_or_init(|| {
                self.get(&format!("chu_barline_{key}_v10"))
                    .or_else(|| self.get("chu_barline_white_v10"))
            })
            .as_deref()
    }
}

#[derive(Debug, Default)]
pub struct ChartPrewarmPlan {
    pub svo_stems: Vec<String>,
    pub has_air: bool,
    pub has_air_long: bool,
    pub has_air_crush: bool,
    pub has_extap: bool,
    pub has_flick: bool,
    pub has_damage: bool,
}

#[must_use]
pub fn collect_chart_prewarm_plan(chart: &CompiledChart) -> ChartPrewarmPlan {
    let mut stems = HashSet::new();
    stems.insert("chu_goalline_v10".to_owned());
    stems.insert("chu_barline_white_v10".to_owned());
    let mut plan = ChartPrewarmPlan::default();
    for note in &chart.notes {
        let iw = note.width.clamp(1, 16);
        match &note.kind {
            PlayNoteKind::Tap => {
                stems.insert(format!("ntt_tap_{iw:02}"));
            }
            PlayNoteKind::ExTap(_) => {
                plan.has_extap = true;
                stems.insert(format!("ntt_extap_{iw:02}"));
            }
            PlayNoteKind::Flick(_) => {
                plan.has_flick = true;
                stems.insert(format!("ntt_flick_{iw:02}"));
            }
            PlayNoteKind::Damage => {
                plan.has_damage = true;
                stems.insert(format!("ntt_dmg_{iw:02}"));
            }
            PlayNoteKind::Hold => {
                stems.insert(format!("ntt_hold_{iw:02}"));
                stems.insert(format!("ntt_holdend_{iw:02}"));
                if let Some(tail) = note.path.last() {
                    let tw = (tail.width.round() as u32).clamp(1, 16);
                    stems.insert(format!("ntt_holdend_{tw:02}"));
                }
            }
            PlayNoteKind::Slide => {
                stems.insert(format!("ntt_slide_{iw:02}"));
                stems.insert(format!("ntt_slideend_{iw:02}"));
                stems.insert(format!("ntt_ahtapend_{iw:02}"));
                stems.insert(format!("ntt_holdend_{iw:02}"));
                if let Some(tail) = note.path.last() {
                    let tw = (tail.width.round() as u32).clamp(1, 16);
                    stems.insert(format!("ntt_slide_{tw:02}"));
                    stems.insert(format!("ntt_slideend_{tw:02}"));
                    stems.insert(format!("ntt_ahtapend_{tw:02}"));
                    stems.insert(format!("ntt_holdend_{tw:02}"));
                }
            }
            PlayNoteKind::Air { down, dir, inverted, .. } => {
                plan.has_air = true;
                let is_tilt = matches!(
                    dir,
                    Direction::Left
                        | Direction::Right
                        | Direction::UpLeft
                        | Direction::UpRight
                        | Direction::DownLeft
                        | Direction::DownRight
                );
                let suffix = match (down, inverted) {
                    (false, true) => "_pnk",
                    (true, true) => "_grn",
                    _ => "",
                };
                let stem = match (down, is_tilt) {
                    (false, false) => format!("ntt_airup_{iw:02}{suffix}"),
                    (false, true) => format!("ntt_airuptilt_{iw:02}{suffix}"),
                    (true, false) => format!("ntt_airdw_{iw:02}{suffix}"),
                    (true, true) => format!("ntt_airdwtilt_{iw:02}{suffix}"),
                };
                stems.insert(stem);
            }
            PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => {
                plan.has_air = true;
                plan.has_air_long = true;
                stems.insert(format!("ntt_ahact_{iw:02}"));
                stems.insert(format!("ntt_ahsdw_{iw:02}"));
                for node in note.path.iter().skip(1) {
                    if node.is_action_or_relay && !node.hidden_tail {
                        let nw = (node.width.round() as u32).clamp(1, 16);
                        stems.insert(format!("ntt_ahact_{nw:02}"));
                        stems.insert(format!("ntt_ahsdw_{nw:02}"));
                    }
                }
            }
            PlayNoteKind::AirCrush { .. } => {
                plan.has_air = true;
                plan.has_air_crush = true;
                stems.insert(format!("ntt_airladtop_{iw:02}"));
                stems.insert(format!("ntt_airlad_{iw:02}"));
                for tk in &note.ticks {
                    let tw = (tk.width.round() as u32).clamp(1, 16);
                    stems.insert(format!("ntt_airlad_{tw:02}"));
                }
            }
        }
    }
    plan.svo_stems = stems.into_iter().collect();
    plan
}

/// Live cached runtime loader for one user-supplied CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmRuntimePack {
    pub roots: ChunithmRoots,
    pub catalog: Arc<ChunithmCatalog>,
    pub db: Arc<crate::chunithm_db::ChunithmDatabase>,
    hud: OnceLock<Option<Arc<ChunithmSurfRideHud>>>,
    playfield: OnceLock<Arc<ChunithmPlayfieldTex>>,
    note_models: OnceLock<Arc<ChunithmNoteModels>>,
    vfx: OnceLock<Arc<ChunithmVfxPack>>,
    stages: Mutex<HashMap<String, Option<Arc<LoadedStage>>>>,
    textures: Mutex<HashMap<PathBuf, Option<GpuTexture>>>,
    characters: Mutex<HashMap<String, Arc<LoadedCharacterTextures>>>,
}

impl ChunithmRuntimePack {
    /// Scans the folder metadata and constructs a lazy runtime pack.
    #[must_use]
    pub fn open(dir: &Path) -> Option<Self> {
        let roots = resolve_chunithm_roots(dir)?;
        let catalog = Arc::new(ChunithmCatalog::scan(&roots));
        let db = Arc::new(crate::chunithm_db::ChunithmDatabase::load(&roots));
        Some(Self {
            roots,
            catalog,
            db,
            hud: OnceLock::new(),
            playfield: OnceLock::new(),
            note_models: OnceLock::new(),
            vfx: OnceLock::new(),
            stages: Mutex::new(HashMap::new()),
            textures: Mutex::new(HashMap::new()),
            characters: Mutex::new(HashMap::new()),
        })
    }

    /// Lazily loads the 4 official SurfRide `.srd` HUD projects + atlases.
    #[must_use]
    pub fn hud(&self) -> Option<Arc<ChunithmSurfRideHud>> {
        self.hud
            .get_or_init(|| ChunithmSurfRideHud::load_from_data_dir(&self.roots.data_dir).map(Arc::new))
            .clone()
    }

    /// Lazily loads CHUNITHM playfield note/line/combo/judgment textures.
    #[must_use]
    pub fn playfield_tex(&self) -> Arc<ChunithmPlayfieldTex> {
        Arc::clone(self.playfield.get_or_init(|| {
            Arc::new(ChunithmPlayfieldTex::load_from_data_dir(&self.roots.data_dir, Some(&self.db)))
        }))
    }

    /// Lazily loads CHUNITHM 3D `.svo` note/field models and `.uvc` animations.
    #[must_use]
    pub fn note_models(&self) -> Arc<ChunithmNoteModels> {
        Arc::clone(self.note_models.get_or_init(|| {
            Arc::new(ChunithmNoteModels::load_from_data_dir(&self.roots.data_dir, Arc::clone(&self.db)))
        }))
    }

    /// Lazily loads CHUNITHM AcroArts gameplay hit/hold VFX.
    #[must_use]
    pub fn vfx(&self) -> Arc<ChunithmVfxPack> {
        Arc::clone(self.vfx.get_or_init(|| Arc::new(ChunithmVfxPack::load_from_data_dir(&self.roots.data_dir))))
    }

    pub fn prewarm_plan(&self, plan: &ChartPrewarmPlan) {
        let models = self.note_models();
        for stem in &plan.svo_stems {
            if let Some(svo) = models.get(stem) {
                svo.predecode_textures();
            }
        }
        let vfx = self.vfx();
        for sc in [
            vfx.tap_bomb.as_ref(),
            vfx.tap_reaction.as_ref(),
            vfx.tap_keybeam.as_ref(),
            vfx.tap_text.as_ref(),
            vfx.hold_keep.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            sc.predecode_textures();
        }
        if plan.has_air {
            for (_, sc) in &vfx.air_up_bomb {
                sc.predecode_textures();
            }
            for (_, sc) in &vfx.air_down_bomb {
                sc.predecode_textures();
            }
            for sc in [vfx.air_float.as_ref(), vfx.air_action_text.as_ref()].into_iter().flatten() {
                sc.predecode_textures();
            }
        }
        if plan.has_air_long {
            for (_, sc) in &vfx.air_hold_section {
                sc.predecode_textures();
            }
            for sc in [
                vfx.air_action_end.as_ref(),
                vfx.air_hold_keep.as_ref(),
                vfx.air_hold_end.as_ref(),
                vfx.air_bounce_text.as_ref(),
                vfx.air_bounce_keybeam.as_ref(),
                vfx.air_bounce_fin.as_ref(),
                vfx.air_sonicwave.as_ref(),
                vfx.air_hold_success.as_ref(),
                vfx.air_hold_goalline.as_ref(),
            ]
            .into_iter()
            .flatten()
            {
                sc.predecode_textures();
            }
        }
        if plan.has_air_crush
            && let Some(sc) = &vfx.air_crush_fin
        {
            sc.predecode_textures();
        }
        if plan.has_extap {
            if let Some(sc) = &vfx.extap_note {
                sc.predecode_textures();
            }
            for sc in vfx.extap_bg.iter().flatten() {
                sc.predecode_textures();
            }
        }
        if plan.has_flick {
            for sc in [vfx.flick_bomb.as_ref(), vfx.flick_reaction.as_ref()].into_iter().flatten() {
                sc.predecode_textures();
            }
        }
        if plan.has_damage {
            for sc in [vfx.damage_lightning.as_ref(), vfx.damage_lightning_bg.as_ref()].into_iter().flatten() {
                sc.predecode_textures();
            }
        }
    }

    /// Lazily loads and caches a stage (`st_*.afb` + `nf_*.afb`) by `StageEntry::id`.
    #[must_use]
    pub fn load_stage(&self, stage_id: &str) -> Option<Arc<LoadedStage>> {
        let entry = self.catalog.find_stage(stage_id)?;
        let key = entry.id.clone();
        if let Ok(guard) = self.stages.lock()
            && let Some(cached) = guard.get(&key) {
                return cached.clone();
            }
        let stage_scene = load_afb_scene(&entry.stage_afb);
        let nf_bytes = entry.notefield_afb.as_ref().and_then(|p| std::fs::read(p).ok());
        let notefield = nf_bytes.as_deref().map_or_else(
            || NoteFieldStyle::from_nf_afb(&[], &entry.line_color),
            |bytes| NoteFieldStyle::from_nf_afb(bytes, &entry.line_color),
        );
        let notefield_scene = nf_bytes.as_deref().and_then(AfncScene::parse);
        let loaded = stage_scene.map(|sc| {
            // Pre-decode all stage and notefield textures upfront so switching to FEVER or
            // FINISH stage motions mid-song never stalls the render thread on a lazy DDS decode.
            sc.predecode_textures();
            if let Some(nf) = &notefield_scene {
                nf.predecode_textures();
            }
            let stage_vert_count: usize = sc
                .resources
                .iter()
                .map(|r| match r {
                    crate::acroarts::afnc::AfrcResource::Svo(svo) => {
                        svo.batches.iter().map(|b| b.gpu_mesh.vertices.len()).sum()
                    }
                    _ => 0,
                })
                .sum();
            let stage_splits = [
                sc.compute_stage_split(None),
                sc.compute_stage_split(Some(1)),
                sc.compute_stage_split(Some(2)),
            ];
            let notefield_animated = notefield_scene.as_ref().is_some_and(|nf| {
                let s = nf.compute_stage_split(None);
                !s.can_split || s.has_dynamic_drawables
            });
            Arc::new(LoadedStage {
                id: key.clone(),
                stage_scene: sc,
                notefield,
                notefield_scene,
                stage_vert_count,
                stage_splits,
                notefield_animated,
            })
        });
        if let Ok(mut guard) = self.stages.lock() {
            guard.clear();
            guard.insert(key, loaded.clone());
        }
        loaded
    }

    /// Lazily loads a DDS texture by absolute path with LRU-like cap.
    #[must_use]
    pub fn load_dds_cached(&self, path: &Path) -> Option<GpuTexture> {
        if let Ok(guard) = self.textures.lock()
            && let Some(cached) = guard.get(path) {
                return cached.clone();
            }
        let loaded = load_dds_texture(path);
        if let Ok(mut guard) = self.textures.lock() {
            if guard.len() >= 64 {
                guard.clear();
            }
            guard.insert(path.to_path_buf(), loaded.clone());
        }
        loaded
    }

    #[must_use]
    pub fn load_frame_tex(&self, frame_id: &str) -> Option<GpuTexture> {
        let entry = self.catalog.find_frame(frame_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    #[must_use]
    pub fn load_nameplate_tex(&self, nameplate_id: &str) -> Option<GpuTexture> {
        let entry = self.catalog.find_nameplate(nameplate_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    /// Loads an official CHUNITHM Field Wall DDS texture (`A000/ddsFieldWall/`).
    #[must_use]
    pub fn load_field_wall_tex(&self, field_wall_id: &str) -> Option<GpuTexture> {
        let entry = self.catalog.find_field_wall(field_wall_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    /// Loads the 7 configured CHUNITHM Avatar accessory textures (`[Wear, Head, Face, Skin, Item, Front, Back]`).
    /// Returns `(tex, is_default_empty)` for each slot where `is_default_empty` is true for default
    /// transparent slots (`01300001` Face, `01500001` Item, `01600001` Front, `01700001` Back).
    #[must_use]
    pub fn load_avatar_accessories(&self, ids: [&str; 7]) -> [Option<(GpuTexture, bool)>; 7] {
        std::array::from_fn(|cat_idx| {
            let entry = self.catalog.find_avatar_accessory(cat_idx, ids[cat_idx])?;
            let default_num = (cat_idx as u32 + 1) * 100_000 + 1_000_001;
            let is_default_empty = matches!(cat_idx, 2 | 4 | 5 | 6) && entry.num_id == default_num;
            if is_default_empty {
                return Some((self.load_dds_cached(&entry.texture_path)?, true));
            }
            let tex = self.load_dds_cached(&entry.texture_path)?;
            Some((tex, false))
        })
    }

    /// Returns `(image_tex, text_label, rare_type)` for a trophy ID.
    #[must_use]
    pub fn load_trophy(&self, trophy_id: &str) -> (Option<GpuTexture>, String, u32) {
        let Some(entry) = self.catalog.find_trophy(trophy_id) else {
            return (None, String::new(), 0);
        };
        let tex = entry.image_path.as_deref().and_then(|p| self.load_dds_cached(p));
        (tex, entry.name.clone(), entry.rare_type)
    }

    /// Lazily loads a character's bust (`_01.dds`) and icon (`_02.dds`) via `ddsImage/ddsImage{id:06}`.
    #[must_use]
    pub fn load_character_tex(&self, chara_id: &str) -> Arc<LoadedCharacterTextures> {
        let Some(entry) = self.catalog.find_character(chara_id) else {
            return Arc::new(LoadedCharacterTextures { bust: None, icon: None });
        };
        if let Ok(guard) = self.characters.lock()
            && let Some(cached) = guard.get(&entry.id) {
                return Arc::clone(cached);
            }

        let (bust_path, icon_path) = resolve_dds_image_paths(&self.roots, entry.dds_image_id);
        let loaded = Arc::new(LoadedCharacterTextures {
            bust: bust_path.as_deref().and_then(|p| self.load_dds_cached(p)),
            icon: icon_path.as_deref().and_then(|p| self.load_dds_cached(p)),
        });

        if let Ok(mut guard) = self.characters.lock() {
            if guard.len() >= 16 {
                guard.clear();
            }
            guard.insert(entry.id.clone(), Arc::clone(&loaded));
        }
        loaded
    }
}

/// Global cache keyed by raw user path string so render frames and Preferences share one scan.
struct GlobalPackCache {
    path: String,
    pack: Option<Arc<ChunithmRuntimePack>>,
}

static GLOBAL_PACK: OnceLock<Mutex<Option<GlobalPackCache>>> = OnceLock::new();

/// Returns the cached [`ChunithmRuntimePack`] for `dir`, scanning once on first access or path change.
#[must_use]
pub fn get_or_load_pack(dir: &str) -> Option<Arc<ChunithmRuntimePack>> {
    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lock = GLOBAL_PACK.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = lock.lock()
        && let Some(cached) = guard.as_ref()
            && cached.path == trimmed {
                return cached.pack.clone();
            }
    let loaded = ChunithmRuntimePack::open(Path::new(trimmed)).map(Arc::new);
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(GlobalPackCache { path: trimmed.to_owned(), pack: loaded.clone() });
    }
    loaded
}

/// Forces a fresh scan of `dir` (called when the user clicks Rescan in Preferences).
#[must_use]
pub fn rescan_pack(dir: &str) -> Option<Arc<ChunithmRuntimePack>> {
    let trimmed = dir.trim();
    let lock = GLOBAL_PACK.get_or_init(|| Mutex::new(None));
    if trimmed.is_empty() {
        if let Ok(mut guard) = lock.lock() {
            *guard = None;
        }
        return None;
    }
    let loaded = ChunithmRuntimePack::open(Path::new(trimmed)).map(Arc::new);
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(GlobalPackCache { path: trimmed.to_owned(), pack: loaded.clone() });
    }
    loaded
}

/// Returns the scanned [`ChunithmCatalog`] for `dir` if valid.
#[must_use]
pub fn catalog_for_dir(dir: &str) -> Option<Arc<ChunithmCatalog>> {
    get_or_load_pack(dir).map(|p| Arc::clone(&p.catalog))
}

// -----------------------------------------------------------------------------
// Fast XML metadata scanners & binary texture helpers
// -----------------------------------------------------------------------------

fn read_xml_prefix(path: &Path, max_bytes: usize) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut buf = vec![0u8; max_bytes];
    let n = file.read(&mut buf).ok()?;
    buf.truncate(n);
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn extract_tag<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = start + xml[start..].find(&close)?;
    Some(xml[start..end].trim())
}

fn extract_nested_tag<'a>(xml: &'a str, outer: &str, inner: &str) -> Option<&'a str> {
    let block = extract_tag(xml, outer)?;
    extract_tag(block, inner)
}

fn unescape_xml(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_trailing_u32(s: &str) -> u32 {
    let digits: String = s.chars().rev().take_while(char::is_ascii_digit).collect();
    let rev: String = digits.chars().rev().collect();
    rev.parse::<u32>().unwrap_or(0)
}

fn scan_stages(pack: &Path, out: &mut BTreeMap<u32, StageEntry>) {
    let dir = pack.join("stage");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let xml_path = item_dir.join("Stage.xml");
        let Some(xml) = read_xml_prefix(&xml_path, 2048) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(base_file) = extract_nested_tag(&xml, "baseFile", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let stage_afb = item_dir.join(base_file);
        if !stage_afb.is_file() {
            continue;
        }
        let notefield_afb = extract_nested_tag(&xml, "notesFieldFile", "path")
            .filter(|s| !s.is_empty())
            .map(|p| item_dir.join(p))
            .filter(|p| p.is_file());
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let line_color = extract_nested_tag(&xml, "notesFieldLine", "str")
            .unwrap_or("White")
            .to_owned();
        out.insert(
            num_id,
            StageEntry { id: id.to_owned(), num_id, name, line_color, stage_afb, notefield_afb },
        );
    }
}

fn scan_images(pack: &Path, subdir: &str, xml_file: &str, out: &mut BTreeMap<u32, ImageEntry>) {
    let dir = pack.join(subdir);
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_dir.join(xml_file), 1536) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(img_rel) = extract_nested_tag(&xml, "image", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let image_path = item_dir.join(img_rel);
        if !image_path.is_file() {
            continue;
        }
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        out.insert(num_id, ImageEntry { id: id.to_owned(), num_id, name, image_path });
    }
}

fn scan_trophies(pack: &Path, out: &mut BTreeMap<u32, TrophyEntry>) {
    let dir = pack.join("trophy");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_dir.join("Trophy.xml"), 1024) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let rare_type = extract_tag(&xml, "rareType")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let image_path = extract_nested_tag(&xml, "image", "path")
            .filter(|s| !s.is_empty())
            .map(|rel| item_dir.join(rel))
            .filter(|p| p.is_file());
        out.insert(num_id, TrophyEntry { id: id.to_owned(), num_id, name, rare_type, image_path });
    }
}

/// Parses one CHUNITHM `music/music*/` directory's `Music.xml` into a [`MusicEntry`].
#[must_use]
pub fn parse_music_xml_dir(item_dir: &Path) -> Option<MusicEntry> {
    let xml_path = item_dir.join("Music.xml");
    let xml = read_xml_prefix(&xml_path, 8192)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|s| !s.is_empty())?;
    let num_id = extract_nested_tag(&xml, "name", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let title = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
    let sort_name = extract_tag(&xml, "sortName").map_or_else(|| title.clone(), unescape_xml);
    let artist = unescape_xml(extract_nested_tag(&xml, "artistName", "str").unwrap_or(""));
    let genre = unescape_xml(
        extract_tag(&xml, "genreNames")
            .and_then(|g| extract_nested_tag(g, "StringID", "str"))
            .unwrap_or(""),
    );
    let jacket_path = extract_nested_tag(&xml, "jaketFile", "path")
        .filter(|s| !s.is_empty())
        .map(|rel| item_dir.join(rel))
        .filter(|p| p.is_file());
    let cue_id = extract_nested_tag(&xml, "cueFileName", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(num_id);
    let stage_num_id = extract_nested_tag(&xml, "stageName", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1);
    let we_tag = unescape_xml(
        extract_nested_tag(&xml, "worldsEndTagName", "str")
            .filter(|s| !s.is_empty() && *s != "Invalid")
            .unwrap_or(""),
    );
    let star_dif_type = extract_tag(&xml, "starDifType")
        .and_then(|s| s.parse::<u8>().ok())
        .unwrap_or(0);

    let mut fumens = Vec::new();
    if let Some(fumens_block) = extract_tag(&xml, "fumens") {
        let mut rest = fumens_block;
        while let Some(open) = rest.find("<MusicFumenData>") {
            let after = &rest[open + "<MusicFumenData>".len()..];
            let Some(close) = after.find("</MusicFumenData>") else { break };
            let block = &after[..close];
            rest = &after[close + "</MusicFumenData>".len()..];
            if extract_tag(block, "enable") != Some("true") {
                continue;
            }
            let Some(file_rel) = extract_nested_tag(block, "file", "path").filter(|s| !s.is_empty()) else {
                continue;
            };
            let c2s_path = item_dir.join(file_rel);
            if !c2s_path.is_file() {
                continue;
            }
            let diff_id = extract_nested_tag(block, "type", "id")
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(3);
            let difficulty = match diff_id {
                0 => margrete_model::Difficulty::Basic,
                1 => margrete_model::Difficulty::Advanced,
                2 => margrete_model::Difficulty::Expert,
                4 => margrete_model::Difficulty::Ultima,
                5 => margrete_model::Difficulty::WorldsEnd,
                _ => margrete_model::Difficulty::Master,
            };
            let level = extract_tag(block, "level").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let level_dec = extract_tag(block, "levelDecimal").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let chart_constant = f64::from(level) + f64::from(level_dec) / 100.0;
            let level_text = if difficulty == margrete_model::Difficulty::WorldsEnd {
                let stars = star_dif_type.saturating_add(1).div_ceil(2).clamp(1, 5);
                stars.to_string()
            } else if level_dec >= 50 {
                format!("{level}+")
            } else {
                level.to_string()
            };
            fumens.push(FumenEntry { difficulty, level_text, chart_constant, c2s_path });
        }
    }
    if fumens.is_empty() {
        return None;
    }
    Some(MusicEntry {
        id: id.to_owned(),
        num_id,
        title,
        sort_name,
        artist,
        genre,
        jacket_path,
        cue_id,
        stage_num_id,
        we_tag,
        star_dif_type,
        fumens,
    })
}

fn scan_music(pack: &Path, out: &mut BTreeMap<u32, MusicEntry>) {
    let dir = pack.join("music");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        if let Some(music) = parse_music_xml_dir(&item_dir) {
            out.insert(music.num_id, music);
        }
    }
}

/// Resolves the `.awb` BGM file for `cue_id` across `roots.packs` (newest override first).
#[must_use]
pub fn resolve_cue_awb(roots: &ChunithmRoots, cue_id: u32) -> Option<PathBuf> {
    let folder = format!("cueFile{cue_id:06}");
    let exact = format!("music{cue_id:04}.awb");
    for pack in roots.packs.iter().rev() {
        let dir = pack.join("cueFile").join(&folder);
        if !dir.is_dir() {
            continue;
        }
        let candidate = dir.join(&exact);
        if candidate.is_file() {
            return Some(candidate);
        }
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("awb")) {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// Decodes a CHUNITHM `.awb` (AFS2 + encrypted CRI HCA) into a cached `.wav` file inside `cache_dir`.
///
/// Uses the CHUNITHM HCA key (`0x0074FF1FCE264700`) extracted from `chusanApp.exe` and decodes via
/// `ffmpeg`'s built-in CRI HCA demuxer/decoder.
#[must_use]
pub fn decode_chunithm_bgm_to_wav(awb_path: &Path, cache_dir: &Path) -> Option<PathBuf> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let stem = awb_path.file_stem()?.to_string_lossy();
    let _ = std::fs::create_dir_all(cache_dir);
    let out_wav = cache_dir.join(format!("{stem}.wav"));
    if out_wav.metadata().is_ok_and(|m| m.len() > 1024) {
        return Some(out_wav);
    }

    let bytes = std::fs::read(awb_path).ok()?;
    if bytes.len() < 16 || &bytes[..4] != b"AFS2" {
        return None;
    }
    let off_sz = usize::from(bytes[5]);
    let id_sz = usize::from(bytes[6]);
    let count = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let align = usize::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    let subkey = u16::from_le_bytes([bytes[14], bytes[15]]);
    if count == 0 || align == 0 || (off_sz != 2 && off_sz != 4) {
        return None;
    }
    let off_pos = 16usize.checked_add(count.checked_mul(id_sz)?)?;
    if bytes.len() < off_pos.checked_add((count + 1).checked_mul(off_sz)?)? {
        return None;
    }
    let read_off = |i: usize| -> usize {
        let p = off_pos + i * off_sz;
        if off_sz == 2 {
            usize::from(u16::from_le_bytes([bytes[p], bytes[p + 1]]))
        } else {
            u32::from_le_bytes([bytes[p], bytes[p + 1], bytes[p + 2], bytes[p + 3]]) as usize
        }
    };
    let o0 = read_off(0).div_ceil(align) * align;
    let o1 = read_off(1).min(bytes.len());
    if o0 >= o1 {
        return None;
    }
    let hca = &bytes[o0..o1];

    let tmp_wav = cache_dir.join(format!("{stem}.tmp.wav"));
    let mut child = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-hca_lowkey",
            "3458615040",
            "-hca_highkey",
            "7667487",
            "-hca_subkey",
            &subkey.to_string(),
            "-f",
            "hca",
            "-i",
            "pipe:0",
            "-f",
            "wav",
            "-y",
        ])
        .arg(&tmp_wav)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(hca);
    }
    let status = child.wait().ok()?;
    if status.success() && tmp_wav.metadata().is_ok_and(|m| m.len() > 1024) {
        let _ = std::fs::rename(&tmp_wav, &out_wav);
        Some(out_wav)
    } else {
        let _ = std::fs::remove_file(&tmp_wav);
        None
    }
}

fn scan_characters(pack: &Path, out: &mut BTreeMap<u32, CharaEntry>) {
    let dir = pack.join("chara");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_dir.join("Chara.xml"), 1536) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let dds_image_id = extract_nested_tag(&xml, "defaultImages", "id")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(-1);
        if dds_image_id < 0 {
            continue;
        }
        out.insert(num_id, CharaEntry { id: id.to_owned(), num_id, name, dds_image_id });
    }
}

/// Resolves `(bust_path, icon_path)` for `ddsImage{image_id:06}` across packs (newest first).
fn resolve_dds_image_paths(roots: &ChunithmRoots, image_id: i32) -> (Option<PathBuf>, Option<PathBuf>) {
    if image_id < 0 {
        return (None, None);
    }
    let folder = format!("ddsImage{image_id:06}");
    for pack in roots.packs.iter().rev() {
        let dir = pack.join("ddsImage").join(&folder);
        let xml_path = dir.join("DDSImage.xml");
        if let Some(xml) = read_xml_prefix(&xml_path, 1024) {
            let bust = extract_nested_tag(&xml, "ddsFile1", "path")
                .filter(|s| !s.is_empty())
                .map(|r| dir.join(r))
                .filter(|p| p.is_file());
            let icon = extract_nested_tag(&xml, "ddsFile2", "path")
                .filter(|s| !s.is_empty())
                .map(|r| dir.join(r))
                .filter(|p| p.is_file());
            if bust.is_some() || icon.is_some() {
                return (bust, icon);
            }
        }
    }
    (None, None)
}

fn load_dds_texture(path: &Path) -> Option<GpuTexture> {
    let bytes = std::fs::read(path).ok()?;
    Texture::dds_dimensions(&bytes)?;
    Some(GpuTexture::from_texture(Arc::new(Texture::from_dds_2d(&bytes))))
}

fn load_svo_first_texture(path: &Path) -> Option<GpuTexture> {
    let bytes = std::fs::read(path).ok()?;
    let model = SvoModel::parse(&bytes)?;
    model.materials.into_iter().find_map(|m| m.texture)
}

fn load_afb_scene(path: &Path) -> Option<AfncScene> {
    let bytes = std::fs::read(path).ok()?;
    AfncScene::parse(&bytes)
}

fn load_uvc_anim(path: &Path) -> Option<UvcAnim> {
    let bytes = std::fs::read(path).ok()?;
    UvcAnim::parse(&bytes)
}

fn parse_color_filter_120fps(path: &Path) -> Option<ColorFilter120Params> {
    let raw = std::fs::read(path).ok()?;
    if raw.len() < 0x190 || &raw[..4] != b"FILS" {
        return None;
    }
    let gamma_scale = f32::from_le_bytes([raw[0x184], raw[0x185], raw[0x186], raw[0x187]]);
    let brightness = f32::from_le_bytes([raw[0x188], raw[0x189], raw[0x18a], raw[0x18b]]);
    let contrast = f32::from_le_bytes([raw[0x18c], raw[0x18d], raw[0x18e], raw[0x18f]]);
    if !gamma_scale.is_finite() || !brightness.is_finite() || !contrast.is_finite() {
        return None;
    }
    Some(ColorFilter120Params {
        gamma_scale: gamma_scale.clamp(0.5, 2.0),
        brightness: brightness.clamp(-0.5, 0.5),
        contrast: contrast.clamp(0.5, 2.0),
    })
}

fn scan_avatar_accessories(pack: &Path, out: &mut [BTreeMap<u32, AvatarAccessoryEntry>; 7]) {
    let dir = pack.join("avatarAccessory");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_dir.join("AvatarAccessory.xml"), 1536) else {
            continue;
        };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let category = extract_tag(&xml, "category")
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0);
        if !(1..=7).contains(&category) {
            continue;
        }
        let Some(tex_rel) = extract_nested_tag(&xml, "texture", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let texture_path = item_dir.join(tex_rel);
        if !texture_path.is_file() {
            continue;
        }
        let icon_path = extract_nested_tag(&xml, "image", "path")
            .filter(|s| !s.is_empty())
            .map(|r| item_dir.join(r))
            .filter(|p| p.is_file());
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let default_have = extract_tag(&xml, "defaultHave") == Some("true");
        out[(category - 1) as usize].insert(
            num_id,
            AvatarAccessoryEntry {
                id: id.to_owned(),
                num_id,
                name,
                category,
                icon_path,
                texture_path,
                default_have,
            },
        );
    }
}

fn scan_movies(pack: &Path, out: &mut BTreeMap<u32, MovieEntry>) {
    let dir = pack.join("movie");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_dir.join("Movie.xml"), 1024) else { continue };
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(usm_rel) = extract_nested_tag(&xml, "usmFile", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let usm_path = item_dir.join(usm_rel);
        if !usm_path.is_file() {
            continue;
        }
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        out.insert(num_id, MovieEntry { id: id.to_owned(), num_id, name, usm_path });
    }
}

fn parse_judge_tier_str(s: &str) -> u8 {
    match s.trim() {
        "JusticeCritical" => 1,
        "Justice" => 2,
        "Attack" => 3,
        "Guilty" | "Miss" => 4,
        _ => 0,
    }
}

fn parse_skill_rules(xml: &str) -> SkillRules {
    let mut rules = SkillRules::default();
    let Some(subs_block) = extract_tag(xml, "substances") else {
        return rules;
    };
    let mut rest = subs_block;
    while let Some(open) = rest.find("<SkillSubstanceData>") {
        let after = &rest[open + "<SkillSubstanceData>".len()..];
        let Some(close) = after.find("</SkillSubstanceData>") else { break };
        let block = &after[..close];
        rest = &after[close + "</SkillSubstanceData>".len()..];
        let sub_type = extract_tag(block, "type").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
        match sub_type {
            0 => {
                if let Some(ga) = extract_tag(block, "gaugeAssist") {
                    let tim = extract_tag(ga, "timing").unwrap_or("");
                    let scene = extract_tag(tim, "scene").and_then(|s| s.parse::<u8>().ok()).unwrap_or(0);
                    let combo_num = extract_tag(tim, "comboNum").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    let judge_range = extract_tag(tim, "notesJudgeResultRange")
                        .and_then(|s| s.parse::<u8>().ok())
                        .unwrap_or(0);
                    let judge_tier = extract_nested_tag(tim, "notesJudgeResultID", "str")
                        .map_or(0, parse_judge_tier_str);
                    let score_condition = extract_tag(ga, "preconditionB").and_then(|pb| {
                        if extract_tag(pb, "use") != Some("true") {
                            return None;
                        }
                        let target_type = extract_tag(pb, "targetType").and_then(|s| s.parse::<u32>().ok())?;
                        if target_type != 12 {
                            return None;
                        }
                        let target_num = extract_tag(pb, "targetNum").and_then(|s| s.parse::<u32>().ok())?;
                        let expr = extract_tag(pb, "expressionType").and_then(|s| s.parse::<u32>().ok()).unwrap_or(1);
                        Some((target_num, expr == 2))
                    });
                    // In CHUNITHM `Skill.xml`, `rateAddGauge` is in 0.01% (`17500` -> `175.0%`),
                    // and `valueAddGauge` is in 0.01 gauge points (`2250` -> `+22.50`, `350000` -> `+3500.0`).
                    let raw_val = extract_tag(ga, "valueAddGauge")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    let raw_rate = extract_tag(ga, "rateAddGauge")
                        .and_then(|s| s.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    if raw_val.abs() > 0.0 || raw_rate.abs() > 0.0 {
                        rules.gauge_assists.push(SkillGaugeAssistRule {
                            scene,
                            combo_num,
                            judge_range,
                            judge_tier,
                            score_condition,
                            value_add_gauge: raw_val / 100.0,
                            rate_add_percent: raw_rate / 100.0,
                        });
                    }
                }
            }
            3 => {
                if let Some(dp) = extract_tag(block, "deathPenalty") {
                    let count_num = extract_tag(dp, "countNum").and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
                    let tier = extract_nested_tag(dp, "notesJudgeResultID", "str")
                        .map_or(4, parse_judge_tier_str);
                    if count_num > 0 && tier > 0 {
                        rules.death_penalty = Some(SkillDeathPenaltyRule {
                            min_bad_tier: tier,
                            max_count: count_num,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    rules
}

fn scan_skills(pack: &Path, out: &mut BTreeMap<u32, SkillEntry>) {
    let dir = pack.join("skill");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let item_dir = entry.path();
        if !item_dir.is_dir() {
            continue;
        }
        let Ok(xml) = std::fs::read_to_string(item_dir.join("Skill.xml")) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let num_id = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let category_id = extract_nested_tag(&xml, "category", "id")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        // Keep `skill000000` ("スキルなし") and real selectable player skills (`category_id > 0`).
        // Internal Linked VERSE / Course skills have `category_id == 0` and are not player skills.
        if num_id != 0 && category_id <= 0 {
            continue;
        }
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let skill_version = extract_tag(&xml, "skillVersion")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0)
            .clamp(0, 6);
        let use_limit = extract_tag(&xml, "useLimit") == Some("true");
        let use_num = extract_tag(&xml, "useNum")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        let detail_text = extract_nested_tag(&xml, "infoTxtFile", "path")
            .filter(|s| !s.is_empty())
            .and_then(|rel| read_xml_prefix(&item_dir.join(rel), 4096))
            .and_then(|txt| {
                txt.lines()
                    .map(|l| l.trim_start_matches('\u{feff}').trim())
                    .find(|l| !l.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        let crop_idx = (num_id != 0 && category_id > 0).then_some(category_id);
        let rules = parse_skill_rules(&xml);
        out.insert(
            num_id,
            SkillEntry {
                id: id.to_owned(),
                num_id,
                name,
                crop_idx,
                skill_version,
                use_limit,
                use_num,
                detail_text,
                rules,
            },
        );
    }
}

fn read_skill_sort_order(pack: &Path) -> Option<Vec<u32>> {
    let xml = std::fs::read_to_string(pack.join("skill/SkillSort.xml")).ok()?;
    let block = extract_tag(&xml, "SortList")?;
    let mut order = Vec::new();
    let mut rest = block;
    while let Some(open) = rest.find("<id>") {
        let after = &rest[open + 4..];
        let Some(close) = after.find("</id>") else { break };
        if let Ok(id) = after[..close].trim().parse::<u32>() {
            order.push(id);
        }
        rest = &after[close + 5..];
    }
    (!order.is_empty()).then_some(order)
}

fn default_skill_catalog() -> Vec<SkillEntry> {
    let mk = |id: &str,
              num_id: u32,
              name: &str,
              crop_idx: Option<i32>,
              ver: i32,
              lim: bool,
              num: u32,
              detail: &str,
              rules: SkillRules| {
        SkillEntry {
            id: id.into(),
            num_id,
            name: name.into(),
            crop_idx,
            skill_version: ver,
            use_limit: lim,
            use_num: num,
            detail_text: detail.into(),
            rules,
        }
    };
    let boost = |pct: f64, dp: Option<SkillDeathPenaltyRule>| SkillRules {
        gauge_assists: vec![SkillGaugeAssistRule {
            scene: 0,
            combo_num: 0,
            judge_range: 1,
            judge_tier: 3,
            score_condition: None,
            value_add_gauge: 0.0,
            rate_add_percent: pct,
        }],
        death_penalty: dp,
    };
    let jc_bonus = |pts: f64, dp: Option<SkillDeathPenaltyRule>| SkillRules {
        gauge_assists: vec![SkillGaugeAssistRule {
            scene: 0,
            combo_num: 0,
            judge_range: 1,
            judge_tier: 1,
            score_condition: None,
            value_add_gauge: pts,
            rate_add_percent: 0.0,
        }],
        death_penalty: dp,
    };
    vec![
        mk("none", 0, "None", None, 0, false, 0, "", SkillRules::default()),
        mk("boost", 104_000, "Boost", Some(3), 5, false, 0, "Gauge Boost +175%", boost(175.0, None)),
        mk(
            "combo",
            104_001,
            "Combo",
            Some(4),
            5,
            false,
            0,
            "Bonus per 100 Combo",
            SkillRules {
                gauge_assists: vec![SkillGaugeAssistRule {
                    scene: 0,
                    combo_num: 100,
                    judge_range: 0,
                    judge_tier: 0,
                    score_condition: None,
                    value_add_gauge: 3500.0,
                    rate_add_percent: 0.0,
                }],
                death_penalty: None,
            },
        ),
        mk(
            "hard",
            104_003,
            "Hard",
            Some(6),
            5,
            true,
            10,
            "Gauge Boost +230%$n10 MISS forced end",
            boost(230.0, Some(SkillDeathPenaltyRule { min_bad_tier: 4, max_count: 10 })),
        ),
        mk(
            "brave",
            104_005,
            "Brave",
            Some(16),
            5,
            true,
            150,
            "J-CRITICAL Bonus$n150 JUSTICE or below forced end",
            jc_bonus(32.5, Some(SkillDeathPenaltyRule { min_bad_tier: 2, max_count: 150 })),
        ),
        mk(
            "absolute",
            104_006,
            "Absolute",
            Some(9),
            5,
            true,
            50,
            "J-CRITICAL Bonus$n50 JUSTICE or below forced end",
            jc_bonus(52.5, Some(SkillDeathPenaltyRule { min_bad_tier: 2, max_count: 50 })),
        ),
        mk(
            "catastrophy",
            104_007,
            "Catastrophy",
            Some(10),
            5,
            true,
            10,
            "Gauge Boost +400%$n10 JUSTICE or below forced end",
            boost(400.0, Some(SkillDeathPenaltyRule { min_bad_tier: 2, max_count: 10 })),
        ),
        mk("unlimited", 100_010, "Unlimited", Some(11), 0, false, 0, "Gauge Boost +100%", boost(100.0, None)),
        mk(
            "unlimited_hard",
            100_011,
            "Unlimited (Hard)",
            Some(12),
            0,
            true,
            10,
            "Gauge Boost +150%$n10 MISS forced end",
            boost(150.0, Some(SkillDeathPenaltyRule { min_bad_tier: 4, max_count: 10 })),
        ),
        mk("campaign", 100_013, "Campaign", Some(14), 0, false, 0, "Rank Bonus at End", SkillRules::default()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_real_chunithm_skills_and_maps_legacy_ids() {
        let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        let Some(roots) = resolve_chunithm_roots(root) else {
            return;
        };
        let cat = ChunithmCatalog::scan(&roots);
        assert!(cat.skills.len() >= 10, "expected real skills from A000/skill, got {}", cat.skills.len());
        assert_eq!(cat.skills[0].id, "skill000000");
        assert_eq!(cat.skills[0].crop_idx, None);

        let hard = cat.find_skill("skill104003").expect("skill104003 present");
        assert_eq!(hard.name, "【HARD】オーバージャッジ");
        assert_eq!(hard.crop_idx, Some(6));
        assert_eq!(hard.skill_version, 5);
        assert!(hard.use_limit);
        assert_eq!(hard.use_num, 10);
        assert!(hard.detail_text.contains("$c[0000FFFF]"));
        assert!(hard.detail_text.contains("$n"));

        assert_eq!(cat.find_skill("hard").map(|s| s.id.as_str()), Some("skill104003"));
        assert_eq!(cat.find_skill("unlimited").map(|s| s.id.as_str()), Some("skill100010"));
        assert_eq!(cat.find_skill("none").map(|s| s.id.as_str()), Some("skill000000"));
        assert!(
            !cat.skills.iter().any(|s| s.id == "skill200001"),
            "internal Linked VERSE skills must be filtered out"
        );
    }

    #[test]
    fn all_chunithm_stages_render_notefield_deck_across_field_colors() {
        let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        let Some(roots) = resolve_chunithm_roots(root) else {
            return;
        };
        let cat = ChunithmCatalog::scan(&roots);
        assert!(cat.stages.len() >= 100, "expected >= 100 stages, got {}", cat.stages.len());

        let mut fb = crate::raster::Framebuffer::new(1920, 1080);
        let mut checked = 0usize;
        let mut failures: Vec<String> = Vec::new();

        for entry in &cat.stages {
            let Some(nf_path) = &entry.notefield_afb else {
                continue;
            };
            let Ok(bytes) = std::fs::read(nf_path) else {
                failures.push(format!("{}: failed to read {}", entry.id, nf_path.display()));
                continue;
            };
            let Some(scene) = AfncScene::parse(&bytes) else {
                failures.push(format!("{}: failed to parse AFNC", entry.id));
                continue;
            };
            checked += 1;

            // Verify `stage000001` (`yellowring`) zeroes emissive via `tsIncandescenceScale = 0.0`.
            if entry.id == "stage000001" {
                let mut found_mainfild = false;
                for res in &scene.resources {
                    if let crate::acroarts::afnc::AfrcResource::Svo(svo) = res {
                        for mat in &svo.materials {
                            if mat.name == "mainfild" {
                                found_mainfild = true;
                                assert!(
                                    mat.lighting.emissive.iter().all(|&c| c.abs() < 1e-4),
                                    "stage000001 mainfild emissive must be zeroed by tsIncandescenceScale=0, got {:?}",
                                    mat.lighting.emissive
                                );
                            }
                        }
                    }
                }
                assert!(found_mainfild, "stage000001 mainfild material not found");
            }

            for fc in 0..=5u8 {
                fb.begin_frame();
                fb.set_chunithm_playfield_mode(true);
                crate::acroarts::paint_notefield_scene(&mut fb, &scene, 0.5, fc);
                let mesh = fb.finish_frame();

                // Check that non-additive emitted triangles actually cover sample points across
                // the highway interior (left-of-center and right-of-center so meshes subdivided
                // along X=0 still register, while rails-only or additive-only stages fail).
                let point_in_tri = |px: f32, py: f32, a: [f32; 2], b: [f32; 2], c: [f32; 2]| -> bool {
                    let cross = |o: [f32; 2], u: [f32; 2], v: [f32; 2]| {
                        (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0])
                    };
                    let d1 = cross([px, py], a, b);
                    let d2 = cross([px, py], b, c);
                    let d3 = cross([px, py], c, a);
                    let has_neg = d1 < -1e-6 || d2 < -1e-6 || d3 < -1e-6;
                    let has_pos = d1 > 1e-6 || d2 > 1e-6 || d3 > 1e-6;
                    !(has_neg && has_pos)
                };
                let sample_pts = [(-0.05_f32, 0.0_f32), (0.05_f32, 0.0_f32), (0.0_f32, -0.35_f32)];
                let mut covered = [false; 3];
                let mut bg = [1.0_f32, 0.85_f32, 0.20_f32];
                let mut center_layers: Vec<(gpui::MeshBlend, [f32; 4], [f32; 4])> = Vec::new();
                let mut apply_center = |blend: gpui::MeshBlend,
                                        vc: [f32; 4],
                                        tex: Option<&Arc<gpui::MeshTexture>>,
                                        u: f32,
                                        v: f32| {
                    let texel = tex
                        .and_then(|t| t.load().into_iter().next())
                        .map_or([1.0_f32; 4], |mip| {
                            let w = mip.width.max(1) as usize;
                            let h = mip.height.max(1) as usize;
                            let ix = ((u.rem_euclid(1.0) * w as f32) as usize).min(w - 1);
                            let iy = ((v.rem_euclid(1.0) * h as f32) as usize).min(h - 1);
                            let off = (iy * w + ix) * 4;
                            [
                                f32::from(mip.rgba[off]) / 255.0,
                                f32::from(mip.rgba[off + 1]) / 255.0,
                                f32::from(mip.rgba[off + 2]) / 255.0,
                                f32::from(mip.rgba[off + 3]) / 255.0,
                            ]
                        });
                    let src = [
                        (vc[0] * texel[0]).clamp(0.0, 1.0),
                        (vc[1] * texel[1]).clamp(0.0, 1.0),
                        (vc[2] * texel[2]).clamp(0.0, 1.0),
                        (vc[3] * texel[3]).clamp(0.0, 1.0),
                    ];
                    match blend {
                        gpui::MeshBlend::Alpha | gpui::MeshBlend::AlphaDepthTest | gpui::MeshBlend::AlphaDepthWrite => {
                            for c in 0..3 {
                                bg[c] = src[c] * src[3] + bg[c] * (1.0 - src[3]);
                            }
                        }
                        gpui::MeshBlend::Multiply | gpui::MeshBlend::MultiplyDepthTest => {
                            for c in 0..3 {
                                bg[c] *= src[c];
                            }
                        }
                        gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest => {
                            for c in 0..3 {
                                bg[c] = (bg[c] + src[c] * src[3]).min(1.0);
                            }
                        }
                        gpui::MeshBlend::Subtract | gpui::MeshBlend::SubtractDepthTest => {
                            for c in 0..3 {
                                bg[c] = (bg[c] - src[c] * src[3]).max(0.0);
                            }
                        }
                    }
                    center_layers.push((blend, vc, texel));
                };
                let mul_mat4 = |m: &[[f32; 4]; 4], p: [f32; 4]| -> [f32; 4] {
                    [
                        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3] * p[3],
                        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3] * p[3],
                        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3] * p[3],
                        m[3][0] * p[0] + m[3][1] * p[1] + m[3][2] * p[2] + m[3][3] * p[3],
                    ]
                };
                let mut total_emitted_verts = mesh.vertices.len();
                let mut has_white_svo = false;
                for &cmd in &mesh.commands {
                    match cmd {
                        gpui::MeshCommand::Tri(idx) => {
                            let draw = &mesh.draws[idx as usize];
                            let start = draw.first as usize;
                            let end = start + draw.count as usize;
                            let mut draw_hit_center = false;
                            for tri in mesh.vertices[start..end].as_chunks::<3>().0 {
                                if tri.iter().all(|v| v.color[3] <= 0.01) {
                                    continue;
                                }
                                let mut p = [[0.0_f32; 2]; 3];
                                let mut behind = false;
                                for (i, v) in tri.iter().enumerate() {
                                    if v.pos[3] <= 1e-4 {
                                        behind = true;
                                        break;
                                    }
                                    p[i] = [v.pos[0] / v.pos[3], v.pos[1] / v.pos[3]];
                                }
                                if behind {
                                    continue;
                                }
                                let is_additive = matches!(draw.blend, gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest);
                                for (si, &(sx, sy)) in sample_pts.iter().enumerate() {
                                    if point_in_tri(sx, sy, p[0], p[1], p[2]) {
                                        if !is_additive {
                                            covered[si] = true;
                                        }
                                        if si == 0 && !draw_hit_center {
                                            draw_hit_center = true;
                                            let u = (tri[0].uv[0] + tri[1].uv[0] + tri[2].uv[0]) / 3.0;
                                            let v = (tri[0].uv[1] + tri[1].uv[1] + tri[2].uv[1]) / 3.0;
                                            let vc = [
                                                (tri[0].color[0] + tri[1].color[0] + tri[2].color[0]) / 3.0,
                                                (tri[0].color[1] + tri[1].color[1] + tri[2].color[1]) / 3.0,
                                                (tri[0].color[2] + tri[1].color[2] + tri[2].color[2]) / 3.0,
                                                (tri[0].color[3] + tri[1].color[3] + tri[2].color[3]) / 3.0,
                                            ];
                                            apply_center(draw.blend, vc, draw.texture.as_ref(), u, v);
                                        }
                                    }
                                }
                            }
                        }
                        gpui::MeshCommand::Svo(idx) => {
                            let sd = &mesh.svo_draws[idx as usize];
                            let cam = &mesh.svo_cameras[sd.camera_idx as usize];
                            let is_additive = matches!(sd.blend, gpui::MeshBlend::Additive | gpui::MeshBlend::AdditiveDepthTest);
                            let z_clip_enabled = sd.alpha_clip_fog[2] > 0.5;
                            let z_clip_min = sd.alpha_clip_fog[1];
                            let z_clip_max = sd.edge_alpha_sb[2];
                            let mut draw_hit_center = false;
                            for tri_idx in sd.mesh.indices.as_chunks::<3>().0 {
                                let verts = [
                                    sd.mesh.vertices[tri_idx[0] as usize],
                                    sd.mesh.vertices[tri_idx[1] as usize],
                                    sd.mesh.vertices[tri_idx[2] as usize],
                                ];
                                let wps: [[f32; 4]; 3] = std::array::from_fn(|i| {
                                    let v = verts[i];
                                    mul_mat4(&sd.model, [v.pos[0], v.pos[1], v.pos[2], 1.0])
                                });
                                if z_clip_enabled
                                    && ((wps[0][2] < z_clip_min && wps[1][2] < z_clip_min && wps[2][2] < z_clip_min)
                                        || (wps[0][2] > z_clip_max && wps[1][2] > z_clip_max && wps[2][2] > z_clip_max))
                                {
                                    continue;
                                }
                                total_emitted_verts += 3;
                                let cols: [[f32; 4]; 3] = std::array::from_fn(|i| {
                                    let c = verts[i].color;
                                    [
                                        (c[0] * sd.diffuse_color[0] + sd.emissive_rim[0]).clamp(0.0, 1.0),
                                        (c[1] * sd.diffuse_color[1] + sd.emissive_rim[1]).clamp(0.0, 1.0),
                                        (c[2] * sd.diffuse_color[2] + sd.emissive_rim[2]).clamp(0.0, 1.0),
                                        (c[3] * sd.diffuse_color[3]).clamp(0.0, 1.0),
                                    ]
                                });
                                if cols.iter().any(|c| c[0] > 0.5 && c[1] > 0.5 && c[2] > 0.5 && c[3] > 0.01) {
                                    has_white_svo = true;
                                }
                                if cols.iter().all(|c| c[3] <= 0.01) {
                                    continue;
                                }
                                let mut p = [[0.0_f32; 2]; 3];
                                let mut behind = false;
                                for (i, &wp) in wps.iter().enumerate() {
                                    let cp = mul_mat4(&cam.view_proj, wp);
                                    if cp[3] <= 1e-4 {
                                        behind = true;
                                        break;
                                    }
                                    p[i] = [cp[0] / cp[3], cp[1] / cp[3]];
                                }
                                if behind {
                                    continue;
                                }
                                for (si, &(sx, sy)) in sample_pts.iter().enumerate() {
                                    if point_in_tri(sx, sy, p[0], p[1], p[2]) {
                                        if !is_additive {
                                            covered[si] = true;
                                        }
                                        if si == 0 && !draw_hit_center {
                                            draw_hit_center = true;
                                            let u = ((verts[0].uv0[0] + verts[1].uv0[0] + verts[2].uv0[0]) / 3.0)
                                                * sd.uv0_xform[0]
                                                + sd.uv0_xform[2];
                                            let v = ((verts[0].uv0[1] + verts[1].uv0[1] + verts[2].uv0[1]) / 3.0)
                                                * sd.uv0_xform[1]
                                                + sd.uv0_xform[3];
                                            let vc = [
                                                (cols[0][0] + cols[1][0] + cols[2][0]) / 3.0,
                                                (cols[0][1] + cols[1][1] + cols[2][1]) / 3.0,
                                                (cols[0][2] + cols[1][2] + cols[2][2]) / 3.0,
                                                (cols[0][3] + cols[1][3] + cols[2][3]) / 3.0,
                                            ];
                                            apply_center(sd.blend, vc, sd.tex_base.texture.as_ref(), u, v);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                let luma = 0.299 * bg[0] + 0.587 * bg[1] + 0.114 * bg[2];
                if fc == 0 && luma > 0.35 {
                    failures.push(format!(
                        "{} (fc=0): highway not darkened at field_color -5 (bg_out={bg:?}, luma={luma:.3}, layers={center_layers:?})",
                        entry.id
                    ));
                }
                if fc == 5 && luma > 0.55 {
                    failures.push(format!(
                        "{} (fc=5): highway too bright / transparent over bright stage (bg_out={bg:?}, luma={luma:.3}, layers={center_layers:?})",
                        entry.id
                    ));
                }
                if !covered.iter().all(|&c| c) {
                    failures.push(format!(
                        "{} (fc={fc}): highway interior uncovered by non-additive deck ({covered:?}, verts={total_emitted_verts})",
                        entry.id,
                    ));
                }

                // `stage002101` (`monochro`) must remain dark black (init T300 * mot T300), never white.
                if entry.id == "stage002101" {
                    let has_white = has_white_svo
                        || mesh.vertices.iter().any(|v| v.color[0] > 0.5 && v.color[1] > 0.5 && v.color[2] > 0.5);
                    if has_white {
                        failures.push(format!("stage002101 (fc={fc}): unexpected white vertex (init T300 lost)"));
                    }
                }

                // `stage000012` (`common` 6-plane stacked SVO) must only emit the active plane + rails.
                if entry.id == "stage000012" && total_emitted_verts > 60 {
                    failures.push(format!(
                        "stage000012 (fc={fc}): inactive stacked planes leaked (verts={total_emitted_verts})",
                    ));
                }
            }
        }

        assert!(checked >= 100, "expected >= 100 checked stages, got {checked}");
        assert!(
            failures.is_empty(),
            "notefield deck audit failed ({} issues across {checked} stages):\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    #[test]
    fn unescapes_xml_entities_in_catalog_strings() {
        assert_eq!(unescape_xml("POPS &amp; ANIME"), "POPS & ANIME");
        assert_eq!(unescape_xml("A &lt;B&gt; &quot;C&quot; &apos;D&apos;"), "A <B> \"C\" 'D'");
        assert_eq!(unescape_xml("plain"), "plain");
    }
}
