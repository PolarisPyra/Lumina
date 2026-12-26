//! The numbered items of a game folder: stages, frames, nameplates, field walls, trophies,
//! characters, movies, songs and skills, with later option packs replacing earlier ones.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::cache::{load_catalog_cache, save_catalog_cache};
use crate::installation::{ChunithmRoots, pack_subdir};
use crate::music::{MusicEntry, parse_music_xml_directory};
use crate::skills::{SkillEntry, read_skill_sort_order, scan_skills, skill_crop, skill_number};
use crate::xml::{extract_nested_tag, extract_tag, parse_trailing_u32, read_xml_prefix, unescape_xml};
/// Shortest normalized song title that is searched for among the movies, in bytes.
const MINIMUM_MOVIE_TITLE_LENGTH: usize = 3;

/// Bytes read from the start of each kind of item file.
mod xml_prefix {
    /// `Stage.xml`
    pub(super) const STAGE: usize = 2048;
    /// `Frame.xml`, `NamePlate.xml` and the other image items.
    pub(super) const IMAGE_ITEM: usize = 1536;
    /// `Trophy.xml`
    pub(super) const TROPHY: usize = 1024;
    /// `Chara.xml`
    pub(super) const CHARACTER: usize = 1536;
    /// `Movie.xml`
    pub(super) const MOVIE: usize = 1024;
}

/// One discovered CHUNITHM stage from `stage/stage*/Stage.xml`.
#[derive(Debug, Clone)]
pub struct StageEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub line_color: String,
    pub stage_afb: PathBuf,
    pub notefield_afb: Option<PathBuf>,
}

/// One discovered Frame or NamePlate from `Frame.xml` / `NamePlate.xml`.
#[derive(Debug, Clone)]
pub struct ImageEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub image_path: PathBuf,
}

/// One discovered Trophy from `trophy/trophy*/Trophy.xml`.
#[derive(Debug, Clone)]
pub struct TrophyEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub rare_type: u32,
    pub image_path: Option<PathBuf>,
}

/// One discovered Character from `chara/chara*/Chara.xml`.
#[derive(Debug, Clone)]
pub struct CharacterEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub dds_image_id: i32,
}

/// One discovered BGA Movie from `movie/movie*/Movie.xml`.
#[derive(Debug, Clone)]
pub struct MovieEntry {
    pub id: String,
    pub number: u32,
    pub name: String,
    pub usm_path: PathBuf,
}

/// Full scanned metadata catalog from a CHUNITHM folder (`A000` + `options/A*`).
#[derive(Debug, Clone)]
pub struct ChunithmCatalog {
    pub stages: Vec<StageEntry>,
    pub frames: Vec<ImageEntry>,
    pub nameplates: Vec<ImageEntry>,
    pub field_walls: Vec<ImageEntry>,
    pub trophies: Vec<TrophyEntry>,
    pub characters: Vec<CharacterEntry>,
    pub skills: Vec<SkillEntry>,
    pub music: Vec<MusicEntry>,
    pub movies: Vec<MovieEntry>,
}

impl ChunithmCatalog {
    /// Loads the catalog from the persistent binary disk cache when valid, falling back to a
    /// parallel scan and populating the cache on a miss.
    #[must_use]
    pub fn load_or_scan(roots: &ChunithmRoots) -> Self {
        if let Some(cached) = load_catalog_cache(roots) {
            return cached;
        }
        let scanned = Self::scan(roots);
        save_catalog_cache(roots, &scanned);
        scanned
    }

    /// Scans all option packs in `roots` in parallel and overwrites the persistent disk cache.
    #[must_use]
    pub fn rescan(roots: &ChunithmRoots) -> Self {
        let scanned = Self::scan(roots);
        save_catalog_cache(roots, &scanned);
        scanned
    }

