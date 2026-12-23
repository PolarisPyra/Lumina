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
    Bounds, Context, CursorStyle, Div, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement as _, Pixels, Point, ScrollEvent, ScrollHandle, Stateful,
    StatefulInteractiveElement as _, Styled, Window, canvas, div, prelude::FluentBuilder as _, px,
};

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

use margrete_audio::Waveform;
use margrete_edit::NotePath;
use margrete_edit::adjust::{self, Target};
use margrete_model::{Chart, MAX_AIR_HEIGHT, Tick};

use super::dock::{self, Axis, Hit, Item, Layout, Node, NodeId, Rect, Stack, Zone};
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

/// Space between a Visible Notes row's image and its text.
const TEXT_MARGIN: f32 = 8.0;

/// The columns of the Proofread list (`FUN_1400b1dd0`): their titles (strings 388 to 392) and
/// widths; the last one takes the rest of the pane.
const PROOFREAD_COLUMNS: [(u16, f32); 5] = [(388, 64.0), (389, 80.0), (390, 48.0), (391, 48.0), (392, 320.0)];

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

    /// The caption of the pane and its entry in the View menu (strings 130, 131, 527, 549).
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Proofread => i18n::string(130),
            Self::FrontView => i18n::string(131),
            Self::Waveform => i18n::string(527),
            Self::VisibleNotes => i18n::string(549),
            Self::Overview => match i18n::language() {
                i18n::Language::English => "Overview",
                i18n::Language::Japanese => "全体表示",
            },
            Self::Umiguri => "Chunithm",
            Self::SekaiLibrary => i18n::ui("Library", "ライブラリ"),
            Self::SekaiPreview => "Project Sekai",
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
            Self::Proofread | Self::FrontView | Self::Waveform | Self::Overview => 200.0,
            Self::VisibleNotes => 150.0,
            Self::Umiguri => 720.0,
            Self::SekaiLibrary => 256.0,
            Self::SekaiPreview | Self::SekaiInspector => 448.0,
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
        chart_path.and_then(Path::parent).map(|dir| dir.join(path))
    }
}

/// Decodes a jacket image (`.dds` DXT1/DXT5/RGBA or standard `.png`/`.jpg`/`.webp`/`.bmp`)
/// into a [`umiguri::Texture`] suitable for the gameplay HUD.
pub(super) fn decode_jacket_texture(path: &Path) -> Option<Arc<umiguri::Texture>> {
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("dds")) {
        let bytes = fs::read(path).ok()?;
        umiguri::Texture::dds_dimensions(&bytes)?;
        return Some(Arc::new(umiguri::Texture::from_dds_2d(&bytes)));
    }
    if let Ok(img) = image::open(path) {
        let thumb = if img.width() > 256 || img.height() > 256 { img.thumbnail(256, 256) } else { img };
        let rgba = thumb.into_rgba8();
        return Some(Arc::new(umiguri::Texture::from_rgba_2d(rgba.width(), rgba.height(), rgba.into_raw())));
    }
    let bytes = fs::read(path).ok()?;
    if bytes.starts_with(b"DDS ") && umiguri::Texture::dds_dimensions(&bytes).is_some() {
        return Some(Arc::new(umiguri::Texture::from_dds_2d(&bytes)));
    }
    None
}

