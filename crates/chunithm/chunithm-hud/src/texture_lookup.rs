//! Finds the texture, masked crop or nested project a SurfRide layer asks for.

use chunithm_surfride::model::SurfRideProject;
use chunithm_surfride::player::{MaskedCropKey, OPAQUE_ALPHA_THRESHOLD, RGBA_ALPHA_CHANNEL, RGBA_BYTES_PER_PIXEL, SurfRideTextureResolver, bake_masked_crop, crop1_blend_mode};
use crate::loading::ChunithmSurfRideHud;
use lumina_graphics::raster::GpuTexture;

/// The baked dual-crop textures are all dropped once there are this many.
const MASKED_TEXTURE_CACHE_LIMIT: usize = 512;

impl SurfRideTextureResolver for ChunithmSurfRideHud {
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
        let (t0, t1) = (self.masked_cpu_textures.get(texture0)?, self.masked_cpu_textures.get(texture1)?);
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
        if !*self.texture_has_alpha.get(texture_name)? {
            return Some(false);
        }
        let texture = self.masked_cpu_textures.get(texture_name)?;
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
        let matches = |p: &SurfRideProject| p.name == scene_name || p.scenes.iter().any(|s| s.name == scene_name);
        if matches(&self.playing_00) {
            Some(&self.playing_00)
        } else if self.playing_01.as_ref().is_some_and(matches) {
            self.playing_01.as_ref()
        } else if self.player_data.as_ref().is_some_and(matches) {
            self.player_data.as_ref()
        } else if self.avatar_position.as_ref().is_some_and(matches) {
            self.avatar_position.as_ref()
        } else if self.trophy_rank.as_ref().is_some_and(matches) {
            self.trophy_rank.as_ref()
        } else if self.version_logo.as_ref().is_some_and(matches) {
            self.version_logo.as_ref()
        } else if self.common_background.as_ref().is_some_and(matches) {
            self.common_background.as_ref()
        } else if self.common_movie.as_ref().is_some_and(matches) {
            self.common_movie.as_ref()
        } else if self.result_00.as_ref().is_some_and(matches) {
            self.result_00.as_ref()
        } else if self.result_01.as_ref().is_some_and(matches) {
            self.result_01.as_ref()
        } else if self.result_02.as_ref().is_some_and(matches) {
            self.result_02.as_ref()
        } else if self.result_05.as_ref().is_some_and(matches) {
            self.result_05.as_ref()
        } else {
            None
        }
    }
}
