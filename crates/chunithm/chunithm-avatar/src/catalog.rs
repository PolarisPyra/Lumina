//! The accessories of the game folder (`avatarAccessory/*/AvatarAccessory.xml`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chunithm_data::ChunithmRoots;
use chunithm_data::cache::{
    BinaryReader, BinaryWriter, cache_directory, compute_fingerprint, hash_roots, write_atomic,
};
use chunithm_data::xml::{
    extract_nested_tag, extract_tag, parse_trailing_u32, read_xml_prefix, unescape_xml,
};

use crate::AvatarCategory;

/// Bytes read from an `AvatarAccessory.xml`; every tag used here comes before that.
const XML_PREFIX_BYTES: usize = 1536;
const AVATAR_CACHE_MAGIC: &[u8; 8] = b"LCHUAVA1";
const AVATAR_SUBDIRS: [&str; 1] = ["avatarAccessory"];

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
    /// Loads the avatar catalog from the persistent disk cache when valid, falling back to a
    /// parallel scan and updating the cache on a miss.
    #[must_use]
    pub fn load_or_scan(roots: &ChunithmRoots) -> Self {
        if let Some(cached) = load_avatar_cache(roots) {
            return cached;
        }
        let scanned = Self::scan(roots);
        save_avatar_cache(roots, &scanned);
        scanned
    }

    /// Forces a fresh parallel scan and overwrites the persistent disk cache.
    #[must_use]
    pub fn rescan(roots: &ChunithmRoots) -> Self {
        let scanned = Self::scan(roots);
        save_avatar_cache(roots, &scanned);
        scanned
    }

    /// Reads the accessories of all data packs in parallel. A later pack replaces the accessories
    /// of an earlier one that have the same number.
    #[must_use]
    pub fn scan(roots: &ChunithmRoots) -> Self {
        let mut dirs: Vec<(usize, PathBuf)> = Vec::new();
        for (pack_index, pack) in roots.packs.iter().enumerate() {
            let Ok(folders) = std::fs::read_dir(pack.join("avatarAccessory")) else { continue };
            for folder in folders.flatten() {
                dirs.push((pack_index, folder.path()));
            }
        }
        let threads = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(4)
            .clamp(1, 16);

        let parsed: Vec<(usize, AvatarCategory, AvatarAccessoryEntry)> =
            if dirs.len() <= 32 || threads <= 1 {
                dirs.iter()
                    .filter_map(|(pi, p)| read_accessory(p).map(|(c, e)| (*pi, c, e)))
                    .collect()
            } else {
                let chunk_size = dirs.len().div_ceil(threads);
                let mut merged = Vec::with_capacity(dirs.len());
                std::thread::scope(|scope| {
                    let handles: Vec<_> = dirs
                        .chunks(chunk_size)
                        .map(|chunk| {
                            scope.spawn(move || {
                                let mut local = Vec::with_capacity(chunk.len());
                                for (pi, p) in chunk {
                                    if let Some((c, e)) = read_accessory(p) {
                                        local.push((*pi, c, e));
                                    }
                                }
                                local
                            })
                        })
                        .collect();
                    for handle in handles {
                        if let Ok(local) = handle.join() {
                            merged.extend(local);
                        }
                    }
                });
                merged
            };

        let mut by_number: [BTreeMap<u32, AvatarAccessoryEntry>; AvatarCategory::COUNT] =
            Default::default();
        for (_, category, entry) in parsed {
            by_number[category.index()].insert(entry.number, entry);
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

fn avatar_cache_path(roots: &ChunithmRoots) -> Option<PathBuf> {
    let dir = cache_directory()?;
    Some(dir.join(format!("chunithm_avatar_v1_{:016x}.bin", hash_roots(roots))))
}

fn load_avatar_cache(roots: &ChunithmRoots) -> Option<AvatarCatalog> {
    let path = avatar_cache_path(roots)?;
    let bytes = std::fs::read(&path).ok()?;
    let expected_fp = compute_fingerprint(roots, &AVATAR_SUBDIRS);
    let mut r = BinaryReader::new(&bytes);
    if r.read_raw(AVATAR_CACHE_MAGIC.len())? != AVATAR_CACHE_MAGIC {
        return None;
    }
    if r.read_bytes()? != expected_fp.as_slice() {
        return None;
    }
    let mut accessories: [Vec<AvatarAccessoryEntry>; AvatarCategory::COUNT] = Default::default();
    for slot in &mut accessories {
        let count = r.read_u32()? as usize;
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            entries.push(AvatarAccessoryEntry {
                id: r.read_string()?,
                number: r.read_u32()?,
                name: r.read_string()?,
                category: r.read_u8()?,
                icon_path: r.read_opt_path()?,
                texture_path: r.read_path()?,
                default_have: r.read_bool()?,
            });
        }
        *slot = entries;
    }
    r.is_eof().then_some(AvatarCatalog { accessories })
}

fn save_avatar_cache(roots: &ChunithmRoots, catalog: &AvatarCatalog) {
    let Some(path) = avatar_cache_path(roots) else { return };
    let fp = compute_fingerprint(roots, &AVATAR_SUBDIRS);
    let mut w = BinaryWriter::with_capacity(64 * 1024);
    w.write_raw(AVATAR_CACHE_MAGIC);
    w.write_bytes(&fp);
    for slot in &catalog.accessories {
        w.write_u32(slot.len() as u32);
        for entry in slot {
            w.write_str(&entry.id);
            w.write_u32(entry.number);
            w.write_str(&entry.name);
            w.write_u8(entry.category);
            w.write_opt_path(entry.icon_path.as_ref());
            w.write_path(&entry.texture_path);
            w.write_bool(entry.default_have);
        }
    }
    write_atomic(&path, &w.into_bytes());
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
