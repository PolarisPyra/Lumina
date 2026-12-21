//! File > Chart Browser...: searchable catalog of every CHUNITHM song and difficulty in the
//! configured CHUNITHM game data directory (`A000` + `options/A*`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, RenderImage, ScrollHandle, Subscription,
    WeakEntity, Window, div, img, prelude::*, px, rgb,
};
use image::{Frame, RgbaImage, imageops::FilterType};
use margrete_model::Difficulty;
use umiguri::chunithm_fs::{ChunithmCatalog, FumenEntry, MusicEntry};

use super::Shell;
use super::panes::decode_jacket_texture;
use crate::button::Button;
use crate::design::{DialogSpec, TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::input::{Input, InputEvent, InputState};

const MAX_VISIBLE_SONGS: usize = 120;
const JACKET_THUMB_PX: u32 = 80;
const JACKET_DISPLAY_PX: f32 = 38.0;
const JACKET_BATCH_SIZE: usize = 16;

pub(super) struct ChartBrowserDialog {
    shell: WeakEntity<Shell>,
    catalog: Option<Arc<ChunithmCatalog>>,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    diff_filter: Option<Difficulty>,
    filtered: Vec<usize>,
    jackets: HashMap<PathBuf, Option<Arc<RenderImage>>>,
    loading: HashSet<PathBuf>,
    load_gen: u64,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl ChartBrowserDialog {
    fn new(shell: WeakEntity<Shell>, data_dir: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let catalog = umiguri::chunithm_fs::catalog_for_dir(data_dir);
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
            catalog,
            search,
            _search_sub: search_sub,
            query: String::new(),
            diff_filter: None,
            filtered: Vec::new(),
            jackets: HashMap::new(),
            loading: HashSet::new(),
            load_gen: 0,
            scroll: ScrollHandle::new(),
            focus,
        };
        dialog.rebuild_filter(cx);
        dialog
    }

    fn rebuild_filter(&mut self, cx: &mut Context<Self>) {
        self.filtered = self
            .catalog
            .as_deref()
            .map_or_else(Vec::new, |cat| filter_catalog_songs(&cat.music, &self.query, self.diff_filter));
        self.queue_visible_jackets(cx);
    }

    fn queue_visible_jackets(&mut self, cx: &mut Context<Self>) {
        let Some(cat) = self.catalog.as_deref() else {
            return;
        };
        self.load_gen += 1;
        let load_gen = self.load_gen;
        let mut pending = Vec::new();
        for &song_idx in self.filtered.iter().take(MAX_VISIBLE_SONGS) {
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

    fn open_fumen(&self, song: &MusicEntry, fumen: &FumenEntry, window: &mut Window, cx: &mut Context<Self>) {
        let song_clone = song.clone();
        let fumen_clone = fumen.clone();
        let shell = self.shell.clone();
        crate::design::close_dialog(window, cx);
        window.defer(cx, move |window, cx| {
            if let Some(shell) = shell.upgrade() {
                shell.update(cx, |shell, cx| {
                    shell.open_chunithm_music_chart(&song_clone, &fumen_clone, window, cx);
                });
            }
        });
    }

    fn close(window: &mut Window, cx: &mut Context<Self>) {
        crate::design::close_dialog(window, cx);
    }

    fn open_preferences(&self, window: &mut Window, cx: &mut Context<Self>) {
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
            Self::close(window, cx);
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
    #[allow(clippy::too_many_lines, reason = "modal layout for search bar, difficulty filters, and scrollable song list")]
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = ui();
        let total_songs = self.catalog.as_ref().map_or(0, |c| c.music.len());
        let matched_count = self.filtered.len();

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

        let body = if let Some(cat) = self.catalog.clone() {
            if cat.music.is_empty() {
                div()
                    .flex_1()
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
                let mut list = div()
                    .id("chart-browser-list")
                    .flex_1()
                    .min_h(px(340.0))
                    .max_h(px(420.0))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .border_1()
                    .border_color(palette.border)
                    .rounded(px(radius::CONTROL))
                    .bg(palette.base);

                for (row_idx, &song_idx) in self.filtered.iter().take(MAX_VISIBLE_SONGS).enumerate() {
                    let song = &cat.music[song_idx];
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
                        .and_then(|path| self.jackets.get(path))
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
                    list = list.child(
                        div()
                            .w_full()
                            .px(px(10.0))
                            .py(px(6.0))
                            .bg(row_bg)
                            .border_b_1()
                            .border_color(palette.border)
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.0))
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
                            .child(div().flex_none().flex().items_center().gap(px(4.0)).children(diffs)),
                    );
                }

                if matched_count > MAX_VISIBLE_SONGS {
                    list = list.child(
                        div()
                            .px(px(10.0))
                            .py(px(8.0))
                            .type_caption()
                            .text_color(palette.text_muted)
                            .child(format!(
                                "Showing first {MAX_VISIBLE_SONGS} of {matched_count} matches — narrow your search to see more."
                            )),
                    );
                }
                list.into_any_element()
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
            .gap(px(10.0))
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
                            .child(format!("{matched_count} / {total_songs}")),
                    ),
            )
            .child(div().flex().items_center().gap(px(4.0)).children(filter_pills))
            .child(body)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .pt(px(4.0))
                    .child(
                        Button::new("cb-close")
                            .label(i18n::ui("Close", "閉じる"))
                            .on_click(cx.listener(|_, _, window, cx| Self::close(window, cx))),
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

impl Shell {
    /// Opens File > Chart Browser... modal listing all CHUNITHM songs from the game directory.
    pub(super) fn open_chart_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity().downgrade();
        let data_dir = self.settings.umiguri.chunithm_data_dir.clone();
        let title = i18n::ui("CHUNITHM Chart Browser", "CHUNITHM 譜面ブラウザ");
        self.open_dialog(DialogSpec::modal(title, size::DIALOG_LG), window, cx, move |window, cx| {
            let shell = shell.clone();
            cx.new(|cx| ChartBrowserDialog::new(shell, &data_dir, window, cx))
        });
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
