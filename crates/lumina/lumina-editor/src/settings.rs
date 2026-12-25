//! The preferences Lumina keeps between runs, and its list of recent files.
//!
//! Settings are stored as an INI file ([`profile_file`], `config.ini`) in Lumina's config folder
//! (`$XDG_CONFIG_HOME/lumina`, or `~/.config/lumina`, see [`data_directory`]).

// Rust guideline compliant 2026-10-09

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// The configuration file name in [`data_directory`].
pub(crate) const CONFIG_FILE: &str = "config.ini";

/// The file of the profile in the data folder (`config.ini`).
pub(crate) const fn profile_file() -> &'static str {
    CONFIG_FILE
}

/// The registry key of the preferences.
const SETTINGS: &str = "Settings";
/// The section of the embedded UMIGURI game settings.
const UMIGURI: &str = "Umiguri";
/// The registry key of the recent files, MFC's `CRecentFileList`, with values `File1`, `File2`…
const RECENT_FILES: &str = "Recent File List";
/// The registry key of the message boxes whose "Don't show this message again" box was ticked,
/// a value of 1 named by each box's GUID (`CWinAppEx::GetInt`, under its `Workspace` key).
const DONT_SHOW: &str = "Workspace\\DontShowMeThisDialogAgain";
/// The GUID of the notice that a new chart plays without its music (`FUN_1400e1640`).
const UNSAVED_NOTICE: &str = "{2C5E29DA-E20F-4E21-AC44-61FC29AEFB6A}";
/// What `ConfVersion` is written as. Margrete reads 0 when the key is missing, which makes its
/// main window start with the default layout of the toolbars.
const CONFIGURATION_VERSION: i32 = 1;
/// Toolbars whose visibility is kept in `ToolbarsShown`.
const TOOLBARS: usize = 4;
/// Entries of File > Open Recent when `MRUFiles` is missing.
const DEFAULT_MRU_FILES: i32 = 10;
/// Each play volume when its key is missing.
const DEFAULT_PLAY_VOLUME: i32 = 10;
/// Songs the Chart Browser remembers as recently opened.
const MAX_CHART_BROWSER_RECENT: usize = 30;
/// Characters of the `/...` that stands for the folders left out of a shortened path, and of the
/// `/.../` when the file name follows it directly.
const ELLIPSIS_LENGTH: usize = 4;
const ELLIPSIS_AND_SEPARATOR_LENGTH: usize = 5;
/// Directories [`find_app_directory`] looks at: the start and up to 4 parents.
const APP_DIRECTORY_SEARCH_DEPTH: usize = 5;

