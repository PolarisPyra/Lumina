//! The menu bar and the floating menus, consolidating Margrete's menus into four top-level groups
//! (File, Edit, View, Tools) while preserving every command and shortcut.
//!
//! The bar is a [`size::MENU_BAR`] strip on the shell. Its drop-downs, the
//! chart-view context menu and the Attribute Editing Mode popup are kit [`PopupMenu`]s on the
//! overlay tier, whose rows draw a 16px Lucide icon column, the label and a right-aligned
//! tabular shortcut.
//!
//! The legacy palette at the bottom of this file (`CHROME_BG`, `INK_PRIMARY`, `popup_shadow`,
//! `runs`, ...) is only kept for the views that have not moved to [`crate::kit::ui`] yet; nothing
//! in the menu bar uses it.

// Rust guideline compliant 2026-11-28

use std::panic::Location;
use std::sync::Arc;

use gpui::assets::IconName;
use gpui::component::menu::{PopupMenu, PopupMenuItem};
use gpui::component::{Icon as KitIcon, h_flex};
use gpui::{
    AnyElement, App, Bounds, DismissEvent, Div, ElementId, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    Keystroke, LayoutId, MouseButton, Pixels, Point, Rgba, SharedString, Style, Subscription, WeakEntity, Window,
    anchored, deferred, div, prelude::*, px,
};
use margrete_edit::NotePath;
use margrete_edit::attributes::{self, Popup};
use margrete_model::{NoteKind, ObjectId};

use super::panes::PaneKind;
use super::toolbar::ToolbarId;
use super::{Command, Icon, Shell, extensions};
use crate::i18n;
use crate::icons;
use crate::kit::{TypeScale as _, radius, size, ui};
use crate::menus::{Item, attribute_menus, context_menu, main_menu};
use crate::settings;

/// Height of the menu bar, where the four menu triggers live; the menus' dismiss cover starts
/// below it.
pub(super) const BAR_HEIGHT: f32 = size::MENU_BAR;

// --- Floating menu geometry ---

/// Narrowest width of a floating menu.
const MENU_MIN_WIDTH: f32 = 224.0;
/// Offset from an entry's content back to the left edge of its 16px icon column. The kit menu
/// reserves a 12px gutter plus a 4px gap before the content of every row; the column overlaps
/// the gutter and 4px of the row's padding, so the label keeps a 4px gap after the icon.
const ICON_COLUMN_LEFT: f32 = -20.0;
/// Vertical margin that stretches the kit's 12px gutter icon to a [`size::ROW`] high row, so
/// submenu rows (which the kit lays out itself) match the custom-drawn entries.
const GUTTER_MARGIN: f32 = (size::ROW - 12.0) / 2.0;
/// Menus with more rows than this scroll instead of running off the window.
const SCROLL_ROWS: usize = 24;
/// Space kept between a scrolling menu and the window edges.
const SCROLL_MARGIN: f32 = 16.0;
/// Offset of a top-level menu below the top of its trigger: one bar height, which leaves a 4px
/// gap under the bar.
const DROP_OFFSET: f32 = size::MENU_BAR;

/// Command of the entry MFC replaces with the toolbars and docking panes (`ID_VIEW_TOOLBAR`).
const TOOLBARS_PLACEHOLDER: u16 = 59392;
/// Command of the entry MFC replaces with the recent files (`ID_FILE_MRU_FILE1`).
const RECENT_FILES_PLACEHOLDER: u16 = 57616;
/// Command of the entry Margrete replaces with the languages of `i18n/lang_list`.
const LANGUAGES_PLACEHOLDER: u16 = 8070;
/// Non-functional MFC `Lock Toolbars` command omitted from the streamlined View menu.
const LOCK_TOOLBARS_ID: u16 = 33015;
/// Unimplemented MFC debug-crash command omitted from the Help submenu.
const CRASH_APP_ID: u16 = 33056;
/// Preference command id in the Tools menu (kept at the bottom of Tools).
const PREFERENCE_ID: u16 = 32904;

/// Docking panes toggled from View > Panes.
const PANE_ENTRIES: [PaneKind; 6] = [
    PaneKind::Proofread,
    PaneKind::FrontView,
    PaneKind::Waveform,
    PaneKind::VisibleNotes,
    PaneKind::Overview,
    PaneKind::Umiguri,
];