    /// Scans all option packs in `roots` in parallel and merges entries by numeric ID.
    #[must_use]
    pub fn scan(roots: &ChunithmRoots) -> Self {
        let threads = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(4)
            .clamp(1, 16);

        let collect_dirs = |subdir: &str| -> Vec<(usize, PathBuf)> {
            let mut out = Vec::new();
            for (pack_index, pack) in roots.packs.iter().enumerate() {
                let Some(dir) = pack_subdir(pack, subdir) else { continue };
                let Ok(entries) = std::fs::read_dir(dir) else { continue };
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        out.push((pack_index, p));
                    }
                }
            }
            out
        };

        // Run the major categories concurrently on separate worker threads; within the massive
        // trophy/chara/music categories, fan out across CPU cores.
        let mut stages: BTreeMap<u32, StageEntry> = BTreeMap::new();
        let mut frames: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut nameplates: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut field_walls: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut skills_map: BTreeMap<u32, SkillEntry> = BTreeMap::new();
        let mut skill_sort_order: Vec<u32> = Vec::new();
        let mut movies: BTreeMap<u32, MovieEntry> = BTreeMap::new();

        let trophy_dirs = collect_dirs("trophy");
        let chara_dirs = collect_dirs("chara");
        let music_dirs = collect_dirs("music");
        let nameplate_dirs = collect_dirs("namePlate");

        let (trophy_entries, chara_entries, music_entries, nameplate_entries) = std::thread::scope(|scope| {
            let h_small = scope.spawn(|| {
                let mut st = BTreeMap::new();
                let mut fr = BTreeMap::new();
                let mut fw = BTreeMap::new();
                let mut sk = BTreeMap::new();
                let mut order = Vec::new();
                let mut mv = BTreeMap::new();
                for pack in &roots.packs {
                    scan_stages(pack, &mut st);
                    scan_images(pack, "frame", "Frame.xml", &mut fr);
                    scan_images(pack, "ddsFieldWall", "DDSFieldWall.xml", &mut fw);
                    scan_skills(pack, &mut sk);
                    if let Some(o) = read_skill_sort_order(pack) {
                        order = o;
                    }
                    scan_movies(pack, &mut mv);
                }
                (st, fr, fw, sk, order, mv)
            });

            let t_parsed = parallel_parse(&trophy_dirs, threads, |p| {
                parse_trophy_dir(p).map(|e| (e.number, e))
            });
            let c_parsed = parallel_parse(&chara_dirs, threads, |p| {
                parse_character_dir(p).map(|e| (e.number, e))
            });
            let m_parsed = parallel_parse(&music_dirs, threads, |p| {
                parse_music_xml_directory(p).map(|e| (e.number, e))
            });
            let np_parsed = parallel_parse(&nameplate_dirs, threads, |p| {
                parse_image_dir(p, "NamePlate.xml").map(|e| (e.number, e))
            });

            if let Ok((st, fr, fw, sk, order, mv)) = h_small.join() {
                stages = st;
                frames = fr;
                field_walls = fw;
                skills_map = sk;
                skill_sort_order = order;
                movies = mv;
            }
            (t_parsed, c_parsed, m_parsed, np_parsed)
        });

        let mut trophies: BTreeMap<u32, TrophyEntry> = BTreeMap::new();
        for (_, number, entry) in trophy_entries {
            trophies.insert(number, entry);
        }
        let mut characters: BTreeMap<u32, CharacterEntry> = BTreeMap::new();
        for (_, number, entry) in chara_entries {
            characters.insert(number, entry);
        }
        let mut music: BTreeMap<u32, MusicEntry> = BTreeMap::new();
        for (_, number, entry) in music_entries {
            music.insert(number, entry);
        }
        for (_, number, entry) in nameplate_entries {
            nameplates.insert(number, entry);
        }

        let skills = {
            let mut ordered = Vec::with_capacity(skills_map.len());
            for id in skill_sort_order {
                if let Some(entry) = skills_map.remove(&id) {
                    ordered.push(entry);
                }
            }
            ordered.extend(skills_map.into_values());
            ordered
        };

        Self {
            stages: stages.into_values().collect(),
            frames: frames.into_values().collect(),
            nameplates: nameplates.into_values().collect(),
            field_walls: field_walls.into_values().collect(),
            trophies: trophies.into_values().collect(),
            characters: characters.into_values().collect(),
            skills,
            music: music.into_values().collect(),
            movies: movies.into_values().collect(),
        }
    }

    #[must_use]
    pub fn find_field_wall(&self, id: &str) -> Option<&ImageEntry> {
        let trimmed = id.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            return self.field_walls.first();
        }
        self.field_walls
            .iter()
            .find(|w| w.id.eq_ignore_ascii_case(trimmed))
            .or_else(|| self.field_walls.first())
    }

    /// Resolves a BGA [`MovieEntry`] matching a song title (e.g. `"Melodiniq"` -> `MOVIE_Melodiniq`).
    #[must_use]
    pub fn find_movie_for_title(&self, title: &str) -> Option<&MovieEntry> {
        let normalized = |s: &str| -> String {
            s.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect()
        };
        let t_normalized = normalized(title);
        if t_normalized.len() < MINIMUM_MOVIE_TITLE_LENGTH {
            return None;
        }
        self.movies.iter().find(|m| {
            let m_stem = m.name.strip_prefix("MOVIE_").unwrap_or(&m.name);
            let m_normalized = normalized(m_stem);
            !m_normalized.is_empty() && (t_normalized == m_normalized || t_normalized.contains(&m_normalized) || m_normalized.contains(&t_normalized))
        })
    }

    #[must_use]
    pub fn find_stage(&self, id: &str) -> Option<&StageEntry> {
        self.stages
            .iter()
            .find(|s| s.id == id)
            .or_else(|| self.stages.iter().find(|s| s.id == "stage000012"))
            .or_else(|| self.stages.first())
    }

    #[must_use]
    pub fn find_frame(&self, id: &str) -> Option<&ImageEntry> {
        self.frames
            .iter()
            .find(|f| f.id == id)
            .or_else(|| self.frames.iter().find(|f| f.id == "frame00000005"))
            .or_else(|| self.frames.first())
    }

    #[must_use]
    pub fn find_nameplate(&self, id: &str) -> Option<&ImageEntry> {
        self.nameplates
            .iter()
            .find(|n| n.id == id)
            .or_else(|| self.nameplates.first())
    }

    #[must_use]
    pub fn find_trophy(&self, id: &str) -> Option<&TrophyEntry> {
        if id.is_empty() || id == "none" {
            return None;
        }
        self.trophies.iter().find(|t| t.id == id)
    }

    #[must_use]
    pub fn find_character(&self, id: &str) -> Option<&CharacterEntry> {
        self.characters
            .iter()
            .find(|c| c.id == id)
            .or_else(|| self.characters.iter().find(|c| c.id == "chara000000"))
            .or_else(|| self.characters.first())
    }

    #[must_use]
    pub fn find_skill(&self, id: &str) -> Option<&SkillEntry> {
        let trimmed = id.trim();
        if let Some(exact) = self.skills.iter().find(|s| s.id.eq_ignore_ascii_case(trimmed)) {
            return Some(exact);
        }
        if let Ok(number) = trimmed.parse::<u32>()
            && let Some(by_number) = self.skills.iter().find(|s| s.number == number)
        {
            return Some(by_number);
        }
        // Map legacy saved category IDs (`"unlimited"`, `"hard"`, `"none"`, ...) to real skills.
        let legacy_match: Option<&SkillEntry> = match trimmed.to_ascii_lowercase().as_str() {
            "" | "none" => self.skills.iter().find(|s| s.number == 0 || s.crop_index.is_none()),
            "boost" => self.skills.iter().find(|s| s.number == skill_number::BOOST).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::BOOST))),
            "combo" => self.skills.iter().find(|s| s.number == skill_number::COMBO).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::COMBO))),
            "hard" => self.skills.iter().find(|s| s.number == skill_number::HARD).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::HARD))),
            "brave" => self.skills.iter().find(|s| s.number == skill_number::BRAVE).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::BRAVE))),
            "absolute" => self.skills.iter().find(|s| s.number == skill_number::ABSOLUTE).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::ABSOLUTE))),
            "catastrophy" => self.skills.iter().find(|s| s.number == skill_number::CATASTROPHY).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::CATASTROPHY))),
            "unlimited" => self.skills.iter().find(|s| s.number == skill_number::UNLIMITED).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::UNLIMITED))),
            "unlimited_hard" => self.skills.iter().find(|s| s.number == skill_number::UNLIMITED_HARD).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::UNLIMITED_HARD))),
            "campaign" => self.skills.iter().find(|s| s.number == skill_number::CAMPAIGN).or_else(|| self.skills.iter().find(|s| s.crop_index == Some(skill_crop::CAMPAIGN))),
            _ => None,
        };
        legacy_match
            .or_else(|| self.skills.iter().find(|s| s.crop_index.is_some()))
            .or_else(|| self.skills.first())
    }

    /// Short human-readable summary for the Preferences status bar.
    #[must_use]
    pub fn summary_text(&self) -> String {
        format!(
            "{} songs, {} stages, {} frames, {} nameplates, {} trophies, {} characters",
            self.music.len(),
            self.stages.len(),
            self.frames.len(),
            self.nameplates.len(),
            self.trophies.len(),
            self.characters.len(),
        )
    }

    #[must_use]
    pub fn find_stage_by_number_id(&self, number: u32) -> Option<&StageEntry> {
        self.stages.iter().find(|s| s.number == number)
    }
}