/// The preferences, with the defaults Margrete reads when a key is missing.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the flags are Margrete's own preferences, each a key of its own"
)]
pub(crate) struct Settings {
    /// `ConfVersion`, 0 on the first run.
    pub configuration_version: i32,
    /// `LockToolbars`: the toolbars cannot be moved.
    pub lock_toolbars: bool,
    /// `PlaybackRate`: the position of the play speed control.
    pub playback_rate: i32,
    /// `MRUFiles`: how many recent files File > Open Recent lists, from 1 to 16 in the
    /// Preferences dialog.
    pub mru_files: i32,
    /// `PrettyUgc`: export `.ugc` pretty printed.
    pub pretty_ugc: bool,
    /// `EnableAntialias`.
    pub enable_antialias: bool,
    /// `GhostNote`.
    pub ghost_note: bool,
    /// `ForceFixedJudgment`.
    pub force_fixed_judgment: bool,
    /// `ConvertNextChart`: the remembered answer to the compatibility question, 0 to ask, 1 to
    /// convert and anything else to leave the chart alone.
    pub convert_next_chart: i32,
    /// `DefaultNotesDesigner`: the designer of a new chart.
    pub default_notes_designer: String,
    /// `UmiguriAppDir`: the folder of UMIGURI.
    pub umiguri_app_directory: String,
    /// `PlayVolumeBGM`.
    pub play_volume_bgm: i32,
    /// `PlayVolumeNote`.
    pub play_volume_note: i32,
    /// `PlayVolumeMet`.
    pub play_volume_met: i32,
    /// `PlayHighPerformance`.
    pub play_high_performance: bool,
    /// `PlayHighResTimer`.
    pub play_high_resolution_timer: bool,
    /// `LastProofreadItems`, a binary value.
    pub last_proofread_items: Vec<u8>,
    /// `LastProofreadTemplateIndex`.
    pub last_proofread_template_index: i32,
    /// The notice that a new chart plays without its music is not shown again.
    pub hide_unsaved_notice: bool,
    /// The recent files, most recent first, as many as `mru_files` said when the program
    /// started.
    pub recent_files: Vec<String>,
    /// Embedded UMIGURI in-game settings (note speed, mirror, timing, field wall/lines, SE volumes, keymap).
    pub umiguri: lumina_play_settings::PlaySettings,
    /// Last custom snap numerator entered in the Snap grid interval dialog.
    pub custom_snap_numerator: String,
    /// Last custom snap denominator entered in the Snap grid interval dialog.
    pub custom_snap_denominator: String,
    /// Last active snap tick interval (0 means editor default).
    pub snap_tick: i32,
    /// `BrushPattern`, `BrushStep`, `BrushTaper`, `BrushMirrored` and `BrushReplace`: the note
    /// brush's settings (port only).
    pub brush: crate::brush::Brush,
    /// `DockLayout`: the docking layout of the chart view and the panes, as the shell's dock
    /// encodes it; empty for the default layout. Margrete keeps its layout in MFC's `Workspace`
    /// key; the port keeps it here.
    pub dock_layout: String,
    /// `SekaiDockLayout`: the docking layout of the Project SEKAI editor, as `DockLayout` is
    /// written; empty for its default layout (port only).
    pub sekai_dock_layout: String,
    pub sonolus_dock_layout: String,
    pub umiguri_dock_layout: String,
    /// `EditorGame`: the game the chart view edits, 0 for CHUNITHM, 1 for Project SEKAI, 2 for UMIGURI and 3 for Sonolus
    /// (port only).
    pub editor_game: i32,
    /// Which of the four toolbars are shown (`ToolbarsShown`); `LockToolbars` keeps them so.
    pub toolbars_shown: [bool; TOOLBARS],
    /// `Theme`: the colour scheme, 0 for the dark one and 1 for the light one (port only).
    pub theme: i32,
    pub chart_browser_favorites: Vec<u32>,
    pub chart_browser_recent: Vec<u32>,
    pub chart_browser_local_directory: String,
    pub sekai_skin_mode: i32,
    pub sekai_data_directory: String,
}

impl Default for Settings {
    /// The values Margrete reads from an empty registry key (`FUN_1400bf290`).
    fn default() -> Self {
        Self {
            configuration_version: 0,
            lock_toolbars: false,
            playback_rate: 0,
            mru_files: DEFAULT_MRU_FILES,
            pretty_ugc: false,
            enable_antialias: true,
            ghost_note: false,
            force_fixed_judgment: true,
            convert_next_chart: 0,
            default_notes_designer: String::new(),
            umiguri_app_directory: String::new(),
            play_volume_bgm: DEFAULT_PLAY_VOLUME,
            play_volume_note: DEFAULT_PLAY_VOLUME,
            play_volume_met: DEFAULT_PLAY_VOLUME,
            play_high_performance: true,
            play_high_resolution_timer: false,
            last_proofread_items: Vec::new(),
            last_proofread_template_index: 0,
            hide_unsaved_notice: false,
            recent_files: Vec::new(),
            umiguri: lumina_play_settings::PlaySettings::default(),
            custom_snap_numerator: "1".into(),
            custom_snap_denominator: "4".into(),
            snap_tick: 0,
            brush: crate::brush::Brush::default(),
            dock_layout: String::new(),
            sekai_dock_layout: String::new(),
            sonolus_dock_layout: String::new(),
            umiguri_dock_layout: String::new(),
            editor_game: 0,
            toolbars_shown: [true; TOOLBARS],
            theme: 0,
            chart_browser_favorites: Vec::new(),
            chart_browser_recent: Vec::new(),
            chart_browser_local_directory: String::new(),
            sekai_skin_mode: 0,
            sekai_data_directory: String::new(),
        }
    }
}

