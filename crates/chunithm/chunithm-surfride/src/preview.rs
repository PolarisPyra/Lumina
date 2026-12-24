//! Corpus-wide SurfRide `.srd` loader and preview renderer for inspecting any `.srd` file under
//! `<data_directory>/surfboard/`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use lumina_graphics::dds::Texture;
use lumina_graphics::raster::{Framebuffer, GpuTexture};
use lumina_graphics::text_slot::SurfRideTextSlot;

use super::model::{SurfRideBlendMode, SurfRideCastData, SurfRideLayer, SurfRideProject};
use super::player::{
    MaskedCropKey, OPAQUE_ALPHA_THRESHOLD, RGBA_ALPHA_CHANNEL, RGBA_BYTES_PER_PIXEL, SurfRideOverrides, SurfRideTextureResolver, bake_masked_crop, crop1_blend_mode,
    render_layer, resolve_chained_animation,
};

/// How many `CRFD` references are followed from the opened file when loading the files it needs.
const MAXIMUM_REFERENCE_DEPTH: usize = 4;
const MAXIMUM_TEXTURE_MIP_LEVELS: usize = 3;
/// The baked dual-crop textures are all dropped once there are this many.
const MASKED_TEXTURE_CACHE_LIMIT: usize = 512;

type DualCropSpecification = (String, [f32; 4], String, [f32; 4], bool, i16);

/// One discovered `.srd` file under `<data_directory>/surfboard/`.
#[derive(Debug, Clone)]
pub struct SurfRideFileEntry {
    pub relative_path: String,
    pub abs_path: PathBuf,
}

/// Lazy-loading SurfRide corpus previewer supporting all `.srd` files, cross-file `CRFD`
/// references, texture atlases across every `surfboard/**/texture` folder, and on-demand
/// dual-crop mask baking.
#[derive(Debug)]
pub struct SurfRideCorpusPreviewer {
    pub data_directory: PathBuf,
    pub files: Vec<SurfRideFileEntry>,
    texture_index: HashMap<String, PathBuf>,
    surfride_index: HashMap<String, PathBuf>,
    projects: HashMap<PathBuf, SurfRideProject>,
    scene_to_path: HashMap<String, PathBuf>,
    textures: HashMap<String, GpuTexture>,
    cpu_textures: HashMap<String, Arc<Texture>>,
    masked_textures: Mutex<HashMap<MaskedCropKey, GpuTexture>>,
    prepared_paths: HashSet<PathBuf>,
}

/// Picks a sensible default animation name for a SurfRide layer (preferring idle/loop/intro
/// animations over exit/off timelines).
#[must_use]
pub fn pick_default_animation_name(layer: &SurfRideLayer) -> Option<&str> {
    for preferred_resource in [
        "A_loop",
        "A_Default_loop",
        "A_in",
        "A_in_00",
        "A_in_01",
        "A_Eff_Rainbow",
        "A_skill_window_in",
    ] {
        if let Some(&index) = layer.animation_index_by_name.get(preferred_resource)
            && let Some(animation) = layer.animations.get(index)
        {
            return Some(animation.name.as_str());
        }
    }
    layer.animations.first().map(|a| a.name.as_str())
}

impl SurfRideCorpusPreviewer {
    /// Scans `<data_directory>/surfboard/` for all `.srd` files and `.dds` textures.
    #[must_use]
    pub fn scan_data_directory(data_directory: &Path) -> Self {
        let surfboard = data_directory.join("surfboard");
        let mut files = Vec::new();
        let mut texture_index = HashMap::new();
        let mut surfride_index = HashMap::new();

        collect_recursive(&surfboard, &surfboard, &mut files, &mut texture_index, &mut surfride_index);
        let dds_directory = data_directory.join("dds");
        if dds_directory.is_dir() {
            collect_dds_only(&dds_directory, &mut texture_index);
        }

        files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        Self {
            data_directory: data_directory.to_path_buf(),
            files,
            texture_index,
            surfride_index,
            projects: HashMap::new(),
            scene_to_path: HashMap::new(),
            textures: HashMap::new(),
            cpu_textures: HashMap::new(),
            masked_textures: Mutex::new(HashMap::new()),
            prepared_paths: HashSet::new(),
        }
    }

    /// Loads (or returns cached) parsed [`SurfRideProject`] for `file_index`, also preloading any
    /// referenced cross-file `.srd` projects, DDS textures, and dual-crop masks.
    pub fn load_file(&mut self, file_index: usize) -> Option<&SurfRideProject> {
        let abs_path = self.files.get(file_index)?.abs_path.clone();
        self.prepare_project_recursive(&abs_path, 0);
        self.projects.get(&abs_path)
    }

