//! First-class Chart Browser workspace (`Ctrl+Shift+O` or toolbar button):
//!
//! - **CHUNITHM**: searchable catalog of every song & difficulty in the configured game directory
//!   (`A000` + `options/A*`), with difficulty/level/genre filters, jacket thumbnails, BGM preview,
//!   and one-click **Fork to WIP**.
//! - **WIP Charts**: persistent workspace for work-in-progress charts saved as `.mgxc` (or tracked
//!   in-place) with workflow status (`Draft`, `Charting`, `Playtest`, `Ready`), pinning, quick
//!   duplication, and one-click **Save Current as WIP**.
//! - **Favorites & Recent**: unified across both CHUNITHM game charts and Local/WIP charts.
//! - **Local Library**: multi-folder scanner with background header metadata extraction (`.mgxc`,
//!   `.c2s` + `Music.xml`, `.sus`, `.ugc`, `.mgcf`, `.usc`, `.scp`), format filters, sibling jacket
//!   discovery, and **Save Copy to WIP** / **Track in WIP** actions.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    App, ClickEvent, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, RenderImage, ScrollStrategy,
    Subscription, UniformListScrollHandle, WeakEntity, Window, div, img, prelude::*, px, rgb, svg, uniform_list,
};
use image::{Frame, RgbaImage, imageops::FilterType};
use margrete_audio::{Engine, Volumes};
use margrete_format::mgxc;
use margrete_model::{Chart, Difficulty};
use serde_json::{Value, json};
use umiguri::chunithm_fs::{ChunithmCatalog, FumenEntry, MusicEntry};

use super::Shell;
use super::panes::decode_jacket_texture;
use crate::design::{DialogSpec, TypeScale as _, size, ui};
use crate::i18n;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::select::Select;

