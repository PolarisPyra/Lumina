//! The menu bar and its menus, drawn as Margrete's dark visual manager draws them.
//!
//! `InitInstance` (`FUN_1400bd390`) makes `MargreteVisualManagerDarkMode` the visual manager of
//! every MFC bar, so the colors here are that class's (`research/out/decomp_visual_manager_dark.c`).
//! Sizes, the check mark, the bullet and the arrow were measured on the original running under
//! Wine (`research/wine/run-original.sh`); see `docs/rendering.md` §7.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use gpui::{
    AnyElement, Div, MouseButton, Pixels, Point, Rgba, SharedString, Stateful, anchored, deferred, div, prelude::*, px, relative,
    rgb, rgba,
};
use margrete_edit::NotePath;
use margrete_model::{NoteKind, ObjectId};
use margrete_edit::attributes::{self, Popup};

use super::panes::PaneKind;
use super::{Command, Icon, Shell, extensions};
use crate::i18n;
use crate::icons;
use crate::menus::{Item, attribute_menus, context_menu, main_menu};
use crate::settings;

/// Height of the menu bar.
pub(super) const BAR_HEIGHT: f32 = 23.0;
/// Width of the grip and the space after it, where the first title begins.
const BAR_INDENT: f32 = 10.0;
/// Left edge and width of the dashes of the grip, and the rows of the first and last dash; the
/// dashes are on every other row.
const GRIP: (f32, f32, u8, u8) = (3.0, 3.0, 4, 16);
/// Top and height of a title, and the space on either side of its text.
const TITLE: (f32, f32, f32) = (1.0, 19.0, 7.0);
/// Height of an entry of a menu.
const ITEM_HEIGHT: f32 = 21.0;
/// Height of a separator, and the row of its line.
const SEPARATOR: (f32, f32) = (8.0, 3.0);
/// Space left of the line of a separator, past the image column, and right of it.
const SEPARATOR_INSET: (f32, f32) = (22.0, 2.0);
/// Space from the inner left edge of a menu to the text, and from the end of an entry to the
/// inner right edge.
const TEXT_INSET: (f32, f32) = (30.0, 13.0);
/// Space after the text of an entry with nothing right of it.
const PLAIN_TAIL: f32 = 8.0;
/// Space between the text of an entry and its shortcut.
const SHORTCUT_GAP: f32 = 30.0;
/// Space after the text of an entry that opens a nested menu, where the arrow is.
const ARROW_TAIL: f32 = 46.0;
/// Left, top, width and height of the box behind the image or the check of an entry.
const MARK_BOX: (f32, f32, f32, f32) = (2.0, 1.0, 20.0, 18.0);
/// Right inset and top of the arrow of an entry that opens a nested menu.
const ARROW_AT: (f32, f32) = (3.0, 6.0);
/// Rows below its top that the shadow of a menu starts on the right.
const SHADOW_TOP: f32 = 4.0;
/// Columns right of its left edge that the shadow of a menu starts at the bottom.
const SHADOW_LEFT: f32 = 4.0;

/// Background of the menu bar (slot 7, `FUN_1400ec250`).
pub(super) const BAR: u32 = 0x1f_1f1f;
/// Background of a menu (slot 13, `CMFCPopupMenuBar`).
const MENU: u32 = 0x2e_2e2e;
/// Border of a menu and of the title of the open menu.
pub(super) const MENU_BORDER: u32 = 0x42_4242;
/// Fill and border of the entry or title under the pointer, and of a checked entry's box
/// (slots 33 and 36).
pub(super) const HOT: (u32, u32) = (0x3d_3d3d, 0x70_7070);
/// Line of a separator (slot 18) and the dashes of the grip.
pub(super) const SEPARATOR_LINE: u32 = 0x3d_3d3d;
/// Text of an entry: normal, under the pointer and disabled (slot 39).
pub(super) const TEXT: (u32, u32, u32) = (0xd6_d6d6, 0xfa_fafa, 0x5c_5c5c);
/// Darkness of the columns of the shadow right of a menu and of the rows below it, outermost last.
const SHADOW_RIGHT: [u32; 4] = [0x0000_005a, 0x0000_0045, 0x0000_0031, 0x0000_001d];
const SHADOW_BOTTOM: [u32; 3] = [0x0000_0045, 0x0000_0031, 0x0000_001d];

/// Runs of the check mark as left, top and width, in its box.
pub(super) const CHECK: [(u8, u8, u8); 8] =
    [(13, 7, 1), (12, 8, 2), (7, 9, 1), (11, 9, 2), (7, 10, 2), (10, 10, 2), (8, 11, 3), (9, 12, 1)];