    /// Returns an already-loaded [`SurfRideProject`] for `file_index` without mutating.
    #[must_use]
    pub fn project_at(&self, file_index: usize) -> Option<&SurfRideProject> {
        let abs_path = &self.files.get(file_index)?.abs_path;
        self.projects.get(abs_path)
    }

    /// Renders either a single layer (`layer_index = Some(i)`) or all non-mask layers in `scene_index`
    /// (`layer_index = None`) onto `framebuffer`, returning any emitted [`SurfRideTextSlot`]s.
    #[expect(clippy::too_many_arguments, reason = "preview viewport and playback controls")]
    pub fn render_preview(
        &self,
        framebuffer: &mut Framebuffer,
        file_index: usize,
        scene_index: usize,
        layer_index: Option<usize>,
        animation_name: Option<&str>,
        frame: f32,
        viewport: [f32; 4],
        disable_masks: bool,
        chain_animations: bool,
    ) -> Vec<SurfRideTextSlot> {
        let mut text_slots = Vec::new();
        let Some(project) = self.project_at(file_index) else {
            return text_slots;
        };
        let Some(scene) = project.scenes.get(scene_index) else {
            return text_slots;
        };
        let overrides = SurfRideOverrides { disable_masks, ..SurfRideOverrides::default() };

        if let Some(li) = layer_index {
            if let Some(layer) = scene.layers.get(li) {
                let (effect_animation, effect_frame) = if chain_animations {
                    let (resolved, f) = resolve_chained_animation(layer, animation_name, frame);
                    (resolved.map(|a| a.name.as_str()), f)
                } else {
                    (animation_name, frame)
                };
                render_layer(
                    framebuffer,
                    project,
                    [scene.width, scene.height],
                    layer,
                    effect_animation,
                    effect_frame,
                    viewport,
                    self,
                    &overrides,
                    &mut text_slots,
                );
            }
        } else {
            for layer in &scene.layers {
                if layer.is_mask() {
                    continue;
                }
                let chosen_animation = animation_name
                    .filter(|name| layer.animation_index_by_name.contains_key(*name))
                    .or_else(|| pick_default_animation_name(layer));
                let (effect_animation, effect_frame) = if let Some(name) = chosen_animation {
                    if chain_animations {
                        let (resolved, f) = resolve_chained_animation(layer, Some(name), frame);
                        (resolved.map(|a| a.name.as_str()), f)
                    } else {
                        let max_f = layer
                            .animation_index_by_name
                            .get(name)
                            .and_then(|&i| layer.animations.get(i))
                            .map_or(0.0, super::model::SurfRideAnimation::max_frame);
                        let f = if max_f > 1.0 { frame.rem_euclid(max_f) } else { 0.0 };
                        (Some(name), f)
                    }
                } else {
                    (None, 0.0)
                };
                render_layer(
                    framebuffer,
                    project,
                    [scene.width, scene.height],
                    layer,
                    effect_animation,
                    effect_frame,
                    viewport,
                    self,
                    &overrides,
                    &mut text_slots,
                );
            }
        }
        text_slots
    }