impl Settings {
    /// Reads the profile in `directory`, or gives the defaults when there is none.
    ///
    /// # Errors
    ///
    /// Returns the error of reading the file, other than its absence.
    pub fn load(directory: &Path) -> io::Result<Self> {
        match fs::read_to_string(directory.join(profile_file())) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    /// Writes the profile to `directory`, creating the folder when needed.
    ///
    /// # Errors
    ///
    /// Returns the error of creating the folder or writing the file.
    pub fn save(&self, directory: &Path) -> io::Result<()> {
        fs::create_dir_all(directory)?;
        crate::shell::replace_file(&directory.join(profile_file()), self.to_text().as_bytes())
    }

    /// The settings in the text of a profile. A key that is missing or not a number where one
    /// is expected reads as its default, as `GetProfileInt` gives.
    fn parse(text: &str) -> Self {
        let profile = Profile::parse(text);
        let defaults = Self::default();
        let integer = |key, default| {
            profile
                .get(SETTINGS, key)
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(default)
        };
        let flag = |key, default: bool| integer(key, i32::from(default)) != 0;
        let string = |key| profile.get(SETTINGS, key).unwrap_or_default().to_owned();
        // The docking layout and the toolbars, as comma-separated lists of numbers.
        let numbers = |key: &str| -> Vec<i32> {
            profile
                .get(SETTINGS, key)
                .map(|text| {
                    text.split(',')
                        .filter_map(|value| value.trim().parse().ok())
                        .collect()
                })
                .unwrap_or_default()
        };
        let shown: Vec<i32> = numbers("ToolbarsShown");
        let mru_files = integer("MRUFiles", defaults.mru_files);
        // MFC's `CRecentFileList::ReadList` reads `File1` to `FileN`, N being the count at start.
        let recent_files = (1..=mru_files)
            .filter_map(|n| profile.get(RECENT_FILES, &format!("File{n}")))
            .filter(|path| !path.is_empty())
            .map(str::to_owned)
            .collect();
        Self {
            configuration_version: integer("ConfVersion", defaults.configuration_version),
            lock_toolbars: flag("LockToolbars", defaults.lock_toolbars),
            playback_rate: integer("PlaybackRate", defaults.playback_rate),
            mru_files,
            pretty_ugc: flag("PrettyUgc", defaults.pretty_ugc),
            enable_antialias: flag("EnableAntialias", defaults.enable_antialias),
            ghost_note: flag("GhostNote", defaults.ghost_note),
            force_fixed_judgment: flag("ForceFixedJudgment", defaults.force_fixed_judgment),
            convert_next_chart: integer("ConvertNextChart", defaults.convert_next_chart),
            default_notes_designer: string("DefaultNotesDesigner"),
            umiguri_app_directory: string("UmiguriAppDir"),
            play_volume_bgm: integer("PlayVolumeBGM", defaults.play_volume_bgm),
            play_volume_note: integer("PlayVolumeNote", defaults.play_volume_note),
            play_volume_met: integer("PlayVolumeMet", defaults.play_volume_met),
            play_high_performance: flag("PlayHighPerformance", defaults.play_high_performance),
            play_high_resolution_timer: flag("PlayHighResTimer", defaults.play_high_resolution_timer),
            last_proofread_items: profile
                .get(SETTINGS, "LastProofreadItems")
                .and_then(from_hex)
                .unwrap_or_default(),
            last_proofread_template_index: integer(
                "LastProofreadTemplateIndex",
                defaults.last_proofread_template_index,
            ),
            hide_unsaved_notice: profile
                .get(DONT_SHOW, UNSAVED_NOTICE)
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or(0)
                != 0,
            recent_files,
            umiguri: lumina_play_settings::PlaySettings::parse_from(|k| profile.get(UMIGURI, k)),
            custom_snap_numerator: {
                let s = string("CustomSnapNumerator");
                if s.is_empty() {
                    defaults.custom_snap_numerator
                } else {
                    s
                }
            },
            custom_snap_denominator: {
                let s = string("CustomSnapDenominator");
                if s.is_empty() {
                    defaults.custom_snap_denominator
                } else {
                    s
                }
            },
            snap_tick: integer("SnapTick", defaults.snap_tick),
            brush: crate::brush::Brush {
                pattern: crate::brush::Pattern::from_index(integer("BrushPattern", 0)),
                step: integer("BrushStep", defaults.brush.step).clamp(1, crate::brush::MAX_STEP),
                taper: flag("BrushTaper", defaults.brush.taper),
                mirrored: flag("BrushMirrored", defaults.brush.mirrored),
                replace: flag("BrushReplace", defaults.brush.replace),
            },
            dock_layout: string("DockLayout"),
            sekai_dock_layout: string("SekaiDockLayout"),
            sonolus_dock_layout: string("SonolusDockLayout"),
            umiguri_dock_layout: string("UmiguriDockLayout"),
            editor_game: integer("EditorGame", defaults.editor_game),
            toolbars_shown: std::array::from_fn(|index| {
                shown.get(index).is_none_or(|&value| value != 0)
            }),
            theme: integer("Theme", defaults.theme),
            chart_browser_favorites: parse_u32_list(&string("ChartBrowserFavorites")),
            chart_browser_recent: parse_u32_list(&string("ChartBrowserRecent")),
            chart_browser_local_directory: string("ChartBrowserLocalDir"),
            sekai_skin_mode: integer("SekaiSkinMode", defaults.sekai_skin_mode),
            sekai_data_directory: string("SekaiDataDir"),
        }
    }

    /// The text of the profile, with the keys in the order Margrete writes them.
    fn to_text(&self) -> String {
        let ints = [
            ("ConfVersion", CONFIGURATION_VERSION),
            ("LockToolbars", i32::from(self.lock_toolbars)),
            ("PlaybackRate", self.playback_rate),
            ("MRUFiles", self.mru_files),
            ("PrettyUgc", i32::from(self.pretty_ugc)),
            ("EnableAntialias", i32::from(self.enable_antialias)),
            ("GhostNote", i32::from(self.ghost_note)),
            ("ForceFixedJudgment", i32::from(self.force_fixed_judgment)),
            ("ConvertNextChart", self.convert_next_chart),
        ];
        let mut text = format!("[{SETTINGS}]\n");
        for (key, value) in ints {
            writeln!(text, "{key}={value}").expect("writing to a String cannot fail");
        }
        writeln!(text, "DefaultNotesDesigner={}", self.default_notes_designer)
            .expect("writing to a String cannot fail");
        writeln!(text, "UmiguriAppDir={}", self.umiguri_app_directory)
            .expect("writing to a String cannot fail");
        let ints = [
            ("PlayVolumeBGM", self.play_volume_bgm),
            ("PlayVolumeNote", self.play_volume_note),
            ("PlayVolumeMet", self.play_volume_met),
            ("PlayHighPerformance", i32::from(self.play_high_performance)),
            ("PlayHighResTimer", i32::from(self.play_high_resolution_timer)),
        ];
        for (key, value) in ints {
            writeln!(text, "{key}={value}").expect("writing to a String cannot fail");
        }
        writeln!(
            text,
            "LastProofreadItems={}",
            to_hex(&self.last_proofread_items)
        )
        .expect("writing to a String cannot fail");
        writeln!(
            text,
            "LastProofreadTemplateIndex={}",
            self.last_proofread_template_index
        )
        .expect("writing to a String cannot fail");
        if self.snap_tick > 0 {
            writeln!(text, "SnapTick={}", self.snap_tick).expect("writing to a String cannot fail");
        }
        if self.custom_snap_numerator != "1" || self.custom_snap_denominator != "4" {
            writeln!(text, "CustomSnapNumerator={}", self.custom_snap_numerator)
                .expect("writing to a String cannot fail");
            writeln!(
                text,
                "CustomSnapDenominator={}",
                self.custom_snap_denominator
            )
            .expect("writing to a String cannot fail");
        }
        let brush = self.brush;
        let ints = [
            (
                "BrushPattern",
                i32::try_from(brush.pattern.index()).unwrap_or(0),
            ),
            ("BrushStep", brush.step),
            ("BrushTaper", i32::from(brush.taper)),
            ("BrushMirrored", i32::from(brush.mirrored)),
            ("BrushReplace", i32::from(brush.replace)),
        ];
        for (key, value) in ints {
            writeln!(text, "{key}={value}").expect("writing to a String cannot fail");
        }
        let list = |values: &[String]| values.join(",");
        let toolbars: Vec<String> = self
            .toolbars_shown
            .iter()
            .map(|shown| i32::from(*shown).to_string())
            .collect();
        writeln!(text, "DockLayout={}", self.dock_layout).expect("writing to a String cannot fail");
        writeln!(text, "SekaiDockLayout={}", self.sekai_dock_layout)
            .expect("writing to a String cannot fail");
        writeln!(text, "SonolusDockLayout={}", self.sonolus_dock_layout)
            .expect("writing to a String cannot fail");
        writeln!(text, "UmiguriDockLayout={}", self.umiguri_dock_layout)
            .expect("writing to a String cannot fail");
        writeln!(text, "EditorGame={}", self.editor_game).expect("writing to a String cannot fail");
        writeln!(text, "ToolbarsShown={}", list(&toolbars))
            .expect("writing to a String cannot fail");
        writeln!(text, "Theme={}", self.theme).expect("writing to a String cannot fail");
        if !self.chart_browser_favorites.is_empty() {
            writeln!(
                text,
                "ChartBrowserFavorites={}",
                format_u32_list(&self.chart_browser_favorites)
            )
            .expect("writing to a String cannot fail");
        }
        if !self.chart_browser_recent.is_empty() {
            writeln!(
                text,
                "ChartBrowserRecent={}",
                format_u32_list(&self.chart_browser_recent)
            )
            .expect("writing to a String cannot fail");
        }
        if !self.chart_browser_local_directory.is_empty() {
            writeln!(
                text,
                "ChartBrowserLocalDir={}",
                self.chart_browser_local_directory
            )
            .expect("writing to a String cannot fail");
        }
        writeln!(text, "SekaiSkinMode={}", self.sekai_skin_mode)
            .expect("writing to a String cannot fail");
        if !self.sekai_data_directory.is_empty() {
            writeln!(text, "SekaiDataDir={}", self.sekai_data_directory)
                .expect("writing to a String cannot fail");
        }
        writeln!(text, "\n[{RECENT_FILES}]").expect("writing to a String cannot fail");
        for (n, path) in self.recent_files.iter().enumerate() {
            writeln!(text, "File{}={path}", n + 1).expect("writing to a String cannot fail");
        }
        // Margrete writes the value only when the box is ticked and never removes it.
        if self.hide_unsaved_notice {
            writeln!(text, "\n[{DONT_SHOW}]\n{UNSAVED_NOTICE}=1")
                .expect("writing to a String cannot fail");
        }
        text.push('\n');
        text.push_str(&self.umiguri.to_ini_section());
        text
    }
}

/// How many characters a recent file shows in the menu, MFC's `nMaxDispLen` (`FUN_140167924`).
const RECENT_FILE_LENGTH: usize = 30;

impl Settings {
    /// Puts `path` first in the recent files, keeping at most `count` (MFC's
    /// `CRecentFileList::Add`, called when a document gets its file on Open, Save and Save As).
    pub fn add_recent_file(&mut self, path: &str, count: usize) {
        self.recent_files.retain(|recent| recent != path);
        self.recent_files.insert(0, path.to_owned());
        self.recent_files.truncate(count);
    }

