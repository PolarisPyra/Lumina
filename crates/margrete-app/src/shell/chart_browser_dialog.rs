//! File > Chart Browser...: searchable catalog of every CHUNITHM song and difficulty in the
//! configured CHUNITHM game data directory (`A000` + `options/A*`), plus Favorites, Recently
//! Played, BGM Preview, and a multi-format Local Library tab.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, PathPromptOptions, RenderImage, Subscription,
    UniformListScrollHandle, WeakEntity, Window, div, img, prelude::*, px, rgb, uniform_list,
};
use image::{Frame, RgbaImage, imageops::FilterType};
use margrete_audio::{Engine, Volumes};
use margrete_model::Difficulty;
use umiguri::chunithm_fs::{ChunithmCatalog, FumenEntry, MusicEntry};

use super::Shell;
use super::panes::decode_jacket_texture;
use crate::button::Button;
use crate::design::{DialogSpec, TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::input::{Input, InputEvent, InputState};

const JACKET_THUMB_PX: u32 = 80;
const JACKET_DISPLAY_PX: f32 = 38.0;
const JACKET_BATCH_SIZE: usize = 16;
const LOCAL_CHART_EXTS: &[&str] = &["c2s", "sus", "usc", "scp", "mgxc", "mgcf", "ugc"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserTab {
    Catalog,
    Favorites,
    Recent,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SortMode {
    Id,
    Title,
    LevelDesc,
    LevelAsc,
}

impl SortMode {
    const fn label(self) -> &'static str {
        match self {
            Self::Id => "ID",
            Self::Title => "Title",
            Self::LevelDesc => "Lv ↓",
            Self::LevelAsc => "Lv ↑",
        }
    }

    const fn next(self) -> Self {
        match self {
            Self::Id => Self::Title,
            Self::Title => Self::LevelDesc,
            Self::LevelDesc => Self::LevelAsc,
            Self::LevelAsc => Self::Id,
        }
    }
}

#[derive(Debug, Clone)]
struct LocalChartEntry {
    path: PathBuf,
    name: String,
    folder: String,
    ext: String,
}

pub(super) struct ChartBrowserDialog {
    shell: WeakEntity<Shell>,
    data_dir: String,
    catalog: Option<Arc<ChunithmCatalog>>,
    genres: Vec<String>,
    tab: BrowserTab,
    sort: SortMode,
    genre_filter: Option<String>,
    favorites: HashSet<u32>,
    recent: Vec<u32>,
    local_dir: String,
    local_charts: Vec<LocalChartEntry>,
    filtered_local: Vec<usize>,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    diff_filter: Option<Difficulty>,
    filtered: Vec<usize>,
    jackets: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    loading: HashSet<PathBuf>,
    load_gen: u64,
    preview_song_id: Option<u32>,
    preview_loading_id: Option<u32>,
    preview_engine: Option<Engine>,
    scroll: UniformListScrollHandle,
    local_scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl ChartBrowserDialog {
    fn new(
        shell: WeakEntity<Shell>,
        data_dir: String,
        favorites: Vec<u32>,
        recent: Vec<u32>,
        local_dir: String,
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
        let local_charts = if local_dir.is_empty() {
            Vec::new()
        } else {
            scan_local_charts(Path::new(&local_dir))
        };
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(i18n::ui("Search by title, artist, genre, or ID...", "曲名・アーティスト・ジャンル・IDで検索..."))
        });
        let search_sub = cx.subscribe(&search, |this, state, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.rebuild_filter(cx);
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let mut dialog = Self {
            shell,
            data_dir,
            catalog,
            genres,
            tab: BrowserTab::Catalog,
            sort: SortMode::Id,
            genre_filter: None,
            favorites: favorites.into_iter().collect(),
            recent,
            local_dir,
            local_charts,
            filtered_local: Vec::new(),
            search,
            _search_sub: search_sub,
            query: String::new(),
            diff_filter: None,
            filtered: Vec::new(),
            jackets: HashMap::new(),
            loading: HashSet::new(),
            load_gen: 0,
            preview_song_id: None,
            preview_loading_id: None,
            preview_engine: None,
            scroll: UniformListScrollHandle::new(),
            local_scroll: UniformListScrollHandle::new(),
            focus,
        };
        dialog.rebuild_filter(cx);
        dialog
    }

    fn rebuild_filter(&mut self, cx: &mut Context<Self>) {
        if let Some(cat) = self.catalog.as_deref() {
            let mut list = filter_catalog_songs(&cat.music, &self.query, self.diff_filter);
            if let Some(genre) = &self.genre_filter {
                list.retain(|&idx| cat.music[idx].genre == *genre);
            }
            match self.tab {
                BrowserTab::Favorites => {
                    list.retain(|&idx| self.favorites.contains(&cat.music[idx].num_id));
                }
                BrowserTab::Recent => {
                    let order: HashMap<u32, usize> =
                        self.recent.iter().enumerate().map(|(pos, &id)| (id, pos)).collect();
                    list.retain(|&idx| order.contains_key(&cat.music[idx].num_id));
                    list.sort_by_key(|&idx| order.get(&cat.music[idx].num_id).copied().unwrap_or(usize::MAX));
                }
                BrowserTab::Catalog | BrowserTab::Local => {}
            }
            if self.tab != BrowserTab::Recent {
                sort_catalog_indices(&mut list, &cat.music, self.sort, self.diff_filter);
            }
            self.filtered = list;
            self.queue_jackets_for_range(0..self.filtered.len().min(24), cx);
        } else {
            self.filtered.clear();
        }

        let q = self.query.trim().to_ascii_lowercase();
        self.filtered_local = self
            .local_charts
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                q.is_empty()
                    || entry.name.to_ascii_lowercase().contains(&q)
                    || entry.folder.to_ascii_lowercase().contains(&q)
                    || entry.ext.contains(&q)
            })
            .map(|(i, _)| i)
            .collect();
    }

    fn queue_jackets_for_range(&mut self, range: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let Some(cat) = self.catalog.as_deref() else {
            return;
        };
        let end = range.end.min(self.filtered.len());
        let start = range.start.min(end);
        let mut pending = Vec::new();
        for &song_idx in &self.filtered[start..end] {
            if let Some(path) = &cat.music[song_idx].jacket_path
                && !self.jackets.contains_key(path)
                && self.loading.insert(path.clone())
            {
                pending.push(path.clone());
            }
        }
        if pending.is_empty() {
            return;
        }
        self.load_gen += 1;
        let load_gen = self.load_gen;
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
                        this.loading.remove(&path);
                        this.jackets.insert(path, thumb);
                    }
                    if this.load_gen != load_gen {
                        should_stop = true;
                        for path in remaining.by_ref() {
                            this.loading.remove(&path);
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

    fn toggle_favorite(&mut self, song_id: u32, window: &mut Window, cx: &mut Context<Self>) {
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
        if self.tab == BrowserTab::Favorites {
            self.rebuild_filter(cx);
        }
        cx.notify();
    }

    fn choose_local_dir(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = PathPromptOptions { files: false, directories: true, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        let shell = self.shell.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return };
            let Some(dir) = paths.into_iter().next() else { return };
            let dir_str = dir.to_string_lossy().into_owned();
            let scanned = cx.background_executor().spawn(async move { scan_local_charts(&dir) }).await;
            this.update_in(cx, |this, window, cx| {
                this.local_dir.clone_from(&dir_str);
                this.local_charts = scanned;
                this.rebuild_filter(cx);
                let dir_for_shell = dir_str.clone();
                let shell = shell.clone();
                window.defer(cx, move |_, cx| {
                    if let Some(shell) = shell.upgrade() {
                        shell.update(cx, |shell, _| {
                            shell.settings.chart_browser_local_dir = dir_for_shell;
                        });
                    }
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn open_local_chart(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_preview();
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

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            let _ = &self.focus;
            self.close(window, cx);
            cx.stop_propagation();
        }
    }
}

impl Focusable for ChartBrowserDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn diff_badge_color(diff: Difficulty) -> u32 {
    match diff {
        Difficulty::Basic => 0x22_a855,
        Difficulty::Advanced => 0xe0_8b1e,
        Difficulty::Expert => 0xd9_3b55,
        Difficulty::Master => 0x9b_3be8,
        Difficulty::Ultima => 0x22_2226,
        Difficulty::WorldsEnd => 0x1e_88e5,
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

impl Render for ChartBrowserDialog {
    #[allow(clippy::too_many_lines, reason = "modal layout for tabs, filters, virtualized song list, and local library")]
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let total_songs = self.catalog.as_ref().map_or(0, |c| c.music.len());
        let matched_count = if self.tab == BrowserTab::Local {
            self.filtered_local.len()
        } else {
            self.filtered.len()
        };

        let tabs = [
            (BrowserTab::Catalog, i18n::ui("CHUNITHM", "CHUNITHM")),
            (BrowserTab::Favorites, i18n::ui("Favorites", "お気に入り")),
            (BrowserTab::Recent, i18n::ui("Recent", "最近開いた譜面")),
            (BrowserTab::Local, i18n::ui("Local Library", "ローカル")),
        ]
        .into_iter()
        .enumerate()
        .map(|(idx, (tab, label))| {
            let active = self.tab == tab;
            div()
                .id(("cb-tab", idx))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(radius::CONTROL))
                .text_xs()
                .cursor_pointer()
                .bg(if active { palette.accent } else { palette.interactive })
                .text_color(if active { palette.on_accent } else { palette.text })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.tab = tab;
                    this.rebuild_filter(cx);
                    cx.notify();
                }))
                .child(label)
        });

        let filter_pills: Vec<_> = [
            (None, "All"),
            (Some(Difficulty::Basic), "BAS"),
            (Some(Difficulty::Advanced), "ADV"),
            (Some(Difficulty::Expert), "EXP"),
            (Some(Difficulty::Master), "MAS"),
            (Some(Difficulty::Ultima), "ULT"),
            (Some(Difficulty::WorldsEnd), "WE"),
        ]
        .into_iter()
        .enumerate()
        .map(|(idx, (diff, label))| {
            let active = self.diff_filter == diff;
            div()
                .id(("cb-diff", idx))
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px(radius::CONTROL))
                .text_xs()
                .cursor_pointer()
                .bg(if active { palette.accent } else { palette.interactive })
                .text_color(if active { palette.on_accent } else { palette.text })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.diff_filter = diff;
                    this.rebuild_filter(cx);
                    cx.notify();
                }))
                .child(label)
        })
        .collect();

        let genre_pills: Vec<_> = std::iter::once(None)
            .chain(self.genres.iter().cloned().map(Some))
            .enumerate()
            .map(|(idx, genre)| {
                let active = self.genre_filter == genre;
                let label = genre.clone().unwrap_or_else(|| "All Genres".into());
                div()
                    .id(("cb-genre", idx))
                    .flex_none()
                    .px(px(7.0))
                    .py(px(2.0))
                    .rounded(px(radius::CONTROL))
                    .text_xs()
                    .cursor_pointer()
                    .bg(if active { palette.accent } else { palette.interactive })
                    .text_color(if active { palette.on_accent } else { palette.text })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.genre_filter.clone_from(&genre);
                        this.rebuild_filter(cx);
                        cx.notify();
                    }))
                    .child(label)
            })
            .collect();

        let body = if self.tab == BrowserTab::Local {
            if self.local_dir.is_empty() {
                div()
                    .flex_1()
                    .min_h(px(340.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .type_body()
                            .text_color(palette.text_muted)
                            .child(i18n::ui(
                                "Choose a folder to browse local .sus, .usc, .scp, .mgxc, .mgcf, .ugc, and .c2s charts.",
                                "ローカル譜面フォルダ (.sus/.usc/.scp/.mgxc/.mgcf/.ugc/.c2s) を選択してください。",
                            )),
                    )
                    .child(
                        Button::new("cb-pick-local")
                            .label(i18n::ui("Choose Folder...", "フォルダを選択..."))
                            .on_click(cx.listener(|this, _, window, cx| this.choose_local_dir(window, cx))),
                    )
                    .into_any_element()
            } else {
                let local_count = self.filtered_local.len();
                let list = uniform_list(
                    "chart-browser-local-list",
                    local_count,
                    cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                        let palette = ui();
                        range
                            .map(|row_idx| {
                                let entry = &this.local_charts[this.filtered_local[row_idx]];
                                let path = entry.path.clone();
                                let row_bg = if row_idx % 2 == 0 { palette.raised } else { palette.base };
                                div()
                                    .id(("cb-local-row", row_idx))
                                    .w_full()
                                    .h(px(46.0))
                                    .px(px(10.0))
                                    .bg(row_bg)
                                    .border_b_1()
                                    .border_color(palette.border)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(10.0))
                                    .cursor_pointer()
                                    .hover(|st| st.bg(palette.interactive))
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_local_chart(path.clone(), window, cx);
                                    }))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(div().type_body().text_color(palette.text).truncate().child(entry.name.clone()))
                                            .child(div().type_caption().text_color(palette.text_muted).truncate().child(entry.folder.clone())),
                                    )
                                    .child(
                                        div()
                                            .px(px(7.0))
                                            .py(px(2.0))
                                            .rounded(px(radius::CONTROL))
                                            .bg(palette.interactive)
                                            .text_xs()
                                            .text_color(palette.text)
                                            .child(entry.ext.to_ascii_uppercase()),
                                    )
                            })
                            .collect()
                    }),
                )
                .track_scroll(&self.local_scroll)
                .h(px(370.0))
                .w_full();

                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(div().flex_1().min_w_0().type_caption().text_color(palette.text_muted).truncate().child(self.local_dir.clone()))
                            .child(
                                Button::new("cb-change-local")
                                    .small()
                                    .label(i18n::ui("Change Folder...", "フォルダを変更..."))
                                    .on_click(cx.listener(|this, _, window, cx| this.choose_local_dir(window, cx))),
                            ),
                    )
                    .child(
                        div()
                            .border_1()
                            .border_color(palette.border)
                            .rounded(px(radius::CONTROL))
                            .bg(palette.base)
                            .overflow_hidden()
                            .child(list),
                    )
                    .into_any_element()
            }
        } else if let Some(cat) = self.catalog.clone() {
            if cat.music.is_empty() {
                div()
                    .flex_1()
                    .min_h(px(340.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .type_body()
                            .text_color(palette.text_muted)
                            .child(i18n::ui("No CHUNITHM songs found in the configured directory.", "設定されたフォルダに譜面が見つかりませんでした。")),
                    )
                    .child(
                        Button::new("cb-prefs-empty")
                            .label(i18n::ui("Open Preferences...", "環境設定を開く..."))
                            .on_click(cx.listener(|this, _, window, cx| this.open_preferences(window, cx))),
                    )
                    .into_any_element()
            } else {
                let count = self.filtered.len();
                let list = uniform_list(
                    "chart-browser-list",
                    count,
                    cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                        this.queue_jackets_for_range(range.clone(), cx);
                        let palette = ui();
                        range
                            .map(|row_idx| {
                                let song_idx = this.filtered[row_idx];
                                let song = &cat.music[song_idx];
                                let song_id = song.num_id;
                                let cue_id = song.cue_id;
                                let is_fav = this.favorites.contains(&song_id);
                                let is_playing = this.preview_song_id == Some(song_id);
                                let is_loading_audio = this.preview_loading_id == Some(song_id);
                                let song_for_row = song.clone();

                                let diffs = song.fumens.iter().enumerate().map(|(fi, fumen)| {
                                    let s = song_for_row.clone();
                                    let f = fumen.clone();
                                    let bg = rgb(diff_badge_color(fumen.difficulty));
                                    let label = if fumen.difficulty == Difficulty::WorldsEnd {
                                        if song.we_tag.is_empty() {
                                            format!("WE ★{}", fumen.level_text)
                                        } else {
                                            format!("WE ★{} {}", fumen.level_text, song.we_tag)
                                        }
                                    } else {
                                        format!("{} {}", diff_short(fumen.difficulty), fumen.level_text)
                                    };
                                    div()
                                        .id(("cb-fumen", song_idx * 16 + fi))
                                        .px(px(7.0))
                                        .py(px(2.0))
                                        .rounded(px(radius::CONTROL))
                                        .bg(bg)
                                        .text_color(rgb(0xff_ffff))
                                        .text_xs()
                                        .cursor_pointer()
                                        .hover(|st| st.opacity(0.85))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_fumen(&s, &f, window, cx);
                                        }))
                                        .child(label)
                                });

                                let jacket = song
                                    .jacket_path
                                    .as_ref()
                                    .and_then(|path| this.jackets.get(path))
                                    .and_then(|opt| opt.as_ref())
                                    .cloned();
                                let mut thumb = div()
                                    .flex_none()
                                    .w(px(JACKET_DISPLAY_PX))
                                    .h(px(JACKET_DISPLAY_PX))
                                    .rounded(px(radius::CONTROL))
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(palette.border)
                                    .bg(palette.interactive);
                                if let Some(image) = jacket {
                                    thumb = thumb.child(img(image).size_full());
                                }

                                let row_bg = if row_idx % 2 == 0 { palette.raised } else { palette.base };
                                div()
                                    .w_full()
                                    .h(px(52.0))
                                    .px(px(8.0))
                                    .bg(row_bg)
                                    .border_b_1()
                                    .border_color(palette.border)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .id(("cb-fav", song_idx))
                                            .flex_none()
                                            .w(px(20.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .text_sm()
                                            .text_color(if is_fav { rgb(0xff_cf33).into() } else { palette.text_muted })
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.toggle_favorite(song_id, window, cx);
                                            }))
                                            .child(if is_fav { "★" } else { "☆" }),
                                    )
                                    .child(
                                        div()
                                            .id(("cb-preview", song_idx))
                                            .flex_none()
                                            .w(px(22.0))
                                            .h(px(22.0))
                                            .rounded(px(radius::CONTROL))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .bg(if is_playing { palette.accent } else { palette.interactive })
                                            .text_color(if is_playing { palette.on_accent } else { palette.text })
                                            .text_xs()
                                            .on_click(cx.listener(move |this, _, _, cx| {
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
                                    .child(thumb)
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .type_body()
                                                    .text_color(palette.text)
                                                    .truncate()
                                                    .child(song.title.clone()),
                                            )
                                            .child(
                                                div()
                                                    .type_caption()
                                                    .text_color(palette.text_muted)
                                                    .truncate()
                                                    .child(format!(
                                                        "{}  •  {}  •  #{}",
                                                        song.artist, song.genre, song.num_id
                                                    )),
                                            ),
                                    )
                                    .child(div().flex_none().flex().items_center().gap(px(4.0)).children(diffs))
                            })
                            .collect()
                    }),
                )
                .track_scroll(&self.scroll)
                .h(px(390.0))
                .w_full();

                div()
                    .border_1()
                    .border_color(palette.border)
                    .rounded(px(radius::CONTROL))
                    .bg(palette.base)
                    .overflow_hidden()
                    .child(list)
                    .into_any_element()
            }
        } else {
            div()
                .flex_1()
                .min_h(px(200.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.0))
                .child(
                    div()
                        .type_body()
                        .text_color(palette.text_muted)
                        .child(i18n::ui(
                            "Set your CHUNITHM game data directory in Preferences to browse all game charts.",
                            "環境設定でCHUNITHMデータフォルダを設定すると、全譜面を閲覧・再生できます。",
                        )),
                )
                .child(
                    Button::new("cb-prefs")
                        .label(i18n::ui("Open Preferences...", "環境設定を開く..."))
                        .on_click(cx.listener(|this, _, window, cx| this.open_preferences(window, cx))),
                )
                .into_any_element()
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(div().flex().items_center().gap(px(4.0)).children(tabs))
                    .when(self.tab != BrowserTab::Local && self.tab != BrowserTab::Recent, |d| {
                        d.child(
                            div()
                                .id("cb-sort")
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(radius::CONTROL))
                                .bg(palette.interactive)
                                .text_color(palette.text)
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.sort = this.sort.next();
                                    this.rebuild_filter(cx);
                                    cx.notify();
                                }))
                                .child(format!("Sort: {}", self.sort.label())),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_1().child(Input::new(&self.search)))
                    .child(
                        div()
                            .type_caption()
                            .text_color(palette.text_muted)
                            .child(if self.tab == BrowserTab::Local {
                                format!("{matched_count} / {}", self.local_charts.len())
                            } else {
                                format!("{matched_count} / {total_songs}")
                            }),
                    ),
            )
            .when(self.tab != BrowserTab::Local, |d| {
                d.child(div().flex().items_center().gap(px(4.0)).children(filter_pills))
                    .when(!self.genres.is_empty(), |d2| {
                        d2.child(
                            div()
                                .id("cb-genre-row")
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .overflow_x_scroll()
                                .children(genre_pills),
                        )
                    })
            })
            .child(body)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .pt(px(4.0))
                    .child(
                        Button::new("cb-close")
                            .label(i18n::ui("Close", "閉じる"))
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            )
    }
}

