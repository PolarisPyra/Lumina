//! The layout of a CHUNITHM installation: its data folder and its option packs.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::xml::{extract_nested_tag, read_xml_prefix};
/// Bytes read from the start of a `DDSImage.xml`.
const DDS_IMAGE_XML_PREFIX_BYTES: usize = 1024;

/// Resolved filesystem roots for a CHUNITHM installation.
#[derive(Debug, Clone)]
pub struct ChunithmRoots {
    /// Path to `App/data` (containing `surfboard/`, `svo/`, `dds/`, `acroarts/`).
    pub data_directory: PathBuf,
    /// Ordered list of option packs (`App/data/A000`, `option/A001`, ...), ascending so later
    /// packs override earlier packs by numeric ID.
    pub packs: Vec<PathBuf>,
}

/// Resolves a subdirectory inside a data pack, matching ASCII case-insensitively when an exact
/// path is absent (handles Windows-authored pack capitalization such as `A010/Movie` on Linux).
#[must_use]
pub fn pack_subdir(pack: &Path, name: &str) -> Option<PathBuf> {
    let exact = pack.join(name);
    if exact.is_dir() {
        return Some(exact);
    }
    let entries = std::fs::read_dir(pack).ok()?;
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
            let path = entry.path();
            if path.is_dir() {
                return Some(path);
            }
        }
    }
    None
}

/// Reads `[vfs] option=...` from `App/bin/segatools.ini` when present.
fn read_segatools_option_dir(bin_directory: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(bin_directory.join("segatools.ini")).ok()?;
    let mut in_vfs = false;
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_vfs = line[1..line.len() - 1].trim().eq_ignore_ascii_case("vfs");
            continue;
        }
        if !in_vfs {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        if !key.trim().eq_ignore_ascii_case("option") {
            continue;
        }
        let raw_value = value.trim().trim_matches('"');
        if raw_value.is_empty() {
            return None;
        }
        let normalized = raw_value.replace('\\', "/");
        let candidate = PathBuf::from(&normalized);
        let is_windows_drive = normalized.len() >= 2
            && normalized.as_bytes()[0].is_ascii_alphabetic()
            && normalized.as_bytes()[1] == b':';
        let resolved = if candidate.is_absolute() || is_windows_drive {
            candidate
        } else {
            bin_directory.join(candidate)
        };
        if resolved.is_dir() {
            return Some(resolved);
        }
    }
    None
}

/// Resolves a user-supplied folder into [`ChunithmRoots`].
///
/// Accepts the top-level game folder (`<root>`), `<root>/App`, or `<root>/App/data`.
#[must_use]
pub fn resolve_chunithm_roots(input: &Path) -> Option<ChunithmRoots> {
    let trimmed = input.to_string_lossy();
    if trimmed.trim().is_empty() {
        return None;
    }

    let candidates = [
        input.join("App/data"),
        input.join("data"),
        input.to_path_buf(),
    ];
    let data_directory = candidates
        .into_iter()
        .find(|d| d.join("surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd").is_file())?;

    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut packs: Vec<(u32, String, PathBuf)> = Vec::new();
    let mut collect_a_directories = |parent: &Path| {
        let Ok(entries) = std::fs::read_dir(parent) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.len() >= 2
                && name.starts_with('A')
                && name[1..].bytes().all(|b| b.is_ascii_digit())
            {
                let canonical = std::fs::canonicalize(&path).unwrap_or(path);
                if seen.insert(canonical.clone()) {
                    let number = name[1..].parse::<u32>().unwrap_or(u32::MAX);
                    packs.push((number, name, canonical));
                }
            }
        }
    };

    // Base packs inside `App/data/A*` (e.g. `A000`).
    collect_a_directories(&data_directory);

    // Configured `[vfs] option=...` in `App/bin/segatools.ini` plus standard `option`/`options`
    // folders at `<data>`, `<root>/App`, and `<root>`.
    let mut option_parents = Vec::with_capacity(7);
    if let Some(app_directory) = data_directory.parent()
        && let Some(configured) = read_segatools_option_dir(&app_directory.join("bin"))
    {
        option_parents.push(configured);
    }
    for dir_name in ["option", "options"] {
        option_parents.push(data_directory.join(dir_name));
        if let Some(app_directory) = data_directory.parent() {
            option_parents.push(app_directory.join(dir_name));
            if let Some(root_directory) = app_directory.parent() {
                option_parents.push(root_directory.join(dir_name));
            }
        }
    }
    for parent in option_parents {
        collect_a_directories(&parent);
    }

    packs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2)));

    Some(ChunithmRoots {
        data_directory,
        packs: packs.into_iter().map(|(_, _, p)| p).collect(),
    })
}

