//! An open Next-SEKAI level with its resolved scene and undo history.

// Rust guideline compliant 2026-10-09

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use margrete_sekai::chart::{Chart, NextSekai};
use margrete_sekai::scene::Scene;
use margrete_sonolus::package::Package;

/// Undo steps kept; older ones are dropped.
const UNDO_LIMIT: usize = 256;

/// Largest decompressed level read from a gzip file.
const GZIP_LIMIT: u64 = 512 * 1024 * 1024;

/// How the level file is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Format {
    /// Plain JSON text.
    Json,
    /// Gzip-compressed JSON, as Sonolus servers ship `LevelData`.
    Gzip,
}

/// A level being edited.
#[derive(Debug)]
pub(crate) struct Document {
    chart: Chart,
    scene: Rc<Scene>,
    path: Option<PathBuf>,
    format: Format,
    undo: Vec<Chart>,
    redo: Vec<Chart>,
    dirty: bool,
}

impl Document {
    /// A new level with the engine's starting entities.
    pub(crate) fn new() -> Self {
        Self::from_chart(Chart::new(), None)
    }

    /// Reads the level at `path`.
    ///
    /// # Errors
    ///
    /// Returns a message for an unreadable file or text that is not level data.
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        let not_level = |e: &dyn std::fmt::Display| format!("{} is not a level: {e}", path.display());
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("scp")) || bytes.starts_with(b"PK\x03\x04") {
            let level_bytes = extract_scp_level_data(&bytes)
                .ok_or_else(|| format!("{} contains no Sonolus level data", path.display()))?;
            if level_bytes.starts_with(&[0x1f, 0x8b]) {
                let package = Package::<NextSekai>::read(level_bytes, GZIP_LIMIT).map_err(|e| not_level(&e))?;
                return Ok(Self::from_chart(package.level().clone(), None));
            }
            let text = String::from_utf8(level_bytes).map_err(|e| not_level(&e))?;
            let chart = Chart::parse(&text).map_err(|e| not_level(&e))?;
            return Ok(Self::from_chart(chart, None));
        }
        if bytes.starts_with(&[0x1f, 0x8b]) {
            let package = Package::<NextSekai>::read(bytes, GZIP_LIMIT).map_err(|e| not_level(&e))?;
            let mut doc = Self::from_chart(package.level().clone(), Some(path.to_owned()));
            doc.format = Format::Gzip;
            return Ok(doc);
        }
        let text = String::from_utf8(bytes).map_err(|e| not_level(&e))?;
        if (path.extension().is_some_and(|e| e.eq_ignore_ascii_case("usc"))
            || text.trim_start().contains("\"usc\""))
            && let Ok(chart) = parse_usc_to_sekai(&text)
        {
            return Ok(Self::from_chart(chart, None));
        }
        let chart = Chart::parse(&text).map_err(|e| not_level(&e))?;
        Ok(Self::from_chart(chart, Some(path.to_owned())))
    }

    fn from_chart(chart: Chart, path: Option<PathBuf>) -> Self {
        let scene = Rc::new(Scene::new(&chart));
        Self { chart, scene, path, format: Format::Json, undo: Vec::new(), redo: Vec::new(), dirty: false }
    }

    /// Writes the level to `path`, regenerating derived entities, and makes it the document's path.
    ///
    /// # Errors
    ///
    /// Returns the write error.
    pub(crate) fn save_to(&mut self, path: &Path) -> std::io::Result<()> {
        let text = self.chart.save();
        // A gzip level stays gzip only under its own name; a new name ending in .json is plain.
        let gzip = self.format == Format::Gzip && !super::has_json_extension(path);
        if gzip {
            let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(text.as_bytes())?;
            std::fs::write(path, encoder.finish()?)?;
        } else {
            std::fs::write(path, text)?;
            self.format = Format::Json;
        }
        // Saving regenerates connectors and hidden ticks, which moves entity indices.
        self.scene = Rc::new(Scene::new(&self.chart));
        self.path = Some(path.to_owned());
        self.dirty = false;
        Ok(())
    }

    /// The level.
    pub(crate) const fn chart(&self) -> &Chart {
        &self.chart
    }

    /// The level resolved for drawing.
    pub(crate) const fn scene(&self) -> &Rc<Scene> {
        &self.scene
    }

    /// Where the level was read from or last saved to.
    pub(crate) fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Whether there are changes since the last save.
    pub(crate) const fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// The file name, or "Untitled".
    pub(crate) fn title(&self) -> String {
        self.path
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(|| "Untitled".to_owned(), |n| n.to_string_lossy().into_owned())
    }

    /// Applies `change` as one undoable step and re-resolves the scene.
    pub(crate) fn edit<R>(&mut self, change: impl FnOnce(&mut Chart) -> R) -> R {
        self.undo.push(self.chart.clone());
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        let result = change(&mut self.chart);
        self.refresh();
        result
    }

    /// Applies `change` as part of the last undoable step, as a drag does after its first move.
    pub(crate) fn amend(&mut self, change: impl FnOnce(&mut Chart)) {
        change(&mut self.chart);
        self.refresh();
    }

    /// Whether there is a step to undo.
    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Whether there is an undone step to redo.
    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Steps back; returns whether there was a step.
    pub(crate) fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo.push(std::mem::replace(&mut self.chart, previous));
        self.refresh();
        true
    }

    /// Steps forward again; returns whether there was a step.
    pub(crate) fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.chart, next));
        self.refresh();
        true
    }

    fn refresh(&mut self) {
        self.scene = Rc::new(Scene::new(&self.chart));
        self.dirty = true;
    }
}