const DIALOG_WIDTH: f32 = 1228.0;
const SIDEBAR_WIDTH: f32 = 204.0;
const INSPECTOR_WIDTH: f32 = 304.0;
const ROW_HEIGHT: f32 = 64.0;
const DIFF_PILL_W: f32 = 54.0;
const DIFF_PILL_H: f32 = 24.0;
const DIFF_PILL_GAP: f32 = 5.0;
const DIFF_GRID_W: f32 = DIFF_PILL_W * 5.0 + DIFF_PILL_GAP * 4.0;
const JACKET_DECODE_PX: u32 = 160;
const JACKET_ROW_PX: f32 = 42.0;
const JACKET_INSPECTOR_PX: f32 = 84.0;
const M3_PANEL_RADIUS: f32 = 22.0;
const M3_HERO_RADIUS: f32 = 18.0;
const M3_CARD_RADIUS: f32 = 16.0;
const M3_FAB_RADIUS: f32 = 16.0;
const M3_INNER_RADIUS: f32 = 12.0;
const JACKET_BATCH_SIZE: usize = 16;
const LOCAL_CHART_EXTS: &[&str] = &["mgxc", "c2s", "sus", "ugc", "usc", "scp", "mgcf"];
const JACKET_EXTS: &[&str] = &["dds", "png", "jpg", "jpeg", "webp"];
const MAX_LOCAL_RECENT: usize = 30;
const MAX_LOCAL_SCAN: usize = 5000;
const HEADER_READ_BYTES: usize = 8192;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserCollection {
    Catalog,
    Wip,
    Favorites,
    Local,
    Recent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceFilter {
    All,
    Chunithm,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct LevelBucket {
    major: u8,
    plus: bool,
}

impl LevelBucket {
    fn from_constant(constant: f64) -> Option<Self> {
        if !constant.is_finite() || constant <= 0.0 {
            return None;
        }
        #[expect(clippy::cast_possible_truncation, reason = "chart constants are small positive numbers (0..100)")]
        let scaled = (constant * 100.0).round() as i32;
        if scaled <= 0 {
            return None;
        }
        let major = u8::try_from(scaled / 100).ok()?;
        if major == 0 {
            return None;
        }
        let plus = (scaled % 100) >= 50;
        Some(Self { major, plus })
    }

    fn label(self) -> String {
        if self.plus {
            format!("{}+", self.major)
        } else {
            self.major.to_string()
        }
    }

    fn matches(self, constant: f64) -> bool {
        Self::from_constant(constant) == Some(self)
    }

    fn standard_levels() -> Vec<Self> {
        let mut out = Vec::with_capacity(24);
        for major in 1..=15 {
            out.push(Self { major, plus: false });
            if major >= 7 {
                out.push(Self { major, plus: true });
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    const fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Asc => "Asc",
            Self::Desc => "Desc",
        }
    }

    const fn icon(self) -> IconName {
        match self {
            Self::Asc => IconName::ChevronUp,
            Self::Desc => IconName::ChevronDown,
        }
    }

    fn apply(self, ord: std::cmp::Ordering) -> std::cmp::Ordering {
        match self {
            Self::Asc => ord,
            Self::Desc => ord.reverse(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CatalogSortField {
    Id,
    Title,
    Artist,
    Level,
    Genre,
    Recent,
}

impl CatalogSortField {
    const CATALOG_OPTIONS: [Self; 5] = [Self::Id, Self::Title, Self::Artist, Self::Level, Self::Genre];
    const RECENT_OPTIONS: [Self; 6] = [Self::Recent, Self::Id, Self::Title, Self::Artist, Self::Level, Self::Genre];

    const fn options(is_recent: bool) -> &'static [Self] {
        if is_recent { &Self::RECENT_OPTIONS } else { &Self::CATALOG_OPTIONS }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Id => "ID",
            Self::Title => "Title",
            Self::Artist => "Artist",
            Self::Level => "Level",
            Self::Genre => "Genre",
            Self::Recent => "Recent",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalSortField {
    Modified,
    Title,
    Artist,
    Designer,
    Level,
    Bpm,
    Format,
}

impl LocalSortField {
    const ALL: [Self; 7] = [
        Self::Modified,
        Self::Title,
        Self::Artist,
        Self::Designer,
        Self::Level,
        Self::Bpm,
        Self::Format,
    ];

    const fn label(self, is_wip: bool) -> &'static str {
        match self {
            Self::Modified => "Modified",
            Self::Title => "Title",
            Self::Artist => "Artist",
            Self::Designer => "Designer",
            Self::Level => "Level",
            Self::Bpm => "BPM",
            Self::Format if is_wip => "Status",
            Self::Format => "Format",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WipStatus {
    Draft,
    Charting,
    Playtest,
    Ready,
}

impl WipStatus {
    const ALL: [Self; 4] = [Self::Draft, Self::Charting, Self::Playtest, Self::Ready];

    const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Charting => "charting",
            Self::Playtest => "playtest",
            Self::Ready => "ready",
        }
    }

    fn from_str(s: &str) -> Self {
        match s {
            "charting" => Self::Charting,
            "playtest" => Self::Playtest,
            "ready" => Self::Ready,
            _ => Self::Draft,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Charting => "Charting",
            Self::Playtest => "Playtest",
            Self::Ready => "Ready",
        }
    }

    const fn color(self) -> u32 {
        match self {
            Self::Draft => 0x52_5866,
            Self::Charting => 0x25_63eb,
            Self::Playtest => 0xc4_6808,
            Self::Ready => 0x1c_8c46,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct WipChartEntry {
    path: String,
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket_path: Option<String>,
    status: WipStatus,
    source_song_id: Option<u32>,
    updated_unix: u64,
    pinned: bool,
}

#[derive(Debug, Clone, Default)]
struct ChartBrowserLibrary {
    local_dirs: Vec<String>,
    local_favorites: Vec<String>,
    local_recent: Vec<String>,
    wip_charts: Vec<WipChartEntry>,
    hide_worlds_end: bool,
}

impl ChartBrowserLibrary {
    fn storage_path() -> PathBuf {
        crate::settings::data_dir().join("chart_browser_library.json")
    }

    fn load_default(legacy_local_dir: &str) -> Self {
        let mut lib = Self::load_from(&Self::storage_path());
        if !legacy_local_dir.is_empty() && !lib.local_dirs.iter().any(|d| d == legacy_local_dir) {
            lib.local_dirs.push(legacy_local_dir.to_owned());
            let _ = lib.save_default();
        }
        lib
    }

    fn load_from(path: &Path) -> Self {
        let Ok(text) = fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(root) = serde_json::from_str::<Value>(&text) else {
            return Self::default();
        };
        let string_vec = |key: &str| -> Vec<String> {
            root.get(key)
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let wip_charts = root
            .get("wip_charts")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        let path = item.get("path")?.as_str()?.to_owned();
                        if path.is_empty() {
                            return None;
                        }
                        Some(WipChartEntry {
                            path,
                            title: item.get("title").and_then(Value::as_str).unwrap_or("Untitled").to_owned(),
                            artist: item.get("artist").and_then(Value::as_str).unwrap_or("").to_owned(),
                            designer: item.get("designer").and_then(Value::as_str).unwrap_or("").to_owned(),
                            difficulty: item.get("difficulty").and_then(Value::as_str).unwrap_or("MAS").to_owned(),
                            level: item.get("level").and_then(Value::as_str).unwrap_or("").to_owned(),
                            bpm: item.get("bpm").and_then(Value::as_f64).filter(|v| *v > 0.0),
                            jacket_path: item
                                .get("jacket_path")
                                .and_then(Value::as_str)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned),
                            status: WipStatus::from_str(item.get("status").and_then(Value::as_str).unwrap_or("draft")),
                            source_song_id: item
                                .get("source_song_id")
                                .and_then(Value::as_u64)
                                .and_then(|v| u32::try_from(v).ok()),
                            updated_unix: item.get("updated_unix").and_then(Value::as_u64).unwrap_or(0),
                            pinned: item.get("pinned").and_then(Value::as_bool).unwrap_or(false),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Self {
            local_dirs: string_vec("local_dirs"),
            local_favorites: string_vec("local_favorites"),
            local_recent: string_vec("local_recent"),
            wip_charts,
            hide_worlds_end: root.get("hide_worlds_end").and_then(Value::as_bool).unwrap_or(false),
        }
    }

    fn save_default(&self) -> std::io::Result<()> {
        self.save_to(&Self::storage_path())
    }

    fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let wips: Vec<Value> = self
            .wip_charts
            .iter()
            .map(|w| {
                json!({
                    "path": w.path,
                    "title": w.title,
                    "artist": w.artist,
                    "designer": w.designer,
                    "difficulty": w.difficulty,
                    "level": w.level,
                    "bpm": w.bpm,
                    "jacket_path": w.jacket_path,
                    "status": w.status.as_str(),
                    "source_song_id": w.source_song_id,
                    "updated_unix": w.updated_unix,
                    "pinned": w.pinned,
                })
            })
            .collect();
        let doc = json!({
            "version": 1,
            "local_dirs": self.local_dirs,
            "local_favorites": self.local_favorites,
            "local_recent": self.local_recent,
            "wip_charts": wips,
            "hide_worlds_end": self.hide_worlds_end,
        });
        let bytes = serde_json::to_vec_pretty(&doc).map_err(std::io::Error::other)?;
        super::replace_file(path, &bytes)
    }

    fn is_local_favorite(&self, path: &str) -> bool {
        self.local_favorites.iter().any(|p| p == path)
    }

    fn toggle_local_favorite(&mut self, path: &str) -> bool {
        if let Some(pos) = self.local_favorites.iter().position(|p| p == path) {
            self.local_favorites.remove(pos);
            false
        } else {
            self.local_favorites.insert(0, path.to_owned());
            true
        }
    }

    fn record_local_recent(&mut self, path: &str) {
        self.local_recent.retain(|p| p != path);
        self.local_recent.insert(0, path.to_owned());
        self.local_recent.truncate(MAX_LOCAL_RECENT);
    }

    fn upsert_wip(&mut self, entry: WipChartEntry) -> usize {
        if let Some(pos) = self.wip_charts.iter().position(|w| w.path == entry.path) {
            let existing = &mut self.wip_charts[pos];
            let keep_status = existing.status;
            let keep_pinned = existing.pinned;
            let keep_source = existing.source_song_id.or(entry.source_song_id);
            *existing = entry;
            existing.status = keep_status;
            existing.pinned = keep_pinned;
            existing.source_song_id = keep_source;
            return pos;
        }
        self.wip_charts.insert(0, entry);
        0
    }
}

#[derive(Debug, Clone)]
struct LocalChartEntry {
    path_str: String,
    root_dir: String,
    folder: String,
    file_name: String,
    ext: String,
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket_path: Option<PathBuf>,
    modified_unix: u64,
    file_size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ListRow {
    Chunithm(usize),
    Wip(usize),
    Local(usize),
    PathFallback(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SelectedItem {
    Chunithm(u32),
    Wip(String),
    Local(String),
}

pub(super) struct ChartBrowserDialog {
    shell: WeakEntity<Shell>,
    data_dir: String,
    current_chart_title: String,
    catalog: Option<Arc<ChunithmCatalog>>,
    genres: Vec<String>,
    levels: Vec<LevelBucket>,
    collection: BrowserCollection,
    source_filter: SourceFilter,
    catalog_sort: CatalogSortField,
    catalog_sort_dir: SortDirection,
    recent_sort: CatalogSortField,
    recent_sort_dir: SortDirection,
    local_sort: LocalSortField,
    local_sort_dir: SortDirection,
    diff_filter: Option<Difficulty>,
    hide_worlds_end: bool,
    level_filter: Option<LevelBucket>,
    genre_filter: Option<String>,
    wip_status_filter: Option<WipStatus>,
    wip_pinned_only: bool,
    local_folder_filter: Option<String>,
    local_format_filter: Option<String>,
    favorites: HashSet<u32>,
    recent: Vec<u32>,
    library: ChartBrowserLibrary,
    local_charts: Vec<LocalChartEntry>,
    local_by_path: HashMap<String, usize>,
    scanning_local: bool,
    scan_gen: u64,
    rows: Vec<ListRow>,
    selected: Option<SelectedItem>,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    jackets: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    loading_jackets: HashSet<PathBuf>,
    jacket_gen: u64,
    preview_song_id: Option<u32>,
    preview_loading_id: Option<u32>,
    preview_engine: Option<Engine>,
    status_notice: Option<String>,
    rng_state: u64,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl ChartBrowserDialog {
    #[expect(clippy::too_many_arguments, clippy::too_many_lines, reason = "dialog constructor initializes Shell state snapshots and filters")]
    fn new(
        shell: WeakEntity<Shell>,
        data_dir: String,
        current_chart_title: String,
        favorites: Vec<u32>,
        recent: Vec<u32>,
        legacy_local_dir: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let catalog = umiguri::chunithm_fs::catalog_for_dir(&data_dir);
        let genres = catalog.as_deref().map_or_else(Vec::new, |cat| {
            let mut set = BTreeSet::new();
            for m in &cat.music {
                if !m.genre.is_empty() {
                    set.insert(m.genre.clone());
                }
            }
            set.into_iter().collect()
        });
        let levels = catalog.as_deref().map_or_else(LevelBucket::standard_levels, |cat| {
            let mut set = BTreeSet::new();
            for m in &cat.music {
                for f in &m.fumens {
                    if f.difficulty != Difficulty::WorldsEnd
                        && let Some(lv) = LevelBucket::from_constant(f.chart_constant)
                    {
                        set.insert(lv);
                    }
                }
            }
            if set.is_empty() { LevelBucket::standard_levels() } else { set.into_iter().collect() }
        });
        let library = ChartBrowserLibrary::load_default(legacy_local_dir);
        let hide_worlds_end = library.hide_worlds_end;
        let initial_collection = if catalog.as_ref().is_some_and(|c| !c.music.is_empty()) {
            BrowserCollection::Catalog
        } else if !library.wip_charts.is_empty() {
            BrowserCollection::Wip
        } else if !library.local_dirs.is_empty() {
            BrowserCollection::Local
        } else {
            BrowserCollection::Catalog
        };
        let search = cx.new(|cx| {
            InputState::new(window, cx).placeholder(i18n::ui(
                "Search title, artist, designer, genre, or ID...",
                "曲名・アーティスト・譜面制作者・ジャンル・IDで検索...",
            ))
        });
        let search_sub = cx.subscribe(&search, |this, state, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.rebuild_rows(cx);
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let seed = now_unix()
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mut dialog = Self {
            shell,
            data_dir,
            current_chart_title,
            catalog,
            genres,
            levels,
            collection: initial_collection,
            source_filter: SourceFilter::All,
            catalog_sort: CatalogSortField::Id,
            catalog_sort_dir: SortDirection::Asc,
            recent_sort: CatalogSortField::Recent,
            recent_sort_dir: SortDirection::Asc,
            local_sort: LocalSortField::Modified,
            local_sort_dir: SortDirection::Desc,
            diff_filter: None,
            hide_worlds_end,
            level_filter: None,
            genre_filter: None,
            wip_status_filter: None,
            wip_pinned_only: false,
            local_folder_filter: None,
            local_format_filter: None,
            favorites: favorites.into_iter().collect(),
            recent,
            library,
            local_charts: Vec::new(),
            local_by_path: HashMap::new(),
            scanning_local: false,
            scan_gen: 0,
            rows: Vec::new(),
            selected: None,
            search,
            _search_sub: search_sub,
            query: String::new(),
            jackets: HashMap::new(),
            loading_jackets: HashSet::new(),
            jacket_gen: 0,
            preview_song_id: None,
            preview_loading_id: None,
            preview_engine: None,
            status_notice: None,
            rng_state: seed.max(1),
            scroll: UniformListScrollHandle::new(),
            focus,
        };
        dialog.rebuild_rows(cx);
        if !dialog.library.local_dirs.is_empty() {
            dialog.start_local_scan(cx);
        }
        dialog
    }

    fn persist_library(&self) {
        let _ = self.library.save_default();
    }

    fn start_local_scan(&mut self, cx: &mut Context<Self>) {
        let dirs = self.library.local_dirs.clone();
        self.scan_gen += 1;
        let scan_gen = self.scan_gen;
        if dirs.is_empty() {
            self.local_charts.clear();
            self.local_by_path.clear();
            self.scanning_local = false;
            self.rebuild_rows(cx);
            cx.notify();
            return;
        }
        self.scanning_local = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let scanned = cx.background_executor().spawn(async move { scan_local_folders(&dirs) }).await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_gen != scan_gen {
                    return;
                }
                this.local_by_path.clear();
                for (idx, entry) in scanned.iter().enumerate() {
                    this.local_by_path.insert(entry.path_str.clone(), idx);
                }
                this.local_charts = scanned;
                this.scanning_local = false;
                this.rebuild_rows(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn has_active_filters(&self) -> bool {
        !self.query.trim().is_empty()
            || self.diff_filter.is_some()
            || self.hide_worlds_end
            || self.level_filter.is_some()
            || self.genre_filter.is_some()
            || self.wip_status_filter.is_some()
            || self.wip_pinned_only
            || self.local_folder_filter.is_some()
            || self.local_format_filter.is_some()
            || self.source_filter != SourceFilter::All
    }

    fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query.clear();
        self.search.update(cx, |state, cx| state.set_value("", window, cx));
        self.diff_filter = None;
        if self.hide_worlds_end {
            self.hide_worlds_end = false;
            self.library.hide_worlds_end = false;
            self.persist_library();
        }
        self.level_filter = None;
        self.genre_filter = None;
        self.wip_status_filter = None;
        self.wip_pinned_only = false;
        self.local_folder_filter = None;
        self.local_format_filter = None;
        self.source_filter = SourceFilter::All;
        self.rebuild_rows(cx);
        cx.notify();
    }

    #[expect(clippy::too_many_lines, reason = "dispatches filtering and sorting across five collections")]
    fn rebuild_rows(&mut self, cx: &mut Context<Self>) {
        let mut rows = Vec::new();
        let q = self.query.trim().to_ascii_lowercase();

        match self.collection {
            BrowserCollection::Catalog => {
                if let Some(cat) = self.catalog.as_deref() {
                    let mut list = self.filtered_catalog_indices(&cat.music);
                    sort_catalog_indices(
                        &mut list,
                        &cat.music,
                        self.catalog_sort,
                        self.catalog_sort_dir,
                        self.diff_filter,
                        None,
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
            }
            BrowserCollection::Wip => {
                let mut indices: Vec<usize> = self
                    .library
                    .wip_charts
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| {
                        if let Some(st) = self.wip_status_filter
                            && w.status != st
                        {
                            return false;
                        }
                        if self.wip_pinned_only && !w.pinned {
                            return false;
                        }
                        if self.hide_worlds_end && is_worlds_end_diff_label(&w.difficulty) {
                            return false;
                        }
                        matches_wip_query(w, &q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                sort_wip_indices(&mut indices, &self.library.wip_charts, self.local_sort, self.local_sort_dir);
                rows.extend(indices.into_iter().map(ListRow::Wip));
            }
            BrowserCollection::Local => {
                let mut indices: Vec<usize> = self
                    .local_charts
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| {
                        if let Some(folder) = &self.local_folder_filter
                            && entry.root_dir != *folder
                        {
                            return false;
                        }
                        if let Some(fmt) = &self.local_format_filter
                            && entry.ext != *fmt
                        {
                            return false;
                        }
                        if self.hide_worlds_end && is_worlds_end_diff_label(&entry.difficulty) {
                            return false;
                        }
                        matches_local_query(entry, &q)
                    })
                    .map(|(i, _)| i)
                    .collect();
                sort_local_indices(&mut indices, &self.local_charts, self.local_sort, self.local_sort_dir);
                rows.extend(indices.into_iter().map(ListRow::Local));
            }
            BrowserCollection::Favorites => {
                if self.source_filter != SourceFilter::Local
                    && let Some(cat) = self.catalog.as_deref()
                {
                    let mut list = self.filtered_catalog_indices(&cat.music);
                    list.retain(|&idx| self.favorites.contains(&cat.music[idx].num_id));
                    sort_catalog_indices(
                        &mut list,
                        &cat.music,
                        self.catalog_sort,
                        self.catalog_sort_dir,
                        self.diff_filter,
                        None,
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
                if self.source_filter != SourceFilter::Chunithm {
                    for fav_path in &self.library.local_favorites {
                        if let Some(row) = self.resolve_path_row(fav_path, &q) {
                            rows.push(row);
                        }
                    }
                }
            }
            BrowserCollection::Recent => {
                if self.source_filter != SourceFilter::Local
                    && let Some(cat) = self.catalog.as_deref()
                {
                    let order: HashMap<u32, usize> =
                        self.recent.iter().enumerate().map(|(pos, &id)| (id, pos)).collect();
                    let mut list = self.filtered_catalog_indices(&cat.music);
                    list.retain(|&idx| order.contains_key(&cat.music[idx].num_id));
                    sort_catalog_indices(
                        &mut list,
                        &cat.music,
                        self.recent_sort,
                        self.recent_sort_dir,
                        self.diff_filter,
                        Some(&order),
                    );
                    rows.extend(list.into_iter().map(ListRow::Chunithm));
                }
                if self.source_filter != SourceFilter::Chunithm {
                    let mut local_rec: Vec<ListRow> = self
                        .library
                        .local_recent
                        .iter()
                        .filter_map(|rec_path| self.resolve_path_row(rec_path, &q))
                        .collect();
                    if self.recent_sort == CatalogSortField::Recent && self.recent_sort_dir == SortDirection::Desc {
                        local_rec.reverse();
                    }
                    rows.extend(local_rec);
                }
            }
        }

        self.rows = rows;
        if !self.selected_still_visible() {
            self.selected = self.rows.first().and_then(|row| self.selection_for_row(row));
        }
        self.queue_jackets_for_range(0..self.rows.len().min(24), cx);
    }

    fn filtered_catalog_indices(&self, music: &[MusicEntry]) -> Vec<usize> {
        let mut list = filter_catalog_songs(music, &self.query, self.diff_filter, self.hide_worlds_end);
        if let Some(level) = self.level_filter {
            list.retain(|&idx| {
                let song = &music[idx];
                if let Some(df) = self.diff_filter {
                    song.fumens
                        .iter()
                        .any(|f| f.difficulty == df && f.difficulty != Difficulty::WorldsEnd && level.matches(f.chart_constant))
                } else {
                    song.fumens
                        .iter()
                        .any(|f| f.difficulty != Difficulty::WorldsEnd && level.matches(f.chart_constant))
                }
            });
        }
        if let Some(genre) = &self.genre_filter {
            list.retain(|&idx| music[idx].genre == *genre);
        }
        list
    }

    fn resolve_path_row(&self, path: &str, query: &str) -> Option<ListRow> {
        if let Some(wip_idx) = self.library.wip_charts.iter().position(|w| w.path == path) {
            let w = &self.library.wip_charts[wip_idx];
            if self.hide_worlds_end && is_worlds_end_diff_label(&w.difficulty) {
                return None;
            }
            return matches_wip_query(w, query).then_some(ListRow::Wip(wip_idx));
        }
        if let Some(&local_idx) = self.local_by_path.get(path) {
            let l = &self.local_charts[local_idx];
            if self.hide_worlds_end && is_worlds_end_diff_label(&l.difficulty) {
                return None;
            }
            return matches_local_query(l, query).then_some(ListRow::Local(local_idx));
        }
        (query.is_empty() || path.to_ascii_lowercase().contains(query)).then(|| ListRow::PathFallback(path.to_owned()))
    }

    fn selection_for_row(&self, row: &ListRow) -> Option<SelectedItem> {
        match row {
            ListRow::Chunithm(idx) => self.catalog.as_ref()?.music.get(*idx).map(|m| SelectedItem::Chunithm(m.num_id)),
            ListRow::Wip(idx) => self.library.wip_charts.get(*idx).map(|w| SelectedItem::Wip(w.path.clone())),
            ListRow::Local(idx) => self.local_charts.get(*idx).map(|l| SelectedItem::Local(l.path_str.clone())),
            ListRow::PathFallback(path) => Some(SelectedItem::Local(path.clone())),
        }
    }

    fn selected_still_visible(&self) -> bool {
        let Some(sel) = &self.selected else {
            return false;
        };
        self.rows.iter().any(|row| self.selection_for_row(row).as_ref() == Some(sel))
    }

    fn selected_row_index(&self) -> Option<usize> {
        let sel = self.selected.as_ref()?;
        self.rows.iter().position(|row| self.selection_for_row(row).as_ref() == Some(sel))
    }

    fn jacket_path_for_row(&self, row: &ListRow) -> Option<PathBuf> {
        match row {
            ListRow::Chunithm(idx) => self.catalog.as_ref()?.music.get(*idx)?.jacket_path.clone(),
            ListRow::Wip(idx) => self
                .library
                .wip_charts
                .get(*idx)?
                .jacket_path
                .as_ref()
                .map(PathBuf::from),
            ListRow::Local(idx) => self.local_charts.get(*idx)?.jacket_path.clone(),
            ListRow::PathFallback(_) => None,
        }
    }

    fn queue_jackets_for_range(&mut self, range: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let end = range.end.min(self.rows.len());
        let start = range.start.min(end);
        let mut pending = Vec::new();
        for row in &self.rows[start..end] {
            if let Some(path) = self.jacket_path_for_row(row)
                && !self.jackets.contains_key(&path)
                && self.loading_jackets.insert(path.clone())
            {
                pending.push(path);
            }
        }
        if pending.is_empty() {
            return;
        }
        self.jacket_gen += 1;
        let load_gen = self.jacket_gen;
        cx.spawn(async move |this, cx| {
            let mut remaining = pending.into_iter();
            loop {
                let batch: Vec<PathBuf> = remaining.by_ref().take(JACKET_BATCH_SIZE).collect();
                if batch.is_empty() {
                    break;
                }
                let decoded = cx
                    .background_executor()
                    .spawn(async move {
                        batch
                            .into_iter()
                            .map(|path| {
                                let thumb = decode_jacket_thumb(&path);
                                (path, thumb)
                            })
                            .collect::<Vec<_>>()
                    })
                    .await;
                let mut should_stop = false;
                let updated = this.update(cx, |this, cx| {
                    for (path, thumb) in decoded {
                        this.loading_jackets.remove(&path);
                        this.jackets.insert(path, thumb);
                    }
                    if this.jacket_gen != load_gen {
                        should_stop = true;
                        for path in remaining.by_ref() {
                            this.loading_jackets.remove(&path);
                        }
                    }
                    cx.notify();
                });
                if updated.is_err() || should_stop {
                    break;
                }
            }
        })
        .detach();
    }

    fn stop_preview(&mut self) {
        if let Some(engine) = &mut self.preview_engine {
            engine.stop_music();
        }
        self.preview_song_id = None;
        self.preview_loading_id = None;
    }

    fn toggle_preview(&mut self, song_id: u32, cue_id: u32, cx: &mut Context<Self>) {
        if self.preview_song_id == Some(song_id) || self.preview_loading_id == Some(song_id) {
            self.stop_preview();
            cx.notify();
            return;
        }
        self.stop_preview();
        self.preview_loading_id = Some(song_id);
        let data_dir = self.data_dir.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let wav_path = cx
                .background_executor()
                .spawn(async move {
                    let roots = umiguri::chunithm_fs::resolve_chunithm_roots(Path::new(&data_dir))?;
                    let awb = umiguri::chunithm_fs::resolve_cue_awb(&roots, cue_id)?;
                    umiguri::chunithm_fs::decode_chunithm_bgm_to_wav(&awb, &bgm_cache_dir())
                })
                .await;
            this.update(cx, |this, cx| {
                if this.preview_loading_id != Some(song_id) {
                    return;
                }
                this.preview_loading_id = None;
                let Some(wav) = wav_path else {
                    cx.notify();
                    return;
                };
                let engine = this
                    .preview_engine
                    .get_or_insert_with(|| Engine::open(Volumes { music: 0.35, tap: 0.0, metronome: 0.0 }));
                if let Some(dur) = engine.load_music(Some(&wav)) {
                    let offset = if dur > 25.0 { (dur * 0.30).min(45.0) } else { 0.0 };
                    engine.prepare_music(offset, 1.0);
                    engine.play_music();
                    this.preview_song_id = Some(song_id);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn toggle_chunithm_favorite(&mut self, song_id: u32, window: &mut Window, cx: &mut Context<Self>) {
        if self.favorites.contains(&song_id) {
            self.favorites.remove(&song_id);
        } else {
            self.favorites.insert(song_id);
        }
        let shell = self.shell.clone();
        window.defer(cx, move |_, cx| {
            if let Some(shell) = shell.upgrade() {
                shell.update(cx, |shell, _| {
                    shell.settings.toggle_chart_browser_favorite(song_id);
                });
            }
        });
        if self.collection == BrowserCollection::Favorites {
            self.rebuild_rows(cx);
        }
        cx.notify();
    }

    fn toggle_local_favorite(&mut self, path: &str, cx: &mut Context<Self>) {
        self.library.toggle_local_favorite(path);
        self.persist_library();
        if self.collection == BrowserCollection::Favorites {
            self.rebuild_rows(cx);
        }
        cx.notify();
    }

    fn add_local_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions { files: false, directories: true, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        let shell = self.shell.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(dir) = paths.into_iter().next() else { return };
            let dir_str = dir.to_string_lossy().into_owned();
            this.update_in(cx, |this, window, cx| {
                if !this.library.local_dirs.iter().any(|d| d == &dir_str) {
                    this.library.local_dirs.push(dir_str.clone());
                    this.persist_library();
                }
                let dir_for_shell = dir_str.clone();
                let shell = shell.clone();
                window.defer(cx, move |_, cx| {
                    if let Some(shell) = shell.upgrade() {
                        shell.update(cx, |shell, _| {
                            shell.settings.chart_browser_local_dir = dir_for_shell;
                        });
                    }
                });
                this.local_folder_filter = Some(dir_str);
                this.collection = BrowserCollection::Local;
                this.start_local_scan(cx);
            })
            .ok();
        })
        .detach();
    }

    fn remove_local_dir(&mut self, dir: &str, cx: &mut Context<Self>) {
        self.library.local_dirs.retain(|d| d != dir);
        if self.local_folder_filter.as_deref() == Some(dir) {
            self.local_folder_filter = None;
        }
        self.persist_library();
        self.start_local_scan(cx);
    }

    fn set_wip_status(&mut self, path: &str, status: WipStatus, cx: &mut Context<Self>) {
        if let Some(wip) = self.library.wip_charts.iter_mut().find(|w| w.path == path) {
            wip.status = status;
            wip.updated_unix = now_unix();
            self.persist_library();
            self.rebuild_rows(cx);
            cx.notify();
        }
    }

    fn toggle_wip_pin(&mut self, path: &str, cx: &mut Context<Self>) {
        if let Some(wip) = self.library.wip_charts.iter_mut().find(|w| w.path == path) {
            wip.pinned = !wip.pinned;
            self.persist_library();
            self.rebuild_rows(cx);
            cx.notify();
        }
    }

    fn remove_wip(&mut self, path: &str, cx: &mut Context<Self>) {
        self.library.wip_charts.retain(|w| w.path != path);
        self.persist_library();
        self.status_notice = Some("Removed from WIP list (file kept on disk)".into());
        self.rebuild_rows(cx);
        cx.notify();
    }

    fn duplicate_wip(&mut self, path: &str, cx: &mut Context<Self>) {
        let Some(src) = self.library.wip_charts.iter().find(|w| w.path == path).cloned() else {
            return;
        };
        let src_path = PathBuf::from(&src.path);
        let Ok(bytes) = fs::read(&src_path) else {
            self.status_notice = Some("Could not read source WIP file".into());
            cx.notify();
            return;
        };
        let ext = src_path.extension().and_then(|e| e.to_str()).unwrap_or("mgxc");
        let dest = unique_wip_path(&format!("{} copy", src.title), ext);
        if let Err(err) = super::replace_file(&dest, &bytes) {
            self.status_notice = Some(format!("Duplicate failed: {err}"));
            cx.notify();
            return;
        }
        let dest_str = dest.to_string_lossy().into_owned();
        let copy = WipChartEntry {
            path: dest_str.clone(),
            title: format!("{} (Copy)", src.title),
            updated_unix: now_unix(),
            pinned: false,
            ..src
        };
        self.library.upsert_wip(copy);
        self.persist_library();
        self.selected = Some(SelectedItem::Wip(dest_str));
        self.status_notice = Some("Duplicated WIP chart".into());
        self.rebuild_rows(cx);
        cx.notify();
    }

    fn track_local_in_wip(&mut self, path: &str, cx: &mut Context<Self>) {
        let entry = if let Some(&idx) = self.local_by_path.get(path) {
            let l = &self.local_charts[idx];
            WipChartEntry {
                path: l.path_str.clone(),
                title: l.title.clone(),
                artist: l.artist.clone(),
                designer: l.designer.clone(),
                difficulty: l.difficulty.clone(),
                level: l.level.clone(),
                bpm: l.bpm,
                jacket_path: l.jacket_path.as_ref().map(|p| p.to_string_lossy().into_owned()),
                status: WipStatus::Charting,
                source_song_id: None,
                updated_unix: now_unix(),
                pinned: false,
            }
        } else {
            let p = Path::new(path);
            let title = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled").to_owned();
            WipChartEntry {
                path: path.to_owned(),
                title,
                artist: String::new(),
                designer: String::new(),
                difficulty: String::new(),
                level: String::new(),
                bpm: None,
                jacket_path: None,
                status: WipStatus::Charting,
                source_song_id: None,
                updated_unix: now_unix(),
                pinned: false,
            }
        };
        let wip_path = entry.path.clone();
        self.library.upsert_wip(entry);
        self.persist_library();
        self.collection = BrowserCollection::Wip;
        self.selected = Some(SelectedItem::Wip(wip_path));
        self.status_notice = Some("Added to WIP Charts".into());
        self.rebuild_rows(cx);
        cx.notify();
    }

    fn save_current_as_wip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.upgrade() else {
            return;
        };
        let result = shell.update(cx, |shell, _| shell.save_current_chart_to_wip());
        match result {
            Ok(entry) => {
                let path = entry.path.clone();
                self.library.upsert_wip(entry);
                self.persist_library();
                self.collection = BrowserCollection::Wip;
                self.selected = Some(SelectedItem::Wip(path));
                self.status_notice = Some("Saved current chart to WIP Charts".into());
                self.rebuild_rows(cx);
                cx.notify();
            }
            Err(err) => {
                self.status_notice = Some(err);
                cx.notify();
            }
        }
        let _ = window;
    }

    fn fork_chunithm_to_wip(&mut self, song: &MusicEntry, fumen: &FumenEntry, window: &mut Window, cx: &mut Context<Self>) {
        match load_chunithm_chart_entry(song, fumen, &self.data_dir) {
            Ok((chart, _)) => {
                let slug = format!("{}_{}", song.title, diff_short(fumen.difficulty));
                let dest = unique_wip_path(&slug, "mgxc");
                if let Err(err) = super::replace_file(&dest, &mgxc::write(&chart)) {
                    self.status_notice = Some(format!("Fork failed: {err}"));
                    cx.notify();
                    return;
                }
                let entry = wip_entry_from_chart(&chart, &dest, Some(song.num_id));
                self.library.upsert_wip(entry);
                self.library.record_local_recent(&dest.to_string_lossy());
                self.persist_library();
                self.open_local_chart(dest, window, cx);
            }
            Err(err) => {
                self.status_notice = Some(err);
                cx.notify();
            }
        }
    }

    fn copy_local_to_wip(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let src = PathBuf::from(path);
        match super::read_chart(&src) {
            Ok((mut chart, imported)) => {
                let _ = super::hydrate_chart_assets(&mut chart, &src, imported, &self.data_dir);
                let title = if chart.meta.title.trim().is_empty() {
                    src.file_stem().and_then(|s| s.to_str()).unwrap_or("chart").to_owned()
                } else {
                    chart.meta.title.clone()
                };
                let dest = unique_wip_path(&title, "mgxc");
                if let Err(err) = super::replace_file(&dest, &mgxc::write(&chart)) {
                    self.status_notice = Some(format!("Copy to WIP failed: {err}"));
                    cx.notify();
                    return;
                }
                let entry = wip_entry_from_chart(&chart, &dest, None);
                self.library.upsert_wip(entry);
                self.library.record_local_recent(&dest.to_string_lossy());
                self.persist_library();
                self.open_local_chart(dest, window, cx);
            }
            Err(err) => {
                self.status_notice = Some(format!("Cannot copy chart: {err}"));
                cx.notify();
            }
        }
    }

    fn pick_random(&mut self, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        self.rng_state = self
            .rng_state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let idx = usize::try_from((self.rng_state >> 33) % u64::try_from(self.rows.len()).unwrap_or(1)).unwrap_or(0);
        if let Some(row) = self.rows.get(idx) {
            self.selected = self.selection_for_row(row);
            self.scroll.scroll_to_item(idx, ScrollStrategy::Center);
            cx.notify();
        }
    }

    fn open_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sel) = self.selected.clone() else {
            return;
        };
        match sel {
            SelectedItem::Chunithm(song_id) => {
                if let Some(cat) = self.catalog.clone()
                    && let Some(song) = cat.music.iter().find(|m| m.num_id == song_id)
                {
                    let fumen = self
                        .diff_filter
                        .and_then(|df| song.fumens.iter().find(|f| f.difficulty == df))
                        .or_else(|| song.fumens.iter().find(|f| f.difficulty == Difficulty::Master))
                        .or_else(|| {
                            if self.hide_worlds_end {
                                song.fumens.iter().rfind(|f| f.difficulty != Difficulty::WorldsEnd)
                            } else {
                                song.fumens.last()
                            }
                        })
                        .or_else(|| song.fumens.last());
                    if let Some(fumen) = fumen {
                        self.open_fumen(song, fumen, window, cx);
                    }
                }
            }
            SelectedItem::Wip(path) | SelectedItem::Local(path) => {
                self.open_local_chart(PathBuf::from(path), window, cx);
            }
        }
    }

    fn open_local_chart(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_preview();
        let path_str = path.to_string_lossy().into_owned();
        self.library.record_local_recent(&path_str);
        if let Some(wip) = self.library.wip_charts.iter_mut().find(|w| w.path == path_str) {
            wip.updated_unix = now_unix();
        }
        self.persist_library();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, cx);
        window.defer(cx, move |window, cx| {
            if let Some(shell) = shell.upgrade() {
                shell.update(cx, |shell, cx| {
                    shell.open_local_chart_path(path, window, cx);
                });
            }
        });
    }

    fn open_fumen(&mut self, song: &MusicEntry, fumen: &FumenEntry, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_preview();
        let song_clone = song.clone();
        let fumen_clone = fumen.clone();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, cx);
        window.defer(cx, move |window, cx| {
            if let Some(shell) = shell.upgrade() {
                shell.update(cx, |shell, cx| {
                    shell.settings.add_chart_browser_recent(song_clone.num_id);
                    shell.open_chunithm_music_chart(&song_clone, &fumen_clone, window, cx);
                });
            }
        });
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_preview();
        crate::design::close_dialog(window, cx);
    }

    fn open_preferences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_preview();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, cx);
        window.defer(cx, move |window, cx| {
            if let Some(shell) = shell.upgrade() {
                shell.update(cx, |shell, cx| {
                    shell.open_preference_dialog(false, window, cx);
                });
            }
        });
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        let current = self.selected_row_index().unwrap_or(0);
        let len = self.rows.len();
        let next = if delta < 0 {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            (current + delta.unsigned_abs()).min(len - 1)
        };
        if let Some(row) = self.rows.get(next) {
            self.selected = self.selection_for_row(row);
            self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
            cx.notify();
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "escape" => {
                self.close(window, cx);
                cx.stop_propagation();
            }
            "down" => {
                self.move_selection(1, cx);
                cx.stop_propagation();
            }
            "up" => {
                self.move_selection(-1, cx);
                cx.stop_propagation();
            }
            "enter" => {
                self.open_selected(window, cx);
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    #[expect(clippy::too_many_lines, reason = "sidebar holds M3 Expressive FAB, pill navigation drawer, quick actions, and active chart card")]
    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let cat_count = self.catalog.as_ref().map_or(0, |c| c.music.len());
        let wip_count = self.library.wip_charts.len();
        let fav_count = self.favorites.len() + self.library.local_favorites.len();
        let local_count = self.local_charts.len();
        let recent_count = self.recent.len() + self.library.local_recent.len();
        let random_disabled = self.rows.is_empty();

        let nav_items = [
            (BrowserCollection::Catalog, IconName::Music, i18n::ui("CHUNITHM", "CHUNITHM"), cat_count),
            (BrowserCollection::Wip, IconName::Pencil, i18n::ui("WIP Charts", "制作中 (WIP)"), wip_count),
            (BrowserCollection::Favorites, IconName::Bookmark, i18n::ui("Favorites", "お気に入り"), fav_count),
            (BrowserCollection::Local, IconName::FolderOpen, i18n::ui("Local Library", "ローカル"), local_count),
            (BrowserCollection::Recent, IconName::RotateCw, i18n::ui("Recent", "最近開いた譜面"), recent_count),
        ];

        div()
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .min_h_0()
            .p(px(12.0))
            .gap(px(14.0))
            .rounded(px(M3_PANEL_RADIUS))
            .bg(palette.raised)
            .border_1()
            .border_color(palette.border)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    // M3 Expressive Extended FAB at top of Navigation Drawer
                    .child(
                        div()
                            .id("cb-save-wip")
                            .h(px(44.0))
                            .w_full()
                            .mb(px(8.0))
                            .px(px(16.0))
                            .rounded(px(M3_FAB_RADIUS))
                            .bg(palette.accent)
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.accent_hover))
                            .active(|s| s.bg(palette.accent_pressed))
                            .on_click(cx.listener(|this, _, window, cx| this.save_current_as_wip(window, cx)))
                            .child(
                                svg()
                                    .path(IconName::Save.path())
                                    .size(px(size::ICON))
                                    .flex_none()
                                    .text_color(palette.on_accent),
                            )
                            .child(
                                div()
                                    .type_body()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(palette.on_accent)
                                    .truncate()
                                    .child(i18n::ui("Save as WIP", "WIP保存")),
                            ),
                    )
                    .child(
                        div()
                            .px(px(12.0))
                            .pb(px(4.0))
                            .type_caption()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(palette.text_muted)
                            .child(i18n::ui("COLLECTIONS", "コレクション")),
                    )
                    .children(nav_items.into_iter().enumerate().map(|(idx, (col, icon, label, count))| {
                        let active = self.collection == col;
                        let active_bg = palette.accent_container;
                        let active_hover = m3_tonal_hover(palette.accent_container);
                        let active_badge_bg = palette.interactive;
                        div()
                            .id(("cb-nav", idx))
                            .h(px(38.0))
                            .px(px(12.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .bg(if active { active_bg } else { gpui::transparent_black() })
                            .hover(move |s| if active { s.bg(active_hover) } else { s.bg(palette.hover) })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.collection = col;
                                this.status_notice = None;
                                this.rebuild_rows(cx);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .min_w_0()
                                    .child(
                                        svg()
                                            .path(icon.path())
                                            .size(px(size::ICON))
                                            .flex_none()
                                            .text_color(if active { palette.text } else { palette.text_secondary }),
                                    )
                                    .child(
                                        div()
                                            .type_meta()
                                            .font_weight(if active {
                                                gpui::FontWeight::SEMIBOLD
                                            } else {
                                                gpui::FontWeight::MEDIUM
                                            })
                                            .text_color(if active { palette.text } else { palette.text_secondary })
                                            .truncate()
                                            .child(label),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded_full()
                                    .bg(if active { active_badge_bg } else { gpui::transparent_black() })
                                    .type_caption()
                                    .font_weight(if active {
                                        gpui::FontWeight::SEMIBOLD
                                    } else {
                                        gpui::FontWeight::MEDIUM
                                    })
                                    .tabular()
                                    .text_color(if active { palette.text } else { palette.text_muted })
                                    .child(count.to_string()),
                            )
                    }))
                    .child(div().my(px(8.0)).h(px(1.0)).w_full().bg(palette.border))
                    .child(
                        div()
                            .px(px(12.0))
                            .pb(px(4.0))
                            .type_caption()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(palette.text_muted)
                            .child(i18n::ui("QUICK ACTIONS", "クイック操作")),
                    )
                    .child(
                        div()
                            .id("cb-random")
                            .h(px(36.0))
                            .w_full()
                            .px(px(14.0))
                            .rounded_full()
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .when(random_disabled, |d| d.opacity(0.45))
                            .when(!random_disabled, |d| {
                                d.cursor_pointer()
                                    .hover(|s| s.bg(palette.hover).border_color(palette.border_strong))
                                    .active(|s| s.bg(palette.pressed))
                                    .on_click(cx.listener(|this, _, _, cx| this.pick_random(cx)))
                            })
                            .child(
                                svg()
                                    .path(IconName::Sparkles.path())
                                    .size(px(size::ICON_SM))
                                    .flex_none()
                                    .text_color(palette.accent_hover),
                            )
                            .child(
                                div()
                                    .type_meta()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(palette.text)
                                    .truncate()
                                    .child(i18n::ui("Random Chart", "ランダム選択")),
                            ),
                    )
                    .child(
                        div()
                            .id("cb-prefs-side")
                            .h(px(34.0))
                            .w_full()
                            .px(px(14.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .hover(|s| s.bg(palette.hover))
                            .active(|s| s.bg(palette.pressed))
                            .on_click(cx.listener(|this, _, window, cx| this.open_preferences(window, cx)))
                            .child(
                                svg()
                                    .path(IconName::Settings.path())
                                    .size(px(size::ICON_SM))
                                    .flex_none()
                                    .text_color(palette.text_secondary),
                            )
                            .child(
                                div()
                                    .type_meta()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(palette.text_secondary)
                                    .truncate()
                                    .child(i18n::ui("Game Folder...", "データフォルダ設定...")),
                            ),
                    ),
            )
            .child(
                div()
                    .p(px(12.0))
                    .rounded(px(M3_CARD_RADIUS))
                    .bg(palette.interactive)
                    .border_1()
                    .border_color(palette.border)
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(div().size(px(7.0)).rounded_full().flex_none().bg(palette.accent_hover))
                            .child(
                                div()
                                    .type_caption()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(palette.text_muted)
                                    .child(i18n::ui("ACTIVE EDITOR", "編集中の譜面")),
                            ),
                    )
                    .child(
                        div()
                            .type_meta()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(palette.text)
                            .truncate()
                            .child(self.current_chart_title.clone()),
                    ),
            )
    }

    #[expect(clippy::too_many_lines, reason = "renders M3 Expressive pill filter chip bar for all five collections")]
    fn render_filters(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let show_catalog_filters = matches!(self.collection, BrowserCollection::Catalog)
            || (matches!(self.collection, BrowserCollection::Favorites | BrowserCollection::Recent)
                && self.source_filter != SourceFilter::Local);
        let entity = cx.entity().downgrade();
        let has_filters = self.has_active_filters();

        let mut bar = div().w_full().min_w_0().flex().items_center().flex_wrap().gap(px(6.0));

        if matches!(self.collection, BrowserCollection::Favorites | BrowserCollection::Recent) {
            let sources = [
                (SourceFilter::All, "All Sources"),
                (SourceFilter::Chunithm, "CHUNITHM"),
                (SourceFilter::Local, "Local & WIP"),
            ];
            let labels: Vec<gpui::SharedString> = sources.iter().map(|(_, l)| (*l).into()).collect();
            let current = sources
                .iter()
                .find(|(s, _)| *s == self.source_filter)
                .map_or("All Sources", |(_, l)| *l);
            let value_short = match self.source_filter {
                SourceFilter::All => "All",
                SourceFilter::Chunithm => "CHUNITHM",
                SourceFilter::Local => "Local & WIP",
            };
            let entity = entity.clone();
            bar = bar.child(
                Select::dropdown("cb-dd-source", labels, current, move |idx, _, cx| {
                    if let Some((src, _)) = sources.get(idx).copied()
                        && let Some(this) = entity.upgrade()
                    {
                        this.update(cx, |this, cx| {
                            this.source_filter = src;
                            this.rebuild_rows(cx);
                            cx.notify();
                        });
                    }
                })
                .expressive_chip("Source", value_short, self.source_filter != SourceFilter::All)
                .menu_min_w(px(156.0)),
            );
        }

        if show_catalog_filters {
            let diffs: [(Option<Difficulty>, &str, &str, Option<u32>); 7] = [
                (None, "All Difficulties", "All", None),
                (Some(Difficulty::Basic), "Basic (BAS)", "BAS", Some(diff_badge_color(Difficulty::Basic))),
                (Some(Difficulty::Advanced), "Advanced (ADV)", "ADV", Some(diff_badge_color(Difficulty::Advanced))),
                (Some(Difficulty::Expert), "Expert (EXP)", "EXP", Some(diff_badge_color(Difficulty::Expert))),
                (Some(Difficulty::Master), "Master (MAS)", "MAS", Some(diff_badge_color(Difficulty::Master))),
                (Some(Difficulty::Ultima), "Ultima (ULT)", "ULT", Some(diff_accent_color(Difficulty::Ultima))),
                (
                    Some(Difficulty::WorldsEnd),
                    "World's End (WE)",
                    "WE",
                    Some(diff_badge_color(Difficulty::WorldsEnd)),
                ),
            ];
            let diff_labels: Vec<gpui::SharedString> = diffs.iter().map(|(_, full, _, _)| (*full).into()).collect();
            let diff_rows: Vec<gpui::AnyElement> = diffs
                .iter()
                .map(|(_, full, _, tint)| dropdown_dot_row(full, *tint))
                .collect();
            let current_diff = diffs
                .iter()
                .find(|(d, _, _, _)| *d == self.diff_filter)
                .map_or(("All Difficulties", "All"), |(_, full, short, _)| (*full, *short));
            let e_diff = entity.clone();
            bar = bar.child(
                Select::dropdown("cb-dd-diff", diff_labels, current_diff.0, move |idx, _, cx| {
                    if let Some((diff, _, _, _)) = diffs.get(idx).copied()
                        && let Some(this) = e_diff.upgrade()
                    {
                        this.update(cx, |this, cx| {
                            this.diff_filter = diff;
                            if diff == Some(Difficulty::WorldsEnd) && this.hide_worlds_end {
                                this.hide_worlds_end = false;
                                this.library.hide_worlds_end = false;
                                this.persist_library();
                            }
                            this.rebuild_rows(cx);
                            cx.notify();
                        });
                    }
                })
                .with_rows(diff_rows)
                .expressive_chip("Difficulty", current_diff.1, self.diff_filter.is_some())
                .menu_min_w(px(184.0)),
            );

            let level_opts: Vec<Option<LevelBucket>> =
                std::iter::once(None).chain(self.levels.iter().copied().map(Some)).collect();
            let level_labels: Vec<gpui::SharedString> = level_opts
                .iter()
                .map(|lv| lv.map_or_else(|| "All Levels".to_owned(), LevelBucket::label).into())
                .collect();
            let current_level_full = self.level_filter.map_or_else(|| "All Levels".to_owned(), LevelBucket::label);
            let current_level_short = self.level_filter.map_or_else(|| "All".to_owned(), LevelBucket::label);
            let e_lvl = entity.clone();
            bar = bar.child(
                Select::dropdown("cb-dd-level", level_labels, &current_level_full, move |idx, _, cx| {
                    if let Some(&choice) = level_opts.get(idx)
                        && let Some(this) = e_lvl.upgrade()
                    {
                        this.update(cx, |this, cx| {
                            this.level_filter = choice;
                            this.rebuild_rows(cx);
                            cx.notify();
                        });
                    }
                })
                .expressive_chip("Level", current_level_short, self.level_filter.is_some())
                .menu_min_w(px(132.0))
                .menu_max_h(px(320.0)),
            );

            if self.collection == BrowserCollection::Catalog && !self.genres.is_empty() {
                let genre_opts: Vec<Option<String>> =
                    std::iter::once(None).chain(self.genres.iter().cloned().map(Some)).collect();
                let genre_labels: Vec<gpui::SharedString> = genre_opts
                    .iter()
                    .map(|g| g.clone().unwrap_or_else(|| "All Genres".into()).into())
                    .collect();
                let current_genre_full = self.genre_filter.as_deref().unwrap_or("All Genres");
                let current_genre_short = self.genre_filter.as_deref().unwrap_or("All");
                let e_genre = entity.clone();
                bar = bar.child(
                    Select::dropdown("cb-dd-genre", genre_labels, current_genre_full, move |idx, _, cx| {
                        if let Some(choice) = genre_opts.get(idx).cloned()
                            && let Some(this) = e_genre.upgrade()
                        {
                            this.update(cx, |this, cx| {
                                this.genre_filter = choice;
                                this.rebuild_rows(cx);
                                cx.notify();
                            });
                        }
                    })
                    .expressive_chip("Genre", current_genre_short, self.genre_filter.is_some())
                    .menu_min_w(px(192.0)),
                );
            }
        }

        if self.collection == BrowserCollection::Wip {
            let statuses: [(Option<WipStatus>, &str, Option<u32>); 5] = [
                (None, "All Status", None),
                (Some(WipStatus::Draft), "Draft", Some(WipStatus::Draft.color())),
                (Some(WipStatus::Charting), "Charting", Some(WipStatus::Charting.color())),
                (Some(WipStatus::Playtest), "Playtest", Some(WipStatus::Playtest.color())),
                (Some(WipStatus::Ready), "Ready", Some(WipStatus::Ready.color())),
            ];
            let status_labels: Vec<gpui::SharedString> = statuses.iter().map(|(_, l, _)| (*l).into()).collect();
            let status_rows: Vec<gpui::AnyElement> =
                statuses.iter().map(|(_, l, tint)| dropdown_dot_row(l, *tint)).collect();
            let current_st_full = self.wip_status_filter.map_or("All Status", WipStatus::label);
            let current_st_short = self.wip_status_filter.map_or("All", WipStatus::label);
            let e_st = entity.clone();
            bar = bar
                .child(
                    Select::dropdown("cb-dd-wip-st", status_labels, current_st_full, move |idx, _, cx| {
                        if let Some((st, _, _)) = statuses.get(idx).copied()
                            && let Some(this) = e_st.upgrade()
                        {
                            this.update(cx, |this, cx| {
                                this.wip_status_filter = st;
                                this.rebuild_rows(cx);
                                cx.notify();
                            });
                        }
                    })
                    .with_rows(status_rows)
                    .expressive_chip("Status", current_st_short, self.wip_status_filter.is_some())
                    .menu_min_w(px(156.0)),
                )
                .child(
                    m3_filter_chip("cb-wip-pin", "Pinned Only", self.wip_pinned_only, None).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.wip_pinned_only = !this.wip_pinned_only;
                            this.rebuild_rows(cx);
                            cx.notify();
                        },
                    )),
                );
        }

        if self.collection == BrowserCollection::Local {
            let folder_opts: Vec<Option<String>> =
                std::iter::once(None).chain(self.library.local_dirs.iter().cloned().map(Some)).collect();
            let folder_labels: Vec<gpui::SharedString> = folder_opts
                .iter()
                .map(|dir| {
                    dir.as_deref()
                        .map_or_else(
                            || "All Folders".to_owned(),
                            |d| {
                                Path::new(d)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(d)
                                    .to_owned()
                            },
                        )
                        .into()
                })
                .collect();
            let current_folder_full = self.local_folder_filter.as_deref().map_or("All Folders", |d| {
                Path::new(d).file_name().and_then(|s| s.to_str()).unwrap_or(d)
            });
            let current_folder_short = self.local_folder_filter.as_deref().map_or("All", |d| {
                Path::new(d).file_name().and_then(|s| s.to_str()).unwrap_or(d)
            });
            let e_dir = entity.clone();

            let format_opts: Vec<Option<String>> =
                std::iter::once(None).chain(LOCAL_CHART_EXTS.iter().map(|&e| Some(e.to_owned()))).collect();
            let format_labels: Vec<gpui::SharedString> = format_opts
                .iter()
                .map(|ext| {
                    ext.as_deref()
                        .map_or_else(|| "All Formats".to_owned(), str::to_ascii_uppercase)
                        .into()
                })
                .collect();
            let current_fmt_full = self
                .local_format_filter
                .as_deref()
                .map_or_else(|| "All Formats".to_owned(), str::to_ascii_uppercase);
            let current_fmt_short = self
                .local_format_filter
                .as_deref()
                .map_or_else(|| "All".to_owned(), str::to_ascii_uppercase);
            let e_fmt = entity.clone();
            let selected_folder_to_remove = self.local_folder_filter.clone();
            let rescan_disabled = self.library.local_dirs.is_empty() || self.scanning_local;

            bar = bar
                .child(
                    m3_action_chip("cb-add-dir", IconName::Plus, Some(i18n::ui("Add Folder", "フォルダ追加")), false)
                        .on_click(cx.listener(|this, _, window, cx| this.add_local_dir(window, cx))),
                )
                .child(
                    m3_action_chip("cb-rescan", IconName::RotateCw, None, rescan_disabled)
                        .tooltip(|_, cx| crate::chrome::hint("Rescan local folders", cx))
                        .when(!rescan_disabled, |d| {
                            d.on_click(cx.listener(|this, _, _, cx| this.start_local_scan(cx)))
                        }),
                )
                .when(!self.library.local_dirs.is_empty(), |d| {
                    d.child(
                        Select::dropdown("cb-dd-folder", folder_labels, current_folder_full, move |idx, _, cx| {
                            if let Some(choice) = folder_opts.get(idx).cloned()
                                && let Some(this) = e_dir.upgrade()
                            {
                                this.update(cx, |this, cx| {
                                    this.local_folder_filter = choice;
                                    this.rebuild_rows(cx);
                                    cx.notify();
                                });
                            }
                        })
                        .expressive_chip("Folder", current_folder_short, self.local_folder_filter.is_some())
                        .menu_min_w(px(192.0)),
                    )
                })
                .when_some(selected_folder_to_remove, |d, dir_remove| {
                    d.child(
                        m3_action_chip("cb-rm-dir", IconName::Trash, None, false)
                            .tooltip(|_, cx| crate::chrome::hint("Remove selected folder from Local Library", cx))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_local_dir(&dir_remove, cx);
                            })),
                    )
                })
                .child(
                    Select::dropdown("cb-dd-format", format_labels, &current_fmt_full, move |idx, _, cx| {
                        if let Some(choice) = format_opts.get(idx).cloned()
                            && let Some(this) = e_fmt.upgrade()
                        {
                            this.update(cx, |this, cx| {
                                this.local_format_filter = choice;
                                this.rebuild_rows(cx);
                                cx.notify();
                            });
                        }
                    })
                    .expressive_chip("Format", current_fmt_short, self.local_format_filter.is_some())
                    .menu_min_w(px(148.0)),
                );
        }

        bar = bar.child(
            m3_filter_chip(
                "cb-hide-we",
                i18n::ui("Hide World's End", "WORLD'S END非表示"),
                self.hide_worlds_end,
                Some(diff_badge_color(Difficulty::WorldsEnd)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.hide_worlds_end = !this.hide_worlds_end;
                if this.hide_worlds_end && this.diff_filter == Some(Difficulty::WorldsEnd) {
                    this.diff_filter = None;
                }
                this.library.hide_worlds_end = this.hide_worlds_end;
                this.persist_library();
                this.rebuild_rows(cx);
                cx.notify();
            })),
        );

        if has_filters {
            bar = bar.child(div().flex_1()).child(
                div()
                    .id("cb-reset-filters")
                    .h(px(30.0))
                    .px(px(12.0))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .cursor_pointer()
                    .type_caption()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text_secondary)
                    .hover(|s| s.bg(palette.hover).text_color(palette.text))
                    .on_click(cx.listener(|this, _, window, cx| this.clear_filters(window, cx)))
                    .child(svg().path(IconName::X.path()).size(px(12.0)).text_color(palette.text_muted))
                    .child("Reset"),
            );
        }

        bar
    }

    #[expect(clippy::too_many_lines, reason = "virtualized list renders M3 Expressive inset cards for CHUNITHM, WIP, and Local charts")]
    fn render_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let count = self.rows.len();

        if count == 0 {
            let (msg, cta): (&str, Option<(&str, BrowserCollection)>) = match self.collection {
                BrowserCollection::Catalog if self.catalog.as_ref().is_none_or(|c| c.music.is_empty()) => (
                    i18n::ui(
                        "Set your CHUNITHM game data directory in Preferences to browse all game songs.",
                        "環境設定でCHUNITHMデータフォルダを設定すると、全譜面を閲覧できます。",
                    ),
                    Some((i18n::ui("Open Preferences...", "環境設定を開く..."), BrowserCollection::Catalog)),
                ),
                BrowserCollection::Wip if self.library.wip_charts.is_empty() => (
                    i18n::ui(
                        "No WIP charts yet. Save your active chart as WIP, or fork any CHUNITHM/Local chart from the inspector.",
                        "WIP譜面はまだありません。編集中の譜面を保存するか、既存の譜面をWIPに複製してください。",
                    ),
                    Some((i18n::ui("Save Current as WIP", "現在の譜面をWIP保存"), BrowserCollection::Wip)),
                ),
                BrowserCollection::Local if self.library.local_dirs.is_empty() => (
                    i18n::ui(
                        "Add one or more folders to browse .mgxc, .c2s, .sus, .ugc, .usc, .scp, and .mgcf charts.",
                        "ローカル譜面フォルダを追加して .mgxc/.c2s/.sus/.ugc/.usc/.scp/.mgcf を閲覧できます。",
                    ),
                    Some((i18n::ui("Add Folder...", "フォルダを追加..."), BrowserCollection::Local)),
                ),
                BrowserCollection::Local if self.scanning_local => (
                    i18n::ui("Scanning local folders and reading chart headers...", "ローカルフォルダをスキャン中..."),
                    None,
                ),
                _ => (
                    i18n::ui("No charts match the current filters.", "条件に一致する譜面がありません。"),
                    None,
                ),
            };
            return div()
                .flex_1()
                .min_h_0()
                .w_full()
                .rounded(px(M3_PANEL_RADIUS))
                .bg(palette.raised)
                .border_1()
                .border_color(palette.border)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .p(px(28.0))
                .gap(px(14.0))
                .child(div().type_body().text_color(palette.text_secondary).child(msg))
                .when_some(cta, |d, (label, kind)| {
                    d.child(
                        m3_filled_pill_btn("cb-empty-cta", None, label, px(38.0))
                            .px(px(20.0))
                            .on_click(cx.listener(move |this, _, window, cx| match kind {
                                BrowserCollection::Catalog => this.open_preferences(window, cx),
                                BrowserCollection::Wip => this.save_current_as_wip(window, cx),
                                BrowserCollection::Local => this.add_local_dir(window, cx),
                                _ => {}
                            })),
                    )
                })
                .into_any_element();
        }

        let list = uniform_list(
            "chart-browser-unified-list",
            count,
            cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                this.queue_jackets_for_range(range.clone(), cx);
                let palette = ui();
                let sel_bg = palette.accent_container;
                let sel_hover_bg = m3_tonal_hover(palette.accent_container);
                let sel_indicator = gpui::Hsla { a: 0.85, ..palette.text };
                range
                    .map(|row_idx| {
                        let row = this.rows[row_idx].clone();
                        let is_selected = this.selection_for_row(&row) == this.selected;
                        let card_bg = if is_selected { sel_bg } else { gpui::transparent_black() };

                        match row {
                            ListRow::Chunithm(song_idx) => {
                                let Some(cat) = this.catalog.as_ref() else {
                                    return div().h(px(ROW_HEIGHT)).into_any_element();
                                };
                                let song = cat.music[song_idx].clone();
                                let song_id = song.num_id;
                                let cue_id = song.cue_id;
                                let is_fav = this.favorites.contains(&song_id);
                                let is_playing = this.preview_song_id == Some(song_id);
                                let is_loading_audio = this.preview_loading_id == Some(song_id);
                                let jacket = song
                                    .jacket_path
                                    .as_ref()
                                    .and_then(|p| this.jackets.get(p))
                                    .and_then(Option::as_ref)
                                    .cloned();

                                // Align standard difficulties into 5 fixed columns (`BAS`, `ADV`, `EXP`, `MAS`, `ULT`)
                                // so pills line up vertically across every row; World's End sits cleanly right-aligned.
                                let is_we_only = song
                                    .fumens
                                    .iter()
                                    .all(|f| f.difficulty == Difficulty::WorldsEnd);
                                let diff_row = if is_we_only {
                                    let pills: Vec<_> = song
                                        .fumens
                                        .iter()
                                        .enumerate()
                                        .map(|(fi, fumen)| {
                                            let s = song.clone();
                                            let f = fumen.clone();
                                            let label = if song.we_tag.is_empty() {
                                                format!("WE ★{}", fumen.level_text)
                                            } else {
                                                format!("WE {} ★{}", song.we_tag, fumen.level_text)
                                            };
                                            diff_pill_button(("cb-fumen", row_idx * 16 + fi), fumen.difficulty, label, None)
                                                .px(px(10.0))
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.open_fumen(&s, &f, window, cx);
                                                }))
                                        })
                                        .collect();
                                    div()
                                        .flex_none()
                                        .w(px(DIFF_GRID_W))
                                        .flex()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(DIFF_PILL_GAP))
                                        .children(pills)
                                } else {
                                    let slots = [
                                        Difficulty::Basic,
                                        Difficulty::Advanced,
                                        Difficulty::Expert,
                                        Difficulty::Master,
                                        Difficulty::Ultima,
                                    ];
                                    let cells: Vec<gpui::AnyElement> = slots
                                        .into_iter()
                                        .enumerate()
                                        .map(|(slot_idx, target)| {
                                            if let Some(fumen) = song.fumens.iter().find(|f| f.difficulty == target) {
                                                let s = song.clone();
                                                let f = fumen.clone();
                                                let label = format!("{} {}", diff_short(fumen.difficulty), fumen.level_text);
                                                diff_pill_button(
                                                    ("cb-fumen", row_idx * 16 + slot_idx),
                                                    fumen.difficulty,
                                                    label,
                                                    Some(DIFF_PILL_W),
                                                )
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.open_fumen(&s, &f, window, cx);
                                                }))
                                                .into_any_element()
                                            } else {
                                                div().flex_none().w(px(DIFF_PILL_W)).h(px(DIFF_PILL_H)).into_any_element()
                                            }
                                        })
                                        .collect();
                                    div()
                                        .flex_none()
                                        .w(px(DIFF_GRID_W))
                                        .flex()
                                        .items_center()
                                        .gap(px(DIFF_PILL_GAP))
                                        .children(cells)
                                };

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .px(px(6.0))
                                    .py(px(3.0))
                                    .child(
                                        div()
                                            .id(("cb-row", row_idx))
                                            .relative()
                                            .size_full()
                                            .pl(px(14.0))
                                            .pr(px(10.0))
                                            .rounded(px(M3_CARD_RADIUS))
                                            .bg(card_bg)
                                            .flex()
                                            .items_center()
                                            .gap(px(10.0))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(sel_hover_bg)
                                                } else {
                                                    s.bg(palette.hover)
                                                }
                                            })
                                            .when(is_selected, |d| {
                                                d.child(
                                                    div()
                                                        .absolute()
                                                        .left(px(4.0))
                                                        .top(px(15.0))
                                                        .bottom(px(15.0))
                                                        .w(px(3.5))
                                                        .rounded_full()
                                                        .bg(sel_indicator),
                                                )
                                            })
                                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                                this.selected = Some(SelectedItem::Chunithm(song_id));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            }))
                                            .child(favorite_star(("cb-fav", row_idx), is_fav).on_click(cx.listener(
                                                move |this, _, window, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_chunithm_favorite(song_id, window, cx);
                                                },
                                            )))
                                            .child(
                                                div()
                                                    .id(("cb-prev", row_idx))
                                                    .flex_none()
                                                    .w(px(30.0))
                                                    .h(px(30.0))
                                                    .rounded_full()
                                                    .border_1()
                                                    .border_color(if is_playing {
                                                        palette.accent_hover
                                                    } else {
                                                        palette.border
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .bg(if is_playing { palette.accent } else { palette.interactive })
                                                    .type_caption()
                                                    .text_color(if is_playing {
                                                        palette.on_accent
                                                    } else {
                                                        palette.text_secondary
                                                    })
                                                    .hover(|s| {
                                                        if is_playing {
                                                            s.bg(palette.accent_hover)
                                                        } else {
                                                            s.bg(palette.focus).text_color(palette.text)
                                                        }
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.toggle_preview(song_id, cue_id, cx);
                                                    }))
                                                    .child(if is_playing {
                                                        "■"
                                                    } else if is_loading_audio {
                                                        "…"
                                                    } else {
                                                        "▶"
                                                    }),
                                            )
                                            .child(row_thumb(jacket, "CHU", 0x25_63eb))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(song.title),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_caption()
                                                            .text_color(palette.text_secondary)
                                                            .truncate()
                                                            .child(format!("{} · {} · #{:04}", song.artist, song.genre, song.num_id)),
                                                    ),
                                            )
                                            .child(diff_row),
                                    )
                                    .into_any_element()
                            }
                            ListRow::Wip(wip_idx) => {
                                let wip = this.library.wip_charts[wip_idx].clone();
                                let path_sel = wip.path.clone();
                                let path_fav = wip.path.clone();
                                let is_fav = this.library.is_local_favorite(&wip.path);
                                let jacket = wip
                                    .jacket_path
                                    .as_deref()
                                    .and_then(|p| this.jackets.get(Path::new(p)))
                                    .and_then(Option::as_ref)
                                    .cloned();
                                let subtitle = format_wip_subtitle(&wip);

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .px(px(6.0))
                                    .py(px(3.0))
                                    .child(
                                        div()
                                            .id(("cb-row", row_idx))
                                            .relative()
                                            .size_full()
                                            .pl(px(14.0))
                                            .pr(px(10.0))
                                            .rounded(px(M3_CARD_RADIUS))
                                            .bg(card_bg)
                                            .flex()
                                            .items_center()
                                            .gap(px(10.0))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(sel_hover_bg)
                                                } else {
                                                    s.bg(palette.hover)
                                                }
                                            })
                                            .when(is_selected, |d| {
                                                d.child(
                                                    div()
                                                        .absolute()
                                                        .left(px(4.0))
                                                        .top(px(15.0))
                                                        .bottom(px(15.0))
                                                        .w(px(3.5))
                                                        .rounded_full()
                                                        .bg(sel_indicator),
                                                )
                                            })
                                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                                this.selected = Some(SelectedItem::Wip(path_sel.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            }))
                                            .child(favorite_star(("cb-fav", row_idx), is_fav).on_click(cx.listener(
                                                move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_local_favorite(&path_fav, cx);
                                                },
                                            )))
                                            .child(row_thumb(jacket, "WIP", wip.status.color()))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(6.0))
                                                            .when(wip.pinned, |d| {
                                                                d.child(
                                                                    div()
                                                                        .px(px(7.0))
                                                                        .py(px(1.0))
                                                                        .rounded_full()
                                                                        .bg(palette.accent)
                                                                        .type_caption()
                                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                        .text_color(palette.on_accent)
                                                                        .child("PIN"),
                                                                )
                                                            })
                                                            .child(
                                                                div()
                                                                    .type_body()
                                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                    .text_color(palette.text)
                                                                    .truncate()
                                                                    .child(wip.title),
                                                            ),
                                                    )
                                                    .child(div().type_caption().text_color(palette.text_secondary).truncate().child(subtitle)),
                                            )
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .when(!wip.level.is_empty(), |d| {
                                                        d.child(
                                                            div()
                                                                .h(px(DIFF_PILL_H))
                                                                .px(px(9.0))
                                                                .rounded_full()
                                                                .bg(palette.interactive)
                                                                .border_1()
                                                                .border_color(palette.border)
                                                                .flex()
                                                                .items_center()
                                                                .type_caption()
                                                                .tabular()
                                                                .text_color(palette.text)
                                                                .child(format!("{} {}", wip.difficulty, wip.level).trim().to_owned()),
                                                        )
                                                    })
                                                    .child(
                                                        div()
                                                            .h(px(DIFF_PILL_H))
                                                            .px(px(10.0))
                                                            .rounded_full()
                                                            .bg(rgb(wip.status.color()))
                                                            .flex()
                                                            .items_center()
                                                            .type_caption()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(rgb(0xff_ffff))
                                                            .child(wip.status.label()),
                                                    ),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            ListRow::Local(local_idx) => {
                                let entry = this.local_charts[local_idx].clone();
                                let path_sel = entry.path_str.clone();
                                let path_fav = entry.path_str.clone();
                                let is_fav = this.library.is_local_favorite(&entry.path_str);
                                let jacket = entry
                                    .jacket_path
                                    .as_ref()
                                    .and_then(|p| this.jackets.get(p))
                                    .and_then(Option::as_ref)
                                    .cloned();
                                let ext_upper = entry.ext.to_ascii_uppercase();
                                let subtitle = format_local_subtitle(&entry);

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .px(px(6.0))
                                    .py(px(3.0))
                                    .child(
                                        div()
                                            .id(("cb-row", row_idx))
                                            .relative()
                                            .size_full()
                                            .pl(px(14.0))
                                            .pr(px(10.0))
                                            .rounded(px(M3_CARD_RADIUS))
                                            .bg(card_bg)
                                            .flex()
                                            .items_center()
                                            .gap(px(10.0))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(sel_hover_bg)
                                                } else {
                                                    s.bg(palette.hover)
                                                }
                                            })
                                            .when(is_selected, |d| {
                                                d.child(
                                                    div()
                                                        .absolute()
                                                        .left(px(4.0))
                                                        .top(px(15.0))
                                                        .bottom(px(15.0))
                                                        .w(px(3.5))
                                                        .rounded_full()
                                                        .bg(sel_indicator),
                                                )
                                            })
                                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                                this.selected = Some(SelectedItem::Local(path_sel.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            }))
                                            .child(favorite_star(("cb-fav", row_idx), is_fav).on_click(cx.listener(
                                                move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_local_favorite(&path_fav, cx);
                                                },
                                            )))
                                            .child(row_thumb(jacket, &ext_upper, ext_badge_color(&entry.ext)))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(entry.title),
                                                    )
                                                    .child(div().type_caption().text_color(palette.text_secondary).truncate().child(subtitle)),
                                            )
                                            .child(
                                                div()
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .when(!entry.level.is_empty(), |d| {
                                                        d.child(
                                                            div()
                                                                .h(px(DIFF_PILL_H))
                                                                .px(px(9.0))
                                                                .rounded_full()
                                                                .bg(palette.interactive)
                                                                .border_1()
                                                                .border_color(palette.border)
                                                                .flex()
                                                                .items_center()
                                                                .type_caption()
                                                                .tabular()
                                                                .text_color(palette.text)
                                                                .child(format!("{} {}", entry.difficulty, entry.level).trim().to_owned()),
                                                        )
                                                    })
                                                    .child(
                                                        div()
                                                            .h(px(DIFF_PILL_H))
                                                            .px(px(10.0))
                                                            .rounded_full()
                                                            .bg(rgb(ext_badge_color(&entry.ext)))
                                                            .flex()
                                                            .items_center()
                                                            .type_caption()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(rgb(0xff_ffff))
                                                            .child(ext_upper),
                                                    ),
                                            ),
                                    )
                                    .into_any_element()
                            }
                            ListRow::PathFallback(path) => {
                                let p = Path::new(&path);
                                let name = p.file_stem().and_then(|s| s.to_str()).unwrap_or(&path).to_owned();
                                let ext = p
                                    .extension()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("file")
                                    .to_ascii_lowercase();
                                let path_sel = path.clone();
                                let path_fav = path.clone();
                                let is_fav = this.library.is_local_favorite(&path);

                                div()
                                    .w_full()
                                    .h(px(ROW_HEIGHT))
                                    .px(px(6.0))
                                    .py(px(3.0))
                                    .child(
                                        div()
                                            .id(("cb-row", row_idx))
                                            .relative()
                                            .size_full()
                                            .pl(px(14.0))
                                            .pr(px(10.0))
                                            .rounded(px(M3_CARD_RADIUS))
                                            .bg(card_bg)
                                            .flex()
                                            .items_center()
                                            .gap(px(10.0))
                                            .cursor_pointer()
                                            .hover(move |s| {
                                                if is_selected {
                                                    s.bg(sel_hover_bg)
                                                } else {
                                                    s.bg(palette.hover)
                                                }
                                            })
                                            .when(is_selected, |d| {
                                                d.child(
                                                    div()
                                                        .absolute()
                                                        .left(px(4.0))
                                                        .top(px(15.0))
                                                        .bottom(px(15.0))
                                                        .w(px(3.5))
                                                        .rounded_full()
                                                        .bg(sel_indicator),
                                                )
                                            })
                                            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                                                this.selected = Some(SelectedItem::Local(path_sel.clone()));
                                                if ev.click_count() >= 2 {
                                                    this.open_selected(window, cx);
                                                } else {
                                                    cx.notify();
                                                }
                                            }))
                                            .child(favorite_star(("cb-fav", row_idx), is_fav).on_click(cx.listener(
                                                move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_local_favorite(&path_fav, cx);
                                                },
                                            )))
                                            .child(row_thumb(None, &ext.to_ascii_uppercase(), ext_badge_color(&ext)))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .type_body()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .truncate()
                                                            .child(name),
                                                    )
                                                    .child(div().type_caption().text_color(palette.text_secondary).truncate().child(path)),
                                            ),
                                    )
                                    .into_any_element()
                            }
                        }
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full();

        let base_scroll = self.scroll.0.borrow().base_handle.clone();
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .py(px(4.0))
            .rounded(px(M3_PANEL_RADIUS))
            .bg(palette.raised)
            .border_1()
            .border_color(palette.border)
            .overflow_hidden()
            .flex()
            .flex_row()
            .child(div().flex_1().min_w_0().h_full().overflow_hidden().child(list))
            .child(crate::scroll_frame::VerticalScrollbar::new("cb-list-scrollbar", base_scroll))
            .into_any_element()
    }

    #[expect(clippy::too_many_lines, reason = "inspector shows M3 Expressive hero card and actions for CHUNITHM, WIP, or Local selection")]
    fn render_inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let container = div()
            .id("cb-inspector")
            .w(px(INSPECTOR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(14.0))
            .gap(px(12.0))
            .rounded(px(M3_PANEL_RADIUS))
            .bg(palette.raised)
            .border_1()
            .border_color(palette.border);

        match &self.selected {
            Some(SelectedItem::Chunithm(song_id)) => {
                let Some(song) = self
                    .catalog
                    .as_ref()
                    .and_then(|c| c.music.iter().find(|m| m.num_id == *song_id))
                    .cloned()
                else {
                    return self.render_empty_inspector(container);
                };
                let is_fav = self.favorites.contains(&song.num_id);
                let is_playing = self.preview_song_id == Some(song.num_id);
                let is_loading_audio = self.preview_loading_id == Some(song.num_id);
                let jacket = song
                    .jacket_path
                    .as_ref()
                    .and_then(|p| this_jacket(&self.jackets, p));
                let folder = song.fumens.first().and_then(|f| f.c2s_path.parent()).map(Path::to_path_buf);

                let fumen_cards = song
                    .fumens
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !self.hide_worlds_end || f.difficulty != Difficulty::WorldsEnd)
                    .map(|(fi, fumen)| {
                    let s_open = song.clone();
                    let f_open = fumen.clone();
                    let s_fork = song.clone();
                    let f_fork = fumen.clone();
                    let color = rgb(diff_accent_color(fumen.difficulty));
                    let diff_title = if fumen.difficulty == Difficulty::WorldsEnd {
                        if song.we_tag.is_empty() {
                            format!("WORLD'S END ★{}", fumen.level_text)
                        } else {
                            format!("WORLD'S END ★{} {}", fumen.level_text, song.we_tag)
                        }
                    } else {
                        format!("{} {}", diff_full(fumen.difficulty), fumen.level_text)
                    };
                    let cc_label = if fumen.chart_constant > 0.0 {
                        format!("Const {:.1}", fumen.chart_constant)
                    } else {
                        fumen
                            .c2s_path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("")
                            .to_owned()
                    };

                    div()
                        .id(("cb-insp-diff", fi))
                        .flex_none()
                        .w_full()
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(M3_CARD_RADIUS))
                        .bg(palette.interactive)
                        .border_1()
                        .border_color(palette.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(palette.hover).border_color(palette.border_strong))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_fumen(&s_open, &f_open, window, cx);
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .child(div().flex_none().w(px(5.0)).h(px(34.0)).rounded_full().bg(color))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .type_meta()
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(palette.text)
                                                .truncate()
                                                .child(diff_title),
                                        )
                                        .child(
                                            div()
                                                .type_caption()
                                                .tabular()
                                                .text_color(palette.text_secondary)
                                                .truncate()
                                                .child(cc_label),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(("cb-fork-wip", fi))
                                .flex_none()
                                .h(px(28.0))
                                .px(px(11.0))
                                .rounded_full()
                                .bg(palette.focus)
                                .border_1()
                                .border_color(palette.border_strong)
                                .flex()
                                .items_center()
                                .justify_center()
                                .gap(px(5.0))
                                .cursor_pointer()
                                .hover(move |s| s.bg(m3_tonal_hover(palette.focus)))
                                .active(|s| s.bg(palette.pressed))
                                .tooltip(|_, cx| {
                                    crate::chrome::hint("Fork this chart into WIP Charts as editable .mgxc", cx)
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.fork_chunithm_to_wip(&s_fork, &f_fork, window, cx);
                                }))
                                .child(
                                    svg()
                                        .path(IconName::Copy.path())
                                        .size(px(12.0))
                                        .flex_none()
                                        .text_color(palette.text),
                                )
                                .child(
                                    div()
                                        .type_caption()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(palette.text)
                                        .whitespace_nowrap()
                                        .child("WIP"),
                                ),
                        )
                });

                let sid = song.num_id;
                let cid = song.cue_id;
                let bgm_label = if is_playing {
                    "Stop BGM"
                } else if is_loading_audio {
                    "Loading..."
                } else {
                    "Preview BGM"
                };

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_HERO_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(inspector_cover(jacket, "CHU", 0x25_63eb))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .type_section()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .truncate()
                                            .child(song.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .type_meta()
                                            .text_color(palette.text_secondary)
                                            .truncate()
                                            .child(song.artist.clone()),
                                    )
                                    .child(
                                        div()
                                            .pt(px(2.0))
                                            .flex()
                                            .items_center()
                                            .flex_wrap()
                                            .gap(px(5.0))
                                            .when(!song.genre.is_empty(), |d| d.child(meta_chip(song.genre.clone())))
                                            .child(meta_chip(format!("#{:04}", song.num_id))),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                m3_tonal_pill_btn("cb-insp-bgm", Some(IconName::Play), bgm_label, is_playing, px(38.0))
                                    .flex_1()
                                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_preview(sid, cid, cx))),
                            )
                            .child(
                                m3_fav_circle_btn("cb-insp-fav", is_fav, px(38.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Toggle Favorite", cx))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.toggle_chunithm_favorite(sid, window, cx);
                                    })),
                            )
                            .when_some(folder, |d, dir| {
                                d.child(
                                    m3_icon_circle_btn("cb-insp-dir", IconName::ExternalLink, px(38.0))
                                        .tooltip(|_, cx| crate::chrome::hint("Reveal folder", cx))
                                        .on_click(move |_, _, _| reveal_in_file_manager(&dir)),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .px(px(4.0))
                            .pt(px(2.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .type_caption()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(palette.text_muted)
                                    .whitespace_nowrap()
                                    .child(i18n::ui("DIFFICULTIES", "難易度")),
                            )
                            .child(
                                div()
                                    .type_caption()
                                    .text_color(palette.text_muted)
                                    .whitespace_nowrap()
                                    .child(i18n::ui("Click to open", "クリックで開く")),
                            ),
                    )
                    .child(div().flex_none().w_full().flex().flex_col().gap(px(8.0)).children(fumen_cards))
            }
            Some(SelectedItem::Wip(path)) => {
                let Some(wip) = self.library.wip_charts.iter().find(|w| w.path == *path).cloned() else {
                    return self.render_empty_inspector(container);
                };
                let is_fav = self.library.is_local_favorite(&wip.path);
                let jacket = wip
                    .jacket_path
                    .as_deref()
                    .and_then(|p| self.jackets.get(Path::new(p)))
                    .and_then(Option::as_ref)
                    .cloned();
                let open_path = PathBuf::from(&wip.path);
                let reveal_path = open_path.clone();
                let p_fav = wip.path.clone();
                let p_pin = wip.path.clone();
                let p_dup = wip.path.clone();
                let p_rm = wip.path.clone();

                let status_count = WipStatus::ALL.len();
                let status_btns = WipStatus::ALL.into_iter().enumerate().map(|(i, st)| {
                    let active = wip.status == st;
                    let p_st = wip.path.clone();
                    let seg = div()
                        .id(("cb-insp-st", i))
                        .flex_1()
                        .h(px(32.0))
                        .border_1()
                        .border_color(if active { rgb(st.color()).into() } else { palette.border })
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .bg(if active { rgb(st.color()).into() } else { palette.interactive })
                        .type_caption()
                        .font_weight(if active { gpui::FontWeight::SEMIBOLD } else { gpui::FontWeight::MEDIUM })
                        .text_color(if active { rgb(0xff_ffff).into() } else { palette.text_secondary })
                        .hover(|s| if active { s } else { s.bg(palette.hover).text_color(palette.text) })
                        .on_click(cx.listener(move |this, _, _, cx| this.set_wip_status(&p_st, st, cx)))
                        .child(st.label());
                    if i == 0 {
                        seg.rounded_l_full().rounded_r(px(6.0))
                    } else if i + 1 == status_count {
                        seg.rounded_l(px(6.0)).rounded_r_full()
                    } else {
                        seg.rounded(px(6.0))
                    }
                });

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_HERO_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(inspector_cover(jacket, wip.status.label(), wip.status.color()))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .type_section()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .truncate()
                                            .child(wip.title.clone()),
                                    )
                                    .when(!wip.artist.is_empty(), |d| {
                                        d.child(div().type_meta().text_color(palette.text_secondary).truncate().child(wip.artist.clone()))
                                    })
                                    .child(
                                        div()
                                            .pt(px(2.0))
                                            .flex()
                                            .items_center()
                                            .flex_wrap()
                                            .gap(px(5.0))
                                            .when(!wip.level.is_empty(), |d| {
                                                d.child(meta_chip(format!("{} {}", wip.difficulty, wip.level).trim().to_owned()))
                                            })
                                            .when_some(wip.bpm, |d, bpm| d.child(meta_chip(format!("{bpm:.0} BPM"))))
                                            .child(meta_chip(format_relative_time(wip.updated_unix))),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .px(px(4.0))
                                    .type_caption()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(palette.text_muted)
                                    .child("STATUS"),
                            )
                            .child(div().flex().items_center().gap(px(2.0)).children(status_btns)),
                    )
                    .child(
                        m3_filled_pill_btn(
                            "cb-wip-open",
                            Some(IconName::Play),
                            i18n::ui("Open in Editor", "エディタで開く"),
                            px(40.0),
                        )
                        .w_full()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_local_chart(open_path.clone(), window, cx);
                        })),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                m3_tonal_pill_btn(
                                    "cb-wip-pin-btn",
                                    None,
                                    if wip.pinned { "Pinned" } else { "Pin" },
                                    wip.pinned,
                                    px(36.0),
                                )
                                .flex_1()
                                .on_click(cx.listener(move |this, _, _, cx| this.toggle_wip_pin(&p_pin, cx))),
                            )
                            .child(
                                m3_fav_circle_btn("cb-wip-fav-btn", is_fav, px(36.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Toggle Favorite", cx))
                                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_local_favorite(&p_fav, cx))),
                            )
                            .child(
                                m3_icon_circle_btn("cb-wip-dup", IconName::Copy, px(36.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Duplicate WIP chart", cx))
                                    .on_click(cx.listener(move |this, _, _, cx| this.duplicate_wip(&p_dup, cx))),
                            )
                            .child(
                                m3_icon_circle_btn("cb-wip-rev", IconName::ExternalLink, px(36.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Reveal file", cx))
                                    .on_click(move |_, _, _| reveal_in_file_manager(&reveal_path)),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_CARD_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .when(!wip.designer.is_empty(), |d| d.child(kv_row("Designer", &wip.designer)))
                            .when_some(wip.source_song_id, |d, id| d.child(kv_row("Forked from", &format!("CHUNITHM #{id:04}"))))
                            .child(kv_row(
                                "File",
                                Path::new(&wip.path)
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or(&wip.path),
                            )),
                    )
                    .child(
                        div()
                            .id("cb-wip-remove")
                            .flex_none()
                            .w_full()
                            .h(px(34.0))
                            .px(px(14.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(6.0))
                            .cursor_pointer()
                            .type_meta()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(palette.text_secondary)
                            .hover(|s| s.bg(palette.hover).text_color(palette.text))
                            .on_click(cx.listener(move |this, _, _, cx| this.remove_wip(&p_rm, cx)))
                            .child(
                                svg()
                                    .path(IconName::Trash.path())
                                    .size(px(size::ICON_SM))
                                    .flex_none()
                                    .text_color(palette.text_secondary),
                            )
                            .child(i18n::ui("Remove from WIP List", "WIPリストから外す")),
                    )
            }
            Some(SelectedItem::Local(path)) => {
                let path_str = path.clone();
                let local = self.local_by_path.get(&path_str).and_then(|&i| self.local_charts.get(i)).cloned();
                let is_fav = self.library.is_local_favorite(&path_str);
                let is_wip = self.library.wip_charts.iter().any(|w| w.path == path_str);
                let open_path = PathBuf::from(&path_str);
                let reveal_path = open_path.clone();

                let (title, artist, designer, ext, diff, level, bpm, folder, modified, size_bytes, jacket) =
                    if let Some(l) = local {
                        let j = l
                            .jacket_path
                            .as_ref()
                            .and_then(|p| self.jackets.get(p))
                            .and_then(Option::as_ref)
                            .cloned();
                        (
                            l.title,
                            l.artist,
                            l.designer,
                            l.ext,
                            l.difficulty,
                            l.level,
                            l.bpm,
                            l.folder,
                            l.modified_unix,
                            l.file_size,
                            j,
                        )
                    } else {
                        let p = Path::new(&path_str);
                        (
                            p.file_stem().and_then(|s| s.to_str()).unwrap_or("Chart").to_owned(),
                            String::new(),
                            String::new(),
                            p.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase(),
                            String::new(),
                            String::new(),
                            None,
                            p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default(),
                            0,
                            0,
                            None,
                        )
                    };

                let p_fav = path_str.clone();
                let p_copy = path_str.clone();
                let p_track = path_str.clone();

                container
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_HERO_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(inspector_cover(jacket, &ext.to_ascii_uppercase(), ext_badge_color(&ext)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .type_section()
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(palette.text)
                                            .truncate()
                                            .child(title),
                                    )
                                    .when(!artist.is_empty(), |d| {
                                        d.child(div().type_meta().text_color(palette.text_secondary).truncate().child(artist))
                                    })
                                    .child(
                                        div()
                                            .pt(px(2.0))
                                            .flex()
                                            .items_center()
                                            .flex_wrap()
                                            .gap(px(5.0))
                                            .child(meta_chip(ext.to_ascii_uppercase()))
                                            .when(!level.is_empty(), |d| {
                                                d.child(meta_chip(format!("{diff} {level}").trim().to_owned()))
                                            })
                                            .when_some(bpm, |d, b| d.child(meta_chip(format!("{b:.0} BPM")))),
                                    ),
                            ),
                    )
                    .child(
                        m3_filled_pill_btn(
                            "cb-loc-open",
                            Some(IconName::Play),
                            i18n::ui("Open in Editor", "エディタで開く"),
                            px(40.0),
                        )
                        .w_full()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_local_chart(open_path.clone(), window, cx);
                        })),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                m3_tonal_pill_btn(
                                    "cb-loc-copy-wip",
                                    Some(IconName::Copy),
                                    i18n::ui("Copy to WIP", "WIPに複製"),
                                    false,
                                    px(36.0),
                                )
                                .flex_1()
                                .tooltip(|_, cx| {
                                    crate::chrome::hint("Save a fresh editable .mgxc copy in WIP Charts", cx)
                                })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.copy_local_to_wip(&p_copy, window, cx);
                                })),
                            )
                            .child(
                                m3_fav_circle_btn("cb-loc-fav", is_fav, px(36.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Toggle Favorite", cx))
                                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_local_favorite(&p_fav, cx))),
                            )
                            .child(
                                m3_icon_circle_btn("cb-loc-rev", IconName::ExternalLink, px(36.0))
                                    .tooltip(|_, cx| crate::chrome::hint("Reveal file", cx))
                                    .on_click(move |_, _, _| reveal_in_file_manager(&reveal_path)),
                            ),
                    )
                    .when(!is_wip, |d| {
                        d.child(
                            m3_tonal_pill_btn(
                                "cb-loc-track-wip",
                                Some(IconName::Pencil),
                                i18n::ui("Track in WIP Charts", "このままWIPに登録"),
                                false,
                                px(34.0),
                            )
                            .w_full()
                            .on_click(cx.listener(move |this, _, _, cx| this.track_local_in_wip(&p_track, cx))),
                        )
                    })
                    .child(
                        div()
                            .flex_none()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_CARD_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .when(!designer.is_empty(), |d| d.child(kv_row("Designer", &designer)))
                            .when(!folder.is_empty(), |d| d.child(kv_row("Folder", &folder)))
                            .when(size_bytes > 0, |d| d.child(kv_row("Size", &format_size(size_bytes))))
                            .when(modified > 0, |d| d.child(kv_row("Modified", &format_relative_time(modified)))),
                    )
            }
            None => self.render_empty_inspector(container),
        }
    }

    fn render_empty_inspector(&self, container: gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> {
        let palette = ui();
        let cat_count = self.catalog.as_ref().map_or(0, |c| c.music.len());
        let fav_count = self.favorites.len() + self.library.local_favorites.len();
        container
            .justify_between()
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .px(px(2.0))
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .type_section()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(palette.text)
                                    .child(i18n::ui("Chart Workspace", "譜面ワークスペース")),
                            )
                            .child(
                                div()
                                    .type_meta()
                                    .text_color(palette.text_secondary)
                                    .child(i18n::ui(
                                        "Select any chart to inspect its details, preview BGM, or fork it into WIP Charts.",
                                        "譜面を選択すると詳細・BGM試聴・WIP複製が表示されます。",
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(px(12.0))
                            .rounded(px(M3_CARD_RADIUS))
                            .bg(palette.interactive)
                            .border_1()
                            .border_color(palette.border)
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(kv_row("CHUNITHM Songs", &cat_count.to_string()))
                            .child(kv_row("WIP Charts", &self.library.wip_charts.len().to_string()))
                            .child(kv_row("Favorites", &fav_count.to_string()))
                            .child(kv_row("Local Charts", &self.local_charts.len().to_string())),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .p(px(12.0))
                    .rounded(px(M3_CARD_RADIUS))
                    .bg(palette.interactive)
                    .border_1()
                    .border_color(palette.border)
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .type_caption()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(palette.text_muted)
                            .child("SHORTCUTS"),
                    )
                    .child(shortcut_row("↑ / ↓", "Move selection"))
                    .child(shortcut_row("Enter", "Open selected"))
                    .child(shortcut_row("Ctrl+Shift+O", "Toggle browser")),
            )
    }
}

