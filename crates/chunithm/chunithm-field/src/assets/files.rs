//! Readers for the single game files the loaders need.

use chunithm_acroarts::AfncScene;
use chunithm_acroarts::svo::SvoModel;
use chunithm_acroarts::uvc::UvcAnimation;
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;
use std::path::Path;
use std::sync::Arc;

pub(crate) fn load_dds_texture(path: &Path) -> Option<GpuTexture> {
    let bytes = std::fs::read(path).ok()?;
    Texture::dds_dimensions(&bytes)?;
    Some(GpuTexture::from_texture(Arc::new(Texture::from_dds_2d(&bytes))))
}

pub(crate) fn load_svo_first_texture(path: &Path) -> Option<GpuTexture> {
    let bytes = std::fs::read(path).ok()?;
    let model = SvoModel::parse(&bytes)?;
    model.materials.into_iter().find_map(|m| m.texture)
}

pub(crate) fn load_afb_scene(path: &Path) -> Option<AfncScene> {
    let bytes = std::fs::read(path).ok()?;
    AfncScene::parse(&bytes)
}

pub(crate) fn load_uvc_animation(path: &Path) -> Option<UvcAnimation> {
    let bytes = std::fs::read(path).ok()?;
    UvcAnimation::parse(&bytes)
}
