//! Songs of `music/music*/Music.xml` and their charts.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::xml::{extract_nested_tag, extract_tag, parse_trailing_u32, read_xml_prefix, unescape_xml};
/// Bytes read from the start of a `Music.xml`.
const MUSIC_XML_PREFIX_BYTES: usize = 8192;
/// `levelDecimal` is in hundredths of a level.
const LEVEL_DECIMALS_PER_LEVEL: f64 = 100.0;
/// `levelDecimal` from which a level is shown with a plus.
const PLUS_LEVEL_DECIMAL: i32 = 50;
/// Most stars a WORLD'S END chart shows.
const MAXIMUM_STARS: u8 = 5;

/// `type` ID of a chart in `Music.xml`.
mod difficulty_id {
    pub(super) const BASIC: u32 = 0;
    pub(super) const ADVANCED: u32 = 1;
    pub(super) const EXPERT: u32 = 2;
    /// Also every unknown ID.
    pub(super) const MASTER: u32 = 3;
    pub(super) const ULTIMA: u32 = 4;
    pub(super) const WORLDS_END: u32 = 5;
}

/// One playable chart difficulty inside a CHUNITHM [`MusicEntry`].
#[derive(Debug, Clone)]
pub struct FumenEntry {
    pub difficulty: chunithm_charting::model::Difficulty,
    pub level_text: String,
    pub chart_constant: f64,
    pub c2s_path: PathBuf,
}

/// One discovered CHUNITHM song from `music/music*/Music.xml`.
#[derive(Debug, Clone)]
pub struct MusicEntry {
    pub id: String,
    pub number: u32,
    pub title: String,
    pub sort_name: String,
    pub artist: String,
    pub genre: String,
    pub jacket_path: Option<PathBuf>,
    pub cue_id: u32,
    pub stage_number_id: u32,
    pub we_tag: String,
    pub star_difficulty_type: u8,
    pub fumens: Vec<FumenEntry>,
}

/// Parses one CHUNITHM `music/music*/` directory's `Music.xml` into a [`MusicEntry`].
#[must_use]
pub fn parse_music_xml_directory(item_directory: &Path) -> Option<MusicEntry> {
    let xml_path = item_directory.join("Music.xml");
    let xml = read_xml_prefix(&xml_path, MUSIC_XML_PREFIX_BYTES)?;
    if extract_tag(&xml, "disableFlag") == Some("true") {
        return None;
    }
    let id = extract_tag(&xml, "dataName").filter(|s| !s.is_empty())?;
    let number = extract_nested_tag(&xml, "name", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_else(|| parse_trailing_u32(id));
    let title = unescape_xml(extract_nested_tag(&xml, "name", "str").filter(|s| !s.is_empty()).unwrap_or(id));
    let sort_name = extract_tag(&xml, "sortName").map_or_else(|| title.clone(), unescape_xml);
    let artist = unescape_xml(extract_nested_tag(&xml, "artistName", "str").unwrap_or(""));
    let genre = unescape_xml(
        extract_tag(&xml, "genreNames")
            .and_then(|g| extract_nested_tag(g, "StringID", "str"))
            .unwrap_or(""),
    );
    let jacket_path = extract_nested_tag(&xml, "jaketFile", "path")
        .filter(|s| !s.is_empty())
        .map(|relative| item_directory.join(relative))
        .filter(|p| p.is_file());
    let cue_id = extract_nested_tag(&xml, "cueFileName", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(number);
    let stage_number_id = extract_nested_tag(&xml, "stageName", "id")
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1);
    let we_tag = unescape_xml(
        extract_nested_tag(&xml, "worldsEndTagName", "str")
            .filter(|s| !s.is_empty() && *s != "Invalid")
            .unwrap_or(""),
    );
    let star_difficulty_type = extract_tag(&xml, "starDifType")
        .and_then(|s| s.parse::<u8>().ok())
        .unwrap_or(0);

    let mut fumens = Vec::new();
    if let Some(fumens_block) = extract_tag(&xml, "fumens") {
        let mut rest = fumens_block;
        while let Some(open) = rest.find("<MusicFumenData>") {
            let after = &rest[open + "<MusicFumenData>".len()..];
            let Some(close) = after.find("</MusicFumenData>") else { break };
            let block = &after[..close];
            rest = &after[close + "</MusicFumenData>".len()..];
            if extract_tag(block, "enable") != Some("true") {
                continue;
            }
            let Some(file_relative) = extract_nested_tag(block, "file", "path").filter(|s| !s.is_empty()) else {
                continue;
            };
            let c2s_path = item_directory.join(file_relative);
            if !c2s_path.is_file() {
                continue;
            }
            let difficulty_id = extract_nested_tag(block, "type", "id")
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(difficulty_id::MASTER);
            let difficulty = match difficulty_id {
                difficulty_id::BASIC => chunithm_charting::model::Difficulty::Basic,
                difficulty_id::ADVANCED => chunithm_charting::model::Difficulty::Advanced,
                difficulty_id::EXPERT => chunithm_charting::model::Difficulty::Expert,
                difficulty_id::ULTIMA => chunithm_charting::model::Difficulty::Ultima,
                difficulty_id::WORLDS_END => chunithm_charting::model::Difficulty::WorldsEnd,
                _ => chunithm_charting::model::Difficulty::Master,
            };
            let level = extract_tag(block, "level").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let level_decimal = extract_tag(block, "levelDecimal").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let chart_constant = f64::from(level) + f64::from(level_decimal) / LEVEL_DECIMALS_PER_LEVEL;
            let level_text = if difficulty == chunithm_charting::model::Difficulty::WorldsEnd {
                let stars = star_difficulty_type.saturating_add(1).div_ceil(2).clamp(1, MAXIMUM_STARS);
                stars.to_string()
            } else if level_decimal >= PLUS_LEVEL_DECIMAL {
                format!("{level}+")
            } else {
                level.to_string()
            };
            fumens.push(FumenEntry { difficulty, level_text, chart_constant, c2s_path });
        }
    }
    if fumens.is_empty() {
        return None;
    }
    Some(MusicEntry {
        id: id.to_owned(),
        number,
        title,
        sort_name,
        artist,
        genre,
        jacket_path,
        cue_id,
        stage_number_id,
        we_tag,
        star_difficulty_type,
        fumens,
    })
}

pub(crate) fn scan_music(pack: &Path, out: &mut BTreeMap<u32, MusicEntry>) {
    let directory = pack.join("music");
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    for entry in entries.flatten() {
        let item_directory = entry.path();
        if !item_directory.is_dir() {
            continue;
        }
        if let Some(music) = parse_music_xml_directory(&item_directory) {
            out.insert(music.number, music);
        }
    }
}