fn decode_jacket_thumb(path: &Path) -> Option<Arc<RenderImage>> {
    let tex = decode_jacket_texture(path)?;
    let rgba = match Arc::try_unwrap(tex) {
        Ok(t) => RgbaImage::from_raw(t.width, t.height, t.rgba)?,
        Err(t) => RgbaImage::from_raw(t.width, t.height, t.rgba.clone())?,
    };
    let mut resized = if rgba.width() != JACKET_THUMB_PX || rgba.height() != JACKET_THUMB_PX {
        image::imageops::resize(&rgba, JACKET_THUMB_PX, JACKET_THUMB_PX, FilterType::Triangle)
    } else {
        rgba
    };
    for pixel in resized.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(resized)])))
}

fn sort_catalog_indices(
    indices: &mut [usize],
    music: &[MusicEntry],
    mode: SortMode,
    diff_filter: Option<Difficulty>,
) {
    let song_level = |song: &MusicEntry| -> f64 {
        if let Some(df) = diff_filter
            && let Some(f) = song.fumens.iter().find(|f| f.difficulty == df)
        {
            return f.chart_constant;
        }
        song.fumens
            .iter()
            .map(|f| f.chart_constant)
            .fold(0.0_f64, f64::max)
    };
    match mode {
        SortMode::Id => indices.sort_by_key(|&i| music[i].num_id),
        SortMode::Title => {
            indices.sort_by(|&a, &b| music[a].title.to_lowercase().cmp(&music[b].title.to_lowercase()));
        }
        SortMode::LevelDesc => {
            indices.sort_by(|&a, &b| {
                song_level(&music[b])
                    .total_cmp(&song_level(&music[a]))
                    .then_with(|| music[a].num_id.cmp(&music[b].num_id))
            });
        }
        SortMode::LevelAsc => {
            indices.sort_by(|&a, &b| {
                song_level(&music[a])
                    .total_cmp(&song_level(&music[b]))
                    .then_with(|| music[a].num_id.cmp(&music[b].num_id))
            });
        }
    }
}

