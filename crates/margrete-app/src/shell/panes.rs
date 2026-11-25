//! The docking panes around the chart view: Proofread, Front View, Waveform, Visible Notes, and
//! the port's own Overview.
//!
//! Margrete's frame creates the four `CDockablePane`s in `FUN_1400e9370` and docks them in
//! that order, so the earlier ones sit nearer the frame's edge: Proofread along the bottom,
//! Front View above it, Waveform at the right above both, and Visible Notes left of
//! Waveform. Each pane has its own divider toward the chart view. View > Toolbars and Docking
//! Windows shows and hides them. See "Docking panes" in `docs/rendering.md`.

// Rust guideline compliant 2026-10-09

use gpui::{
    Bounds, Context, CursorStyle, Div, InteractiveElement as _, MouseButton, MouseDownEvent, MouseMoveEvent, ParentElement as _,
    Pixels, Point, ScrollHandle, ScrollWheelEvent, StatefulInteractiveElement as _, Styled as _, Window, canvas, div, fill,
    point, prelude::FluentBuilder as _, px, rgb, size,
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

use super::{ICON, Shell, menubar};
use crate::front_view::{self, FrontView};
use crate::i18n;
use crate::note_filter::{self, NoteFilter};
use crate::overview::{self, Overview};
use crate::waveform;

/// Height of a pane's caption, measured on the original.
const CAPTION: f32 = 20.0;
/// Width of the divider between a pane and what it is docked beside, measured on the original.
const DIVIDER: f32 = 4.0;
/// Text of a caption (the dark visual manager's inactive caption text).
const CAPTION_TEXT: u32 = 0xb2_b2b2;
/// Color of the caption buttons.
const CAPTION_BUTTON: u32 = 0xff_ffff;
/// Left margin of a caption's text.
const CAPTION_INDENT: f32 = 5.0;
/// A caption button's glyph, measured on the original.
struct Glyph {
    /// How far the glyph's box sits left of the pane's right edge and below the caption's top.
    at: (u8, u8),
    /// The glyph's one-pixel-high runs as left, top and width in its box.
    runs: &'static [(u8, u8, u8)],
}

/// Glyph of the pane menu button.
const MENU_ARROW: Glyph = Glyph { at: (53, 8), runs: &[(0, 0, 9), (1, 1, 7), (2, 2, 5), (3, 3, 3), (4, 4, 1)] };
/// Glyph of the auto-hide button.
const PIN: Glyph = Glyph {
    at: (33, 6),
    runs: &[
        (1, 0, 5),
        (1, 1, 1),
        (4, 1, 2),
        (1, 2, 1),
        (4, 2, 2),
        (1, 3, 1),
        (4, 3, 2),
        (1, 4, 1),
        (4, 4, 2),
        (0, 5, 7),
        (3, 6, 1),
        (3, 7, 1),
    ],
};
/// Glyph of the close button.
const CLOSE: Glyph = Glyph {
    at: (15, 6),
    runs: &[
        (0, 0, 2),
        (6, 0, 2),
        (1, 1, 2),
        (5, 1, 2),
        (2, 2, 4),
        (3, 3, 2),
        (2, 4, 4),
        (1, 5, 2),
        (5, 5, 2),
        (0, 6, 2),
        (6, 6, 2),
    ],
};
/// Width and height of the close glyph.
const CLOSE_GLYPH: (f32, f32) = (8.0, 7.0);
/// Side of the square a click on the close glyph lands in, centered on the glyph. The port's
/// choice; the visual manager's button size is not recovered.
const CLOSE_BOX: f32 = 14.0;

/// Height of a row of the Visible Notes list, measured on the original.
const ROW_HEIGHT: f32 = 21.0;
/// Inset of the Visible Notes list from the pane's left edge, measured on the original.
const LIST_INSET: f32 = 2.0;
/// Side of the square left of a row's text that its image is centered in: the size of a
/// toolbar button (`+0x5dc`, `FUN_14010b334`).
const IMAGE_SQUARE: f32 = 23.0;
/// Space between the image square and the text, and right of the text (`FUN_1400b1840`).
const TEXT_MARGIN: f32 = 5.0;
/// Fill of a checked row and of an unchecked one (`FUN_1400b1840`).
const ROW_FILL: (u32, u32) = (0x3d_3d3d, 0x1f_1f1f);
/// Line under the ALL row while it is checked and while it is not.
const ALL_LINE: (u32, u32) = (0x1f_1f1f, 0x42_4242);
/// Text of a row.
const ROW_TEXT: u32 = 0xd6_d6d6;

/// The columns of the Proofread list (`FUN_1400b1dd0`): their titles (strings 388 to 392) and
/// widths, measured on the original at 96 DPI.
const PROOFREAD_COLUMNS: [(u16, f32); 5] = [(388, 60.0), (389, 80.0), (390, 40.0), (391, 40.0), (392, 500.0)];
/// Height of the Proofread list's header above its bottom line, measured on the original.
const HEADER_HEIGHT: f32 = 16.0;
/// Left margin of a header title in its column, measured on the original.
const HEADER_INDENT: f32 = 2.0;
/// Color of the header's column separators and bottom line, measured on the original.
const HEADER_LINE: u32 = 0x42_4242;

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
}