    pub fn add_chart_browser_recent(&mut self, song_id: u32) {
        self.chart_browser_recent.retain(|&id| id != song_id);
        self.chart_browser_recent.insert(0, song_id);
        self.chart_browser_recent.truncate(MAX_CHART_BROWSER_RECENT);
    }

    pub fn toggle_chart_browser_favorite(&mut self, song_id: u32) -> bool {
        if let Some(position) = self
            .chart_browser_favorites
            .iter()
            .position(|&id| id == song_id)
        {
            self.chart_browser_favorites.remove(position);
            false
        } else {
            self.chart_browser_favorites.push(song_id);
            true
        }
    }
}

fn parse_u32_list(raw: &str) -> Vec<u32> {
    raw.split(',')
        .filter_map(|s| s.trim().parse::<u32>().ok())
        .collect()
}

fn format_u32_list(values: &[u32]) -> String {
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// The menu entry of the recent file `path` at `index`: its number and the path, by its name
/// alone when it is in the folder `current`, shortened to [`RECENT_FILE_LENGTH`] characters
/// (MFC's `CRecentFileList::GetDisplayName` and `UpdateMenu`). MFC makes the number the
/// mnemonic, which the port does not show.
pub(crate) fn recent_file_label(index: usize, path: &str, current: Option<&Path>) -> String {
    let path = Path::new(path);
    let shown = match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) if Some(folder) == current => {
            name.to_string_lossy().into_owned()
        }
        _ => path.to_string_lossy().into_owned(),
    };
    format!("{} {}", index + 1, abbreviate(&shown, RECENT_FILE_LENGTH))
}

