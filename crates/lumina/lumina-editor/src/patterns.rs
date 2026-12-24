//! Pattern library (port only): selections saved under a name and stamped back at a tick.
//!
//! A pattern is a file `NAME.mgcf` in the `patterns` folder of the preferences folder, holding
//! the `MGCF0` text Edit > Copy puts on the clipboard, with the first selected note at tick 0.
//! The chart context menu's "Save Selection as Pattern..." asks for the name with the save
//! dialog, and "Stamp Pattern" lists the files to paste one at the right-click; its
//! Mirrored check and Time ×N bullets, kept for the session, apply to every stamp.

// Rust guideline compliant 2026-10-09

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use lumina_editing::clipboard;
use chunithm_charting::model::{Chart, Note, Tick};

/// Extension of a pattern file.
pub const EXTENSION: &str = "mgcf";

/// Time scales the Stamp Pattern submenu offers, in percent.
pub const SCALES: [i32; 5] = [50, 75, 100, 150, 200];

/// The patterns folder inside the preferences folder `settings_directory`.
#[must_use]
pub fn directory(settings_directory: &Path) -> PathBuf {
    settings_directory.join("patterns")
}

/// Names of the patterns in `directory`, sorted; none when the folder is missing.
#[must_use]
pub fn list(directory: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == EXTENSION)
                .then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    names.sort_unstable_by_key(|name| name.to_lowercase());
    names
}

/// `path` with the pattern extension, as the save dialog may return it without.
#[must_use]
pub fn with_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some_and(|e| e == EXTENSION) {
        path
    } else {
        path.with_extension(EXTENSION)
    }
}

/// Reads the pattern `name` in `directory`, as clipboard text parses.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not `MGCF0` text.
pub fn load(directory: &Path, name: &str) -> io::Result<Chart> {
    let text = fs::read_to_string(directory.join(name).with_extension(EXTENSION))?;
    clipboard::parse(&text)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))
}

/// The percentage that keeps every tick, and the half of it that rounds to the nearest tick.
const WHOLE_PERCENT: i64 = 100;
const HALF_PERCENT: i64 = 50;

/// Scales every tick of `clip` by `percent` / 100 from tick 0, rounding to whole ticks.
///
/// A long note's parts keep their order, as each part is scaled the same way.
pub fn scale(clip: &mut Chart, percent: i32) {
    fn note(n: &mut Note, percent: i64) {
        n.tick = Tick(
            i32::try_from((i64::from(n.tick.0) * percent + HALF_PERCENT).div_euclid(WHOLE_PERCENT)).unwrap_or(i32::MAX),
        );
        for child in &mut n.children {
            note(child, percent);
        }
    }
    let percent = i64::from(percent);
    for n in &mut clip.notes {
        note(n, percent);
    }
    let events = &mut clip.events;
    let ticks = events
        .bpm_changes
        .iter_mut()
        .map(|e| &mut e.tick)
        .chain(events.scroll_speeds.iter_mut().map(|e| &mut e.tick))
        .chain(events.note_speeds.iter_mut().map(|e| &mut e.tick));
    for tick in ticks {
        *tick = Tick(
            i32::try_from((i64::from(tick.0) * percent + HALF_PERCENT).div_euclid(WHOLE_PERCENT)).unwrap_or(i32::MAX),
        );
    }
}

#[cfg(test)]
mod tests {
    use lumina_editing::{NotePath, Object, Selection};
    use chunithm_charting::model::{LongAttribute, NoteKind};

    use super::*;

    #[test]
    fn saved_selection_lists_loads_and_scales() {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/patterns");
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        let mut chart = Chart::new_default();
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(960), 2, 4);
        hold.children
            .push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1440), 2, 4));
        chart.notes.push(hold);
        let selection: Selection = [Object::Note(NotePath::root(0))].into_iter().collect();
        let text = clipboard::copy(&chart, &selection, None).unwrap();
        fs::write(with_extension(directory.join("Jack run")), text).unwrap();
        fs::write(directory.join("notes.txt"), "").unwrap();

        assert_eq!(list(&directory), ["Jack run"]);
        let mut clip = load(&directory, "Jack run").unwrap();
        assert_eq!(
            (clip.notes[0].tick, clip.notes[0].children[0].tick),
            (Tick(0), Tick(480))
        );
        scale(&mut clip, 50);
        assert_eq!(clip.notes[0].children[0].tick, Tick(240));
        fs::remove_dir_all(&directory).unwrap();
    }
}
