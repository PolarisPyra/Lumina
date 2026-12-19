//! Lumina chart editor.
//!
//! Usage: `lumina [/windowPosLeft=X /windowPosTop=Y] [--sekai] [CHART]`, where `CHART` is a
//! `.mgxc`, `.ugc` or `.sus` file and X and Y place the window's top-left corner (File > New
//! window passes them). Project SEKAI level data (`.json`, `.gz`, `LevelData`) as `CHART`, or
//! `--sekai` alone, starts in the Project SEKAI editor; the switch at the top right of the chart
//! view changes between the two editors.

// Rust guideline compliant 2026-10-09

// Release builds are a GUI app on Windows: no console window behind the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod air_shapes;
mod app_icon;
mod brush;
mod button;
mod chrome;
mod command_line;
mod curved_slide;
mod design;
mod fonts;
mod front_view;
mod gap_fill;
mod hit;
mod i18n;
mod icons;
mod input;
mod layout;
mod menus;
mod note_filter;
mod overlay;
mod overview;
mod palette;
mod patterns;
mod pen;
mod reference_images;
mod scroll_frame;
mod scrollbar;
mod sekai;
mod select;
mod settings;
mod shell;
mod single_instance;
mod slide_presets;
mod slider;
mod split;
mod timeline;
mod toggle;
mod update;
mod view_cursor;
mod waveform;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, point, px, size};

use crate::shell::Shell;

/// Default size of the window when it first opens (1920×1080, 16:9).
const WINDOW_SIZE: (f32, f32) = (1920.0, 1080.0);

/// Clamps `WINDOW_SIZE` to fit within the primary display when the display is smaller than 1920×1080.
fn initial_window_size(cx: &App) -> gpui::Size<gpui::Pixels> {
    let (mut w, mut h) = WINDOW_SIZE;
    if let Some(display) = cx.primary_display() {
        let avail = display.bounds().size;
        let avail_w = f32::from(avail.width);
        let avail_h = f32::from(avail.height);
        if avail_w > 0.0 && avail_h > 0.0 && (w > avail_w || h > avail_h) {
            let scale = (avail_w / w).min(avail_h / h);
            w = (w * scale).floor().max(640.0);
            h = (h * scale).floor().max(360.0);
        }
    }
    size(px(w), px(h))
}

fn main() {
    let sekai_workspace = std::env::args_os().any(|arg| arg == "--sekai");
    let command_line = command_line::parse(std::env::args_os().skip(1).filter(|arg| arg != "--sekai"));
    if let Some(chart) = single_instance::should_forward(&command_line) {
        let abs = single_instance::absolutize(chart);
        if single_instance::try_forward_open(&abs) {
            return;
        }
    }
    app_icon::integrate();
    if let Err(error) = update::clear_previous() {
        eprintln!("Cannot remove the version the last update replaced: {error}");
    }
    let mut ipc = single_instance::bind_default();
    gpui_platform::application().with_assets(icons::Assets).run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        // Without Inter the windows fall back to the system's sans-serif font.
        if let Err(error) = fonts::load(cx) {
            eprintln!("Cannot load the Inter font: {error}");
        }
        // The theme the last run was left in, before anything is drawn.
        let theme = settings::Settings::load(&settings::data_dir()).map_or(0, |settings| settings.theme);
        design::set_mode(design::Mode::from_setting(theme));
        cx.set_prompt_builder(shell::prompt::build);
        let mut bounds = Bounds::centered(None, initial_window_size(cx), cx);
        // `SetWindowPos` with `SWP_NOSIZE`: only the corner moves.
        if let Some((left, top)) = command_line.position {
            #[expect(clippy::cast_precision_loss, reason = "screen coordinates are far below 2^24")]
            let origin = point(px(left as f32), px(top as f32));
            bounds.origin = origin;
        }
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            app_id: Some(app_icon::APP_ID.into()),
            icon: app_icon::window_icon(),
            // Lumina draws its own title bar, except on macOS, which keeps its native one.
            titlebar: (!cfg!(target_os = "macos"))
                .then(|| TitlebarOptions { appears_transparent: true, ..Default::default() }),
            window_decorations: (!cfg!(target_os = "macos")).then_some(WindowDecorations::Client),
            ..Default::default()
        };
        let listener = ipc.take();
        let opened = design::open_window(options, cx, |window, cx| {
            let shell = cx.new(|cx| Shell::new(command_line.chart.as_deref(), sekai_workspace, listener, window, cx));
            let closing = shell.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                closing.update(cx, |shell, cx| shell.should_close(window, cx)).unwrap_or(true)
            });
            shell
        });
        assert!(opened.is_some(), "the main window can be opened");
    });
}
