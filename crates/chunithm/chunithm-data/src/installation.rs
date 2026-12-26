//! The layout of a CHUNITHM installation: its data folder and its option packs.

use std::path::{Path, PathBuf};

use crate::xml::{extract_nested_tag, read_xml_prefix};
/// Bytes read from the start of a `DDSImage.xml`.
const DDS_IMAGE_XML_PREFIX_BYTES: usize = 1024;

/// Resolved filesystem roots for a CHUNITHM installation.
#[derive(Debug, Clone)]
pub struct ChunithmRoots {
    /// Path to `App/data` (containing `surfboard/`, `svo/`, `dds/`, `acroarts/`).
    pub data_directory: PathBuf,
    /// Ordered list of option packs (`App/data/A000`, `options/A001`, ...), ascending so later
    /// packs override earlier packs by numeric ID.
    pub packs: Vec<PathBuf>,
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

    let mut packs: Vec<(String, PathBuf)> = Vec::new();
    let collect_a_directories = |parent: &Path, out: &mut Vec<(String, PathBuf)>| {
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
                out.push((name, path));
            }
        }
    };

    // Base packs inside `App/data/A*` (e.g. `A000`).
    collect_a_directories(&data_directory, &mut packs);

    // Sibling `options/A*` folders at `<root>/options`, `<root>/App/options`, or `<data>/options`.
    let mut option_parents = vec![data_directory.join("options")];
    if let Some(app_directory) = data_directory.parent() {
        option_parents.push(app_directory.join("options"));
        if let Some(root_directory) = app_directory.parent() {
            option_parents.push(root_directory.join("options"));
        }
    }
    for parent in option_parents {
        collect_a_directories(&parent, &mut packs);
    }

    packs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    packs.dedup_by(|a, b| a.1 == b.1);

    Some(ChunithmRoots {
        data_directory,
        packs: packs.into_iter().map(|(_, p)| p).collect(),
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