/// Which menus are open and which trigger is under the pointer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct MenuState {
    /// The open menu, by its place in the consolidated four-menu strip.
    open: Option<usize>,
    /// The top-level trigger the pointer is over.
    hot: Option<usize>,
    /// Bumped whenever a menu opens or the menus close, so each opening builds a fresh kit menu.
    serial: u64,
}

impl MenuState {
    /// Index of the open top-level menu, if any.
    pub(super) const fn open_index(&self) -> Option<usize> {
        self.open
    }

    /// The state with the top-level menu `open` (or none) and the pointer over `hot`.
    const fn opened(self, open: Option<usize>, hot: Option<usize>) -> Self {
        Self { open, hot, serial: self.serial.wrapping_add(1) }
    }
}

/// One of the floating menu surfaces drawn with the kit's [`PopupMenu`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Surface {
    /// The top-level menu at this place in the four-menu strip.
    Top(usize),
    /// The chart-view right-click context menu.
    Context,
    /// The popup of Attribute Editing Mode.
    Attribute,
}

/// What is drawn in the gutter left of an entry.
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

/// The four consolidated top-level menus in the header bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TopMenu {
    File,
    Edit,
    View,
    Tools,
}

impl TopMenu {
    const ALL: [Self; 4] = [Self::File, Self::Edit, Self::View, Self::Tools];

    fn title(self) -> &'static str {
        let menus = main_menu();
        menus[menu_index(self)].title
    }
}

/// Place of `which` in `main_menu()`: the four-menu strip consolidates Margrete's ten menus.
const fn menu_index(which: TopMenu) -> usize {
    match which {
        TopMenu::File => 0,
        TopMenu::Edit => 1,
        TopMenu::View => 4,
        TopMenu::Tools => 5,
    }
}

impl Shell {
    /// Closes the menus, the attribute popup, and the context menu.
    pub(super) fn close_menus(&mut self) {
        self.menu = self.menu.opened(None, None);
        self.attribute_menu = None;
        self.context_menu = None;
    }

    /// Alt with a letter: opens the menu that letter marks, or runs the entry of the open menu
    /// that it marks, as Windows does with the `&` mnemonics of menu resource 128.
    ///
    /// The entries Margrete fills in at run time (recent files, languages, the extensions) and
    /// the port's own (Repeat Selection, the patterns, the panes) have no mnemonic.
    pub(super) fn mnemonic_key(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let modifiers = keystroke.modifiers;
        if !modifiers.alt || modifiers.control || modifiers.platform {
            return false;
        }
        let key = keystroke.key.as_str();
        let mut letters = key.chars();
        let (Some(first), None) = (letters.next(), letters.next()) else { return false };
        let marked = |label: &str| crate::menus::mnemonic(label).is_some_and(|c| c.eq_ignore_ascii_case(&first));
        if let Some(index) = self.menu.open {
            let which = TopMenu::ALL.get(index).copied().unwrap_or(TopMenu::File);
            let entries = main_menu().get(menu_index(which)).map_or(&[][..], |menu| menu.items);
            let command = entries.iter().find_map(|item| match item {
                Item::Command { label, id, .. } if marked(label) => Some(*id),
                _ => None,
            });
            if let Some(command) = command.and_then(Command::from_id)
                && self.is_enabled(command)
            {
                self.close_menus();
                self.run(command, window, cx);
            }
            return true;
        }
        let target = TopMenu::ALL.into_iter().position(|which| marked(which.title()));
        if let Some(index) = target {
            self.combo = None;
            self.menu = self.menu.opened(Some(index), None);
            cx.notify();
        }
        true
    }

    /// Whether a menu, the attribute popup, or the context menu is open.
    pub(super) fn menus_open(&self) -> bool {
        self.menu.open.is_some() || self.attribute_menu.is_some() || self.context_menu.is_some()
    }

