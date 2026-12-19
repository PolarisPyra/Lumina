//! Margrete commands and embedded Lucide 1.94.0 icons, with the title bar's icons taken from
//! Patchwork: Phosphor's `question`, `download-simple` and `circle-notch`, and its window buttons.

// Rust guideline compliant 2026-10-09

use gpui::{AssetSource, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconName {
    AppWindow,
    AudioWaveform,
    Bookmark,
    Check,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    CircleAlert,
    CircleNotch,
    CircleQuestionMark,
    CircleX,
    ClipboardPaste,
    Copy,
    Eraser,
    ExternalLink,
    FileOutput,
    FilePlus,
    FlipHorizontal2,
    FlipVertical2,
    FolderOpen,
    Gauge,
    Ghost,
    DotsSixVertical,
    DownloadSimple,
    Info,
    LayoutDashboard,
    ListChecks,
    Minus,
    Music,
    Pencil,
    Play,
    Plus,
    Puzzle,
    Question,
    Redo2,
    RotateCw,
    Save,
    Scissors,
    ScrollText,
    Settings,
    SlidersHorizontal,
    Sparkles,
    SquareDashedMousePointer,
    Tag,
    Trash,
    TriangleAlert,
    Undo2,
    Volume2,
    VolumeX,
    WindowClose,
    WindowMaximize,
    WindowMinimize,
    WindowRestore,
    X,
    ZoomIn,
    ZoomOut,
}

impl IconName {
    pub fn path(self) -> SharedString {
        match self {
            Self::AppWindow => "icons/app-window.svg",
            Self::AudioWaveform => "icons/audio-waveform.svg",
            Self::Bookmark => "icons/bookmark.svg",
            Self::Check => "icons/check.svg",
            Self::ChevronDown => "icons/chevron-down.svg",
            Self::ChevronRight => "icons/chevron-right.svg",
            Self::ChevronUp => "icons/chevron-up.svg",
            Self::CircleAlert => "icons/circle-alert.svg",
            Self::CircleNotch => "icons/circle-notch.svg",
            Self::CircleQuestionMark => "icons/circle-question-mark.svg",
            Self::CircleX => "icons/circle-x.svg",
            Self::ClipboardPaste => "icons/clipboard-paste.svg",
            Self::Copy => "icons/copy.svg",
            Self::Eraser => "icons/eraser.svg",
            Self::ExternalLink => "icons/external-link.svg",
            Self::FileOutput => "icons/file-output.svg",
            Self::FilePlus => "icons/file-plus.svg",
            Self::FlipHorizontal2 => "icons/flip-horizontal-2.svg",
            Self::FlipVertical2 => "icons/flip-vertical-2.svg",
            Self::FolderOpen => "icons/folder-open.svg",
            Self::Gauge => "icons/gauge.svg",
            Self::Ghost => "icons/ghost.svg",
            Self::DotsSixVertical => "icons/dots-six-vertical.svg",
            Self::DownloadSimple => "icons/download-simple.svg",
            Self::Info => "icons/info.svg",
            Self::LayoutDashboard => "icons/layout-dashboard.svg",
            Self::ListChecks => "icons/list-checks.svg",
            Self::Minus => "icons/minus.svg",
            Self::Music => "icons/music.svg",
            Self::Pencil => "icons/pencil.svg",
            Self::Play => "icons/play.svg",
            Self::Plus => "icons/plus.svg",
            Self::Puzzle => "icons/puzzle.svg",
            Self::Question => "icons/question.svg",
            Self::Redo2 => "icons/redo-2.svg",
            Self::RotateCw => "icons/rotate-cw.svg",
            Self::Save => "icons/save.svg",
            Self::Scissors => "icons/scissors.svg",
            Self::ScrollText => "icons/scroll-text.svg",
            Self::Settings => "icons/settings.svg",
            Self::SlidersHorizontal => "icons/sliders-horizontal.svg",
            Self::Sparkles => "icons/sparkles.svg",
            Self::SquareDashedMousePointer => "icons/square-dashed-mouse-pointer.svg",
            Self::Tag => "icons/tag.svg",
            Self::Trash => "icons/trash.svg",
            Self::TriangleAlert => "icons/triangle-alert.svg",
            Self::Undo2 => "icons/undo-2.svg",
            Self::Volume2 => "icons/volume-2.svg",
            Self::VolumeX => "icons/volume-x.svg",
            Self::WindowClose => "icons/window-close.svg",
            Self::WindowMaximize => "icons/window-maximize.svg",
            Self::WindowMinimize => "icons/window-minimize.svg",
            Self::WindowRestore => "icons/window-restore.svg",
            Self::X => "icons/x.svg",
            Self::ZoomIn => "icons/zoom-in.svg",
            Self::ZoomOut => "icons/zoom-out.svg",
        }
        .into()
    }
}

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

#[derive(Debug, Clone, Copy, Default, RustEmbed)]
#[folder = "assets/lucide/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|file| file.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter().filter(|p| p.starts_with(path)).map(|p| p.into_owned().into()).collect())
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
