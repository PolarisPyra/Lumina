//! The numbered items of a game folder: stages, frames, nameplates, field walls, trophies,
//! characters, movies, songs and skills, with later option packs replacing earlier ones.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::installation::ChunithmRoots;
use crate::music::{MusicEntry, scan_music};
use crate::skills::{SkillEntry, default_skill_catalog, read_skill_sort_order, scan_skills, skill_crop, skill_number};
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
    /// Scans all option packs in `roots` and merges entries by numeric ID.
    #[must_use]
    pub fn scan(roots: &ChunithmRoots) -> Self {
        let mut stages: BTreeMap<u32, StageEntry> = BTreeMap::new();
        let mut frames: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut nameplates: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut field_walls: BTreeMap<u32, ImageEntry> = BTreeMap::new();
        let mut trophies: BTreeMap<u32, TrophyEntry> = BTreeMap::new();
        let mut characters: BTreeMap<u32, CharacterEntry> = BTreeMap::new();
        let mut skills_map: BTreeMap<u32, SkillEntry> = BTreeMap::new();
        let mut skill_sort_order: Vec<u32> = Vec::new();
        let mut music: BTreeMap<u32, MusicEntry> = BTreeMap::new();
        let mut movies: BTreeMap<u32, MovieEntry> = BTreeMap::new();

        for pack in &roots.packs {
            scan_stages(pack, &mut stages);
            scan_images(pack, "frame", "Frame.xml", &mut frames);
            scan_images(pack, "namePlate", "NamePlate.xml", &mut nameplates);
            scan_images(pack, "ddsFieldWall", "DDSFieldWall.xml", &mut field_walls);
            scan_trophies(pack, &mut trophies);
            scan_characters(pack, &mut characters);
            scan_skills(pack, &mut skills_map);
            if let Some(order) = read_skill_sort_order(pack) {
                skill_sort_order = order;
            }
            scan_music(pack, &mut music);
            scan_movies(pack, &mut movies);
        }

        let skills = if skills_map.is_empty() {
            default_skill_catalog()
        } else {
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

fn scan_stages(pack: &Path, out: &mut BTreeMap<u32, StageEntry>) {
    let directory = pack.join("stage");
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

fn scan_images(pack: &Path, subdir: &str, xml_file: &str, out: &mut BTreeMap<u32, ImageEntry>) {
    let directory = pack.join(subdir);
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_directory.join(xml_file), xml_prefix::IMAGE_ITEM) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let Some(image_relative) = extract_nested_tag(&xml, "image", "path").filter(|s| !s.is_empty()) else {
            continue;
        };
        let image_path = item_directory.join(image_relative);
        if !image_path.is_file() {
            continue;
        }
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        out.insert(number, ImageEntry { id: id.to_owned(), number, name, image_path });
    }
}

fn scan_trophies(pack: &Path, out: &mut BTreeMap<u32, TrophyEntry>) {
    let directory = pack.join("trophy");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_directory.join("Trophy.xml"), xml_prefix::TROPHY) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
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
        out.insert(number, TrophyEntry { id: id.to_owned(), number, name, rare_type, image_path });
    }
}

fn scan_characters(pack: &Path, out: &mut BTreeMap<u32, CharacterEntry>) {
    let directory = pack.join("chara");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        let Some(xml) = read_xml_prefix(&item_directory.join("Chara.xml"), xml_prefix::CHARACTER) else { continue };
        if extract_tag(&xml, "disableFlag") == Some("true") {
            continue;
        }
        let Some(id) = extract_tag(&xml, "dataName").filter(|s| !s.is_empty()) else { continue };
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or_else(|| parse_trailing_u32(id));
        let name = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
        let dds_image_id = extract_nested_tag(&xml, "defaultImages", "id")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(-1);
        if dds_image_id < 0 {
            continue;
        }
        out.insert(number, CharacterEntry { id: id.to_owned(), number, name, dds_image_id });
    }
}

fn scan_movies(pack: &Path, out: &mut BTreeMap<u32, MovieEntry>) {
    let directory = pack.join("movie");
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
        let root = Path::new("/home/polaris/Documents/Chunithm Mate Plus");
        let Some(roots) = resolve_chunithm_roots(root) else {
            return;
        };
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
