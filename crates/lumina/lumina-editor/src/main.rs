//! Lumina chart editor.
//!
//! Usage: `lumina [/windowPosLeft=X /windowPosTop=Y] [--sekai] [CHART]`, where `CHART` is a
//! `.c2s`, `.mgxc`, `.ugc`, `.sus`, `.usc`, `.json`, `.gz`, `.scp`, or `LevelData` file and X
//! and Y place the window's top-left corner (File > New window passes them). CHUNITHM chart
//! formats open in CHUNITHM and SEKAI/level formats open in Project SEKAI. Use --sekai to open
//! directly in Project SEKAI.

// Rust guideline compliant 2026-10-09

// Release builds are a GUI app on Windows: no console window behind the editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod air_shapes;
mod app_icon;
mod brush;
mod button;
mod chrome;
mod command_id;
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

use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions,
    point, px, size,
};

use crate::shell::Shell;

/// Default size of the window when it first opens (1920×1080, 16:9).
const WINDOW_SIZE: (f32, f32) = (1920.0, 1080.0);
/// Smallest size a window fitted to a small display gets.
const MIN_WINDOW_WIDTH: f32 = 640.0;
const MIN_WINDOW_HEIGHT: f32 = 360.0;

/// Clamps `WINDOW_SIZE` to fit within the primary display when the display is smaller than 1920×1080.
fn initial_window_size(context: &App) -> gpui::Size<gpui::Pixels> {
    let (mut w, mut h) = WINDOW_SIZE;
    if let Some(display) = context.primary_display() {
        let available = display.bounds().size;
        let available_width = f32::from(available.width);
        let available_height = f32::from(available.height);
        if available_width > 0.0 && available_height > 0.0 && (w > available_width || h > available_height) {
            let scale = (available_width / w).min(available_height / h);
            w = (w * scale).floor().max(MIN_WINDOW_WIDTH);
            h = (h * scale).floor().max(MIN_WINDOW_HEIGHT);
        }
    }
    size(px(w), px(h))
}

fn main() {
    let sekai_workspace = std::env::args_os().any(|argument| argument == "--sekai");
    let command_line =
        command_line::parse(std::env::args_os().skip(1).filter(|argument| argument != "--sekai"));
    if let Some(chart) = single_instance::should_forward(&command_line) {
        let absolute = single_instance::absolutize(chart);
        if single_instance::try_forward_open(&absolute) {
            return;
        }
    }
    std::thread::spawn(|| {
        app_icon::integrate();
        if let Err(error) = update::clear_previous() {
            eprintln!("Cannot remove the version the last update replaced: {error}");
        }
    });
    let mut instance_listener = single_instance::bind_default();
    gpui_platform::application()
        .with_assets(icons::Assets)
        .run(move |context: &mut App| {
            context.on_window_closed(|context, _| {
                if context.windows().is_empty() {
                    context.quit();
                }
            })
            .detach();
            // Without Inter the windows fall back to the system's sans-serif font.
            if let Err(error) = fonts::load(context) {
                eprintln!("Cannot load the Inter font: {error}");
            }
            // Migrate legacy Margrete config once before reading theme or shell settings.
            let config_directory = settings::data_directory();
            settings::migrate_legacy_config(&config_directory);
            // `InitInstance` chooses the language before it reads the preferences, whose key the
            // language names. Load settings once and hand them to `Shell::new`.
            let languages = i18n::initialize(&settings::app_directory(), &config_directory);
            let (loaded_settings, settings_error) = match settings::Settings::load(&config_directory) {
                Ok(settings) => (settings, None),
                Err(error) => (settings::Settings::default(), Some(error)),
            };
            design::set_mode(design::Mode::from_setting(loaded_settings.theme));
            context.set_prompt_builder(shell::prompt::build);
            let mut bounds = Bounds::centered(None, initial_window_size(context), context);
            // `SetWindowPos` with `SWP_NOSIZE`: only the corner moves.
            if let Some((left, top)) = command_line.position {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "screen coordinates are far below 2^24"
                )]
                let origin = point(px(left as f32), px(top as f32));
                bounds.origin = origin;
            }
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                app_id: Some(app_icon::APP_ID.into()),
                icon: app_icon::window_icon(),
                // Lumina draws its own title bar, except on macOS, which keeps its native one.
                titlebar: (!cfg!(target_os = "macos")).then(|| TitlebarOptions {
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_decorations: (!cfg!(target_os = "macos"))
                    .then_some(WindowDecorations::Client),
                ..Default::default()
            };
            let listener = instance_listener.take();
            let mut startup = Some((languages, config_directory, loaded_settings, settings_error));
            let opened = design::open_window(options, context, |window, context| {
                let (languages, config_directory, loaded_settings, settings_error) = startup
                    .take()
                    .expect("startup state is consumed once by the main window");
                let shell = context.new(|context| {
                    Shell::new(
                        command_line.chart.as_deref(),
                        sekai_workspace,
                        listener,
                        languages,
                        config_directory,
                        loaded_settings,
                        settings_error,
                        window,
                        context,
                    )
                });
                let closing = shell.downgrade();
                window.on_window_should_close(context, move |window, context| {
                    closing
                        .update(context, |shell, context| shell.should_close(window, context))
                        .unwrap_or(true)
                });
                shell
            });
            assert!(opened.is_some(), "the main window can be opened");
        });
}
