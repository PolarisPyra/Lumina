//! The accessory slots of the avatar.

/// Default accessories are numbered `category * CATEGORY_STRIDE + FIRST_DEFAULT_ACCESSORY`, as
/// `AvatarController::init` in `chusanApp.exe` computes them (`01100001` to `01700001`).
const CATEGORY_STRIDE: u32 = 100_000;
const FIRST_DEFAULT_ACCESSORY: u32 = 1_000_001;

/// One accessory slot, in the order of the `category` number of `AvatarAccessory.xml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AvatarCategory {
    Wear,
    Head,
    Face,
    Skin,
    Item,
    Front,
    Back,
}

impl AvatarCategory {
    /// Number of slots.
    pub const COUNT: usize = 7;

    /// Every slot, in category order.
    pub const ALL: [Self; Self::COUNT] =
        [Self::Wear, Self::Head, Self::Face, Self::Skin, Self::Item, Self::Front, Self::Back];

    /// Position of the slot in arrays indexed by category.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The slot of a `category` number (`1..=7`) of `AvatarAccessory.xml`.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number).checked_sub(1)?).copied()
    }

    /// Number of the accessory the slot starts with.
    #[must_use]
    pub const fn default_accessory_number(self) -> u32 {
        (self as u32 + 1) * CATEGORY_STRIDE + FIRST_DEFAULT_ACCESSORY
    }

    /// Whether the default accessory of the slot is an empty picture, so that the part stays hidden.
    #[must_use]
    pub const fn default_is_empty(self) -> bool {
        matches!(self, Self::Face | Self::Item | Self::Front | Self::Back)
    }
}

#[cfg(test)]
mod tests {
    use super::AvatarCategory;

    #[test]
    fn default_accessories_are_numbered_by_category() {
        let numbers = AvatarCategory::ALL.map(AvatarCategory::default_accessory_number);
        assert_eq!(
            numbers,
            [1_100_001, 1_200_001, 1_300_001, 1_400_001, 1_500_001, 1_600_001, 1_700_001]
        );
    }

    #[test]
    fn category_numbers_start_at_one() {
        assert_eq!(AvatarCategory::from_number(0), None);
        assert_eq!(AvatarCategory::from_number(1), Some(AvatarCategory::Wear));
        assert_eq!(AvatarCategory::from_number(7), Some(AvatarCategory::Back));
        assert_eq!(AvatarCategory::from_number(8), None);
    }
}
