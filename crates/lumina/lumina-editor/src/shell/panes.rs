//! The docking workspace around the chart view: Proofread, Front View, Waveform, Visible Notes,
//! and the port's own Overview and UMIGURI play view; in the Project SEKAI mode, the editor's
//! Library, Preview and Inspector around its timeline. Each game keeps a layout of its own.
//!
//! Margrete's frame creates the four `CDockablePane`s in `FUN_1400e9370`: Proofread and Front
//! View along the bottom, Waveform and Visible Notes at the right. The port docks a pane shown
//! from View > Toolbars and Docking Windows at the same home, and from there it can be dragged
//! by its tab into another tab strip, beside another stack or to an edge of the workspace. A drag
//! only snaps into the dock; a stack floats only by its float button. See
//! [`super::dock`] for the layout and "Docking panes" in `docs/rendering.md`.

// Rust guideline compliant 2026-11-28

use crate::button::Button;
use crate::icons::IconName;
use gpui::{
    Bounds, Context, CursorStyle, Div, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, ParentElement as _, Pixels, Point, ScrollEvent, ScrollHandle,
    Stateful, StatefulInteractiveElement as _, Styled, Window, canvas, div,
    prelude::FluentBuilder as _, px,
};

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use lumina_audio::Waveform;
use lumina_editing::NotePath;
use lumina_editing::adjust::{self, Target};
use chunithm_charting::model::{Chart, MAX_AIR_HEIGHT, Tick};

use super::dock::{self, Axis, Hit, Item, Layout, Node, NodeId, Rectangle, Stack, Zone};
use super::{Command, Game, ICON, Shell};
use crate::design::{ScrollGutter as _, TypeScale as _, radius, size, ui};
use crate::front_view::{self, FrontView};
use crate::i18n;
use crate::note_filter::{self, NoteFilter};
use crate::overview::{self, Overview};
use crate::palette;
use crate::waveform;

/// Space between the window's edges, the chart view and the docked panes.
pub(super) const DOCK_PAD: f32 = 8.0;
/// Width or height of the gutter between two nodes of the layout.
const DIVIDER: f32 = 8.0;
/// Length of the grip drawn in the middle of a gutter that resizes.
const GRIP: f32 = 32.0;
/// Distance the pointer moves with a tab pressed before the tab is carried.
const DRAG_SLOP: f32 = 4.0;
/// Smallest width or height a divider leaves either of its nodes.
const MIN_EXTENT: f32 = 96.0;
/// Share of the chart view's width the UMIGURI view takes when shown: 1.6 to the chart's 1.
const PLAYFIELD_SHARE: f32 = 1.6 / 2.6;
/// Smallest and largest share a pane shown from the menu takes at its home.
const MIN_SHARE: f32 = 0.1;
const MAX_SHARE: f32 = 0.5;
/// Smallest size of a floating stack.
const FLOAT_MIN: (f32, f32) = (240.0, 160.0);
/// Largest share of the workspace's width or height a stack floated by its button keeps.
const FLOAT_MAX: f32 = 0.8;
/// Offset from its docked place of a stack floated by its button.
const FLOAT_STEP: f32 = 24.0;
/// Size of the corner that resizes a floating stack.
const CORNER: f32 = 12.0;
/// Offset from the pointer of a carried tab's title.
const GHOST_OFFSET: f32 = 12.0;
/// Bound on a split's children, for numbering its dividers.
const MAX_CHILDREN: usize = 64;
/// Opacity of the area that shows where a carried tab would dock.
const DROP_AREA_OPACITY: f32 = 0.45;
/// Longest side of a decoded jacket in pixels; a larger one is shrunk to it.
const JACKET_SIDE: u32 = 256;
/// The paused play view seeks when it is further than this from the cursor, in seconds.
const SEEK_TOLERANCE: f64 = 1e-6;
/// The offset set by dragging the waveform is rounded to milliseconds.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;
/// The profile stores the player's rating in hundredths.
const HUNDREDTHS: f32 = 100.0;
/// Highest position of the field wall.
const HIGHEST_FIELD_WALL: u8 = 16;
/// Digits between two commas of a score.
const DIGITS_PER_GROUP: usize = 3;

/// The play view's control of the playback speed, in percent.
mod playback_rate_control {
    pub const STEP: i32 = 5;
    pub const LOWEST: i32 = 50;
    pub const HIGHEST: i32 = 125;
}

/// String ids of the captions of the panes.
mod caption_string {
    pub const PROOFREAD: u16 = 130;
    pub const FRONT_VIEW: u16 = 131;
    pub const WAVEFORM: u16 = 527;
    pub const VISIBLE_NOTES: u16 = 549;
}

/// String ids of the waveform's tooltip; `%1` in them stands for the seconds.
mod waveform_tooltip_string {
    /// The position under the pointer.
    pub const POSITION: u16 = 528;
    /// The offset, and the name of the mode that changes it.
    pub const OFFSET: u16 = 529;
    pub const OFFSET_MODE: u16 = 530;
}

/// Height of a bottom pane or width of a side pane when it is created; see
/// [`PaneKind::initial_size`].
mod initial_extent {
    /// Proofread, Front View, Waveform and Overview.
    pub const COMMON: f32 = 200.0;
    pub const VISIBLE_NOTES: f32 = 150.0;
    pub const UMIGURI: f32 = 720.0;
    pub const SEKAI_LIBRARY: f32 = 256.0;
    pub const SEKAI_PREVIEW_AND_INSPECTOR: f32 = 448.0;
}

/// The 64-bit FNV-1a hash.
mod fnv_1a {
    pub const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325_u64;
    pub const PRIME: u64 = 0x0100_0000_01b3;
}

/// The result panel over the play view: its sizes in pixels, and its colors, which do not follow
/// the theme.
mod result_panel {
    /// Distance of the Replay button from the corner when the skin draws the result itself.
    pub const REPLAY_MARGIN: f32 = 16.0;
    /// Drawn over the whole view, as `0xRRGGBBAA`.
    pub const SCRIM: u32 = 0x080a_12b8;
    pub const WIDTH: f32 = 420.0;
    pub const PADDING: f32 = 20.0;
    pub const SECTION_GAP: f32 = 12.0;
    /// Between the titles and the rank, and between the title and the artist.
    pub const HEADER_GAP: f32 = 10.0;
    pub const TITLE_GAP: f32 = 2.0;
    pub const RANK_PADDING_X: f32 = 12.0;
    pub const RANK_PADDING_Y: f32 = 4.0;
    pub const RANK_BACKGROUND: u32 = 0x16_1924;
    pub const SCORE_PADDING_X: f32 = 12.0;
    pub const SCORE_PADDING_Y: f32 = 8.0;
    pub const BADGE_PADDING_X: f32 = 8.0;
    pub const BADGE_PADDING_Y: f32 = 2.0;
    pub const BADGE_TEXT: u32 = 0x10_1218;
    /// Between the counts of the judgments, and inside one.
    pub const STATISTICS_GAP: f32 = 6.0;
    pub const STATISTIC_PADDING_Y: f32 = 6.0;
    pub const STATISTIC_PADDING_X: f32 = 6.0;
    pub const STATISTIC_GAP: f32 = 2.0;
    pub const FOOTER_PADDING_TOP: f32 = 4.0;
}

/// The badge of the result panel: what it takes to get one, and the colors.
mod result_badge {
    /// The highest score there is.
    pub const ALL_JUSTICE_CRITICAL_SCORE: u32 = 1_010_000;
    /// Gauge blocks the panel calls a clear.
    pub const CLEAR_GAUGE_BLOCKS: f64 = 3.0;
    pub const ALL_JUSTICE_CRITICAL: u32 = 0xff_df55_u32;
    pub const ALL_JUSTICE: u32 = 0xff_b830_u32;
    pub const FULL_COMBO: u32 = 0x38_d8ff_u32;
    pub const CLEAR: u32 = 0x44_e080_u32;
    pub const PLAY: u32 = 0xb0_b8c8_u32;
}

/// Colors of the judgments' names in the result panel.
mod judgment_color {
    pub const JUSTICE_CRITICAL: u32 = 0xff_df55;
    pub const JUSTICE: u32 = 0xff_9838;
    pub const ATTACK: u32 = 0x48_d060;
    pub const MISS: u32 = 0x90_98a8;
}

/// Space between a Visible Notes row's image and its text.
const TEXT_MARGIN: f32 = 8.0;

/// The columns of the Proofread list (`FUN_1400b1dd0`): their titles (strings 388 to 392) and
/// widths; the last one takes the rest of the pane.
const PROOFREAD_COLUMNS: [(u16, f32); 5] = [
    (388, 64.0),
    (389, 80.0),
    (390, 48.0),
    (391, 48.0),
    (392, 320.0),
];

/// One of the docking panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PaneKind {
    Proofread,
    FrontView,
    Waveform,
    VisibleNotes,
    /// The port's own pane; see [`crate::overview`].
    Overview,
    /// Native embedded UMIGURI 3D play view (`umiguri` crate).
    Umiguri,
    /// The Project SEKAI editor's tempo, timescale, camera and stage tracks.
    SekaiLibrary,
    /// The Project SEKAI editor's playfield in perspective at the playhead.
    SekaiPreview,
    /// The Project SEKAI editor's fields of the selected entity.
    SekaiInspector,
}

/// The edge of the frame a pane is docked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Bottom,
    Right,
}

impl PaneKind {
    /// The panes in the order `FUN_1400e9370` docks them, outermost first, then the port's own
    /// and the Project SEKAI editor's.
    pub(super) const ALL: [Self; 9] = [
        Self::Proofread,
        Self::FrontView,
        Self::Waveform,
        Self::VisibleNotes,
        Self::Overview,
        Self::Umiguri,
        Self::SekaiLibrary,
        Self::SekaiPreview,
        Self::SekaiInspector,
    ];

    /// The game whose editor the pane belongs to; the View menu and the layout hold only the
    /// panes of the game being edited.
    pub(super) fn game(self) -> Game {
        match self {
            Self::SekaiLibrary | Self::SekaiPreview | Self::SekaiInspector => Game::Sekai,
            _ => Game::Chunithm,
        }
    }

    /// Mode-aware caption of the pane and its View menu entry (strings 130, 131, 527, 549),
    /// so UMIGURI and Sonolus show their own playfield titles.
    pub(super) fn title_for(self, game: Game) -> &'static str {
        match self {
            Self::Proofread => i18n::string(caption_string::PROOFREAD),
            Self::FrontView => i18n::string(caption_string::FRONT_VIEW),
            Self::Waveform => i18n::string(caption_string::WAVEFORM),
            Self::VisibleNotes => i18n::string(caption_string::VISIBLE_NOTES),
            Self::Overview => match i18n::language() {
                i18n::Language::English => "Overview",
                i18n::Language::Japanese => "全体表示",
            },
            Self::Umiguri => match game {
                Game::Umiguri => "UMIGURI",
                _ => "Chunithm",
            },
            Self::SekaiLibrary => i18n::ui("Library", "ライブラリ"),
            Self::SekaiPreview => match game {
                Game::Sonolus => "Sonolus",
                _ => "Project Sekai",
            },
            Self::SekaiInspector => i18n::ui("Inspector", "インスペクター"),
        }
    }

    fn side(self) -> Side {
        match self {
            Self::Proofread | Self::FrontView | Self::Overview => Side::Bottom,
            Self::Waveform
            | Self::VisibleNotes
            | Self::Umiguri
            | Self::SekaiPreview
            | Self::SekaiInspector
            | Self::SekaiLibrary => Side::Right,
        }
    }

    /// Height of a bottom pane or width of a side pane when it is created: the size
    /// `FUN_1400e9370` gives `CreateEx`, in logical pixels, or the width the Project SEKAI
    /// window gave its columns.
    fn initial_size(self) -> f32 {
        match self {
            Self::Proofread | Self::FrontView | Self::Waveform | Self::Overview => initial_extent::COMMON,
            Self::VisibleNotes => initial_extent::VISIBLE_NOTES,
            Self::Umiguri => initial_extent::UMIGURI,
            Self::SekaiLibrary => initial_extent::SEKAI_LIBRARY,
            Self::SekaiPreview | Self::SekaiInspector => initial_extent::SEKAI_PREVIEW_AND_INSPECTOR,
        }
    }

    pub(super) fn index(self) -> usize {
        self as usize
    }
}

/// Fast FNV-1a content fingerprint of every chart field that affects UMIGURI compilation/rendering.
///
/// Resolves `#JACKET` relative to the chart's folder, or accepts an absolute path directly.
pub(super) fn resolve_jacket_path(chart_path: Option<&Path>, jacket: &str) -> Option<PathBuf> {
    let trimmed = jacket.trim();
    if trimmed.is_empty() {
        return None;
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        Some(path.to_path_buf())
    } else {
        chart_path.and_then(Path::parent).map(|directory| directory.join(path))
    }
}