impl Focusable for ChartBrowserDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ChartBrowserDialog {
    #[expect(clippy::too_many_lines, reason = "top-level M3 Expressive 3-pane workspace modal with pill search bar and connected sort group")]
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let matched = self.rows.len();
        let is_wip = self.collection == BrowserCollection::Wip;
        let use_local_sort = matches!(self.collection, BrowserCollection::Local | BrowserCollection::Wip);
        let is_recent = self.collection == BrowserCollection::Recent;
        let sort_dir = if use_local_sort {
            self.local_sort_dir
        } else if is_recent {
            self.recent_sort_dir
        } else {
            self.catalog_sort_dir
        };
        let entity = cx.entity().downgrade();
        let sort_dropdown = if use_local_sort {
            let labels: Vec<gpui::SharedString> = LocalSortField::ALL.iter().map(|f| f.label(is_wip).into()).collect();
            let current = self.local_sort.label(is_wip);
            let e_sort = entity.clone();
            Select::dropdown("cb-dd-sort-local", labels, current, move |idx, _, cx| {
                if let Some(&field) = LocalSortField::ALL.get(idx)
                    && let Some(this) = e_sort.upgrade()
                {
                    this.update(cx, |this, cx| {
                        this.local_sort = field;
                        this.rebuild_rows(cx);
                        cx.notify();
                    });
                }
            })
            .connected_left("Sort", current)
            .menu_min_w(px(148.0))
        } else {
            let opts = CatalogSortField::options(is_recent);
            let active_field = if is_recent { self.recent_sort } else { self.catalog_sort };
            let labels: Vec<gpui::SharedString> = opts.iter().map(|f| f.label().into()).collect();
            let current = active_field.label();
            let e_sort = entity.clone();
            Select::dropdown(
                if is_recent { "cb-dd-sort-recent" } else { "cb-dd-sort-cat" },
                labels,
                current,
                move |idx, _, cx| {
                    if let Some(&field) = opts.get(idx)
                        && let Some(this) = e_sort.upgrade()
                    {
                        this.update(cx, |this, cx| {
                            if is_recent {
                                this.recent_sort = field;
                            } else {
                                this.catalog_sort = field;
                            }
                            this.rebuild_rows(cx);
                            cx.notify();
                        });
                    }
                },
            )
            .connected_left("Sort", current)
            .menu_min_w(px(148.0))
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_row()
                    .items_stretch()
                    .gap(px(14.0))
                    .child(self.render_sidebar(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .w_full()
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    // M3 Expressive Stadium Search Bar
                                    .child(
                                        div().flex_1().min_w_0().child(
                                            Input::new(&self.search)
                                                .cleanable(true)
                                                .h(px(38.0))
                                                .px(px(16.0))
                                                .rounded_full()
                                                .bg(palette.interactive)
                                                .border_1()
                                                .border_color(palette.border_strong),
                                        ),
                                    )
                                    // M3 Expressive Connected Split Button Group (Sort Field + Direction)
                                    .child(
                                        div()
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .gap(px(2.0))
                                            .child(sort_dropdown)
                                            .child(
                                                div()
                                                    .id("cb-sort-dir")
                                                    .flex_none()
                                                    .h(px(36.0))
                                                    .px(px(12.0))
                                                    .rounded_l(px(6.0))
                                                    .rounded_r_full()
                                                    .bg(palette.interactive)
                                                    .border_1()
                                                    .border_color(palette.border_strong)
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(5.0))
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(palette.hover))
                                                    .tooltip(move |_, cx| {
                                                        crate::chrome::hint(
                                                            if sort_dir == SortDirection::Asc {
                                                                "Ascending — click to switch to Descending"
                                                            } else {
                                                                "Descending — click to switch to Ascending"
                                                            },
                                                            cx,
                                                        )
                                                    })
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        if use_local_sort {
                                                            this.local_sort_dir = this.local_sort_dir.toggle();
                                                        } else if is_recent {
                                                            this.recent_sort_dir = this.recent_sort_dir.toggle();
                                                        } else {
                                                            this.catalog_sort_dir = this.catalog_sort_dir.toggle();
                                                        }
                                                        this.rebuild_rows(cx);
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        svg()
                                                            .path(sort_dir.icon().path())
                                                            .size(px(14.0))
                                                            .text_color(palette.text_secondary),
                                                    )
                                                    .child(
                                                        div()
                                                            .type_meta()
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(palette.text)
                                                            .whitespace_nowrap()
                                                            .child(sort_dir.label()),
                                                    ),
                                            ),
                                    )
                                    // Tonal stadium item count pill
                                    .child(
                                        div()
                                            .flex_none()
                                            .h(px(36.0))
                                            .px(px(13.0))
                                            .rounded_full()
                                            .bg(palette.raised)
                                            .border_1()
                                            .border_color(palette.border)
                                            .flex()
                                            .items_center()
                                            .type_caption()
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .tabular()
                                            .whitespace_nowrap()
                                            .text_color(palette.text_secondary)
                                            .child(format!("{matched} items")),
                                    ),
                            )
                            .child(self.render_filters(cx))
                            .child(self.render_list(cx)),
                    )
                    .child(self.render_inspector(cx)),
            )
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .px(px(4.0))
                            .type_caption()
                            .text_color(if self.status_notice.is_some() {
                                palette.accent_hover
                            } else {
                                palette.text_muted
                            })
                            .truncate()
                            .child(self.status_notice.clone().unwrap_or_else(|| {
                                if self.scanning_local {
                                    "Scanning local library folders...".into()
                                } else {
                                    "Tip: Double-click any row or press Enter to open. Click WIP on a difficulty to fork it.".into()
                                }
                            })),
                    )
                    .child(
                        m3_tonal_pill_btn("cb-close", None, i18n::ui("Close", "閉じる"), false, px(36.0))
                            .px(px(22.0))
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            )
    }
}

