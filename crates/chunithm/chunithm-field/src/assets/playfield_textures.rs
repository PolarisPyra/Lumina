//! Playfield textures and counter scenes.

use chunithm_acroarts::{AfncScene, StageEffectUseList};
use crate::assets::color_filter::{ColorFilter120Parameters, parse_color_filter_120fps};
use crate::assets::files::{load_afb_scene, load_dds_texture, load_svo_first_texture};
use lumina_graphics::raster::GpuTexture;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Playfield ribbon, divider, and counter textures loaded from `<data_directory>/{svo,dds,acroarts}/`.
#[derive(Debug, Default)]
pub struct ChunithmPlayfieldTexture {
    svo_directory: PathBuf,
    /// Lazily loaded division-matched lane divider profiles (`chu_notesfield_line_{color}_{02,04,08,16}_v10.svo`).
    field_lines_cache: Mutex<HashMap<(u8, String), Option<GpuTexture>>>,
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
    pub dummy_jacket: Option<GpuTexture>,
}

impl ChunithmPlayfieldTexture {
    /// Loads CHUNITHM playfield textures from `data_directory` in parallel, resolving `.afb`
    /// filenames via `database` (`AcroartsTableRecord.bin`) when present.
    #[must_use]
    pub fn load_from_data_directory(data_directory: &Path, database: Option<&chunithm_data::database::ChunithmDatabase>) -> Self {
        let svo_directory = data_directory.join("svo");
        let dds_directory = data_directory.join("dds");
        let acroarts_directory = data_directory.join("acroarts");
        let surfboard_texture_directory = data_directory.join("surfboard/texture");
        let resolve_afb = |key: &str, fallback: &str| -> PathBuf {
            acroarts_directory.join(database.and_then(|d| d.acroarts_file(key)).unwrap_or(fallback))
        };

        let dds_paths = [
            dds_directory.join("chu_notes_fieldjoint_v10.dds"),
            dds_directory.join("chu_notes_fieldjoint_v10_white_BC1.dds"),
            dds_directory.join("chu_notes_holdjoint_v10.dds"),
            dds_directory.join("chu_notes_slidejoint_v10.dds"),
            dds_directory.join("chu_notes_slide_line_v10.dds"),
            dds_directory.join("chu_notes_slidejoint_effect_v10.dds"),
            dds_directory.join("chu_notes_airhold_slidejoint_v10.dds"),
            dds_directory.join("ntt_ahline.dds"),
            dds_directory.join("ntt_ahroof.dds"),
            dds_directory.join("ntt_ahline_pink.dds"),
            dds_directory.join("ntt_ahroof_pink.dds"),
            dds_directory.join("ntt_ahline_sky.dds"),
            dds_directory.join("ntt_ahroof_sky.dds"),
            dds_directory.join("ntt_airlad_line.dds"),
            dds_directory.join("ntt_airtrain_04.dds"),
            surfboard_texture_directory.join("CHU_UI_Jacket_dummy.dds"),
        ];

        let afb_paths = [
            resolve_afb("CountCombo", "chu_count_combo.afb"),
            resolve_afb("CountScore", "chu_count_score.afb"),
            resolve_afb("CountBorder", "chu_count_border.afb"),
            resolve_afb("CountChain", "chu_count_chain.afb"),
            resolve_afb("CountComboS", "chu_count_combo_s.afb"),
            resolve_afb("CountScoreS", "chu_count_score_s.afb"),
            resolve_afb("CountBorderS", "chu_count_border_s.afb"),
        ];
        let stage_effect_path = resolve_afb("FLT_ST_Use", "st_effect_use_list.afb");
        let color_filter_path = resolve_afb("ColorFilter", "ColorFilter120FPS.afb");

        let (dds_loaded, afb_loaded, stage_effect_use_list, color_filter_120fps) = std::thread::scope(|scope| {
            let dds_handles: Vec<_> = dds_paths
                .iter()
                .map(|path| scope.spawn(move || load_dds_texture(path)))
                .collect();
            let afb_handles: Vec<_> = afb_paths
                .iter()
                .map(|path| scope.spawn(move || load_afb_scene(path).map(Arc::new)))
                .collect();
            let stage_effect_handle = scope.spawn(|| {
                std::fs::read(&stage_effect_path)
                    .ok()
                    .and_then(|raw| StageEffectUseList::parse(&raw))
                    .map(Arc::new)
            });
            let color_filter_handle = scope.spawn(|| parse_color_filter_120fps(&color_filter_path));

            let dds: Vec<_> = dds_handles.into_iter().map(|h| h.join().ok().flatten()).collect();
            let afb: Vec<_> = afb_handles.into_iter().map(|h| h.join().ok().flatten()).collect();
            (
                dds,
                afb,
                stage_effect_handle.join().ok().flatten(),
                color_filter_handle.join().ok().flatten(),
            )
        });

        let mut dds_iter = dds_loaded.into_iter();
        let mut afb_iter = afb_loaded.into_iter();

        Self {
            svo_directory,
            field_lines_cache: Mutex::new(HashMap::new()),
            field_joint: dds_iter.next().flatten(),
            field_joint_white: dds_iter.next().flatten(),
            hold_joint: dds_iter.next().flatten(),
            slide_joint: dds_iter.next().flatten(),
            slide_line: dds_iter.next().flatten(),
            slide_joint_effect: dds_iter.next().flatten(),
            airhold_joint: dds_iter.next().flatten(),
            airhold_line: dds_iter.next().flatten(),
            airhold_roof: dds_iter.next().flatten(),
            airhold_line_pink: dds_iter.next().flatten(),
            airhold_roof_pink: dds_iter.next().flatten(),
            airhold_line_sky: dds_iter.next().flatten(),
            airhold_roof_sky: dds_iter.next().flatten(),
            airlad_line: dds_iter.next().flatten(),
            airtrain: dds_iter.next().flatten(),
            dummy_jacket: dds_iter.next().flatten(),
            combo_scene: afb_iter.next().flatten(),
            score_scene: afb_iter.next().flatten(),
            border_scene: afb_iter.next().flatten(),
            chain_scene: afb_iter.next().flatten(),
            combo_scene_s: afb_iter.next().flatten(),
            score_scene_s: afb_iter.next().flatten(),
            border_scene_s: afb_iter.next().flatten(),
            stage_effect_use_list,
            color_filter_120fps,
        }
    }

    /// Lazily resolves the exact divider line texture `chu_notesfield_line_{color}_{division:02}_v10.svo`
    /// for `divisions` in `{2, 4, 8, 16}`.
    #[must_use]
    pub fn field_line_for(&self, name: &str, divisions: usize) -> Option<GpuTexture> {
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
            4 => 4,
            8 => 8,
            16 => 16,
            _ => return None,
        };
        let cache_key = (division, key.to_owned());
        if let Ok(guard) = self.field_lines_cache.lock()
            && let Some(cached) = guard.get(&cache_key)
        {
            return cached.clone();
        }
        let path = self
            .svo_directory
            .join(format!("chu_notesfield_line_{key}_{division:02}_v10.svo"));
        let loaded = load_svo_first_texture(&path).map(|texture| texture.lane_profile().unwrap_or(texture));
        if let Ok(mut guard) = self.field_lines_cache.lock() {
            guard.insert(cache_key, loaded.clone());
        }
        loaded
    }
}
