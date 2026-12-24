//! Text boxes with resolved placement and styling, produced by scene players and drawn by the renderer.

/// Horizontal text alignment emitted for a [`SurfRideTextSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSlotAlign {
    Left,
    Center,
    Right,
}

/// Vertical text alignment emitted for a [`SurfRideTextSlot`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextSlotVAlign {
    Top,
    Middle,
    Bottom,
}

/// One resolved screen-space text slot produced by a SurfRide `TEXT` or text-placeholder `CIMG`.
#[derive(Debug, Clone)]
pub struct SurfRideTextSlot {
    pub cast_name: String,
    pub text: String,
    /// Bounding box in framebuffer pixels `[x, y, width, height]`.
    pub rectangle: [f32; 4],
    pub color: [f32; 4],
    pub align: TextSlotAlign,
    pub valign: TextSlotVAlign,
    /// Nominal point size from `SurfRideProject::fonts[TEXT.font_index]` (e.g. `14.0`, `18.0`, `24.0`, `32.0`, `60.0`).
    pub font_point_size: Option<f32>,
    /// `TEXT.scale.x` multiplier from the SurfRide `TEXT` chunk.
    pub font_scale_x: f32,
    /// `TEXT.scale.y` multiplier from the SurfRide `TEXT` chunk.
    pub font_scale: f32,
    /// World cast scale mapped to framebuffer pixels (`[rw / local_w, rh / local_h]`).
    pub cast_scale: [f32; 2],
    pub font_parameter: Option<SurfRideFontParameter>,
    /// `true` when already rendered directly into the framebuffer using authentic SEGA `.rfz` fonts.
    pub rendered_by_rfo: bool,
}

/// Extended font/text styling parameters parsed from `CATL`/`CATR` `FontParamData`.
#[derive(Debug, Clone, Copy)]
pub struct SurfRideFontParameter {
    pub face_id: i32,
    pub vertical: bool,
    pub monospaced: bool,
    pub word_wrap: bool,
    pub display_shadow: bool,
    pub shadow_offset: [f32; 2],
    pub shadow_color: [f32; 4],
    pub point_size: [f32; 2],
    pub outline: f32,
    pub outline_color: [f32; 4],
    pub italic: bool,
    pub bold: bool,
    pub no_wrap_put_mode: u8,
    pub scroll_speed: f32,
    pub scroll_wait: f32,
}

/// Horizontal and vertical point size of text without font parameters.
const DEFAULT_POINT_SIZE: [f32; 2] = [32.0, 32.0];
/// Marquee speed of text without font parameters.
const DEFAULT_SCROLL_SPEED: f32 = 40.0;
impl Default for SurfRideFontParameter {
    fn default() -> Self {
        Self {
            face_id: 0,
            vertical: false,
            monospaced: false,
            word_wrap: true,
            display_shadow: false,
            shadow_offset: [0.0, 0.0],
            shadow_color: [0.0, 0.0, 0.0, 1.0],
            point_size: DEFAULT_POINT_SIZE,
            outline: 0.0,
            outline_color: [0.0, 0.0, 0.0, 1.0],
            italic: false,
            bold: false,
            no_wrap_put_mode: 0,
            scroll_speed: DEFAULT_SCROLL_SPEED,
            scroll_wait: 1.0,
        }
    }
}