fn m3_tonal_hover(base: gpui::Hsla) -> gpui::Hsla {
    let delta = if base.l < 0.5 { 0.035 } else { -0.035 };
    gpui::Hsla { l: (base.l + delta).clamp(0.0, 1.0), ..base }
}

fn m3_filled_pill_btn(
    id: impl Into<gpui::ElementId>,
    icon: Option<IconName>,
    label: impl Into<gpui::SharedString>,
    height: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .h(height)
        .px(px(16.0))
        .rounded_full()
        .bg(palette.accent)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .cursor_pointer()
        .hover(|s| s.bg(palette.accent_hover))
        .active(|s| s.bg(palette.accent_pressed))
        .when_some(icon, |d, ic| {
            d.child(svg().path(ic.path()).size(px(size::ICON_SM)).flex_none().text_color(palette.on_accent))
        })
        .child(
            div()
                .type_meta()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(palette.on_accent)
                .whitespace_nowrap()
                .child(label.into()),
        )
}

fn m3_tonal_pill_btn(
    id: impl Into<gpui::ElementId>,
    icon: Option<IconName>,
    label: impl Into<gpui::SharedString>,
    active: bool,
    height: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .h(height)
        .px(px(14.0))
        .rounded_full()
        .bg(if active { palette.accent } else { palette.interactive })
        .border_1()
        .border_color(if active { gpui::transparent_black() } else { palette.border_strong })
        .flex()
        .items_center()
        .justify_center()
        .gap(px(7.0))
        .cursor_pointer()
        .hover(move |s| {
            if active {
                s.bg(palette.accent_hover)
            } else {
                s.bg(palette.hover)
            }
        })
        .active(move |s| {
            if active {
                s.bg(palette.accent_pressed)
            } else {
                s.bg(palette.pressed)
            }
        })
        .when_some(icon, |d, ic| {
            d.child(
                svg()
                    .path(ic.path())
                    .size(px(size::ICON_SM))
                    .flex_none()
                    .text_color(if active { palette.on_accent } else { palette.text_secondary }),
            )
        })
        .child(
            div()
                .type_meta()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if active { palette.on_accent } else { palette.text })
                .whitespace_nowrap()
                .child(label.into()),
        )
}