    /// Builds the rows for one of the four consolidated top-level menus.
    fn top_menu_rows(&self, which: TopMenu) -> Vec<Row> {
        let menus = main_menu();
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let submenu = |label: &str, rows: Vec<Row>| {
            Row::Entry(Entry {
                label: label.to_owned().into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled: true,
                command: None,
                nested: Some(rows),
            })
        };

        match which {
            TopMenu::File => self.rows(menus[0].items),
            TopMenu::Edit => {
                let mut rows = self.rows(menus[1].items);
                rows.push(Row::Separator);
                rows.push(submenu(menus[2].title, self.rows(menus[2].items)));
                rows.push(submenu(menus[3].title, self.rows(menus[3].items)));
                rows
            }
            TopMenu::View => self.view_menu_rows(menus[4].items),
            TopMenu::Tools => {
                // Keep Preference at the bottom, placing Play, Extensions, and Help neatly right
                // above it (legacy external UMIGURI game sync is omitted in favor of built-in
                // UMIGURI Play under View > Panes).
                let mut rows = Vec::new();
                let mut preference = None;
                for item in menus[5].items {
                    if matches!(item, Item::Command { id: PREFERENCE_ID, .. }) {
                        preference = Some(self.row(item));
                    } else {
                        rows.extend(self.item_rows(item));
                    }
                }
                while matches!(rows.last(), Some(Row::Separator)) {
                    rows.pop();
                }
                rows.push(Row::Separator);
                rows.push(submenu(menus[6].title, self.rows(menus[6].items)));
                let ext_title = if japanese { menus[8].title } else { "Extensions" };
                rows.push(submenu(ext_title, self.rows(menus[8].items)));
                rows.push(Row::Separator);
                if let Some(pref) = preference {
                    rows.push(pref);
                }
                rows.push(submenu(menus[9].title, self.help_menu_rows(menus[9].items)));
                rows
            }
        }
    }

    /// View menu rows: menu resource 128 in order, with the toolbars and panes submenu in place
    /// of MFC's run-time placeholder, Lock Toolbars with its state, and the port's Theme submenu
    /// at the end.
    fn view_menu_rows(&self, items: &[Item]) -> Vec<Row> {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let mut rows: Vec<Row> = items
            .iter()
            .map(|item| match *item {
                Item::Command { label, id: LOCK_TOOLBARS_ID, .. } => Row::Entry(Entry {
                    label: label.into(),
                    shortcut: None,
                    icon: None,
                    mark: if self.settings.lock_toolbars { Mark::Check } else { Mark::None },
                    enabled: true,
                    command: Some(Command::ToggleLockToolbars),
                    nested: None,
                }),
                Item::Submenu { items: [Item::Command { id: TOOLBARS_PLACEHOLDER, .. }], .. } => Row::Entry(Entry {
                    label: if japanese {
                        "ツールバーとドッキング ウィンドウ".into()
                    } else {
                        "Toolbars and Docking Windows".into()
                    },
                    shortcut: None,
                    icon: None,
                    mark: Mark::None,
                    enabled: true,
                    command: None,
                    nested: Some(self.toolbars_menu_rows()),
                }),
                _ => self.row(item),
            })
            .collect();
        rows.push(Row::Separator);
        rows.push(Row::Entry(Entry {
            label: i18n::ui("Theme", "テーマ").into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(Self::theme_rows()),
        }));
        rows
    }

    /// View > Theme: the two colour schemes of the port, the one in effect marked.
    ///
    /// Margrete follows the Windows app theme and has no scheme of its own to choose
    /// (`docs/rendering.md`, Visual themes); the port's window is custom-drawn, so it offers
    /// its own dark and light variants.
    fn theme_rows() -> Vec<Row> {
        let mode = crate::kit::mode();
        [(crate::kit::Mode::Dark, i18n::ui("Dark", "ダーク")), (crate::kit::Mode::Light, i18n::ui("Light", "ライト"))]
            .into_iter()
            .map(|(choice, label)| {
                Row::Entry(Entry {
                    label: label.into(),
                    shortcut: None,
                    icon: None,
                    mark: if mode == choice { Mark::Bullet } else { Mark::None },
                    enabled: true,
                    command: Some(Command::SetTheme(choice)),
                    nested: None,
                })
            })
            .collect()
    }

    /// Help submenu rows, omitting the unimplemented Win32 DEBUG crash submenu so submenu depth
    /// never exceeds one level.
    fn help_menu_rows(&self, items: &[Item]) -> Vec<Row> {
        items
            .iter()
            .filter(|item| !matches!(item, Item::Submenu { items: [Item::Command { id: CRASH_APP_ID, .. }], .. }))
            .flat_map(|item| self.item_rows(item))
            .collect()
    }

