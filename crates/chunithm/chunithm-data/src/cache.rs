//! Persistent binary disk cache for scanned CHUNITHM folder metadata.
//!
//! Scanning 14,000+ XML directories across `A000` and `options/A*` takes over 100 ms on a warm
//! page cache and multiple seconds on a cold disk. Caching the merged catalog in a single compact
//! binary file under `$XDG_CACHE_HOME/lumina/` reduces repeat launches to ~1–2 ms while
//! automatically invalidating whenever any pack or category directory changes.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chunithm_fumen::model::Difficulty;

use crate::catalog::{CharacterEntry, ChunithmCatalog, ImageEntry, MovieEntry, StageEntry, TrophyEntry};
use crate::installation::{ChunithmRoots, pack_subdir};
use crate::music::{FumenEntry, MusicEntry};
use crate::skills::{SkillDeathPenaltyRule, SkillEntry, SkillGaugeAssistRule, SkillRules};

const CATALOG_CACHE_MAGIC: &[u8; 8] = b"LCHUCAT1";

const CATALOG_SUBDIRS: [&str; 10] = [
    "stage",
    "frame",
    "namePlate",
    "ddsFieldWall",
    "trophy",
    "chara",
    "skill",
    "skill/SkillSort.xml",
    "music",
    "movie",
];

/// Returns Lumina's persistent cache directory (e.g. `~/.cache/lumina`).
#[must_use]
pub fn cache_directory() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CACHE_HOME").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir).join("lumina"));
    }
    if let Some(home) = std::env::var_os("HOME").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(home).join(".cache").join("lumina"));
    }
    if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(local_app_data).join("Lumina").join("cache"));
    }
    None
}

/// Stable 64-bit FNV-1a hash of the CHUNITHM installation roots for cache filenames.
#[must_use]
pub fn hash_roots(roots: &ChunithmRoots) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(PRIME);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(PRIME);
    };
    feed(roots.data_directory.to_string_lossy().as_bytes());
    for pack in &roots.packs {
        feed(pack.to_string_lossy().as_bytes());
    }
    hash
}

/// Computes a fast filesystem fingerprint for `roots` over the given pack-relative entries.
#[must_use]
pub fn compute_fingerprint(roots: &ChunithmRoots, pack_subpaths: &[&str]) -> Vec<u8> {
    let mut out = BinaryWriter::with_capacity(512);
    out.write_path(&roots.data_directory);
    out.write_u32(roots.packs.len() as u32);
    for pack in &roots.packs {
        out.write_path(pack);
        for &sub in pack_subpaths {
            let p = if sub.contains('/') {
                pack.join(sub)
            } else {
                pack_subdir(pack, sub).unwrap_or_else(|| pack.join(sub))
            };
            match fs::metadata(&p) {
                Ok(meta) => {
                    out.write_u8(1);
                    let (secs, nanos) = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map_or((0, 0), |d| (d.as_secs(), d.subsec_nanos()));
                    out.write_u64(secs);
                    out.write_u32(nanos);
                    out.write_u64(meta.len());
                }
                Err(_) => out.write_u8(0),
            }
        }
    }
    out.into_bytes()
}