fn m3_icon_circle_btn(
    id: impl Into<gpui::ElementId>,
    icon: IconName,
    diameter: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .size(diameter)
        .rounded_full()
        .bg(palette.interactive)
        .border_1()
        .border_color(palette.border_strong)
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(palette.hover))
        .active(|s| s.bg(palette.pressed))
        .child(svg().path(icon.path()).size(px(size::ICON_SM)).text_color(palette.text_secondary))
}

fn m3_fav_circle_btn(
    id: impl Into<gpui::ElementId>,
    is_fav: bool,
    diameter: gpui::Pixels,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let gold: gpui::Hsla = rgb(0xff_cf33).into();
    div()
        .id(id)
        .flex_none()
        .size(diameter)
        .rounded_full()
        .bg(if is_fav { gpui::Hsla { a: 0.16, ..gold } } else { palette.interactive })
        .border_1()
        .border_color(if is_fav { gpui::Hsla { a: 0.52, ..gold } } else { palette.border_strong })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_sm()
        .text_color(if is_fav { gold } else { palette.text_secondary })
        .hover(move |s| {
            if is_fav {
                s.bg(gpui::Hsla { a: 0.24, ..gold })
            } else {
                s.bg(palette.hover).text_color(palette.text)
            }
        })
        .child(if is_fav { "★" } else { "☆" })
}

