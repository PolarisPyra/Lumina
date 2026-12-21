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
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("usc")) || text.trim_start().contains("\"usc\"") {
            if let Ok(chart) = parse_usc_to_sekai(&text) {
                return Ok(Self::from_chart(chart, None));
            }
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
/// `.scp` (Sonolus Collection Package ZIP) archive using `flate2`.
fn extract_scp_level_data(zip: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read as _;
    let mut pos = 0usize;
    let mut fallback: Option<Vec<u8>> = None;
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
        let is_level_entry = (name.contains("/levels/") && name.ends_with("/data"))
            || name.ends_with("LevelData")
            || name.ends_with(".json")
            || name.ends_with(".gz");
        if is_level_entry {
            let raw = &zip[data_start..data_end];
            let decoded = match method {
                0 => Some(raw.to_vec()),
                8 => {
                    let mut out = Vec::new();
                    flate2::read::DeflateDecoder::new(raw).read_to_end(&mut out).ok().map(|_| out)
                }
                _ => None,
            };
            if let Some(buf) = decoded {
                if name.contains("/levels/") && name.ends_with("/data") {
                    return Some(buf);
                }
                if fallback.is_none() {
                    fallback = Some(buf);
                }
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
