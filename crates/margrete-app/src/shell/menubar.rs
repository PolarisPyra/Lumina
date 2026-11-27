//! The menu triggers and floating menus of the modern chrome, consolidating Margrete's menus into
//! four top-level groups (File, Edit, View, Tools) while preserving every command and shortcut.
//!
//! Legacy color constants (`BAR`, `MENU_BORDER`, `HOT`, `SEPARATOR_LINE`, `TEXT`, `CHECK`, `frame`,
//! `runs`) remain exported for the MFC-layout dialogs and docking panes.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use gpui::{
    AnyElement, BoxShadow, Div, FontWeight, MouseButton, Pixels, Point, Rgba, SharedString, Stateful, anchored, deferred, div,
    hsla, point, prelude::*, px, relative, rgb,
};
use margrete_edit::NotePath;
use margrete_edit::attributes::{self, Popup};
use margrete_model::{NoteKind, ObjectId};

use super::panes::PaneKind;
use super::{Command, Icon, Shell, extensions};
use crate::i18n;
use crate::icons;
use crate::menus::{Item, attribute_menus, context_menu, main_menu};
use crate::settings;

/// Height of the unified primary header bar (Row 1), where the four menu triggers live.
pub(super) const BAR_HEIGHT: f32 = 42.0;

// --- Modern Antigravity-inspired obsidian palette (shared across shell chrome, panes, dialogs) ---

/// Deep matte obsidian workspace backdrop behind floating panels.
pub(super) const BACKDROP_BG: u32 = 0x0d_0e12;
/// Primary header bar and status bar surface.
pub(super) const CHROME_BG: u32 = 0x15_161b;
/// Secondary note-palette bar surface.
pub(super) const SUBBAR_BG: u32 = 0x13_1419;
/// Docking panel card surface.
pub(super) const PANEL_BG: u32 = 0x16_171d;
/// Subtle elevated header strip inside docking panes.
pub(super) const PANEL_HEADER_BG: u32 = 0x1a_1c23;
/// Hairline border separating chrome bars and panels.
pub(super) const CHROME_BORDER: u32 = 0x24_2630;
/// Recessed tray background (segmented tool strip, note trays, transport capsule).
pub(super) const TRAY_BG: u32 = 0x0f_1015;
/// Subtle hairline around recessed trays.
pub(super) const TRAY_BORDER: u32 = 0x20_222c;
/// Elevated floating menu, dropdown, and tooltip surface.
pub(super) const SURFACE: u32 = 0x1e_2028;
/// Border of floating menus, dropdowns, inputs, and tooltips.
pub(super) const SURFACE_BORDER: u32 = 0x33_3644;
/// Pill input fill (Division / Timeline selectors and modern buttons).
pub(super) const PILL_BG: u32 = 0x20_222b;
/// Hover fill for buttons, menu triggers, and menu entries.
pub(super) const HOVER_BG: u32 = 0x26_2935;
/// Pressed fill for toolbar buttons.
pub(super) const PRESSED_BG: u32 = 0x1d_1f29;
/// Active / selected neutral fill, border, and crisp icon ink.
pub(super) const ACCENT_BG: u32 = 0x2d_303e;
pub(super) const ACCENT_BORDER: u32 = 0x4b_4f63;
pub(super) const ACCENT_INK: u32 = 0xf4_f5fa;
/// Active playback emerald tint, border, and icon ink.
pub(super) const PLAYING_BG: u32 = 0x13_3528;
pub(super) const PLAYING_BORDER: u32 = 0x22_c55e;
pub(super) const PLAYING_INK: u32 = 0x86_efac;
/// Chrome text hierarchy: primary, muted secondary, disabled.
pub(super) const INK_PRIMARY: u32 = 0xea_ebf2;
pub(super) const INK_MUTED: u32 = 0x8c_90a2;
pub(super) const INK_DISABLED: u32 = 0x50_5362;
/// Separator line inside floating menus and chrome dividers.
pub(super) const DIVIDER: u32 = 0x28_2a36;

// --- Floating menu geometry ---