fn m3_filter_chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
    dot_color: Option<u32>,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let active_bg = palette.accent_container;
    let active_hover = m3_tonal_hover(palette.accent_container);
    div()
        .id(id)
        .h(px(30.0))
        .px(px(12.0))
        .rounded_full()
        .border_1()
        .border_color(if active { gpui::transparent_black() } else { palette.border_strong })
        .bg(if active { active_bg } else { palette.interactive })
        .flex()
        .items_center()
        .gap(px(6.0))
        .cursor_pointer()
        .type_caption()
        .font_weight(if active { gpui::FontWeight::SEMIBOLD } else { gpui::FontWeight::MEDIUM })
        .text_color(if active { palette.text } else { palette.text_secondary })
        .hover(move |s| {
            if active {
                s.bg(active_hover)
            } else {
                s.bg(palette.hover).text_color(palette.text)
            }
        })
        .when(active, |d| {
            d.child(svg().path(IconName::Check.path()).size(px(13.0)).flex_none().text_color(palette.text))
        })
        .when(!active, |d| {
            d.when_some(dot_color, |d, color| {
                d.child(div().size(px(7.0)).rounded_full().flex_none().bg(rgb(color)))
            })
        })
        .child(label.into())
}

fn m3_action_chip(
    id: impl Into<gpui::ElementId>,
    icon: IconName,
    label: Option<&'static str>,
    disabled: bool,
) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    let has_label = label.is_some();
    div()
        .id(id)
        .h(px(30.0))
        .when(has_label, |d| d.px(px(12.0)))
        .when(!has_label, |d| d.w(px(30.0)))
        .rounded_full()
        .bg(palette.interactive)
        .border_1()
        .border_color(palette.border_strong)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.0))
        .when(disabled, |d| d.opacity(0.45))
        .when(!disabled, |d| d.cursor_pointer().hover(|s| s.bg(palette.hover)))
        .child(svg().path(icon.path()).size(px(13.0)).flex_none().text_color(palette.text_secondary))
        .when_some(label, |d, text| {
            d.child(
                div()
                    .type_caption()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(palette.text)
                    .whitespace_nowrap()
                    .child(text),
            )
        })
}

fn shortcut_row(keys: &str, action: &str) -> gpui::Div {
    let palette = ui();
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .px(px(7.0))
                .py(px(1.0))
                .rounded_full()
                .bg(palette.focus)
                .border_1()
                .border_color(palette.border)
                .type_caption()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(palette.text)
                .child(keys.to_owned()),
        )
        .child(div().type_caption().text_color(palette.text_secondary).child(action.to_owned()))
}

fn favorite_star(id: impl Into<gpui::ElementId>, is_fav: bool) -> gpui::Stateful<gpui::Div> {
    let palette = ui();
    div()
        .id(id)
        .flex_none()
        .w(px(28.0))
        .h(px(28.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_sm()
        .text_color(if is_fav { rgb(0xff_cf33).into() } else { palette.text_muted })
        .hover(|s| s.bg(palette.hover))
        .child(if is_fav { "★" } else { "☆" })
}

fn dropdown_dot_row(label: &str, tint: Option<u32>) -> gpui::AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .min_w_0()
        .when_some(tint, |d, color| {
            d.child(div().w(px(8.0)).h(px(8.0)).rounded_full().flex_none().bg(rgb(color)))
        })
        .child(div().truncate().child(label.to_owned()))
        .into_any_element()
}

fn diff_pill_button(
    id: impl Into<gpui::ElementId>,
    diff: Difficulty,
    label: String,
    fixed_w: Option<f32>,
) -> gpui::Stateful<gpui::Div> {
    let is_ultima = diff == Difficulty::Ultima;
    let bg = rgb(diff_badge_color(diff));
    let border = if is_ultima { rgb(diff_accent_color(diff)) } else { bg };
    div()
        .id(id)
        .flex_none()
        .when_some(fixed_w, |d, w| d.w(px(w)))
        .h(px(DIFF_PILL_H))
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .type_caption()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .tabular()
        .whitespace_nowrap()
        .text_color(rgb(0xff_ffff))
        .cursor_pointer()
        .hover(|st| st.opacity(0.86))
        .child(label)
}

fn this_jacket(cache: &HashMap<PathBuf, Option<Arc<RenderImage>>>, path: &Path) -> Option<Arc<RenderImage>> {
    cache.get(path).and_then(Option::as_ref).cloned()
}

fn row_thumb(jacket: Option<Arc<RenderImage>>, fallback: &str, fallback_color: u32) -> gpui::Div {
    let palette = ui();
    let mut box_div = div()
        .flex_none()
        .w(px(JACKET_ROW_PX))
        .h(px(JACKET_ROW_PX))
        .rounded(px(M3_INNER_RADIUS))
        .overflow_hidden()
        .border_1()
        .border_color(palette.border_strong)
        .bg(palette.interactive)
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = jacket {
        box_div = box_div.child(img(image).size_full());
    } else {
        box_div = box_div.bg(rgb(fallback_color)).child(
            div()
                .type_caption()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(0xff_ffff))
                .child(fallback.to_owned()),
        );
    }
    box_div
}

fn inspector_cover(jacket: Option<Arc<RenderImage>>, badge: &str, badge_color: u32) -> gpui::Div {
    let palette = ui();
    let mut frame = div()
        .flex_none()
        .w(px(JACKET_INSPECTOR_PX))
        .h(px(JACKET_INSPECTOR_PX))
        .rounded(px(14.0))
        .overflow_hidden()
        .border_1()
        .border_color(palette.border_strong)
        .bg(palette.raised)
        .flex()
        .items_center()
        .justify_center();
    if let Some(image) = jacket {
        frame = frame.child(img(image).size_full());
    } else {
        frame = frame.bg(rgb(badge_color)).child(
            div()
                .type_section()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(0xff_ffff))
                .child(badge.to_owned()),
        );
    }
    frame
}

fn meta_chip(text: impl Into<gpui::SharedString>) -> gpui::Div {
    let palette = ui();
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded_full()
        .bg(palette.raised)
        .border_1()
        .border_color(palette.border)
        .type_caption()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(palette.text_secondary)
        .child(text.into())
}

fn kv_row(key: &str, value: &str) -> gpui::Div {
    let palette = ui();
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(div().type_caption().text_color(palette.text_muted).flex_none().child(key.to_owned()))
        .child(div().type_caption().text_color(palette.text).truncate().child(value.to_owned()))
}

fn diff_badge_color(diff: Difficulty) -> u32 {
    match diff {
        Difficulty::Basic => 0x1c_8c46,
        Difficulty::Advanced => 0xc4_6808,
        Difficulty::Expert => 0xc8_2848,
        Difficulty::Master => 0x7e_28cc,
        Difficulty::Ultima => 0x1f_1f26,
        Difficulty::WorldsEnd => 0x1a_73d9,
    }
}

fn diff_accent_color(diff: Difficulty) -> u32 {
    match diff {
        Difficulty::Ultima => 0xe1_1d48,
        _ => diff_badge_color(diff),
    }
}

fn diff_short(diff: Difficulty) -> &'static str {
    match diff {
        Difficulty::Basic => "BAS",
        Difficulty::Advanced => "ADV",
        Difficulty::Expert => "EXP",
        Difficulty::Master => "MAS",
        Difficulty::Ultima => "ULT",
        Difficulty::WorldsEnd => "WE",
    }
}

fn diff_full(diff: Difficulty) -> &'static str {
    match diff {
        Difficulty::Basic => "BASIC",
        Difficulty::Advanced => "ADVANCED",
        Difficulty::Expert => "EXPERT",
        Difficulty::Master => "MASTER",
        Difficulty::Ultima => "ULTIMA",
        Difficulty::WorldsEnd => "WORLD'S END",
    }
}

fn ext_badge_color(ext: &str) -> u32 {
    match ext {
        "mgxc" => 0x2f_71e3,
        "c2s" => 0x9b_3be8,
        "sus" => 0x0d_9488,
        "ugc" => 0xe0_8b1e,
        "usc" | "scp" => 0xd9_3b55,
        "mgcf" => 0x4f_46e5,
        _ => 0x52_525b,
    }
}

fn matches_wip_query(wip: &WipChartEntry, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    wip.title.to_ascii_lowercase().contains(q)
        || wip.artist.to_ascii_lowercase().contains(q)
        || wip.designer.to_ascii_lowercase().contains(q)
        || wip.status.label().to_ascii_lowercase().contains(q)
        || wip.path.to_ascii_lowercase().contains(q)
}

fn matches_local_query(entry: &LocalChartEntry, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    entry.title.to_ascii_lowercase().contains(q)
        || entry.artist.to_ascii_lowercase().contains(q)
        || entry.designer.to_ascii_lowercase().contains(q)
        || entry.file_name.to_ascii_lowercase().contains(q)
        || entry.folder.to_ascii_lowercase().contains(q)
        || entry.ext.contains(q)
}