/// Resolves the `.awb` BGM file for `cue_id` across `roots.packs` (newest override first).
#[must_use]
pub fn resolve_cue_awb(roots: &ChunithmRoots, cue_id: u32) -> Option<PathBuf> {
    let folder = format!("cueFile{cue_id:06}");
    let exact = format!("music{cue_id:04}.awb");
    for pack in roots.packs.iter().rev() {
        let directory = pack.join("cueFile").join(&folder);
        if !directory.is_dir() {
            continue;
        }
        let candidate = directory.join(&exact);
        if candidate.is_file() {
            return Some(candidate);
        }
        if let Ok(entries) = std::fs::read_dir(&directory) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("awb")) {
                    return Some(p);
                }
            }
        }
    }
    None
}

/// Resolves `(bust_path, icon_path)` for `ddsImage{image_id:06}` across packs (newest first).
#[must_use]
pub fn resolve_dds_image_paths(roots: &ChunithmRoots, image_id: i32) -> (Option<PathBuf>, Option<PathBuf>) {
    if image_id < 0 {
        return (None, None);
    }
    let folder = format!("ddsImage{image_id:06}");
    for pack in roots.packs.iter().rev() {
        let directory = pack.join("ddsImage").join(&folder);
        let xml_path = directory.join("DDSImage.xml");
        if let Some(xml) = read_xml_prefix(&xml_path, DDS_IMAGE_XML_PREFIX_BYTES) {
            let bust = extract_nested_tag(&xml, "ddsFile1", "path")
                .filter(|s| !s.is_empty())
                .map(|r| directory.join(r))
                .filter(|p| p.is_file());
            let icon = extract_nested_tag(&xml, "ddsFile2", "path")
                .filter(|s| !s.is_empty())
                .map(|r| directory.join(r))
                .filter(|p| p.is_file());
            if bust.is_some() || icon.is_some() {
                return (bust, icon);
            }
        }
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ChunithmCatalog;

    #[test]
    fn resolves_option_options_segatools_and_case_insensitive_subdirs() {
        let base = std::env::temp_dir().join(format!("lumina_roots_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let marker = base.join("App/data/surfboard/play/musicInfo/CHU_UI_Playing_00_v10.srd");
        std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
        std::fs::write(&marker, b"").unwrap();
        std::fs::create_dir_all(base.join("App/data/A000")).unwrap();
        std::fs::create_dir_all(base.join("option/A001")).unwrap();
        std::fs::create_dir_all(base.join("options/A002")).unwrap();
        std::fs::create_dir_all(base.join("custom_opt/A010/Movie")).unwrap();
        std::fs::create_dir_all(base.join("App/bin")).unwrap();
        std::fs::write(
            base.join("App/bin/segatools.ini"),
            "[vfs]\noption=..\\..\\custom_opt\n",
        )
        .unwrap();

        let roots = resolve_chunithm_roots(&base).expect("roots resolve");
        let names: Vec<String> = roots
            .packs
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["A000", "A001", "A002", "A010"]);
        assert!(pack_subdir(&roots.packs[3], "movie").is_some());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn scans_option_packs_from_real_chunithm_folder() {
        let Some(folder) = crate::test_support::game_folder() else { return };
        let roots = resolve_chunithm_roots(&folder).expect("real CHUNITHM folder resolves");
        assert!(
            roots.packs.len() > 1,
            "expected option packs in addition to A000, found {:?}",
            roots.packs
        );
        let catalog = ChunithmCatalog::scan(&roots);
        assert!(
            catalog.music.len() >= 1780,
            "expected A000 + option/A001 songs (>= 1780), got {}",
            catalog.music.len()
        );
        let donut_hole = catalog
            .music
            .iter()
            .find(|m| m.number == 24)
            .expect("music0024 present");
        assert!(
            donut_hole
                .fumens
                .iter()
                .any(|f| f.difficulty == chunithm_fumen::model::Difficulty::Ultima),
            "option/A001 ULTIMA override for music0024 should be applied"
        );
    }
}