    /// View > Toolbars and Docking Windows: the four toolbars, then the panes, then Customize….
    ///
    /// While `LockToolbars` is on, the toolbars cannot be hidden, as MFC's lock keeps them where
    /// they are.
    fn toolbars_menu_rows(&self) -> Vec<Row> {
        let locked = self.settings.lock_toolbars;
        let mut rows: Vec<Row> = ToolbarId::ALL
            .into_iter()
            .map(|toolbar| {
                Row::Entry(Entry {
                    label: toolbar.title().into(),
                    shortcut: None,
                    icon: None,
                    mark: if self.toolbar_shown(toolbar) { Mark::Check } else { Mark::None },
                    enabled: !locked,
                    command: Some(Command::ToggleToolbar(toolbar)),
                    nested: None,
                })
            })
            .collect();
        rows.push(Row::Separator);
        rows.extend(self.pane_rows());
        rows.push(Row::Separator);
        rows.push(Row::Entry(Entry {
            label: i18n::ui("Customize…", "カスタマイズ…").into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: Some(Command::CustomizeToolbars),
            nested: None,
        }));
        rows
    }

    /// The toggleable docking pane rows under View > Panes.
    fn pane_rows(&self) -> Vec<Row> {
        PANE_ENTRIES
            .iter()
            .map(|&pane| {
                Row::Entry(Entry {
                    label: pane.title().into(),
                    shortcut: (pane == PaneKind::Umiguri).then_some("F3"),
                    icon: None,
                    mark: if self.panes.is_shown(pane) { Mark::Check } else { Mark::None },
                    enabled: true,
                    command: Some(Command::TogglePane(pane)),
                    nested: None,
                })
            })
            .collect()
    }

    /// Expands a single menu `item` into its rendered rows (handling port-added convenience entries
    /// and dynamically loaded extensions).
    fn item_rows(&self, item: &Item) -> Vec<Row> {
        match *item {
            Item::Command { id: extensions::FIRST_COMMAND, .. }
                if self.extensions.iter().any(|r| r.label().is_some()) =>
            {
                self.extension_rows()
            }
            // Linux-first convenience entry right after Import Other Format File...
            Item::Command { id: 32782, .. } => vec![self.row(item), Self::import_music_row()],
            // Preserve-timelines paste & Measure operations right after Paste Flipped
            Item::Command { id: 32826, .. } => {
                vec![self.row(item), self.paste_exact_row(), Row::Separator, self.measure_row()]
            }
            // Snap AIR-CRUSH Art to Divisions right after Attribute Editing Mode
            Item::Command { id: 32837, .. } => vec![self.row(item), self.division_snap_row()],
            _ => vec![self.row(item)],
        }
    }