/// Decodes a jacket image (`.dds` DXT1/DXT5/RGBA or standard `.png`/`.jpg`/`.webp`/`.bmp`)
/// into a [`lumina_graphics::dds::Texture`] suitable for the gameplay HUD.
pub(super) fn decode_jacket_texture(path: &Path) -> Option<Arc<lumina_graphics::dds::Texture>> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dds"))
    {
        let bytes = fs::read(path).ok()?;
        lumina_graphics::dds::Texture::dds_dimensions(&bytes)?;
        return Some(Arc::new(lumina_graphics::dds::Texture::from_dds_2d(&bytes)));
    }
    if let Ok(image) = image::open(path) {
        let thumb = if image.width() > JACKET_SIDE || image.height() > JACKET_SIDE {
            image.thumbnail(JACKET_SIDE, JACKET_SIDE)
        } else {
            image
        };
        let rgba = thumb.into_rgba8();
        return Some(Arc::new(lumina_graphics::dds::Texture::from_rgba_2d(
            rgba.width(),
            rgba.height(),
            rgba.into_raw(),
        )));
    }
    let bytes = fs::read(path).ok()?;
    if bytes.starts_with(b"DDS ") && lumina_graphics::dds::Texture::dds_dimensions(&bytes).is_some() {
        return Some(Arc::new(lumina_graphics::dds::Texture::from_dds_2d(&bytes)));
    }
    None
}

/// Content/metadata fingerprint for a jacket file on disk (`0` when absent or unreadable).
fn jacket_file_key(resolved: Option<&Path>) -> u64 {
    let Some(path) = resolved else { return 0 };
    let Ok(metadata) = fs::metadata(path) else {
        return 0;
    };
    if !metadata.is_file() {
        return 0;
    }
    let mut h = fnv_1a::OFFSET_BASIS;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(fnv_1a::PRIME);
    };
    for &b in path.as_os_str().as_encoded_bytes() {
        mix(u64::from(b));
    }
    mix(metadata.len());
    if let Ok(modified) = metadata.modified()
        && let Ok(duration) = modified.duration_since(UNIX_EPOCH)
    {
        mix(duration.as_secs());
        mix(u64::from(duration.subsec_nanos()));
    }
    h | 1
}

/// Minimum interval between full-chart fingerprint checks during active 120 FPS playback.
const LIVE_HOT_RELOAD_INTERVAL: Duration = Duration::from_millis(100);

/// Live state of the embedded UMIGURI gameplay pane.
#[derive(Debug)]
pub(super) struct UmiguriPane {
    /// Chart mutation version last compiled, or `None` before the first compile.
    compiled_version: Option<u64>,
    /// Timestamp of the last compile, used to debounce rapid rebuilds during drags/playback.
    last_compile: Option<Instant>,
    compiled_mirror: bool,
    compiled_fixed: bool,
    jacket_raw: String,
    jacket_chart_directory: Option<PathBuf>,
    jacket_key: u64,
    last_jacket_check: Option<Instant>,
    pub(super) compiled: chunithm_charting::playback::CompiledChart,
    pub(super) engine: chunithm_gameplay::GameEngine,
    pub(super) input: chunithm_gameplay::InputState,
    pub(super) cache: lumina_graphics::raster::RendererCache,
    pub(super) focused: bool,
}

impl Default for UmiguriPane {
    fn default() -> Self {
        let empty = chunithm_charting::playback::CompiledChart::compile(&Chart::default(), false, true);
        let engine = chunithm_gameplay::GameEngine::new(&empty);
        Self {
            compiled_version: None,
            last_compile: None,
            compiled_mirror: false,
            compiled_fixed: true,
            jacket_raw: String::new(),
            jacket_chart_directory: None,
            jacket_key: 0,
            last_jacket_check: None,
            compiled: empty,
            engine,
            input: chunithm_gameplay::InputState::default(),
            cache: lumina_graphics::raster::RendererCache::default(),
            focused: false,
        }
    }
}

/// How eagerly [`UmiguriPane::ensure_compiled`] follows chart edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reload {
    /// Recompile on any change.
    Now,
    /// Recompile at most every [`LIVE_HOT_RELOAD_INTERVAL`].
    Debounce,
    /// Keep the compiled chart until the drag ends.
    Hold,
}

impl UmiguriPane {
    /// Recompiles the embedded UMIGURI chart only when `chart_version` or compile settings
    /// actually changed, in $O(1)$ on unchanged frames (selection, hover, scroll). With
    /// [`Reload::Debounce`] (live playback) rapid recompiles are coalesced at
    /// [`LIVE_HOT_RELOAD_INTERVAL`]; with [`Reload::Hold`] (a drag in progress) a compiled chart
    /// is kept until the drag ends, so dragging never stalls on a recompile.
    fn ensure_compiled(
        &mut self,
        chart: &Chart,
        chart_version: u64,
        mirror: bool,
        fixed_judgment: bool,
        time_seconds: f64,
        reload: Reload,
    ) {
        let settings_changed =
            self.compiled_mirror != mirror || self.compiled_fixed != fixed_judgment;
        if self.compiled_version == Some(chart_version) && !settings_changed {
            return;
        }
        let held = match reload {
            Reload::Now => false,
            Reload::Debounce => self
                .last_compile
                .is_some_and(|t| t.elapsed() < LIVE_HOT_RELOAD_INTERVAL),
            Reload::Hold => true,
        };
        if held && !settings_changed && self.compiled_version.is_some() {
            return;
        }
        let previous_bgm_end = self.engine.bgm_end_seconds;
        self.compiled = chunithm_charting::playback::CompiledChart::compile(chart, mirror, fixed_judgment);
        self.engine = chunithm_gameplay::GameEngine::new(&self.compiled);
        self.engine.set_bgm_end(previous_bgm_end);
        self.engine.seek(&self.compiled, time_seconds);
        self.cache.last_frame_key = 0;
        self.compiled_version = Some(chart_version);
        self.last_compile = Some(Instant::now());
        self.compiled_mirror = mirror;
        self.compiled_fixed = fixed_judgment;
    }

    /// Hot-reloads the chart's `#JACKET` image whenever the jacket path, chart folder, or file
    /// on disk (size/mtime) changes. Falls back cleanly to `dummy_jacket` if empty or unreadable.
    fn sync_jacket(&mut self, chart_path: Option<&Path>, jacket: &str, throttle: bool) {
        let chart_directory = chart_path.and_then(Path::parent);
        let path_changed =
            self.jacket_raw != jacket || self.jacket_chart_directory.as_deref() != chart_directory;
        if throttle
            && !path_changed
            && self
                .last_jacket_check
                .is_some_and(|t| t.elapsed() < LIVE_HOT_RELOAD_INTERVAL)
        {
            return;
        }
        self.last_jacket_check = Some(Instant::now());
        if path_changed {
            self.jacket_raw.clear();
            self.jacket_raw.push_str(jacket);
            self.jacket_chart_directory = chart_directory.map(Path::to_path_buf);
        }
        let resolved = resolve_jacket_path(chart_path, jacket);
        let key = jacket_file_key(resolved.as_deref());
        if key == self.jacket_key {
            return;
        }
        self.jacket_key = key;
        let decoded = resolved
            .as_deref()
            .filter(|_| key != 0)
            .and_then(decode_jacket_texture);
        if let Some(texture) = decoded {
            self.cache.set_jacket(Some(texture), key);
        } else {
            self.cache.set_jacket(None, 0);
        }
    }

    /// Seeks the engine when scrubbing while paused so Air/long-note states and score/combo/gauge
    /// stay continuously in sync with the cursor.
    fn sync_paused_time(&mut self, time_seconds: f64) {
        if (self.engine.current_time - time_seconds).abs() > SEEK_TOLERANCE {
            self.engine.seek(&self.compiled, time_seconds);
        }
    }
}

/// The docking workspace: the layout of the chart view and the panes, the drag that edits it,
/// and each pane's own state.
///
/// Margrete's frame saves the docking layout in the registry through MFC; the port keeps the
/// encoded [`dock::Layout`] in the profile (`DockLayout`), written when the window closes.
#[derive(Debug)]
pub(super) struct Panes {
    /// Where the chart view and each shown pane of the game being edited are.
    layout: Layout,
    /// The layout of the other game, kept while it is not edited.
    parked: [Layout; 4],
    /// Where the last frame painted the workspace, its nodes and its stacks.
    geometry: Rc<RefCell<Geometry>>,
    /// The tab, divider or floating stack being dragged.
    dock_drag: Option<DockDrag>,
    /// The stack last pressed, whose tab strip shows it is the active one.
    active_stack: Option<NodeId>,
    /// Scroll position of the Visible Notes list.
    list_scroll: ScrollHandle,
    /// Scroll and zoom of the Front View.
    front_view: FrontView,
    /// Last painted bounds of the Front View pane.
    front_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Active drag of a node in the Front View: `(path, lane_grab_offset, height_grab_offset)`.
    pub(super) front_drag: Option<(NotePath, i32, i32)>,
    /// The node under the pointer in the Front View, which the chart view frames.
    pub(super) front_hover: Option<NotePath>,
    /// Freehand stroke `(lane, height)` being drawn in the Front View with Ctrl held.
    pub(super) stroke: Option<Vec<(f64, f64)>>,
    /// Scroll of the Overview.
    overview: Overview,
    /// Last painted bounds of the Overview pane.
    overview_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Embedded UMIGURI gameplay state.
    pub(super) umiguri: Rc<RefCell<UmiguriPane>>,
    /// Whether the UMIGURI quick-controls strip is shown (toggled with `F8`; hidden by default).
    pub(super) umiguri_controls_shown: bool,
    /// Last painted bounds of the UMIGURI 16:9 canvas.
    umiguri_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The music file the Waveform pane shows, and its samples once decoded.
    wave: Option<(PathBuf, Option<Waveform>)>,
    /// Whether the music in `wave` is still being decoded.
    wave_loading: bool,
    /// Monotonic generation bumped whenever a new waveform finishes decoding.
    wave_generation: u64,
    /// Cached waveform polygon trace across hover/cursor/playhead repaints.
    wave_cache: Rc<RefCell<waveform::TraceCache>>,
    /// Last painted bounds of the Waveform pane.
    wave_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Active drag of the BGM offset in the Waveform pane: `(press_tick, start_offset_secs)`.
    pub(super) wave_drag: Option<(i32, f64)>,
    /// Window height of the pointer over the Waveform pane.
    hover: Option<Pixels>,
}

/// Where the last frame painted the workspace, in window coordinates.
#[derive(Debug, Default)]
struct Geometry {
    /// The workspace the docked tree fills and the floating stacks lie over.
    dock: Rectangle,
    /// Every split and stack.
    nodes: Vec<(NodeId, Rectangle)>,
    /// Every stack, docked ones first and floating ones bottom first, for dropping tabs.
    hits: Vec<Hit>,
}

impl Geometry {
    /// Forgets the last frame, keeping the lists' storage.
    fn clear(&mut self) {
        self.dock = Rectangle::default();
        self.nodes.clear();
        self.hits.clear();
    }

    /// Where the node `id` was painted.
    fn rectangle(&self, id: NodeId) -> Option<Rectangle> {
        self.nodes
            .iter()
            .find(|(node, _)| *node == id)
            .map(|(_, rectangle)| *rectangle)
    }

    /// The workspace's own area, in which floating stacks are placed.
    fn local(&self) -> Rectangle {
        Rectangle {
            x: 0.0,
            y: 0.0,
            ..self.dock
        }
    }
}

/// What a tab drag carries.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Carried {
    /// One tab, out of its stack.
    Tab(Item),
    /// A whole stack, by the empty end of its tab strip.
    Stack(NodeId),
}

/// A drag that edits the layout.
#[derive(Debug, Clone, Copy, PartialEq)]
enum DockDrag {
    /// A tab or stack pressed and, once past the slop, carried to a drop target.
    Carry {
        carried: Carried,
        /// Where the press was.
        from: Point<Pixels>,
        /// Where the pointer is, relative to the workspace.
        at: (f32, f32),
        /// Whether the pointer has left the slop.
        live: bool,
        /// Where a release would put it.
        target: Option<dock::Target>,
        /// The area a release would fill, relative to the workspace.
        preview: Option<Rectangle>,
    },
    /// The divider between the children `index` and `index + 1` of a split, with the pointer's
    /// coordinate along the split and the two children's sizes when it was pressed.
    Divider {
        split: NodeId,
        index: usize,
        axis: Axis,
        from: f32,
        first: f32,
        second: f32,
    },
    /// A floating stack moved by its tab strip, from where it was when pressed.
    Move {
        id: NodeId,
        from: Point<Pixels>,
        rectangle: Rectangle,
        target: Option<dock::Target>,
        preview: Option<Rectangle>,
    },
    /// A floating stack resized by its corner, from its size when pressed.
    Size {
        id: NodeId,
        from: Point<Pixels>,
        rectangle: Rectangle,
    },
}

