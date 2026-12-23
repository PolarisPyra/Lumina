//! Corpus-wide SurfRide `.srd` loader and preview renderer for inspecting any `.srd` file under
//! `<data_dir>/surfboard/`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::dds::Texture;
use crate::raster::{Framebuffer, GpuTexture};

use super::model::{SrdBlendMode, SrdCastData, SrdLayer, SrdProject};
use super::player::{
    MaskedCropKey, SurfRideOverrides, SurfRideTextSlot, SurfRideTextureResolver, bake_masked_crop,
    render_layer, resolve_chained_anim,
};

type DualCropSpec = (String, [f32; 4], String, [f32; 4], bool, i16);

/// One discovered `.srd` file under `<data_dir>/surfboard/`.
#[derive(Debug, Clone)]
pub struct SrdFileEntry {
    pub rel_path: String,
    pub abs_path: PathBuf,
}

/// Lazy-loading SurfRide corpus previewer supporting all `.srd` files, cross-file `CRFD`
/// references, texture atlases across every `surfboard/**/texture` folder, and on-demand
/// dual-crop mask baking.
#[derive(Debug)]
pub struct SrdCorpusPreviewer {
    pub data_dir: PathBuf,
    pub files: Vec<SrdFileEntry>,
    texture_index: HashMap<String, PathBuf>,
    srd_index: HashMap<String, PathBuf>,
    projects: HashMap<PathBuf, SrdProject>,
    scene_to_path: HashMap<String, PathBuf>,
    textures: HashMap<String, GpuTexture>,
    cpu_textures: HashMap<String, Arc<Texture>>,
    masked_textures: Mutex<HashMap<MaskedCropKey, GpuTexture>>,
    prepared_paths: HashSet<PathBuf>,
}

/// Picks a sensible default animation name for a SurfRide layer (preferring idle/loop/intro
/// animations over exit/off timelines).
#[must_use]
pub fn pick_default_anim_name(layer: &SrdLayer) -> Option<&str> {
    for pref in [
        "A_loop",
        "A_Default_loop",
        "A_in",
        "A_in_00",
        "A_in_01",
        "A_Eff_Rainbow",
        "A_skill_window_in",
    ] {
        if let Some(&idx) = layer.anim_index_by_name.get(pref)
            && let Some(anim) = layer.animations.get(idx)
        {
            return Some(anim.name.as_str());
        }
    }
    layer.animations.first().map(|a| a.name.as_str())
}

impl SrdCorpusPreviewer {
    /// Scans `<data_dir>/surfboard/` for all `.srd` files and `.dds` textures.
    #[must_use]
    pub fn scan_data_dir(data_dir: &Path) -> Self {
        let surfboard = data_dir.join("surfboard");
        let mut files = Vec::new();
        let mut texture_index = HashMap::new();
        let mut srd_index = HashMap::new();

        collect_recursive(&surfboard, &surfboard, &mut files, &mut texture_index, &mut srd_index);
        let dds_dir = data_dir.join("dds");
        if dds_dir.is_dir() {
            collect_dds_only(&dds_dir, &mut texture_index);
        }

        files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

        Self {
            data_dir: data_dir.to_path_buf(),
            files,
            texture_index,
            srd_index,
            projects: HashMap::new(),
            scene_to_path: HashMap::new(),
            textures: HashMap::new(),
            cpu_textures: HashMap::new(),
            masked_textures: Mutex::new(HashMap::new()),
            prepared_paths: HashSet::new(),
        }
    }

    /// Loads (or returns cached) parsed [`SrdProject`] for `file_idx`, also preloading any
    /// referenced cross-file `.srd` projects, DDS textures, and dual-crop masks.
    pub fn load_file(&mut self, file_idx: usize) -> Option<&SrdProject> {
        let abs_path = self.files.get(file_idx)?.abs_path.clone();
        self.prepare_project_recursive(&abs_path, 0);
        self.projects.get(&abs_path)
    }

    /// Returns an already-loaded [`SrdProject`] for `file_idx` without mutating.
    #[must_use]
    pub fn project_at(&self, file_idx: usize) -> Option<&SrdProject> {
        let abs_path = &self.files.get(file_idx)?.abs_path;
        self.projects.get(abs_path)
    }

