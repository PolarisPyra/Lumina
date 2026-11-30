//! Margrete chart editor.
//!
//! Usage: `margrete [/windowPosLeft=X /windowPosTop=Y] [CHART]`, where `CHART` is a `.mgxc`,
//! `.ugc` or `.sus` file and X and Y place the window's top-left corner (File > New window
//! passes them).

// Rust guideline compliant 2026-10-09

// Release builds are a GUI app on Windows: no console window behind the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod air_shapes;
mod app_icon;
mod brush;
mod command_line;
mod curved_slide;
mod fonts;
mod front_view;
mod hit;
mod i18n;
mod icons;
mod kit;
mod layout;
mod menus;
mod note_filter;
mod overview;
mod palette;
mod patterns;
mod pen;
mod reference_images;
mod scrollbar;
mod settings;
mod shell;
mod single_instance;
mod slide_presets;
mod split;
mod timeline;
mod view_cursor;
mod waveform;

use gpui::{App, AppContext, Bounds, WindowBounds, WindowOptions, point, px, size};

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
    let command_line = command_line::parse(std::env::args_os().skip(1));
    if let Some(chart) = single_instance::should_forward(&command_line) {
        let abs = single_instance::absolutize(chart);
        if single_instance::try_forward_open(&abs) {
            return;
        }
    }
    app_icon::integrate();
    let mut ipc = single_instance::bind_default();
    gpui::application().with_assets(icons::Assets).run(move |cx: &mut App| {
        // gpui-kit's components and their theme.
        gpui::init(cx);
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
        kit::set_mode(kit::Mode::from_setting(theme));
        kit::apply_theme(cx);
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
            ..Default::default()
        };
        let listener = ipc.take();
        let opened = kit::open_window(options, cx, |window, cx| {
            let shell = cx.new(|cx| Shell::new(command_line.chart.as_deref(), listener, window, cx));
            let closing = shell.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                closing.update(cx, |shell, cx| shell.should_close(window, cx)).unwrap_or(true)
            });
            shell
        });
        assert!(opened.is_some(), "the main window can be opened");
    });
}