impl Default for Panes {
    fn default() -> Self {
        Self {
            layout: Layout::default(),
            parked: [
                Layout::default(),
                Layout::sekai(),
                Layout::default(),
                Layout::sekai(),
            ],
            geometry: Rc::default(),
            dock_drag: None,
            active_stack: None,
            list_scroll: ScrollHandle::new(),
            front_view: FrontView::default(),
            front_bounds: Rc::default(),
            front_drag: None,
            front_hover: None,
            stroke: None,
            overview: Overview::default(),
            overview_bounds: Rc::default(),
            umiguri: Rc::new(RefCell::new(UmiguriPane::default())),
            umiguri_controls_shown: false,
            umiguri_bounds: Rc::default(),
            wave: None,
            wave_loading: false,
            wave_generation: 0,
            wave_cache: Rc::default(),
            wave_bounds: Rc::default(),
            wave_drag: None,
            hover: None,
        }
    }
}

impl Panes {
    /// The panes with the layouts `settings` keeps, laid out for `game`; a missing or
    /// unreadable layout is the game's default.
    pub(super) fn from_settings(settings: &crate::settings::Settings, game: Game) -> Self {
        let (chunithm, sekai) = Layout::restore_pair(&settings.dock_layout, &settings.sekai_dock_layout);
        let (umiguri, sonolus) =
            Layout::restore_pair(&settings.umiguri_dock_layout, &settings.sonolus_dock_layout);
        let mut parked = [chunithm, sekai, umiguri, sonolus];
        for layout in &mut parked {
            layout.show_waveform_tab();
        }
        Self {
            layout: std::mem::take(&mut parked[game as usize]),
            parked,
            ..Self::default()
        }
    }

    pub(super) fn save_into(&self, settings: &mut crate::settings::Settings, game: Game) {
        let encode = |mode: Game| {
            if mode == game {
                self.layout.encode()
            } else {
                self.parked[mode as usize].encode()
            }
        };
        settings.dock_layout = encode(Game::Chunithm);
        settings.sekai_dock_layout = encode(Game::Sekai);
        settings.umiguri_dock_layout = encode(Game::Umiguri);
        settings.sonolus_dock_layout = encode(Game::Sonolus);
    }

    pub(super) fn switch_game(&mut self, old: Game, new: Game) {
        self.parked[old as usize] =
            std::mem::replace(&mut self.layout, std::mem::take(&mut self.parked[new as usize]));
        self.dock_drag = None;
        self.active_stack = None;
        self.release_hidden();
    }

    /// Whether the pane is in the layout, shown or behind another tab.
    pub(super) fn is_shown(&self, pane: PaneKind) -> bool {
        self.layout.contains(Item::Pane(pane))
    }

    /// Whether the pane is drawn: its tab is the one shown and its stack is not collapsed.
    pub(super) fn is_visible(&self, pane: PaneKind) -> bool {
        self.layout.is_visible(Item::Pane(pane))
    }

    /// Hides the pane if it is in the layout, else docks it at its home beside the chart view
    /// (`CFrameWndEx::OnPaneCheck`).
    pub(super) fn toggle(&mut self, pane: PaneKind) {
        let item = Item::Pane(pane);
        if !self.layout.remove(item) {
            let (home, share) = self.home(pane);
            self.layout.show(item, home, share);
        }
        self.release_hidden();
    }

    /// Restores `game`'s layout of a new profile, its panes docked around the chart view.
    pub(super) fn reset_layout(&mut self, game: Game) {
        self.layout = match game {
            Game::Chunithm | Game::Umiguri => Layout::default(),
            Game::Sekai | Game::Sonolus => Layout::sekai(),
        };
        self.dock_drag = None;
        self.active_stack = None;
        self.release_hidden();
    }

    /// Where a pane shown from the menu docks, and the share of the space it takes there: a
    /// column right of the chart view for Waveform, Visible Notes, UMIGURI and the Project SEKAI
    /// playfield and Inspector, and a row along the bottom of the
    /// workspace for the others, sized as `FUN_1400e9370` creates them.
    fn home(&self, pane: PaneKind) -> (dock::Target, f32) {
        let sibling = match pane {
            PaneKind::SekaiLibrary => Some(PaneKind::SekaiInspector),
            PaneKind::SekaiInspector => Some(PaneKind::SekaiLibrary),
            _ => None,
        };
        if let Some(stack) = sibling.and_then(|kind| self.layout.stack_of(Item::Pane(kind))) {
            return (
                dock::Target::Stack(stack.id(), Zone::Center),
                dock::SIDE_SHARE,
            );
        }
        let geometry = self.geometry.borrow();
        let (target, extent) = match pane.side() {
            Side::Right => {
                let chart = self.layout.chart_stack();
                if self.layout.splits(chart) {
                    (
                        dock::Target::Stack(chart, Zone::Right),
                        geometry.rectangle(chart).map_or(0.0, |rectangle| rectangle.w),
                    )
                } else {
                    (dock::Target::Edge(Zone::Right), geometry.dock.w)
                }
            }
            Side::Bottom => (dock::Target::Edge(Zone::Bottom), geometry.dock.h),
        };
        let share = if matches!(pane, PaneKind::Umiguri | PaneKind::SekaiPreview) {
            PLAYFIELD_SHARE
        } else if extent > 0.0 {
            ((pane.initial_size() + DIVIDER) / extent).clamp(MIN_SHARE, MAX_SHARE)
        } else {
            dock::SIDE_SHARE / 2.0
        };
        (target, share)
    }

    /// Drops the decoded music once the Waveform pane has left the layout.
    fn release_hidden(&mut self) {
        if !self.is_shown(PaneKind::Waveform) {
            self.wave = None;
            self.wave_loading = false;
            self.wave_cache.borrow_mut().clear();
        }
    }

    /// Width the chart view was last painted at, which the split views share.
    pub(super) fn chart_width(&self) -> f32 {
        self.geometry
            .borrow()
            .rectangle(self.layout.chart_stack())
            .map_or(0.0, |rectangle| rectangle.w)
    }

    /// Moves the dragged tab, divider or floating stack to `position`; `false` if none is
    /// dragged.
    pub(super) fn drag(&mut self, position: Point<Pixels>) -> bool {
        let Some(drag) = self.dock_drag else {
            return false;
        };
        let geometry = self.geometry.borrow();
        let (x, y) = (f32::from(position.x), f32::from(position.y));
        match drag {
            DockDrag::Carry {
                carried,
                from,
                live,
                ..
            } => {
                let live = live || (position - from).magnitude() >= f64::from(DRAG_SLOP);
                let target =
                    // A carried tab or stack only snaps into the dock; it never drops loose to float.
                    live.then(|| dock::target_at(geometry.dock, &geometry.hits, None, x, y)).filter(|&target| {
                        !matches!(target, dock::Target::Float(_))
                            && match carried {
                                Carried::Tab(item) => self.layout.can_move_item(item, target),
                                Carried::Stack(id) => self.layout.can_move_stack(id, target),
                            }
                    });
                let chart = self.carries_chart(carried);
                let preview = target
                    .and_then(|target| {
                        dock::preview(
                            geometry.dock,
                            &geometry.hits,
                            target,
                            dock::drop_share(target, chart),
                        )
                    })
                    .map(|rectangle| rectangle.offset(-geometry.dock.x, -geometry.dock.y));
                let at = (x - geometry.dock.x, y - geometry.dock.y);
                self.dock_drag = Some(DockDrag::Carry {
                    carried,
                    from,
                    at,
                    live,
                    target,
                    preview,
                });
            }
            DockDrag::Divider {
                split,
                index,
                axis,
                from,
                first,
                second,
            } => {
                let total = first + second;
                if total > 2.0 * MIN_EXTENT {
                    let along = if axis == Axis::Row { x } else { y };
                    let size = (first + along - from).clamp(MIN_EXTENT, total - MIN_EXTENT);
                    self.layout.resize(split, index, size / total);
                }
            }
            DockDrag::Move { id, from, rectangle, .. } => {
                let target = ((position - from).magnitude() >= f64::from(DRAG_SLOP))
                    .then(|| dock::target_at(geometry.dock, &geometry.hits, Some(id), x, y))
                    .filter(|&target| {
                        !matches!(target, dock::Target::Float(_))
                            && self.layout.can_move_stack(id, target)
                    });
                let preview = target
                    .and_then(|target| {
                        dock::preview(
                            geometry.dock,
                            &geometry.hits,
                            target,
                            dock::drop_share(target, false),
                        )
                    })
                    .map(|rectangle| rectangle.offset(-geometry.dock.x, -geometry.dock.y));
                self.dock_drag = Some(DockDrag::Move {
                    id,
                    from,
                    rectangle,
                    target,
                    preview,
                });
                let moved = rectangle.offset(
                    f32::from(position.x - from.x),
                    f32::from(position.y - from.y),
                );
                self.layout
                    .place_floating(id, moved.clamped(geometry.local()));
            }
            DockDrag::Size { id, from, rectangle } => {
                let bounds = geometry.local();
                let w = (rectangle.w + f32::from(position.x - from.x))
                    .clamp(FLOAT_MIN.0, (bounds.w - rectangle.x).max(FLOAT_MIN.0));
                let h = (rectangle.h + f32::from(position.y - from.y))
                    .clamp(FLOAT_MIN.1, (bounds.h - rectangle.y).max(FLOAT_MIN.1));
                self.layout.place_floating(id, Rectangle { w, h, ..rectangle });
            }
        }
        true
    }

    /// Ends a drag: a carried tab or stack drops where the pointer is, and a Front View node
    /// or stroke, Waveform offset, divider or floating stack stays where it was dragged.
    pub(super) fn finish(&mut self) {
        let drag = self.dock_drag.take();
        if let Some(DockDrag::Move {
            id,
            target: Some(target),
            ..
        }) = drag
        {
            self.layout
                .move_stack(id, target, dock::drop_share(target, false));
        }
        if let Some(DockDrag::Carry {
            carried,
            live: true,
            target: Some(target),
            ..
        }) = drag
        {
            let share = dock::drop_share(target, self.carries_chart(carried));
            match carried {
                Carried::Tab(item) => self.layout.move_item(item, target, share),
                Carried::Stack(id) => self.layout.move_stack(id, target, share),
            };
        }
        self.front_drag = None;
        self.wave_drag = None;
        self.stroke = None;
    }

    /// Whether `carried` is the chart view's stack.
    fn carries_chart(&self, carried: Carried) -> bool {
        matches!(carried, Carried::Stack(id) if id == self.layout.chart_stack())
    }

    /// Drops a drag without its effect: a carried tab or stack stays where it was.
    pub(super) fn cancel(&mut self) {
        self.dock_drag = None;
        self.finish();
    }

    /// Whether the layout is being dragged, so a release outside the window still ends it.
    pub(super) fn dragging_layout(&self) -> bool {
        self.dock_drag.is_some()
    }
}

/// `element` keeping a press of the left button to itself, so a press on it does not carry the
/// header it sits in.
fn shield(element: Div) -> Div {
    element.on_mouse_down(MouseButton::Left, |_, _, context| context.stop_propagation())
}

/// A number for the tab of `item`, unique within the layout.
fn tab_index(item: Item) -> usize {
    match item {
        Item::Chart => 0,
        Item::Pane(pane) => pane.index() + 1,
    }
}

/// The pill of a header tab: the shown tab's look, which hidden tabs clear.
fn badge() -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .h(px(size::CONTROL))
        .px_2()
        .flex()
        .items_center()
        .rounded_full()
        .type_body()
        .bg(ui().selected)
}

fn title(item: Item, game: Game) -> &'static str {
    match item {
        Item::Chart => i18n::ui("Timeline", "タイムライン"),
        Item::Pane(pane) => pane.title_for(game),
    }
}