fn parallel_parse<T: Send>(
    items: &[(usize, PathBuf)],
    threads: usize,
    parse: impl Fn(&Path) -> Option<(u32, T)> + Sync,
) -> Vec<(usize, u32, T)> {
    if items.len() <= 32 || threads <= 1 {
        return items
            .iter()
            .filter_map(|(pi, p)| parse(p).map(|(n, e)| (*pi, n, e)))
            .collect();
    }
    let chunk_size = items.len().div_ceil(threads);
    let mut merged = Vec::with_capacity(items.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = items
            .chunks(chunk_size)
            .map(|chunk| {
                let parse = &parse;
                scope.spawn(move || {
                    let mut local = Vec::with_capacity(chunk.len());
                    for (pi, p) in chunk {
                        if let Some((n, e)) = parse(p) {
                            local.push((*pi, n, e));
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
}

fn scan_stages(pack: &Path, out: &mut BTreeMap<u32, StageEntry>) {
    let Some(directory) = pack_subdir(pack, "stage") else { return };
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let xml_path = item_directory.join("Stage.xml");
        let Some(xml) = read_xml_prefix(&xml_path, xml_prefix::STAGE) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(base_file) = extract_nested_tag(&xml, "baseFile", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let stage_afb = item_directory.join(base_file);
        if !stage_afb.is_file() {
            continue;
        }
        let notefield_afb = extract_nested_tag(&xml, "notesFieldFile", "path")
            .filter(|s| !s.is_empty())
            .map(|p| item_directory.join(p))
            .filter(|p| p.is_file());
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let line_color = extract_nested_tag(&xml, "notesFieldLine", "str")
            .unwrap_or("White")
            .to_owned();
        out.insert(
            number,
            StageEntry { id: id.to_owned(), number, name, line_color, stage_afb, notefield_afb },
        );
    }
}

fn parse_image_dir(item_directory: &Path, xml_file: &str) -> Option<ImageEntry> {
    let xml = read_xml_prefix(&item_directory.join(xml_file), xml_prefix::IMAGE_ITEM)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|s| !s.is_empty())?;
    let image_relative = extract_nested_tag(&xml, "image", "path").filter(|s| !s.is_empty())?;
    let image_path = item_directory.join(image_relative);
    if !image_path.is_file() {
        return None;
    }
    let number = extract_nested_tag(&xml, "name", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
    Some(ImageEntry { id: id.to_owned(), number, name, image_path })
}

fn scan_images(pack: &Path, subdir: &str, xml_file: &str, out: &mut BTreeMap<u32, ImageEntry>) {
    let Some(directory) = pack_subdir(pack, subdir) else { return };
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        if let Some(image) = parse_image_dir(&item_directory, xml_file) {
            out.insert(image.number, image);
        }
    }
}

fn parse_trophy_dir(item_directory: &Path) -> Option<TrophyEntry> {
    let xml = read_xml_prefix(&item_directory.join("Trophy.xml"), xml_prefix::TROPHY)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|s| !s.is_empty())?;
    let number = extract_nested_tag(&xml, "name", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
    let rare_type = extract_tag(&xml, "rareType")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    let image_path = extract_nested_tag(&xml, "image", "path")
        .filter(|s| !s.is_empty())
        .map(|relative| item_directory.join(relative))
        .filter(|p| p.is_file());
    Some(TrophyEntry { id: id.to_owned(), number, name, rare_type, image_path })
}

fn parse_character_dir(item_directory: &Path) -> Option<CharacterEntry> {
    let xml = read_xml_prefix(&item_directory.join("Chara.xml"), xml_prefix::CHARACTER)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|s| !s.is_empty())?;
    let number = extract_nested_tag(&xml, "name", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
    let dds_image_id = extract_nested_tag(&xml, "defaultImages", "id")
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(-1);
    if dds_image_id < 0 {
        return None;
    }
    Some(CharacterEntry { id: id.to_owned(), number, name, dds_image_id })
}

fn scan_movies(pack: &Path, out: &mut BTreeMap<u32, MovieEntry>) {
    let Some(directory) = pack_subdir(pack, "movie") else { return };
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_directory.join("Movie.xml"), xml_prefix::MOVIE) else { continue };
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(usm_relative) = extract_nested_tag(&xml, "usmFile", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let usm_path = item_directory.join(usm_relative);
        if !usm_path.is_file() {
            continue;
        }
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        out.insert(number, MovieEntry { id: id.to_owned(), number, name, usm_path });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::installation::resolve_chunithm_roots;

    #[test]
    fn scans_real_chunithm_skills_and_maps_legacy_ids() {
        let Some(folder) = crate::test_support::game_folder() else { return };
        let roots = resolve_chunithm_roots(&folder).expect("a CHUNITHM folder");
        let catalog = ChunithmCatalog::scan(&roots);
        assert!(catalog.skills.len() >= 10, "expected real skills from A000/skill, got {}", catalog.skills.len());
        assert_eq!(catalog.skills[0].id, "skill000000");
        assert_eq!(catalog.skills[0].crop_index, None);

        let hard = catalog.find_skill("skill104003").expect("skill104003 present");
        assert_eq!(hard.name, "【HARD】オーバージャッジ");
        assert_eq!(hard.crop_index, Some(6));
        assert_eq!(hard.skill_version, 5);
        assert!(hard.use_limit);
        assert_eq!(hard.use_number, 10);
        assert!(hard.detail_text.contains("$c[0000FFFF]"));
        assert!(hard.detail_text.contains("$n"));

        assert_eq!(catalog.find_skill("hard").map(|s| s.id.as_str()), Some("skill104003"));
        assert_eq!(catalog.find_skill("unlimited").map(|s| s.id.as_str()), Some("skill100010"));
        assert_eq!(catalog.find_skill("none").map(|s| s.id.as_str()), Some("skill000000"));
        assert!(
            !catalog.skills.iter().any(|s| s.id == "skill200001"),
            "internal Linked VERSE skills must be filtered out"
        );
    }
}