    /// The rows of the entries `items`, with their state in the editor.
    fn rows(&self, items: &[Item]) -> Vec<Row> {
        items.iter().flat_map(|item| self.item_rows(item)).collect()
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

    /// The rows the context menu adds for repeating the selection.
    fn repeat_rows(&self) -> Vec<Row> {
        const COUNTS: [u32; 5] = [1, 2, 3, 4, 7];
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: String, enabled, command, nested| {
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled,
                command,
                nested,
            })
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

    /// The Note Brush submenu of the context menu.
    fn brush_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let entry = |label: String, mark, command| {
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark,
                enabled: true,
                command: Some(command),
                nested: None,
            })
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
        rows.push(entry(
            taper.to_owned(),
            if brush.taper { Mark::Check } else { Mark::None },
            Command::ToggleBrushTaper,
        ));
        let mirrored = if japanese { "左右反転 (M)" } else { "Mirrored (M)" };
        rows.push(entry(
            mirrored.to_owned(),
            if brush.mirrored { Mark::Check } else { Mark::None },
            Command::ToggleBrushMirrored,
        ));
        let replace = if japanese { "重なるノーツを置換" } else { "Replace Overlapping Notes" };
        rows.push(entry(
            replace.to_owned(),
            if brush.replace { Mark::Check } else { Mark::None },
            Command::ToggleBrushReplace,
        ));
        let label = if japanese { "ノーツブラシ (ペン+Alt ドラッグ)" } else { "Note Brush (Pen+Alt Drag)" };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(rows),
        })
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
        rows.push(entry(
            flip.to_owned(),
            if mirrored { Mark::Check } else { Mark::None },
            true,
            Some(Command::ToggleStampMirrored),
            None,
        ));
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
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(rows),
        })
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
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(rows),
        })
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
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(rows),
        })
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

    /// Tools > Snap AIR-CRUSH Art to Divisions.
    fn division_snap_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let label =
            if japanese { "AIR-CRUSHアートを分割線にスナップ" } else { "Snap AIR-CRUSH Art to Divisions" };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: if self.division_snap { Mark::Check } else { Mark::None },
            enabled: true,
            command: Some(Command::ToggleDivisionSnap),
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

    /// File > Import Music...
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

    /// The rows of the open attribute popup.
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
        match items {
            [Item::Command { id: TOOLBARS_PLACEHOLDER, .. }] => self.pane_rows(),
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

    /// The image beside the command `id` in a menu: its Lucide icon, or the toolbar image MFC
    /// shows.
    pub(super) fn menu_icon(&self, id: u16) -> Option<Icon> {
        if let Some(icon) = icons::command_icon(id) {
            return Some(Icon::Lucide(icon));
        }
        self.toolbars.iter().chain([&self.menu_images]).find_map(|toolbar| {
            let index = toolbar.image_ids().position(|button| button == id)?;
            Some(Icon::Bitmap(Arc::clone(&toolbar.image), index, toolbar.image_ids().count()))
        })
    }

    /// Notes that the pointer entered or left the trigger of the top-level menu `index`.
    fn hover_title(&mut self, index: usize, entered: bool) {
        if entered {
            // Moving onto another trigger while a menu is open opens that menu instead.
            if self.menu.open.is_some_and(|open| open != index) {
                self.menu = self.menu.opened(Some(index), Some(index));
            } else {
                self.menu.hot = Some(index);
            }
        } else if self.menu.hot == Some(index) {
            self.menu.hot = None;
        }
    }

    /// The rows of the menu `surface`.
    fn surface_rows(&self, surface: Surface) -> Vec<Row> {
        match surface {
            Surface::Top(index) => TopMenu::ALL.get(index).map(|&which| self.top_menu_rows(which)).unwrap_or_default(),
            Surface::Attribute => {
                self.attribute_menu.as_ref().map(|menu| self.attribute_rows(menu)).unwrap_or_default()
            }
            Surface::Context => {
                let Some(menu) = self.context_menu else { return Vec::new() };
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
                rows
            }
        }
    }

    /// Whether `surface`, opened with menu serial `serial` at `at`, is still the one shown.
    fn is_current(&self, surface: Surface, serial: u64, at: Point<Pixels>) -> bool {
        self.menu.serial == serial
            && match surface {
                Surface::Top(index) => self.menu.open == Some(index),
                Surface::Context => self.context_menu.is_some_and(|menu| menu.at == at),
                Surface::Attribute => self.attribute_menu.as_ref().is_some_and(|menu| menu.at == at),
            }
    }

    /// The kit menu of `surface` at `at`, built once per opening and placed by `place`.
    fn menu_layer(
        &self,
        surface: Surface,
        at: Point<Pixels>,
        place: impl FnOnce(AnyElement) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> MenuLayer {
        let serial = self.menu.serial;
        let name = match surface {
            Surface::Top(index) => format!("top-menu-{index}"),
            Surface::Context => format!("context-menu-{at:?}"),
            Surface::Attribute => format!("attribute-menu-{at:?}"),
        };
        let shell = cx.entity().downgrade();
        let focus = self.focus.clone();
        let build = move |window: &mut Window, cx: &mut App| {
            let rows = shell.upgrade()?.read(cx).surface_rows(surface);
            let menu = PopupMenu::build(window, cx, {
                let shell = shell.clone();
                move |menu, window, cx| fill_menu(menu, rows, &shell, &focus, window, cx)
            });
            let subscription = cx.subscribe(&menu, move |_, _: &DismissEvent, cx| {
                drop(shell.update(cx, |this, cx| {
                    if this.is_current(surface, serial, at) {
                        this.close_menus();
                        cx.notify();
                    }
                }));
            });
            Some((menu, subscription))
        };
        let progress = self.ui_motion.popup_progress();
        let frame = move |menu: Entity<PopupMenu>| {
            let framed = div()
                .occlude()
                // Keep presses inside the menu from reaching the header bar and the trigger.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .when(progress < 1.0, |el| el.mt(px(-4.0 * (1.0 - progress))).opacity(0.2 + 0.8 * progress))
                .child(menu);
            place(framed.into_any_element())
        };
        MenuLayer {
            id: ElementId::NamedInteger(name.into(), serial),
            build: Some(Box::new(build)),
            frame: Some(Box::new(frame)),
        }
    }

    /// The menu bar: the four top-level menu triggers on a strip on the shell.
    ///
    /// A press on the bar outside a trigger closes the open menu or combo list.
    pub(super) fn render_menu_bar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .h(px(size::MENU_BAR))
            .px_2()
            .flex()
            .items_center()
            .bg(ui().base)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.menus_open() || this.combo.is_some() {
                        this.close_menus();
                        this.combo = None;
                        cx.notify();
                    }
                }),
            )
            .child(self.render_menu_triggers(cx))
    }

    /// The four top-level menu triggers (`File`, `Edit`, `View`, `Tools`).
    ///
    /// The triggers stay hand-drawn so that moving the pointer onto another trigger while a menu
    /// is open switches menus, which the kit's `DropdownMenu` cannot do; the drop-downs themselves
    /// are kit [`PopupMenu`]s. Esc closes the open menu (`Shell::on_key_down`).
    fn render_menu_triggers(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let triggers = TopMenu::ALL.into_iter().enumerate().map(|(index, which)| {
            let open = self.menu.open == Some(index);
            let hot = self.menu.hot == Some(index) && self.menu.open.is_none();
            let layer = open.then(|| {
                self.menu_layer(
                    Surface::Top(index),
                    Point::default(),
                    |menu| {
                        deferred(div().absolute().left_0().top(px(DROP_OFFSET)).child(menu))
                            .with_priority(1)
                            .into_any_element()
                    },
                    cx,
                )
            });
            div()
                .id(("menu-title", index))
                .relative()
                .h(px(size::CONTROL))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(radius::CONTROL))
                .cursor_pointer()
                .type_body()
                .text_color(if open || hot { ui().text } else { ui().text_muted })
                .when(open, |el| el.bg(ui().selected))
                .when(hot, |el| el.bg(ui().hover))
                .when(!open, |el| el.active(|el| el.bg(ui().pressed)))
                .child(label_with_mnemonic(which.title(), self.alt_held))
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    this.hover_title(index, entered);
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.combo = None;
                        let open = (this.menu.open != Some(index)).then_some(index);
                        this.menu = this.menu.opened(open, Some(index));
                        cx.stop_propagation();
                        cx.notify();
                    }),
                )
                .children(layer)
        });
        div().flex().items_center().gap_1().children(triggers)
    }

    /// The open attribute popup at the pointer, kept inside the window.
    pub(super) fn render_attribute_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let at = self.attribute_menu.as_ref()?.at;
        Some(self.menu_layer(Surface::Attribute, at, move |menu| at_pointer(at, menu), cx))
    }

    /// The open right-click context menu at the pointer (menu 119 + Note Type submenu).
    pub(super) fn render_context_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let at = self.context_menu?.at;
        Some(self.menu_layer(Surface::Context, at, move |menu| at_pointer(at, menu), cx))
    }

    /// While a menu is open, a cover over the window below the header bar that closes the menu on
    /// click; the attribute popup's and context menu's covers span the header bar too.
    pub(super) fn render_menu_dismiss(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.menus_open().then(|| {
            let top = if self.attribute_menu.is_some() || self.context_menu.is_some() { 0.0 } else { BAR_HEIGHT };
            let cover = div().absolute().top(px(top)).left_0().right_0().bottom_0().occlude().on_any_mouse_down(
                cx.listener(|this, _, _, cx| {
                    this.close_menus();
                    cx.notify();
                }),
            );
            deferred(cover).with_priority(0)
        })
    }
}