/// The edge of the frame a pane is docked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Bottom,
    Right,
}

impl PaneKind {
    /// The panes in the order `FUN_1400e9370` docks them, outermost first.
    const ALL: [Self; 6] = [Self::Proofread, Self::FrontView, Self::Waveform, Self::VisibleNotes, Self::Overview, Self::Umiguri];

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
            Self::Umiguri => match i18n::language() {
                i18n::Language::English => "UMIGURI Play",
                i18n::Language::Japanese => "UMIGURI プレイ",
            },
        }
    }

    fn side(self) -> Side {
        match self {
            Self::Proofread | Self::FrontView | Self::Overview => Side::Bottom,
            Self::Waveform | Self::VisibleNotes | Self::Umiguri => Side::Right,
        }
    }

    /// Height of a bottom pane or width of a right pane when it is created: the size
    /// `FUN_1400e9370` gives `CreateEx`, in logical pixels.
    fn initial_size(self) -> f32 {
        match self {
            Self::Proofread | Self::FrontView | Self::Waveform | Self::Overview => 200.0,
            Self::VisibleNotes => 150.0,
            Self::Umiguri => 720.0,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Fast FNV-1a content fingerprint of every chart field that affects UMIGURI compilation/rendering.
///
/// Resolves `#JACKET` relative to the chart's folder, or accepts an absolute path directly.
fn resolve_jacket_path(chart_path: Option<&Path>, jacket: &str) -> Option<PathBuf> {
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

/// Content/metadata fingerprint for a jacket file on disk (`0` when absent or unreadable).
fn jacket_file_key(resolved: Option<&Path>) -> u64 {
    let Some(path) = resolved else { return 0 };
    let Ok(meta) = fs::metadata(path) else { return 0 };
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
        self.compiled = umiguri::CompiledChart::compile(chart, mirror, fixed_judgment);
        self.engine = umiguri::GameEngine::new(&self.compiled);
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
        if throttle
            && !path_changed
            && self.last_jacket_check.is_some_and(|t| t.elapsed() < LIVE_HOT_RELOAD_INTERVAL)
        {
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
        let decoded = resolved.as_deref().filter(|_| key != 0).and_then(|path| {
            image::open(path).ok().map(|img| {
                let rgba = img.into_rgba8();
                Arc::new(umiguri::Texture::from_rgba(rgba.width(), rgba.height(), rgba.into_raw()))
            })
        });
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

/// Which panes are shown, their sizes, and the divider being dragged.
///
/// Margrete's frame saves the docking layout in the registry through MFC; the port starts
/// with every pane hidden at its initial size and saves nothing.
#[derive(Debug)]
pub(super) struct Panes {
    shown: [bool; 6],
    sizes: [f32; 6],
    /// The pane whose divider is dragged, the pointer's coordinate across the divider when
    /// it was pressed, and the pane's size then.
    resize: Option<(PaneKind, f32, f32)>,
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
    /// Whether the user has manually resized the UMIGURI divider (kept for backward compatibility).
    umiguri_custom_size: bool,
    /// Whether the UMIGURI quick-controls strip is shown (toggled with `F8`; hidden by default).
    pub(super) umiguri_controls_shown: bool,
    /// Last painted bounds of the UMIGURI 16:9 canvas.
    umiguri_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// The music file the Waveform pane shows, and its samples once decoded.
    wave: Option<(PathBuf, Option<Waveform>)>,
    /// Last painted bounds of the Waveform pane.
    wave_bounds: Rc<Cell<Bounds<Pixels>>>,
    /// Active drag of the BGM offset in the Waveform pane: `(press_tick, start_offset_secs)`.
    pub(super) wave_drag: Option<(i32, f64)>,
    /// Window height of the pointer over the Waveform pane.
    hover: Option<Pixels>,
}

impl Default for Panes {
    fn default() -> Self {
        Self {
            shown: [false; 6],
            sizes: PaneKind::ALL.map(PaneKind::initial_size),
            resize: None,
            list_scroll: ScrollHandle::new(),
            front_view: FrontView::default(),
            front_bounds: Rc::default(),
            front_drag: None,
            front_hover: None,
            stroke: None,
            overview: Overview::default(),
            overview_bounds: Rc::default(),
            umiguri: Rc::new(RefCell::new(UmiguriPane::default())),
            umiguri_custom_size: false,
            umiguri_controls_shown: false,
            umiguri_bounds: Rc::default(),
            wave: None,
            wave_bounds: Rc::default(),
            wave_drag: None,
            hover: None,
        }
    }
}

impl Panes {
    pub(super) fn is_shown(&self, pane: PaneKind) -> bool {
        self.shown[pane.index()]
    }

    /// Shows the pane if it is hidden, else hides it (`CFrameWndEx::OnPaneCheck`).
    pub(super) fn toggle(&mut self, pane: PaneKind) {
        self.shown[pane.index()] ^= true;
    }

    /// Width the right panes and their dividers take from the chart view.
    pub(super) fn right_width(&self) -> f32 {
        PaneKind::ALL
            .iter()
            .filter(|pane| pane.side() == Side::Right && self.is_shown(**pane))
            .map(|pane| {
                let w = if *pane == PaneKind::Umiguri && !self.umiguri_custom_size {
                    let painted = f32::from(self.umiguri_bounds.get().size.width);
                    if painted > 0.0 { painted } else { self.sizes[pane.index()] }
                } else {
                    self.sizes[pane.index()]
                };
                w + DIVIDER
            })
            .sum()
    }

    /// Moves the dragged divider to `position`, within `limit`; `false` if none is dragged.
    pub(super) fn drag(&mut self, position: Point<Pixels>, limit: gpui::Size<Pixels>) -> bool {
        let Some((pane, from, size)) = self.resize else { return false };
        let (at, most) = match pane.side() {
            Side::Bottom => (f32::from(position.y), f32::from(limit.height)),
            Side::Right => (f32::from(position.x), f32::from(limit.width)),
        };
        // Dragging toward the chart view grows the pane, down to its caption.
        self.sizes[pane.index()] = (size + from - at).clamp(CAPTION, most.max(CAPTION));
        true
    }

    /// Ends a drag of a divider, Front View node or stroke, or Waveform offset.
    pub(super) fn finish(&mut self) {
        self.resize = None;
        self.front_drag = None;
        self.wave_drag = None;
        self.stroke = None;
    }

    /// Whether a pane divider is being dragged, so a release outside the window still ends it.
    pub(super) fn dragging_layout(&self) -> bool {
        self.resize.is_some()
    }
}

impl Shell {
    /// The chart view with the shown panes docked around it.
    pub(super) fn render_dock(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let shown = |side| PaneKind::ALL.into_iter().rev().filter(move |pane| pane.side() == side && self.panes.is_shown(*pane));
        let mut top = div().flex_1().min_h_0().flex().flex_row().child(self.render_timeline(window, cx).min_w_0());
        for pane in shown(Side::Right) {
            top = top.child(Self::render_divider(pane, cx)).child(self.render_pane(pane, cx));
        }
        let mut dock = div().flex_1().min_h_0().flex().flex_col().child(top);
        for pane in shown(Side::Bottom) {
            dock = dock.child(Self::render_divider(pane, cx)).child(self.render_pane(pane, cx));
        }
        dock
    }

    /// The divider on the chart view's side of `pane`, which resizes the pane when dragged.
    fn render_divider(pane: PaneKind, cx: &mut Context<Self>) -> Div {
        let bottom = pane.side() == Side::Bottom;
        div()
            .flex_none()
            .bg(rgb(menubar::BAR))
            .map(|bar| if bottom { bar.h(px(DIVIDER)).w_full() } else { bar.w(px(DIVIDER)).h_full() })
            .cursor(if bottom { CursorStyle::ResizeRow } else { CursorStyle::ResizeColumn })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, _, _| {
                    let at = if bottom { event.position.y } else { event.position.x };
                    if pane == PaneKind::Umiguri && !this.panes.umiguri_custom_size {
                        let painted = f32::from(this.panes.umiguri_bounds.get().size.width);
                        if painted > CAPTION {
                            this.panes.sizes[pane.index()] = painted;
                        }
                        this.panes.umiguri_custom_size = true;
                    }
                    this.panes.resize = Some((pane, f32::from(at), this.panes.sizes[pane.index()]));
                }),
            )
    }

    /// A pane: its caption over its content (except UMIGURI, which aligns edge-to-edge with the chart view).
    fn render_pane(&self, pane: PaneKind, cx: &mut Context<Self>) -> Div {
        let extent = px(self.panes.sizes[pane.index()]);
        if pane == PaneKind::Umiguri {
            // Match `render_view`'s outer border and full height so top/bottom boundaries align pixel-for-pixel.
            // Default to a 1:1.6 split (~38% chart editor, ~62% UMIGURI playfield) until the user drags
            // the divider.
            return div()
                .map(|d| {
                    if self.panes.umiguri_custom_size {
                        d.flex_shrink().w(extent)
                    } else {
                        let mut d = d.flex_1();
                        d.style().flex_grow = Some(1.6);
                        d
                    }
                })
                .min_w_0()
                .min_h_0()
                .h_full()
                .border_2()
                .border_color(rgb(menubar::MENU_BORDER))
                .overflow_hidden()
                .child(self.render_umiguri(cx));
        }
        let frame = div().flex().flex_col().overflow_hidden().bg(rgb(menubar::BAR));
        let frame = match pane.side() {
            Side::Bottom => frame.flex_shrink().min_h_0().h(extent).w_full(),
            Side::Right => frame.flex_shrink().min_w_0().w(extent).h_full(),
        };
        let content = match pane {
            PaneKind::VisibleNotes => self.render_note_filter(cx),
            PaneKind::Proofread => render_proofread(),
            PaneKind::FrontView => self.render_front_view(cx),
            PaneKind::Waveform => self.render_waveform(cx),
            PaneKind::Overview => self.render_overview(cx),
            PaneKind::Umiguri => unreachable!(),
        };
        let caption = Self::render_caption(pane, cx);
        frame.child(caption).child(content.flex_1().min_h_0())
    }

    /// The caption of `pane`: its title, and the menu, auto-hide and close buttons.
    fn render_caption(pane: PaneKind, cx: &mut Context<Self>) -> Div {
        let (left, top) = (f32::from(CLOSE.at.0), f32::from(CLOSE.at.1));
        let glyphs = canvas(
            |_, _, _| (),
            |bounds, (), window, _| {
                for glyph in [&MENU_ARROW, &PIN, &CLOSE] {
                    paint_glyph(bounds, glyph, window);
                }
            },
        )
        .absolute()
        .size_full();
        let close = div()
            .id("pane-close")
            .absolute()
            .right(px(left - f32::midpoint(CLOSE_GLYPH.0, CLOSE_BOX)))
            .top(px(top + (CLOSE_GLYPH.1 - CLOSE_BOX) / 2.0))
            .size(px(CLOSE_BOX))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                    this.panes.toggle(pane);
                    cx.notify();
                }),
            );
        div()
            .relative()
            .flex_none()
            .h(px(CAPTION))
            .flex()
            .items_center()
            .pl(px(CAPTION_INDENT))
            .text_color(rgb(CAPTION_TEXT))
            .child(pane.title())
            .child(glyphs)
            .child(close)
    }

    /// The Visible Notes list (`CPaneNoteFilter`): a row per entry of [`note_filter::ROWS`]
    /// with its image and label, filled by whether it is checked (`FUN_1400b1840`). A click
    /// or double click on a row goes to [`NoteFilter::click`].
    fn render_note_filter(&self, cx: &mut Context<Self>) -> Div {
        let filter: NoteFilter = self.note_filter;
        // Centered in whole pixels, as `FUN_1400b1840` divides by two in integers.
        let image_left = ((IMAGE_SQUARE - ICON.0) / 2.0).floor();
        let rows = note_filter::ROWS.iter().enumerate().map(|(index, row)| {
            let checked = filter.is_checked(index);
            let icon = row.image.and_then(|id| self.menu_icon(id));
            div()
                .relative()
                .flex_none()
                .h(px(ROW_HEIGHT))
                .flex()
                .items_center()
                .bg(rgb(if checked { ROW_FILL.0 } else { ROW_FILL.1 }))
                .child(
                    div()
                        .flex_none()
                        .w(px(IMAGE_SQUARE))
                        .pl(px(image_left))
                        .children(icon.map(|icon| icon.render(false, rgb(ROW_TEXT)))),
                )
                .child(div().flex_1().min_w_0().ml(px(TEXT_MARGIN)).mr(px(TEXT_MARGIN)).truncate().child(row.label))
                .when(index == 0, |all| {
                    let line = if checked { ALL_LINE.0 } else { ALL_LINE.1 };
                    all.child(div().absolute().left_0().right_0().bottom_0().h(px(1.0)).bg(rgb(line)))
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.note_filter.click(index);
                        cx.notify();
                    }),
                )
        });
        div().pl(px(LIST_INSET)).child(
            div()
                .id("visible-notes")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.panes.list_scroll)
                .text_color(rgb(ROW_TEXT))
                .flex()
                .flex_col()
                .children(rows),
        )
    }

    /// The Front View (`CPaneFrontView`), drawn from the chart and the cursor at every render,
    /// as Margrete redraws it with the chart view. The wheel goes to [`FrontView::wheel`], and
    /// dragging a node moves its lane and AIR height. A press off the nodes adds a point with
    /// [`FrontView::add_at`] and drags it.
    /// A Ctrl-drag draws a freehand AIR-CRUSH at the cursor ([`crate::air_shapes::freehand`]).
    fn render_front_view(&self, cx: &mut Context<Self>) -> Div {
        let (view, chart) = (self.panes.front_view, Rc::clone(&self.chart));
        let highlight: Vec<NotePath> = self.selection.notes().cloned().chain(self.hover_note.clone()).collect();
        let (cursor, timeline, control_notes) = (self.cursor, self.timeline, self.control_notes && !self.playing());
        let (stroke, extended) = (self.panes.stroke.clone().unwrap_or_default(), self.chart.meta.extended_field);
        let front_bounds = Rc::clone(&self.panes.front_bounds);
        let content = canvas(
            move |bounds, _, _| {
                front_bounds.set(bounds);
            },
            move |bounds, (), window, cx| {
                let scene = front_view::Scene { chart: &chart, cursor, timeline, control_notes, highlight: &highlight };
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
                        let at = this.panes.front_view.stroke_point(bounds, this.chart.meta.extended_field, event.position);
                        this.panes.stroke = Some(vec![at]);
                        cx.stop_propagation();
                        cx.notify();
                        return;
                    }
                    let scene = front_view::Scene {
                        chart: &this.chart,
                        cursor: this.cursor,
                        timeline: this.timeline,
                        control_notes: this.control_notes,
                        highlight: &[],
                    };
                    if let Some(hit) = this.panes.front_view.hit(bounds, &scene, event.position) {
                        this.pressed = Some(Rc::clone(&this.chart));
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
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                // Shift turns the wheel sideways, as the chart view reads it.
                let units = super::wheel_units(event.delta, event.modifiers.shift) as i32;
                if this.panes.front_view.wheel(units, event.modifiers.control, event.modifiers.shift) {
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                let scene = front_view::Scene {
                    chart: &this.chart,
                    cursor: this.cursor,
                    timeline: this.timeline,
                    control_notes: this.control_notes,
                    highlight: &[],
                };
                let hover = this.panes.front_view.hit(this.panes.front_bounds.get(), &scene, event.position).map(|hit| hit.0);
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
        let layout = self.layout();
        let range = (layout.bottom_tick, layout.top_tick());
        let bounds = Rc::clone(&self.panes.overview_bounds);
        let content = canvas(
            move |painted, _, _| bounds.set(painted),
            move |painted, (), window, cx| {
                view.paint(painted, &overview::Scene { chart: &chart, view: range, cursor }, window, cx);
            },
        )
        .size_full();
        div()
            .child(content)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    let layout = this.layout();
                    let scene =
                        overview::Scene { chart: &this.chart, view: (layout.bottom_tick, layout.top_tick()), cursor: this.cursor };
                    if let Some(tick) = this.panes.overview.bar_at(this.panes.overview_bounds.get(), &scene, event.position) {
                        this.jump_to(tick);
                        cx.notify();
                    }
                }),
            )
            .on_scroll_wheel(cx.listener(|this, event: &ScrollWheelEvent, _, cx| {
                if this.panes.overview.wheel(super::wheel_units(event.delta, false) as i32) {
                    cx.notify();
                }
            }))
    }

    /// Resets and seeks the embedded UMIGURI engine to `time_secs`.
    pub(super) fn sync_umiguri_seek(&mut self, time_secs: f64) {
        let version = self.chart_version();
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(&self.chart, version, self.settings.umiguri.mirror, self.settings.force_fixed_judgment, time_secs, Reload::Now);
        let pane_ref = &mut *pane;
        pane_ref.engine.seek(&pane_ref.compiled, time_secs);
    }

    /// Advances the embedded UMIGURI gameplay engine by one playback frame.
    pub(super) fn step_umiguri(&mut self, time_secs: f64, dt: f64) -> Vec<umiguri::SoundEvent> {
        let version = self.chart_version();
        let mut pane = self.panes.umiguri.borrow_mut();
        pane.ensure_compiled(&self.chart, version, self.settings.umiguri.mirror, self.settings.force_fixed_judgment, time_secs, Reload::Debounce);
        pane.input.step_frame();
        let pane_ref = &mut *pane;
        pane_ref.engine.update(&pane_ref.compiled, time_secs, dt, &pane_ref.input, &self.settings.umiguri, true)
    }

    /// Routes a key-down event to the embedded UMIGURI pane when it is open, focused, and in manual play mode.
    pub(super) fn umiguri_key_down(&mut self, keystroke: &gpui::Keystroke) -> bool {
        if !self.panes.is_shown(PaneKind::Umiguri) || self.settings.umiguri.auto_play {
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
        if keystroke.key == "space" {
            return false;
        }
        let key_str = keystroke.key_char.as_deref().unwrap_or(keystroke.key.as_str());
        pane.input.on_key_down(&self.settings.umiguri.keymap, key_str)
    }

    /// Routes a key-up event to the embedded UMIGURI pane so held sensors release cleanly.
    pub(super) fn umiguri_key_up(&mut self, keystroke: &gpui::Keystroke) -> bool {
        if !self.panes.is_shown(PaneKind::Umiguri) {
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
            pane.ensure_compiled(&self.chart, version, self.settings.umiguri.mirror, self.settings.force_fixed_judgment, time_secs, reload);
            // Always throttled: an unthrottled check stats the jacket on disk every frame.
            pane.sync_jacket(self.path.as_deref(), &self.chart.meta.jacket, true);
            pane.cache.freeze_size = self.panes.dragging_layout();
            if !playing {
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

        let btn = |id: &'static str, label: String, active: bool| {
            div()
                .id(id)
                .h(px(20.0))
                .px(px(6.0))
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(if active { 0x2d_5c9e } else { 0x28_2c38 }))
                .hover(|d| d.bg(rgb(0x3a_4254)))
                .border_1()
                .border_color(rgb(if active { 0x60_a4ff } else { 0x42_4858 }))
                .text_size(px(10.5))
                .text_color(rgb(0xe8_eef8))
                .child(label)
        };

        let u = &self.settings.umiguri;
        let controls = div()
            .flex_none()
            .w_full()
            .h(px(30.0))
            .px(px(8.0))
            .bg(rgb(0x18_1b24))
            .border_b_1()
            .border_color(rgb(menubar::MENU_BORDER))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(5.0))
            .child(
                btn("umi-auto", if u.auto_play { "AUTO".into() } else { "PLAY".into() }, u.auto_play).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.settings.umiguri.auto_play = !this.settings.umiguri.auto_play;
                        if !this.settings.umiguri.auto_play {
                            this.panes.umiguri.borrow_mut().focused = true;
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }),
                ),
            )
            .child(btn("umi-spd-dec", "-".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.settings.umiguri.step_scroll_speed(-1);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .px(px(3.0))
                    .text_size(px(10.5))
                    .text_color(rgb(0xc8_d8f0))
                    .child(format!("SPD {}", u.scroll_speed_label())),
            )
            .child(btn("umi-spd-inc", "+".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.settings.umiguri.step_scroll_speed(1);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(btn("umi-mir", "MIR".into(), u.mirror).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.settings.umiguri.mirror = !this.settings.umiguri.mirror;
                    let secs = this.playback_seconds();
                    this.sync_umiguri_seek(secs);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(btn("umi-wall-dec", "W-".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.settings.umiguri.field_wall = this.settings.umiguri.field_wall.saturating_sub(1);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .px(px(2.0))
                    .text_size(px(10.5))
                    .text_color(rgb(0xa8_b8d0))
                    .child(format!("W{}", u.field_wall)),
            )
            .child(btn("umi-wall-inc", "W+".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.settings.umiguri.field_wall = (this.settings.umiguri.field_wall + 1).min(16);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(btn("umi-reset", "Reset".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let secs = this.playback_seconds();
                    this.sync_umiguri_seek(secs);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ))
            .child(btn("umi-settings", "Settings...".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.open_umiguri_preferences(window, cx);
                }),
            ))
            .child(btn("umi-close", "×".into(), false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.panes.toggle(PaneKind::Umiguri);
                    cx.stop_propagation();
                    cx.notify();
                }),
            ));

        let game = div().size_full().child(
            div()
                .id("umiguri-canvas")
                .relative()
                .size_full()
                .overflow_hidden()
                .child(view_canvas)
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
        let Some(path) = view.add_at(bounds, Rc::make_mut(&mut self.chart), at, position, free) else {
            self.chart = before;
            self.message = "No AIR-SLIDE or AIR-CRUSH at the cursor to add a point to".into();
            return;
        };
        self.bump_chart();
        let (lane, height) = view.lane_height_at(bounds, self.chart.meta.extended_field, position);
        let grab = path.get(&self.chart.notes).map_or((0, 0), |note| (lane - note.x, height - note.height));
        self.pressed = Some(before);
        self.selection.clear();
        self.panes.front_drag = Some((path, grab.0, grab.1));
    }

    /// Handles an active Front View node drag or stroke, Waveform BGM-offset drag or 3D Preview turn;
    /// returns `true` if one of the panes consumed the drag event.
    pub(super) fn drag_panes(&mut self, position: Point<Pixels>, shift: bool) -> bool {
        if let Some((ref mut path, grab_lane, grab_height)) = self.panes.front_drag {
            let bounds = self.panes.front_bounds.get();
            let (lane, raw_height) = self.panes.front_view.lane_height_at(bounds, self.chart.meta.extended_field, position);
            let target_x = lane - grab_lane;
            let raw_target_h = (raw_height - grab_height).clamp(0, MAX_AIR_HEIGHT);
            let target_h = if shift { raw_target_h } else { front_view::snap_height(raw_target_h, self.panes.front_view.height_step()) };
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
            let cur_tick = waveform::tick_at(bounds, self.zoom, self.scroll, self.chart.meta.extended_field, position.y);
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
            stroke.push(self.panes.front_view.stroke_point(self.panes.front_bounds.get(), self.chart.meta.extended_field, position));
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
            return;
        };
        if self.panes.wave.as_ref().is_some_and(|(loaded, _)| *loaded == path) {
            return;
        }
        self.panes.wave = Some((path.clone(), None));
        cx.spawn(async move |this, cx| {
            let decode = path.clone();
            let wave = cx.background_executor().spawn(async move { Waveform::load(&decode) }).await;
            // The window may have closed, which leaves nothing to draw.
            this.update(cx, |this, cx| {
                if let Some((loaded, slot)) = &mut this.panes.wave
                    && *loaded == path
                {
                    *slot = wave;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The Waveform pane (`CPaneWaveform`), drawn with the chart view's zoom and scroll at
    /// every render. The pointer's line follows the pointer, except while playing
    /// (`FUN_1400b7390`), and leaves with it (`FUN_1400b7a00`). Dragging adjusts `bgm_offset`.
    fn render_waveform(&self, cx: &mut Context<Self>) -> Div {
        let chart = Rc::clone(&self.chart);
        let wave = self.panes.wave.as_ref().and_then(|(_, wave)| wave.clone());
        let (zoom, scroll, line_tick, hover) = (self.zoom, self.scroll, self.line_tick(), self.panes.hover);
        let dragging = self.panes.wave_drag.is_some();
        let wave_bounds = Rc::clone(&self.panes.wave_bounds);
        let content = canvas(
            move |bounds, _, _| {
                wave_bounds.set(bounds);
            },
            move |bounds, (), window, cx| {
                let hover_local = hover.map(|y| f32::from(y - bounds.origin.y));
                let tooltip = hover.map(|y| {
                    let offset = chart.meta.bgm_offset;
                    if dragging {
                        format!("Offset: {offset:+.3} s")
                    } else {
                        let tick = waveform::tick_at(bounds, zoom, scroll, chart.meta.extended_field, y);
                        let secs = chart.events.seconds_at(Tick(tick.max(0)));
                        format!("{secs:.3} s ({offset:+.3} s)")
                    }
                });
                let scene = waveform::Scene {
                    chart: &chart,
                    wave: wave.as_ref(),
                    zoom,
                    scroll,
                    line_tick,
                    hover: hover_local,
                    tooltip: tooltip.as_deref(),
                };
                waveform::paint(bounds, &scene, window, cx);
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
                    let bounds = this.panes.wave_bounds.get();
                    let press_tick =
                        waveform::tick_at(bounds, this.zoom, this.scroll, this.chart.meta.extended_field, event.position.y);
                    this.pressed = Some(Rc::clone(&this.chart));
                    this.panes.wave_drag = Some((press_tick, this.chart.meta.bgm_offset));
                    this.panes.hover = Some(event.position.y);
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

/// The Proofread list (`CPaneProofread`): the header of its columns over the problems the last
/// proofread found (`FUN_1400b23c0`). The port has no proofread yet (P1), so the list stays
/// empty, as it is in Margrete before the first one.
fn render_proofread() -> Div {
    let columns = PROOFREAD_COLUMNS.iter().map(|&(title, width)| {
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h_full()
            .pl(px(HEADER_INDENT))
            .flex()
            .items_center()
            .child(i18n::string(title))
            // The separator is the column's last pixel, one pixel short of the header's ends.
            .child(div().absolute().right_0().top(px(1.0)).bottom(px(1.0)).w(px(1.0)).bg(rgb(HEADER_LINE)))
    });
    let width: f32 = PROOFREAD_COLUMNS.iter().map(|column| column.1).sum();
    div().overflow_hidden().text_color(rgb(ROW_TEXT)).child(
        div()
            .flex_none()
            .w(px(width))
            .h(px(HEADER_HEIGHT + 1.0))
            .border_b_1()
            .border_color(rgb(HEADER_LINE))
            .flex()
            .children(columns),
    )
}

/// Paints a caption button's glyph at its place left of the right edge of `bounds`.
fn paint_glyph(bounds: Bounds<Pixels>, glyph: &Glyph, window: &mut Window) {
    let (left, top) = glyph.at;
    let origin = point(bounds.right() - px(f32::from(left)), bounds.top() + px(f32::from(top)));
    for &(x, y, width) in glyph.runs {
        let at = origin + point(px(f32::from(x)), px(f32::from(y)));
        window.paint_quad(fill(Bounds::new(at, size(px(f32::from(width)), px(1.0))), rgb(CAPTION_BUTTON)));
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use margrete_model::{Chart, LongAttr, Note, NoteKind, Tick};

    use super::{Panes, Reload, UmiguriPane};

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
    fn umiguri_defaults_to_50_50_split() {
        let panes = Panes::default();
        assert!(!panes.umiguri_custom_size);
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
        assert_eq!(
            resolve_jacket_path(None, "/abs/jacket.jpg"),
            Some(PathBuf::from("/abs/jacket.jpg"))
        );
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