/// `path` shortened to `max` characters as MFC's `AfxAbbreviatePath` does: the root and the
/// first folder, "/...", and as many of the last folders as fit before the file name, or the
/// file name alone when even one does not fit. A Windows path starts from a drive (`C:\charts`),
/// a Linux path from `/` (`/home`).
fn abbreviate(path: &str, max: usize) -> String {
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= max {
        return path.to_owned();
    }
    let name_at = chars.iter().rposition(|&c| c == '/').map_or(0, |at| at + 1);
    let name: String = chars[name_at..].iter().collect();
    let next_separator = |from: usize| (from + 1..chars.len()).find(|&at| chars[at] == '/');
    // The separator after the root, and after the first folder when the file is not in the root.
    let root = (chars.first() == Some(&'/')).then_some(0);
    let volume = root.and_then(|root| {
        if name_at > root + 1 {
            next_separator(root)
        } else {
            Some(root)
        }
    });
    let Some(volume) = volume.filter(|&volume| volume + ELLIPSIS_AND_SEPARATOR_LENGTH + name.chars().count() <= max) else {
        return name;
    };
    let mut rest = volume;
    while volume + ELLIPSIS_LENGTH + (chars.len() - rest) > max {
        let Some(next) = next_separator(rest) else {
            return name;
        };
        rest = next;
    }
    let head: String = chars[..volume].iter().collect();
    let tail: String = chars[rest..].iter().collect();
    format!("{head}/...{tail}")
}