/// `menu` drawn above the window with its top left corner at `at`.
fn at_pointer(at: Point<Pixels>, menu: AnyElement) -> AnyElement {
    deferred(anchored().position(at).child(menu)).with_priority(1).into_any_element()
}

/// Fills the kit menu `menu` with `rows`, whose entries run their command on the Shell `shell`.
///
/// The menu never takes the keyboard focus for good: `focus` (the Shell's) gets it back when the
/// menu closes, so Esc and the accelerators keep reaching the Shell.
fn fill_menu(
    menu: PopupMenu,
    rows: Vec<Row>,
    shell: &WeakEntity<Shell>,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let scrolls = rows.len() > SCROLL_ROWS;
    let max_height = window.viewport_size().height - px(SCROLL_MARGIN);
    let menu = menu
        .min_w(px(MENU_MIN_WIDTH))
        .action_context(focus.clone())
        .when(scrolls, |menu| menu.scrollable(true).max_h(max_height));
    rows.into_iter().fold(menu, |menu, row| match row {
        Row::Separator => menu.separator(),
        Row::Entry(entry) => {
            let item = menu_item(entry, shell, focus, window, cx);
            menu.item(item)
        }
    })
}

/// The kit's left gutter icon, empty and stretched so the row is [`size::ROW`] high.
///
/// Every item reserves the gutter, so labels line up whether or not an entry has an icon; the
/// 16px icon column itself is drawn by [`entry_content`] over it.
fn gutter() -> KitIcon {
    KitIcon::empty().my(px(GUTTER_MARGIN))
}

