//! Phosphor icons for the common commands of the toolbars and menus.
//!
//! Margrete draws every toolbar and menu image from its own bitmaps. The port keeps those for
//! the images only Margrete has (note types, events, note colors, the attribute tool), and shows
//! [Phosphor](https://phosphoricons.com) icons for the commands every editor has: files, the
//! clipboard, undo, zoom, the tools, flips, play and help.
//!
//! The files in `assets/icons` are the `regular` weight of `@phosphor-icons/core` 2.1.1,
//! copied unchanged from the npm package's `assets/regular` folder, under the MIT license
//! (`assets/icons/Phosphor-LICENSE.txt`). To regenerate them, unpack
//! <https://registry.npmjs.org/@phosphor-icons/core/-/core-2.1.1.tgz> and copy the files
//! [`PHOSPHOR`] names.

// Rust guideline compliant 2026-10-09

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

/// Folder of the icons among the assets.
const FOLDER: &str = "icons/";

/// Builds the icon table from command ids and file names, embedding each file.
macro_rules! icons {
    ($($id:literal => $name:literal),* $(,)?) => {
        [$(($id, concat!("icons/", $name, ".svg"), include_bytes!(concat!("../assets/icons/", $name, ".svg")).as_slice())),*]
    };
}

/// Command id, asset path and SVG of each command with a Phosphor icon.
const PHOSPHOR: [(u16, &str, &[u8]); 21] = icons! {
    57600 => "file-plus",              // New
    57601 => "folder-open",            // Open
    57603 => "floppy-disk",            // Save
    32783 => "export",                 // Export
    32776 => "wrench",                 // Chart Property
    32907 => "list-checks",            // Proofread
    57643 => "arrow-arc-left",         // Undo
    57644 => "arrow-arc-right",        // Redo
    57635 => "scissors",               // Cut
    57634 => "copy",                   // Copy
    57637 => "clipboard",              // Paste
    32775 => "play",                   // Play
    32906 => "question",               // Help Index
    32790 => "pencil-simple",          // Pen
    32791 => "selection",              // Select
    32792 => "eraser",                 // Eraser
    32786 => "magnifying-glass-plus",  // Zoom In
    32787 => "magnifying-glass-minus", // Zoom Out
    32843 => "flip-horizontal",        // Flip Horizontally
    32844 => "flip-vertical",          // Flip Vertically
    33024 => "app-window",             // New window
};

/// Asset path of the Phosphor icon of the command `id`, if it has one.
pub fn phosphor(id: u16) -> Option<&'static str> {
    PHOSPHOR.iter().find(|&&(command, ..)| command == id).map(|&(_, path, _)| path)
}

/// The assets of the program: the Phosphor icons, built into it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(PHOSPHOR.iter().find(|&&(_, asset, _)| asset == path).map(|&(.., svg)| Cow::Borrowed(svg)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(if FOLDER.starts_with(path) || path.starts_with(FOLDER) {
            PHOSPHOR.iter().map(|&(_, asset, _)| asset).filter(|asset| asset.starts_with(path)).map(SharedString::from).collect()
        } else {
            Vec::new()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_loads_as_an_svg() {
        for (id, path, _) in PHOSPHOR {
            assert_eq!(phosphor(id), Some(path));
            let svg = Assets.load(path).unwrap().unwrap();
            assert!(svg.starts_with(b"<svg"), "{path}");
        }
        assert_eq!(Assets.list("icons/").unwrap().len(), PHOSPHOR.len());
    }

    #[test]
    fn note_types_keep_margrete_images() {
        // TAP (0x8019) and the attribute tool (0x8045) are Margrete's own.
        assert_eq!(phosphor(0x8019), None);
        assert_eq!(phosphor(0x8045), None);
    }
}
