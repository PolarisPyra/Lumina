//! Presents the game view inside a GPUI pane.

use chunithm_fumen::playback::CompiledChart;
use chunithm_play::input::InputState;
use chunithm_play::{ChartInformation, PlaySession};
use gpui::{App, Bounds, ContentMask, Pixels, Window, fill};
use lumina_graphics::raster::{Framebuffer, RendererCache};
use lumina_play_settings::PlaySettings;

use crate::frame_cache_key::frame_cache_key;
use crate::scene::try_active_chunithm_pack;
use crate::viewport::{fit_16_9, snap_to_device_pixels};

/// Limits of the framebuffer's width, in device pixels.
const SMALLEST_FRAMEBUFFER_WIDTH: f32 = 16.0;
const LARGEST_FRAMEBUFFER_WIDTH: f32 = 7680.0;
const SMALLEST_FRAMEBUFFER_HEIGHT: u32 = 9;
/// The framebuffer is 16:9.
const ASPECT_WIDTH: u32 = 16;
const ASPECT_HEIGHT: u32 = 9;

/// Records a new frame when something changed, then paints it into `bounds`.
///
/// Never blocks the UI thread on cold boot: if the CHUNITHM game data pack is still loading
/// on a background worker, paints the black viewport immediately and renders as soon as
/// prewarming completes.
pub fn paint_game_view(
    bounds: Bounds<Pixels>,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
    _focused: bool,
    cache: &mut RendererCache,
    window: &mut Window,
    _context: &mut App,
) {
    let outer = bounds;
    let Some(pack) = try_active_chunithm_pack(settings) else {
        window.paint_quad(fill(outer, gpui::black()));
        return;
    };

    let fitted = fit_16_9(outer);
    let scale = window.scale_factor();
    let framebuffer_width = (f32::from(fitted.size.width) * scale)
        .round()
        .clamp(SMALLEST_FRAMEBUFFER_WIDTH, LARGEST_FRAMEBUFFER_WIDTH) as u32;
    let framebuffer_height =
        (framebuffer_width * ASPECT_HEIGHT / ASPECT_WIDTH).max(SMALLEST_FRAMEBUFFER_HEIGHT);
    let bounds = snap_to_device_pixels(fitted, scale, framebuffer_width, framebuffer_height);
    let (framebuffer_width, framebuffer_height) =
        if cache.freeze_size && !cache.last_meshes.is_empty() {
            cache.last_framebuffer()
        } else {
            (framebuffer_width, framebuffer_height)
        };

    let key = frame_cache_key(
        framebuffer_width,
        framebuffer_height,
        chart,
        information,
        engine,
        input,
        settings,
        cache.jacket_key,
        cache.track_number,
    );
    let meshes = if cache.last_frame_key == key && !cache.last_meshes.is_empty() {
        cache.last_meshes.clone()
    } else {
        let framebuffer = cache
            .framebuffer
            .get_or_insert_with(|| Framebuffer::new(framebuffer_width, framebuffer_height));
        framebuffer.recycle_layers(std::mem::take(&mut cache.previous_meshes));
        framebuffer.resize(framebuffer_width, framebuffer_height);
        framebuffer.set_jacket(cache.custom_jacket.clone(), cache.jacket_key);
        framebuffer.set_track_number(cache.track_number);

        let text_slots = chunithm_field::render_scene(
            framebuffer,
            &pack,
            chart,
            information,
            engine,
            input,
            settings,
        );
        let next = framebuffer.finish_layers();
        cache.previous_meshes = std::mem::take(&mut cache.last_meshes);
        cache.last_meshes.clone_from(&next);
        cache.last_surfride_text = text_slots;
        cache.last_frame_key = key;
        cache.set_last_framebuffer((framebuffer_width, framebuffer_height));
        next
    };

    window.paint_quad(fill(outer, gpui::black()));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for mesh in meshes {
            window.paint_mesh(bounds, mesh);
        }
    });
}