/// The kit menu item of `entry`.
///
/// Leaf entries draw their own content ([`entry_content`]): the icon column, the label and the
/// shortcut, since kit items show shortcuts only for gpui actions and only 12px icons. Entries
/// that open a nested menu are kit submenu items.
fn menu_item(
    entry: Entry,
    shell: &WeakEntity<Shell>,
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenuItem {
    let Entry { label, shortcut, icon, mark, enabled, command, nested } = entry;
    if let Some(rows) = nested {
        let submenu = PopupMenu::build(window, cx, {
            let (shell, focus) = (shell.clone(), focus.clone());
            move |menu, window, cx| fill_menu(menu, rows, &shell, &focus, window, cx)
        });
        return PopupMenuItem::submenu(label, submenu).icon(gutter()).disabled(!enabled);
    }
    let weak = shell.clone();
    PopupMenuItem::element(move |_, cx| {
        let underline = weak.upgrade().is_some_and(|shell| shell.read(cx).alt_held);
        entry_content(&label, shortcut, icon.clone(), mark, enabled, underline)
    })
    .icon(gutter())
    .disabled(!enabled)
    .when_some(command.filter(|_| enabled), |item, command| {
        let shell = shell.clone();
        item.on_click(move |_, window, cx| {
            drop(shell.update(cx, |this, cx| {
                this.run(command, window, cx);
                this.close_menus();
                cx.notify();
            }));
        })
    })
}

/// The content of a menu row: the 16px icon column (command icon, check or bullet), the label,
/// and the shortcut right-aligned in caption type.
///
/// A checked entry with a command icon shows the icon in the accent on an accent tint; one
/// without shows a check mark in the accent. Disabled entries are muted.
fn entry_content(
    label: &SharedString,
    shortcut: Option<&'static str>,
    icon: Option<Icon>,
    mark: Mark,
    enabled: bool,
    underline: bool,
) -> Div {
    let ink = if enabled { ui().text } else { ui().text_muted };
    let marked = mark != Mark::None && enabled;
    let boxed = marked && icon.is_some();
    let glyph = match (icon, mark) {
        (Some(icon), _) => {
            let color = if marked { ui().accent } else { ink };
            Some(icon.render(!enabled, Rgba::from(color)).into_any_element())
        }
        (None, Mark::Check) => Some(
            KitIcon::new(IconName::Check)
                .size(px(size::ICON))
                .text_color(if enabled { ui().accent } else { ink })
                .into_any_element(),
        ),
        (None, Mark::Bullet) => Some(div().size_1p5().rounded_full().bg(ink).into_any_element()),
        (None, Mark::None) => None,
    };
    let column = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(ICON_COLUMN_LEFT))
        .w(px(size::ICON))
        .flex()
        .items_center()
        .justify_center()
        .children(glyph.map(|glyph| {
            div()
                .size(px(size::ICON))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::CONTROL))
                .when(boxed, |frame| frame.bg(ui().accent_subtle))
                .child(glyph)
        }));
    div()
        .relative()
        .flex_1()
        .h(px(size::ROW))
        .flex()
        .items_center()
        .justify_between()
        .gap_6()
        .whitespace_nowrap()
        .type_body()
        .text_color(ink)
        .child(column)
        .child(label_with_mnemonic(label, underline))
        .when_some(shortcut, |row, shortcut| row.child(div().type_caption().tabular().child(shortcut)))
}

