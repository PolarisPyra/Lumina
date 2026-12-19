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
        if bytes.starts_with(&[0x1f, 0x8b]) {
            let package = Package::<NextSekai>::read(bytes, GZIP_LIMIT).map_err(|e| not_level(&e))?;
            let mut doc = Self::from_chart(package.level().clone(), Some(path.to_owned()));
            doc.format = Format::Gzip;
            return Ok(doc);
        }
        let text = String::from_utf8(bytes).map_err(|e| not_level(&e))?;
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
