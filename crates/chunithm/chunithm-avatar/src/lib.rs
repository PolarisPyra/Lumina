//! The penguin avatar shown beside the CHUNITHM lane.
//!
//! - [`AvatarCategory`]: the seven accessory slots and the accessory each one starts with.
//! - [`AvatarCatalog`]: every accessory of the game folder.
//! - [`DefaultAccessories`]: puts accessory textures on the parts of the avatar layout.
//! - [`motion`]: which motion the avatar plays during a song.

mod catalog;
mod category;
mod dressing;
pub mod motion;

pub use catalog::{AvatarAccessoryEntry, AvatarCatalog};
pub use category::AvatarCategory;
pub use dressing::{AccessoryTexture, DefaultAccessories, EquippedAccessories};