/// `label`, with the letter its mnemonic marks underlined while `underline` is on: Windows shows
/// the underlines once Alt is pressed, and the tables drop the `&` that marks them.
fn label_with_mnemonic(label: &str, underline: bool) -> AnyElement {
    let marked = underline.then(|| crate::menus::mnemonic(label)).flatten();
    let Some(marked) = marked else { return div().child(label.to_owned()).into_any_element() };
    let Some(at) = label.char_indices().find(|&(_, c)| c.eq_ignore_ascii_case(&marked)).map(|(at, _)| at) else {
        return div().child(label.to_owned()).into_any_element();
    };
    let end = at + marked.len_utf8();
    let (before, rest) = label.split_at(at);
    let (marked, after) = rest.split_at(end - at);
    h_flex()
        .whitespace_nowrap()
        .children((!before.is_empty()).then(|| div().child(before.to_owned())))
        .child(div().underline().child(marked.to_owned()))
        .children((!after.is_empty()).then(|| div().child(after.to_owned())))
        .into_any_element()
}

/// Builds the kit menu of one open menu surface once per opening and lays it out every frame.
///
/// The menu entity and its dismiss subscription live in the element state under `id`, which
/// changes with every opening, so gpui drops them on the first frame the menu is not drawn.
struct MenuLayer {
    id: ElementId,
    build: Option<Box<MenuBuild>>,
    frame: Option<Box<dyn FnOnce(Entity<PopupMenu>) -> AnyElement>>,
}

/// Builds a menu entity and the subscription that closes the Shell's menus when it dismisses.
type MenuBuild = dyn FnOnce(&mut Window, &mut App) -> Option<(Entity<PopupMenu>, Subscription)>;

impl Element for MenuLayer {
    type RequestLayoutState = Option<AnyElement>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Option<AnyElement>) {
        let menu = id.and_then(|id| {
            window.with_element_state(id, |state: Option<Option<(Entity<PopupMenu>, Subscription)>>, window| {
                let state = state.flatten().or_else(|| self.build.take().and_then(|build| build(window, cx)));
                (state.as_ref().map(|(menu, _)| menu.clone()), state)
            })
        });
        match menu.zip(self.frame.take()) {
            Some((menu, frame)) => {
                let mut element = frame(menu);
                (element.request_layout(window, cx), Some(element))
            }
            None => (window.request_layout(Style::default(), None, cx), None),
        }
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Option<AnyElement>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.paint(window, cx);
        }
    }
}

/// A disabled heading entry labeled `label` that sends no command.
fn heading(label: &'static str) -> Entry {
    Entry {
        label: label.into(),
        shortcut: None,
        icon: None,
        mark: Mark::None,
        enabled: false,
        command: None,
        nested: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{CRASH_APP_ID, TopMenu};
    use crate::menus::{Item, main_menu};

    #[test]
    fn consolidated_top_bar_has_four_menus_without_deep_submenus() {
        assert_eq!(TopMenu::ALL.len(), 4);
        assert_eq!(TopMenu::File.title(), "File");
        assert_eq!(TopMenu::Edit.title(), "Edit");
        assert_eq!(TopMenu::View.title(), "View");
        assert_eq!(TopMenu::Tools.title(), "Tools");

        // Every original menu folded into a submenu (Insert, Transform, Play, Extensions, Help
        // without DEBUG) must stay flat so depth never exceeds one nested menu.
        let menus = main_menu();
        for index in [2, 3, 6, 8, 9] {
            for item in menus[index].items {
                if let Item::Submenu { items, .. } = item {
                    assert!(
                        matches!(items, [Item::Command { id: CRASH_APP_ID, .. }]),
                        "unexpected nested submenu in menu {index}",
                    );
                }
            }
        }
    }
}
