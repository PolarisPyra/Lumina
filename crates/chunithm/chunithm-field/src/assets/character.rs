//! Textures of the selected character.

use lumina_graphics::raster::GpuTexture;

/// Character portrait pair (`*_01.dds` bust + `*_02.dds` nameplate icon).
#[derive(Debug, Clone)]
pub struct LoadedCharacterTextures {
    pub bust: Option<GpuTexture>,
    pub icon: Option<GpuTexture>,
}
