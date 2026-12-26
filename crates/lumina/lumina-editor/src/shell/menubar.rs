//! The menu bar and the floating menus, consolidating Margrete's menus into four top-level groups
//! (File, Edit, View, Tools) while preserving every command and shortcut.
//!
// Rust guideline compliant 2026-11-28

use std::sync::Arc;

use crate::icons::IconName;
use gpui::{
    AnyElement, App, Div, Keystroke, MouseButton, Pixels, Point, Rgba, ScrollHandle, SharedString,
    Window, anchored, deferred, div, prelude::*, px,
};
use lumina_editing::NotePath;
use lumina_editing::attributes::{self, Popup};
use chunithm_fumen::model::{NoteKind, ObjectId};

use super::panes::PaneKind;
use super::toolbar::popup_entrance;
use super::{Command, Icon, ImportFormat, Shell};
use crate::command_id;
use crate::design::{TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::icons;
use crate::menus::{Item, attribute_menus, context_menu, main_menu};
use crate::settings;

/// Height of the menu bar, where the four menu triggers live; the menus' dismiss cover starts
/// below it.
pub(super) const BAR_HEIGHT: f32 = size::MENU_BAR;
/// Space above the menu bar's content: its triggers sit low, so the menu text is as far above
/// the first toolbar's banks as the toolbars are apart, with room under the window's top edge.
pub(super) const BAR_INSET: f32 = 6.0;

// --- Floating menu geometry ---

/// Narrowest width of a floating menu.
const MENU_MIN_WIDTH: f32 = 224.0;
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
/// Inner padding of a floating menu.
const MENU_PADDING: f32 = 6.0;
/// How far the column of the check marks and icons starts left of an entry's label.
const MARK_COLUMN_REACH: f32 = 20.;
/// Steps the brush menu offers, in lanes between neighbouring notes.
const BRUSH_STEPS: [i32; 5] = [1, 2, 3, 4, crate::brush::MAX_STEP];

/// Places of the nine menus in `main_menu()`.
mod main_menu_place {
    pub const FILE: usize = 0;
    pub const EDIT: usize = 1;
    pub const INSERT: usize = 2;
    pub const TRANSFORM: usize = 3;
    pub const VIEW: usize = 4;
    pub const TOOLS: usize = 5;
    pub const PLAY: usize = 6;
}

/// Which menus are open and which trigger is under the pointer.
#[derive(Default, Debug)]
pub(super) struct MenuState {
    open: Option<usize>,
    hot: Option<usize>,
    levels: Vec<Level>,
    pub(super) max_height: Pixels,
}

#[derive(Default, Debug)]
struct Level {
    selected: Option<usize>,
    scroll: ScrollHandle,
}

impl MenuState {
    fn select(&mut self, depth: usize, index: usize, nested: bool) {
        self.levels.resize_with(depth + 1, Level::default);
        self.levels[depth].selected = Some(index);
        if nested {
            self.levels.push(Level::default());
        }
    }

    /// Index of the open top-level menu, if any.
    pub(super) const fn open_index(&self) -> Option<usize> {
        self.open
    }

    /// The state with the top-level menu `open` (or none) and the pointer over `hot`.
    fn opened(open: Option<usize>, hot: Option<usize>) -> Self {
        Self {
            open,
            hot,
            levels: vec![Level::default()],
            max_height: Pixels::default(),
        }
    }
}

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
    /// Timeline id of a right-clicked note when it differs from the active editing timeline.
    pub(super) note_timeline: Option<i32>,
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

/// Place of `which` in `main_menu()`: the four-menu strip consolidates the nine menus.
const fn menu_index(which: TopMenu) -> usize {
    match which {
        TopMenu::File => main_menu_place::FILE,
        TopMenu::Edit => main_menu_place::EDIT,
        TopMenu::View => main_menu_place::VIEW,
        TopMenu::Tools => main_menu_place::TOOLS,
    }
}

impl Shell {
    /// Closes the menus, the attribute popup, and the context menu.
    pub(super) fn close_menus(&mut self) {
        self.menu = MenuState::opened(None, None);
        self.attribute_menu = None;
        self.context_menu = None;
    }

    /// Alt with a letter: opens the menu that letter marks, or runs the entry of the open menu
    /// that it marks, as Windows does with the `&` mnemonics of menu resource 128.
    ///
    /// The entries Margrete fills in at run time (recent files, languages) and
    /// the port's own (Repeat Selection, the patterns, the panes) have no mnemonic.
    pub(super) fn mnemonic_key(
        &mut self,
        keystroke: &Keystroke,
        window: &mut Window,
        context: &mut Context<Self>,
    ) -> bool {
        let modifiers = keystroke.modifiers;
        if !modifiers.alt || modifiers.control || modifiers.platform {
            return false;
        }
        let key = keystroke.key.as_str();
        let mut letters = key.chars();
        let (Some(first), None) = (letters.next(), letters.next()) else {
            return false;
        };
        let marked = |label: &str| {
            crate::menus::mnemonic(label).is_some_and(|c| c.eq_ignore_ascii_case(&first))
        };
        if let Some(index) = self.menu.open {
            let which = TopMenu::ALL.get(index).copied().unwrap_or(TopMenu::File);
            let entries = main_menu()
                .get(menu_index(which))
                .map_or(&[][..], |menu| menu.items);
            let command = entries.iter().find_map(|item| match item {
                Item::Command { label, id, .. } if marked(label) => Some(*id),
                _ => None,
            });
            if let Some(command) = command.and_then(Command::from_id)
                && self.is_enabled(command, context)
            {
                self.close_menus();
                self.run(command, window, context);
            }
            return true;
        }
        let target = TopMenu::ALL
            .into_iter()
            .position(|which| marked(which.title()));
        if let Some(index) = target {
            self.combo = None;
            self.menu = MenuState::opened(Some(index), None);
            context.notify();
        }
        true
    }

    /// Whether a menu, the attribute popup, or the context menu is open.
    pub(super) fn menus_open(&self) -> bool {
        self.menu.open.is_some() || self.attribute_menu.is_some() || self.context_menu.is_some()
    }

    /// Builds the rows for one of the four consolidated top-level menus.
    fn top_menu_rows(&self, which: TopMenu, context: &App) -> Vec<Row> {
        let menus = main_menu();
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
            TopMenu::File => self.file_menu_rows(menus[main_menu_place::FILE].items, context),
            TopMenu::Edit => {
                let mut rows = self.rows(menus[main_menu_place::EDIT].items, context);
                rows.push(Row::Separator);
                rows.push(submenu(menus[main_menu_place::INSERT].title, self.rows(menus[main_menu_place::INSERT].items, context)));
                rows.push(submenu(menus[main_menu_place::TRANSFORM].title, self.rows(menus[main_menu_place::TRANSFORM].items, context)));
                rows.push(self.measure_row(context));
                rows
            }
            TopMenu::View => self.view_menu_rows(menus[main_menu_place::VIEW].items, context),
            TopMenu::Tools => {
                let entry = |label: &'static str, shortcut: Option<&'static str>, command: Command| {
                    Row::Entry(Entry {
                        label: label.into(),
                        shortcut,
                        icon: None,
                        mark: Mark::None,
                        enabled: self.is_enabled(command, context),
                        command: Some(command),
                        nested: None,
                    })
                };
                vec![
                    submenu(menus[main_menu_place::PLAY].title, self.rows(menus[main_menu_place::PLAY].items, context)),
                    Row::Separator,
                    entry(
                        i18n::ui("Proofread", "校閲"),
                        Some("F4"),
                        Command::TogglePane(super::panes::PaneKind::Proofread),
                    ),
                    entry(
                        i18n::ui("Calculate Combo", "コンボ数計算"),
                        None,
                        Command::CalculateCombo,
                    ),
                    entry(
                        i18n::ui("BPM Analyze", "BPM 解析"),
                        None,
                        Command::BpmAnalyze,
                    ),
                    entry(
                        i18n::ui(
                            "SurfRide (.srd) Previewer...",
                            "SurfRide (.srd) プレビューア...",
                        ),
                        None,
                        Command::SurfRidePreviewer,
                    ),
                    Row::Separator,
                    entry(
                        i18n::ui("About Lumina...", "Lumina について..."),
                        None,
                        Command::About,
                    ),
                ]
            }
        }
    }

    /// Streamlined File menu with a format-specific `Import >` submenu and exports.
    fn file_menu_rows(&self, items: &[Item], context: &App) -> Vec<Row> {
        let mut rows = Vec::new();
        for item in items {
            match *item {
                // Drop `New window` clutter from File menu.
                Item::Command { id: command_id::NEW_WINDOW, .. } => {}
                // Replace generic `Import Other Format File...` with `Import >` submenu & exports.
                Item::Command { id: command_id::IMPORT, .. } => {
                    rows.push(Self::import_submenu_row());
                    rows.push(Row::Entry(Entry {
                        label: i18n::ui(
                            "Export as CHUNITHM (.c2s)...",
                            "CHUNITHM (.c2s) に書き出し...",
                        )
                        .into(),
                        shortcut: None,
                        icon: None,
                        mark: Mark::None,
                        enabled: true,
                        command: Some(Command::ExportC2s),
                        nested: None,
                    }));
                    rows.push(Row::Entry(Entry {
                        label: i18n::ui("Export Chart as Video...", "譜面を動画として書き出し...")
                            .into(),
                        shortcut: None,
                        icon: None,
                        mark: Mark::None,
                        enabled: self.video_export.is_none(),
                        command: Some(Command::ExportChartVideo),
                        nested: None,
                    }));
                }
                // Place Preferences in the File menu directly above Quit.
                Item::Command { id: super::QUIT_ID, .. } => {
                    rows.push(Row::Entry(Entry {
                        label: i18n::ui("Preferences...", "環境設定...").into(),
                        shortcut: None,
                        icon: None,
                        mark: Mark::None,
                        enabled: self.is_enabled(Command::Preferences, context),
                        command: Some(Command::Preferences),
                        nested: None,
                    }));
                    rows.push(Row::Separator);
                    rows.push(self.row(item, context));
                }
                _ => rows.push(self.row(item, context)),
            }
        }
        rows
    }

    /// `File > Import >` submenu listing each supported rhythm game format with its exact extensions.
    fn import_submenu_row() -> Row {
        let format_row = |label: &'static str, command: Command| {
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark: Mark::None,
                enabled: true,
                command: Some(command),
                nested: None,
            })
        };
        let nested = vec![
            format_row(
                "CHUNITHM (.c2s)",
                Command::ImportFormat(ImportFormat::Chunithm),
            ),
            format_row("SUS (.sus)", Command::ImportFormat(ImportFormat::Sus)),
            format_row(
                "Project SEKAI (.usc, .sus)",
                Command::ImportFormat(ImportFormat::Sekai),
            ),
            format_row(
                "Sonolus (.json, .gz, .scp)",
                Command::ImportFormat(ImportFormat::Sonolus),
            ),
            format_row(
                "UMIGURI / Margrete (.mgxc, .mgcf, .ugc)",
                Command::ImportFormat(ImportFormat::Umiguri),
            ),
        ];
        Row::Entry(Entry {
            label: i18n::ui("Import", "取り込み").into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: None,
            nested: Some(nested),
        })
    }

    /// View menu rows: menu resource 128 in order, with the toolbars and panes submenu in place
    /// of MFC's run-time placeholder, Lock Toolbars with its state, and the port's Theme submenu
    /// at the end.
    fn view_menu_rows(&self, items: &[Item], context: &App) -> Vec<Row> {
        let mut rows: Vec<Row> = items
            .iter()
            .filter_map(|item| match *item {
                Item::Command {
                    id: LOCK_TOOLBARS_ID,
                    ..
                } => None,
                Item::Submenu {
                    items:
                        [
                            Item::Command {
                                id: TOOLBARS_PLACEHOLDER,
                                ..
                            },
                        ],
                    ..
                } => Some(Row::Entry(Entry {
                    label: i18n::ui("Panels", "パネル").into(),
                    shortcut: None,
                    icon: None,
                    mark: Mark::None,
                    enabled: true,
                    command: None,
                    nested: Some(self.pane_rows()),
                })),
                _ => Some(self.row(item, context)),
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
        let mode = crate::design::mode();
        [
            (crate::design::Mode::Dark, i18n::ui("Dark", "ダーク")),
            (crate::design::Mode::Light, i18n::ui("Light", "ライト")),
        ]
        .into_iter()
        .map(|(choice, label)| {
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark: if mode == choice {
                    Mark::Bullet
                } else {
                    Mark::None
                },
                enabled: true,
                command: Some(Command::SetTheme(choice)),
                nested: None,
            })
        })
        .collect()
    }

    /// The toggleable docking pane rows under View > Panes.
    fn pane_rows(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = PaneKind::ALL
            .into_iter()
            .filter(|pane| pane.game().is_level() == self.game.is_level())
            .map(|pane| {
                Row::Entry(Entry {
                    label: pane.title_for(self.game).into(),
                    shortcut: (pane == PaneKind::Umiguri).then_some("F3"),
                    icon: None,
                    mark: if self.panes.is_shown(pane) {
                        Mark::Check
                    } else {
                        Mark::None
                    },
                    enabled: true,
                    command: Some(Command::TogglePane(pane)),
                    nested: None,
                })
            })
            .collect();
        rows.push(Row::Separator);
        rows.push(Row::Entry(Entry {
            label: i18n::ui("Reset Layout", "レイアウトをリセット").into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: true,
            command: Some(Command::ResetLayout),
            nested: None,
        }));
        rows
    }

    /// Expands a single menu `item` into its rendered rows (handling port-added convenience entries).
    fn item_rows(&self, item: &Item, context: &App) -> Vec<Row> {
        match *item {
            // Snap AIR-CRUSH Art to Divisions right after Attribute Editing Mode
            Item::Command { id: command_id::ATTRIBUTE_TOOL, .. } => vec![self.row(item, context), self.division_snap_row()],
            _ => vec![self.row(item, context)],
        }
    }

    /// The rows of the entries `items`, with their state in the editor.
    fn rows(&self, items: &[Item], context: &App) -> Vec<Row> {
        items
            .iter()
            .flat_map(|item| self.item_rows(item, context))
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
            row(
                ("Edit Curve (Bézier)", "曲線を編集 (ベジェ)"),
                true,
                Command::EditCurve(id),
            ),
            row(
                ("Fill Along Slide", "スライドに沿って配置"),
                is_slide,
                Command::FillAlongSlide(id),
            ),
            row(
                ("Simplify Slides", "スライドを簡略化"),
                true,
                Command::SimplifySlides(id),
            ),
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
            (
                ("Linked Repeat Mirrored", "左右反転でリンクして繰り返す"),
                true,
                true,
            ),
        ];
        let mut rows: Vec<Row> = kinds
            .into_iter()
            .map(|((english, japanese_label), mirrored, linked)| {
                let counts = COUNTS
                    .iter()
                    .map(|&count| {
                        let label = if japanese {
                            format!("{count} 回")
                        } else {
                            format!("{count} ×")
                        };
                        entry(
                            label,
                            true,
                            Some(Command::Repeat {
                                count,
                                mirrored,
                                linked,
                            }),
                            None,
                        )
                    })
                    .collect();
                let label = if japanese { japanese_label } else { english };
                entry(label.to_owned(), selected, None, Some(counts))
            })
            .collect();
        let unlink = if japanese {
            "リンクを解除"
        } else {
            "Unlink Repeats"
        };
        rows.push(entry(
            unlink.to_owned(),
            !self.links.is_empty(),
            Some(Command::UnlinkRepeats),
            None,
        ));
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
                entry(
                    label.to_owned(),
                    bullet(brush.pattern == pattern),
                    Command::BrushPattern(pattern),
                )
            })
            .collect();
        rows.push(Row::Separator);
        for step in BRUSH_STEPS {
            let label = if japanese {
                format!("ステップ {step}")
            } else {
                format!("Step {step}")
            };
            rows.push(entry(
                label,
                bullet(brush.step == step),
                Command::BrushStep(step),
            ));
        }
        rows.push(Row::Separator);
        let taper = if japanese { "先細り" } else { "Taper" };
        rows.push(entry(
            taper.to_owned(),
            if brush.taper { Mark::Check } else { Mark::None },
            Command::ToggleBrushTaper,
        ));
        let mirrored = if japanese {
            "左右反転 (M)"
        } else {
            "Mirrored (M)"
        };
        rows.push(entry(
            mirrored.to_owned(),
            if brush.mirrored {
                Mark::Check
            } else {
                Mark::None
            },
            Command::ToggleBrushMirrored,
        ));
        let replace = if japanese {
            "重なるノーツを置換"
        } else {
            "Replace Overlapping Notes"
        };
        rows.push(entry(
            replace.to_owned(),
            if brush.replace {
                Mark::Check
            } else {
                Mark::None
            },
            Command::ToggleBrushReplace,
        ));
        let label = if japanese {
            "ノーツブラシ (ペン+Alt ドラッグ)"
        } else {
            "Note Brush (Pen+Alt Drag)"
        };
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
            Row::Entry(Entry {
                label: label.into(),
                shortcut: None,
                icon: None,
                mark,
                enabled,
                command,
                nested,
            })
        };
        let save = if japanese {
            "選択をパターンとして保存..."
        } else {
            "Save Selection as Pattern..."
        };
        let save = entry(
            save.to_owned(),
            Mark::None,
            !self.selection.is_empty(),
            Some(Command::SavePattern),
            None,
        );
        let mut rows: Vec<Row> = self
            .patterns
            .iter()
            .enumerate()
            .map(|(index, name)| {
                entry(
                    name.clone(),
                    Mark::None,
                    true,
                    Some(Command::StampPattern(index)),
                    None,
                )
            })
            .collect();
        if rows.is_empty() {
            let none = if japanese {
                "(保存したパターンなし)"
            } else {
                "(No saved patterns)"
            };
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
            let label = if japanese {
                format!("時間 ×{factor}")
            } else {
                format!("Time ×{factor}")
            };
            let mark = if scale == percent {
                Mark::Bullet
            } else {
                Mark::None
            };
            rows.push(entry(
                label,
                mark,
                true,
                Some(Command::StampScale(percent)),
                None,
            ));
        }
        let stamp = if japanese {
            "パターンを配置"
        } else {
            "Stamp Pattern"
        };
        [
            save,
            entry(stamp.to_owned(), Mark::None, true, None, Some(rows)),
        ]
    }

    /// Context-menu Fill Area with Slide, enabled after a Select-tool drag ([`crate::gap_fill`]).
    fn fill_area_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let label = if japanese {
            "選択範囲の空きをスライドで埋める"
        } else {
            "Fill Area with Slide"
        };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: Mark::None,
            enabled: self.fill_area.is_some(),
            command: Some(Command::FillArea),
            nested: None,
        })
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
        let label = if japanese {
            "スライドプリセット"
        } else {
            "Slide Presets"
        };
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
        let label = if japanese {
            "Traces (3D) プリセット"
        } else {
            "Traces (3D) Presets"
        };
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
                entry(
                    if japanese { japanese_label } else { english },
                    Command::FlatOutline(shape),
                )
            })
            .collect();
        rows.push(Row::Separator);
        rows.push(entry(
            if japanese {
                "SVG / 画像から輪郭を読み込む..."
            } else {
                "Import SVG / Image Outline..."
            },
            Command::ImportOutline,
        ));
        let label = if japanese {
            "Traces (2D) プリセット"
        } else {
            "Traces (2D) Presets"
        };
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

    /// Tools > Snap AIR-CRUSH Art to Divisions.
    fn division_snap_row(&self) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let label = if japanese {
            "AIR-CRUSHアートを分割線にスナップ"
        } else {
            "Snap AIR-CRUSH Art to Divisions"
        };
        Row::Entry(Entry {
            label: label.into(),
            shortcut: None,
            icon: None,
            mark: if self.division_snap {
                Mark::Check
            } else {
                Mark::None
            },
            enabled: true,
            command: Some(Command::ToggleDivisionSnap),
            nested: None,
        })
    }

    /// Measure submenu: Insert Measure, Delete Measure, Duplicate Measure at the cursor's bar.
    fn measure_row(&self, context: &App) -> Row {
        let japanese = matches!(i18n::language(), i18n::Language::Japanese);
        let enabled = self.is_enabled(Command::InsertMeasure, context);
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
            entry(
                if japanese {
                    "小節を挿入"
                } else {
                    "Insert Measure"
                },
                Command::InsertMeasure,
            ),
            entry(
                if japanese {
                    "小節を削除"
                } else {
                    "Delete Measure"
                },
                Command::DeleteMeasure,
            ),
            entry(
                if japanese {
                    "小節を複製"
                } else {
                    "Duplicate Measure"
                },
                Command::DuplicateMeasure,
            ),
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

    /// The row of the entry `item`, with its state in the editor.
    fn row(&self, item: &Item, context: &App) -> Row {
        match *item {
            Item::Separator => Row::Separator,
            Item::Command {
                label,
                id,
                shortcut,
            } => {
                let command = Command::from_id(id);
                Row::Entry(Entry {
                    label: label.into(),
                    shortcut,
                    icon: self.menu_icon(id),
                    mark: if command.is_some_and(|c| self.is_checked(c)) {
                        Mark::Check
                    } else {
                        Mark::None
                    },
                    enabled: command.is_some_and(|c| self.is_enabled(c, context)),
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
                nested: Some(self.nested_rows(items, context)),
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
                    let checked =
                        icon.is_none() && menu.marks.iter().any(|&(marked, _)| marked == id);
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
    fn nested_rows(&self, items: &[Item], context: &App) -> Vec<Row> {
        match items {
            [
                Item::Command {
                    id: TOOLBARS_PLACEHOLDER,
                    ..
                },
            ] => self.pane_rows(),
            [
                Item::Command {
                    id: LANGUAGES_PLACEHOLDER,
                    ..
                },
            ] => (self.languages.iter().enumerate())
                .map(|(index, language)| {
                    Row::Entry(Entry {
                        label: language.name.clone().into(),
                        shortcut: None,
                        icon: None,
                        mark: if language.code == self.chosen_language {
                            Mark::Bullet
                        } else {
                            Mark::None
                        },
                        enabled: true,
                        command: Some(Command::ChooseLanguage(index)),
                        nested: None,
                    })
                })
                .collect(),
            [
                Item::Command {
                    id: RECENT_FILES_PLACEHOLDER,
                    ..
                },
            ] if !self.settings.recent_files.is_empty() => {
                let current = std::env::current_dir().ok();
                (self.settings.recent_files.iter().enumerate())
                    .map(|(index, path)| {
                        Row::Entry(Entry {
                            label: settings::recent_file_label(index, path, current.as_deref())
                                .into(),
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
            _ => self.rows(items, context),
        }
    }

    /// The image beside the command `id` in a menu: its Lucide icon, or the toolbar image MFC
    /// shows.
    pub(super) fn menu_icon(&self, id: u16) -> Option<Icon> {
        if let Some(icon) = icons::command_icon(id) {
            return Some(Icon::Lucide(icon));
        }
        self.toolbars
            .iter()
            .chain([&self.menu_images])
            .find_map(|toolbar| {
                let index = toolbar.image_ids().position(|button| button == id)?;
                Some(Icon::Bitmap(
                    Arc::clone(&toolbar.image),
                    index,
                    toolbar.image_ids().count(),
                ))
            })
    }

    /// Notes that the pointer entered or left the trigger of the top-level menu `index`.
    fn hover_title(&mut self, index: usize, entered: bool) {
        if entered {
            // Moving onto another trigger while a menu is open opens that menu instead.
            if self.menu.open.is_some_and(|open| open != index) {
                self.menu = MenuState::opened(Some(index), Some(index));
            } else {
                self.menu.hot = Some(index);
            }
        } else if self.menu.hot == Some(index) {
            self.menu.hot = None;
        }
    }

    /// The rows of the menu `surface`.
    fn surface_rows(&self, surface: Surface, context: &App) -> Vec<Row> {
        match surface {
            Surface::Top(index) => TopMenu::ALL
                .get(index)
                .map(|&which| self.top_menu_rows(which, context))
                .unwrap_or_default(),
            Surface::Attribute => self
                .attribute_menu
                .as_ref()
                .map(|menu| self.attribute_rows(menu))
                .unwrap_or_default(),
            Surface::Context => {
                let Some(menu) = self.context_menu else {
                    return Vec::new();
                };
                let mut rows = Vec::new();
                if let Some(tl) = menu.note_timeline {
                    rows.push(Row::Entry(Entry {
                        label: format!(
                            "{} (TIL {tl})",
                            i18n::ui("Switch to Note Timeline", "ノーツのタイムラインに切り替え")
                        )
                        .into(),
                        shortcut: None,
                        icon: None,
                        mark: Mark::None,
                        enabled: true,
                        command: Some(Command::SwitchTimeline(tl)),
                        nested: None,
                    }));
                    rows.push(Row::Separator);
                }
                rows.extend(self.rows(context_menu(), context));
                if let Some(id) = menu.slide {
                    rows.push(Row::Separator);
                    rows.extend(self.slide_rows(id));
                }
                rows.push(Row::Separator);
                rows.push(self.measure_row(context));
                rows.extend(self.repeat_rows());
                rows.push(self.brush_row());
                rows.push(self.fill_area_row());
                rows.push(Self::preset_row());
                rows.push(Self::air_shapes_row());
                rows.push(Self::flat_outlines_row());
                rows.extend(self.pattern_rows());
                rows
            }
        }
    }

    fn invoke_entry(&mut self, command: Command, window: &mut Window, context: &mut Context<Self>) {
        self.run(command, window, context);
        self.close_menus();
        context.notify();
    }

    pub(super) fn navigate_menu(&mut self, key: &str, window: &mut Window, context: &mut Context<Self>) {
        let surface = self.menu.open.map_or_else(
            || {
                if self.context_menu.is_some() {
                    Surface::Context
                } else {
                    Surface::Attribute
                }
            },
            Surface::Top,
        );
        let root = self.surface_rows(surface, context);
        let mut rows = &root;
        let mut depth = 0;
        while let Some(Row::Entry(entry)) = self
            .menu
            .levels
            .get(depth)
            .and_then(|level| level.selected)
            .and_then(|i| rows.get(i))
            && let Some(children) = &entry.nested
            && self.menu.levels.len() > depth + 1
        {
            rows = children;
            depth += 1;
        }
        self.menu.levels.resize_with(depth + 1, Level::default);
        let level = &mut self.menu.levels[depth];
        match key {
            "escape" | "left" if depth > 0 => {
                self.menu.levels.pop();
            }
            "escape" => self.close_menus(),
            "up" | "down" | "home" | "end" => {
                let backwards = matches!(key, "up" | "end");
                let start = match key {
                    "home" | "end" => None,
                    _ => level.selected,
                };
                let length = rows.len();
                for offset in 0..length {
                    let i = if backwards {
                        (start.unwrap_or(length) + length - 1 - offset) % length
                    } else {
                        (start.map_or(0, |i| i + 1) + offset) % length
                    };
                    if matches!(&rows[i], Row::Entry(e) if e.enabled) {
                        level.selected = Some(i);
                        level.scroll.scroll_to_item(i);
                        break;
                    }
                }
            }
            "enter" | "right" | "left" => {
                if key != "left"
                    && let Some(Row::Entry(entry)) = level.selected.and_then(|i| rows.get(i))
                    && entry.enabled
                    && entry.nested.is_some()
                {
                    self.menu.levels.push(Level::default());
                } else if key == "enter" {
                    if let Some(Row::Entry(entry)) = level.selected.and_then(|i| rows.get(i))
                        && entry.enabled
                        && let Some(command) = entry.command
                    {
                        self.invoke_entry(command, window, context);
                    }
                } else if let Some(index) = self.menu.open {
                    let count = TopMenu::ALL.len();
                    let offset = if key == "left" { count - 1 } else { 1 };
                    self.menu = MenuState::opened(Some((index + offset) % count), None);
                }
            }
            _ => return,
        }
        context.notify();
    }

    fn menu_layer(
        &self,
        surface: Surface,
        place: impl FnOnce(AnyElement) -> AnyElement,
        context: &mut Context<Self>,
    ) -> AnyElement {
        let progress = self.ui_motion.popup_progress();
        let menu =
            self.menu_rows(self.surface_rows(surface, context), 0, context)
                .when(progress < 1.0, |element| {
                    element.mt(px(-popup_entrance::SLIDE * (1.0 - progress)))
                        .opacity(popup_entrance::START_OPACITY + popup_entrance::OPACITY_GAIN * progress)
                });
        place(menu.into_any_element())
    }

    fn menu_rows(
        &self,
        rows: Vec<Row>,
        depth: usize,
        context: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let level = self.menu.levels.get(depth);
        div()
            .id(("menu", depth))
            .min_w(px(MENU_MIN_WIDTH))
            .max_h(self.menu.max_height)
            .overflow_y_scroll()
            .when_some(level, |element, level| element.track_scroll(&level.scroll))
            .occlude()
            .bg(ui().overlay)
            .border_1()
            .border_color(ui().border)
            .rounded(px(radius::CARD))
            .shadow_lg()
            .p(px(MENU_PADDING))
            .on_any_mouse_down(|_, _, context| context.stop_propagation())
            .children(rows.into_iter().enumerate().map(|(index, row)| {
                let Row::Entry(entry) = row else {
                    return div()
                        .h_px()
                        .my_1()
                        .mx_3()
                        .bg(ui().border)
                        .into_any_element();
                };
                let selected = level.and_then(|level| level.selected) == Some(index);
                let nested = entry.nested.is_some();
                let enabled = entry.enabled;
                let submenu = entry
                    .nested
                    .filter(|_| selected && self.menu.levels.len() > depth + 1)
                    .map(|rows| {
                        deferred(
                            div()
                                .absolute()
                                .top_0()
                                .left_full()
                                .child(anchored().child(self.menu_rows(rows, depth + 1, context))),
                        )
                        .with_priority(depth + 2)
                    });
                div()
                    .id(("entry", index))
                    .relative()
                    .flex()
                    .items_center()
                    .pl_7()
                    .pr_2()
                    .rounded(px(radius::SMALL))
                    .when(selected && enabled, |element| element.bg(ui().selected))
                    .on_hover(context.listener(move |this, entered, _, context| {
                        if *entered {
                            this.menu.select(depth, index, nested && enabled);
                            context.notify();
                        }
                    }))
                    .when_some(entry.command.filter(|_| enabled), |element, command| {
                        element.cursor_pointer()
                            .on_click(context.listener(move |this, _, window, context| {
                                this.invoke_entry(command, window, context);
                            }))
                    })
                    .child(entry_content(
                        &entry.label,
                        entry.shortcut,
                        entry.icon,
                        entry.mark,
                        enabled,
                        self.alt_held,
                    ))
                    .when(nested, |element| {
                        element.child(
                            gpui::svg()
                                .path(IconName::ChevronRight.path())
                                .size_4()
                                .text_color(ui().text_secondary),
                        )
                    })
                    .children(submenu)
                    .into_any_element()
            }))
    }

    /// The title bar: the four top-level menu triggers on a strip on the shell, then the title
    /// and window controls.
    ///
    /// A press on the bar outside a trigger closes the open menu or combo list.
    pub(super) fn render_menu_bar(&self, window: &Window, context: &mut Context<Self>) -> Div {
        div()
            .flex_none()
            .h(px(size::MENU_BAR))
            .pt(px(BAR_INSET))
            .pl_2()
            .flex()
            .items_center()
            .bg(ui().base)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, _, _, context| {
                    if this.menus_open() || this.combo.is_some() {
                        this.close_menus();
                        this.combo = None;
                        context.notify();
                    }
                }),
            )
            .child(app_mark())
            .child(self.render_menu_triggers(context))
            .child(self.render_title_controls(window, context))
    }

    /// The four top-level menu triggers (`File`, `Edit`, `View`, `Tools`).
    ///
    fn render_menu_triggers(&self, context: &mut Context<Self>) -> impl IntoElement {
        let triggers = TopMenu::ALL.into_iter().enumerate().map(|(index, which)| {
            let open = self.menu.open == Some(index);
            let hot = self.menu.hot == Some(index) && self.menu.open.is_none();
            let layer = open.then(|| {
                self.menu_layer(
                    Surface::Top(index),
                    |menu| {
                        deferred(div().absolute().left_0().top(px(DROP_OFFSET)).child(menu))
                            .with_priority(1)
                            .into_any_element()
                    },
                    context,
                )
            });
            div()
                .id(("menu-title", index))
                .relative()
                .h(px(size::CONTROL))
                .px_3()
                .flex()
                .items_center()
                .rounded_full()
                .cursor_pointer()
                .type_body()
                .text_color(if open || hot {
                    ui().text
                } else {
                    ui().text_muted
                })
                .when(open, |element| element.bg(ui().selected))
                .when(hot, |element| element.bg(ui().hover))
                .when(!open, |element| element.active(|element| element.bg(ui().pressed)))
                .child(label_with_mnemonic(which.title(), self.alt_held))
                .on_hover(context.listener(move |this, &entered, _, context| {
                    this.hover_title(index, entered);
                    context.notify();
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    context.listener(move |this, _, _, context| {
                        this.combo = None;
                        let open = (this.menu.open != Some(index)).then_some(index);
                        this.menu = MenuState::opened(open, Some(index));
                        context.stop_propagation();
                        context.notify();
                    }),
                )
                .children(layer)
        });
        div().flex().items_center().gap_1().children(triggers)
    }

    /// The open attribute popup at the pointer, kept inside the window.
    pub(super) fn render_attribute_menu(&self, context: &mut Context<Self>) -> Option<impl IntoElement> {
        let at = self.attribute_menu.as_ref()?.at;
        Some(self.menu_layer(Surface::Attribute, move |menu| at_pointer(at, menu), context))
    }

    /// The open right-click context menu at the pointer (menu 119 + Note Type submenu).
    pub(super) fn render_context_menu(&self, context: &mut Context<Self>) -> Option<impl IntoElement> {
        let at = self.context_menu?.at;
        Some(self.menu_layer(Surface::Context, move |menu| at_pointer(at, menu), context))
    }

    /// While a menu is open, a cover over the window below the header bar that closes the menu on
    /// click; the attribute popup's and context menu's covers span the header bar too.
    pub(super) fn render_menu_dismiss(&self, context: &mut Context<Self>) -> Option<impl IntoElement> {
        self.menus_open().then(|| {
            let top = if self.attribute_menu.is_some() || self.context_menu.is_some() {
                0.0
            } else {
                BAR_HEIGHT
            };
            let cover = div()
                .absolute()
                .top(px(top))
                .left_0()
                .right_0()
                .bottom_0()
                .occlude()
                .on_any_mouse_down(context.listener(|this, _, _, context| {
                    this.close_menus();
                    context.notify();
                }));
            deferred(cover).with_priority(0)
        })
    }
}

/// Side of the application icon at the left of the title bar.
const APP_MARK: f32 = 18.0;

/// The application icon, decoded once.
static APP_ICON: std::sync::LazyLock<Arc<gpui::Image>> = std::sync::LazyLock::new(|| {
    Arc::new(gpui::Image::from_bytes(
        gpui::ImageFormat::Png,
        include_bytes!("../../../assets/icon/lumina-64.png").to_vec(),
    ))
});

/// The application icon before the menu triggers, centred in a trigger-high slot.
fn app_mark() -> Div {
    div()
        .flex_none()
        .h(px(size::CONTROL))
        .px_1()
        .mr_1()
        .flex()
        .items_center()
        .child(gpui::img(Arc::clone(&APP_ICON)).size(px(APP_MARK)))
}

/// `menu` drawn above the window with its top left corner at `at`.
fn at_pointer(at: Point<Pixels>, menu: AnyElement) -> AnyElement {
    deferred(anchored().position(at).child(menu))
        .with_priority(1)
        .into_any_element()
}

/// The content of a menu row: the 16px icon column (command icon, check or bullet), the label,
/// and the shortcut right-aligned in caption type.
///
/// A checked entry with a command icon shows the icon on the selected fill; one without shows a
/// check mark. Disabled entries are muted.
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
        (Some(icon), _) => Some(icon.render(!enabled, Rgba::from(ink)).into_any_element()),
        (None, Mark::Check) => Some(
            gpui::svg()
                .path(IconName::Check.path())
                .size(px(size::ICON))
                .text_color(ink)
                .into_any_element(),
        ),
        (None, Mark::Bullet) => Some(div().size_1p5().rounded_full().bg(ink).into_any_element()),
        (None, Mark::None) => None,
    };
    let column = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(-MARK_COLUMN_REACH))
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
                .when(boxed, |frame| frame.bg(ui().accent_container))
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
        .when_some(shortcut, |row, shortcut| {
            row.child(div().type_caption().tabular().child(shortcut))
        })
}

/// `label`, with the letter its mnemonic marks underlined while `underline` is on: Windows shows
/// the underlines once Alt is pressed, and the tables drop the `&` that marks them.
fn label_with_mnemonic(label: &str, underline: bool) -> AnyElement {
    let marked = underline.then(|| crate::menus::mnemonic(label)).flatten();
    let Some(marked) = marked else {
        return div().child(label.to_owned()).into_any_element();
    };
    let Some(at) = label
        .char_indices()
        .find(|&(_, c)| c.eq_ignore_ascii_case(&marked))
        .map(|(at, _)| at)
    else {
        return div().child(label.to_owned()).into_any_element();
    };
    let end = at + marked.len_utf8();
    let (before, rest) = label.split_at(at);
    let (marked, after) = rest.split_at(end - at);
    crate::chrome::row()
        .whitespace_nowrap()
        .children((!before.is_empty()).then(|| div().child(before.to_owned())))
        .child(div().underline().child(marked.to_owned()))
        .children((!after.is_empty()).then(|| div().child(after.to_owned())))
        .into_any_element()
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
    use super::TopMenu;
    use crate::menus::{Item, main_menu};

    const CRASH_APP_ID: u16 = 33056;

    #[test]
    fn consolidated_top_bar_has_four_menus_without_deep_submenus() {
        assert_eq!(TopMenu::ALL.len(), 4);
        assert_eq!(TopMenu::File.title(), "File");
        assert_eq!(TopMenu::Edit.title(), "Edit");
        assert_eq!(TopMenu::View.title(), "View");
        assert_eq!(TopMenu::Tools.title(), "Tools");

        // Every original menu folded into a submenu (Insert, Transform, Play, Help
        // without DEBUG) must stay flat so depth never exceeds one nested menu.
        let menus = main_menu();
        for index in [2, 3, 6, 8] {
            for item in menus[index].items {
                if let Item::Submenu { items, .. } = item {
                    assert!(
                        matches!(
                            items,
                            [Item::Command {
                                id: CRASH_APP_ID,
                                ..
                            }]
                        ),
                        "unexpected nested submenu in menu {index}",
                    );
                }
            }
        }
    }

    #[test]
    fn import_submenu_exposes_all_formats_with_exact_extensions() {
        use super::{Command, ImportFormat, Row, Shell};

        assert_eq!(ImportFormat::Chunithm.extensions(), &["c2s"]);
        assert_eq!(ImportFormat::Sus.extensions(), &["sus"]);
        assert_eq!(
            ImportFormat::Sekai.extensions(),
            &["usc", "sus", "json", "gz"]
        );
        assert_eq!(ImportFormat::Sonolus.extensions(), &["json", "gz", "scp"]);
        assert_eq!(ImportFormat::Umiguri.extensions(), &["mgxc", "mgcf", "ugc"]);

        let Row::Entry(entry) = Shell::import_submenu_row() else {
            panic!("import submenu must be an entry");
        };
        let nested = entry.nested.expect("import submenu must have nested rows");
        let items: Vec<(&str, Option<Command>)> = nested
            .iter()
            .filter_map(|r| match r {
                Row::Entry(e) => Some((e.label.as_ref(), e.command)),
                Row::Separator => None,
            })
            .collect();
        assert_eq!(items.len(), 5);
        assert_eq!(
            items[0],
            (
                "CHUNITHM (.c2s)",
                Some(Command::ImportFormat(ImportFormat::Chunithm))
            )
        );
        assert_eq!(
            items[1],
            ("SUS (.sus)", Some(Command::ImportFormat(ImportFormat::Sus)))
        );
        assert_eq!(
            items[2],
            (
                "Project SEKAI (.usc, .sus)",
                Some(Command::ImportFormat(ImportFormat::Sekai))
            )
        );
        assert_eq!(
            items[3],
            (
                "Sonolus (.json, .gz, .scp)",
                Some(Command::ImportFormat(ImportFormat::Sonolus))
            )
        );
        assert_eq!(
            items[4],
            (
                "UMIGURI / Margrete (.mgxc, .mgcf, .ugc)",
                Some(Command::ImportFormat(ImportFormat::Umiguri))
            )
        );

        // Verify File menu source resource contains the replaced Import slot (32782) and dropped New Window (33024).
        let file_items = super::main_menu()[0].items;
        assert!(
            file_items
                .iter()
                .any(|it| matches!(it, super::Item::Command { id: 32782, .. }))
        );
        assert!(
            file_items
                .iter()
                .any(|it| matches!(it, super::Item::Command { id: 33024, .. }))
        );
    }
}