fn format_wip_subtitle(wip: &WipChartEntry) -> String {
    let mut parts = Vec::new();
    if !wip.artist.is_empty() {
        parts.push(wip.artist.clone());
    }
    if !wip.designer.is_empty() {
        parts.push(format!("by {}", wip.designer));
    }
    if let Some(bpm) = wip.bpm {
        parts.push(format!("{bpm:.0} BPM"));
    }
    parts.push(format_relative_time(wip.updated_unix));
    parts.join("  •  ")
}

fn format_local_subtitle(entry: &LocalChartEntry) -> String {
    let mut parts = Vec::new();
    if !entry.artist.is_empty() {
        parts.push(entry.artist.clone());
    }
    if !entry.designer.is_empty() {
        parts.push(format!("by {}", entry.designer));
    }
    if !entry.folder.is_empty() && entry.folder != "." {
        parts.push(entry.folder.clone());
    }
    if let Some(bpm) = entry.bpm {
        parts.push(format!("{bpm:.0} BPM"));
    }
    if parts.is_empty() {
        entry.file_name.clone()
    } else {
        parts.join("  •  ")
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn format_relative_time(unix: u64) -> String {
    if unix == 0 {
        return "Unknown".into();
    }
    let delta = now_unix().saturating_sub(unix);
    if delta < 60 {
        "Just now".into()
    } else if delta < 3600 {
        format!("{}m ago", delta / 60)
    } else if delta < 86_400 {
        format!("{}h ago", delta / 3600)
    } else {
        format!("{}d ago", delta / 86_400)
    }
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn wip_charts_dir() -> PathBuf {
    crate::settings::data_dir().join("wip_charts")
}

fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
        if out.len() >= 48 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_owned();
    if trimmed.is_empty() { "wip-chart".into() } else { trimmed }
}

fn unique_wip_path(title: &str, ext: &str) -> PathBuf {
    let dir = wip_charts_dir();
    let slug = sanitize_slug(title);
    let candidate = dir.join(format!("{slug}.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..1000 {
        let numbered = dir.join(format!("{slug}-{n}.{ext}"));
        if !numbered.exists() {
            return numbered;
        }
    }
    dir.join(format!("{slug}-{}.{ext}", now_unix()))
}

fn wip_entry_from_chart(chart: &Chart, path: &Path, source_song_id: Option<u32>) -> WipChartEntry {
    let title = if chart.meta.title.trim().is_empty() {
        path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled").to_owned()
    } else {
        chart.meta.title.clone()
    };
    let bpm = if chart.meta.main_bpm > 0.0 {
        Some(chart.meta.main_bpm)
    } else {
        chart.events.bpm_changes.first().map(|b| b.bpm).filter(|v| *v > 0.0)
    };
    let jacket_path = resolve_jacket_path(path, &chart.meta.jacket).map(|p| p.to_string_lossy().into_owned());
    WipChartEntry {
        path: path.to_string_lossy().into_owned(),
        title,
        artist: chart.meta.artist.clone(),
        designer: chart.meta.designer.clone(),
        difficulty: diff_short(chart.meta.difficulty).to_owned(),
        level: chart.meta.play_level.clone(),
        bpm,
        jacket_path,
        status: WipStatus::Charting,
        source_song_id,
        updated_unix: now_unix(),
        pinned: false,
    }
}

fn reveal_in_file_manager(path: &Path) {
    let target = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(target).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(target).spawn();
}

fn decode_jacket_thumb(path: &Path) -> Option<Arc<RenderImage>> {
    let tex = decode_jacket_texture(path)?;
    let rgba = match Arc::try_unwrap(tex) {
        Ok(t) => RgbaImage::from_raw(t.width, t.height, t.rgba)?,
        Err(t) => RgbaImage::from_raw(t.width, t.height, t.rgba.clone())?,
    };
    let mut resized = if rgba.width() != JACKET_DECODE_PX || rgba.height() != JACKET_DECODE_PX {
        image::imageops::resize(&rgba, JACKET_DECODE_PX, JACKET_DECODE_PX, FilterType::Triangle)
    } else {
        rgba
    };
    for pixel in resized.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(resized)])))
}

fn parse_level_sort_key(raw: &str) -> f64 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return -1.0;
    }
    let has_plus = trimmed.ends_with('+');
    let num_str: String = trimmed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let base = num_str.parse::<f64>().unwrap_or(-1.0);
    if base < 0.0 {
        -1.0
    } else if has_plus {
        base + 0.5
    } else {
        base
    }
}

fn sort_catalog_indices(
    indices: &mut [usize],
    music: &[MusicEntry],
    field: CatalogSortField,
    dir: SortDirection,
    diff_filter: Option<Difficulty>,
    recent_order: Option<&HashMap<u32, usize>>,
) {
    let song_level = |song: &MusicEntry| -> f64 {
        if let Some(df) = diff_filter
            && let Some(f) = song.fumens.iter().find(|f| f.difficulty == df)
        {
            return f.chart_constant;
        }
        song.fumens.iter().map(|f| f.chart_constant).fold(0.0_f64, f64::max)
    };
    indices.sort_by(|&a, &b| {
        let ma = &music[a];
        let mb = &music[b];
        let primary = match field {
            CatalogSortField::Id => ma.num_id.cmp(&mb.num_id),
            CatalogSortField::Title => ma.title.to_lowercase().cmp(&mb.title.to_lowercase()),
            CatalogSortField::Artist => ma
                .artist
                .to_lowercase()
                .cmp(&mb.artist.to_lowercase())
                .then_with(|| ma.title.to_lowercase().cmp(&mb.title.to_lowercase())),
            CatalogSortField::Level => song_level(ma).total_cmp(&song_level(mb)),
            CatalogSortField::Genre => ma
                .genre
                .to_lowercase()
                .cmp(&mb.genre.to_lowercase())
                .then_with(|| ma.title.to_lowercase().cmp(&mb.title.to_lowercase())),
            CatalogSortField::Recent => {
                let ra = recent_order.and_then(|m| m.get(&ma.num_id).copied()).unwrap_or(usize::MAX);
                let rb = recent_order.and_then(|m| m.get(&mb.num_id).copied()).unwrap_or(usize::MAX);
                ra.cmp(&rb)
            }
        };
        dir.apply(primary).then_with(|| ma.num_id.cmp(&mb.num_id))
    });
}

fn sort_local_indices(
    indices: &mut [usize],
    entries: &[LocalChartEntry],
    field: LocalSortField,
    dir: SortDirection,
) {
    indices.sort_by(|&a, &b| {
        let ea = &entries[a];
        let eb = &entries[b];
        let primary = match field {
            LocalSortField::Modified => ea.modified_unix.cmp(&eb.modified_unix),
            LocalSortField::Title => ea.title.to_lowercase().cmp(&eb.title.to_lowercase()),
            LocalSortField::Artist => ea.artist.to_lowercase().cmp(&eb.artist.to_lowercase()),
            LocalSortField::Designer => ea.designer.to_lowercase().cmp(&eb.designer.to_lowercase()),
            LocalSortField::Level => parse_level_sort_key(&ea.level).total_cmp(&parse_level_sort_key(&eb.level)),
            LocalSortField::Bpm => ea.bpm.unwrap_or(0.0).total_cmp(&eb.bpm.unwrap_or(0.0)),
            LocalSortField::Format => ea.ext.cmp(&eb.ext),
        };
        dir.apply(primary).then_with(|| ea.title.to_lowercase().cmp(&eb.title.to_lowercase()))
    });
}

fn sort_wip_indices(
    indices: &mut [usize],
    wips: &[WipChartEntry],
    field: LocalSortField,
    dir: SortDirection,
) {
    indices.sort_by(|&a, &b| {
        let wa = &wips[a];
        let wb = &wips[b];
        wb.pinned.cmp(&wa.pinned).then_with(|| {
            let primary = match field {
                LocalSortField::Modified => wa.updated_unix.cmp(&wb.updated_unix),
                LocalSortField::Title => wa.title.to_lowercase().cmp(&wb.title.to_lowercase()),
                LocalSortField::Artist => wa.artist.to_lowercase().cmp(&wb.artist.to_lowercase()),
                LocalSortField::Designer => wa.designer.to_lowercase().cmp(&wb.designer.to_lowercase()),
                LocalSortField::Level => parse_level_sort_key(&wa.level).total_cmp(&parse_level_sort_key(&wb.level)),
                LocalSortField::Bpm => wa.bpm.unwrap_or(0.0).total_cmp(&wb.bpm.unwrap_or(0.0)),
                LocalSortField::Format => wa.status.as_str().cmp(wb.status.as_str()),
            };
            dir.apply(primary).then_with(|| wa.title.to_lowercase().cmp(&wb.title.to_lowercase()))
        })
    });
}

fn scan_local_folders(dirs: &[String]) -> Vec<LocalChartEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut xml_cache: HashMap<PathBuf, Option<MusicEntry>> = HashMap::new();
    for dir in dirs {
        let root = Path::new(dir);
        scan_local_charts_rec(root, dir, root, 0, &mut seen, &mut xml_cache, &mut out);
    }
    out.sort_by_key(|entry| std::cmp::Reverse(entry.modified_unix));
    out
}

fn scan_local_charts_rec(
    root: &Path,
    root_str: &str,
    dir: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
    out: &mut Vec<LocalChartEntry>,
) {
    if depth > 5 || out.len() >= MAX_LOCAL_SCAN {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_local_charts_rec(root, root_str, &path, depth + 1, seen, xml_cache, out);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext_lower = ext.to_ascii_lowercase();
        if !LOCAL_CHART_EXTS.contains(&ext_lower.as_str()) {
            continue;
        }
        let canon = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen.insert(canon) {
            continue;
        }
        out.push(parse_local_chart_entry(root, root_str, &path, &ext_lower, xml_cache));
    }
}

#[derive(Default)]
struct LocalMeta {
    title: String,
    artist: String,
    designer: String,
    difficulty: String,
    level: String,
    bpm: Option<f64>,
    jacket: Option<PathBuf>,
}

fn parse_local_chart_entry(
    root: &Path,
    root_str: &str,
    path: &Path,
    ext: &str,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
) -> LocalChartEntry {
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("chart").to_owned();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("chart").to_owned();
    let folder = path
        .parent()
        .and_then(|p| p.strip_prefix(root).ok())
        .map(|p| p.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ".".into());
    let (modified_unix, file_size) = fs::metadata(path).map_or((0, 0), |m| {
        let ts = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        (ts, m.len())
    });

    let mut meta = parse_local_chart_meta(path, ext, file_size, xml_cache);
    if meta.title.trim().is_empty() {
        meta.title = stem;
    }
    if meta.jacket.is_none() {
        meta.jacket = find_sibling_jacket(path);
    }

    LocalChartEntry {
        path_str: path.to_string_lossy().into_owned(),
        root_dir: root_str.to_owned(),
        folder,
        file_name,
        ext: ext.to_owned(),
        title: meta.title,
        artist: meta.artist,
        designer: meta.designer,
        difficulty: meta.difficulty,
        level: meta.level,
        bpm: meta.bpm,
        jacket_path: meta.jacket,
        modified_unix,
        file_size,
    }
}

#[expect(clippy::too_many_lines, reason = "extracts header metadata across mgxc, c2s, sus, ugc, and mgcf")]
fn parse_local_chart_meta(
    path: &Path,
    ext: &str,
    file_size: u64,
    xml_cache: &mut HashMap<PathBuf, Option<MusicEntry>>,
) -> LocalMeta {
    let mut meta = LocalMeta::default();
    match ext {
        "mgxc" => {
            if file_size <= 4 * 1024 * 1024
                && let Ok(bytes) = fs::read(path)
                && let Ok(chart) = mgxc::read(&bytes)
            {
                meta.title = chart.meta.title;
                meta.artist = chart.meta.artist;
                meta.designer = chart.meta.designer;
                diff_short(chart.meta.difficulty).clone_into(&mut meta.difficulty);
                meta.level = chart.meta.play_level;
                meta.bpm = (chart.meta.main_bpm > 0.0)
                    .then_some(chart.meta.main_bpm)
                    .or_else(|| chart.events.bpm_changes.first().map(|b| b.bpm).filter(|v| *v > 0.0));
                meta.jacket = resolve_jacket_path(path, &chart.meta.jacket);
            }
        }
        "c2s" => {
            if let Some(dir) = path.parent() {
                let song = xml_cache
                    .entry(dir.to_path_buf())
                    .or_insert_with(|| umiguri::chunithm_fs::parse_music_xml_dir(dir));
                if let Some(song) = song {
                    meta.title.clone_from(&song.title);
                    meta.artist.clone_from(&song.artist);
                    meta.jacket.clone_from(&song.jacket_path);
                    if let Some(fumen) = song
                        .fumens
                        .iter()
                        .find(|f| f.c2s_path.file_name() == path.file_name())
                        .or_else(|| song.fumens.first())
                    {
                        diff_short(fumen.difficulty).clone_into(&mut meta.difficulty);
                        meta.level.clone_from(&fumen.level_text);
                    }
                }
            }
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let mut cols = line.split('\t');
                    let Some(tag) = cols.next() else { continue };
                    match tag {
                        "CREATOR" => {
                            if let Some(v) = cols.next() {
                                v.trim().clone_into(&mut meta.designer);
                            }
                        }
                        "BPM_DEF" => {
                            if let Some(v) = cols.next().and_then(|s| s.trim().parse::<f64>().ok())
                                && v > 0.0
                            {
                                meta.bpm = Some(v);
                            }
                        }
                        "DIFFICULT" if meta.difficulty.is_empty() => {
                            if let Some(v) = cols.next() {
                                match v.trim() {
                                    "00" | "0" => "BAS",
                                    "01" | "1" => "ADV",
                                    "02" | "2" => "EXP",
                                    "03" | "3" => "MAS",
                                    "04" | "4" => "ULT",
                                    "05" | "5" => "WE",
                                    _ => "",
                                }
                                .clone_into(&mut meta.difficulty);
                            }
                        }
                        "LEVEL" if meta.level.is_empty() => {
                            if let Some(v) = cols.next() {
                                v.trim().clone_into(&mut meta.level);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        "sus" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_quoted_header(trimmed, "#TITLE") {
                        meta.title = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#ARTIST") {
                        meta.artist = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#DESIGNER") {
                        meta.designer = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#PLAYLEVEL") {
                        meta.level = v;
                    } else if let Some(v) = strip_quoted_header(trimmed, "#JACKET") {
                        meta.jacket = resolve_jacket_path(path, &v);
                    } else if meta.bpm.is_none()
                        && let Some(rest) = trimmed.strip_prefix("#BPM01:")
                        && let Ok(v) = rest.trim().parse::<f64>()
                        && v > 0.0
                    {
                        meta.bpm = Some(v);
                    }
                }
            }
        }
        "ugc" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_tab_header(trimmed, "@TITLE") {
                        meta.title = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@ARTIST") {
                        meta.artist = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@DESIGN") {
                        meta.designer = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@DIFF") {
                        match v.as_str() {
                            "0" => "BAS",
                            "1" => "ADV",
                            "2" => "EXP",
                            "3" => "MAS",
                            "4" => "ULT",
                            "5" => "WE",
                            other => other,
                        }
                        .clone_into(&mut meta.difficulty);
                    } else if let Some(v) = strip_tab_header(trimmed, "@LEVEL") {
                        meta.level = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "@JACKET") {
                        meta.jacket = resolve_jacket_path(path, &v);
                    } else if meta.bpm.is_none()
                        && let Some(rest) = trimmed.strip_prefix("@BPM")
                    {
                        let last = rest.split_whitespace().last().and_then(|s| s.parse::<f64>().ok());
                        if let Some(v) = last
                            && v > 0.0
                        {
                            meta.bpm = Some(v);
                        }
                    }
                }
            }
        }
        "mgcf" => {
            if let Some(head) = read_header_text(path) {
                for line in head.lines() {
                    let trimmed = line.trim();
                    if let Some(v) = strip_tab_header(trimmed, "TITLE") {
                        meta.title = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "ARTIST") {
                        meta.artist = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "DESIGNER") {
                        meta.designer = v;
                    } else if let Some(v) = strip_tab_header(trimmed, "LEVEL") {
                        meta.level = v;
                    }
                }
            }
        }
        _ => {}
    }
    meta
}

fn read_header_text(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut buf = vec![0u8; HEADER_READ_BYTES];
    let n = file.read(&mut buf).ok()?;
    buf.truncate(n);
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn strip_quoted_header(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let val = rest.trim().trim_matches('"').trim();
    (!val.is_empty()).then(|| val.to_owned())
}

fn strip_tab_header(line: &str, key: &str) -> Option<String> {
    let rest = line.strip_prefix(key)?;
    if !rest.starts_with('\t') && !rest.starts_with(' ') {
        return None;
    }
    let val = rest.trim();
    (!val.is_empty()).then(|| val.to_owned())
}

fn resolve_jacket_path(chart_path: &Path, raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = PathBuf::from(trimmed);
    if candidate.is_absolute() && candidate.is_file() {
        return Some(candidate);
    }
    let rel = chart_path.parent()?.join(trimmed);
    rel.is_file().then_some(rel)
}

fn find_sibling_jacket(chart_path: &Path) -> Option<PathBuf> {
    let dir = chart_path.parent()?;
    let stem = chart_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let entries: Vec<PathBuf> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| JACKET_EXTS.iter().any(|x| e.eq_ignore_ascii_case(x)))
        })
        .collect();
    if entries.is_empty() {
        return None;
    }
    for name in [stem, "jacket", "cover", "thumb"] {
        if !name.is_empty()
            && let Some(hit) = entries.iter().find(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case(name))
            })
        {
            return Some(hit.clone());
        }
    }
    (entries.len() == 1).then(|| entries[0].clone())
}