/// Base XDG config folder (`$XDG_CONFIG_HOME`, or `~/.config` when unset).
fn xdg_config_home() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|directory| !directory.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .filter(|directory| !directory.is_empty())
                .map(|home| PathBuf::from(home).join(".config"))
        })
}

/// Lumina's config folder: `$XDG_CONFIG_HOME/lumina` (falling back to `~/.config/lumina`), or
/// the `config` folder next to the program when neither environment variable is set.
pub(crate) fn data_directory() -> PathBuf {
    match xdg_config_home() {
        Some(base) => base.join("lumina"),
        None => env::current_exe()
            .ok()
            .and_then(|executable| executable.parent().map(|directory| directory.join("config")))
            .unwrap_or_default(),
    }
}

/// One-time migration from the legacy `$XDG_CONFIG_HOME/inonote/Margrete` folder into `target`.
///
/// Only runs when `target/config.ini` does not exist yet so existing Lumina configs are never
/// overwritten.
pub(crate) fn migrate_legacy_config(target: &Path) {
    let Some(base) = xdg_config_home() else {
        return;
    };
    let legacy = base.join("inonote").join("Margrete");
    migrate_legacy_from(&legacy, target);
}

fn migrate_legacy_from(legacy: &Path, target: &Path) {
    if legacy == target || !legacy.is_dir() || target.join(CONFIG_FILE).exists() {
        return;
    }
    // Prefer the language-matched or en_US INI, otherwise the most recently modified Margrete2_*.ini.
    let legacy_ini = [
        legacy.join(format!("Margrete2_{}.ini", crate::i18n::code())),
        legacy.join("Margrete2_en_US.ini"),
    ]
    .into_iter()
    .find(|path| path.is_file())
    .or_else(|| {
        fs::read_dir(legacy)
            .ok()?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_file()
                    && path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("Margrete2_") && name.ends_with(".ini"))
            })
            .max_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok())
    });
    let Some(source_ini) = legacy_ini else {
        return;
    };
    if fs::create_dir_all(target).is_err() {
        return;
    }
    fs::copy(&source_ini, target.join(CONFIG_FILE)).ok();
    for auxiliary in ["chart_browser_library.json", "conf", "update_channel"] {
        let source = legacy.join(auxiliary);
        let destination = target.join(auxiliary);
        if source.is_file() && !destination.exists() {
            fs::copy(source, destination).ok();
        }
    }
}

/// The folder Margrete keeps its `data`, `i18n` and `scripts` in: the program's
/// folder (`FUN_140095950`).
///
/// The port reads `$LUMINA_APP_DIR` first, then checks the executable's folder and its
/// ancestors (plus the current working directory and its ancestors) for a folder containing
/// `data/tap.wav`, so a dev build under `lumina/target/debug` automatically finds the
/// shipped Margrete assets in the parent folder.
pub(crate) fn app_directory() -> PathBuf {
    if let Some(directory) = env::var_os("LUMINA_APP_DIR").filter(|directory| !directory.is_empty()) {
        return PathBuf::from(directory);
    }
    let exe_directory = env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(Path::to_path_buf));
    if let Some(found) = exe_directory.as_deref().and_then(find_app_directory) {
        return found;
    }
    if let Ok(current_directory) = env::current_dir()
        && let Some(found) = find_app_directory(&current_directory)
    {
        return found;
    }
    exe_directory.unwrap_or_default()
}

