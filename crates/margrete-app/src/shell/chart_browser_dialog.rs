//! File > Chart Browser...: searchable catalog of every CHUNITHM song and difficulty in the
//! configured CHUNITHM game data directory (`A000` + `options/A*`).

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, Entity, FocusHandle, Focusable, KeyDownEvent, ScrollHandle, Subscription,
    WeakEntity, Window, div, prelude::*, px, rgb,
};
use margrete_model::Difficulty;
use umiguri::chunithm_fs::{ChunithmCatalog, FumenEntry, MusicEntry};

use super::Shell;
use crate::button::Button;
use crate::design::{DialogSpec, TypeScale as _, radius, size, ui};
use crate::i18n;
use crate::input::{Input, InputEvent, InputState};

/// Maximum rows rendered per filter pass so searching 1,800+ songs stays instant at 120 FPS.
const MAX_VISIBLE_SONGS: usize = 120;

pub(super) struct ChartBrowserDialog {
    shell: WeakEntity<Shell>,
    catalog: Option<Arc<ChunithmCatalog>>,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    diff_filter: Option<Difficulty>,
    filtered: Vec<usize>,
    scroll: ScrollHandle,
    focus: FocusHandle,
}

impl ChartBrowserDialog {
    fn new(shell: &Entity<Shell>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let data_dir = shell.read(cx).settings.umiguri.chunithm_data_dir.clone();
        let catalog = umiguri::chunithm_fs::catalog_for_dir(&data_dir);
        let search = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(i18n::ui("Search by title, artist, genre, or ID...", "曲名・アーティスト・ジャンル・IDで検索..."))
        });
        let search_sub = cx.subscribe(&search, |this, state, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(cx).value().to_string();
                this.rebuild_filter();
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let mut dialog = Self {
            shell: shell.downgrade(),
            catalog,
            search,
            _search_sub: search_sub,
            query: String::new(),
            diff_filter: None,
            filtered: Vec::new(),
            scroll: ScrollHandle::new(),
            focus,
        };
        dialog.rebuild_filter();
        dialog
    }

    fn rebuild_filter(&mut self) {
        self.filtered.clear();
        let Some(cat) = &self.catalog else { return };
        let q = self.query.trim().to_ascii_lowercase();
        for (idx, song) in cat.music.iter().enumerate() {
            if let Some(df) = self.diff_filter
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
            self.filtered.push(idx);
        }
    }

    fn open_fumen(&self, song: &MusicEntry, fumen: &FumenEntry, window: &mut Window, cx: &mut Context<Self>) {
        let song_clone = song.clone();
        let fumen_clone = fumen.clone();
        if let Some(shell) = self.shell.upgrade() {
            crate::design::close_dialog(window, cx);
            shell.update(cx, |shell, cx| {
                shell.open_chunithm_music_chart(&song_clone, &fumen_clone, window, cx);
            });
        }
    }

    fn close(&self, window: &mut Window, cx: &mut Context<Self>) {
        crate::design::close_dialog(window, cx);
    }

    fn open_preferences(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(shell) = self.shell.upgrade() {
            crate::design::close_dialog(window, cx);
            shell.update(cx, |shell, cx| {
                shell.open_preference_dialog(false, window, cx);
            });
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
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
                    this.rebuild_filter();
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
                        let label = format!("{} {}", diff_short(fumen.difficulty), fumen.level_text);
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
                            .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                    ),
            )
    }
}

impl Shell {
    /// Opens File > Chart Browser... modal listing all CHUNITHM songs from the game directory.
    pub(super) fn open_chart_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = cx.entity();
        let title = i18n::ui("CHUNITHM Chart Browser", "CHUNITHM 譜面ブラウザ");
        self.open_dialog(DialogSpec::modal(title, size::DIALOG_LG), window, cx, |window, cx| {
            cx.new(|cx| ChartBrowserDialog::new(&shell, window, cx))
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
        let Ok(bytes) = std::fs::read(&fumen.c2s_path) else {
            self.message = format!("Cannot read {}", fumen.c2s_path.display()).into();
            cx.notify();
            return;
        };
        let text = String::from_utf8_lossy(&bytes);
        let mut chart = match margrete_format::c2s::parse(&text) {
            Ok(c) => c,
            Err(err) => {
                self.message = format!("{}: {err}", fumen.c2s_path.display()).into();
                cx.notify();
                return;
            }
        };

        chart.meta.title = song.title.clone();
        chart.meta.sort_key = song.sort_name.clone();
        chart.meta.artist = song.artist.clone();
        chart.meta.genre = song.genre.clone();
        chart.meta.difficulty = fumen.difficulty;
        chart.meta.play_level = fumen.level_text.clone();
        chart.meta.chart_constant = fumen.chart_constant;
        chart.meta.song_id = format!("{:04}", song.num_id);
        chart.meta.we_attribute = song.we_tag.clone();
        if let Some(jacket) = &song.jacket_path {
            chart.meta.jacket = jacket.to_string_lossy().into_owned();
        }

        // Switch stage to the song's official stage if available in the CHUNITHM catalog.
        let data_dir = self.settings.umiguri.chunithm_data_dir.clone();
        if let Some(catalog) = umiguri::chunithm_fs::catalog_for_dir(&data_dir)
            && let Some(stage) = catalog.find_stage_by_num_id(song.stage_num_id)
            && self.settings.umiguri.stage_id != stage.id
        {
            self.settings.umiguri.stage_id = stage.id.clone();
        }

        // Decode BGM .awb -> cached .wav in ~/.cache/lumina/bgm/.
        if let Some(roots) = umiguri::chunithm_fs::resolve_chunithm_roots(std::path::Path::new(&data_dir))
            && let Some(awb_path) = umiguri::chunithm_fs::resolve_cue_awb(&roots, song.cue_id)
        {
            let cache_dir = bgm_cache_dir();
            if let Some(wav_path) = umiguri::chunithm_fs::decode_chunithm_bgm_to_wav(&awb_path, &cache_dir) {
                chart.meta.bgm_file = wav_path.to_string_lossy().into_owned();
            }
        }

        self.set_game(super::Game::Chunithm, window, cx);
        self.show(chart, None);
        self.load_waveform(cx);
        self.message = format!("Loaded {} [{} {}]", song.title, diff_short(fumen.difficulty), fumen.level_text).into();
        cx.notify();
    }
}

fn bgm_cache_dir() -> PathBuf {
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