/// Height of an entry inside a floating menu.
const ITEM_HEIGHT: f32 = 26.0;
/// Space from the left edge of a menu row to its label, and right padding.
const TEXT_INSET: (f32, f32) = (30.0, 12.0);
/// Space after the text of an entry with nothing right of it.
const PLAIN_TAIL: f32 = 10.0;
/// Space between the text of an entry and its shortcut.
const SHORTCUT_GAP: f32 = 28.0;
/// Space after the text of an entry that opens a nested menu.
const ARROW_TAIL: f32 = 28.0;
/// Left, top, width and height of the icon / check gutter inside a menu row.
const MARK_BOX: (f32, f32, f32, f32) = (6.0, 4.0, 18.0, 18.0);

// --- Legacy MFC text palette kept for curved-slide overlay icon tint ---

/// Legacy MFC text colors: normal, hot and disabled (slot 39).
pub(super) const TEXT: (u32, u32, u32) = (0xd6_d6d6, 0xfa_fafa, 0x5c_5c5c);

/// Runs of the check mark as left, top and width, in its box.
pub(super) const CHECK: [(u8, u8, u8); 8] =
    [(13, 7, 1), (12, 8, 2), (7, 9, 1), (11, 9, 2), (7, 10, 2), (10, 10, 2), (8, 11, 3), (9, 12, 1)];
/// Runs of the bullet of the chosen entry of a group, in its box.
const BULLET: [(u8, u8, u8); 5] = [(8, 6, 3), (7, 7, 5), (7, 8, 5), (7, 9, 5), (8, 10, 3)];
/// Runs of the arrow of an entry that opens a nested menu.
const ARROW: [(u8, u8, u8); 7] = [(0, 0, 1), (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 3), (0, 5, 2), (0, 6, 1)];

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
const PANE_ENTRIES: [PaneKind; 6] =
    [PaneKind::Proofread, PaneKind::FrontView, PaneKind::Waveform, PaneKind::VisibleNotes, PaneKind::Overview, PaneKind::Umiguri];

/// Soft drop shadow shared by floating menus, dropdown lists, and tooltips.
pub(super) fn popup_shadow() -> Vec<BoxShadow> {
    vec![
        BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.55),
            offset: point(px(0.0), px(10.0)),
            blur_radius: px(24.0),
            spread_radius: px(0.0),
        },
        BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.35),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(6.0),
            spread_radius: px(0.0),
        },
    ]
}

/// Which menus are open and what is under the pointer.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct MenuState {
    /// The open menu, by its place in the consolidated four-menu strip.
    open: Option<usize>,
    /// The entry of the open menu whose nested menu is open.
    nested: Option<usize>,
    /// What the pointer is over.
    hot: Option<Spot>,
}

impl MenuState {
    /// Index of the open top-level menu, if any.
    pub(super) const fn open_index(&self) -> Option<usize> {
        self.open
    }
}