/// Walks `start` and up to 4 parent directories looking for a Margrete program directory
/// containing `data/tap.wav` (or `data/met2.wav` / `data/note_icons.png`).
fn find_app_directory(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .take(APP_DIRECTORY_SEARCH_DEPTH)
        .find(|directory| {
            let data = directory.join("data");
            data.join("tap.wav").is_file()
                || data.join("met2.wav").is_file()
                || data.join("note_icons.png").is_file()
        })
        .map(Path::to_path_buf)
}

/// The values of an INI text by section and key. Lines that are neither a `[section]` nor a
/// `key=value` are skipped, and a later value of a key replaces an earlier one.
#[derive(Debug, Default)]
pub(crate) struct Profile<'a> {
    values: HashMap<(&'a str, &'a str), &'a str>,
}

impl<'a> Profile<'a> {
    pub(crate) fn parse(text: &'a str) -> Self {
        let mut values = HashMap::new();
        let mut section = "";
        for line in text.lines() {
            if let Some(name) = line
                .trim()
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
            {
                section = name;
            } else if let Some((key, value)) = line.split_once('=') {
                values.insert((section, key.trim()), value);
            }
        }
        Self { values }
    }

    pub(crate) fn get(&self, section: &str, key: &str) -> Option<&'a str> {
        self.values.get(&(section, key)).copied()
    }
}

/// `bytes` as upper-case hex, two digits each.
fn to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            write!(text, "{byte:02X}").expect("writing to a String cannot fail");
            text
        })
}

