//! Everything loaded from one CHUNITHM installation, shared by all frames.

use chunithm_avatar::{AccessoryTexture, AvatarCatalog, AvatarCategory};
use chunithm_data::{ChunithmCatalog, GameData};
use chunithm_data::installation::resolve_dds_image_paths;
use chunithm_hud::ChunithmSurfRideHud;
use chunithm_acroarts::{AfncScene, NoteFieldStyle};
use crate::assets::character::LoadedCharacterTextures;
use crate::assets::files::{load_afb_scene, load_dds_texture};
use crate::assets::hit_effect_scenes::ChunithmEffectPack;
use crate::assets::note_models::ChunithmNoteModels;
use crate::assets::playfield_textures::ChunithmPlayfieldTexture;
use crate::assets::prewarm_plan::ChartPrewarmPlan;
use crate::assets::stage::LoadedStage;
use lumina_graphics::raster::GpuTexture;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

/// The texture cache is emptied when it holds this many.
const MOST_CACHED_TEXTURES: usize = 64;

/// The character cache is emptied when it holds this many.
const MOST_CACHED_CHARACTERS: usize = 16;
/// Live cached runtime loader for one user-supplied CHUNITHM folder.
#[derive(Debug)]
pub struct ChunithmRuntimePack {
    pub game_data: Arc<GameData>,
    pub avatar_catalog: Arc<AvatarCatalog>,
    hud: OnceLock<Option<Arc<ChunithmSurfRideHud>>>,
    playfield: OnceLock<Arc<ChunithmPlayfieldTexture>>,
    note_models: OnceLock<Arc<ChunithmNoteModels>>,
    effect: OnceLock<Arc<ChunithmEffectPack>>,
    stages: RwLock<HashMap<String, Option<Arc<LoadedStage>>>>,
    textures: RwLock<HashMap<PathBuf, Option<GpuTexture>>>,
    characters: RwLock<HashMap<String, Arc<LoadedCharacterTextures>>>,
}

impl ChunithmRuntimePack {
    /// Scans the folder metadata and constructs a lazy runtime pack.
    #[must_use]
    pub fn open(directory: &Path) -> Option<Self> {
        GameData::open(directory).map(|game_data| Self::new(Arc::new(game_data)))
    }

    /// Constructs a lazy runtime pack on an already scanned folder, using the avatar catalog cache.
    #[must_use]
    pub fn new(game_data: Arc<GameData>) -> Self {
        let avatar_catalog = Arc::new(AvatarCatalog::load_or_scan(&game_data.roots));
        Self::with_avatar_catalog(game_data, avatar_catalog)
    }

    /// Constructs a lazy runtime pack with a freshly scanned avatar catalog (bypassing disk cache).
    #[must_use]
    pub fn new_fresh(game_data: Arc<GameData>) -> Self {
        let avatar_catalog = Arc::new(AvatarCatalog::rescan(&game_data.roots));
        Self::with_avatar_catalog(game_data, avatar_catalog)
    }

    fn with_avatar_catalog(game_data: Arc<GameData>, avatar_catalog: Arc<AvatarCatalog>) -> Self {
        Self {
            avatar_catalog,
            game_data,
            hud: OnceLock::new(),
            playfield: OnceLock::new(),
            note_models: OnceLock::new(),
            effect: OnceLock::new(),
            stages: RwLock::new(HashMap::new()),
            textures: RwLock::new(HashMap::new()),
            characters: RwLock::new(HashMap::new()),
        }
    }

    /// Lazily loads the 4 official SurfRide `.srd` HUD projects + atlases.
    #[must_use]
    pub fn hud(&self) -> Option<Arc<ChunithmSurfRideHud>> {
        self.hud
            .get_or_init(|| ChunithmSurfRideHud::load_from_data_directory(&self.game_data.roots.data_directory).map(Arc::new))
            .clone()
    }

    /// Lazily loads CHUNITHM playfield note/line/combo/judgment textures.
    #[must_use]
    pub fn playfield_texture(&self) -> Arc<ChunithmPlayfieldTexture> {
        Arc::clone(self.playfield.get_or_init(|| {
            Arc::new(ChunithmPlayfieldTexture::load_from_data_directory(&self.game_data.roots.data_directory, Some(&self.game_data.database)))
        }))
    }

    /// Lazily loads CHUNITHM 3D `.svo` note/field models and `.uvc` animations.
    #[must_use]
    pub fn note_models(&self) -> Arc<ChunithmNoteModels> {
        Arc::clone(self.note_models.get_or_init(|| {
            Arc::new(ChunithmNoteModels::load_from_data_directory(&self.game_data.roots.data_directory, Arc::clone(&self.game_data.database)))
        }))
    }