impl Shell {
    /// Opens the first-class Chart Browser workspace (`Ctrl+Shift+O` or toolbar button).
    pub(super) fn open_chart_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let data_dir = self.settings.umiguri.chunithm_data_dir.clone();
        let current_chart_title = if self.chart.meta.title.trim().is_empty() {
            self.document_name()
        } else {
            self.chart.meta.title.clone()
        };
        let favorites = self.settings.chart_browser_favorites.clone();
        let recent = self.settings.chart_browser_recent.clone();
        let local_dir = self.settings.chart_browser_local_dir.clone();
        let title = i18n::ui("Chart Browser", "譜面ブラウザ");
        self.open_dialog(DialogSpec::panel(title, DIALOG_WIDTH), window, cx, move |window, cx| {
            let shell = shell.clone();
            let data_dir = data_dir.clone();
            let current_chart_title = current_chart_title.clone();
            let favorites = favorites.clone();
            let recent = recent.clone();
            let local_dir = local_dir.clone();
            cx.new(|cx| {
                ChartBrowserDialog::new(
                    shell,
                    data_dir,
                    current_chart_title,
                    favorites,
                    recent,
                    &local_dir,
                    window,
                    cx,
                )
            })
        });
    }

    fn save_current_chart_to_wip(&mut self) -> Result<WipChartEntry, String> {
        let wip_dir = wip_charts_dir();
        let target = if let Some(existing) = &self.path
            && existing.starts_with(&wip_dir)
        {
            existing.clone()
        } else {
            let title = if self.chart.meta.title.trim().is_empty() {
                self.document_name()
            } else {
                self.chart.meta.title.clone()
            };
            unique_wip_path(&title, "mgxc")
        };
        self.write(&target).map_err(|err| format!("Failed to save WIP: {err}"))?;
        let entry = wip_entry_from_chart(&self.chart, &target, None);
        self.message = format!("Saved WIP chart: {}", entry.title).into();
        Ok(entry)
    }

    pub(super) fn open_local_chart_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if crate::sekai::is_level(&path) {
            self.open_level(path, window, cx);
            return;
        }
        let entity = cx.entity().downgrade();
        cx.spawn_in(window, async move |_, cx| {
            Self::close_and_load(entity, cx, false, &path).await;
        })
        .detach();
    }

    /// Parses a CHUNITHM game chart from [`MusicEntry`] + [`FumenEntry`], decodes its BGM `.awb`
    /// to cached `.wav`, selects its matching stage, and loads it into the editor & player.
    pub(super) fn open_chunithm_music_chart(
        &mut self,
        song: &MusicEntry,
        fumen: &FumenEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (chart, matched_stage) =
            match load_chunithm_chart_entry(song, fumen, &self.settings.umiguri.chunithm_data_dir) {
                Ok(loaded) => loaded,
                Err(err) => {
                    self.message = err.into();
                    cx.notify();
                    return;
                }
            };

        if let Some(stage_id) = matched_stage
            && self.settings.umiguri.stage_id != stage_id
        {
            self.settings.umiguri.stage_id = stage_id;
        }

        self.set_game(super::Game::Chunithm, window, cx);
        self.show(chart, None);
        self.load_waveform(cx);
        self.message = format!("Loaded {} [{} {}]", song.title, diff_short(fumen.difficulty), fumen.level_text).into();
        cx.notify();
    }
}

fn is_worlds_end_diff_label(diff: &str) -> bool {
    let trimmed = diff.trim();
    trimmed.eq_ignore_ascii_case("WE")
        || trimmed.eq_ignore_ascii_case("WORLD'S END")
        || trimmed.eq_ignore_ascii_case("WORLDS END")
}

fn filter_catalog_songs(
    music: &[MusicEntry],
    query: &str,
    diff_filter: Option<Difficulty>,
    hide_worlds_end: bool,
) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    let mut out = Vec::new();
    for (idx, song) in music.iter().enumerate() {
        if hide_worlds_end && !song.fumens.iter().any(|f| f.difficulty != Difficulty::WorldsEnd) {
            continue;
        }
        if let Some(df) = diff_filter
            && !song
                .fumens
                .iter()
                .any(|f| f.difficulty == df && (!hide_worlds_end || f.difficulty != Difficulty::WorldsEnd))
        {
            continue;
        }
        if !q.is_empty() {
            let id_str = song.num_id.to_string();
            let matched = song.title.to_ascii_lowercase().contains(&q)
                || song.artist.to_ascii_lowercase().contains(&q)
                || song.genre.to_ascii_lowercase().contains(&q)
                || song.sort_name.to_ascii_lowercase().contains(&q)
                || id_str.contains(&q);
            if !matched {
                continue;
            }
        }
        out.push(idx);
    }
    out
}

fn load_chunithm_chart_entry(
    song: &MusicEntry,
    fumen: &FumenEntry,
    data_dir: &str,
) -> Result<(Chart, Option<String>), String> {
    let bytes =
        fs::read(&fumen.c2s_path).map_err(|err| format!("Cannot read {}: {err}", fumen.c2s_path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut chart =
        margrete_format::c2s::parse(&text).map_err(|err| format!("{}: {err}", fumen.c2s_path.display()))?;

    chart.meta.title.clone_from(&song.title);
    chart.meta.sort_key.clone_from(&song.sort_name);
    chart.meta.artist.clone_from(&song.artist);
    chart.meta.genre.clone_from(&song.genre);
    chart.meta.difficulty = fumen.difficulty;
    chart.meta.play_level.clone_from(&fumen.level_text);
    chart.meta.chart_constant = fumen.chart_constant;
    chart.meta.song_id = format!("{:04}", song.num_id);
    chart.meta.we_attribute.clone_from(&song.we_tag);
    if let Some(jacket) = &song.jacket_path {
        chart.meta.jacket = jacket.to_string_lossy().into_owned();
    }

    let matched_stage = umiguri::chunithm_fs::catalog_for_dir(data_dir)
        .and_then(|catalog| catalog.find_stage_by_num_id(song.stage_num_id).map(|s| s.id.clone()));

    if let Some(roots) = umiguri::chunithm_fs::resolve_chunithm_roots(Path::new(data_dir))
        && let Some(awb_path) = umiguri::chunithm_fs::resolve_cue_awb(&roots, song.cue_id)
    {
        let cache_dir = bgm_cache_dir();
        if let Some(wav_path) = umiguri::chunithm_fs::decode_chunithm_bgm_to_wav(&awb_path, &cache_dir) {
            chart.meta.bgm_file = wav_path.to_string_lossy().into_owned();
        }
    }

    Ok((chart, matched_stage))
}

pub(super) fn bgm_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("lumina/bgm");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home).join(".cache/lumina/bgm");
    }
    PathBuf::from(".cache/lumina/bgm")
}

#[cfg(test)]
mod tests {
    use super::*;
    use umiguri::{CompiledChart, GameEngine, InputState, UmiguriSettings};

    #[test]
    fn chart_browser_filters_by_query_and_difficulty_and_loads_playable_chart() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test_chart_browser");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let c2s_path = dir.join("0003_03.c2s");
        fs::write(
            &c2s_path,
            "VERSION\t1.13.00\t1.13.00\nCLK_DEF\t384\nBPM_DEF\t170.000\nMET_DEF\t4\t4\nDIFFICULT\t03\nLEVEL\t14.5\nCREATOR\tTestDesigner\nTAP\t1\t0\t4\t4\nHLD\t2\t0\t8\t4\t384\n",
        )
        .unwrap();

        let songs = vec![
            MusicEntry {
                id: "music0003".into(),
                num_id: 3,
                title: "B.B.K.K.B.K.K.".into(),
                sort_name: "BBKKBKK".into(),
                artist: "nora2r".into(),
                genre: "VARIETY".into(),
                stage_num_id: 1,
                cue_id: 3,
                jacket_path: Some(dir.join("jacket.dds")),
                we_tag: String::new(),
                star_dif_type: 0,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::Master,
                    level_text: "14+".into(),
                    chart_constant: 14.5,
                    c2s_path: c2s_path.clone(),
                }],
            },
            MusicEntry {
                id: "music0042".into(),
                num_id: 42,
                title: "Grievous Lady".into(),
                sort_name: "GRIEVOUSLADY".into(),
                artist: "Team Grimoire vs Laur".into(),
                genre: "GEKIMAI".into(),
                stage_num_id: 2,
                cue_id: 42,
                jacket_path: None,
                we_tag: String::new(),
                star_dif_type: 0,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::Expert,
                    level_text: "13".into(),
                    chart_constant: 13.0,
                    c2s_path: c2s_path.clone(),
                }],
            },
            MusicEntry {
                id: "music8001".into(),
                num_id: 8001,
                title: "World's End Chaos".into(),
                sort_name: "WORLDSENDCHAOS".into(),
                artist: "SEGA".into(),
                genre: "VARIETY".into(),
                stage_num_id: 1,
                cue_id: 8001,
                jacket_path: None,
                we_tag: "狂".into(),
                star_dif_type: 9,
                fumens: vec![FumenEntry {
                    difficulty: Difficulty::WorldsEnd,
                    level_text: "5".into(),
                    chart_constant: 0.0,
                    c2s_path: c2s_path.clone(),
                }],
            },
        ];

        assert_eq!(filter_catalog_songs(&songs, "", None, false), vec![0, 1, 2]);
        assert_eq!(filter_catalog_songs(&songs, "", None, true), vec![0, 1]);
        assert_eq!(filter_catalog_songs(&songs, "", Some(Difficulty::WorldsEnd), false), vec![2]);
        assert_eq!(filter_catalog_songs(&songs, "", Some(Difficulty::WorldsEnd), true), Vec::<usize>::new());
        assert_eq!(filter_catalog_songs(&songs, "nora2r", None, false), vec![0]);
        assert_eq!(filter_catalog_songs(&songs, "42", None, true), vec![1]);
        assert_eq!(filter_catalog_songs(&songs, "", Some(Difficulty::Master), true), vec![0]);
        assert_eq!(filter_catalog_songs(&songs, "BBKK", Some(Difficulty::Expert), false), Vec::<usize>::new());
        assert!(is_worlds_end_diff_label("WE"));
        assert!(is_worlds_end_diff_label("world's end"));
        assert!(!is_worlds_end_diff_label("MAS"));

        let (chart, _stage) = load_chunithm_chart_entry(&songs[0], &songs[0].fumens[0], "").unwrap();
        assert_eq!(chart.meta.title, "B.B.K.K.B.K.K.");
        assert_eq!(chart.meta.artist, "nora2r");
        assert_eq!(chart.meta.difficulty, Difficulty::Master);
        assert_eq!(chart.meta.play_level, "14+");
        assert_eq!(chart.meta.song_id, "0003");
        assert_eq!(chart.notes.len(), 2);

        let compiled = CompiledChart::compile(&chart, false, true);
        let mut engine = GameEngine::new(&compiled);
        let settings = UmiguriSettings::default();
        let input = InputState::default();
        let end_time = compiled.prefix_max_end_time.last().copied().unwrap_or(0.0) + 1.0;
        let mut t = -0.1;
        while t <= end_time {
            let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
            t += 1.0 / 60.0;
        }
        assert_eq!(engine.summary.miss, 0);
        assert_eq!(engine.summary.score, 1_010_000);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn chart_browser_library_persists_wip_favorites_recents_and_folders() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test_chart_browser_lib");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let json_path = dir.join("library.json");

        let mut lib = ChartBrowserLibrary::default();
        lib.local_dirs.push("/charts/custom".into());
        assert!(lib.toggle_local_favorite("/charts/custom/test.mgxc"));
        lib.record_local_recent("/charts/custom/test.mgxc");
        lib.upsert_wip(WipChartEntry {
            path: "/wip/jingle.mgxc".into(),
            title: "Jingle Bells Remix".into(),
            artist: "SEGA".into(),
            designer: "Polaris".into(),
            difficulty: "ULT".into(),
            level: "15".into(),
            bpm: Some(210.0),
            jacket_path: Some("/wip/jacket.png".into()),
            status: WipStatus::Playtest,
            source_song_id: Some(159),
            updated_unix: 1_700_000_000,
            pinned: true,
        });
        lib.hide_worlds_end = true;
        lib.save_to(&json_path).unwrap();

        let loaded = ChartBrowserLibrary::load_from(&json_path);
        assert!(loaded.hide_worlds_end);
        assert_eq!(loaded.local_dirs, vec!["/charts/custom"]);
        assert!(loaded.is_local_favorite("/charts/custom/test.mgxc"));
        assert_eq!(loaded.local_recent, vec!["/charts/custom/test.mgxc"]);
        assert_eq!(loaded.wip_charts.len(), 1);
        let wip = &loaded.wip_charts[0];
        assert_eq!(wip.title, "Jingle Bells Remix");
        assert_eq!(wip.status, WipStatus::Playtest);
        assert_eq!(wip.source_song_id, Some(159));
        assert!(wip.pinned);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_chart_header_parser_extracts_c2s_sus_ugc_and_mgxc_metadata() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/test_chart_browser_scan");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("pack_a")).unwrap();

        fs::write(
            dir.join("pack_a/sample.sus"),
            "#TITLE \"Starlight\"\n#ARTIST \"Lumina Artist\"\n#DESIGNER \"Mapper\"\n#PLAYLEVEL \"13+\"\n#BPM01: 185\n",
        )
        .unwrap();
        fs::write(
            dir.join("pack_a/sample.ugc"),
            "@TITLE\tCosmic Drift\n@ARTIST\tSynth\n@DESIGN\tAuthor\n@DIFF\t3\n@LEVEL\t14\n@BPM\t0\t192.5\n",
        )
        .unwrap();
        let mut chart = Chart::default();
        chart.meta.title = "Native WIP".into();
        chart.meta.artist = "Composer".into();
        chart.meta.designer = "Self".into();
        chart.meta.difficulty = Difficulty::Ultima;
        chart.meta.play_level = "15".into();
        chart.meta.main_bpm = 200.0;
        fs::write(dir.join("pack_a/native.mgxc"), mgxc::write(&chart)).unwrap();

        let scanned = scan_local_folders(&[dir.to_string_lossy().into_owned()]);
        assert_eq!(scanned.len(), 3);

        let sus = scanned.iter().find(|e| e.ext == "sus").unwrap();
        assert_eq!(sus.title, "Starlight");
        assert_eq!(sus.artist, "Lumina Artist");
        assert_eq!(sus.designer, "Mapper");
        assert_eq!(sus.level, "13+");
        assert_eq!(sus.bpm, Some(185.0));

        let ugc = scanned.iter().find(|e| e.ext == "ugc").unwrap();
        assert_eq!(ugc.title, "Cosmic Drift");
        assert_eq!(ugc.difficulty, "MAS");
        assert_eq!(ugc.level, "14");
        assert_eq!(ugc.bpm, Some(192.5));

        let mgxc_entry = scanned.iter().find(|e| e.ext == "mgxc").unwrap();
        assert_eq!(mgxc_entry.title, "Native WIP");
        assert_eq!(mgxc_entry.difficulty, "ULT");
        assert_eq!(mgxc_entry.level, "15");
        assert_eq!(mgxc_entry.bpm, Some(200.0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn level_bucket_filter_matches_individual_levels() {
        let lv10 = LevelBucket { major: 10, plus: false };
        let lv10_plus = LevelBucket { major: 10, plus: true };
        let lv13_plus = LevelBucket { major: 13, plus: true };
        let lv14 = LevelBucket { major: 14, plus: false };
        let lv14_plus = LevelBucket { major: 14, plus: true };
        let lv15 = LevelBucket { major: 15, plus: false };
        let lv15_plus = LevelBucket { major: 15, plus: true };

        assert_eq!(LevelBucket::from_constant(0.0), None);
        assert!(lv10.matches(10.0));
        assert!(lv10.matches(10.4));
        assert!(!lv10.matches(10.5));
        assert!(lv10_plus.matches(10.5));
        assert!(lv10_plus.matches(10.9));
        assert!(!lv10_plus.matches(11.0));
        assert!(lv13_plus.matches(13.5));
        assert!(!lv14.matches(14.5));
        assert!(lv14_plus.matches(14.5));
        assert!(lv14_plus.matches(14.9));
        assert!(lv15.matches(15.0));
        assert!(!lv15.matches(15.5));
        assert!(lv15_plus.matches(15.5));

        assert_eq!(lv10.label(), "10");
        assert_eq!(lv14_plus.label(), "14+");
        assert!(lv10 < lv10_plus);
        assert!(lv10_plus < lv13_plus);
        assert!(lv14 < lv14_plus);
        assert!(lv14_plus < lv15);
        assert!(lv15 < lv15_plus);
    }

    #[test]
    fn catalog_sorting_supports_all_fields_in_asc_and_desc() {
        let make_song = |num_id: u32, title: &str, artist: &str, genre: &str, cc: f64| MusicEntry {
            id: format!("music{num_id:04}"),
            num_id,
            title: title.into(),
            sort_name: title.into(),
            artist: artist.into(),
            genre: genre.into(),
            stage_num_id: 1,
            cue_id: num_id,
            jacket_path: None,
            we_tag: String::new(),
            star_dif_type: 0,
            fumens: vec![FumenEntry {
                difficulty: Difficulty::Master,
                level_text: format!("{cc:.1}"),
                chart_constant: cc,
                c2s_path: PathBuf::new(),
            }],
        };
        let songs = vec![
            make_song(20, "Zenith", "Alpha", "VARIETY", 13.5),
            make_song(5, "Aegis", "Zeta", "ORIGINAL", 15.0),
            make_song(10, "Midday", "Beta", "GEKIMAI", 14.2),
        ];

        let mut idx = vec![0, 1, 2];
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Id, SortDirection::Asc, None, None);
        assert_eq!(idx, vec![1, 2, 0]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Id, SortDirection::Desc, None, None);
        assert_eq!(idx, vec![0, 2, 1]);

        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Title, SortDirection::Asc, None, None);
        assert_eq!(idx, vec![1, 2, 0]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Artist, SortDirection::Asc, None, None);
        assert_eq!(idx, vec![0, 2, 1]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Artist, SortDirection::Desc, None, None);
        assert_eq!(idx, vec![1, 2, 0]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Level, SortDirection::Desc, None, None);
        assert_eq!(idx, vec![1, 2, 0]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Level, SortDirection::Asc, None, None);
        assert_eq!(idx, vec![0, 2, 1]);
        sort_catalog_indices(&mut idx, &songs, CatalogSortField::Genre, SortDirection::Asc, None, None);
        assert_eq!(idx, vec![2, 1, 0]);

        let mut recent_order = HashMap::new();
        recent_order.insert(10, 0);
        recent_order.insert(20, 1);
        recent_order.insert(5, 2);
        sort_catalog_indices(
            &mut idx,
            &songs,
            CatalogSortField::Recent,
            SortDirection::Asc,
            None,
            Some(&recent_order),
        );
        assert_eq!(idx, vec![2, 0, 1]);
        sort_catalog_indices(
            &mut idx,
            &songs,
            CatalogSortField::Recent,
            SortDirection::Desc,
            None,
            Some(&recent_order),
        );
        assert_eq!(idx, vec![1, 0, 2]);
    }

    #[test]
    fn local_sorting_supports_all_fields_in_asc_and_desc() {
        let local = vec![
            LocalChartEntry {
                path_str: "a.sus".into(),
                root_dir: "/".into(),
                folder: ".".into(),
                file_name: "a.sus".into(),
                ext: "sus".into(),
                title: "Beta".into(),
                artist: "Zed".into(),
                designer: "Charlie".into(),
                difficulty: "MAS".into(),
                level: "9+".into(),
                bpm: Some(150.0),
                jacket_path: None,
                modified_unix: 100,
                file_size: 10,
            },
            LocalChartEntry {
                path_str: "b.mgxc".into(),
                root_dir: "/".into(),
                folder: ".".into(),
                file_name: "b.mgxc".into(),
                ext: "mgxc".into(),
                title: "Alpha".into(),
                artist: "Amy".into(),
                designer: "Bob".into(),
                difficulty: "ULT".into(),
                level: "14+".into(),
                bpm: Some(210.0),
                jacket_path: None,
                modified_unix: 200,
                file_size: 20,
            },
        ];
        let mut order = vec![0, 1];
        sort_local_indices(&mut order, &local, LocalSortField::Level, SortDirection::Desc);
        assert_eq!(order, vec![1, 0]);
        sort_local_indices(&mut order, &local, LocalSortField::Level, SortDirection::Asc);
        assert_eq!(order, vec![0, 1]);
        sort_local_indices(&mut order, &local, LocalSortField::Designer, SortDirection::Asc);
        assert_eq!(order, vec![1, 0]);
        sort_local_indices(&mut order, &local, LocalSortField::Bpm, SortDirection::Desc);
        assert_eq!(order, vec![1, 0]);
    }
}