/// Extracts the first Sonolus level data entry (`sonolus/levels/*/data` or `LevelData`) from a
/// `.scp` (Sonolus Collection Package ZIP) archive using `flate2`. Supports both local file
/// headers and Central Directory (`PK\x01\x02`) records for streaming-created ZIPs.
fn extract_scp_level_data(zip: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read as _;

    let decode_entry = |method: u16, raw: &[u8]| -> Option<Vec<u8>> {
        match method {
            0 => Some(raw.to_vec()),
            8 => {
                let mut out = Vec::new();
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut out).ok().map(|_| out)
            }
            _ => None,
        }
    };

    let is_level_name = |name: &str| {
        let lower = name.to_ascii_lowercase();
        (lower.contains("/levels/") && lower.ends_with("/data"))
            || lower.ends_with("leveldata")
            || std::path::Path::new(&lower)
                .extension()
                .is_some_and(|e| e == "json" || e == "gz")
    };

    // Prefer Central Directory (`PK\x01\x02`) so streaming ZIPs with data descriptors work too.
    let mut fallback: Option<Vec<u8>> = None;
    let mut i = 0usize;
    while i + 46 <= zip.len() {
        if &zip[i..i + 4] == b"PK\x01\x02" {
            let method = u16::from_le_bytes([zip[i + 10], zip[i + 11]]);
            let comp_sz = u32::from_le_bytes([zip[i + 20], zip[i + 21], zip[i + 22], zip[i + 23]]) as usize;
            let name_len = u16::from_le_bytes([zip[i + 28], zip[i + 29]]) as usize;
            let extra_len = u16::from_le_bytes([zip[i + 30], zip[i + 31]]) as usize;
            let comment_len = u16::from_le_bytes([zip[i + 32], zip[i + 33]]) as usize;
            let local_off = u32::from_le_bytes([zip[i + 42], zip[i + 43], zip[i + 44], zip[i + 45]]) as usize;
            let next = i + 46 + name_len + extra_len + comment_len;
            if next > zip.len() {
                break;
            }
            let name = std::str::from_utf8(&zip[i + 46..i + 46 + name_len]).unwrap_or("");
            if is_level_name(name) && local_off + 30 <= zip.len() && &zip[local_off..local_off + 4] == b"PK\x03\x04" {
                let l_name_len = u16::from_le_bytes([zip[local_off + 26], zip[local_off + 27]]) as usize;
                let l_extra_len = u16::from_le_bytes([zip[local_off + 28], zip[local_off + 29]]) as usize;
                if let Some(data_start) = (local_off + 30).checked_add(l_name_len).and_then(|v| v.checked_add(l_extra_len))
                    && let Some(data_end) = data_start.checked_add(comp_sz)
                    && data_end <= zip.len()
                    && let Some(buf) = decode_entry(method, &zip[data_start..data_end])
                {
                    if name.contains("/levels/") && name.ends_with("/data") {
                        return Some(buf);
                    }
                    if fallback.is_none() {
                        fallback = Some(buf);
                    }
                }
            }
            i = next;
        } else {
            i += 1;
        }
    }
    if fallback.is_some() {
        return fallback;
    }

    // Fallback: sequential local file headers (`PK\x03\x04`) when no Central Directory is present.
    let mut pos = 0usize;
    while pos + 30 <= zip.len() && &zip[pos..pos + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes([zip[pos + 8], zip[pos + 9]]);
        let comp_sz = u32::from_le_bytes([zip[pos + 18], zip[pos + 19], zip[pos + 20], zip[pos + 21]]) as usize;
        let name_len = u16::from_le_bytes([zip[pos + 26], zip[pos + 27]]) as usize;
        let extra_len = u16::from_le_bytes([zip[pos + 28], zip[pos + 29]]) as usize;
        let name_start = pos + 30;
        let data_start = name_start.checked_add(name_len)?.checked_add(extra_len)?;
        let data_end = data_start.checked_add(comp_sz)?;
        if data_end > zip.len() {
            break;
        }
        let name = std::str::from_utf8(&zip[name_start..name_start + name_len]).unwrap_or("");
        if is_level_name(name)
            && let Some(buf) = decode_entry(method, &zip[data_start..data_end])
        {
            if name.contains("/levels/") && name.ends_with("/data") {
                return Some(buf);
            }
            if fallback.is_none() {
                fallback = Some(buf);
            }
        }
        pos = data_end;
    }
    fallback
}

