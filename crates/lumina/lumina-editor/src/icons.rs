//! Margrete commands and embedded Phosphor Regular icons, plus the custom window chrome buttons.

// Rust guideline compliant 2026-10-09

use gpui::{AssetSource, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;
use crate::command_id;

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
    ClockCounterClockwise,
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
    MagnifyingGlass,
    Minus,
    Music,
    Pencil,
    Play,
    Plus,
    PushPin,
    Question,
    Redo2,
    RotateCw,
    Save,
    Scissors,
    ScrollText,
    Settings,
    Shuffle,
    SlidersHorizontal,
    Sparkles,
    Square,
    SquareDashedMousePointer,
    Star,
    StarFill,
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
            Self::ClockCounterClockwise => "icons/clock-counter-clockwise.svg",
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
            Self::MagnifyingGlass => "icons/magnifying-glass.svg",
            Self::Minus => "icons/minus.svg",
            Self::Music => "icons/music.svg",
            Self::Pencil => "icons/pencil.svg",
            Self::Play => "icons/play.svg",
            Self::Plus => "icons/plus.svg",
            Self::PushPin => "icons/push-pin.svg",
            Self::Question => "icons/question.svg",
            Self::Redo2 => "icons/redo-2.svg",
            Self::RotateCw => "icons/rotate-cw.svg",
            Self::Save => "icons/save.svg",
            Self::Scissors => "icons/scissors.svg",
            Self::ScrollText => "icons/scroll-text.svg",
            Self::Settings => "icons/settings.svg",
            Self::Shuffle => "icons/shuffle.svg",
            Self::SlidersHorizontal => "icons/sliders-horizontal.svg",
            Self::Sparkles => "icons/sparkles.svg",
            Self::Square => "icons/square.svg",
            Self::SquareDashedMousePointer => "icons/square-dashed-mouse-pointer.svg",
            Self::Star => "icons/star.svg",
            Self::StarFill => "icons/star-fill.svg",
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
    (command_id::NEW, IconName::FilePlus),
    (command_id::OPEN, IconName::FolderOpen),
    (command_id::SAVE, IconName::Save),
    (command_id::EXPORT, IconName::FileOutput),
    (command_id::CHART_PROPERTY, IconName::SlidersHorizontal),
    (command_id::PROOFREAD, IconName::ListChecks),
    (command_id::UNDO, IconName::Undo2),
    (command_id::REDO, IconName::Redo2),
    (command_id::CUT, IconName::Scissors),
    (command_id::COPY, IconName::Copy),
    (command_id::PASTE, IconName::ClipboardPaste),
    (command_id::PLAY_FROM_CURSOR, IconName::Play),
    (command_id::HELP_INDEX, IconName::CircleQuestionMark),
    (command_id::PEN_TOOL, IconName::Pencil),
    (command_id::SELECT_TOOL, IconName::SquareDashedMousePointer),
    (command_id::ERASER_TOOL, IconName::Eraser),
    (command_id::ZOOM_IN, IconName::ZoomIn),
    (command_id::ZOOM_OUT, IconName::ZoomOut),
    (command_id::FLIP_HORIZONTALLY, IconName::FlipHorizontal2),
    (command_id::FLIP_VERTICALLY, IconName::FlipVertical2),
    (command_id::NEW_WINDOW, IconName::AppWindow),
];

/// The Lucide icon of the command `id`, if it has one.
pub fn command_icon(id: u16) -> Option<IconName> {
    COMMAND_ICONS
        .iter()
        .find(|&&(command, _)| command == id)
        .map(|&(_, icon)| icon)
}

#[derive(Debug, Clone, Copy, Default, RustEmbed)]
#[folder = "../assets/lucide/"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(Self::get(path).map(|file| file.data))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter(|p| p.starts_with(path))
            .map(|p| p.into_owned().into())
            .collect())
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