/// Runs of the bullet of the chosen entry of a group, in its box.
const BULLET: [(u8, u8, u8); 5] = [(9, 7, 3), (8, 8, 5), (8, 9, 5), (8, 10, 5), (9, 11, 3)];
/// Runs of the arrow of an entry that opens a nested menu.
const ARROW: [(u8, u8, u8); 7] = [(0, 0, 1), (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 3), (0, 5, 2), (0, 6, 1)];

/// Command of the entry MFC replaces with the toolbars and docking panes (`ID_VIEW_TOOLBAR`).
const TOOLBARS_PLACEHOLDER: u16 = 59392;
/// Command of the entry MFC replaces with the recent files (`ID_FILE_MRU_FILE1`). With no recent
/// file it stays, disabled.
const RECENT_FILES_PLACEHOLDER: u16 = 57616;
/// Command of the entry Margrete replaces with the languages of `i18n/lang_list`.
const LANGUAGES_PLACEHOLDER: u16 = 8070;
/// An entry MFC lists in place of [`TOOLBARS_PLACEHOLDER`].
#[derive(Debug, Clone, Copy)]
enum ToolbarEntry {
    /// A toolbar, which the port always shows and cannot hide, by the string of its name.
    Toolbar(u16),
    Pane(PaneKind),
    /// The toolbar customization dialog, which the port does not have.
    Customize,
    Separator,
}

/// The toolbars and panes of View > Toolbars and Docking Windows (strings 124, 306, 312, 545,
/// 130, 131, 527, 549 and 125).
const TOOLBAR_ENTRIES: [ToolbarEntry; 13] = [
    ToolbarEntry::Toolbar(124),
    ToolbarEntry::Toolbar(306),
    ToolbarEntry::Toolbar(312),
    ToolbarEntry::Toolbar(545),
    ToolbarEntry::Separator,
    ToolbarEntry::Pane(PaneKind::Proofread),
    ToolbarEntry::Pane(PaneKind::FrontView),
    ToolbarEntry::Pane(PaneKind::Waveform),
    ToolbarEntry::Pane(PaneKind::VisibleNotes),
    ToolbarEntry::Pane(PaneKind::Overview),
    ToolbarEntry::Pane(PaneKind::Umiguri),
    ToolbarEntry::Separator,
    ToolbarEntry::Customize,
];
/// String of the toolbar customization entry.
const CUSTOMIZE: u16 = 125;

/// Which menus are open and what is under the pointer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct MenuState {
    /// The open menu, by its place in the menu bar.
    open: Option<usize>,
    /// The entry of the open menu whose nested menu is open.
    nested: Option<usize>,
    /// What the pointer is over.
    hot: Option<Spot>,
}

/// Something in the menus the pointer can be over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// A title of the menu bar.
    Title(usize),
    /// An entry of the open menu, or of its nested menu.
    Entry { nested: bool, index: usize },
}

/// What is drawn in the box left of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    None,
    Check,
    Bullet,
}

/// One entry of a menu as it is drawn.
#[derive(Debug)]
enum Row {
    Separator,
    Entry(Entry),
}

/// The open chart-view right-click context menu (menu 119, plus Note Type submenu).
#[derive(Debug, Clone, Copy)]
pub(super) struct ContextMenu {
    /// Where the right-click occurred, in window coordinates.
    pub(super) at: Point<Pixels>,
    /// The `SLIDE` or `AIR-SLIDE` right-clicked on, which Edit Curve (Bézier) lifts.
    pub(super) slide: Option<ObjectId>,
}

/// The open popup of Attribute Editing Mode (menu 509), which a click on a note opens at the
/// pointer (`FUN_1400e2a10`).
#[derive(Debug)]
pub(super) struct AttributeMenu {
    /// Where the click was, in the window; the popup's top left corner.
    pub(super) at: Point<Pixels>,
    pub(super) popup: Popup,
    /// The clicked note.
    pub(super) clicked: NotePath,
    /// The notes an entry applies to ([`attributes::targets`]).
    pub(super) targets: Vec<NotePath>,
    /// The entries marked as the popup opens ([`attributes::marks`]).
    pub(super) marks: Vec<(u16, attributes::Mark)>,
}

#[derive(Debug)]
struct Entry {
    label: SharedString,
    shortcut: Option<&'static str>,
    /// Image of the command.
    icon: Option<Icon>,
    mark: Mark,
    enabled: bool,
    command: Option<Command>,
    /// Entries of the nested menu this entry opens.
    nested: Option<Vec<Row>>,
}

impl Shell {
    /// Closes the menus, the attribute popup, and the context menu.
    pub(super) fn close_menus(&mut self) {
        self.menu = MenuState::default();
        self.attribute_menu = None;
        self.context_menu = None;
    }

