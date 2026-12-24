//! Chooses the renderer for the active skin.

use std::sync::Arc;

use chunithm_charting::playback::CompiledChart;
use chunithm_gameplay::input::InputState;
use chunithm_gameplay::{ChartInformation, GameEngine};
use chunithm_rendering::ChunithmRuntimePack;
use lumina_graphics::raster::Framebuffer;
use lumina_graphics::text_slot::SurfRideTextSlot;
use lumina_play_settings::{PlaySettings, SkinMode};

/// The loaded CHUNITHM game data when the settings ask for the CHUNITHM skin.
pub(crate) fn active_chunithm_pack(settings: &PlaySettings) -> Option<Arc<ChunithmRuntimePack>> {
    if settings.skin_mode == SkinMode::ChunithmData {
        chunithm_rendering::get_or_load_pack(&settings.chunithm_data_directory)
    } else {
        None
    }
}

/// Renders the complete 3D playfield into `framebuffer` without touching GPUI.
pub fn render_3d_scene(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &GameEngine,
    input: &InputState,
    settings: &PlaySettings,
) {
    let _ = render_3d_scene_with_text(framebuffer, chart, information, engine, input, settings);
}

/// Renders the complete 3D playfield and play interface into `framebuffer`.
///
/// Returns the SurfRide text slots to paint over it (empty with the UMIGURI skin).
pub fn render_3d_scene_with_text(
    framebuffer: &mut Framebuffer,
    chart: &CompiledChart,
    information: &ChartInformation,
    engine: &GameEngine,
    input: &InputState,
    settings: &PlaySettings,
) -> Vec<SurfRideTextSlot> {
    if let Some(pack) = active_chunithm_pack(settings) {
        return chunithm_rendering::render_scene(framebuffer, &pack, chart, information, engine, input, settings);
    }
    umiguri_rendering::render_scene(framebuffer, chart, information, engine, input, settings);
    Vec::new()
}
