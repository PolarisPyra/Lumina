//! The accessories of the game folder (`avatarAccessory/*/AvatarAccessory.xml`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chunithm_game_data::ChunithmRoots;
use chunithm_game_data::xml::{
    extract_nested_tag, extract_tag, parse_trailing_u32, read_xml_prefix, unescape_xml,
};

use crate::AvatarCategory;

/// Bytes read from an `AvatarAccessory.xml`; every tag used here comes before that.
const XML_PREFIX_BYTES: usize = 1536;

/// One accessory from its `AvatarAccessory.xml`.
#[derive(Debug, Clone)]
pub struct AvatarAccessoryEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    /// Category number `1..=7`, see [`AvatarCategory`].
    pub category: u8,
    pub icon_path: Option<PathBuf>,
    pub texture_path: PathBuf,
    pub default_have: bool,
}

/// Every accessory of the game folder, by slot and then by number.
#[derive(Debug, Clone, Default)]
pub struct AvatarCatalog {
    accessories: [Vec<AvatarAccessoryEntry>; AvatarCategory::COUNT],
}

impl AvatarCatalog {
    /// Reads the accessories of all data packs. A later pack replaces the accessories of an
    /// earlier one that have the same number.
    #[must_use]
    pub fn scan(roots: &ChunithmRoots) -> Self {
        let mut by_number: [BTreeMap<u32, AvatarAccessoryEntry>; AvatarCategory::COUNT] =
            Default::default();
        for pack in &roots.packs {
            scan_pack(pack, &mut by_number);
        }
        Self { accessories: by_number.map(|entries| entries.into_values().collect()) }
    }

    /// The accessories of one slot, sorted by number.
    #[must_use]
    pub fn accessories(&self, category: AvatarCategory) -> &[AvatarAccessoryEntry] {
        &self.accessories[category.index()]
    }

    /// Finds an accessory by its ID or its number; an empty or unknown `id` gives the default one.
    #[must_use]
    pub fn find(&self, category: AvatarCategory, id: &str) -> Option<&AvatarAccessoryEntry> {
        let entries = self.accessories(category);
        let by_number = |number: u32| entries.iter().find(|entry| entry.number == number);
        let id = id.trim();
        entries
            .iter()
            .find(|entry| !id.is_empty() && entry.id.eq_ignore_ascii_case(id))
            .or_else(|| id.parse().ok().and_then(by_number))
            .or_else(|| by_number(category.default_accessory_number()))
            .or_else(|| entries.first())
    }
}

fn scan_pack(
    pack: &Path,
    by_number: &mut [BTreeMap<u32, AvatarAccessoryEntry>; AvatarCategory::COUNT],
) {
    let Ok(folders) = std::fs::read_dir(pack.join("avatarAccessory")) else { return };
    for folder in folders.flatten() {
        if let Some((category, entry)) = read_accessory(&folder.path()) {
            by_number[category.index()].insert(entry.number, entry);
        }
    }
}

/// Reads one accessory folder; `None` when it is disabled, incomplete or has no texture.
fn read_accessory(folder: &Path) -> Option<(AvatarCategory, AvatarAccessoryEntry)> {
    let xml = read_xml_prefix(&folder.join("AvatarAccessory.xml"), XML_PREFIX_BYTES)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|text| !text.is_empty())?;
    let category_number = extract_tag(&xml, "category")?.parse::<u8>().ok()?;
    let category = AvatarCategory::from_number(category_number)?;
    let file_of = |tag: &str| {
        extract_nested_tag(&xml, tag, "path")
            .filter(|path| !path.is_empty())
            .map(|path| folder.join(path))
            .filter(|path| path.is_file())
    };
    let texture_path = file_of("texture")?;
    let number = extract_nested_tag(&xml, "name", "id")
        .and_then(|text| text.parse().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let name = extract_nested_tag(&xml, "name", "str").filter(|text| !text.is_empty()).unwrap_or(id);
    let entry = AvatarAccessoryEntry {
        id: id.to_owned(),
        number,
        name: unescape_xml(name),
        category: category_number,
        icon_path: file_of("image"),
        texture_path,
        default_have: extract_tag(&xml, "defaultHave") == Some("true"),
    };
    Some((category, entry))
}
