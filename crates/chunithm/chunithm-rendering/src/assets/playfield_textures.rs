//! Playfield textures and counter scenes.

use chunithm_scenes::{AfncScene, StageEffectUseList};
use crate::assets::color_filter::{ColorFilter120Parameters, parse_color_filter_120fps};
use crate::assets::files::{load_afb_scene, load_dds_texture, load_svo_first_texture};
use lumina_graphics::raster::GpuTexture;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Lane counts between two divider lines for which `chu_notesfield_line_{color}_{02,04,08,16}_v10.svo` exist.
const FIELD_LINE_DIVISIONS: [u8; 4] = [2u8, 4, 8, 16];

/// The division whose texture stands in for any other.
const DEFAULT_FIELD_LINE_DIVISION: u8 = 4;
/// Playfield note, rail, combo, and judgment textures loaded from `<data_directory>/{svo,dds,acroarts}/`.
#[derive(Debug, Default)]
pub struct ChunithmPlayfieldTexture {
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
    pub field_lines_by_division: HashMap<(u8, String), GpuTexture>,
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
    pub color_filter_120fps: Option<ColorFilter120Parameters>,
    pub judge_text: Option<GpuTexture>,
    pub dummy_jacket: Option<GpuTexture>,
}

impl ChunithmPlayfieldTexture {
    /// Loads CHUNITHM playfield textures from `data_directory`, resolving `.afb` filenames via `database`
    /// (`AcroartsTableRecord.bin`) when present.
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path, database: Option<&chunithm_game_data::database::ChunithmDatabase>) -> Self {
        let svo_directory = data_directory.join("svo");
        let dds_directory = data_directory.join("dds");
        let acroarts_directory = data_directory.join("acroarts");
        let surfboard_texture_directory = data_directory.join("surfboard/texture");
        let resolve_afb = |key: &str, fallback: &str| -> PathBuf {
            acroarts_directory.join(database.and_then(|d| d.acroarts_file(key)).unwrap_or(fallback))
        };

        let mut field_lines = HashMap::new();
        let mut field_lines_by_division = HashMap::new();
        for color in ["purple", "blue", "white", "green", "olive", "orange", "red", "skyblue", "yellow", "navy"] {
            for division in FIELD_LINE_DIVISIONS {
                if let Some(texture) =
                    load_svo_first_texture(&svo_directory.join(format!("chu_notesfield_line_{color}_{division:02}_v10.svo")))
                {
                    let profiled = texture.lane_profile().unwrap_or(texture);
                    if division == DEFAULT_FIELD_LINE_DIVISION {
                        field_lines.insert(color.to_owned(), profiled.clone());
                    }
                    field_lines_by_division.insert((division, color.to_owned()), profiled);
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
            tap: load_svo_first_texture(&svo_directory.join("ntt_tap_04.svo")),
            extap: load_svo_first_texture(&svo_directory.join("ntt_extap_04.svo")),
            flick: load_svo_first_texture(&svo_directory.join("ntt_flick_04.svo")),
            hold: load_svo_first_texture(&svo_directory.join("ntt_hold_04.svo")),
            hold_end: load_svo_first_texture(&svo_directory.join("ntt_holdend_04.svo")),
            slide: load_svo_first_texture(&svo_directory.join("ntt_slide_04.svo")),
            slide_end: load_svo_first_texture(&svo_directory.join("ntt_slideend_04.svo")),
            air_up: load_svo_first_texture(&svo_directory.join("ntt_airup_04.svo")),
            air_down: load_svo_first_texture(&svo_directory.join("ntt_airdw_04.svo")),
            air_action: load_svo_first_texture(&svo_directory.join("ntt_ahact_04.svo")),
            damage: load_svo_first_texture(&svo_directory.join("ntt_dmg_04.svo")),
            judge_line: load_svo_first_texture(&svo_directory.join("chu_goalline_v10.svo")),
            field_lines,
            field_lines_by_division,
            field_joint: load_dds_texture(&dds_directory.join("chu_notes_fieldjoint_v10.dds")),
            field_joint_white: load_dds_texture(&dds_directory.join("chu_notes_fieldjoint_v10_white_BC1.dds")),
            hold_joint: load_dds_texture(&dds_directory.join("chu_notes_holdjoint_v10.dds")),
            slide_joint: load_dds_texture(&dds_directory.join("chu_notes_slidejoint_v10.dds")),
            slide_line: load_dds_texture(&dds_directory.join("chu_notes_slide_line_v10.dds")),
            slide_joint_effect: load_dds_texture(&dds_directory.join("chu_notes_slidejoint_effect_v10.dds")),
            airhold_joint: load_dds_texture(&dds_directory.join("chu_notes_airhold_slidejoint_v10.dds")),
            airhold_line: load_dds_texture(&dds_directory.join("ntt_ahline.dds")),
            airhold_roof: load_dds_texture(&dds_directory.join("ntt_ahroof.dds")),
            airhold_line_pink: load_dds_texture(&dds_directory.join("ntt_ahline_pink.dds")),
            airhold_roof_pink: load_dds_texture(&dds_directory.join("ntt_ahroof_pink.dds")),
            airhold_line_sky: load_dds_texture(&dds_directory.join("ntt_ahline_sky.dds")),
            airhold_roof_sky: load_dds_texture(&dds_directory.join("ntt_ahroof_sky.dds")),
            airlad_line: load_dds_texture(&dds_directory.join("ntt_airlad_line.dds")),
            airtrain: load_dds_texture(&dds_directory.join("ntt_airtrain_04.dds")),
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
            dummy_jacket: load_dds_texture(&surfboard_texture_directory.join("CHU_UI_Jacket_dummy.dds")),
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
        let division = match divisions {
            2 => 2u8,
            8 => 8,
            16 => 16,
            _ => DEFAULT_FIELD_LINE_DIVISION,
        };
        self.field_lines_by_division
            .get(&(division, key.to_owned()))
            .or_else(|| self.field_lines_by_division.get(&(division, "white".to_owned())))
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