fn scan_local_charts(root: &Path) -> Vec<LocalChartEntry> {
    let mut out = Vec::new();
    scan_local_charts_rec(root, root, 0, &mut out);
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

fn scan_local_charts_rec(root: &Path, dir: &Path, depth: usize, out: &mut Vec<LocalChartEntry>) {
    if depth > 4 || out.len() >= 4000 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            scan_local_charts_rec(root, &path, depth + 1, out);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext_lower = ext.to_ascii_lowercase();
        if !LOCAL_CHART_EXTS.contains(&ext_lower.as_str()) {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("chart")
            .to_owned();
        let folder = path
            .parent()
            .and_then(|p| p.strip_prefix(root).ok())
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ".".into());
        out.push(LocalChartEntry { path, name, folder, ext: ext_lower });
    }
}

impl Shell {
    /// Opens File > Chart Browser... modal listing all CHUNITHM songs from the game directory.
    pub(super) fn open_chart_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let data_dir = self.settings.umiguri.chunithm_data_dir.clone();
        let favorites = self.settings.chart_browser_favorites.clone();
        let recent = self.settings.chart_browser_recent.clone();
        let local_dir = self.settings.chart_browser_local_dir.clone();
        let title = i18n::ui("CHUNITHM Chart Browser", "CHUNITHM 譜面ブラウザ");
        self.open_dialog(DialogSpec::modal(title, size::DIALOG_LG), window, cx, move |window, cx| {
            let shell = shell.clone();
            let data_dir = data_dir.clone();
            let favorites = favorites.clone();
            let recent = recent.clone();
            let local_dir = local_dir.clone();
            cx.new(|cx| ChartBrowserDialog::new(shell, data_dir, favorites, recent, local_dir, window, cx))
        });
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
        let (chart, matched_stage) = match load_chunithm_chart_entry(song, fumen, &self.settings.umiguri.chunithm_data_dir) {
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

fn filter_catalog_songs(music: &[MusicEntry], query: &str, diff_filter: Option<Difficulty>) -> Vec<usize> {
    let q = query.trim().to_ascii_lowercase();
    let mut out = Vec::new();
    for (idx, song) in music.iter().enumerate() {
        if let Some(df) = diff_filter
            && !song.fumens.iter().any(|f| f.difficulty == df)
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
) -> Result<(margrete_model::Chart, Option<String>), String> {
    let bytes = std::fs::read(&fumen.c2s_path)
        .map_err(|err| format!("Cannot read {}: {err}", fumen.c2s_path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut chart = margrete_format::c2s::parse(&text)
        .map_err(|err| format!("{}: {err}", fumen.c2s_path.display()))?;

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

    if let Some(roots) = umiguri::chunithm_fs::resolve_chunithm_roots(std::path::Path::new(data_dir))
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
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let c2s_path = dir.join("0003_03.c2s");
        std::fs::write(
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
        ];

        assert_eq!(filter_catalog_songs(&songs, "", None), vec![0, 1]);
        assert_eq!(filter_catalog_songs(&songs, "nora2r", None), vec![0]);
        assert_eq!(filter_catalog_songs(&songs, "42", None), vec![1]);
        assert_eq!(filter_catalog_songs(&songs, "", Some(Difficulty::Master)), vec![0]);
        assert_eq!(filter_catalog_songs(&songs, "BBKK", Some(Difficulty::Expert)), Vec::<usize>::new());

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

        let _ = std::fs::remove_dir_all(&dir);
    }
}