/// Content/metadata fingerprint for a jacket file on disk (`0` when absent or unreadable).
fn jacket_file_key(resolved: Option<&Path>) -> u64 {
    let Some(path) = resolved else { return 0 };
    let Ok(meta) = fs::metadata(path) else {
        return 0;
    };
    if !meta.is_file() {
        return 0;
    }
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    for &b in path.as_os_str().as_encoded_bytes() {
        mix(u64::from(b));
    }
    mix(meta.len());
    if let Ok(modified) = meta.modified()
        && let Ok(dur) = modified.duration_since(UNIX_EPOCH)
    {
        mix(dur.as_secs());
        mix(u64::from(dur.subsec_nanos()));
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
    jacket_chart_dir: Option<PathBuf>,
    jacket_key: u64,
    last_jacket_check: Option<Instant>,
    pub(super) compiled: umiguri::CompiledChart,
    pub(super) engine: umiguri::GameEngine,
    pub(super) input: umiguri::InputState,
    pub(super) cache: umiguri::RendererCache,
    pub(super) focused: bool,
}

impl Default for UmiguriPane {
    fn default() -> Self {
        let empty = umiguri::CompiledChart::compile(&Chart::default(), false, true);
        let engine = umiguri::GameEngine::new(&empty);
        Self {
            compiled_version: None,
            last_compile: None,
            compiled_mirror: false,
            compiled_fixed: true,
            jacket_raw: String::new(),
            jacket_chart_dir: None,
            jacket_key: 0,
            last_jacket_check: None,
            compiled: empty,
            engine,
            input: umiguri::InputState::default(),
            cache: umiguri::RendererCache::default(),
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
        time_secs: f64,
        reload: Reload,
    ) {
        let settings_changed = self.compiled_mirror != mirror || self.compiled_fixed != fixed_judgment;
        if self.compiled_version == Some(chart_version) && !settings_changed {
            return;
        }
        let held = match reload {
            Reload::Now => false,
            Reload::Debounce => self.last_compile.is_some_and(|t| t.elapsed() < LIVE_HOT_RELOAD_INTERVAL),
            Reload::Hold => true,
        };
        if held && !settings_changed && self.compiled_version.is_some() {
            return;
        }
        let prev_bgm_end = self.engine.bgm_end_secs;
        self.compiled = umiguri::CompiledChart::compile(chart, mirror, fixed_judgment);
        self.engine = umiguri::GameEngine::new(&self.compiled);
        self.engine.set_bgm_end(prev_bgm_end);
        self.engine.seek(&self.compiled, time_secs);
        self.cache.last_frame_key = 0;
        self.compiled_version = Some(chart_version);
        self.last_compile = Some(Instant::now());
        self.compiled_mirror = mirror;
        self.compiled_fixed = fixed_judgment;
    }

    /// Hot-reloads the chart's `#JACKET` image whenever the jacket path, chart folder, or file
    /// on disk (size/mtime) changes. Falls back cleanly to `dummy_jacket` if empty or unreadable.
    fn sync_jacket(&mut self, chart_path: Option<&Path>, jacket: &str, throttle: bool) {
        let chart_dir = chart_path.and_then(Path::parent);
        let path_changed = self.jacket_raw != jacket || self.jacket_chart_dir.as_deref() != chart_dir;
        if throttle && !path_changed && self.last_jacket_check.is_some_and(|t| t.elapsed() < LIVE_HOT_RELOAD_INTERVAL) {
            return;
        }
        self.last_jacket_check = Some(Instant::now());
        if path_changed {
            self.jacket_raw.clear();
            self.jacket_raw.push_str(jacket);
            self.jacket_chart_dir = chart_dir.map(Path::to_path_buf);
        }
        let resolved = resolve_jacket_path(chart_path, jacket);
        let key = jacket_file_key(resolved.as_deref());
        if key == self.jacket_key {
            return;
        }
        self.jacket_key = key;
        let decoded = resolved.as_deref().filter(|_| key != 0).and_then(decode_jacket_texture);
        if let Some(tex) = decoded {
            self.cache.set_jacket(Some(tex), key);
        } else {
            self.cache.set_jacket(None, 0);
        }
    }

    /// Seeks the engine when scrubbing while paused so Air/long-note states and score/combo/gauge
    /// stay continuously in sync with the cursor.
    fn sync_paused_time(&mut self, time_secs: f64) {
        if (self.engine.current_time - time_secs).abs() > 1e-6 {
            self.engine.seek(&self.compiled, time_secs);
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
    parked: Layout,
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
    wave_gen: u64,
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
    dock: Rect,
    /// Every split and stack.
    nodes: Vec<(NodeId, Rect)>,
    /// Every stack, docked ones first and floating ones bottom first, for dropping tabs.
    hits: Vec<Hit>,
}

impl Geometry {
    /// Forgets the last frame, keeping the lists' storage.
    fn clear(&mut self) {
        self.dock = Rect::default();
        self.nodes.clear();
        self.hits.clear();
    }

    /// Where the node `id` was painted.
    fn rect(&self, id: NodeId) -> Option<Rect> {
        self.nodes.iter().find(|(node, _)| *node == id).map(|(_, rect)| *rect)
    }

    /// The workspace's own area, in which floating stacks are placed.
    fn local(&self) -> Rect {
        Rect { x: 0.0, y: 0.0, ..self.dock }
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
        preview: Option<Rect>,
    },
    /// The divider between the children `index` and `index + 1` of a split, with the pointer's
    /// coordinate along the split and the two children's sizes when it was pressed.
    Divider { split: NodeId, index: usize, axis: Axis, from: f32, first: f32, second: f32 },
    /// A floating stack moved by its tab strip, from where it was when pressed.
    Move { id: NodeId, from: Point<Pixels>, rect: Rect, target: Option<dock::Target>, preview: Option<Rect> },
    /// A floating stack resized by its corner, from its size when pressed.
    Size { id: NodeId, from: Point<Pixels>, rect: Rect },
}

impl Default for Panes {
    fn default() -> Self {
        Self {
            layout: Layout::default(),
            parked: Layout::sekai(),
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
            wave_gen: 0,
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
        let (layout, parked) = match game {
            Game::Chunithm => (chunithm, sekai),
            Game::Sekai => (sekai, chunithm),
        };
        let mut panes = Self { layout, parked, ..Self::default() };
        panes.layout.show_waveform_tab();
        panes.parked.show_waveform_tab();
        panes
    }

    /// Writes both layouts into `settings`, the shown one as `game`'s, which the window saves
    /// when it closes.
    pub(super) fn save_into(&self, settings: &mut crate::settings::Settings, game: Game) {
        let (chunithm, sekai) = match game {
            Game::Chunithm => (&self.layout, &self.parked),
            Game::Sekai => (&self.parked, &self.layout),
        };
        settings.dock_layout = chunithm.encode();
        settings.sekai_dock_layout = sekai.encode();
    }

    /// Shows the other game's layout and keeps this one until it comes back; a drag in progress
    /// is dropped.
    pub(super) fn switch_game(&mut self) {
        self.parked.follow_playfield(&self.layout);
        std::mem::swap(&mut self.layout, &mut self.parked);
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
            Game::Chunithm => Layout::default(),
            Game::Sekai => Layout::sekai(),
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
            return (dock::Target::Stack(stack.id(), Zone::Center), dock::SIDE_SHARE);
        }
        let geometry = self.geometry.borrow();
        let (target, extent) = match pane.side() {
            Side::Right => {
                let chart = self.layout.chart_stack();
                if self.layout.splits(chart) {
                    (dock::Target::Stack(chart, Zone::Right), geometry.rect(chart).map_or(0.0, |rect| rect.w))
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
        self.geometry.borrow().rect(self.layout.chart_stack()).map_or(0.0, |rect| rect.w)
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
            DockDrag::Carry { carried, from, live, .. } => {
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
                        dock::preview(geometry.dock, &geometry.hits, target, dock::drop_share(target, chart))
                    })
                    .map(|rect| rect.offset(-geometry.dock.x, -geometry.dock.y));
                let at = (x - geometry.dock.x, y - geometry.dock.y);
                self.dock_drag = Some(DockDrag::Carry { carried, from, at, live, target, preview });
            }
            DockDrag::Divider { split, index, axis, from, first, second } => {
                let total = first + second;
                if total > 2.0 * MIN_EXTENT {
                    let along = if axis == Axis::Row { x } else { y };
                    let size = (first + along - from).clamp(MIN_EXTENT, total - MIN_EXTENT);
                    self.layout.resize(split, index, size / total);
                }
            }
            DockDrag::Move { id, from, rect, .. } => {
                let target = ((position - from).magnitude() >= f64::from(DRAG_SLOP))
                    .then(|| dock::target_at(geometry.dock, &geometry.hits, Some(id), x, y))
                    .filter(|&target| {
                        !matches!(target, dock::Target::Float(_)) && self.layout.can_move_stack(id, target)
                    });
                let preview = target
                    .and_then(|target| {
                        dock::preview(geometry.dock, &geometry.hits, target, dock::drop_share(target, false))
                    })
                    .map(|rect| rect.offset(-geometry.dock.x, -geometry.dock.y));
                self.dock_drag = Some(DockDrag::Move { id, from, rect, target, preview });
                let moved = rect.offset(f32::from(position.x - from.x), f32::from(position.y - from.y));
                self.layout.place_floating(id, moved.clamped(geometry.local()));
            }
            DockDrag::Size { id, from, rect } => {
                let bounds = geometry.local();
                let w =
                    (rect.w + f32::from(position.x - from.x)).clamp(FLOAT_MIN.0, (bounds.w - rect.x).max(FLOAT_MIN.0));
                let h =
                    (rect.h + f32::from(position.y - from.y)).clamp(FLOAT_MIN.1, (bounds.h - rect.y).max(FLOAT_MIN.1));
                self.layout.place_floating(id, Rect { w, h, ..rect });
            }
        }
        true
    }

    /// Ends a drag: a carried tab or stack drops where the pointer is, and a Front View node
    /// or stroke, Waveform offset, divider or floating stack stays where it was dragged.
    pub(super) fn finish(&mut self) {
        let drag = self.dock_drag.take();
        if let Some(DockDrag::Move { id, target: Some(target), .. }) = drag {
            self.layout.move_stack(id, target, dock::drop_share(target, false));
        }
        if let Some(DockDrag::Carry { carried, live: true, target: Some(target), .. }) = drag {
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
    element.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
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

fn title(item: Item) -> &'static str {
    match item {
        Item::Chart => i18n::ui("Timeline", "タイムライン"),
        Item::Pane(pane) => pane.title(),
    }
}

/// An empty element over its parent that notes where the parent was painted.
fn recorder(geometry: &Rc<RefCell<Geometry>>, record: impl FnOnce(&mut Geometry, Rect) + 'static) -> impl IntoElement {
    let geometry = Rc::clone(geometry);
    canvas(
        move |bounds, _, _| {
            let rect = Rect {
                x: f32::from(bounds.origin.x),
                y: f32::from(bounds.origin.y),
                w: f32::from(bounds.size.width),
                h: f32::from(bounds.size.height),
            };
            record(&mut geometry.borrow_mut(), rect);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full()
}

/// Places `element` at `rect` within its `relative` parent.
fn place<E: Styled>(element: E, rect: Rect) -> E {
    element.absolute().left(px(rect.x)).top(px(rect.y)).w(px(rect.w)).h(px(rect.h))
}

impl Shell {
    /// The workspace: the docked tree filling it, the floating stacks over it and, while a tab
    /// is carried, the area its drop would fill.
    pub(super) fn render_dock(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let geometry = &self.panes.geometry;
        geometry.borrow_mut().clear();
        let root = self.render_node(self.panes.layout.root(), None, window, cx).flex_1().min_w_0().min_h_0();
        let floating: Vec<Div> =
            self.panes.layout.floating().iter().map(|floating| self.render_floating(floating, window, cx)).collect();
        let workspace = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .child(recorder(geometry, |geometry, rect| geometry.dock = rect))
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
    fn render_node(&self, node: &Node, parent: Option<Axis>, window: &Window, cx: &mut Context<Self>) -> Div {
        let split = match node {
            Node::Stack(stack) => return self.render_stack(stack, parent, false, window, cx),
            Node::Split(split) => split,
        };
        let (id, axis) = (split.id(), split.axis());
        let mut element = div()
            .relative()
            .flex()
            .map(|d| if axis == Axis::Row { d.flex_row() } else { d.flex_col() })
            .child(recorder(&self.panes.geometry, move |geometry, rect| geometry.nodes.push((id, rect))));
        // Grow factors that sum to less than one leave space unused, so the open children share
        // the whole split between them.
        let open: f32 = split.children().filter(|(child, _)| !child.is_collapsed()).map(|(_, weight)| weight).sum();
        let mut previous: Option<&Node> = None;
        for (index, (child, weight)) in split.children().enumerate() {
            if let Some(before) = previous {
                let resizable = !before.is_collapsed() && !child.is_collapsed();
                element =
                    element.child(self.render_divider(id, index - 1, axis, (before.id(), child.id()), resizable, cx));
            }
            let slot = self.render_node(child, Some(axis), window, cx);
            let slot = if child.is_collapsed() {
                let extent = px(size::PANE_HEADER);
                slot.flex_none().map(|s| if axis == Axis::Row { s.w(extent) } else { s.h(extent) })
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
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let row = axis == Axis::Row;
        let bar = div()
            .id(("dock-divider", split.index() * MAX_CHILDREN + index))
            .flex_none()
            .map(|bar| if row { bar.w(px(DIVIDER)).h_full() } else { bar.h(px(DIVIDER)).w_full() });
        if !resizable {
            return bar;
        }
        let dragging = matches!(self.panes.dock_drag, Some(DockDrag::Divider { split: s, index: i, .. }) if s == split && i == index);
        let grip = div()
            .rounded_full()
            .bg(if dragging { ui().text_secondary } else { ui().border_strong })
            .map(|grip| if row { grip.w_0p5().h(px(GRIP)) } else { grip.w(px(GRIP)).h_0p5() });
        bar.flex()
            .items_center()
            .justify_center()
            .rounded(px(radius::CONTROL))
            .cursor(if row { CursorStyle::ResizeColumn } else { CursorStyle::ResizeRow })
            .hover(|bar| bar.bg(ui().hover))
            .child(grip)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let rects = {
                        let geometry = this.panes.geometry.borrow();
                        geometry.rect(pair.0).zip(geometry.rect(pair.1))
                    };
                    let Some((first, second)) = rects else { return };
                    let (from, first, second) = if row {
                        (f32::from(event.position.x), first.w, second.w)
                    } else {
                        (f32::from(event.position.y), first.h, second.h)
                    };
                    this.panes.dock_drag = Some(DockDrag::Divider { split, index, axis, from, first, second });
                    cx.stop_propagation();
                    cx.notify();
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
        cx: &mut Context<Self>,
    ) -> Div {
        let id = stack.id();
        let chart = stack.holds_chart();
        let record = recorder(&self.panes.geometry, move |geometry, rect| {
            geometry.nodes.push((id, rect));
            geometry.hits.push(Hit { id, rect, chart, docked: !floating });
        });
        if chart {
            let view = match self.game {
                Game::Chunithm => self.render_timeline(window, cx).min_w_0().min_h_0().into_any_element(),
                Game::Sekai => self.sekai.update(cx, |sekai, cx| sekai.timeline(cx)),
            };
            let header = Self::render_header(
                id,
                cx,
                div().flex_1().min_w_0().flex().child(badge().child(div().truncate().child(title(Item::Chart)))),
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
        let focus = cx.listener(move |this, _: &MouseDownEvent, _, cx| {
            if floating {
                this.panes.layout.raise(id);
            }
            if this.panes.active_stack != Some(id) {
                this.panes.active_stack = Some(id);
                cx.notify();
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
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.panes.layout.toggle_collapsed(id);
                        cx.notify();
                    })),
            );
        }
        let content = (!stack.is_collapsed()).then(|| {
            let Item::Pane(pane) = stack.active() else {
                unreachable!("only the chart view's stack holds the chart view")
            };
            let content = match pane {
                PaneKind::VisibleNotes => self.render_note_filter(cx),
                PaneKind::Proofread => render_proofread(),
                PaneKind::FrontView => self.render_front_view(cx),
                PaneKind::Waveform => self.render_waveform_pane(cx),
                PaneKind::Overview => self.render_overview(cx),
                PaneKind::Umiguri => self.render_umiguri(cx).bg(palette::colorref(palette::BACKGROUND, 1.0)),
                PaneKind::SekaiLibrary => {
                    div().flex().flex_col().child(self.sekai.update(cx, |sekai, cx| sekai.library(cx)))
                }
                PaneKind::SekaiPreview => div().flex().child(self.sekai.read(cx).preview()),
                PaneKind::SekaiInspector => {
                    div().flex().flex_col().child(self.sekai.update(cx, |sekai, cx| sekai.inspector(cx)))
                }
            };
            content.flex_1().min_h_0()
        });
        card.child(self.render_tab_strip(stack, floating, cx))
            .children(content)
            .when(!floating, |card| card.child(crate::design::sheet_corners()))
    }

    /// One tab of stack `id` at `index`, showing `item`: `selected` when it is the shown tab of the
    /// focused stack, `muted` when it is not shown.
    fn render_tab(
        id: NodeId,
        index: usize,
        item: Item,
        selected: bool,
        muted: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        badge()
            .id(("dock-tab", tab_index(item)))
            .cursor_pointer()
            .when(muted, |tab| {
                tab.bg(gpui::transparent_black())
                    .text_color(ui().text_muted)
                    .hover(|tab| tab.bg(ui().hover).text_color(ui().text_secondary))
            })
            .when(!muted && !selected, |tab| tab.text_color(ui().text_secondary))
            .child(div().truncate().child(title(item)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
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
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _, _, cx| {
                    if let Item::Pane(pane) = item {
                        this.panes.toggle(pane);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    /// The header bar of stack `id`: a surface of its own over the stack's content, with `content`
    /// filling it from its start and the drag grip at its end, and the open hand over it.
    ///
    /// Pressing the header anywhere a tab or a button does not take the press carries the whole
    /// stack to another place in the workspace, or moves it while it floats.
    fn render_header(id: NodeId, cx: &mut Context<Self>, content: impl IntoElement) -> Div {
        let grip =
            gpui::svg().size(px(size::ICON_SM)).path(IconName::DotsSixVertical.path()).text_color(ui().text_muted);
        crate::chrome::row()
            .flex_none()
            .h(px(size::PANE_HEADER))
            .px_2()
            .gap_1()
            .bg(ui().header)
            .cursor(CursorStyle::OpenHand)
            .child(content)
            .child(div().flex_none().w(px(size::CONTROL)).flex().justify_center().child(grip))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                    let rect =
                        this.panes.layout.floating().iter().find(|f| f.stack().id() == id).map(dock::Floating::rect);
                    this.panes.dock_drag = Some(match rect {
                        Some(rect) => DockDrag::Move { id, from: event.position, rect, target: None, preview: None },
                        None => DockDrag::Carry {
                            carried: Carried::Stack(id),
                            from: event.position,
                            at: (0.0, 0.0),
                            live: false,
                            target: None,
                            preview: None,
                        },
                    });
                    cx.stop_propagation();
                }),
            )
    }

    /// The header of a pane stack: a tab for each pane, then the stack's collapse, float or dock,
    /// and close buttons.
    ///
    /// Pressing a tab shows it; dragging it carries it to another stack, beside one, to an edge
    /// of the workspace; nowhere else takes it. Dragging the rest of the header carries the whole stack
    /// ([`Self::render_header`]).
    fn render_tab_strip(&self, stack: &Stack, floating: bool, cx: &mut Context<Self>) -> Div {
        let id = stack.id();
        let collapsed = stack.is_collapsed();
        let current = self.panes.active_stack == Some(id);
        let tabs = (stack.tabs().iter().enumerate())
            .map(|(index, &item)| {
                let shown = item == stack.active() && !collapsed;
                Self::render_tab(id, index, item, shown && current, !shown, cx)
            })
            .collect::<Vec<_>>();
        let active = stack.active();
        let collapse = Button::new(("dock-collapse", id.index()))
            .ghost()
            .xsmall()
            .icon(if collapsed { IconName::Plus } else { IconName::Minus })
            .tooltip(if collapsed { i18n::ui("Expand", "展開") } else { i18n::ui("Collapse", "折りたたむ") })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.panes.layout.toggle_collapsed(id);
                cx.notify();
            }));
        let float = Button::new(("dock-float", id.index()))
            .ghost()
            .xsmall()
            .icon(if floating { IconName::LayoutDashboard } else { IconName::ExternalLink })
            .tooltip(if floating {
                i18n::ui("Dock", "ドッキング")
            } else {
                i18n::ui("Float", "フローティング")
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_floating(id);
                cx.notify();
            }));
        let close = Button::new(("dock-close", id.index()))
            .ghost()
            .xsmall()
            .icon(IconName::X)
            .tooltip(i18n::ui("Hide pane", "ペインを隠す"))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Item::Pane(pane) = active {
                    this.panes.toggle(pane);
                }
                cx.notify();
            }));
        Self::render_header(
            id,
            cx,
            crate::chrome::row()
                .flex_1()
                .min_w_0()
                .gap_1()
                .child(crate::chrome::row().min_w_0().gap_1().children(tabs))
                .child(div().flex_1().min_w_0())
                .child(shield(crate::chrome::row().flex_none().gap_1().child(collapse).child(float).child(close))),
        )
    }

    /// Floats the docked stack `id` where it is, or docks the floating one at the home of the
    /// pane it shows.
    fn toggle_floating(&mut self, id: NodeId) {
        let panes = &mut self.panes;
        if panes.layout.floating().iter().any(|floating| floating.stack().id() == id) {
            let Some(Item::Pane(pane)) = panes.layout.stack(id).map(Stack::active) else {
                return;
            };
            let (home, share) = panes.home(pane);
            panes.layout.move_stack(id, home, share);
            return;
        }
        let rect = {
            let geometry = panes.geometry.borrow();
            let Some(rect) = geometry.rect(id) else {
                return;
            };
            let bounds = geometry.local();
            let size =
                (rect.w.clamp(FLOAT_MIN.0, bounds.w * FLOAT_MAX), rect.h.clamp(FLOAT_MIN.1, bounds.h * FLOAT_MAX));
            Rect {
                x: rect.x - geometry.dock.x + FLOAT_STEP,
                y: rect.y - geometry.dock.y + FLOAT_STEP,
                w: size.0,
                h: size.1,
            }
            .clamped(bounds)
        };
        panes.layout.move_stack(id, dock::Target::Float(rect), dock::SIDE_SHARE);
    }

    /// A floating stack, over the docked tree at its placement, with a corner that resizes it.
    fn render_floating(&self, floating: &dock::Floating, window: &Window, cx: &mut Context<Self>) -> Div {
        let (stack, rect) = (floating.stack(), floating.rect());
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
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        this.panes.dock_drag = Some(DockDrag::Size { id, from: event.position, rect });
                        cx.stop_propagation();
                    }),
                )
        });
        let placed = Rect { h: if collapsed { size::PANE_HEADER } else { rect.h }, ..rect };
        place(self.render_stack(stack, None, true, window, cx), placed)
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
            DockDrag::Carry { carried, at, live: true, preview, .. } => (carried, at, preview),
            DockDrag::Move { id, preview: Some(rect), .. } => (Carried::Stack(id), (rect.x, rect.y), Some(rect)),
            _ => return None,
        };
        let item = match carried {
            Carried::Tab(item) => Some(item),
            Carried::Stack(id) => self.panes.layout.stack(id).map(Stack::active),
        }?;
        let area = preview.map(|rect| {
            place(div(), rect)
                .rounded(px(radius::OVERLAY))
                .bg(ui().accent_container.opacity(0.45))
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
            .child(title(item));
        Some(div().absolute().inset_0().children(area).child(label))
    }

    /// The Visible Notes list (`CPaneVisibleNotes`): a row per kind with its toolbar image, its
    /// name and a check while its notes are shown. A click toggles the row
    /// ([`NoteFilter::click`]).
    fn render_note_filter(&self, cx: &mut Context<Self>) -> Div {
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
                        .when(index == 0, |label| label.font_weight(gpui::FontWeight::SEMIBOLD))
                        .text_color(if checked { ui().text } else { ui().text_muted })
                        .child(row.label),
                )
                .child(div().flex_none().size(px(size::ICON)).when(checked, |mark| {
                    mark.child(gpui::svg().path(IconName::Check.path()).text_color(ui().text).size(px(size::ICON)))
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.note_filter.click(index);
                        cx.notify();
                    }),
                )
        });
        div().p_1().child(
            crate::scroll_frame::ScrollFrame::new(
                "visible-notes-scroll",
                div().id("visible-notes").size_full().flex().flex_col().scroll_gutter().children(rows),
            )
            .track(&self.panes.list_scroll),
        )
    }

    /// The Front View (`CPaneFrontView`), drawn from the chart and the cursor at every render,
    /// as Margrete redraws it with the chart view. The wheel goes to [`FrontView::wheel`], and
    /// dragging a node moves its lane and AIR height. A press off the nodes adds a point with
    /// [`FrontView::add_at`] and drags it.
    /// A Ctrl-drag draws a freehand AIR-CRUSH at the cursor ([`crate::air_shapes::freehand`]).
    fn render_front_view(&self, cx: &mut Context<Self>) -> Div {
        let (view, chart, index) = (self.panes.front_view, Rc::clone(&self.chart), self.note_index());
        let highlight: Vec<NotePath> = self.selection.notes().cloned().chain(self.hover_note.clone()).collect();
        let (cursor, timeline, control_notes) = (self.cursor, self.timeline, self.control_notes && !self.playing());
        let (stroke, extended) = (self.panes.stroke.clone().unwrap_or_default(), self.chart.meta.extended_field);
        let front_bounds = Rc::clone(&self.panes.front_bounds);
        let content = canvas(
            move |bounds, _, _| {
                front_bounds.set(bounds);
            },
            move |bounds, (), window, cx| {
                let scene = front_view::Scene {
                    chart: &chart,
                    index: &index,
                    cursor,
                    timeline,
                    control_notes,
                    highlight: &highlight,
                };
                view.paint(bounds, &scene, window, cx);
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
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.playing() {
                        return;
                    }
                    let bounds = this.panes.front_bounds.get();
                    if event.modifiers.control {
                        let at =
                            this.panes.front_view.stroke_point(bounds, this.chart.meta.extended_field, event.position);
                        this.panes.stroke = Some(vec![at]);
                        cx.stop_propagation();
                        cx.notify();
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
                        cx.stop_propagation();
                        cx.notify();
                    } else {
                        this.add_front_point(event.position, event.modifiers.shift);
                        cx.stop_propagation();
                        cx.notify();
                    }
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                // Shift turns the wheel sideways, as the chart view reads it.
                let units = super::wheel_units(event.delta, event.modifiers.shift) as i32;
                if this.panes.front_view.wheel(units, event.modifiers.control, event.modifiers.shift) {
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let index = this.note_index();
                let scene = front_view::Scene {
                    chart: &this.chart,
                    index: &index,
                    cursor: this.cursor,
                    timeline: this.timeline,
                    control_notes: this.control_notes,
                    highlight: &[],
                };
                let hover =
                    this.panes.front_view.hit(this.panes.front_bounds.get(), &scene, event.position).map(|hit| hit.0);
                if hover != this.panes.front_hover {
                    this.panes.front_hover = hover;
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !hovered && this.panes.front_hover.take().is_some() {
                    cx.notify();
                }
            }));
        div().child(area)
    }

    /// The Overview ([`crate::overview`]), drawn from the chart, the chart view's range and its
    /// cursor at every render. A click on a measure moves the cursor to its start, and the
    /// wheel scrolls the columns.
    fn render_overview(&self, cx: &mut Context<Self>) -> Div {
        let (view, chart, cursor) = (self.panes.overview, Rc::clone(&self.chart), self.cursor);
        let note_index = self.note_index();
        let layout = self.layout();
        let range = (layout.bottom_tick, layout.top_tick());
        let bounds = Rc::clone(&self.panes.overview_bounds);
        let content = canvas(
            move |painted, _, _| bounds.set(painted),
            move |painted, (), window, cx| {
                view.paint(
                    painted,
                    &overview::Scene { chart: &chart, view: range, cursor },
                    Some(&note_index),
                    window,
                    cx,
                );
            },
        )
        .size_full();
        div()
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    let layout = this.layout();
                    let scene = overview::Scene {
                        chart: &this.chart,
                        view: (layout.bottom_tick, layout.top_tick()),
                        cursor: this.cursor,
                    };
                    if let Some(tick) =
                        this.panes.overview.bar_at(this.panes.overview_bounds.get(), &scene, event.position)
                    {
                        this.jump_to(tick, cx);
                        cx.notify();
                    }
                }),
            )
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
                if this.panes.overview.wheel(super::wheel_units(event.delta, false) as i32) {
                    cx.notify();
                }
            }))
    }

    /// Resets and seeks the embedded UMIGURI engine to `time_secs`.
    pub(super) fn sync_umiguri_seek(&mut self, time_secs: f64) {
        if let Some(engine) = &mut self.engine {
            engine.stop_result_bgm();
        }
        let version = self.chart_version();
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(
            &self.chart,
            version,
            self.settings.umiguri.mirror,
            self.settings.force_fixed_judgment,
            time_secs,
            Reload::Now,
        );
        let pane_ref = &mut *pane;
        pane_ref.engine.seek(&pane_ref.compiled, time_secs);
    }

    /// Advances the embedded UMIGURI gameplay engine by one playback frame.
    pub(super) fn step_umiguri(&mut self, time_secs: f64, dt: f64) -> Vec<umiguri::SoundEvent> {
        let version = self.chart_version();
        let diff_idx = match self.chart.meta.difficulty {
            margrete_model::Difficulty::Basic => 0,
            margrete_model::Difficulty::Advanced => 1,
            margrete_model::Difficulty::Expert => 2,
            margrete_model::Difficulty::Master => 3,
            margrete_model::Difficulty::Ultima => 4,
            margrete_model::Difficulty::WorldsEnd => 5,
        };
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(
            &self.chart,
            version,
            self.settings.umiguri.mirror,
            self.settings.force_fixed_judgment,
            time_secs,
            Reload::Debounce,
        );
        pane.input.step_frame();
        let pane_ref = &mut *pane;
        pane_ref.engine.chart_difficulty = diff_idx;
        let was_result_ready = pane_ref.engine.result_ready_age.is_some();
        let events =
            pane_ref.engine.update(&pane_ref.compiled, time_secs, dt, &pane_ref.input, &self.settings.umiguri, true);
        if !was_result_ready
            && pane_ref.engine.result_ready_age.is_some()
            && self.settings.umiguri.skin_mode == umiguri::SkinMode::ChunithmData
        {
            let title = if self.chart.meta.title.is_empty() { "Untitled" } else { self.chart.meta.title.as_str() };
            let level = &self.chart.meta.play_level;
            let key = umiguri::profile::ChunithmProfile::chart_key(title, diff_idx, level);
            let pack = umiguri::chunithm_fs::get_or_load_pack(&self.settings.umiguri.chunithm_data_dir);
            let cc = pack
                .as_deref()
                .and_then(|p| {
                    p.catalog
                        .music
                        .iter()
                        .find(|m| m.title.eq_ignore_ascii_case(title))
                        .and_then(|m| m.fumens.iter().find(|f| f.difficulty == self.chart.meta.difficulty))
                        .map(|f| f.chart_constant)
                })
                .unwrap_or_else(|| umiguri::profile::ChunithmProfile::estimate_chart_constant(level));
            let s = pane_ref.engine.summary;
            let cleared = pane_ref.engine.is_cleared();
            let fallback_rating = f32::from(self.settings.umiguri.player_rating_x100) / 100.0;
            if let Ok(mut prof) = umiguri::profile::global_profile().lock() {
                let _ = prof.record_play(
                    pack.as_deref().map(|p| p.db.as_ref()),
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
        let key_str = keystroke.key_char.as_deref().unwrap_or(keystroke.key.as_str());
        pane.input.on_key_down(&self.settings.umiguri.keymap, key_str)
    }

    /// Routes a key-up event to the embedded UMIGURI pane so held sensors release cleanly.
    pub(super) fn umiguri_key_up(&mut self, keystroke: &gpui::Keystroke) -> bool {
        if !self.panes.is_visible(PaneKind::Umiguri) {
            return false;
        }
        let key_str = keystroke.key_char.as_deref().unwrap_or(keystroke.key.as_str());
        self.panes.umiguri.borrow_mut().input.on_key_up(&self.settings.umiguri.keymap, key_str)
    }

    /// Native embedded UMIGURI 3D gameplay view and its controls strip, which `render_umiguri`
    /// puts below it.
    #[expect(clippy::too_many_lines, reason = "GPUI view combining 3D canvas and quick-controls bar")]
    fn render_umiguri_parts(&self, cx: &mut Context<Self>) -> (Div, Div) {
        let time_secs = self.playback_seconds();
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
                time_secs,
                reload,
            );
            // Always throttled: an unthrottled check stats the jacket on disk every frame.
            pane.sync_jacket(self.path.as_deref(), &self.chart.meta.jacket, true);
            pane.cache.freeze_size = self.panes.dragging_layout();
            if !playing && !paused_frozen {
                pane.sync_paused_time(time_secs);
            }
        }
        let pane_rc = Rc::clone(&self.panes.umiguri);
        let bounds_cell = Rc::clone(&self.panes.umiguri_bounds);
        let u_settings = self.settings.umiguri.clone();
        let meta = umiguri::ChartMeta {
            title: if self.chart.meta.title.is_empty() {
                String::from("Untitled")
            } else {
                self.chart.meta.title.clone()
            },
            artist: self.chart.meta.artist.clone(),
            difficulty: self.chart.meta.difficulty,
            level: self.chart.meta.play_level.clone(),
            we_attribute: self.chart.meta.we_attribute.clone(),
        };
        let view_canvas = canvas(
            |_, _, _| {},
            move |painted, (), window, cx| {
                bounds_cell.set(painted);
                let mut pane = pane_rc.borrow_mut();
                let pane = &mut *pane;
                umiguri::paint_game_view(
                    painted,
                    &pane.compiled,
                    &meta,
                    &pane.engine,
                    &pane.input,
                    &u_settings,
                    pane.focused,
                    &mut pane.cache,
                    window,
                    cx,
                );
            },
        )
        .size_full();

        let u = &self.settings.umiguri;
        // A value with a step button on each side: `id` names the buttons and `step` gets -1 or 1.
        let stepper = |id: &'static str, value: String, step: fn(&mut Self, i32), cx: &mut Context<Self>| {
            crate::chrome::row()
                .gap_0p5()
                .child(Button::new((id, 0_usize)).ghost().xsmall().icon(IconName::Minus).on_click(cx.listener(
                    move |this, _, _, cx| {
                        step(this, -1);
                        cx.notify();
                    },
                )))
                .child(div().px_1().type_meta().tabular().child(value))
                .child(Button::new((id, 1_usize)).ghost().xsmall().icon(IconName::Plus).on_click(cx.listener(
                    move |this, _, _, cx| {
                        step(this, 1);
                        cx.notify();
                    },
                )))
        };
        let speed = stepper(
            "umi-spd",
            format!("{} {}", i18n::ui("Speed", "速度"), u.scroll_speed_label()),
            |this, by| this.settings.umiguri.step_scroll_speed(by),
            cx,
        );
        let wall = stepper(
            "umi-wall",
            format!("{} {}", i18n::ui("Wall", "壁"), u.field_wall),
            |this, by| {
                let wall = &mut this.settings.umiguri.field_wall;
                *wall = if by < 0 { wall.saturating_sub(1) } else { (*wall + 1).min(16) };
            },
            cx,
        );
        let rate_pct = super::playback::speed_position(self.settings.playback_rate);
        let rate_ctrl = stepper(
            "umi-rate",
            format!("{:.2}x", f64::from(rate_pct) / 100.0),
            |this, by| {
                let cur = super::playback::speed_position(this.settings.playback_rate);
                let next = (cur + by * 5).clamp(50, 125);
                this.settings.playback_rate = next;
            },
            cx,
        );
        let loop_a_set = self.loop_a.is_some();
        let loop_b_set = self.loop_b.is_some();
        let controls = crate::chrome::row()
            .flex_none()
            .w_full()
            .h(px(size::PANE_HEADER))
            .px_2()
            .gap_2()
            .justify_center()
            .bg(ui().raised)
            .border_t_1()
            .border_color(ui().border)
            .child(rate_ctrl)
            .child(
                Button::new("umi-loop-a")
                    .ghost()
                    .small()
                    .label("A")
                    .selected(loop_a_set)
                    .tooltip(i18n::ui("Set/clear A-B loop start at cursor", "カーソル位置にA-Bループ開始点(A)を設定/解除"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loop_a = if this.loop_a.is_some() { None } else { Some(this.cursor) };
                        cx.notify();
                    })),
            )
            .child(
                Button::new("umi-loop-b")
                    .ghost()
                    .small()
                    .label("B")
                    .selected(loop_b_set)
                    .tooltip(i18n::ui("Set/clear A-B loop end at cursor", "カーソル位置にA-Bループ終了点(B)を設定/解除"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.loop_b = if this.loop_b.is_some() { None } else { Some(this.cursor) };
                        cx.notify();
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
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.umiguri.mirror = !this.settings.umiguri.mirror;
                        this.discard_paused_playback();
                        let secs = this.playback_seconds();
                        this.sync_umiguri_seek(secs);
                        cx.notify();
                    })),
            )
            .child(wall)
            .child(
                Button::new("umi-reset")
                    .ghost()
                    .small()
                    .icon(IconName::RotateCw)
                    .tooltip(i18n::ui("Restart from the cursor", "カーソル位置からやり直す"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.discard_paused_playback();
                        let secs = this.playback_seconds();
                        this.sync_umiguri_seek(secs);
                        cx.notify();
                    })),
            )
            .child(
                Button::new("umi-settings")
                    .ghost()
                    .small()
                    .icon(IconName::Settings)
                    .tooltip(i18n::ui("Playback settings", "プレイバック設定"))
                    .on_click(cx.listener(|this, _, window, cx| this.open_umiguri_preferences(window, cx))),
            )
            .child(
                Button::new("umi-close")
                    .ghost()
                    .small()
                    .icon(IconName::X)
                    .tooltip(i18n::ui("Hide pane", "ペインを隠す"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.panes.toggle(PaneKind::Umiguri);
                        cx.notify();
                    })),
            );

        let result_overlay = self.settings.umiguri.show_result_overlay.then(|| {
            let pane = self.panes.umiguri.borrow();
            let s = pane.engine.summary;
            if self.settings.umiguri.skin_mode == umiguri::SkinMode::ChunithmData {
                return pane.engine.result_ready_age.is_some().then(|| {
                    div()
                        .absolute()
                        .bottom(px(16.0))
                        .right(px(16.0))
                        .child(
                            Button::new("umi-result-replay-srd")
                                .small()
                                .icon(IconName::RotateCw)
                                .label(i18n::ui("Replay", "リプレイ"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_playback(super::playback::PlayFrom::Start, cx);
                                })),
                        )
                });
            }
            (s.total_notes > 0 && s.judged >= s.total_notes).then(|| {
                let rank = umiguri::Rank::from_score(s.score);
                let badge = if s.score >= 1_010_000 {
                    ("ALL JUSTICE CRITICAL", 0xff_df55_u32)
                } else if s.is_all_justice() {
                    ("ALL JUSTICE", 0xff_b830_u32)
                } else if s.is_full_combo() {
                    ("FULL COMBO", 0x38_d8ff_u32)
                } else if pane.engine.display_gauge >= 3.0 {
                    ("CLEAR", 0x44_e080_u32)
                } else {
                    ("PLAY", 0xb0_b8c8_u32)
                };
                let title = if self.chart.meta.title.is_empty() {
                    "Untitled".to_owned()
                } else {
                    self.chart.meta.title.clone()
                };
                let artist = self.chart.meta.artist.clone();
                let level = self.chart.meta.play_level.clone();
                let diff_label = format!("{:?}", self.chart.meta.difficulty).to_ascii_uppercase();
                let palette = ui();
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(gpui::rgba(0x080a_12b8))
                    .child(
                        div()
                            .w(px(420.0))
                            .p(px(20.0))
                            .rounded(px(radius::CARD))
                            .bg(palette.raised)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(div().type_title().text_color(palette.text).truncate().child(title))
                                            .child(
                                                div()
                                                    .type_caption()
                                                    .text_color(palette.text_muted)
                                                    .truncate()
                                                    .child(format!("{artist}  •  {diff_label} {level}")),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px(px(12.0))
                                            .py(px(4.0))
                                            .rounded(px(radius::CONTROL))
                                            .bg(gpui::rgb(0x16_1924))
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
                                    .px(px(12.0))
                                    .py(px(8.0))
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
                                            .px(px(8.0))
                                            .py(px(2.0))
                                            .rounded(px(radius::CONTROL))
                                            .bg(gpui::rgb(badge.1))
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(gpui::rgb(0x10_1218))
                                            .child(badge.0),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(6.0))
                                    .child(result_stat_cell("J-CRITICAL", s.justice_critical, 0xff_df55))
                                    .child(result_stat_cell("JUSTICE", s.justice, 0xff_9838))
                                    .child(result_stat_cell("ATTACK", s.attack, 0x48_d060))
                                    .child(result_stat_cell("MISS", s.miss, 0x90_98a8)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .pt(px(4.0))
                                    .child(
                                        div()
                                            .type_caption()
                                            .text_color(palette.text_muted)
                                            .tabular()
                                            .child(format!("MAX COMBO  {} / {}", s.max_combo, s.total_notes)),
                                    )
                                    .child(
                                        Button::new("umi-result-replay")
                                            .small()
                                            .icon(IconName::RotateCw)
                                            .label(i18n::ui("Replay", "リプレイ"))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.start_playback(super::playback::PlayFrom::Start, cx);
                                            })),
                                    ),
                            ),
                    )
            })
        })
        .flatten();

        let game = div().size_full().child(
            div()
                .id("umiguri-canvas")
                .relative()
                .size_full()
                .overflow_hidden()
                .child(view_canvas)
                .children(result_overlay)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.panes.umiguri.borrow_mut().focused = true;
                        cx.notify();
                    }),
                ),
        );
        (game, controls)
    }

    fn render_umiguri(&self, cx: &mut Context<Self>) -> Div {
        let (game, controls) = self.render_umiguri_parts(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(game.flex_1().min_h_0())
            .when(self.panes.umiguri_controls_shown, |d| d.child(controls))
    }

    /// Adds a point under the Front View pointer `position` at the cursor and starts dragging
    /// it; with `free` its height is not snapped. The release makes the undo step.
    fn add_front_point(&mut self, position: Point<Pixels>, free: bool) {
        let (bounds, view, at) = (self.panes.front_bounds.get(), self.panes.front_view, (self.cursor, self.timeline));
        let before = Rc::clone(&self.chart);
        let index = self.note_index();
        let Some(path) = view.add_at(bounds, Rc::make_mut(&mut self.chart), &index, at, position, free) else {
            self.chart = before;
            self.message = "No AIR-SLIDE or AIR-CRUSH at the cursor to add a point to".into();
            return;
        };
        self.bump_chart();
        let (lane, height) = view.lane_height_at(bounds, self.chart.meta.extended_field, position);
        let grab = path.get(&self.chart.notes).map_or((0, 0), |note| (lane - note.x, height - note.height));
        self.press_from(before);
        self.selection.clear();
        self.panes.front_drag = Some((path, grab.0, grab.1));
    }

    /// Handles an active Front View node drag or stroke, Waveform BGM-offset drag or 3D Preview turn;
    /// returns `true` if one of the panes consumed the drag event.
    pub(super) fn drag_panes(&mut self, position: Point<Pixels>, shift: bool) -> bool {
        if let Some((ref mut path, grab_lane, grab_height)) = self.panes.front_drag {
            let bounds = self.panes.front_bounds.get();
            let (lane, raw_height) =
                self.panes.front_view.lane_height_at(bounds, self.chart.meta.extended_field, position);
            let target_x = lane - grab_lane;
            let raw_target_h = (raw_height - grab_height).clamp(0, MAX_AIR_HEIGHT);
            let target_h = if shift {
                raw_target_h
            } else {
                front_view::snap_height(raw_target_h, self.panes.front_view.height_step())
            };
            let target = Target { x: Some(target_x), height: Some(target_h), ..Target::default() };
            let linked = !self.unlink_begins;
            if let Some(moved) = adjust::move_note(Rc::make_mut(&mut self.chart), path, target, linked) {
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
            let cur_tick =
                waveform::tick_at(bounds, self.zoom, self.scroll, self.chart.meta.extended_field, position.y);
            let delta = self.chart.events.seconds_at(Tick(cur_tick)) - self.chart.events.seconds_at(Tick(press_tick));
            let next = ((start_offset + delta) * 1000.0).round() / 1000.0;
            if (self.chart.meta.bgm_offset - next).abs() > f64::EPSILON {
                Rc::make_mut(&mut self.chart).meta.bgm_offset = next;
                self.bump_chart();
            }
            self.panes.hover = Some(position.y);
            return true;
        }
        if let Some(stroke) = &mut self.panes.stroke {
            stroke.push(self.panes.front_view.stroke_point(
                self.panes.front_bounds.get(),
                self.chart.meta.extended_field,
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
    pub(super) fn load_waveform(&mut self, cx: &mut Context<Self>) {
        if !self.panes.is_shown(PaneKind::Waveform) {
            return;
        }
        let Some(path) = self.music_path() else {
            self.panes.wave = None;
            self.panes.wave_loading = false;
            self.panes.wave_gen = self.panes.wave_gen.wrapping_add(1);
            self.panes.wave_cache.borrow_mut().clear();
            return;
        };
        if self.panes.wave.as_ref().is_some_and(|(loaded, _)| *loaded == path) {
            return;
        }
        self.panes.wave = Some((path.clone(), None));
        self.panes.wave_loading = true;
        cx.spawn(async move |this, cx| {
            let decode = path.clone();
            let wave = cx.background_executor().spawn(async move { Waveform::load(&decode) }).await;
            // The window may have closed, which leaves nothing to draw.
            this.update(cx, |this, cx| {
                if let Some((loaded, slot)) = &mut this.panes.wave
                    && *loaded == path
                {
                    *slot = wave;
                    this.panes.wave_loading = false;
                    this.panes.wave_gen = this.panes.wave_gen.wrapping_add(1);
                    this.panes.wave_cache.borrow_mut().clear();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The Waveform pane's content: an empty state offering File > Import Music while the chart
    /// has no music, one explaining a music file that could not be read, else the waveform with
    /// a spinner over it while the music decodes.
    fn render_waveform_pane(&self, cx: &mut Context<Self>) -> Div {
        if self.music_path().is_none() {
            let import = Button::new("waveform-import-music")
                .primary()
                .small()
                .icon(IconName::Music)
                .label(i18n::ui("Import music", "音源を読み込む"))
                .on_click(cx.listener(|this, _, window, cx| this.run(Command::ImportMusic, window, cx)));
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
        let failed = !self.panes.wave_loading && self.panes.wave.as_ref().is_some_and(|(_, wave)| wave.is_none());
        if failed {
            return crate::chrome::column().child(crate::design::empty_state(
                IconName::CircleAlert,
                i18n::ui("Can't read the music", "音源を読み込めません"),
                i18n::ui(
                    "The music file is missing or in a format Margrete can't decode.",
                    "音源ファイルが見つからないか、対応していない形式です。",
                ),
                None,
            ));
        }
        self.render_waveform(cx).relative().when(self.panes.wave_loading, |pane| {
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
                    .type_meta()
                    .child(crate::chrome::activity("decode-progress"))
                    .child(i18n::ui("Decoding…", "読み込み中…")),
            )
        })
    }

    /// The Waveform pane (`CPaneWaveform`), drawn with the chart view's zoom and scroll at
    /// every render. The pointer's line follows the pointer, except while playing
    /// (`FUN_1400b7390`), and leaves with it (`FUN_1400b7a00`). Dragging adjusts `bgm_offset`.
    fn render_waveform(&self, cx: &mut Context<Self>) -> Div {
        let chart = Rc::clone(&self.chart);
        let chart_version = self.chart_version();
        let wave = self.panes.wave.as_ref().and_then(|(_, wave)| wave.clone());
        let wave_gen = self.panes.wave_gen;
        let wave_cache = Rc::clone(&self.panes.wave_cache);
        let (zoom, scroll, line_tick, hover) = (self.zoom, self.scroll, self.line_tick(), self.panes.hover);
        let dragging = self.panes.wave_drag.is_some();
        let shift = self.shift_held;
        let wave_bounds = Rc::clone(&self.panes.wave_bounds);
        let content = canvas(
            move |bounds, _, _| {
                wave_bounds.set(bounds);
            },
            move |bounds, (), window, cx| {
                let hover_local = hover.map(|y| f32::from(y - bounds.origin.y));
                // Strings 528 to 530: the position under the pointer, the offset in the offset
                // mode, and the name of that mode while it is on.
                let tooltip = hover.map(|y| {
                    let offset = chart.meta.bgm_offset;
                    if dragging || shift {
                        format!("{}\n{}", i18n::string(529).replace("%1", &format!("{offset:+.3}")), i18n::string(530))
                    } else {
                        let tick = waveform::tick_at(bounds, zoom, scroll, chart.meta.extended_field, y);
                        let secs = chart.events.seconds_at(Tick(tick.max(0)));
                        i18n::string(528).replace("%1", &format!("{secs:.3}"))
                    }
                });
                let scene = waveform::Scene {
                    chart: &chart,
                    chart_version,
                    wave: wave.as_ref(),
                    wave_gen,
                    zoom,
                    scroll,
                    line_tick,
                    hover: hover_local,
                    tooltip: tooltip.as_deref(),
                };
                waveform::paint(bounds, &scene, &mut wave_cache.borrow_mut(), window, cx);
            },
        )
        .size_full();
        let area = div()
            .id("waveform")
            .size_full()
            .cursor(if dragging { CursorStyle::ResizeUpDown } else { CursorStyle::Arrow })
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    if this.playing() || this.panes.wave.as_ref().and_then(|(_, w)| w.as_ref()).is_none() {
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
                            this.chart.meta.extended_field,
                            event.position.y,
                        );
                        this.press_from(Rc::clone(&this.chart));
                        this.panes.wave_drag = Some((press_tick, this.chart.meta.bgm_offset));
                    }
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let hover = (!this.playing()).then_some(event.position.y);
                if this.panes.wave_drag.is_none() && this.panes.hover != hover {
                    this.panes.hover = hover;
                    cx.notify();
                }
            }))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !hovered && this.panes.wave_drag.is_none() {
                    this.panes.hover = None;
                    cx.notify();
                }
            }));
        div().child(area)
    }
}

/// The Proofread list (`CPaneProofread`): its column header over the problems, or an empty
/// state while there are none.
fn render_proofread() -> Div {
    let last = PROOFREAD_COLUMNS.len() - 1;
    let columns = PROOFREAD_COLUMNS.iter().enumerate().map(|(index, &(title, width))| {
        div()
            .h_full()
            .px_2()
            .flex()
            .items_center()
            .map(
                |column| {
                    if index == last { column.flex_1().min_w(px(width)) } else { column.flex_none().w(px(width)) }
                },
            )
            .when(index != last, |column| column.border_r_1().border_color(ui().border))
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
                .type_meta()
                .children(columns),
        )
        .child(crate::design::empty_state(
            IconName::ListChecks,
            i18n::ui("No problems found", "問題は見つかりませんでした"),
            i18n::ui(
                "Problems in the chart are listed here when Margrete finds them.",
                "譜面に問題が見つかると、ここに一覧表示されます。",
            ),
            None,
        ))
}

fn format_score_commas(score: u32) -> String {
    let s = score.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().enumerate() {
        let rem = s.len() - i;
        if i > 0 && rem.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn result_stat_cell(label: &'static str, count: usize, color: u32) -> Div {
    let palette = ui();
    div()
        .flex_1()
        .py(px(6.0))
        .px(px(6.0))
        .rounded(px(radius::CONTROL))
        .bg(palette.base)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .child(div().text_xs().font_weight(gpui::FontWeight::BOLD).text_color(gpui::rgb(color)).child(label))
        .child(div().type_body().tabular().text_color(palette.text).child(count.to_string()))
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};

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
        Rc::make_mut(&mut chart).notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 0, 4));
        Rc::make_mut(&mut chart).notes.push(Note::new(NoteKind::ExTap, LongAttr::None, Tick(960), 6, 4));
        pane.ensure_compiled(&chart, 2, false, true, 0.0, Reload::Now);
        assert_eq!(pane.compiled.notes.len(), 2);
        assert_eq!(pane.cache.last_frame_key, 0, "recompile must invalidate cached paused frame");

        // During an active drag (debounce=true), immediate subsequent version bumps are coalesced.
        pane.cache.last_frame_key = 0x5678;
        Rc::make_mut(&mut chart).notes.pop();
        pane.ensure_compiled(&chart, 3, false, true, 0.0, Reload::Debounce);
        assert_eq!(pane.compiled.notes.len(), 2, "debounced drag skips immediate recompile");

        // Once the drag ends (debounce=false), the pending version compiles immediately.
        pane.ensure_compiled(&chart, 3, false, true, 0.0, Reload::Now);
        assert_eq!(pane.compiled.notes.len(), 1);
        assert_eq!(pane.cache.last_frame_key, 0);
    }

    #[test]
    fn resolve_jacket_path_handles_relative_absolute_and_empty() {
        use std::path::{Path, PathBuf};

        use super::resolve_jacket_path;

        assert_eq!(resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), ""), None);
        assert_eq!(resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), "   "), None);
        assert_eq!(resolve_jacket_path(None, "cover.png"), None);
        assert_eq!(
            resolve_jacket_path(Some(Path::new("/songs/a/chart.mgxc")), "cover.png"),
            Some(PathBuf::from("/songs/a/cover.png"))
        );
        assert_eq!(resolve_jacket_path(None, "/abs/jacket.jpg"), Some(PathBuf::from("/abs/jacket.jpg")));
    }

    #[test]
    fn jacket_hot_reloads_on_path_change_disk_edit_and_missing_fallback() {
        use std::fs;
        use std::path::Path;

        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test-scratch/umiguri-jacket");
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).unwrap();
        let chart_file = dir.join("song.mgxc");
        let cover_file = dir.join("cover.png");

        let img1 = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 0, 255]));
        img1.save(&cover_file).unwrap();

        let mut pane = UmiguriPane::default();
        pane.sync_jacket(Some(&chart_file), "cover.png", false);
        let key1 = pane.jacket_key;
        assert_ne!(key1, 0);

        // Modifying the jacket image on disk (different dimensions/size) must trigger hot-reload.
        let img2 = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 255, 0, 255]));
        img2.save(&cover_file).unwrap();
        pane.sync_jacket(Some(&chart_file), "cover.png", false);
        assert_ne!(pane.jacket_key, 0);
        assert_ne!(pane.jacket_key, key1);

        // Missing or empty jacket must fall back cleanly to dummy_jacket (key == 0).
        pane.sync_jacket(Some(&chart_file), "missing.png", false);
        assert_eq!(pane.jacket_key, 0);
        pane.sync_jacket(Some(&chart_file), "", false);
        assert_eq!(pane.jacket_key, 0);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn paused_scrub_seeks_engine_and_updates_note_states() {
        let mut chart = Chart::new_default();
        chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(480), 0, 4));
        chart.notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(1920), 6, 4));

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