/// Converts a Universal Sekai Chart (`.usc`) JSON document into a Next-SEKAI Sonolus [`Chart`].
fn parse_usc_to_sekai(text: &str) -> Result<Chart, String> {
    use margrete_sekai::doc::Value;
    use margrete_sonolus::chart::Entity;

    let root = Value::parse(text).map_err(|e| e.to_string())?;
    let usc = root
        .as_object()
        .and_then(|o| o.get("usc"))
        .and_then(Value::as_object)
        .ok_or_else(|| "missing \"usc\" root object".to_owned())?;
    let objects = usc
        .get("objects")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing \"objects\" array".to_owned())?;

    let mut chart = Chart::new();
    let entities = chart.entities_mut();

    for obj in objects {
        let Some(map) = obj.as_object() else { continue };
        let kind = map.get("type").and_then(Value::as_str).unwrap_or_default();
        match kind.as_ref() {
            "bpm" => {
                if let (Some(beat), Some(bpm)) = (
                    map.get("beat").and_then(Value::as_f64),
                    map.get("bpm").and_then(Value::as_f64),
                ) {
                    let mut e = Entity::new("#BPM_CHANGE");
                    e.set_num("#BEAT", beat);
                    e.set_num("#BPM", bpm);
                    entities.push(e);
                }
            }
            "single" => {
                let beat = map.get("beat").and_then(Value::as_f64).unwrap_or(0.0);
                let lane = map.get("lane").and_then(Value::as_f64).unwrap_or(0.0);
                let size = map.get("size").and_then(Value::as_f64).unwrap_or(1.0);
                let critical = matches!(map.get("critical"), Some(Value::Bool(true)));
                let trace = matches!(map.get("trace"), Some(Value::Bool(true)));
                let dir = map.get("direction").and_then(Value::as_str).unwrap_or_default();
                let arch = match (critical, trace, dir.as_ref()) {
                    (true, true, _) => "CriticalTraceNote",
                    (false, true, _) => "NormalTraceNote",
                    (true, false, "up" | "left" | "right") => "CriticalFlickNote",
                    (false, false, "up" | "left" | "right") => "NormalFlickNote",
                    (true, false, _) => "CriticalTapNote",
                    (false, false, _) => "NormalTapNote",
                };
                let mut e = Entity::new(arch);
                e.set_num("#BEAT", beat);
                e.set_num("lane", lane);
                e.set_num("size", size);
                if matches!(dir.as_ref(), "left" | "right") {
                    e.set_num("direction", if dir.as_ref() == "left" { -1.0 } else { 1.0 });
                }
                entities.push(e);
            }
            "damage" => {
                let beat = map.get("beat").and_then(Value::as_f64).unwrap_or(0.0);
                let lane = map.get("lane").and_then(Value::as_f64).unwrap_or(0.0);
                let size = map.get("size").and_then(Value::as_f64).unwrap_or(1.0);
                let mut e = Entity::new("DamageNote");
                e.set_num("#BEAT", beat);
                e.set_num("lane", lane);
                e.set_num("size", size);
                entities.push(e);
            }
            "slide" => {
                let critical = matches!(map.get("critical"), Some(Value::Bool(true)));
                if let Some(conns) = map.get("connections").and_then(Value::as_array) {
                    for conn in conns {
                        let Some(c) = conn.as_object() else { continue };
                        let ctype = c.get("type").and_then(Value::as_str).unwrap_or_default();
                        let beat = c.get("beat").and_then(Value::as_f64).unwrap_or(0.0);
                        let lane = c.get("lane").and_then(Value::as_f64).unwrap_or(0.0);
                        let size = c.get("size").and_then(Value::as_f64).unwrap_or(1.0);
                        let arch = match (ctype.as_ref(), critical) {
                            ("start", true) => "CriticalSlideStartNote",
                            ("start", false) => "NormalSlideStartNote",
                            ("end", true) => "CriticalSlideEndNote",
                            ("end", false) => "NormalSlideEndNote",
                            ("tick", true) => "CriticalSlideTickNote",
                            _ => "NormalSlideTickNote",
                        };
                        let mut e = Entity::new(arch);
                        e.set_num("#BEAT", beat);
                        e.set_num("lane", lane);
                        e.set_num("size", size);
                        entities.push(e);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(chart)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_usc_json_gz_and_scp_formats() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/test_sekai_import_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);

        // 1. Project SEKAI `.usc`
        let usc_path = dir.join("sample.usc");
        let usc_json = r#"{
            "usc": {
                "offset": 0.0,
                "objects": [
                    {"type": "bpm", "beat": 0.0, "bpm": 180.0},
                    {"type": "single", "beat": 1.0, "lane": 0.0, "size": 2.0, "critical": false, "trace": false},
                    {"type": "single", "beat": 2.0, "lane": -2.0, "size": 1.0, "critical": true, "direction": "up"},
                    {"type": "slide", "critical": false, "connections": [
                        {"type": "start", "beat": 3.0, "lane": 1.0, "size": 1.0},
                        {"type": "end", "beat": 4.0, "lane": 2.0, "size": 1.0}
                    ]}
                ]
            }
        }"#;
        std::fs::write(&usc_path, usc_json).unwrap();
        let doc = Document::open(&usc_path).expect("parse .usc");
        assert!(doc.chart().entities().len() >= 5);
        assert_ne!(doc.scene().notes.len(), 0, ".usc scene must contain playable notes");

        // 2. Sonolus `.json` & `.gz`
        let json_path = dir.join("level.json");
        let mut base_doc = doc;
        base_doc.save_to(&json_path).unwrap();
        let json_doc = Document::open(&json_path).expect("open .json");
        assert_ne!(json_doc.scene().notes.len(), 0, ".json scene must contain playable notes");

        let gz_path = dir.join("LevelData.gz");
        let raw_json = std::fs::read(&json_path).unwrap();
        let mut gz_enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz_enc.write_all(&raw_json).unwrap();
        let gz_bytes = gz_enc.finish().unwrap();
        std::fs::write(&gz_path, &gz_bytes).unwrap();
        let gz_doc = Document::open(&gz_path).expect("open .gz");
        assert_ne!(gz_doc.scene().notes.len(), 0, ".gz scene must contain playable notes");

        // 3. Sonolus `.scp` ZIP package containing `sonolus/levels/demo/data` (gzipped LevelData)
        let entry_name = b"sonolus/levels/demo/data";
        let mut zip = Vec::new();
        zip.extend_from_slice(b"PK\x03\x04");
        zip.extend_from_slice(&20u16.to_le_bytes()); // version
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&0u16.to_le_bytes()); // method = store
        zip.extend_from_slice(&0u32.to_le_bytes()); // time/date
        zip.extend_from_slice(&0u32.to_le_bytes()); // crc
        zip.extend_from_slice(&(gz_bytes.len() as u32).to_le_bytes()); // comp_sz
        zip.extend_from_slice(&(gz_bytes.len() as u32).to_le_bytes()); // uncomp_sz
        zip.extend_from_slice(&(entry_name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // extra len
        zip.extend_from_slice(entry_name);
        zip.extend_from_slice(&gz_bytes);
        let scp_path = dir.join("pack.scp");
        std::fs::write(&scp_path, &zip).unwrap();
        let scp_doc = Document::open(&scp_path).expect("open .scp");
        assert_ne!(scp_doc.scene().notes.len(), 0, ".scp scene must contain playable notes");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