    /// Renders either a single layer (`layer_idx = Some(i)`) or all non-mask layers in `scene_idx`
    /// (`layer_idx = None`) onto `fb`, returning any emitted [`SurfRideTextSlot`]s.
    #[expect(clippy::too_many_arguments, reason = "preview viewport and playback controls")]
    pub fn render_preview(
        &self,
        fb: &mut Framebuffer,
        file_idx: usize,
        scene_idx: usize,
        layer_idx: Option<usize>,
        anim_name: Option<&str>,
        frame: f32,
        viewport: [f32; 4],
        disable_masks: bool,
        chain_anims: bool,
    ) -> Vec<SurfRideTextSlot> {
        let mut text_slots = Vec::new();
        let Some(project) = self.project_at(file_idx) else {
            return text_slots;
        };
        let Some(scene) = project.scenes.get(scene_idx) else {
            return text_slots;
        };
        let ov = SurfRideOverrides { disable_masks, ..SurfRideOverrides::default() };

        if let Some(li) = layer_idx {
            if let Some(layer) = scene.layers.get(li) {
                let (eff_anim, eff_frame) = if chain_anims {
                    let (resolved, f) = resolve_chained_anim(layer, anim_name, frame);
                    (resolved.map(|a| a.name.as_str()), f)
                } else {
                    (anim_name, frame)
                };
                render_layer(
                    fb,
                    project,
                    [scene.width, scene.height],
                    layer,
                    eff_anim,
                    eff_frame,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }
        } else {
            for layer in &scene.layers {
                if layer.is_mask() {
                    continue;
                }
                let chosen_anim = anim_name
                    .filter(|name| layer.anim_index_by_name.contains_key(*name))
                    .or_else(|| pick_default_anim_name(layer));
                let (eff_anim, eff_frame) = if let Some(name) = chosen_anim {
                    if chain_anims {
                        let (resolved, f) = resolve_chained_anim(layer, Some(name), frame);
                        (resolved.map(|a| a.name.as_str()), f)
                    } else {
                        let max_f = layer
                            .anim_index_by_name
                            .get(name)
                            .and_then(|&i| layer.animations.get(i))
                            .map_or(0.0, super::model::SrdAnimation::max_frame);
                        let f = if max_f > 1.0 { frame.rem_euclid(max_f) } else { 0.0 };
                        (Some(name), f)
                    }
                } else {
                    (None, 0.0)
                };
                render_layer(
                    fb,
                    project,
                    [scene.width, scene.height],
                    layer,
                    eff_anim,
                    eff_frame,
                    viewport,
                    self,
                    &ov,
                    &mut text_slots,
                );
            }
        }
        text_slots
    }

    fn prepare_project_recursive(&mut self, abs_path: &Path, depth: usize) {
        if depth > 4 || self.prepared_paths.contains(abs_path) {
            return;
        }
        self.prepared_paths.insert(abs_path.to_path_buf());

        if !self.projects.contains_key(abs_path) {
            let Ok(bytes) = std::fs::read(abs_path) else { return };
            let Some(proj) = SrdProject::parse(&bytes) else { return };
            self.scene_to_path.insert(proj.name.clone(), abs_path.to_path_buf());
            for sc in &proj.scenes {
                self.scene_to_path.insert(sc.name.clone(), abs_path.to_path_buf());
            }
            self.projects.insert(abs_path.to_path_buf(), proj);
        }

        let mut needed_textures: Vec<String> = Vec::new();
        let mut ref_scenes: Vec<String> = Vec::new();
        let mut dual_crops: Vec<DualCropSpec> = Vec::new();

        if let Some(proj) = self.projects.get(abs_path) {
            for tex in &proj.textures {
                needed_textures.push(tex.name.clone());
            }
            for sc in &proj.scenes {
                for ly in &sc.layers {
                    for cast in &ly.casts {
                        match &cast.data {
                            SrdCastData::Reference(r) => {
                                if !r.scene_name.is_empty() {
                                    ref_scenes.push(r.scene_name.clone());
                                }
                            }
                            SrdCastData::Image(img) if !img.crops0.is_empty() && !img.crops1.is_empty() => {
                                let additive = img.blend_mode() == SrdBlendMode::Additive;
                                for &c0 in &img.crops0 {
                                    let Some((t0, r0)) = proj.resolve_crop(c0) else { continue };
                                    for &c1 in &img.crops1 {
                                        let Some((t1, r1)) = proj.resolve_crop(c1) else { continue };
                                        dual_crops.push((
                                            t0.to_owned(),
                                            r0,
                                            t1.to_owned(),
                                            r1,
                                            additive,
                                            img.crop1_blend,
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
        for tex_name in needed_textures {
            if self.textures.contains_key(&tex_name) {
                continue;
            }
            if let Some(dds_path) = self.texture_index.get(&tex_name)
                && let Ok(bytes) = std::fs::read(dds_path)
                && Texture::dds_dimensions(&bytes).is_some()
            {
                let cpu = Arc::new(Texture::from_dds_mips(&bytes, 3));
                self.textures.insert(tex_name.clone(), GpuTexture::from_texture(Arc::clone(&cpu)));
                self.cpu_textures.insert(tex_name, cpu);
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

        ref_scenes.sort();
        ref_scenes.dedup();
        for sc_name in ref_scenes {
            if let Some(target_path) = self.find_srd_for_scene(&sc_name) {
                self.prepare_project_recursive(&target_path, depth + 1);
            }
        }
    }

    fn find_srd_for_scene(&self, scene_name: &str) -> Option<PathBuf> {
        if let Some(p) = self.scene_to_path.get(scene_name) {
            return Some(p.clone());
        }
        if let Some(p) = self.srd_index.get(scene_name) {
            return Some(p.clone());
        }
        // Match prefix stems like `CHU_UI_Common_Avatar_00` -> `CHU_UI_Common_Avatar_Position_00`
        // or `CHU_UI_SkillData_00` -> `CHU_UI_SkillData_00_v10`.
        let lower = scene_name.to_ascii_lowercase();
        for (stem, path) in &self.srd_index {
            if stem.to_ascii_lowercase().starts_with(&lower) {
                return Some(path.clone());
            }
        }
        None
    }
}

impl SurfRideTextureResolver for SrdCorpusPreviewer {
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
        let (t0, t1) = (self.cpu_textures.get(tex0)?, self.cpu_textures.get(tex1)?);
        let baked = bake_masked_crop(t0, crop0, t1, crop1, additive, crop1_blend)?;
        if let Ok(mut cache) = self.masked_textures.lock() {
            if cache.len() >= 512 {
                cache.clear();
            }
            cache.insert(key, baked.clone());
        }
        Some(baked)
    }

    fn resolve_crop_has_alpha(&self, tex_name: &str, crop: [f32; 4]) -> Option<bool> {
        let tex = self.cpu_textures.get(tex_name)?;
        let x0 = (crop[0].floor().max(0.0) as u32).min(tex.width.saturating_sub(1));
        let y0 = (crop[1].floor().max(0.0) as u32).min(tex.height.saturating_sub(1));
        let x1 = (crop[2].ceil().max(0.0) as u32).min(tex.width);
        let y1 = (crop[3].ceil().max(0.0) as u32).min(tex.height);
        for y in y0..y1 {
            let row = (y as usize) * (tex.width as usize);
            for x in x0..x1 {
                if tex.rgba[(row + x as usize) * 4 + 3] < 250 {
                    return Some(true);
                }
            }
        }
        Some(false)
    }

    fn resolve_project(&self, scene_name: &str) -> Option<&SrdProject> {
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
    dir: &Path,
    files: &mut Vec<SrdFileEntry>,
    textures: &mut HashMap<String, PathBuf>,
    srds: &mut HashMap<String, PathBuf>,
) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_recursive(root, &path, files, textures, srds);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else { continue };
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if ext.eq_ignore_ascii_case("srd") {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            srds.entry(stem.to_owned()).or_insert_with(|| path.clone());
            files.push(SrdFileEntry { rel_path: rel, abs_path: path });
        } else if ext.eq_ignore_ascii_case("dds") {
            textures.entry(stem.to_owned()).or_insert(path);
        }
    }
}

fn collect_dds_only(dir: &Path, textures: &mut HashMap<String, PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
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
    use crate::raster::rasterize_mesh_rgba;

    #[test]
    fn previewer_renders_real_srd_scenes_when_data_present() {
        let data_dir = Path::new("/home/polaris/Documents/Chunithm Mate Plus/App/data");
        if !data_dir.join("surfboard").is_dir() {
            return;
        }
        let mut p = SrdCorpusPreviewer::scan_data_dir(data_dir);
        assert!(!p.files.is_empty(), "expected .srd files in surfboard/");

        let targets = [
            "CHU_UI_Advertise_00_v10.srd",
            "CHU_UI_Playing_00.srd",
            "CHU_UI_Result_00.srd",
            "CHU_UI_Common_Avatar_00.srd",
        ];
        let mut fb = Framebuffer::new(480, 270);
        let mut rgba = vec![0_u8; 480 * 270 * 4];
        let mut zbuf = vec![0.0_f32; 480 * 270];
        let mut tex_cache = Vec::new();
        for suffix in targets {
            let Some(fi) = p.files.iter().position(|f| f.rel_path.ends_with(suffix)) else {
                continue;
            };
            let _ = p.load_file(fi).expect("load_file");
            let proj = p.project_at(fi).expect("project_at");
            let total_tex = proj.textures.len();
            let loaded_tex = proj.textures.iter().filter(|t| p.resolve_texture(&t.name).is_some()).count();
            fb.begin_frame();
            let slots = p.render_preview(&mut fb, fi, 0, None, None, 15.0, [0.0, 0.0, 480.0, 270.0], false, true);
            let mesh = fb.finish_frame();
            rgba.fill(0);
            zbuf.fill(0.0);
            rasterize_mesh_rgba(&mesh, 480, 270, &mut rgba, &mut zbuf, &mut tex_cache);
            let non_zero = rgba.as_chunks::<4>().0.iter().filter(|px| px[0] > 0 || px[1] > 0 || px[2] > 0).count();
            eprintln!(
                "{suffix}: tex={loaded_tex}/{total_tex} draws={} verts={} text_slots={} lit_px={non_zero}/{}",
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