/// An empty element over its parent that notes where the parent was painted.
fn recorder(
    geometry: &Rc<RefCell<Geometry>>,
    record: impl FnOnce(&mut Geometry, Rectangle) + 'static,
) -> impl IntoElement {
    let geometry = Rc::clone(geometry);
    canvas(
        move |bounds, _, _| {
            let rectangle = Rectangle {
                x: f32::from(bounds.origin.x),
                y: f32::from(bounds.origin.y),
                w: f32::from(bounds.size.width),
                h: f32::from(bounds.size.height),
            };
            record(&mut geometry.borrow_mut(), rectangle);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

/// Places `element` at `rectangle` within its `relative` parent.
fn place<E: Styled>(element: E, rectangle: Rectangle) -> E {
    element
        .absolute()
        .left(px(rectangle.x))
        .top(px(rectangle.y))
        .w(px(rectangle.w))
        .h(px(rectangle.h))
}

impl Shell {
    /// The workspace: the docked tree filling it, the floating stacks over it and, while a tab
    /// is carried, the area its drop would fill.
    pub(super) fn render_dock(&self, window: &Window, context: &mut Context<Self>) -> Div {
        let geometry = &self.panes.geometry;
        geometry.borrow_mut().clear();
        let root = self
            .render_node(self.panes.layout.root(), None, window, context)
            .flex_1()
            .min_w_0()
            .min_h_0();
        let floating: Vec<Div> = self
            .panes
            .layout
            .floating()
            .iter()
            .map(|floating| self.render_floating(floating, window, context))
            .collect();
        let workspace = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .child(recorder(geometry, |geometry, rectangle| geometry.dock = rectangle))
            .child(root)
            .children(floating)
            .children(self.render_carried());
        // The strip above already leaves half a gap under its banks, so the top takes the other half;
        // the status bar's own height is the gap under the panes, its text centred in it.
        div()
            .flex_1()
            .min_h_0()
            .p(px(DOCK_PAD))
            .pt(px(DOCK_PAD / 2.0))
            .when(self.status_bar, Styled::pb_0)
            .flex()
            .flex_col()
            .child(workspace)
    }

    /// A node of the docked tree: a stack, or a split laying its children out by their
    /// weights with a divider between each two. `parent` is the axis of the split it is in.
    fn render_node(
        &self,
        node: &Node,
        parent: Option<Axis>,
        window: &Window,
        context: &mut Context<Self>,
    ) -> Div {
        let split = match node {
            Node::Stack(stack) => return self.render_stack(stack, parent, false, window, context),
            Node::Split(split) => split,
        };
        let (id, axis) = (split.id(), split.axis());
        let mut element = div()
            .relative()
            .flex()
            .map(|d| {
                if axis == Axis::Row {
                    d.flex_row()
                } else {
                    d.flex_col()
                }
            })
            .child(recorder(&self.panes.geometry, move |geometry, rectangle| {
                geometry.nodes.push((id, rectangle));
            }));
        // Grow factors that sum to less than one leave space unused, so the open children share
        // the whole split between them.
        let open: f32 = split
            .children()
            .filter(|(child, _)| !child.is_collapsed())
            .map(|(_, weight)| weight)
            .sum();
        let mut previous: Option<&Node> = None;
        for (index, (child, weight)) in split.children().enumerate() {
            if let Some(before) = previous {
                let resizable = !before.is_collapsed() && !child.is_collapsed();
                element = element.child(self.render_divider(
                    id,
                    index - 1,
                    axis,
                    (before.id(), child.id()),
                    resizable,
                    context,
                ));
            }
            let slot = self.render_node(child, Some(axis), window, context);
            let slot = if child.is_collapsed() {
                let extent = px(size::PANE_HEADER);
                slot.flex_none().map(|s| {
                    if axis == Axis::Row {
                        s.w(extent)
                    } else {
                        s.h(extent)
                    }
                })
            } else {
                let mut slot = slot.flex_basis(px(0.0)).flex_shrink_1().min_w_0().min_h_0();
                slot.style().flex_grow = Some(weight / open);
                slot
            };
            element = element.child(slot);
            previous = Some(child);
        }
        element
    }

    /// The gutter between the children `index` and `index + 1` of the split `split`, whose
    /// nodes are `pair`: a short grip in its middle that shows under the pointer and brightens
    /// while it is dragged. Next to a collapsed stack it is only space.
    fn render_divider(
        &self,
        split: NodeId,
        index: usize,
        axis: Axis,
        pair: (NodeId, NodeId),
        resizable: bool,
        context: &mut Context<Self>,
    ) -> impl IntoElement {
        let row = axis == Axis::Row;
        let bar = div()
            .id(("dock-divider", split.index() * MAX_CHILDREN + index))
            .flex_none()
            .map(|bar| {
                if row {
                    bar.w(px(DIVIDER)).h_full()
                } else {
                    bar.h(px(DIVIDER)).w_full()
                }
            });
        if !resizable {
            return bar;
        }
        let dragging = matches!(self.panes.dock_drag, Some(DockDrag::Divider { split: s, index: i, .. }) if s == split && i == index);
        let grip = div()
            .rounded_full()
            .bg(if dragging {
                ui().text_secondary
            } else {
                ui().border_strong
            })
            .map(|grip| {
                if row {
                    grip.w_0p5().h(px(GRIP))
                } else {
                    grip.w(px(GRIP)).h_0p5()
                }
            });
        bar.flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CONTROL))
            .cursor(if row {
                CursorStyle::ResizeColumn
            } else {
                CursorStyle::ResizeRow
            })
            .hover(|bar| bar.bg(ui().hover))
            .child(grip)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(move |this, event: &MouseDownEvent, _, context| {
                    let rectangles = {
                        let geometry = this.panes.geometry.borrow();
                        geometry.rectangle(pair.0).zip(geometry.rectangle(pair.1))
                    };
                    let Some((first, second)) = rectangles else { return };
                    let (from, first, second) = if row {
                        (f32::from(event.position.x), first.w, second.w)
                    } else {
                        (f32::from(event.position.y), first.h, second.h)
                    };
                    this.panes.dock_drag = Some(DockDrag::Divider {
                        split,
                        index,
                        axis,
                        from,
                        first,
                        second,
                    });
                    context.stop_propagation();
                    context.notify();
                }),
            )
    }

    /// A stack: a card with a header over its content. The chart view's header has its title and a pane stack's has a tab per pane over the pane of its
    /// shown tab. A collapsed stack is its header alone, or in a row a narrow strip with a button
    /// that expands it.
    fn render_stack(
        &self,
        stack: &Stack,
        parent: Option<Axis>,
        floating: bool,
        window: &Window,
        context: &mut Context<Self>,
    ) -> Div {
        let id = stack.id();
        let chart = stack.holds_chart();
        let record = recorder(&self.panes.geometry, move |geometry, rectangle| {
            geometry.nodes.push((id, rectangle));
            geometry.hits.push(Hit {
                id,
                rectangle,
                chart,
                docked: !floating,
            });
        });
        if chart {
            let view = match self.game {
                Game::Chunithm | Game::Umiguri => self
                    .render_timeline(window, context)
                    .min_w_0()
                    .min_h_0()
                    .into_any_element(),
                Game::Sekai | Game::Sonolus => self
                    .sekai
                    .update(context, |sekai, context| sekai.timeline(context)),
            };
            let header = Self::render_header(
                id,
                context,
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .child(badge().child(div().truncate().child(title(Item::Chart, self.game)))),
            );
            return div()
                .relative()
                .flex()
                .flex_col()
                .rounded(px(radius::OVERLAY))
                .overflow_hidden()
                .bg(ui().raised)
                .child(record)
                .child(header)
                .child(div().flex_1().min_h_0().flex().child(view))
                .child(crate::design::sheet_corners());
        }
        let focus = context.listener(move |this, _: &MouseDownEvent, _, context| {
            if floating {
                this.panes.layout.raise(id);
            }
            if this.panes.active_stack != Some(id) {
                this.panes.active_stack = Some(id);
                context.notify();
            }
        });
        let card = div()
            .relative()
            .flex()
            .flex_col()
            .rounded(px(radius::OVERLAY))
            .overflow_hidden()
            .bg(ui().raised)
            .capture_any_mouse_down(focus)
            .child(record);
        if stack.is_collapsed() && parent == Some(Axis::Row) {
            return card.items_center().pt_1().child(
                Button::new(("dock-expand", id.index()))
                    .ghost()
                    .xsmall()
                    .icon(IconName::Plus)
                    .tooltip(i18n::ui("Expand", "展開"))
                    .on_click(context.listener(move |this, _, _, context| {
                        this.panes.layout.toggle_collapsed(id);
                        context.notify();
                    })),
            );
        }
        let content = (!stack.is_collapsed()).then(|| {
            let Item::Pane(pane) = stack.active() else {
                unreachable!("only the chart view's stack holds the chart view")
            };
            let content = match pane {
                PaneKind::VisibleNotes => self.render_note_filter(context),
                PaneKind::Proofread => render_proofread(),
                PaneKind::FrontView => self.render_front_view(context),
                PaneKind::Waveform => self.render_waveform_pane(context),
                PaneKind::Overview => self.render_overview(context),
                PaneKind::Umiguri => self
                    .render_umiguri(context)
                    .bg(palette::colorref(palette::BACKGROUND, 1.0)),
                PaneKind::SekaiLibrary => div()
                    .flex()
                    .flex_col()
                    .child(self.sekai.update(context, |sekai, context| sekai.library(context))),
                PaneKind::SekaiPreview => self.render_sekai_preview(context),
                PaneKind::SekaiInspector => div()
                    .flex()
                    .flex_col()
                    .child(self.sekai.update(context, |sekai, context| sekai.inspector(context))),
            };
            content.flex_1().min_h_0()
        });
        card.child(self.render_tab_strip(stack, floating, context))
            .children(content)
            .when(!floating, |card| card.child(crate::design::sheet_corners()))
    }

    /// One tab of stack `id` at `index`, showing `item`: `selected` when it is the shown tab of the
    /// focused stack, `muted` when it is not shown.
    fn render_tab(
        id: NodeId,
        index: usize,
        item: Item,
        game: Game,
        selected: bool,
        muted: bool,
        context: &mut Context<Self>,
    ) -> Stateful<Div> {
        badge()
            .id(("dock-tab", tab_index(item)))
            .cursor_pointer()
            .when(muted, |tab| {
                tab.bg(gpui::transparent_black())
                    .text_color(ui().text_muted)
                    .hover(|tab| tab.bg(ui().hover).text_color(ui().text_secondary))
            })
            .when(!muted && !selected, |tab| {
                tab.text_color(ui().text_secondary)
            })
            .child(div().truncate().child(title(item, game)))
            .on_mouse_down(
                MouseButton::Left,
                context.listener(move |this, event: &MouseDownEvent, _, context| {
                    this.panes.layout.activate(id, index);
                    this.panes.active_stack = Some(id);
                    this.panes.dock_drag = Some(DockDrag::Carry {
                        carried: Carried::Tab(item),
                        from: event.position,
                        at: (0.0, 0.0),
                        live: false,
                        target: None,
                        preview: None,
                    });
                    context.stop_propagation();
                    context.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                context.listener(move |this, _, _, context| {
                    if let Item::Pane(pane) = item {
                        this.panes.toggle(pane);
                    }
                    context.stop_propagation();
                    context.notify();
                }),
            )
    }

    /// The header bar of stack `id`: a surface of its own over the stack's content, with `content`
    /// filling it from its start and the drag grip at its end, and the open hand over it.
    ///
    /// Pressing the header anywhere a tab or a button does not take the press carries the whole
    /// stack to another place in the workspace, or moves it while it floats.
    fn render_header(id: NodeId, context: &mut Context<Self>, content: impl IntoElement) -> Div {
        let grip = gpui::svg()
            .size(px(size::ICON_SM))
            .path(IconName::DotsSixVertical.path())
            .text_color(ui().text_muted);
        crate::chrome::row()
            .flex_none()
            .h(px(size::PANE_HEADER))
            .px_2()
            .gap_1()
            .bg(ui().header)
            .cursor(CursorStyle::OpenHand)
            .child(content)
            .child(
                div()
                    .flex_none()
                    .w(px(size::CONTROL))
                    .flex()
                    .justify_center()
                    .child(grip),
            )
            .on_mouse_down(
                MouseButton::Left,
                context.listener(move |this, event: &MouseDownEvent, _, context| {
                    let rectangle = this
                        .panes
                        .layout
                        .floating()
                        .iter()
                        .find(|f| f.stack().id() == id)
                        .map(dock::Floating::rectangle);
                    this.panes.dock_drag = Some(match rectangle {
                        Some(rectangle) => DockDrag::Move {
                            id,
                            from: event.position,
                            rectangle,
                            target: None,
                            preview: None,
                        },
                        None => DockDrag::Carry {
                            carried: Carried::Stack(id),
                            from: event.position,
                            at: (0.0, 0.0),
                            live: false,
                            target: None,
                            preview: None,
                        },
                    });
                    context.stop_propagation();
                }),
            )
    }

    /// The header of a pane stack: a tab for each pane, then the stack's collapse, float or dock,
    /// and close buttons.
    ///
    /// Pressing a tab shows it; dragging it carries it to another stack, beside one, to an edge
    /// of the workspace; nowhere else takes it. Dragging the rest of the header carries the whole stack
    /// ([`Self::render_header`]).
    fn render_tab_strip(&self, stack: &Stack, floating: bool, context: &mut Context<Self>) -> Div {
        let id = stack.id();
        let collapsed = stack.is_collapsed();
        let current = self.panes.active_stack == Some(id);
        let tabs = (stack.tabs().iter().enumerate())
            .map(|(index, &item)| {
                let shown = item == stack.active() && !collapsed;
                Self::render_tab(id, index, item, self.game, shown && current, !shown, context)
            })
            .collect::<Vec<_>>();
        let active = stack.active();
        let collapse = Button::new(("dock-collapse", id.index()))
            .ghost()
            .xsmall()
            .icon(if collapsed {
                IconName::Plus
            } else {
                IconName::Minus
            })
            .tooltip(if collapsed {
                i18n::ui("Expand", "展開")
            } else {
                i18n::ui("Collapse", "折りたたむ")
            })
            .on_click(context.listener(move |this, _, _, context| {
                this.panes.layout.toggle_collapsed(id);
                context.notify();
            }));
        let float = Button::new(("dock-float", id.index()))
            .ghost()
            .xsmall()
            .icon(if floating {
                IconName::LayoutDashboard
            } else {
                IconName::ExternalLink
            })
            .tooltip(if floating {
                i18n::ui("Dock", "ドッキング")
            } else {
                i18n::ui("Float", "フローティング")
            })
            .on_click(context.listener(move |this, _, _, context| {
                this.toggle_floating(id);
                context.notify();
            }));
        let close = Button::new(("dock-close", id.index()))
            .ghost()
            .xsmall()
            .icon(IconName::X)
            .tooltip(i18n::ui("Hide pane", "ペインを隠す"))
            .on_click(context.listener(move |this, _, _, context| {
                if let Item::Pane(pane) = active {
                    this.panes.toggle(pane);
                }
                context.notify();
            }));
        Self::render_header(
            id,
            context,
            crate::chrome::row()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(crate::chrome::row().min_w_0().gap_1().children(tabs))
                .child(div().flex_1().min_w_0())
                .child(shield(
                    crate::chrome::row()
                        .flex_none()
                        .gap_1()
                        .child(collapse)
                        .child(float)
                        .child(close),
                )),
        )
    }

    /// Floats the docked stack `id` where it is, or docks the floating one at the home of the
    /// pane it shows.
    fn toggle_floating(&mut self, id: NodeId) {
        let panes = &mut self.panes;
        if panes
            .layout
            .floating()
            .iter()
            .any(|floating| floating.stack().id() == id)
        {
            let Some(Item::Pane(pane)) = panes.layout.stack(id).map(Stack::active) else {
                return;
            };
            let (home, share) = panes.home(pane);
            panes.layout.move_stack(id, home, share);
            return;
        }
        let rectangle = {
            let geometry = panes.geometry.borrow();
            let Some(rectangle) = geometry.rectangle(id) else {
                return;
            };
            let bounds = geometry.local();
            let size = (
                rectangle.w.clamp(FLOAT_MIN.0, bounds.w * FLOAT_MAX),
                rectangle.h.clamp(FLOAT_MIN.1, bounds.h * FLOAT_MAX),
            );
            Rectangle {
                x: rectangle.x - geometry.dock.x + FLOAT_STEP,
                y: rectangle.y - geometry.dock.y + FLOAT_STEP,
                w: size.0,
                h: size.1,
            }
            .clamped(bounds)
        };
        panes
            .layout
            .move_stack(id, dock::Target::Float(rectangle), dock::SIDE_SHARE);
    }

    /// A floating stack, over the docked tree at its placement, with a corner that resizes it.
    fn render_floating(
        &self,
        floating: &dock::Floating,
        window: &Window,
        context: &mut Context<Self>,
    ) -> Div {
        let (stack, rectangle) = (floating.stack(), floating.rectangle());
        let id = stack.id();
        let collapsed = stack.is_collapsed();
        let corner = (!collapsed).then(|| {
            div()
                .id(("dock-corner", id.index()))
                .absolute()
                .right_0()
                .bottom_0()
                .size(px(CORNER))
                .cursor(CursorStyle::ResizeUpLeftDownRight)
                .on_mouse_down(
                    MouseButton::Left,
                    context.listener(move |this, event: &MouseDownEvent, _, context| {
                        this.panes.dock_drag = Some(DockDrag::Size {
                            id,
                            from: event.position,
                            rectangle,
                        });
                        context.stop_propagation();
                    }),
                )
        });
        let placed = Rectangle {
            h: if collapsed { size::PANE_HEADER } else { rectangle.h },
            ..rectangle
        };
        place(self.render_stack(stack, None, true, window, context), placed)
            .occlude()
            .border_1()
            .border_color(ui().border_strong)
            .shadow_lg()
            .children(corner)
    }

    /// While a tab or stack is carried: the area its drop would fill and its title by the
    /// pointer.
    fn render_carried(&self) -> Option<impl IntoElement> {
        let (carried, at, preview) = match self.panes.dock_drag? {
            DockDrag::Carry {
                carried,
                at,
                live: true,
                preview,
                ..
            } => (carried, at, preview),
            DockDrag::Move {
                id,
                preview: Some(rectangle),
                ..
            } => (Carried::Stack(id), (rectangle.x, rectangle.y), Some(rectangle)),
            _ => return None,
        };
        let item = match carried {
            Carried::Tab(item) => Some(item),
            Carried::Stack(id) => self.panes.layout.stack(id).map(Stack::active),
        }?;
        let area = preview.map(|rectangle| {
            place(div(), rectangle)
                .rounded(px(radius::OVERLAY))
                .bg(ui().accent_container.opacity(DROP_AREA_OPACITY))
                .border_2()
                .border_color(ui().accent)
        });
        let label = div()
            .absolute()
            .left(px(at.0 + GHOST_OFFSET))
            .top(px(at.1 + GHOST_OFFSET))
            .h(px(size::CONTROL))
            .px_3()
            .flex()
            .items_center()
            .rounded_full()
            .bg(ui().overlay)
            .border_1()
            .border_color(ui().border_strong)
            .shadow_md()
            .type_body()
            .child(title(item, self.game));
        Some(div().absolute().inset_0().children(area).child(label))
    }

    /// The Visible Notes list (`CPaneVisibleNotes`): a row per kind with its toolbar image, its
    /// name and a check while its notes are shown. A click toggles the row
    /// ([`NoteFilter::click`]).
    fn render_note_filter(&self, context: &mut Context<Self>) -> Div {
        let filter: NoteFilter = self.note_filter;
        let rows = note_filter::ROWS.iter().enumerate().map(|(index, row)| {
            let checked = filter.is_checked(index);
            let icon = row.image.and_then(|id| self.menu_icon(id));
            div()
                .id(("note-filter-row", index))
                .flex_none()
                .h(px(size::ROW))
                .px_2()
                .rounded(px(radius::CONTROL))
                .flex()
                .items_center()
                .gap(px(TEXT_MARGIN))
                .cursor_pointer()
                .hover(|r| r.bg(ui().hover))
                .active(|r| r.bg(ui().pressed))
                .child(
                    div()
                        .flex_none()
                        .w(px(ICON.0))
                        .children(icon.map(|icon| icon.render(!checked, ui().text.to_rgb()))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .type_body()
                        .when(index == 0, |label| {
                            label.font_weight(gpui::FontWeight::SEMIBOLD)
                        })
                        .text_color(if checked { ui().text } else { ui().text_muted })
                        .child(row.label),
                )
                .child(
                    div()
                        .flex_none()
                        .size(px(size::ICON))
                        .when(checked, |mark| {
                            mark.child(
                                gpui::svg()
                                    .path(IconName::Check.path())
                                    .text_color(ui().text)
                                    .size(px(size::ICON)),
                            )
                        }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    context.listener(move |this, _: &MouseDownEvent, _, context| {
                        this.note_filter.click(index);
                        context.notify();
                    }),
                )
        });
        div().p_1().child(
            crate::scroll_frame::ScrollFrame::new(
                "visible-notes-scroll",
                div()
                    .id("visible-notes")
                    .size_full()
                    .flex()
                    .flex_col()
                    .scroll_gutter()
                    .children(rows),
            )
            .track(&self.panes.list_scroll),
        )
    }

    /// The Front View (`CPaneFrontView`), drawn from the chart and the cursor at every render,
    /// as Margrete redraws it with the chart view. The wheel goes to [`FrontView::wheel`], and
    /// dragging a node moves its lane and AIR height. A press off the nodes adds a point with
    /// [`FrontView::add_at`] and drags it.
    /// A Ctrl-drag draws a freehand AIR-CRUSH at the cursor ([`crate::air_shapes::freehand`]).
    fn render_front_view(&self, context: &mut Context<Self>) -> Div {
        let (view, chart, index) = (
            self.panes.front_view,
            Rc::clone(&self.chart),
            self.note_index(),
        );
        let highlight: Vec<NotePath> = self
            .selection
            .notes()
            .cloned()
            .chain(self.hover_note.clone())
            .collect();
        let (cursor, timeline, control_notes) = (
            self.cursor,
            self.timeline,
            self.control_notes && !self.playing(),
        );
        let (stroke, extended) = (
            self.panes.stroke.clone().unwrap_or_default(),
            self.chart.metadata.extended_field,
        );
        let front_bounds = Rc::clone(&self.panes.front_bounds);
        let content = canvas(
            move |bounds, _, _| {
                front_bounds.set(bounds);
            },
            move |bounds, (), window, context| {
                let scene = front_view::Scene {
                    chart: &chart,
                    index: &index,
                    cursor,
                    timeline,
                    control_notes,
                    highlight: &highlight,
                };
                view.paint(bounds, &scene, window, context);
                view.paint_stroke(bounds, extended, &stroke, window);
            },
        )
        .size_full();
        let area = div()
            .id("front-view")
            .size_full()
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event: &MouseDownEvent, _, context| {
                    if this.playing() {
                        return;
                    }
                    let bounds = this.panes.front_bounds.get();
                    if event.modifiers.control {
                        let at = this.panes.front_view.stroke_point(
                            bounds,
                            this.chart.metadata.extended_field,
                            event.position,
                        );
                        this.panes.stroke = Some(vec![at]);
                        context.stop_propagation();
                        context.notify();
                        return;
                    }
                    let index = this.note_index();
                    let scene = front_view::Scene {
                        chart: &this.chart,
                        index: &index,
                        cursor: this.cursor,
                        timeline: this.timeline,
                        control_notes: this.control_notes,
                        highlight: &[],
                    };
                    if let Some(hit) = this.panes.front_view.hit(bounds, &scene, event.position) {
                        this.press_from(Rc::clone(&this.chart));
                        this.panes.front_drag = Some(hit);
                        context.stop_propagation();
                        context.notify();
                    } else {
                        this.add_front_point(event.position, event.modifiers.shift);
                        context.stop_propagation();
                        context.notify();
                    }
                }),
            )
            .on_scroll(context.listener(|this, event: &ScrollEvent, _, context| {
                // Shift turns the wheel sideways, as the chart view reads it.
                let units = super::wheel_units(event.delta, event.modifiers.shift) as i32;
                if this.panes.front_view.wheel(
                    units,
                    event.modifiers.control,
                    event.modifiers.shift,
                ) {
                    context.notify();
                }
            }))
            .on_mouse_move(context.listener(|this, event: &MouseMoveEvent, _, context| {
                let index = this.note_index();
                let scene = front_view::Scene {
                    chart: &this.chart,
                    index: &index,
                    cursor: this.cursor,
                    timeline: this.timeline,
                    control_notes: this.control_notes,
                    highlight: &[],
                };
                let hover = this
                    .panes
                    .front_view
                    .hit(this.panes.front_bounds.get(), &scene, event.position)
                    .map(|hit| hit.0);
                if hover != this.panes.front_hover {
                    this.panes.front_hover = hover;
                    context.notify();
                }
            }))
            .on_hover(context.listener(|this, hovered: &bool, _, context| {
                if !hovered && this.panes.front_hover.take().is_some() {
                    context.notify();
                }
            }));
        div().child(area)
    }

    /// The Overview ([`crate::overview`]), drawn from the chart, the chart view's range and its
    /// cursor at every render. A click on a measure moves the cursor to its start, and the
    /// wheel scrolls the columns.
    fn render_overview(&self, context: &mut Context<Self>) -> Div {
        let (view, chart, cursor) = (self.panes.overview, Rc::clone(&self.chart), self.cursor);
        let note_index = self.note_index();
        let layout = self.layout();
        let range = (layout.bottom_tick, layout.top_tick());
        let bounds = Rc::clone(&self.panes.overview_bounds);
        let content = canvas(
            move |painted, _, _| bounds.set(painted),
            move |painted, (), window, context| {
                view.paint(
                    painted,
                    &overview::Scene {
                        chart: &chart,
                        view: range,
                        cursor,
                    },
                    Some(&note_index),
                    window,
                    context,
                );
            },
        )
        .size_full();
        div()
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event: &MouseDownEvent, _, context| {
                    let layout = this.layout();
                    let scene = overview::Scene {
                        chart: &this.chart,
                        view: (layout.bottom_tick, layout.top_tick()),
                        cursor: this.cursor,
                    };
                    if let Some(tick) = this.panes.overview.bar_at(
                        this.panes.overview_bounds.get(),
                        &scene,
                        event.position,
                    ) {
                        this.jump_to(tick, context);
                        context.notify();
                    }
                }),
            )
            .on_scroll(context.listener(|this, event: &ScrollEvent, _, context| {
                if this
                    .panes
                    .overview
                    .wheel(super::wheel_units(event.delta, false) as i32)
                {
                    context.notify();
                }
            }))
    }

    /// Resets and seeks the embedded UMIGURI engine to `time_seconds`.
    pub(super) fn sync_umiguri_seek(&mut self, time_seconds: f64) {
        if let Some(engine) = &mut self.engine {
            engine.stop_result_music();
        }
        let version = self.chart_version();
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(
            &self.chart,
            version,
            self.settings.umiguri.mirror,
            self.settings.force_fixed_judgment,
            time_seconds,
            Reload::Now,
        );
        let pane_reference = &mut *pane;
        pane_reference.engine.seek(&pane_reference.compiled, time_seconds);
    }

    /// Advances the embedded UMIGURI gameplay engine by one playback frame.
    pub(super) fn step_umiguri(&mut self, time_seconds: f64, delta_time: f64) -> Vec<chunithm_gameplay::SoundEvent> {
        let version = self.chart_version();
        let difficulty_index = match self.chart.metadata.difficulty {
            chunithm_charting::model::Difficulty::Basic => 0,
            chunithm_charting::model::Difficulty::Advanced => 1,
            chunithm_charting::model::Difficulty::Expert => 2,
            chunithm_charting::model::Difficulty::Master => 3,
            chunithm_charting::model::Difficulty::Ultima => 4,
            chunithm_charting::model::Difficulty::WorldsEnd => 5,
        };
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(
            &self.chart,
            version,
            self.settings.umiguri.mirror,
            self.settings.force_fixed_judgment,
            time_seconds,
            Reload::Debounce,
        );
        pane.input.step_frame();
        let pane_reference = &mut *pane;
        pane_reference.engine.chart_difficulty = difficulty_index;
        let was_result_ready = pane_reference.engine.result_ready_age.is_some();
        let events = pane_reference.engine.update(
            &pane_reference.compiled,
            time_seconds,
            delta_time,
            &pane_reference.input,
            &self.settings.umiguri,
            true,
        );
        if !was_result_ready
            && pane_reference.engine.result_ready_age.is_some()
            && self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData
        {
            let title = if self.chart.metadata.title.is_empty() {
                "Untitled"
            } else {
                self.chart.metadata.title.as_str()
            };
            let level = &self.chart.metadata.play_level;
            let key = chunithm_game_data::profile::ChunithmProfile::chart_key(title, difficulty_index, level);
            let pack =
                chunithm_rendering::get_or_load_pack(&self.settings.umiguri.chunithm_data_directory);
            let cc = pack
                .as_deref()
                .and_then(|p| {
                    p.game_data
                        .catalog
                        .music
                        .iter()
                        .find(|m| m.title.eq_ignore_ascii_case(title))
                        .and_then(|m| {
                            m.fumens
                                .iter()
                                .find(|f| f.difficulty == self.chart.metadata.difficulty)
                        })
                        .map(|f| f.chart_constant)
                })
                .unwrap_or_else(|| {
                    chunithm_game_data::profile::ChunithmProfile::estimate_chart_constant(level)
                });
            let s = pane_reference.engine.summary;
            let cleared = pane_reference.engine.is_cleared();
            let fallback_rating = f32::from(self.settings.umiguri.player_rating_x100) / HUNDREDTHS;
            if let Ok(mut profile) = chunithm_game_data::profile::global_profile().lock() {
                let _ = profile.record_play(
                    pack.as_deref().map(|p| p.game_data.database.as_ref()),
                    &key,
                    cc,
                    s.score,
                    cleared,
                    s.is_full_combo(),
                    s.is_all_justice(),
                    s.is_all_justice() && s.justice == 0,
                    fallback_rating,
                );
            }
        }
        events
    }

    /// Routes a key-down event to the embedded UMIGURI pane when it is open, focused, and in manual play mode.
    pub(super) fn umiguri_key_down(&mut self, keystroke: &gpui::Keystroke) -> bool {
        if !self.panes.is_visible(PaneKind::Umiguri) || self.settings.umiguri.auto_play {
            return false;
        }
        let m = keystroke.modifiers;
        if m.control || m.alt || m.platform {
            return false;
        }
        let mut pane = self.panes.umiguri.borrow_mut();
        if !pane.focused {
            return false;
        }
        if keystroke.key == "escape" {
            pane.focused = false;
            pane.input.clear();
            return true;
        }
        if keystroke.key == "space" || self.paused_playback.is_some() {
            return false;
        }
        let key_text = keystroke
            .key_char
            .as_deref()
            .unwrap_or(keystroke.key.as_str());
        pane.input
            .on_key_down(&self.settings.umiguri.keymap, key_text)
    }

    /// Routes a key-up event to the embedded UMIGURI pane so held sensors release cleanly.
    pub(super) fn umiguri_key_up(&mut self, keystroke: &gpui::Keystroke) -> bool {
        if !self.panes.is_visible(PaneKind::Umiguri) {
            return false;
        }
        let key_text = keystroke
            .key_char
            .as_deref()
            .unwrap_or(keystroke.key.as_str());
        self.panes
            .umiguri
            .borrow_mut()
            .input
            .on_key_up(&self.settings.umiguri.keymap, key_text)
    }

    /// Native embedded UMIGURI 3D gameplay view and its controls strip, which `render_umiguri`
    /// puts below it.
    #[expect(
        clippy::too_many_lines,
        reason = "GPUI view combining 3D canvas and quick-controls bar"
    )]
    fn render_umiguri_parts(&self, context: &mut Context<Self>) -> (Div, Div) {
        let time_seconds = self.playback_seconds();
        let playing = self.playing();
        let paused_frozen = !playing && self.paused_playback.is_some();
        let version = self.chart_version();
        let reload = if self.any_drag_active() {
            Reload::Hold
        } else if playing {
            Reload::Debounce
        } else {
            Reload::Now
        };
        {
            let mut pane = self.panes.umiguri.borrow_mut();
            pane.ensure_compiled(
                &self.chart,
                version,
                self.settings.umiguri.mirror,
                self.settings.force_fixed_judgment,
                time_seconds,
                reload,
            );
            // Always throttled: an unthrottled check stats the jacket on disk every frame.
            pane.sync_jacket(self.path.as_deref(), &self.chart.metadata.jacket, true);
            pane.cache.freeze_size = self.panes.dragging_layout();
            if !playing && !paused_frozen {
                pane.sync_paused_time(time_seconds);
            }
        }
        let pane_rc = Rc::clone(&self.panes.umiguri);
        let bounds_cell = Rc::clone(&self.panes.umiguri_bounds);
        let u_settings = self.settings.umiguri.clone();
        let metadata = chunithm_gameplay::ChartInformation {
            title: if self.chart.metadata.title.is_empty() {
                String::from("Untitled")
            } else {
                self.chart.metadata.title.clone()
            },
            artist: self.chart.metadata.artist.clone(),
            difficulty: self.chart.metadata.difficulty,
            level: self.chart.metadata.play_level.clone(),
            we_attribute: self.chart.metadata.we_attribute.clone(),
        };
        let view_canvas = canvas(
            |_, _, _| {},
            move |painted, (), window, context| {
                bounds_cell.set(painted);
                let mut pane = pane_rc.borrow_mut();
                let pane = &mut *pane;
                lumina_game_view::paint_game_view(
                    painted,
                    &pane.compiled,
                    &metadata,
                    &pane.engine,
                    &pane.input,
                    &u_settings,
                    pane.focused,
                    &mut pane.cache,
                    window,
                    context,
                );
            },
        )
        .size_full();

        let u = &self.settings.umiguri;
        // A value with a step button on each side: `id` names the buttons and `step` gets -1 or 1.
        let stepper =
            |id: &'static str, value: String, step: fn(&mut Self, i32), context: &mut Context<Self>| {
                crate::chrome::row()
                    .gap_0p5()
                    .child(
                        Button::new((id, 0_usize))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Minus)
                            .on_click(context.listener(move |this, _, _, context| {
                                step(this, -1);
                                context.notify();
                            })),
                    )
                    .child(div().px_1().type_metadata().tabular().child(value))
                    .child(
                        Button::new((id, 1_usize))
                            .ghost()
                            .xsmall()
                            .icon(IconName::Plus)
                            .on_click(context.listener(move |this, _, _, context| {
                                step(this, 1);
                                context.notify();
                            })),
                    )
            };
        let speed = stepper(
            "umi-spd",
            format!("{} {}", i18n::ui("Speed", "速度"), u.scroll_speed_label()),
            |this, by| chunithm_gameplay::step_scroll_speed(&mut this.settings.umiguri, by),
            context,
        );
        let wall = stepper(
            "umi-wall",
            format!("{} {}", i18n::ui("Wall", "壁"), u.field_wall),
            |this, by| {
                let wall = &mut this.settings.umiguri.field_wall;
                *wall = if by < 0 {
                    wall.saturating_sub(1)
                } else {
                    (*wall + 1).min(HIGHEST_FIELD_WALL)
                };
            },
            context,
        );
        let rate_percent = super::playback::speed_position(self.settings.playback_rate);
        let rate_control = stepper(
            "umi-rate",
            format!("{:.2}x", f64::from(rate_percent) / 100.0),
            |this, by| {
                let current = super::playback::speed_position(this.settings.playback_rate);
                let next = (current + by * playback_rate_control::STEP).clamp(playback_rate_control::LOWEST, playback_rate_control::HIGHEST);
                this.settings.playback_rate = next;
            },
            context,
        );
        let loop_a_set = self.loop_a.is_some();
        let loop_b_set = self.loop_b.is_some();
        let controls =
            crate::chrome::row()
                .flex_none()
                .w_full()
                .h(px(size::PANE_HEADER))
                .px_2()
                .gap_2()
                .justify_center()
                .bg(ui().raised)
                .border_t_1()
                .border_color(ui().border)
                .child(rate_control)
                .child(
                    Button::new("umi-loop-a")
                        .ghost()
                        .small()
                        .label("A")
                        .selected(loop_a_set)
                        .tooltip(i18n::ui(
                            "Set/clear A-B loop start at cursor",
                            "カーソル位置にA-Bループ開始点(A)を設定/解除",
                        ))
                        .on_click(context.listener(|this, _, _, context| {
                            this.loop_a = if this.loop_a.is_some() {
                                None
                            } else {
                                Some(this.cursor)
                            };
                            context.notify();
                        })),
                )
                .child(
                    Button::new("umi-loop-b")
                        .ghost()
                        .small()
                        .label("B")
                        .selected(loop_b_set)
                        .tooltip(i18n::ui(
                            "Set/clear A-B loop end at cursor",
                            "カーソル位置にA-Bループ終了点(B)を設定/解除",
                        ))
                        .on_click(context.listener(|this, _, _, context| {
                            this.loop_b = if this.loop_b.is_some() {
                                None
                            } else {
                                Some(this.cursor)
                            };
                            context.notify();
                        })),
                )
                .child(speed)
                .child(
                    Button::new("umi-mir")
                        .ghost()
                        .small()
                        .icon(IconName::FlipHorizontal2)
                        .label(i18n::ui("Mirror", "ミラー"))
                        .selected(u.mirror)
                        .on_click(context.listener(|this, _, _, context| {
                            this.settings.umiguri.mirror = !this.settings.umiguri.mirror;
                            this.discard_paused_playback();
                            let seconds = this.playback_seconds();
                            this.sync_umiguri_seek(seconds);
                            context.notify();
                        })),
                )
                .child(wall)
                .child(
                    Button::new("umi-reset")
                        .ghost()
                        .small()
                        .icon(IconName::RotateCw)
                        .tooltip(i18n::ui(
                            "Restart from the cursor",
                            "カーソル位置からやり直す",
                        ))
                        .on_click(context.listener(|this, _, _, context| {
                            this.discard_paused_playback();
                            let seconds = this.playback_seconds();
                            this.sync_umiguri_seek(seconds);
                            context.notify();
                        })),
                )
                .child(
                    Button::new("umi-settings")
                        .ghost()
                        .small()
                        .icon(IconName::Settings)
                        .tooltip(i18n::ui("Playback settings", "プレイバック設定"))
                        .on_click(context.listener(|this, _, window, context| {
                            this.open_umiguri_preferences(window, context);
                        })),
                )
                .child(
                    Button::new("umi-close")
                        .ghost()
                        .small()
                        .icon(IconName::X)
                        .tooltip(i18n::ui("Hide pane", "ペインを隠す"))
                        .on_click(context.listener(|this, _, _, context| {
                            this.panes.toggle(PaneKind::Umiguri);
                            context.notify();
                        })),
                );

        let result_overlay = self
            .settings
            .umiguri
            .show_result_overlay
            .then(|| {
                let pane = self.panes.umiguri.borrow();
                let s = pane.engine.summary;
                if self.settings.umiguri.skin_mode == lumina_play_settings::SkinMode::ChunithmData {
                    return pane.engine.result_ready_age.is_some().then(|| {
                        div().absolute().bottom(px(result_panel::REPLAY_MARGIN)).right(px(result_panel::REPLAY_MARGIN)).child(
                            Button::new("umi-result-replay-srd")
                                .small()
                                .icon(IconName::RotateCw)
                                .label(i18n::ui("Replay", "リプレイ"))
                                .on_click(context.listener(|this, _, _, context| {
                                    this.start_playback(super::playback::PlayFrom::Start, context);
                                })),
                        )
                    });
                }
                (s.total_notes > 0 && s.judged >= s.total_notes).then(|| {
                    let rank = chunithm_gameplay::Rank::from_score(s.score);
                    let badge = if s.score >= result_badge::ALL_JUSTICE_CRITICAL_SCORE {
                        ("ALL JUSTICE CRITICAL", result_badge::ALL_JUSTICE_CRITICAL)
                    } else if s.is_all_justice() {
                        ("ALL JUSTICE", result_badge::ALL_JUSTICE)
                    } else if s.is_full_combo() {
                        ("FULL COMBO", result_badge::FULL_COMBO)
                    } else if pane.engine.display_gauge >= result_badge::CLEAR_GAUGE_BLOCKS {
                        ("CLEAR", result_badge::CLEAR)
                    } else {
                        ("PLAY", result_badge::PLAY)
                    };
                    let title = if self.chart.metadata.title.is_empty() {
                        "Untitled".to_owned()
                    } else {
                        self.chart.metadata.title.clone()
                    };
                    let artist = self.chart.metadata.artist.clone();
                    let level = self.chart.metadata.play_level.clone();
                    let difficulty_label =
                        format!("{:?}", self.chart.metadata.difficulty).to_ascii_uppercase();
                    let palette = ui();
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(gpui::rgba(result_panel::SCRIM))
                        .child(
                            div()
                                .w(px(result_panel::WIDTH))
                                .p(px(result_panel::PADDING))
                                .rounded(px(radius::CARD))
                                .bg(palette.raised)
                                .border_1()
                                .border_color(palette.border)
                                .flex()
                                .flex_col()
                                .gap(px(result_panel::SECTION_GAP))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(result_panel::HEADER_GAP))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap(px(result_panel::TITLE_GAP))
                                                .child(
                                                    div()
                                                        .type_title()
                                                        .text_color(palette.text)
                                                        .truncate()
                                                        .child(title),
                                                )
                                                .child(
                                                    div()
                                                        .type_caption()
                                                        .text_color(palette.text_muted)
                                                        .truncate()
                                                        .child(format!(
                                                            "{artist}  •  {difficulty_label} {level}"
                                                        )),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px(px(result_panel::RANK_PADDING_X))
                                                .py(px(result_panel::RANK_PADDING_Y))
                                                .rounded(px(radius::CONTROL))
                                                .bg(gpui::rgb(result_panel::RANK_BACKGROUND))
                                                .border_1()
                                                .border_color(gpui::rgb(rank.color()))
                                                .text_xl()
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(gpui::rgb(rank.color()))
                                                .child(rank.label()),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .justify_between()
                                        .px(px(result_panel::SCORE_PADDING_X))
                                        .py(px(result_panel::SCORE_PADDING_Y))
                                        .rounded(px(radius::CONTROL))
                                        .bg(palette.base)
                                        .child(
                                            div()
                                                .text_2xl()
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .tabular()
                                                .text_color(palette.text)
                                                .child(format_score_commas(s.score)),
                                        )
                                        .child(
                                            div()
                                                .px(px(result_panel::BADGE_PADDING_X))
                                                .py(px(result_panel::BADGE_PADDING_Y))
                                                .rounded(px(radius::CONTROL))
                                                .bg(gpui::rgb(badge.1))
                                                .text_xs()
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(gpui::rgb(result_panel::BADGE_TEXT))
                                                .child(badge.0),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(result_panel::STATISTICS_GAP))
                                        .child(result_statistic_cell(
                                            "J-CRITICAL",
                                            s.justice_critical,
                                            judgment_color::JUSTICE_CRITICAL,
                                        ))
                                        .child(result_statistic_cell("JUSTICE", s.justice, judgment_color::JUSTICE))
                                        .child(result_statistic_cell("ATTACK", s.attack, judgment_color::ATTACK))
                                        .child(result_statistic_cell("MISS", s.miss, judgment_color::MISS)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .pt(px(result_panel::FOOTER_PADDING_TOP))
                                        .child(
                                            div()
                                                .type_caption()
                                                .text_color(palette.text_muted)
                                                .tabular()
                                                .child(format!(
                                                    "MAX COMBO  {} / {}",
                                                    s.max_combo, s.total_notes
                                                )),
                                        )
                                        .child(
                                            Button::new("umi-result-replay")
                                                .small()
                                                .icon(IconName::RotateCw)
                                                .label(i18n::ui("Replay", "リプレイ"))
                                                .on_click(context.listener(|this, _, _, context| {
                                                    this.start_playback(
                                                        super::playback::PlayFrom::Start,
                                                        context,
                                                    );
                                                })),
                                        ),
                                ),
                        )
                })
            })
            .flatten();

        let missing_chunithm_data = self.game == Game::Chunithm
            && chunithm_rendering::get_or_load_pack(&self.settings.umiguri.chunithm_data_directory)
                .is_none();

        let game = if missing_chunithm_data {
            let configured = self.settings.umiguri.chunithm_data_directory.trim();
            let (heading, description) = if configured.is_empty() {
                (
                    i18n::ui(
                        "Set CHUNITHM game folder",
                        "CHUNITHM データフォルダを設定",
                    )
                    .to_owned(),
                    i18n::ui(
                        "Choose your CHUNITHM folder (containing App/data) in Settings to render game art, stages, HUD, and audio. UMIGURI mode uses the built-in skin.",
                        "設定で CHUNITHM フォルダ（App/data を含む）を指定すると、ゲームアート・ステージ・HUD・音声で再生できます。",
                    )
                    .to_owned(),
                )
            } else {
                (
                    i18n::ui(
                        "CHUNITHM game folder not found",
                        "CHUNITHM データフォルダが見つかりません",
                    )
                    .to_owned(),
                    format!(
                        "Could not find App/data at \"{configured}\". Choose your CHUNITHM folder in Settings to load game art, stages, HUD, and audio."
                    ),
                )
            };
            let action = Button::new("chu-open-settings")
                .primary()
                .action()
                .icon(IconName::Settings)
                .label(i18n::ui("Open Chunithm Settings", "CHUNITHM 設定を開く"))
                .on_click(context.listener(|this, _, window, context| {
                    this.open_umiguri_preferences(window, context);
                }))
                .into_any_element();
            div().size_full().flex().bg(ui().raised).child(
                crate::design::empty_state(
                    IconName::FolderOpen,
                    heading,
                    description,
                    Some(action),
                ),
            )
        } else {
            div().size_full().child(
                div()
                    .id("umiguri-canvas")
                    .relative()
                    .size_full()
                    .overflow_hidden()
                    .child(view_canvas)
                    .children(result_overlay)
                    .on_mouse_down(
                        MouseButton::Left,
                        context.listener(|this, _, _, context| {
                            this.panes.umiguri.borrow_mut().focused = true;
                            context.notify();
                        }),
                    ),
            )
        };
        (game, controls)
    }

    fn render_umiguri(&self, context: &mut Context<Self>) -> Div {
        let (game, controls) = self.render_umiguri_parts(context);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(game.flex_1().min_h_0())
            .when(self.panes.umiguri_controls_shown, |d| d.child(controls))
    }

    fn render_sekai_preview(&self, context: &mut Context<Self>) -> Div {
        if self.game == Game::Sekai && !crate::sekai::skin::current().has_sprites() {
            let configured = self.settings.sekai_data_directory.trim();
            let (heading, description) = if configured.is_empty() {
                (
                    i18n::ui(
                        "Set Project SEKAI game assets",
                        "プロジェクトセカイのゲームアセットを設定",
                    )
                    .to_owned(),
                    i18n::ui(
                        "Extract a Project SEKAI .xapk / .apk or choose an extracted assets folder in Settings to render game art and HUD. Sonolus mode uses the built-in skin.",
                        "設定でプロジェクトセカイの .xapk / .apk を抽出するか、抽出済みアセットフォルダを指定すると、ゲームアートと HUD で再生できます。Sonolus モードは内蔵スキンを使用します。",
                    )
                    .to_owned(),
                )
            } else {
                (
                    i18n::ui(
                        "Project SEKAI game assets not found",
                        "プロジェクトセカイのゲームアセットが見つかりません",
                    )
                    .to_owned(),
                    format!(
                        "Could not find extracted playfield textures at \"{configured}\". Extract a .xapk / .apk or choose your assets folder in Settings."
                    ),
                )
            };
            let action = Button::new("sekai-open-settings")
                .primary()
                .action()
                .icon(IconName::Settings)
                .label(i18n::ui(
                    "Open Project Sekai Settings",
                    "プロジェクトセカイ設定を開く",
                ))
                .on_click(context.listener(|this, _, window, context| {
                    this.open_sekai_preferences(window, context);
                }))
                .into_any_element();
            return div().size_full().flex().bg(ui().raised).child(
                crate::design::empty_state(
                    IconName::FolderOpen,
                    heading,
                    description,
                    Some(action),
                ),
            );
        }
        div().flex().child(self.sekai.read(context).preview())
    }

    /// Adds a point under the Front View pointer `position` at the cursor and starts dragging
    /// it; with `free` its height is not snapped. The release makes the undo step.
    fn add_front_point(&mut self, position: Point<Pixels>, free: bool) {
        let (bounds, view, at) = (
            self.panes.front_bounds.get(),
            self.panes.front_view,
            (self.cursor, self.timeline),
        );
        let before = Rc::clone(&self.chart);
        let index = self.note_index();
        let Some(path) = view.add_at(
            bounds,
            Rc::make_mut(&mut self.chart),
            &index,
            at,
            position,
            free,
        ) else {
            self.chart = before;
            self.message = "No AIR-SLIDE or AIR-CRUSH at the cursor to add a point to".into();
            return;
        };
        self.bump_chart();
        let (lane, height) = view.lane_height_at(bounds, self.chart.metadata.extended_field, position);
        let grab = path
            .get(&self.chart.notes)
            .map_or((0, 0), |note| (lane - note.x, height - note.height));
        self.press_from(before);
        self.selection.clear();
        self.panes.front_drag = Some((path, grab.0, grab.1));
    }

    /// Handles an active Front View node drag or stroke, Waveform BGM-offset drag or 3D Preview turn;
    /// returns `true` if one of the panes consumed the drag event.
    pub(super) fn drag_panes(&mut self, position: Point<Pixels>, shift: bool) -> bool {
        if let Some((ref mut path, grab_lane, grab_height)) = self.panes.front_drag {
            let bounds = self.panes.front_bounds.get();
            let (lane, raw_height) = self.panes.front_view.lane_height_at(
                bounds,
                self.chart.metadata.extended_field,
                position,
            );
            let target_x = lane - grab_lane;
            let raw_target_height = (raw_height - grab_height).clamp(0, MAX_AIR_HEIGHT);
            let target_height = if shift {
                raw_target_height
            } else {
                front_view::snap_height(raw_target_height, self.panes.front_view.height_step())
            };
            let target = Target {
                x: Some(target_x),
                height: Some(target_height),
                ..Target::default()
            };
            let linked = !self.unlink_begins;
            if let Some(moved) =
                adjust::move_note(Rc::make_mut(&mut self.chart), path, target, linked)
            {
                if moved != *path {
                    self.selection.clear();
                    *path = moved;
                }
                self.bump_chart();
            }
            return true;
        }
        if let Some((press_tick, start_offset)) = self.panes.wave_drag {
            let bounds = self.panes.wave_bounds.get();
            let current_tick = waveform::tick_at(
                bounds,
                self.zoom,
                self.scroll,
                self.chart.metadata.extended_field,
                position.y,
            );
            let delta = self.chart.events.seconds_at(Tick(current_tick))
                - self.chart.events.seconds_at(Tick(press_tick));
            let next = ((start_offset + delta) * MILLISECONDS_PER_SECOND).round() / MILLISECONDS_PER_SECOND;
            if (self.chart.metadata.bgm_offset - next).abs() > f64::EPSILON {
                Rc::make_mut(&mut self.chart).metadata.bgm_offset = next;
                self.bump_chart();
            }
            self.panes.hover = Some(position.y);
            return true;
        }
        if let Some(stroke) = &mut self.panes.stroke {
            stroke.push(self.panes.front_view.stroke_point(
                self.panes.front_bounds.get(),
                self.chart.metadata.extended_field,
                position,
            ));
            return true;
        }
        false
    }

    /// Decodes the music for the Waveform pane when the pane is shown and the music changed.
    ///
    /// Margrete decodes it when the chart loads its music (`FUN_1400c4310`) and blocks while
    /// it does; the port decodes on a background task and draws the music once it is ready.
    pub(super) fn load_waveform(&mut self, context: &mut Context<Self>) {
        if !self.panes.is_shown(PaneKind::Waveform) {
            return;
        }
        let Some(path) = self.music_path() else {
            self.panes.wave = None;
            self.panes.wave_loading = false;
            self.panes.wave_generation = self.panes.wave_generation.wrapping_add(1);
            self.panes.wave_cache.borrow_mut().clear();
            return;
        };
        if self
            .panes
            .wave
            .as_ref()
            .is_some_and(|(loaded, _)| *loaded == path)
        {
            return;
        }
        self.panes.wave = Some((path.clone(), None));
        self.panes.wave_loading = true;
        context.spawn(async move |this, cx| {
            let decode = path.clone();
            let wave = cx
                .background_executor()
                .spawn(async move { {
                    lumina_playback::open_audio_file(&decode)
                        .ok()
                        .map(Waveform::decode)
                } })
                .await;
            // The window may have closed, which leaves nothing to draw.
            this.update(cx, |this, context| {
                if let Some((loaded, slot)) = &mut this.panes.wave
                    && *loaded == path
                {
                    *slot = wave;
                    this.panes.wave_loading = false;
                    this.panes.wave_generation = this.panes.wave_generation.wrapping_add(1);
                    this.panes.wave_cache.borrow_mut().clear();
                    context.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The Waveform pane's content: an empty state offering File > Import Music while the chart
    /// has no music, one explaining a music file that could not be read, else the waveform with
    /// a spinner over it while the music decodes.
    fn render_waveform_pane(&self, context: &mut Context<Self>) -> Div {
        if self.music_path().is_none() {
            let import = Button::new("waveform-import-music")
                .primary()
                .small()
                .icon(IconName::Music)
                .label(i18n::ui("Import music", "音源を読み込む"))
                .on_click(
                    context.listener(|this, _, window, context| this.run(Command::ImportMusic, window, context)),
                );
            return crate::chrome::column().child(crate::design::empty_state(
                IconName::AudioWaveform,
                i18n::ui("No music", "音源がありません"),
                i18n::ui(
                    "Import the song's music to see its waveform and line the chart up with it.",
                    "楽曲の音源を読み込むと、波形を見ながら譜面のタイミングを合わせられます。",
                ),
                Some(import.into_any_element()),
            ));
        }
        let failed = !self.panes.wave_loading
            && self
                .panes
                .wave
                .as_ref()
                .is_some_and(|(_, wave)| wave.is_none());
        if failed {
            return crate::chrome::column().child(crate::design::empty_state(
                IconName::CircleAlert,
                i18n::ui("Can't read the music", "音源を読み込めません"),
                i18n::ui(
                    "The music file is missing or in a format Lumina can't decode.",
                    "音源ファイルが見つからないか、対応していない形式です。",
                ),
                None,
            ));
        }
        self.render_waveform(context)
            .relative()
            .when(self.panes.wave_loading, |pane| {
                pane.child(
                    div()
                        .absolute()
                        .top_2()
                        .right_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .h(px(size::CONTROL))
                        .rounded(px(radius::CONTROL))
                        .bg(ui().overlay)
                        .border_1()
                        .border_color(ui().border)
                        .type_metadata()
                        .child(crate::chrome::activity("decode-progress"))
                        .child(i18n::ui("Decoding…", "読み込み中…")),
                )
            })
    }

    /// The Waveform pane (`CPaneWaveform`), drawn with the chart view's zoom and scroll at
    /// every render. The pointer's line follows the pointer, except while playing
    /// (`FUN_1400b7390`), and leaves with it (`FUN_1400b7a00`). Dragging adjusts `bgm_offset`.
    fn render_waveform(&self, context: &mut Context<Self>) -> Div {
        let chart = Rc::clone(&self.chart);
        let chart_version = self.chart_version();
        let wave = self.panes.wave.as_ref().and_then(|(_, wave)| wave.clone());
        let wave_generation = self.panes.wave_generation;
        let wave_cache = Rc::clone(&self.panes.wave_cache);
        let (zoom, scroll, line_tick, hover) =
            (self.zoom, self.scroll, self.line_tick(), self.panes.hover);
        let dragging = self.panes.wave_drag.is_some();
        let shift = self.shift_held;
        let wave_bounds = Rc::clone(&self.panes.wave_bounds);
        let content = canvas(
            move |bounds, _, _| {
                wave_bounds.set(bounds);
            },
            move |bounds, (), window, context| {
                let hover_local = hover.map(|y| f32::from(y - bounds.origin.y));
                // Strings 528 to 530: the position under the pointer, the offset in the offset
                // mode, and the name of that mode while it is on.
                let tooltip = hover.map(|y| {
                    let offset = chart.metadata.bgm_offset;
                    if dragging || shift {
                        format!(
                            "{}\n{}",
                            i18n::string(waveform_tooltip_string::OFFSET).replace("%1", &format!("{offset:+.3}")),
                            i18n::string(waveform_tooltip_string::OFFSET_MODE)
                        )
                    } else {
                        let tick =
                            waveform::tick_at(bounds, zoom, scroll, chart.metadata.extended_field, y);
                        let seconds = chart.events.seconds_at(Tick(tick.max(0)));
                        i18n::string(waveform_tooltip_string::POSITION).replace("%1", &format!("{seconds:.3}"))
                    }
                });
                let scene = waveform::Scene {
                    chart: &chart,
                    chart_version,
                    wave: wave.as_ref(),
                    wave_generation,
                    zoom,
                    scroll,
                    line_tick,
                    hover: hover_local,
                    tooltip: tooltip.as_deref(),
                };
                waveform::paint(bounds, &scene, &mut wave_cache.borrow_mut(), window, context);
            },
        )
        .size_full();
        let area = div()
            .id("waveform")
            .size_full()
            .cursor(if dragging {
                CursorStyle::ResizeUpDown
            } else {
                CursorStyle::Arrow
            })
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                context.listener(|this, event: &MouseDownEvent, _, context| {
                    if this.playing()
                        || this
                            .panes
                            .wave
                            .as_ref()
                            .and_then(|(_, w)| w.as_ref())
                            .is_none()
                    {
                        return;
                    }
                    // Shift is the offset mode (string 530); otherwise the press only sets the
                    // pointer, which the tooltip follows.
                    this.panes.hover = Some(event.position.y);
                    if event.modifiers.shift {
                        let bounds = this.panes.wave_bounds.get();
                        let press_tick = waveform::tick_at(
                            bounds,
                            this.zoom,
                            this.scroll,
                            this.chart.metadata.extended_field,
                            event.position.y,
                        );
                        this.press_from(Rc::clone(&this.chart));
                        this.panes.wave_drag = Some((press_tick, this.chart.metadata.bgm_offset));
                    }
                    context.stop_propagation();
                    context.notify();
                }),
            )
            .on_mouse_move(context.listener(|this, event: &MouseMoveEvent, _, context| {
                let hover = (!this.playing()).then_some(event.position.y);
                if this.panes.wave_drag.is_none() && this.panes.hover != hover {
                    this.panes.hover = hover;
                    context.notify();
                }
            }))
            .on_hover(context.listener(|this, hovered: &bool, _, context| {
                if !hovered && this.panes.wave_drag.is_none() {
                    this.panes.hover = None;
                    context.notify();
                }
            }));
        div().child(area)
    }
}

/// The Proofread list (`CPaneProofread`): its column header over the problems, or an empty
/// state while there are none.
fn render_proofread() -> Div {
    let last = PROOFREAD_COLUMNS.len() - 1;
    let columns = PROOFREAD_COLUMNS
        .iter()
        .enumerate()
        .map(|(index, &(title, width))| {
            div()
                .h_full()
                .px_2()
                .flex()
                .items_center()
                .map(|column| {
                    if index == last {
                        column.flex_1().min_w(px(width))
                    } else {
                        column.flex_none().w(px(width))
                    }
                })
                .when(index != last, |column| {
                    column.border_r_1().border_color(ui().border)
                })
                .truncate()
                .child(i18n::string(title))
        });
    crate::chrome::column()
        .overflow_hidden()
        .child(
            crate::chrome::row()
                .flex_none()
                .h(px(size::ROW))
                .border_b_1()
                .border_color(ui().border)
                .type_metadata()
                .children(columns),
        )
        .child(crate::design::empty_state(
            IconName::ListChecks,
            i18n::ui("No problems found", "問題は見つかりませんでした"),
            i18n::ui(
                "Problems in the chart are listed here when Lumina finds them.",
                "譜面に問題が見つかると、ここに一覧表示されます。",
            ),
            None,
        ))
}

fn format_score_commas(score: u32) -> String {
    let s = score.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().enumerate() {
        let remainder = s.len() - i;
        if i > 0 && remainder.is_multiple_of(DIGITS_PER_GROUP) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn result_statistic_cell(label: &'static str, count: usize, color: u32) -> Div {
    let palette = ui();
    div()
        .flex_1()
        .py(px(result_panel::STATISTIC_PADDING_Y))
        .px(px(result_panel::STATISTIC_PADDING_X))
        .rounded(px(radius::CONTROL))
        .bg(palette.base)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(result_panel::STATISTIC_GAP))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(gpui::rgb(color))
                .child(label),
        )
        .child(
            div()
                .type_body()
                .tabular()
                .text_color(palette.text)
                .child(count.to_string()),
        )
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use chunithm_charting::model::{Chart, LongAttribute, Note, NoteKind, Tick};

    use super::{Reload, UmiguriPane};

    #[test]
    fn umiguri_hot_reloads_on_in_place_note_add_and_delete() {
        let mut chart = Rc::new(Chart::new_default());
        let mut pane = UmiguriPane::default();
        pane.ensure_compiled(&chart, 1, false, true, 0.0, Reload::Now);
        assert_eq!(pane.compiled.notes.len(), 0);

        // Unchanged version is a no-op and preserves cached paused frame.
        pane.cache.last_frame_key = 0x1234;
        pane.ensure_compiled(&chart, 1, false, true, 0.0, Reload::Now);
        assert_eq!(pane.cache.last_frame_key, 0x1234);

        // Mutating notes with a bumped version must recompile and invalidate cache.
        Rc::make_mut(&mut chart).notes.push(Note::new(
            NoteKind::Tap,
            LongAttribute::None,
            Tick(480),
            0,
            4,
        ));
        Rc::make_mut(&mut chart).notes.push(Note::new(
            NoteKind::ExTap,
            LongAttribute::None,
            Tick(960),
            6,
            4,
        ));
        pane.ensure_compiled(&chart, 2, false, true, 0.0, Reload::Now);
        assert_eq!(pane.compiled.notes.len(), 2);
        assert_eq!(
            pane.cache.last_frame_key, 0,
            "recompile must invalidate cached paused frame"
        );

        // During an active drag (debounce=true), immediate subsequent version bumps are coalesced.
        pane.cache.last_frame_key = 0x5678;
        Rc::make_mut(&mut chart).notes.pop();
        pane.ensure_compiled(&chart, 3, false, true, 0.0, Reload::Debounce);
        assert_eq!(
            pane.compiled.notes.len(),
            2,
            "debounced drag skips immediate recompile"
        );

        // Once the drag ends (debounce=false), the pending version compiles immediately.
        pane.ensure_compiled(&chart, 3, false, true, 0.0, Reload::Now);
        assert_eq!(pane.compiled.notes.len(), 1);
        assert_eq!(pane.cache.last_frame_key, 0);
    }

    #[test]
    fn resolve_jacket_path_handles_relative_absolute_and_empty() {
        use std::path::{Path, PathBuf};

        use super::resolve_jacket_path;

        assert_eq!(
            resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), ""),
            None
        );
        assert_eq!(
            resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), "   "),
            None
        );
        assert_eq!(resolve_jacket_path(None, "cover.png"), None);
        assert_eq!(
            resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), "cover.png"),
            Some(PathBuf::from("/songs/a/cover.png"))
        );
        assert_eq!(
            resolve_jacket_path(None, "/abs/jacket.jpg"),
            Some(PathBuf::from("/abs/jacket.jpg"))
        );
    }

    #[test]
    fn jacket_hot_reloads_on_path_change_disk_edit_and_missing_fallback() {
        use std::fs;
        use std::path::Path;

        let directory =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/umiguri-jacket");
        fs::remove_dir_all(&directory).ok();
        fs::create_dir_all(&directory).unwrap();
        let chart_file = directory.join("song.mgxc");
        let cover_file = directory.join("cover.png");

        let image1 = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        image1.save(&cover_file).unwrap();

        let mut pane = UmiguriPane::default();
        pane.sync_jacket(Some(&chart_file), "cover.png", false);
        let key1 = pane.jacket_key;
        assert_ne!(key1, 0);

        // Modifying the jacket image on disk (different dimensions/size) must trigger hot-reload.
        let image2 = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 255, 0, 255]));
        image2.save(&cover_file).unwrap();
        pane.sync_jacket(Some(&chart_file), "cover.png", false);
        assert_ne!(pane.jacket_key, 0);
        assert_ne!(pane.jacket_key, key1);

        // Missing or empty jacket must fall back cleanly to dummy_jacket (key == 0).
        pane.sync_jacket(Some(&chart_file), "missing.png", false);
        assert_eq!(pane.jacket_key, 0);
        pane.sync_jacket(Some(&chart_file), "", false);
        assert_eq!(pane.jacket_key, 0);

        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn paused_scrub_seeks_engine_and_updates_note_states() {
        let mut chart = Chart::new_default();
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4));
        chart
            .notes
            .push(Note::new(NoteKind::Tap, LongAttribute::None, Tick(1920), 6, 4));

        let mut pane = UmiguriPane::default();
        pane.ensure_compiled(&chart, 1, false, true, 0.0, Reload::Now);
        assert_eq!(pane.engine.current_time, 0.0);
        assert_eq!(pane.engine.summary.combo, 0);

        // Scrubbing while paused past the first note (at 120 BPM, tick 480 = 0.5s) must seek.
        pane.sync_paused_time(1.0);
        assert!((pane.engine.current_time - 1.0).abs() < 1e-6);
        assert_eq!(pane.engine.summary.combo, 1);

        // Scrubbing back to 0.0 must reset state cleanly.
        pane.sync_paused_time(0.0);
        assert!((pane.engine.current_time - 0.0).abs() < 1e-6);
        assert_eq!(pane.engine.summary.combo, 0);
    }
}