/// The bytes of a hex text, or `None` when it is not one.
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| {
            text.get(at..at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        CONFIG_FILE, Settings, abbreviate, data_directory, find_app_directory, migrate_legacy_from,
        profile_file, recent_file_label,
    };

    #[test]
    fn an_empty_profile_gives_margretes_defaults() {
        let settings = Settings::parse("");
        assert_eq!(settings, Settings::default());
        assert_eq!(settings.mru_files, 10);
        assert!(
            settings.enable_antialias
                && settings.force_fixed_judgment
                && settings.play_high_performance
        );
        assert_eq!(
            (
                settings.play_volume_bgm,
                settings.play_volume_note,
                settings.play_volume_met
            ),
            (10, 10, 10)
        );
    }

    #[test]
    fn written_settings_read_back_the_same() {
        let settings = Settings {
            configuration_version: 1,
            lock_toolbars: true,
            playback_rate: 7,
            mru_files: 3,
            convert_next_chart: 2,
            default_notes_designer: "Designer = name".into(),
            last_proofread_items: vec![0, 1, 0xab],
            hide_unsaved_notice: true,
            recent_files: vec!["/charts/a.mgxc".into(), "/charts/b.mgxc".into()],
            dock_layout: "row(0.7500:[0:chart],0.2500:[1:wave,notes])".into(),
            toolbars_shown: [true, false, true, true],
            theme: 1,
            umiguri: lumina_play_settings::PlaySettings {
                scroll_speed: 1050,
                mirror: true,
                auto_play: true,
                field_wall: 4,
                volume_tap: 7,
                ..lumina_play_settings::PlaySettings::default()
            },
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&settings.to_text()), settings);
    }

    #[test]
    fn configuration_version_is_always_written_as_1() {
        assert!(Settings::default().to_text().contains("\nConfVersion=1\n"));
    }

    #[test]
    fn recent_files_beyond_the_count_and_empty_entries_are_dropped() {
        let text =
            "[Settings]\nMRUFiles=2\n[Recent File List]\nFile1=\nFile2=/b.mgxc\nFile3=/c.mgxc\n";
        assert_eq!(Settings::parse(text).recent_files, ["/b.mgxc"]);
    }

    #[test]
    fn a_value_that_is_not_a_number_reads_as_the_default() {
        let settings = Settings::parse(
            "[Settings]\nMRUFiles=many\nEnableAntialias=0\nLastProofreadItems=xyz\n",
        );
        assert_eq!(settings.mru_files, 10);
        assert!(!settings.enable_antialias);
        assert_eq!(settings.last_proofread_items, Vec::<u8>::new());
    }

    #[test]
    fn long_paths_are_shortened_as_mfc_does() {
        // The cases of research/wine/shots/orig-open-recent.png as Linux paths. The root is "/" where
        // Windows has "C:\", so one more folder fits after "/...".
        assert_eq!(
            abbreviate(
                "/home/very long folder name here/another folder/song.mgxc",
                30
            ),
            "/home/.../song.mgxc"
        );
        assert_eq!(
            abbreviate("/x/y/z/w/v/u/t/s/r/q/p/o/n/m/l/k/chart.mgxc", 30),
            "/x/.../p/o/n/m/l/k/chart.mgxc"
        );
        assert_eq!(
            abbreviate("/c/a_file_name_longer_than_thirty_chars_xx.mgxc", 30),
            "a_file_name_longer_than_thirty_chars_xx.mgxc"
        );
        assert_eq!(abbreviate("/c/a.mgxc", 30), "/c/a.mgxc");
    }

    #[test]
    fn a_recent_file_in_the_current_folder_shows_its_name() {
        let here = std::path::Path::new("/c/game");
        assert_eq!(
            recent_file_label(4, "/c/game/here.mgxc", Some(here)),
            "5 here.mgxc"
        );
        assert_eq!(
            recent_file_label(9, "/c/b10.mgxc", Some(here)),
            "10 /c/b10.mgxc"
        );
    }

    #[test]
    fn an_added_recent_file_goes_first_once() {
        let mut settings = Settings {
            recent_files: vec!["/a".into(), "/b".into(), "/c".into()],
            ..Settings::default()
        };
        settings.add_recent_file("/c", 3);
        assert_eq!(settings.recent_files, ["/c", "/a", "/b"]);
        settings.add_recent_file("/d", 3);
        assert_eq!(settings.recent_files, ["/d", "/c", "/a"]);
    }

    #[test]
    fn save_then_load_round_trips_through_the_file() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/test-scratch/settings-round-trip");
        std::fs::remove_dir_all(&directory).ok();
        assert_eq!(
            Settings::load(&directory).expect("a missing profile reads as the defaults"),
            Settings::default()
        );
        let settings = Settings {
            configuration_version: 1,
            convert_next_chart: 1,
            ..Settings::default()
        };
        settings.save(&directory).expect("saves");
        assert!(directory.join(profile_file()).is_file());
        assert_eq!(Settings::load(&directory).expect("loads"), settings);
        std::fs::remove_dir_all(&directory).ok();
    }

    #[test]
    fn find_app_directory_discovers_ancestor_with_data_samples() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/test-scratch/find-app-dir");
        let nested = root.join("lumina/target/debug");
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(root.join("data")).expect("create data dir");
        std::fs::create_dir_all(&nested).expect("create nested dir");
        std::fs::write(root.join("data/tap.wav"), b"RIFF").expect("write marker");
        assert_eq!(find_app_directory(&nested), Some(root.clone()));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn config_uses_xdg_lumina_config_ini_and_migrates_legacy_once() {
        assert_eq!(profile_file(), "config.ini");
        assert_eq!(
            data_directory().file_name().and_then(|name| name.to_str()),
            Some("lumina")
        );

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../target/test-scratch/settings-migrate");
        let legacy = root.join("legacy");
        let target = root.join("lumina");
        std::fs::remove_dir_all(&root).ok();
        std::fs::create_dir_all(&legacy).expect("create legacy dir");
        std::fs::write(
            legacy.join("Margrete2_en_US.ini"),
            "[Umiguri]\nChunithmDataDir=/games/chuni\n",
        )
        .expect("write legacy ini");

        migrate_legacy_from(&legacy, &target);
        assert!(target.join(CONFIG_FILE).is_file());
        let loaded = Settings::load(&target).expect("loads migrated config");
        assert_eq!(loaded.umiguri.chunithm_data_directory, "/games/chuni");

        // Never overwrites an already-migrated config.ini.
        let updated = Settings {
            umiguri: lumina_play_settings::PlaySettings {
                chunithm_data_directory: "/games/new-chuni".into(),
                ..lumina_play_settings::PlaySettings::default()
            },
            ..loaded
        };
        updated.save(&target).expect("saves updated config");
        migrate_legacy_from(&legacy, &target);
        let reloaded = Settings::load(&target).expect("reloads updated config");
        assert_eq!(reloaded.umiguri.chunithm_data_directory, "/games/new-chuni");
        std::fs::remove_dir_all(&root).ok();
    }
}