    /// Lazily loads CHUNITHM AcroArts gameplay hit/hold VFX.
    #[must_use]
    pub fn effect(&self) -> Arc<ChunithmEffectPack> {
        Arc::clone(self.effect.get_or_init(|| Arc::new(ChunithmEffectPack::load_from_data_directory(&self.game_data.roots.data_directory))))
    }

    /// Returns the hit/hold VFX pack if it has already been loaded, without triggering a load.
    #[must_use]
    pub fn effect_if_loaded(&self) -> Option<Arc<ChunithmEffectPack>> {
        self.effect.get().map(Arc::clone)
    }

    /// Warms every core visual asset needed to paint the first full CHUNITHM 3D frame in parallel:
    /// playfield textures, note models, active stage, gameplay HUD, and equipped profile textures.
    #[expect(clippy::too_many_arguments, reason = "equipped customization IDs for parallel first-frame prewarm")]
    pub fn prewarm_core(
        &self,
        stage_id: &str,
        field_wall_id: &str,
        frame_id: &str,
        nameplate_id: &str,
        trophy_primary_id: &str,
        trophy_secondary_id: &str,
        character_id: &str,
        avatar_accessory_ids: [&str; AvatarCategory::COUNT],
    ) {
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let _ = self.playfield_texture();
            });
            scope.spawn(|| {
                let _ = self.note_models();
            });
            scope.spawn(|| {
                let _ = self.load_stage(stage_id);
            });
            scope.spawn(|| {
                let _ = self.hud();
            });
            scope.spawn(|| {
                let _ = self.load_field_wall_texture(field_wall_id);
                let _ = self.load_frame_texture(frame_id);
                let _ = self.load_nameplate_texture(nameplate_id);
                let _ = self.load_trophy(trophy_primary_id);
                if !trophy_secondary_id.is_empty() && trophy_secondary_id != trophy_primary_id {
                    let _ = self.load_trophy(trophy_secondary_id);
                }
                let _ = self.load_character_texture(character_id);
                let _ = self.load_avatar_accessories(avatar_accessory_ids);
            });
        });
    }

    pub fn prewarm_plan(&self, plan: &ChartPrewarmPlan) {
        let models = self.note_models();
        for stem in &plan.svo_stems {
            if let Some(svo) = models.get(stem) {
                svo.predecode_textures();
            }
        }
        let effect = self.effect();
        for scene in [
            effect.tap_bomb.as_ref(),
            effect.tap_reaction.as_ref(),
            effect.tap_keybeam.as_ref(),
            effect.tap_text.as_ref(),
            effect.hold_keep.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            scene.predecode_textures();
        }
        if plan.has_air {
            for (_, scene) in &effect.air_up_bomb {
                scene.predecode_textures();
            }
            for (_, scene) in &effect.air_down_bomb {
                scene.predecode_textures();
            }
            for scene in [effect.air_float.as_ref(), effect.air_action_text.as_ref()].into_iter().flatten() {
                scene.predecode_textures();
            }
        }
        if plan.has_air_long {
            for (_, scene) in &effect.air_hold_section {
                scene.predecode_textures();
            }
            for scene in [
                effect.air_action_end.as_ref(),
                effect.air_hold_keep.as_ref(),
                effect.air_hold_end.as_ref(),
                effect.air_bounce_text.as_ref(),
                effect.air_bounce_keybeam.as_ref(),
                effect.air_bounce_fin.as_ref(),
                effect.air_sonicwave.as_ref(),
                effect.air_hold_success.as_ref(),
                effect.air_hold_goalline.as_ref(),
            ]
            .into_iter()
            .flatten()
            {
                scene.predecode_textures();
            }
        }
        if plan.has_air_crush
            && let Some(scene) = &effect.air_crush_fin
        {
            scene.predecode_textures();
        }
        if plan.has_extap {
            if let Some(scene) = &effect.extap_note {
                scene.predecode_textures();
            }
            for scene in effect.extap_background.iter().flatten() {
                scene.predecode_textures();
            }
        }
        if plan.has_flick {
            for scene in [effect.flick_bomb.as_ref(), effect.flick_reaction.as_ref()].into_iter().flatten() {
                scene.predecode_textures();
            }
        }
        if plan.has_damage {
            for scene in [effect.damage_lightning.as_ref(), effect.damage_lightning_background.as_ref()].into_iter().flatten() {
                scene.predecode_textures();
            }
        }
    }

    /// Lazily loads and caches a stage (`st_*.afb` + `nf_*.afb`) by `StageEntry::id`.
    #[must_use]
    pub fn load_stage(&self, stage_id: &str) -> Option<Arc<LoadedStage>> {
        let entry = self.game_data.catalog.find_stage(stage_id)?;
        if let Ok(guard) = self.stages.read()
            && let Some(cached) = guard.get(entry.id.as_str()) {
                return cached.clone();
            }
        let key = entry.id.clone();
        let stage_scene = load_afb_scene(&entry.stage_afb);
        let notefield_bytes = entry.notefield_afb.as_ref().and_then(|p| std::fs::read(p).ok());
        let notefield = notefield_bytes.as_deref().map_or_else(
            || NoteFieldStyle::from_notefield_afb(&[], &entry.line_color),
            |bytes| NoteFieldStyle::from_notefield_afb(bytes, &entry.line_color),
        );
        let notefield_scene = notefield_bytes.as_deref().and_then(AfncScene::parse);
        let loaded = stage_scene.map(|scene| {
            // Pre-decode all stage and notefield textures upfront so switching to FEVER or
            // FINISH stage motions mid-song never stalls the render thread on a lazy DDS decode.
            scene.predecode_textures();
            if let Some(stage_notefield) = &notefield_scene {
                stage_notefield.predecode_textures();
            }
            let stage_vertex_count: usize = scene
                .resources
                .iter()
                .map(|r| match r {
                    chunithm_acroarts::afnc::AfrcResource::Svo(svo) => {
                        svo.batches.iter().map(|b| b.gpu_mesh.vertices.len()).sum()
                    }
                    _ => 0,
                })
                .sum();
            let stage_split = scene.compute_stage_split(None);
            let notefield_animated = notefield_scene.as_ref().is_some_and(|stage_notefield| {
                let s = stage_notefield.compute_stage_split(None);
                !s.can_split || s.has_dynamic_drawables
            });
            Arc::new(LoadedStage {
                id: key.clone(),
                stage_scene: scene,
                notefield,
                notefield_scene,
                stage_vertex_count,
                stage_split,
                notefield_animated,
            })
        });
        if let Ok(mut guard) = self.stages.write() {
            guard.clear();
            guard.insert(key, loaded.clone());
        }
        loaded
    }

    /// Lazily loads a DDS texture by absolute path with LRU-like cap.
    #[must_use]
    pub fn load_dds_cached(&self, path: &Path) -> Option<GpuTexture> {
        if let Ok(guard) = self.textures.read()
            && let Some(cached) = guard.get(path) {
                return cached.clone();
            }
        let loaded = load_dds_texture(path);
        if let Ok(mut guard) = self.textures.write() {
            if guard.len() >= MOST_CACHED_TEXTURES {
                guard.clear();
            }
            guard.insert(path.to_path_buf(), loaded.clone());
        }
        loaded
    }

    #[must_use]
    pub fn load_frame_texture(&self, frame_id: &str) -> Option<GpuTexture> {
        let entry = self.game_data.catalog.find_frame(frame_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    #[must_use]
    pub fn load_nameplate_texture(&self, nameplate_id: &str) -> Option<GpuTexture> {
        let entry = self.game_data.catalog.find_nameplate(nameplate_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    /// Loads an official CHUNITHM Field Wall DDS texture (`A000/ddsFieldWall/`).
    #[must_use]
    pub fn load_field_wall_texture(&self, field_wall_id: &str) -> Option<GpuTexture> {
        let entry = self.game_data.catalog.find_field_wall(field_wall_id)?;
        self.load_dds_cached(&entry.image_path)
    }

    /// Loads the textures of the equipped accessories, given by ID in category order.
    #[must_use]
    pub fn load_avatar_accessories(
        &self,
        ids: [&str; AvatarCategory::COUNT],
    ) -> [Option<AccessoryTexture>; AvatarCategory::COUNT] {
        AvatarCategory::ALL.map(|category| {
            let entry = self.avatar_catalog.find(category, ids[category.index()])?;
            Some(AccessoryTexture {
                texture: self.load_dds_cached(&entry.texture_path)?,
                is_empty: category.default_is_empty()
                    && entry.number == category.default_accessory_number(),
            })
        })
    }

    /// Returns `(image_tex, text_label, rare_type)` for a trophy ID.
    #[must_use]
    pub fn load_trophy(&self, trophy_id: &str) -> (Option<GpuTexture>, String, u32) {
        let Some(entry) = self.game_data.catalog.find_trophy(trophy_id) else {
            return (None, String::new(), 0);
        };
        let texture = entry.image_path.as_deref().and_then(|p| self.load_dds_cached(p));
        (texture, entry.name.clone(), entry.rare_type)
    }

    /// Lazily loads a character's bust (`_01.dds`) and icon (`_02.dds`) via `ddsImage/ddsImage{id:06}`.
    #[must_use]
    pub fn load_character_texture(&self, character_id: &str) -> Arc<LoadedCharacterTextures> {
        let Some(entry) = self.game_data.catalog.find_character(character_id) else {
            return Arc::new(LoadedCharacterTextures { bust: None, icon: None });
        };
        if let Ok(guard) = self.characters.read()
            && let Some(cached) = guard.get(entry.id.as_str()) {
                return Arc::clone(cached);
            }

        let (bust_path, icon_path) = resolve_dds_image_paths(&self.game_data.roots, entry.dds_image_id);
        let loaded = Arc::new(LoadedCharacterTextures {
            bust: bust_path.as_deref().and_then(|p| self.load_dds_cached(p)),
            icon: icon_path.as_deref().and_then(|p| self.load_dds_cached(p)),
        });

        if let Ok(mut guard) = self.characters.write() {
            if guard.len() >= MOST_CACHED_CHARACTERS {
                guard.clear();
            }
            guard.insert(entry.id.clone(), Arc::clone(&loaded));
        }
        loaded
    }
}

/// Global cache keyed by raw user path string so render frames and Preferences share one scan.
pub(crate) struct GlobalPackCache {
    path: String,
    pack: Option<Arc<ChunithmRuntimePack>>,
}

pub(crate) static GLOBAL_PACK: OnceLock<RwLock<Option<GlobalPackCache>>> = OnceLock::new();

/// Returns the cached [`ChunithmRuntimePack`] for `directory` ONLY if it is already loaded in memory,
/// never blocking on disk I/O or catalog scanning.
#[must_use]
pub fn try_get_loaded_pack(directory: &str) -> Option<Arc<ChunithmRuntimePack>> {
    let trimmed = directory.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lock = GLOBAL_PACK.get()?;
    let guard = lock.read().ok()?;
    let cached = guard.as_ref()?;
    (cached.path == trimmed).then(|| cached.pack.clone()).flatten()
}

/// Fast non-scanning check of whether `directory` points to a valid CHUNITHM installation.
#[must_use]
pub fn has_valid_data_directory(directory: &str) -> bool {
    let trimmed = directory.trim();
    if trimmed.is_empty() {
        return false;
    }
    if let Some(lock) = GLOBAL_PACK.get()
        && let Ok(guard) = lock.read()
        && let Some(cached) = guard.as_ref()
        && cached.path == trimmed
    {
        return cached.pack.is_some();
    }
    chunithm_data::installation::resolve_chunithm_roots(Path::new(trimmed)).is_some()
}

/// Returns the cached [`ChunithmRuntimePack`] for `directory`, scanning once on first access or path change.
#[must_use]
pub fn get_or_load_pack(directory: &str) -> Option<Arc<ChunithmRuntimePack>> {
    let trimmed = directory.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lock = GLOBAL_PACK.get_or_init(|| RwLock::new(None));
    if let Ok(guard) = lock.read()
        && let Some(cached) = guard.as_ref()
            && cached.path == trimmed {
                return cached.pack.clone();
            }
    let loaded = GameData::for_folder(trimmed).map(ChunithmRuntimePack::new).map(Arc::new);
    if let Ok(mut guard) = lock.write() {
        *guard = Some(GlobalPackCache { path: trimmed.to_owned(), pack: loaded.clone() });
    }
    loaded
}

/// Forces a fresh scan of `directory` (called when the user clicks Rescan in Preferences).
#[must_use]
pub fn rescan_pack(directory: &str) -> Option<Arc<ChunithmRuntimePack>> {
    let trimmed = directory.trim();
    let lock = GLOBAL_PACK.get_or_init(|| RwLock::new(None));
    if trimmed.is_empty() {
        if let Ok(mut guard) = lock.write() {
            *guard = None;
        }
        return None;
    }
    let loaded = GameData::rescan(trimmed).map(ChunithmRuntimePack::new_fresh).map(Arc::new);
    if let Ok(mut guard) = lock.write() {
        *guard = Some(GlobalPackCache { path: trimmed.to_owned(), pack: loaded.clone() });
    }
    loaded
}

/// Returns the scanned [`ChunithmCatalog`] for `directory` if valid.
#[must_use]
pub fn catalog_for_directory(directory: &str) -> Option<Arc<ChunithmCatalog>> {
    GameData::for_folder(directory).map(|data| Arc::clone(&data.catalog))
}
