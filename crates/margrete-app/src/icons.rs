//! The icons of the program: Lucide, the kit's own family, at one size and stroke everywhere.
//!
//! [`command_icon`] gives the icon of a menu or toolbar command. The SVGs are the ones
//! `gpui-kit-assets` bundles (Lucide, ISC license); [`Assets`] embeds only the icons the program
//! names in [`ExtraIcons`] on top of the kit's default component icons.

// Rust guideline compliant 2026-11-28

use std::borrow::Cow;

use gpui::assets::{IconName, icon_assets};
use gpui::{AssetSource, SharedString};

icon_assets!(
    ExtraIcons,
    [
        AppWindow,
        AudioWaveform,
        Bookmark,
        BookmarkPlus,
        Check,
        ChevronDown,
        CircleAlert,
        CircleQuestionMark,
        CircleX,
        ClipboardPaste,
        Columns2,
        Copy,
        Eraser,
        FileCode,
        FileOutput,
        FilePlus,
        FlipHorizontal2,
        FlipVertical2,
        FolderOpen,
        Gauge,
        Image,
        Inbox,
        Info,
        Layers,
        ListChecks,
        ListMusic,
        Minus,
        MousePointer2,
        Music,
        Paintbrush,
        Pencil,
        Pin,
        PinOff,
        Play,
        Plus,
        Puzzle,
        Redo2,
        RotateCw,
        Save,
        Scissors,
        ScrollText,
        Search,
        Settings,
        SlidersHorizontal,
        Spline,
        SquareDashedMousePointer,
        SquarePen,
        Tag,
        Timer,
        Trash,
        TriangleAlert,
        Undo2,
        Volume2,
        VolumeX,
        WandSparkles,
        X,
        ZoomIn,
        ZoomOut,
    ]
);

/// Command id and icon of each command that has one.
const COMMAND_ICONS: [(u16, IconName); 21] = [
    (57600, IconName::FilePlus),                 // New
    (57601, IconName::FolderOpen),               // Open
    (57603, IconName::Save),                     // Save
    (32783, IconName::FileOutput),               // Export
    (32776, IconName::SlidersHorizontal),        // Chart Property
    (32907, IconName::ListChecks),               // Proofread
    (57643, IconName::Undo2),                    // Undo
    (57644, IconName::Redo2),                    // Redo
    (57635, IconName::Scissors),                 // Cut
    (57634, IconName::Copy),                     // Copy
    (57637, IconName::ClipboardPaste),           // Paste
    (32775, IconName::Play),                     // Play
    (32906, IconName::CircleQuestionMark),       // Help Index
    (32790, IconName::Pencil),                   // Pen
    (32791, IconName::SquareDashedMousePointer), // Select
    (32792, IconName::Eraser),                   // Eraser
    (32786, IconName::ZoomIn),                   // Zoom In
    (32787, IconName::ZoomOut),                  // Zoom Out
    (32843, IconName::FlipHorizontal2),          // Flip Horizontally
    (32844, IconName::FlipVertical2),            // Flip Vertically
    (33024, IconName::AppWindow),                // New window
];

/// The Lucide icon of the command `id`, if it has one.
pub fn command_icon(id: u16) -> Option<IconName> {
    COMMAND_ICONS.iter().find(|&&(command, _)| command == id).map(|&(_, icon)| icon)
}

/// The assets of the program: [`ExtraIcons`] over the kit's default component icons.
#[derive(Debug, Clone, Copy, Default)]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match ExtraIcons.load(path)? {
            Some(svg) => Ok(Some(svg)),
            None => gpui::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut all = gpui::assets::Assets.list(path)?;
        all.extend(ExtraIcons.list(path)?);
        all.sort();
        all.dedup();
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_icon_loads_as_an_svg() {
        for (id, icon) in COMMAND_ICONS {
            assert_eq!(command_icon(id), Some(icon));
            let svg = Assets.load(&icon.path()).unwrap().unwrap();
            assert!(svg.starts_with(b"<svg"), "{}", icon.path());
        }
    }

    #[test]
    fn note_types_have_no_command_icon() {
        // TAP (0x8019) and the attribute tool (0x8045) are drawn as Margrete's own glyphs.
        assert_eq!(command_icon(0x8019), None);
        assert_eq!(command_icon(0x8045), None);
    }
}