/// Something in the menus the pointer can be over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// A top-level menu trigger in the header bar.
    Title(usize),
    /// An entry of the open menu, or of its nested menu.
    Entry { nested: bool, index: usize },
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
        match self {
            Self::File => menus[0].title,
            Self::Edit => menus[1].title,
            Self::View => menus[4].title,
            Self::Tools => menus[5].title,
        }
    }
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

    /// Streamlined View menu: replaces MFC's dead toolbar checkboxes with a clean `Panes` submenu
    /// and omits the non-functional `Lock Toolbars` item.
    fn view_menu_rows(&self, items: &[Item]) -> Vec<Row> {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        items
            .iter()
            .filter_map(|item| match *item {
                Item::Command { id: LOCK_TOOLBARS_ID, .. } => None,
                Item::Submenu { items: [Item::Command { id: TOOLBARS_PLACEHOLDER, .. }], .. } => {
                    let label = if japanese { "パネル" } else { "Panes" };
                    Some(Row::Entry(Entry {
                        label: label.into(),
                        shortcut: None,
                        icon: None,
                        mark: Mark::None,
                        enabled: true,
                        command: None,
                        nested: Some(self.pane_rows()),
                    }))
                }
                _ => Some(self.row(item)),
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
            Item::Command { id: extensions::FIRST_COMMAND, .. } if self.extensions.iter().any(|r| r.label().is_some()) => {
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

    /// The Note Brush submenu of the context menu.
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

    /// Tools > Snap AIR-CRUSH Art to Divisions.
    fn division_snap_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let label = if japanese { "AIR-CRUSHアートを分割線にスナップ" } else { "Snap AIR-CRUSH Art to Divisions" };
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
                // Moving onto another trigger while a menu is open opens that menu instead.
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

    /// The four compact top-level menu triggers (`File`, `Edit`, `View`, `Tools`) embedded directly
    /// into the primary header bar.
    pub(super) fn render_menu_triggers(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let triggers = TopMenu::ALL.into_iter().enumerate().map(|(index, which)| {
            let open = self.menu.open == Some(index);
            let hot = self.menu.hot == Some(Spot::Title(index)) && self.menu.open.is_none();
            let mut trigger = div()
                .id(("menu-title", index))
                .relative()
                .h(px(28.0))
                .px(px(10.0))
                .rounded(px(8.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .border_1()
                .border_color(if open { rgb(ACCENT_BORDER) } else { rgb(CHROME_BG) })
                .text_color(rgb(INK_PRIMARY))
                .when(open, |el| el.bg(rgb(ACCENT_BG)))
                .when(!open && hot, |el| el.bg(rgb(HOVER_BG)).border_color(rgb(HOVER_BG)))
                .child(which.title())
                .on_hover(cx.listener(move |this, &entered, _, cx| {
                    this.hover(Spot::Title(index), entered, None);
                    cx.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.combo = None;
                        let open = (this.menu.open != Some(index)).then_some(index);
                        this.menu = MenuState { open, nested: None, hot: Some(Spot::Title(index)) };
                        cx.stop_propagation();
                        cx.notify();
                    }),
                );
            if open {
                let rows = self.top_menu_rows(which);
                trigger = trigger.child(
                    deferred(div().absolute().left_0().top(px(33.0)).child(self.popup(rows, false, cx))).with_priority(1),
                );
            }
            trigger
        });
        div().flex().items_center().gap(px(3.0)).children(triggers)
    }

    /// The open attribute popup at the pointer, kept inside the window.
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
        let popup = self.popup(rows, false, cx);
        Some(deferred(anchored().position(menu.at).child(popup)).with_priority(1))
    }

    /// While a menu is open, a cover over the window below the header bar that closes the menu on
    /// click; the attribute popup's and context menu's covers span the header bar too.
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

    /// A modern floating menu surface with soft shadow and rounded highlight rows.
    fn popup(&self, rows: Vec<Row>, nested: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let open_nested = if nested { None } else { self.menu.nested };
        let rows: Vec<AnyElement> = rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| match row {
                Row::Separator => div()
                    .my(px(4.0))
                    .mx(px(10.0))
                    .h(px(1.0))
                    .bg(rgb(DIVIDER))
                    .into_any_element(),
                Row::Entry(entry) => {
                    let spot = Spot::Entry { nested, index };
                    let opens = open_nested == Some(index) && entry.nested.is_some();
                    let hot = entry.enabled && (self.menu.hot == Some(spot) || opens);
                    self.entry(entry, spot, index, hot, opens, cx)
                }
            })
            .collect();
        let mut menu_div = div()
            .id(("menu", usize::from(nested)))
            .relative()
            .min_w(px(184.0))
            .py(px(5.0))
            .rounded(px(10.0))
            .bg(rgb(SURFACE))
            .border_1()
            .border_color(rgb(SURFACE_BORDER))
            .shadow(popup_shadow())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(div().flex().flex_col().whitespace_nowrap().children(rows));
        if !nested {
            let t = self.ui_motion.popup_progress();
            if t < 1.0 {
                menu_div = menu_div.mt(px(-4.0 * (1.0 - t))).opacity(0.2 + 0.8 * t);
            }
        }
        menu_div
    }

    /// The row of `entry`, the `index`th of its menu, at `spot`, highlighted if `hot`, with its
    /// nested menu if `opens`.
    fn entry(&self, entry: Entry, spot: Spot, index: usize, hot: bool, opens: bool, cx: &mut Context<Self>) -> AnyElement {
        let Entry { label, shortcut, icon, mark, enabled, command, nested } = entry;
        let color = rgb(if !enabled {
            INK_DISABLED
        } else if hot {
            0xf6_f7fb
        } else {
            INK_PRIMARY
        });
        let boxed = mark != Mark::None;
        let mark_color = rgb(if enabled { ACCENT_INK } else { INK_DISABLED });
        let mark_box = div()
            .absolute()
            .left(px(MARK_BOX.0))
            .top(px(MARK_BOX.1))
            .w(px(MARK_BOX.2))
            .h(px(MARK_BOX.3))
            .rounded(px(4.0))
            .when(icon.is_some(), |box_el| box_el.bg(rgb(ACCENT_BG)).border_1().border_color(rgb(ACCENT_BORDER)))
            .when(icon.is_none(), |box_el| {
                box_el.children(runs(if mark == Mark::Bullet { &BULLET } else { &CHECK }, mark_color))
            });
        let icon = icon.map(|icon| {
            icon.render(!enabled, if boxed { mark_color } else { color })
                .absolute()
                .left(px(MARK_BOX.0 + 1.0))
                .top(px(MARK_BOX.1 + 1.5))
        });
        let has_nested = nested.is_some();
        let tail = match (shortcut, has_nested) {
            (_, true) => div().flex_none().w(px(ARROW_TAIL)).into_any_element(),
            (Some(shortcut), false) => div()
                .flex_1()
                .flex()
                .justify_end()
                .pl(px(SHORTCUT_GAP))
                .text_size(px(11.0))
                .text_color(rgb(if !enabled {
                    INK_DISABLED
                } else if hot {
                    0xb6_b9c9
                } else {
                    INK_MUTED
                }))
                .child(shortcut)
                .into_any_element(),
            (None, false) => div().flex_none().w(px(PLAIN_TAIL)).into_any_element(),
        };
        let arrow = has_nested.then(|| {
            let arrow_color = rgb(if !enabled {
                INK_DISABLED
            } else if hot {
                0xf6_f7fb
            } else {
                INK_MUTED
            });
            div().absolute().right(px(10.0)).top(px(9.0)).w(px(4.0)).h(px(7.0)).children(runs(&ARROW, arrow_color))
        });
        let nested_menu = nested.filter(|_| opens).map(|rows| {
            let popup = anchored().snap_to_window().child(self.popup(rows, true, cx));
            div().absolute().left(relative(1.0)).top(px(-5.0)).pl(px(4.0)).child(popup)
        });
        div()
            .id(("menu-entry", index))
            .relative()
            .mx(px(4.0))
            .rounded(px(5.0))
            .flex()
            .items_center()
            .h(px(ITEM_HEIGHT))
            .pl(px(TEXT_INSET.0))
            .pr(px(TEXT_INSET.1))
            .text_size(px(12.0))
            .text_color(color)
            .when(enabled, gpui::Styled::cursor_pointer)
            .when(hot, |row| row.bg(rgb(HOVER_BG)))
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

/// A disabled heading entry labeled `label` that sends no command.
fn heading(label: &'static str) -> Entry {
    Entry { label: label.into(), shortcut: None, icon: None, mark: Mark::None, enabled: false, command: None, nested: None }
}

/// One-pixel-high runs of `color`, each a left, top and width in its parent.
pub(super) fn runs(runs: &'static [(u8, u8, u8)], color: Rgba) -> impl Iterator<Item = Div> {
    runs.iter().map(move |&(left, top, width)| {
        div().absolute().left(px(f32::from(left))).top(px(f32::from(top))).w(px(f32::from(width))).h(px(1.0)).bg(color)
    })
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
