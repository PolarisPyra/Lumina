//! Puts accessory textures on the parts of the avatar layout `L_Common_Avatar_00`.

use std::path::Path;
use std::sync::Arc;

use chunithm_surfride::player::{SurfRideOverrides, TextureOverride};
use lumina_graphics::dds::Texture;
use lumina_graphics::raster::GpuTexture;

use crate::AvatarCategory;

/// Mip levels kept for the default accessory textures.
const DEFAULT_TEXTURE_MIP_LEVELS: usize = 3;

/// The texture of an equipped accessory.
#[derive(Debug, Clone)]
pub struct AccessoryTexture {
    pub texture: GpuTexture,
    /// Whether this is the empty default picture of its slot.
    pub is_empty: bool,
}

/// The equipped accessory of every slot, in category order.
pub type EquippedAccessories<'a> = [Option<&'a AccessoryTexture>; AvatarCategory::COUNT];

/// The textures of the accessories the avatar starts with.
#[derive(Debug, Default)]
pub struct DefaultAccessories {
    textures: [Option<GpuTexture>; AvatarCategory::COUNT],
}

/// The casts of the avatar layout that show the accessory of `category`.
const fn layout_casts(category: AvatarCategory) -> &'static [&'static str] {
    match category {
        AvatarCategory::Wear => &["PAT_Wear"],
        AvatarCategory::Head => &["PAT_Head"],
        AvatarCategory::Face => &["PAT_FaceCover"],
        AvatarCategory::Skin => &["PAT_Skin", "PAT_Skin_Foot_00", "PAT_Skin_Foot_01"],
        // The right and the left hand.
        AvatarCategory::Item => &["PAT_item00", "PAT_item01"],
        AvatarCategory::Front => &["DMY_Front_Item"],
        AvatarCategory::Back => &["PAT_back"],
    }
}

impl DefaultAccessories {
    /// Loads the default textures from `A000/avatarAccessory` of the game's data folder.
    #[must_use]
    pub fn load(data_directory: &Path) -> Self {
        Self {
            textures: AvatarCategory::ALL.map(|category| {
                let number = category.default_accessory_number();
                let path = data_directory
                    .join("A000/avatarAccessory")
                    .join(format!("avatarAccessory{number:08}"))
                    .join(format!("CHU_UI_Avatar_Tex_{number:08}.dds"));
                let bytes = std::fs::read(path).ok()?;
                Texture::dds_dimensions(&bytes)?;
                let texture = Texture::from_dds_mips(&bytes, DEFAULT_TEXTURE_MIP_LEVELS);
                Some(GpuTexture::from_texture(Arc::new(texture)))
            }),
        }
    }

    /// The default texture of a slot, when the game folder has it.
    #[must_use]
    pub const fn texture(&self, category: AvatarCategory) -> Option<&GpuTexture> {
        self.textures[category.index()].as_ref()
    }

    /// Dresses the avatar that `reference_cast` shows (`LINK_ref_Avatar` in play,
    /// `LINK_ref_Avatar_00` in the full combo celebration).
    pub fn dress<'a>(
        &'a self,
        overrides: &mut SurfRideOverrides<'a>,
        reference_cast: &str,
        equipped: &EquippedAccessories<'a>,
    ) {
        for category in AvatarCategory::ALL {
            let accessory = equipped[category.index()];
            let texture = if category.default_is_empty() {
                accessory.filter(|accessory| !accessory.is_empty).map(|accessory| &accessory.texture)
            } else {
                accessory.map(|accessory| &accessory.texture).or_else(|| self.texture(category))
            };
            // The layout itself decides when the skin parts show.
            let visible = match category {
                AvatarCategory::Skin => None,
                AvatarCategory::Wear | AvatarCategory::Head => texture.map(|_| true),
                _ => Some(texture.is_some()),
            };
            for cast in layout_casts(category) {
                let scope = (reference_cast.to_owned(), (*cast).to_owned());
                if let Some(visible) = visible {
                    overrides.scoped_visible.insert(scope.clone(), visible);
                }
                if let Some(texture) = texture {
                    overrides.scoped_textures.insert(scope, TextureOverride { texture, source: None });
                }
            }
        }
    }
}