    /// Whether a menu, the attribute popup, or the context menu is open.
    pub(super) fn menus_open(&self) -> bool {
        self.menu.open.is_some() || self.attribute_menu.is_some() || self.context_menu.is_some()
    }

    /// The rows of the entries `items`, with their state in the editor.
    ///
    /// The first entry of the Extentions menu gives way to the enabled extensions, each with
    /// the command of its place in the folder listing; with none, it stays, disabled
    /// (`FUN_1400e9700`).
    fn rows(&self, items: &[Item]) -> Vec<Row> {
        items
            .iter()
            .flat_map(|item| match *item {
                Item::Command { id: extensions::FIRST_COMMAND, .. } if self.extensions.iter().any(|r| r.label().is_some()) => {
                    self.extension_rows()
                }
                // Linux-first convenience entry right after Import Other Format File...
                Item::Command { id: 32782, .. } => vec![self.row(item), Self::import_music_row()],
                // Preserve-timelines paste & Measure operations right after Paste Flipped
                Item::Command { id: 32826, .. } => vec![
                    self.row(item),
                    self.paste_exact_row(),
                    Row::Separator,
                    self.measure_row(),
                ],
                _ => vec![self.row(item)],
            })
            .collect()
    }

    /// The rows the context menu adds for the right-clicked slide with id `id`: Edit Curve
    /// (Bézier), Fill Along Slide (for a `SLIDE` only) and Simplify Slides.
    fn slide_rows(&self, id: ObjectId) -> [Row; 3] {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let is_slide = crate::curved_slide::find_path(&self.chart.notes, id)
            .and_then(|path| path.get(&self.chart.notes))
            .is_some_and(|note| note.kind == NoteKind::Slide);
        let row = |(english, japanese_label): (&'static str, &'static str), enabled, command| {
            Row::Entry(Entry {
                label: if japanese { japanese_label } else { english }.into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled,
                command: Some(command),
                nested: None,
            })
        };
        [
            row(("Edit Curve (Bézier)", "曲線を編集 (ベジェ)"), true, Command::EditCurve(id)),
            row(("Fill Along Slide", "スライドに沿って配置"), is_slide, Command::FillAlongSlide(id)),
            row(("Simplify Slides", "スライドを簡略化"), true, Command::SimplifySlides(id)),
        ]
    }