/// Atomically writes `bytes` to `path` via a sibling temporary file + rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) {
    let Some(parent) = path.parent() else { return };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    if fs::write(&tmp, bytes).is_ok() {
        if fs::rename(&tmp, path).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

/// Compact little-endian binary writer used by the catalog and avatar caches.
#[derive(Debug)]
pub struct BinaryWriter {
    buf: Vec<u8>,
}

impl BinaryWriter {
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self { buf: Vec::with_capacity(capacity) }
    }

    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn write_raw(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.buf.push(u8::from(v));
    }

    pub fn write_u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_f64(&mut self, v: f64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.write_u32(bytes.len() as u32);
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_str(&mut self, s: &str) {
        self.write_bytes(s.as_bytes());
    }

    pub fn write_path(&mut self, p: &Path) {
        self.write_str(&p.to_string_lossy());
    }

    pub fn write_opt_path(&mut self, p: Option<&PathBuf>) {
        match p {
            Some(path) => {
                self.write_u8(1);
                self.write_path(path);
            }
            None => self.write_u8(0),
        }
    }
}

/// Compact little-endian binary reader used by the catalog and avatar caches.
#[derive(Debug)]
pub struct BinaryReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BinaryReader<'a> {
    #[must_use]
    pub const fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    #[must_use]
    pub fn read_raw(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(len)?;
        if end > self.data.len() {
            return None;
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Some(slice)
    }

    #[must_use]
    pub fn read_u8(&mut self) -> Option<u8> {
        self.read_raw(1).map(|b| b[0])
    }

    #[must_use]
    pub fn read_bool(&mut self) -> Option<bool> {
        match self.read_u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    #[must_use]
    pub fn read_u32(&mut self) -> Option<u32> {
        let b = self.read_raw(4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    #[must_use]
    pub fn read_i32(&mut self) -> Option<i32> {
        let b = self.read_raw(4)?;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    #[must_use]
    pub fn read_u64(&mut self) -> Option<u64> {
        let b = self.read_raw(8)?;
        Some(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    #[must_use]
    pub fn read_f64(&mut self) -> Option<f64> {
        let b = self.read_raw(8)?;
        Some(f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    }

    #[must_use]
    pub fn read_bytes(&mut self) -> Option<&'a [u8]> {
        let len = self.read_u32()? as usize;
        self.read_raw(len)
    }

    #[must_use]
    pub fn read_string(&mut self) -> Option<String> {
        let bytes = self.read_bytes()?;
        std::str::from_utf8(bytes).ok().map(str::to_owned)
    }

    #[must_use]
    pub fn read_path(&mut self) -> Option<PathBuf> {
        self.read_string().map(PathBuf::from)
    }

    #[must_use]
    pub fn read_opt_path(&mut self) -> Option<Option<PathBuf>> {
        match self.read_u8()? {
            0 => Some(None),
            1 => self.read_path().map(Some),
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_eof(&self) -> bool {
        self.pos == self.data.len()
    }
}

fn catalog_cache_path(roots: &ChunithmRoots) -> Option<PathBuf> {
    let dir = cache_directory()?;
    Some(dir.join(format!("chunithm_catalog_v1_{:016x}.bin", hash_roots(roots))))
}

const fn difficulty_to_u8(d: Difficulty) -> u8 {
    match d {
        Difficulty::Basic => 0,
        Difficulty::Advanced => 1,
        Difficulty::Expert => 2,
        Difficulty::Master => 3,
        Difficulty::WorldsEnd => 4,
        Difficulty::Ultima => 5,
    }
}

const fn difficulty_from_u8(v: u8) -> Option<Difficulty> {
    match v {
        0 => Some(Difficulty::Basic),
        1 => Some(Difficulty::Advanced),
        2 => Some(Difficulty::Expert),
        3 => Some(Difficulty::Master),
        4 => Some(Difficulty::WorldsEnd),
        5 => Some(Difficulty::Ultima),
        _ => None,
    }
}

fn write_images(w: &mut BinaryWriter, items: &[ImageEntry]) {
    w.write_u32(items.len() as u32);
    for item in items {
        w.write_str(&item.id);
        w.write_u32(item.number);
        w.write_str(&item.name);
        w.write_path(&item.image_path);
    }
}

fn read_images(r: &mut BinaryReader<'_>) -> Option<Vec<ImageEntry>> {
    let count = r.read_u32()? as usize;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(ImageEntry {
            id: r.read_string()?,
            number: r.read_u32()?,
            name: r.read_string()?,
            image_path: r.read_path()?,
        });
    }
    Some(items)
}

/// Attempts to load a valid cached [`ChunithmCatalog`] matching `roots`'s current fingerprint.
#[must_use]
pub(crate) fn load_catalog_cache(roots: &ChunithmRoots) -> Option<ChunithmCatalog> {
    let path = catalog_cache_path(roots)?;
    let bytes = fs::read(&path).ok()?;
    let expected_fp = compute_fingerprint(roots, &CATALOG_SUBDIRS);
    deserialize_catalog(&bytes, &expected_fp)
}

/// Saves `catalog` into the persistent binary disk cache for `roots`.
pub(crate) fn save_catalog_cache(roots: &ChunithmRoots, catalog: &ChunithmCatalog) {
    let Some(path) = catalog_cache_path(roots) else { return };
    let fp = compute_fingerprint(roots, &CATALOG_SUBDIRS);
    let bytes = serialize_catalog(catalog, &fp);
    write_atomic(&path, &bytes);
}

fn serialize_catalog(catalog: &ChunithmCatalog, fingerprint: &[u8]) -> Vec<u8> {
    let mut w = BinaryWriter::with_capacity(1024 * 1024);
    w.write_raw(CATALOG_CACHE_MAGIC);
    w.write_bytes(fingerprint);

    w.write_u32(catalog.stages.len() as u32);
    for s in &catalog.stages {
        w.write_str(&s.id);
        w.write_u32(s.number);
        w.write_str(&s.name);
        w.write_str(&s.line_color);
        w.write_path(&s.stage_afb);
        w.write_opt_path(s.notefield_afb.as_ref());
    }

    write_images(&mut w, &catalog.frames);
    write_images(&mut w, &catalog.nameplates);
    write_images(&mut w, &catalog.field_walls);

    w.write_u32(catalog.trophies.len() as u32);
    for t in &catalog.trophies {
        w.write_str(&t.id);
        w.write_u32(t.number);
        w.write_str(&t.name);
        w.write_u32(t.rare_type);
        w.write_opt_path(t.image_path.as_ref());
    }

    w.write_u32(catalog.characters.len() as u32);
    for c in &catalog.characters {
        w.write_str(&c.id);
        w.write_u32(c.number);
        w.write_str(&c.name);
        w.write_i32(c.dds_image_id);
    }

    w.write_u32(catalog.skills.len() as u32);
    for s in &catalog.skills {
        w.write_str(&s.id);
        w.write_u32(s.number);
        w.write_str(&s.name);
        match s.crop_index {
            Some(v) => {
                w.write_u8(1);
                w.write_i32(v);
            }
            None => w.write_u8(0),
        }
        w.write_i32(s.skill_version);
        w.write_bool(s.use_limit);
        w.write_u32(s.use_number);
        w.write_str(&s.detail_text);
        w.write_u32(s.rules.gauge_assists.len() as u32);
        for g in &s.rules.gauge_assists {
            w.write_u8(g.scene);
            w.write_u32(g.combo_number);
            w.write_u8(g.judge_range);
            w.write_u8(g.judge_tier);
            match g.score_condition {
                Some((min_score, exact)) => {
                    w.write_u8(1);
                    w.write_u32(min_score);
                    w.write_bool(exact);
                }
                None => w.write_u8(0),
            }
            w.write_f64(g.value_add_gauge);
            w.write_f64(g.rate_add_percent);
        }
        match s.rules.death_penalty {
            Some(dp) => {
                w.write_u8(1);
                w.write_u8(dp.min_bad_tier);
                w.write_u32(dp.max_count);
            }
            None => w.write_u8(0),
        }
        match s.rules.judge_timing {
            Some(jt) => {
                w.write_u8(1);
                w.write_u32(jt);
            }
            None => w.write_u8(0),
        }
    }

    w.write_u32(catalog.music.len() as u32);
    for m in &catalog.music {
        w.write_str(&m.id);
        w.write_u32(m.number);
        w.write_str(&m.title);
        w.write_str(&m.sort_name);
        w.write_str(&m.artist);
        w.write_str(&m.genre);
        w.write_opt_path(m.jacket_path.as_ref());
        w.write_u32(m.cue_id);
        w.write_u32(m.stage_number_id);
        w.write_str(&m.we_tag);
        w.write_u8(m.star_difficulty_type);
        w.write_u32(m.fumens.len() as u32);
        for f in &m.fumens {
            w.write_u8(difficulty_to_u8(f.difficulty));
            w.write_str(&f.level_text);
            w.write_f64(f.chart_constant);
            w.write_path(&f.c2s_path);
        }
    }

    w.write_u32(catalog.movies.len() as u32);
    for mv in &catalog.movies {
        w.write_str(&mv.id);
        w.write_u32(mv.number);
        w.write_str(&mv.name);
        w.write_path(&mv.usm_path);
    }

    w.into_bytes()
}

fn deserialize_catalog(bytes: &[u8], expected_fingerprint: &[u8]) -> Option<ChunithmCatalog> {
    let mut r = BinaryReader::new(bytes);
    if r.read_raw(CATALOG_CACHE_MAGIC.len())? != CATALOG_CACHE_MAGIC {
        return None;
    }
    if r.read_bytes()? != expected_fingerprint {
        return None;
    }

    let stage_count = r.read_u32()? as usize;
    let mut stages = Vec::with_capacity(stage_count);
    for _ in 0..stage_count {
        stages.push(StageEntry {
            id: r.read_string()?,
            number: r.read_u32()?,
            name: r.read_string()?,
            line_color: r.read_string()?,
            stage_afb: r.read_path()?,
            notefield_afb: r.read_opt_path()?,
        });
    }

    let frames = read_images(&mut r)?;
    let nameplates = read_images(&mut r)?;
    let field_walls = read_images(&mut r)?;

    let trophy_count = r.read_u32()? as usize;
    let mut trophies = Vec::with_capacity(trophy_count);
    for _ in 0..trophy_count {
        trophies.push(TrophyEntry {
            id: r.read_string()?,
            number: r.read_u32()?,
            name: r.read_string()?,
            rare_type: r.read_u32()?,
            image_path: r.read_opt_path()?,
        });
    }

    let chara_count = r.read_u32()? as usize;
    let mut characters = Vec::with_capacity(chara_count);
    for _ in 0..chara_count {
        characters.push(CharacterEntry {
            id: r.read_string()?,
            number: r.read_u32()?,
            name: r.read_string()?,
            dds_image_id: r.read_i32()?,
        });
    }

    let skill_count = r.read_u32()? as usize;
    let mut skills = Vec::with_capacity(skill_count);
    for _ in 0..skill_count {
        let id = r.read_string()?;
        let number = r.read_u32()?;
        let name = r.read_string()?;
        let crop_index = match r.read_u8()? {
            0 => None,
            1 => Some(r.read_i32()?),
            _ => return None,
        };
        let skill_version = r.read_i32()?;
        let use_limit = r.read_bool()?;
        let use_number = r.read_u32()?;
        let detail_text = r.read_string()?;
        let assist_count = r.read_u32()? as usize;
        let mut gauge_assists = Vec::with_capacity(assist_count);
        for _ in 0..assist_count {
            let scene = r.read_u8()?;
            let combo_number = r.read_u32()?;
            let judge_range = r.read_u8()?;
            let judge_tier = r.read_u8()?;
            let score_condition = match r.read_u8()? {
                0 => None,
                1 => Some((r.read_u32()?, r.read_bool()?)),
                _ => return None,
            };
            let value_add_gauge = r.read_f64()?;
            let rate_add_percent = r.read_f64()?;
            gauge_assists.push(SkillGaugeAssistRule {
                scene,
                combo_number,
                judge_range,
                judge_tier,
                score_condition,
                value_add_gauge,
                rate_add_percent,
            });
        }
        let death_penalty = match r.read_u8()? {
            0 => None,
            1 => Some(SkillDeathPenaltyRule {
                min_bad_tier: r.read_u8()?,
                max_count: r.read_u32()?,
            }),
            _ => return None,
        };
        let judge_timing = match r.read_u8()? {
            0 => None,
            1 => Some(r.read_u32()?),
            _ => return None,
        };
        skills.push(SkillEntry {
            id,
            number,
            name,
            crop_index,
            skill_version,
            use_limit,
            use_number,
            detail_text,
            rules: SkillRules { gauge_assists, death_penalty, judge_timing },
        });
    }

    let music_count = r.read_u32()? as usize;
    let mut music = Vec::with_capacity(music_count);
    for _ in 0..music_count {
        let id = r.read_string()?;
        let number = r.read_u32()?;
        let title = r.read_string()?;
        let sort_name = r.read_string()?;
        let artist = r.read_string()?;
        let genre = r.read_string()?;
        let jacket_path = r.read_opt_path()?;
        let cue_id = r.read_u32()?;
        let stage_number_id = r.read_u32()?;
        let we_tag = r.read_string()?;
        let star_difficulty_type = r.read_u8()?;
        let fumen_count = r.read_u32()? as usize;
        let mut fumens = Vec::with_capacity(fumen_count);
        for _ in 0..fumen_count {
            fumens.push(FumenEntry {
                difficulty: difficulty_from_u8(r.read_u8()?)?,
                level_text: r.read_string()?,
                chart_constant: r.read_f64()?,
                c2s_path: r.read_path()?,
            });
        }
        music.push(MusicEntry {
            id,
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
        });
    }

    let movie_count = r.read_u32()? as usize;
    let mut movies = Vec::with_capacity(movie_count);
    for _ in 0..movie_count {
        movies.push(MovieEntry {
            id: r.read_string()?,
            number: r.read_u32()?,
            name: r.read_string()?,
            usm_path: r.read_path()?,
        });
    }

    r.is_eof().then_some(ChunithmCatalog {
        stages,
        frames,
        nameplates,
        field_walls,
        trophies,
        characters,
        skills,
        music,
        movies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_catalog_binary_cache() {
        let catalog = ChunithmCatalog {
            stages: vec![StageEntry {
                id: "stage000001".into(),
                number: 1,
                name: "Test Stage".into(),
                line_color: "White".into(),
                stage_afb: PathBuf::from("/tmp/st.afb"),
                notefield_afb: Some(PathBuf::from("/tmp/nf.afb")),
            }],
            frames: vec![ImageEntry {
                id: "frame00000001".into(),
                number: 1,
                name: "Frame".into(),
                image_path: PathBuf::from("/tmp/frame.dds"),
            }],
            nameplates: Vec::new(),
            field_walls: Vec::new(),
            trophies: vec![TrophyEntry {
                id: "trophy000001".into(),
                number: 1,
                name: "Trophy".into(),
                rare_type: 5,
                image_path: None,
            }],
            characters: vec![CharacterEntry {
                id: "chara000000".into(),
                number: 0,
                name: "Chara".into(),
                dds_image_id: 42,
            }],
            skills: vec![SkillEntry {
                id: "skill100001".into(),
                number: 100_001,
                name: "Boost".into(),
                crop_index: Some(0),
                skill_version: 5,
                use_limit: true,
                use_number: 10,
                detail_text: "Gauge Boost +175%".into(),
                rules: SkillRules {
                    gauge_assists: vec![SkillGaugeAssistRule {
                        scene: 1,
                        combo_number: 0,
                        judge_range: 1,
                        judge_tier: 1,
                        score_condition: None,
                        value_add_gauge: 0.0,
                        rate_add_percent: 175.0,
                    }],
                    death_penalty: Some(SkillDeathPenaltyRule {
                        min_bad_tier: 0,
                        max_count: 10,
                    }),
                    judge_timing: None,
                },
            }],
            music: vec![MusicEntry {
                id: "music0001".into(),
                number: 1,
                title: "Song".into(),
                sort_name: "SONG".into(),
                artist: "Artist".into(),
                genre: "ORIGINAL".into(),
                jacket_path: Some(PathBuf::from("/tmp/j.dds")),
                cue_id: 1,
                stage_number_id: 1,
                we_tag: String::new(),
                star_difficulty_type: 0,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::Master,
                    level_text: "14+".into(),
                    chart_constant: 14.7,
                    c2s_path: PathBuf::from("/tmp/0001_03.c2s"),
                }],
            }],
            movies: Vec::new(),
        };
        let fp = b"fingerprint-v1";
        let bytes = serialize_catalog(&catalog, fp);
        let decoded = deserialize_catalog(&bytes, fp).expect("catalog decodes");
        assert_eq!(decoded.stages.len(), 1);
        assert_eq!(decoded.stages[0].notefield_afb, Some(PathBuf::from("/tmp/nf.afb")));
        assert_eq!(decoded.skills.len(), catalog.skills.len());
        assert_eq!(decoded.music.len(), 1);
        assert_eq!(decoded.music[0].fumens[0].difficulty, Difficulty::Master);
        assert!(deserialize_catalog(&bytes, b"different-fp").is_none());
    }
}
