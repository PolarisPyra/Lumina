//! Chooses the CHUNITHM renderer for the active game data pack.

use std::sync::Arc;

use chunithm_field::ChunithmRuntimePack;
use chunithm_fumen::playback::CompiledChart;
use chunithm_play::input::InputState;
use chunithm_play::{ChartInformation, PlaySession};
use lumina_graphics::raster::Framebuffer;
use lumina_graphics::text_slot::SurfRideTextSlot;
use lumina_play_settings::{PlaySettings, SkinMode};

/// The loaded CHUNITHM game data when the settings ask for the CHUNITHM skin (blocking load).
pub(crate) fn active_chunithm_pack(settings: &PlaySettings) -> Option<Arc<ChunithmRuntimePack>> {
    if settings.skin_mode == SkinMode::ChunithmData {
        chunithm_field::get_or_load_pack(&settings.chunithm_data_directory)
    } else {
        None
    }
}

/// Returns the already-loaded CHUNITHM game data pack without blocking the UI thread.
pub(crate) fn try_active_chunithm_pack(settings: &PlaySettings) -> Option<Arc<ChunithmRuntimePack>> {
    if settings.skin_mode == SkinMode::ChunithmData {
        chunithm_field::try_get_loaded_pack(&settings.chunithm_data_directory)
    } else {
        None
    }
}

/// Renders the complete 3D playfield into `framebuffer` without touching GPUI.
pub fn render_3d_scene(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
) {
    let _ = render_3d_scene_with_text(framebuffer, chart, information, engine, input, settings);
}

/// Renders the complete 3D playfield and play interface into `framebuffer` using authentic CHUNITHM data.
pub fn render_3d_scene_with_text(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &PlaySession,
    input: &InputState,
    settings: &PlaySettings,
) -> Vec<SurfRideTextSlot> {
    if let Some(pack) = active_chunithm_pack(settings) {
        return chunithm_field::render_scene(
            framebuffer,
            &pack,
            chart,
            information,
            engine,
            input,
            settings,
        );
    }
    Vec::new()
}