    /// The rows the context menu adds for repeating the selection: a submenu of copy counts for
    /// each of Repeat Selection, Repeat Mirrored, Linked Repeat and Linked Repeat Mirrored, then
    /// Unlink Repeats.
    fn repeat_rows(&self) -> Vec<Row> {
        const COUNTS: [u32; 5] = [1, 2, 3, 4, 7];
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: String, enabled, command, nested| {
            Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled, command, nested })
        };
        let selected = !self.selection.is_empty();
        let kinds = [
            (("Repeat Selection", "選択範囲を繰り返す"), false, false),
            (("Repeat Mirrored", "左右反転で繰り返す"), true, false),
            (("Linked Repeat", "リンクして繰り返す"), false, true),
            (("Linked Repeat Mirrored", "左右反転でリンクして繰り返す"), true, true),
        ];
        let mut rows: Vec<Row> = kinds
            .into_iter()
            .map(|((english, japanese_label), mirrored, linked)| {
                let counts = COUNTS
                    .iter()
                    .map(|&count| {
                        let label = if japanese { format!("{count} 回") } else { format!("{count} ×") };
                        entry(label, true, Some(Command::Repeat { count, mirrored, linked }), None)
                    })
                    .collect();
                let label = if japanese { japanese_label } else { english };
                entry(label.to_owned(), selected, None, Some(counts))
            })
            .collect();
        let unlink = if japanese { "リンクを解除" } else { "Unlink Repeats" };
        rows.push(entry(unlink.to_owned(), !self.links.is_empty(), Some(Command::UnlinkRepeats), None));
        rows
    }

    /// The Note Brush submenu of the context menu: the brush's patterns, lane steps, taper,
    /// mirror and overlap handling. Pen+Alt drags the brush, Eraser+Alt the erase brush.
    fn brush_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: String, mark, command| {
            Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark, enabled: true, command: Some(command), nested: None })
        };
        let bullet = |on: bool| if on { Mark::Bullet } else { Mark::None };
        let brush = self.brush;
        let mut rows: Vec<Row> = crate::brush::Pattern::ALL
            .into_iter()
            .map(|pattern| {
                let (english, japanese_label) = pattern.label();
                let label = if japanese { japanese_label } else { english };
                entry(label.to_owned(), bullet(brush.pattern == pattern), Command::BrushPattern(pattern))
            })
            .collect();
        rows.push(Row::Separator);
        for step in [1, 2, 3, 4, crate::brush::MAX_STEP] {
            let label = if japanese { format!("ステップ {step}") } else { format!("Step {step}") };
            rows.push(entry(label, bullet(brush.step == step), Command::BrushStep(step)));
        }
        rows.push(Row::Separator);
        let taper = if japanese { "先細り" } else { "Taper" };
        rows.push(entry(taper.to_owned(), if brush.taper { Mark::Check } else { Mark::None }, Command::ToggleBrushTaper));
        let mirrored = if japanese { "左右反転 (M)" } else { "Mirrored (M)" };
        rows.push(entry(mirrored.to_owned(), if brush.mirrored { Mark::Check } else { Mark::None }, Command::ToggleBrushMirrored));
        let replace = if japanese { "重なるノーツを置換" } else { "Replace Overlapping Notes" };
        rows.push(entry(replace.to_owned(), if brush.replace { Mark::Check } else { Mark::None }, Command::ToggleBrushReplace));
        let label = if japanese { "ノーツブラシ (ペン+Alt ドラッグ)" } else { "Note Brush (Pen+Alt Drag)" };
        Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: true, command: None, nested: Some(rows) })
    }

    /// Context-menu Save Selection as Pattern... and Stamp Pattern ([`crate::patterns`]).
    fn pattern_rows(&self) -> [Row; 2] {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: String, mark, enabled, command, nested| {
            Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark, enabled, command, nested })
        };
        let save = if japanese { "選択をパターンとして保存..." } else { "Save Selection as Pattern..." };
        let save = entry(save.to_owned(), Mark::None, !self.selection.is_empty(), Some(Command::SavePattern), None);
        let mut rows: Vec<Row> = self
            .patterns
            .iter()
            .enumerate()
            .map(|(index, name)| entry(name.clone(), Mark::None, true, Some(Command::StampPattern(index)), None))
            .collect();
        if rows.is_empty() {
            let none = if japanese { "(保存したパターンなし)" } else { "(No saved patterns)" };
            rows.push(entry(none.to_owned(), Mark::None, false, None, None));
        }
        rows.push(Row::Separator);
        let (mirrored, scale) = self.stamp;
        let flip = if japanese { "左右反転" } else { "Mirrored" };
        rows.push(entry(flip.to_owned(), if mirrored { Mark::Check } else { Mark::None }, true, Some(Command::ToggleStampMirrored), None));
        for percent in crate::patterns::SCALES {
            #[expect(clippy::cast_precision_loss, reason = "the scales are small")]
            let factor = percent as f32 / 100.0;
            let label = if japanese { format!("時間 ×{factor}") } else { format!("Time ×{factor}") };
            let mark = if scale == percent { Mark::Bullet } else { Mark::None };
            rows.push(entry(label, mark, true, Some(Command::StampScale(percent)), None));
        }
        let stamp = if japanese { "パターンを配置" } else { "Stamp Pattern" };
        [save, entry(stamp.to_owned(), Mark::None, true, None, Some(rows))]
    }

    /// Context-menu Slide Presets: SLIDE shapes put at the right-click ([`crate::slide_presets`]).
    fn preset_row() -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let rows = crate::slide_presets::Preset::ALL
            .into_iter()
            .map(|preset| {
                let (english, japanese_label) = preset.label();
                let label = if japanese { japanese_label } else { english };
                Row::Entry(Entry {
                    label: label.into(),
                    shortcut: None,
                    icon: None,
                    mark: Mark::None,
                    enabled: true,
                    command: Some(Command::SlidePreset(preset)),
                    nested: None,
                })
            })
            .collect();
        let label = if japanese { "スライドプリセット" } else { "Slide Presets" };
        Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: true, command: None, nested: Some(rows) })
    }

    /// Context-menu TRACE (3D) Presets: 3D AIR-CRUSH art put at the right-click ([`crate::air_shapes`]).
    fn air_shapes_row() -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let rows: Vec<Row> = crate::air_shapes::Shape::ALL
            .into_iter()
            .map(|shape| {
                let (english, japanese_label) = shape.label();
                Row::Entry(Entry {
                    label: (if japanese { japanese_label } else { english }).into(),
                    shortcut: None,
                    icon: None,
                    mark: Mark::None,
                    enabled: true,
                    command: Some(Command::AirShape(shape)),
                    nested: None,
                })
            })
            .collect();
        let label = if japanese { "Traces (3D) プリセット" } else { "Traces (3D) Presets" };
        Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: true, command: None, nested: Some(rows) })
    }

    /// Context-menu Traces (2D) Presets: 2D AIR-CRUSH shapes lying flat on the playfield (`height = 0`),
    /// plus SVG / image outline import.
    fn flat_outlines_row() -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: &str, command| {
            Row::Entry(Entry {
                label: label.to_owned().into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled: true,
                command: Some(command),
                nested: None,
            })
        };
        let mut rows: Vec<Row> = crate::air_shapes::Shape::ALL
            .into_iter()
            .map(|shape| {
                let (english, japanese_label) = shape.label();
                entry(if japanese { japanese_label } else { english }, Command::FlatOutline(shape))
            })
            .collect();
        rows.push(Row::Separator);
        rows.push(entry(
            if japanese { "SVG / 画像から輪郭を読み込む..." } else { "Import SVG / Image Outline..." },
            Command::ImportOutline,
        ));
        let label = if japanese { "Traces (2D) プリセット" } else { "Traces (2D) Presets" };
        Row::Entry(Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: true, command: None, nested: Some(rows) })
    }

    /// Paste preserving both lanes and each note's/event's original timeline.
    fn paste_exact_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let label = if japanese { "貼り付け (タイムライン保持)" } else { "Paste (Preserve Timelines)" };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: self.is_enabled(Command::PasteExact { flipped: false }),
            command: Some(Command::PasteExact { flipped: false }),
            nested: None,
        })
    }

    /// Measure submenu: Insert Measure, Delete Measure, Duplicate Measure at the cursor's bar.
    fn measure_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let enabled = self.is_enabled(Command::InsertMeasure);
        let entry = |label: &str, command| {
            Row::Entry(Entry {
                label: label.to_owned().into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled,
                command: Some(command),
                nested: None,
            })
        };
        let rows = vec![
            entry(if japanese { "小節を挿入" } else { "Insert Measure" }, Command::InsertMeasure),
            entry(if japanese { "小節を削除" } else { "Delete Measure" }, Command::DeleteMeasure),
            entry(if japanese { "小節を複製" } else { "Duplicate Measure" }, Command::DuplicateMeasure),
        ];
        let label = if japanese { "小節" } else { "Measure" };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled,
            command: None,
            nested: Some(rows),
        })
    }

    /// File > Import Music...: picks an audio file, stores its path in Chart Property and fills
    /// metadata from its tags (MusicBrainz Picard / Vorbis / ID3 / MP4).
    fn import_music_row() -> Row {
        let label = match i18n::language() {
            i18n::Language::English => "Import Music...",
            i18n::Language::Japanese => "音源を読み込む...",
        };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: Some(Command::ImportMusic),
            nested: None,
        })
    }

    /// The entries of the enabled extensions that are loaded, at most one per menu command.
    fn extension_rows(&self) -> Vec<Row> {
        (self.extensions.iter().enumerate().take(extensions::MENU_SLOTS))
            .filter_map(|(index, record)| {
                Some(Row::Entry(Entry {
                    label: record.label()?.to_owned().into(),
                    shortcut: None,
                    icon: None,
                    mark: Mark::None,
                    enabled: true,
                    command: Some(Command::Extension(index)),
                    nested: None,
                }))
            })
            .collect()
    }

    /// The row of the entry `item`, with its state in the editor.
    fn row(&self, item: &Item) -> Row {
        match *item {
            Item::Separator => Row::Separator,
            Item::Command { label, id, shortcut } => {
                let command = Command::from_id(id);
                Row::Entry(Entry {
                    label: label.into(),
                    shortcut,
                    icon: self.menu_icon(id),
                    mark: if command.is_some_and(|c| self.is_checked(c)) { Mark::Check } else { Mark::None },
                    enabled: command.is_some_and(|c| self.is_enabled(c)),
                    command,
                    nested: None,
                })
            }
            Item::Heading { label } => Row::Entry(heading(label)),
            Item::Submenu { label, items } => Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled: true,
                command: None,
                nested: Some(self.nested_rows(items)),
            }),
        }
    }

    /// The rows of the open attribute popup. Margrete draws its radio and check marks alike, as
    /// the menu bar's check. The line colors show their swatches from the edit toolbar's
    /// images, as the menu bar's entries show theirs.
    ///
    /// Margrete radio-checks the current line color too, but its popup draws a checked entry with
    /// an image as the bare image, without the menu bar's box (measured under Wine on an Orange
    /// AIR-CRUSH), so such an entry gets no mark here.
    fn attribute_rows(&self, menu: &AttributeMenu) -> Vec<Row> {
        attribute_menus()[menu.popup.index()]
            .iter()
            .map(|item| match *item {
                Item::Command { label, id, .. } => {
                    let icon = self.menu_icon(id);
                    let checked = icon.is_none() && menu.marks.iter().any(|&(marked, _)| marked == id);
                    Row::Entry(Entry {
                        label: label.into(),
                        shortcut: None,
                        icon,
                        mark: if checked { Mark::Check } else { Mark::None },
                        enabled: true,
                        command: Some(Command::Attribute(id)),
                        nested: None,
                    })
                }
                Item::Heading { label } | Item::Submenu { label, .. } => Row::Entry(heading(label)),
                Item::Separator => Row::Separator,
            })
            .collect()
    }

    /// The rows of a nested menu, with the entries Margrete fills in at run time.
    fn nested_rows(&self, items: &[Item]) -> Vec<Row> {
        let entry = |label: &'static str, mark| {
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark,
                enabled: false,
                command: None,
                nested: None,
            })
        };
        match items {
            [Item::Command { id: TOOLBARS_PLACEHOLDER, .. }] => TOOLBAR_ENTRIES
                .iter()
                .map(|toolbar| match *toolbar {
                    ToolbarEntry::Separator => Row::Separator,
                    ToolbarEntry::Toolbar(name) => entry(i18n::string(name), Mark::Check),
                    ToolbarEntry::Customize => entry(i18n::string(CUSTOMIZE), Mark::None),
                    ToolbarEntry::Pane(pane) => Row::Entry(Entry {
                        label: pane.title().into(),
                        shortcut: None,
                        icon: None,
                        mark: if self.panes.is_shown(pane) { Mark::Check } else { Mark::None },
                        enabled: true,
                        command: Some(Command::TogglePane(pane)),
                        nested: None,
                    }),
                })
                .collect(),
            // `FUN_1400eac00` puts the bullet on the language `conf` names now.
            [Item::Command { id: LANGUAGES_PLACEHOLDER, .. }] => (self.languages.iter().enumerate())
                .map(|(index, language)| {
                    Row::Entry(Entry {
                        label: language.name.clone().into(),
                        shortcut: None,
                        icon: None,
                        mark: if language.code == self.chosen_language { Mark::Bullet } else { Mark::None },
                        enabled: true,
                        command: Some(Command::ChooseLanguage(index)),
                        nested: None,
                    })
                })
                .collect(),
            [Item::Command { id: RECENT_FILES_PLACEHOLDER, .. }] if !self.settings.recent_files.is_empty() => {
                let current = std::env::current_dir().ok();
                (self.settings.recent_files.iter().enumerate())
                    .map(|(index, path)| {
                        Row::Entry(Entry {
                            label: settings::recent_file_label(index, path, current.as_deref()).into(),
                            shortcut: None,
                            icon: None,
                            mark: Mark::None,
                            enabled: true,
                            command: Some(Command::OpenRecent(index)),
                            nested: None,
                        })
                    })
                    .collect()
            }
            _ => self.rows(items),
        }
    }

    /// The image beside the command `id` in a menu: its Phosphor icon, or the toolbar image MFC
    /// shows.
    pub(super) fn menu_icon(&self, id: u16) -> Option<Icon> {
        if let Some(path) = icons::phosphor(id) {
            return Some(Icon::Phosphor(path));
        }
        self.toolbars.iter().chain([&self.menu_images]).find_map(|toolbar| {
            let index = toolbar.image_ids().position(|button| button == id)?;
            Some(Icon::Bitmap(Arc::clone(&toolbar.image), index, toolbar.image_ids().count()))
        })
    }

    /// Notes that the pointer entered or left `spot`.
    fn hover(&mut self, spot: Spot, entered: bool, nested: Option<usize>) {
        if entered {
            self.menu.hot = Some(spot);
            match spot {
                // Moving onto another title while a menu is open opens that menu instead.
                Spot::Title(index) if self.menu.open.is_some_and(|open| open != index) => {
                    self.menu = MenuState { open: Some(index), nested: None, hot: Some(spot) };
                }
                Spot::Entry { nested: false, .. } => self.menu.nested = nested,
                _ => {}
            }
        } else if self.menu.hot == Some(spot) {
            self.menu.hot = None;
        }
    }

    pub(super) fn render_menu_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let grip = (GRIP.2..=GRIP.3).step_by(2).map(|row| {
            div().absolute().left(px(GRIP.0)).top(px(f32::from(row))).w(px(GRIP.1)).h(px(1.0)).bg(rgb(SEPARATOR_LINE))
        });
        let titles = main_menu().iter().enumerate().map(|(index, menu)| {
            let open = self.menu.open == Some(index);
            let hot = self.menu.hot == Some(Spot::Title(index)) && self.menu.open.is_none();
            let text = || div().h_full().px(px(TITLE.2)).flex().items_center().child(menu.title);
            let mut title = div()
                .id(("menu-title", index))
                .relative()
                .mt(px(TITLE.0))
                .h(px(TITLE.1))
                .when(hot, |title| title.child(frame(HOT.1, HOT.0, true)))
                .child(text())
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    this.hover(Spot::Title(index), entered, None);
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        let open = (this.menu.open != Some(index)).then_some(index);
                        this.menu = MenuState { open, nested: None, hot: Some(Spot::Title(index)) };
                        cx.stop_propagation();
                        cx.notify();
                    }),
                );
            if open {
                let rows = self.rows(menu.items);
                // The open title is drawn over the top border of its menu, which it joins.
                let tab = div()
                    .absolute()
                    .inset_0()
                    .child(frame(MENU_BORDER, MENU, false))
                    .child(div().absolute().inset_0().child(text()));
                title = title
                    .child(
                        deferred(div().absolute().left_0().top(px(TITLE.1 - 1.0)).child(self.popup(rows, false, cx)))
                            .with_priority(1),
                    )
                    .child(deferred(tab).with_priority(2));
            }
            title
        });
        div()
            .relative()
            .flex()
            .h(px(BAR_HEIGHT))
            .pl(px(BAR_INDENT))
            .bg(rgb(BAR))
            .text_color(rgb(TEXT.0))
            .children(grip)
            .children(titles)
    }

    /// The open attribute popup at the pointer, kept inside the window: GPUI flips it up or left
    /// where Windows does at the edge of the screen.
    pub(super) fn render_attribute_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let menu = self.attribute_menu.as_ref()?;
        let popup = self.popup(self.attribute_rows(menu), false, cx);
        Some(deferred(anchored().position(menu.at).child(popup)).with_priority(1))
    }

    /// The open right-click context menu at the pointer (menu 119 + Note Type submenu).
    pub(super) fn render_context_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let menu = self.context_menu?;
        let mut rows = self.rows(context_menu());
        if let Some(id) = menu.slide {
            rows.push(Row::Separator);
            rows.extend(self.slide_rows(id));
        }
        rows.push(Row::Separator);
        rows.push(self.measure_row());
        rows.extend(self.repeat_rows());
        rows.push(self.brush_row());
        rows.push(Self::preset_row());
        rows.push(Self::air_shapes_row());
        rows.push(Self::flat_outlines_row());
        rows.extend(self.pattern_rows());
        let menu = self.context_menu?;
        let popup = self.popup(rows, false, cx);
        Some(deferred(anchored().position(menu.at).child(popup)).with_priority(1))
    }

    /// While a menu is open, a cover over the window below the menu bar that closes the menu on a
    /// click and keeps the click from the window, as a Windows menu does; the attribute popup's
    /// and context menu's cover the menu bar too.
    pub(super) fn render_menu_dismiss(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.menus_open().then(|| {
            let top = if self.attribute_menu.is_some() || self.context_menu.is_some() { 0.0 } else { BAR_HEIGHT };
            let cover = div().absolute().top(px(top)).left_0().right_0().bottom_0().occlude().on_any_mouse_down(cx.listener(
                |this, _, _, cx| {
                    this.close_menus();
                    cx.notify();
                },
            ));
            deferred(cover).with_priority(0)
        })
    }

    /// A menu with the entries `rows`, the nested menu of the open menu if `nested`.
    fn popup(&self, rows: Vec<Row>, nested: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let open_nested = if nested { None } else { self.menu.nested };
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| match row {
                Row::Separator => div()
                    .relative()
                    .h(px(SEPARATOR.0))
                    .child(
                        div()
                            .absolute()
                            .top(px(SEPARATOR.1))
                            .left(px(SEPARATOR_INSET.0))
                            .right(px(SEPARATOR_INSET.1))
                            .h(px(1.0))
                            .bg(rgb(SEPARATOR_LINE)),
                    )
                    .into_any_element(),
                Row::Entry(entry) => {
                    let spot = Spot::Entry { nested, index };
                    let opens = open_nested == Some(index) && entry.nested.is_some();
                    let hot = entry.enabled && (self.menu.hot == Some(spot) || opens);
                    self.entry(entry, spot, index, hot, opens, cx)
                }
            })
            .collect();
        let shadow_right = SHADOW_RIGHT.iter().enumerate().map(|(column, &color)| {
            div().absolute().right(px(-1.0 - column as f32)).top(px(SHADOW_TOP)).bottom(px(-3.0)).w(px(1.0)).bg(rgba(color))
        });
        let shadow_bottom = SHADOW_BOTTOM.iter().enumerate().map(|(row, &color)| {
            div().absolute().bottom(px(-1.0 - row as f32)).left(px(SHADOW_LEFT)).right_0().h(px(1.0)).bg(rgba(color))
        });
        div()
            .id(("menu", usize::from(nested)))
            .relative()
            .p(px(1.0))
            .bg(rgb(MENU_BORDER))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(shadow_right)
            .children(shadow_bottom)
            .child(div().flex().flex_col().py(px(1.0)).bg(rgb(MENU)).whitespace_nowrap().children(rows))
    }

    /// The row of `entry`, the `index`th of its menu, at `spot`, highlighted if `hot`, with its nested menu if `opens`.
    fn entry(&self, entry: Entry, spot: Spot, index: usize, hot: bool, opens: bool, cx: &mut Context<Self>) -> AnyElement {
        let Entry { label, shortcut, icon, mark, enabled, command, nested } = entry;
        let color = rgb(if !enabled {
            TEXT.2
        } else if hot {
            TEXT.1
        } else {
            TEXT.0
        });
        let boxed = mark != Mark::None;
        let mark_box = div()
            .absolute()
            .left(px(MARK_BOX.0))
            .top(px(MARK_BOX.1))
            .w(px(MARK_BOX.2))
            .h(px(MARK_BOX.3))
            .child(frame(HOT.1, HOT.0, true))
            // A checked command with an image shows the image in the box instead of the check.
            .when(icon.is_none(), |mark_box| mark_box.children(runs(if mark == Mark::Bullet { &BULLET } else { &CHECK }, color)));
        let icon = icon.map(|icon| icon.render(!enabled, color).absolute().left(px(MARK_BOX.0 + 2.0)).top(px(MARK_BOX.1 + 1.0)));
        let has_nested = nested.is_some();
        let tail = match (shortcut, has_nested) {
            (_, true) => div().flex_none().w(px(ARROW_TAIL)).into_any_element(),
            (Some(shortcut), false) => {
                div().flex_1().flex().justify_end().pl(px(SHORTCUT_GAP)).child(shortcut).into_any_element()
            }
            (None, false) => div().flex_none().w(px(PLAIN_TAIL)).into_any_element(),
        };
        let arrow = has_nested.then(|| {
            div().absolute().right(px(ARROW_AT.0 + 4.0)).top(px(ARROW_AT.1)).w(px(4.0)).h(px(7.0)).children(runs(&ARROW, color))
        });
        let nested_menu = nested
            .filter(|_| opens)
            .map(|rows| {
                // Kept inside the window, as Windows moves a nested menu up from the bottom edge.
                let popup = anchored().snap_to_window().child(self.popup(rows, true, cx));
                div().absolute().left(relative(1.0)).top(px(-2.0)).child(popup)
            });
        div()
            .id(("menu-entry", index))
            .relative()
            .flex()
            .items_center()
            .h(px(ITEM_HEIGHT))
            .pl(px(TEXT_INSET.0))
            .pr(px(TEXT_INSET.1))
            .text_color(color)
            .when(hot, |row| row.child(frame(HOT.1, HOT.0, true)))
            .when(boxed, |row| row.child(mark_box))
            .children(icon)
            .child(div().relative().child(label))
            .child(tail)
            .children(arrow)
            .on_hover(cx.listener(move |this, &entered, _, cx| {
                this.hover(spot, entered, has_nested.then_some(index));
                cx.notify();
            }))
            .when_some(command.filter(|_| enabled), |row, command| {
                row.on_mouse_up(
                    MouseButton::Left,
                    // The attribute popup's command reads the popup, so the menus close after it.
                    cx.listener(move |this, _, window, cx| {
                        this.run(command, window, cx);
                        this.close_menus();
                    }),
                )
            })
            .children(nested_menu)
            .into_any_element()
    }
}

/// A disabled entry labeled `label` that sends no command.
fn heading(label: &'static str) -> Entry {
    Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: false, command: None, nested: None }
}

/// A box filling its parent: a one-pixel `border` around `fill`, open at the bottom unless
/// `bottom`.
pub(super) fn frame(border: u32, fill: u32, bottom: bool) -> Div {
    let inner =
        div().absolute().left(px(1.0)).right(px(1.0)).top(px(1.0)).bottom(px(if bottom { 1.0 } else { 0.0 })).bg(rgb(fill));
    div().absolute().inset_0().bg(rgb(border)).child(inner)
}

/// One-pixel-high runs of `color`, each a left, top and width in its parent.
pub(super) fn runs(runs: &'static [(u8, u8, u8)], color: Rgba) -> impl Iterator<Item = Div> {
    runs.iter().map(move |&(left, top, width)| {
        div().absolute().left(px(f32::from(left))).top(px(f32::from(top))).w(px(f32::from(width))).h(px(1.0)).bg(color)
    })
}