    fn prepare_project_recursive(&mut self, abs_path: &Path, depth: usize) {
        if depth > MAXIMUM_REFERENCE_DEPTH || self.prepared_paths.contains(abs_path) {
            return;
        }
        self.prepared_paths.insert(abs_path.to_path_buf());

        if !self.projects.contains_key(abs_path) {
            let Ok(bytes) = std::fs::read(abs_path) else { return };
            let Some(project) = SurfRideProject::parse(&bytes) else { return };
            self.scene_to_path.insert(project.name.clone(), abs_path.to_path_buf());
            for scene in &project.scenes {
                self.scene_to_path.insert(scene.name.clone(), abs_path.to_path_buf());
            }
            self.projects.insert(abs_path.to_path_buf(), project);
        }

        let mut needed_textures: Vec<String> = Vec::new();
        let mut reference_scenes: Vec<String> = Vec::new();
        let mut dual_crops: Vec<DualCropSpecification> = Vec::new();

        if let Some(project) = self.projects.get(abs_path) {
            for texture in &project.textures {
                needed_textures.push(texture.name.clone());
            }
            for scene in &project.scenes {
                for layer in &scene.layers {
                    for cast in &layer.casts {
                        match &cast.data {
                            SurfRideCastData::Reference(r) => {
                                if !r.scene_name.is_empty() {
                                    reference_scenes.push(r.scene_name.clone());
                                }
                            }
                            SurfRideCastData::Image(image) if !image.crops0.is_empty() && !image.crops1.is_empty() => {
                                let additive = image.blend_mode() == SurfRideBlendMode::Additive;
                                for &c0 in &image.crops0 {
                                    let Some((t0, r0)) = project.resolve_crop(c0) else { continue };
                                    for &c1 in &image.crops1 {
                                        let Some((t1, r1)) = project.resolve_crop(c1) else { continue };
                                        dual_crops.push((
                                            t0.to_owned(),
                                            r0,
                                            t1.to_owned(),
                                            r1,
                                            additive,
                                            image.crop1_blend,
                                        ));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        needed_textures.sort();
        needed_textures.dedup();
        for texture_name in needed_textures {
            if self.textures.contains_key(&texture_name) {
                continue;
            }
            if let Some(dds_path) = self.texture_index.get(&texture_name)
                && let Ok(bytes) = std::fs::read(dds_path)
                && Texture::dds_dimensions(&bytes).is_some()
            {
                let texture = Arc::new(Texture::from_dds_mips(&bytes, MAXIMUM_TEXTURE_MIP_LEVELS));
                self.textures.insert(texture_name.clone(), GpuTexture::from_texture(Arc::clone(&texture)));
                self.cpu_textures.insert(texture_name, texture);
            }
        }

        for (t0, r0, t1, r1, additive, crop1_blend) in dual_crops {
            let key = MaskedCropKey::new(&t0, r0, &t1, r1, additive, crop1_blend);
            if self.masked_textures.lock().is_ok_and(|c| c.contains_key(&key)) {
                continue;
            }
            if let (Some(c0), Some(c1)) = (self.cpu_textures.get(&t0), self.cpu_textures.get(&t1))
                && let Some(baked) = bake_masked_crop(c0, r0, c1, r1, additive, crop1_blend)
                && let Ok(mut cache) = self.masked_textures.lock()
            {
                cache.insert(key, baked);
            }
        }

        reference_scenes.sort();
        reference_scenes.dedup();
        for scene_name in reference_scenes {
            if let Some(target_path) = self.find_surfride_for_scene(&scene_name) {
                self.prepare_project_recursive(&target_path, depth + 1);
            }
        }
    }

    fn find_surfride_for_scene(&self, scene_name: &str) -> Option<PathBuf> {
        if let Some(p) = self.scene_to_path.get(scene_name) {
            return Some(p.clone());
        }
        if let Some(p) = self.surfride_index.get(scene_name) {
            return Some(p.clone());
        }
        // Match prefix stems like `CHU_UI_Common_Avatar_00` -> `CHU_UI_Common_Avatar_Position_00`
        // or `CHU_UI_SkillData_00` -> `CHU_UI_SkillData_00_v10`.
        let lower = scene_name.to_ascii_lowercase();
        for (stem, path) in &self.surfride_index {
            if stem.to_ascii_lowercase().starts_with(&lower) {
                return Some(path.clone());
            }
        }
        None
    }
}

impl SurfRideTextureResolver for SurfRideCorpusPreviewer {
    fn resolve_texture(&self, name: &str) -> Option<&GpuTexture> {
        self.textures.get(name)
    }

    fn resolve_masked_crop(
        &self,
        texture0: &str,
        crop0: [f32; 4],
        texture1: &str,
        crop1: [f32; 4],
        additive: bool,
    ) -> Option<GpuTexture> {
        self.resolve_masked_crop_mode(texture0, crop0, texture1, crop1, additive, crop1_blend_mode::MASK)
    }

    fn resolve_masked_crop_mode(
        &self,
        texture0: &str,
        crop0: [f32; 4],
        texture1: &str,
        crop1: [f32; 4],
        additive: bool,
        crop1_blend: i16,
    ) -> Option<GpuTexture> {
        let key = MaskedCropKey::new(texture0, crop0, texture1, crop1, additive, crop1_blend);
        if let Ok(cache) = self.masked_textures.lock()
            && let Some(hit) = cache.get(&key)
        {
            return Some(hit.clone());
        }
        let (t0, t1) = (self.cpu_textures.get(texture0)?, self.cpu_textures.get(texture1)?);
        let baked = bake_masked_crop(t0, crop0, t1, crop1, additive, crop1_blend)?;
        if let Ok(mut cache) = self.masked_textures.lock() {
            if cache.len() >= MASKED_TEXTURE_CACHE_LIMIT {
                cache.clear();
            }
            cache.insert(key, baked.clone());
        }
        Some(baked)
    }

    fn resolve_crop_has_alpha(&self, texture_name: &str, crop: [f32; 4]) -> Option<bool> {
        let texture = self.cpu_textures.get(texture_name)?;
        let x0 = (crop[0].floor().max(0.0) as u32).min(texture.width.saturating_sub(1));
        let y0 = (crop[1].floor().max(0.0) as u32).min(texture.height.saturating_sub(1));
        let x1 = (crop[2].ceil().max(0.0) as u32).min(texture.width);
        let y1 = (crop[3].ceil().max(0.0) as u32).min(texture.height);
        for y in y0..y1 {
            let row = (y as usize) * (texture.width as usize);
            for x in x0..x1 {
                if texture.rgba[(row + x as usize) * RGBA_BYTES_PER_PIXEL + RGBA_ALPHA_CHANNEL] < OPAQUE_ALPHA_THRESHOLD {
                    return Some(true);
                }
            }
        }
        Some(false)
    }

    fn resolve_project(&self, scene_name: &str) -> Option<&SurfRideProject> {
        if let Some(path) = self.scene_to_path.get(scene_name) {
            return self.projects.get(path);
        }
        self.projects
            .values()
            .find(|p| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name))
    }
}

fn collect_recursive(
    root: &Path,
    directory: &Path,
    files: &mut Vec<SurfRideFileEntry>,
    textures: &mut HashMap<String, PathBuf>,
    srds: &mut HashMap<String, PathBuf>,
) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_recursive(root, &path, files, textures, srds);
            continue;
        }
        let Some(extension) = path.extension().and_then(|e| e.to_str()) else { continue };
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if extension.eq_ignore_ascii_case("srd") {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            srds.entry(stem.to_owned()).or_insert_with(|| path.clone());
            files.push(SurfRideFileEntry { relative_path: relative, abs_path: path });
        } else if extension.eq_ignore_ascii_case("dds") {
            textures.entry(stem.to_owned()).or_insert(path);
        }
    }
}

fn collect_dds_only(directory: &Path, textures: &mut HashMap<String, PathBuf>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_dds_only(&path, textures);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("dds"))
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            textures.entry(stem.to_owned()).or_insert(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumina_graphics::raster::rasterize_mesh_rgba;

    #[test]
    fn previewer_renders_real_surfride_scenes_when_data_present() {
        let data_directory = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
        if !data_directory.join("surfboard").is_dir() {
            return;
        }
        let mut p = SurfRideCorpusPreviewer::scan_data_directory(data_directory);
        assert!(!p.files.is_empty(), "expected .srd files in surfboard/");

        let targets = [
            "CHU_UI_Advertise_00_v10.srd",
            "CHU_UI_Playing_00.srd",
            "CHU_UI_Result_00.srd",
            "CHU_UI_Common_Avatar_00.srd",
        ];
        let mut framebuffer = Framebuffer::new(480, 270);
        let mut rgba = vec![0_u8; 480 * 270 * 4];
        let mut depth_buffer = vec![0.0_f32; 480 * 270];
        let mut texture_cache = Vec::new();
        for suffix in targets {
            let Some(fi) = p.files.iter().position(|f| f.relative_path.ends_with(suffix)) else {
                continue;
            };
            let _ = p.load_file(fi).expect("load_file");
            let project = p.project_at(fi).expect("project_at");
            let total_texture = project.textures.len();
            let loaded_texture = project.textures.iter().filter(|t| p.resolve_texture(&t.name).is_some()).count();
            framebuffer.begin_frame();
            let slots = p.render_preview(&mut framebuffer, fi, 0, None, None, 15.0, [0.0, 0.0, 480.0, 270.0], false, true);
            let mesh = framebuffer.finish_frame();
            rgba.fill(0);
            depth_buffer.fill(0.0);
            rasterize_mesh_rgba(&mesh, 480, 270, &mut rgba, &mut depth_buffer, &mut texture_cache);
            let non_zero = rgba.as_chunks::<4>().0.iter().filter(|px| px[0] > 0 || px[1] > 0 || px[2] > 0).count();
            eprintln!(
                "{suffix}: tex={loaded_texture}/{total_texture} draws={} verts={} text_slots={} lit_px={non_zero}/{}",
                mesh.draws.len(),
                mesh.vertices.len(),
                slots.len(),
                480 * 270
            );
            assert!(!mesh.draws.is_empty(), "{suffix} should produce draws");
            assert!(non_zero > 500, "{suffix} should render visible pixels, got {non_zero}");
        }
    }
}
