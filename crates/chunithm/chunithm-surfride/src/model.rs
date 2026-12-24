//! SEGA SurfRide `.srd` scene graph, texture atlas, cast, and animation data model.
//!
//! Decodes parsed [`VtbfNode`] trees from `vtbf.rs` into structured scenes, layers, casts
//! (`Null`, `Image`/`CIMG`, `Slice`/`CSLI`, `Reference`/`CRFD`, `Number`/`CNUM`, `Text`/`TEXT`),
//! texture crop tables (`TEX `/`CROP`), and animation keyframe tracks (`ANIM`/`MOT `/`TRK `/`KEY `).

use std::collections::HashMap;

use lumina_graphics::text_slot::SurfRideFontParameter;

use super::vtbf::{VtbfField, VtbfNode, VtbfValue, parse_vtbf, record_marker, value_type};

/// Field tags with the same meaning in every kind of chunk.
mod common_tag {
    pub const NAME: u8 = 3;
    pub const WIDTH: u8 = 64;
    pub const HEIGHT: u8 = 65;
}

/// Field tags of a texture (`TEX `) and its `CROP` table.
mod texture_tag {
    pub const NAME: u8 = 97;
    pub const CROP_RECTANGLE: u8 = 101;
}

/// Field tags of `FONT`.
mod font_tag {
    pub const FLAGS: u8 = 112;
    pub const SIZE_IN_PIXELS: u8 = 113;
}

/// Field tags of `CAM `.
mod camera_tag {
    pub const EYE: u8 = 18;
    pub const TARGET: u8 = 19;
    pub const FIELD_OF_VIEW: u8 = 20;
    pub const NEAR: u8 = 21;
    pub const FAR: u8 = 22;
}

/// The camera of a scene without one; each value also replaces a missing field of `CAM `.
mod default_camera {
    pub const EYE_Z: f32 = 1000.0;
    pub const FIELD_OF_VIEW_DEGREES: f32 = 45.0;
    pub const NEAR: f32 = 10.0;
    pub const FAR: f32 = 100_000.0;
}

/// Limits of the vertical field of view of a camera, in degrees.
pub(crate) const MINIMUM_FIELD_OF_VIEW_DEGREES: f32 = 5.0;
pub(crate) const MAXIMUM_FIELD_OF_VIEW_DEGREES: f32 = 140.0;

/// A full turn in SurfRide fixed-point angles (`0x10000` = 360 degrees).
const ANGLE_UNITS_PER_TURN: f32 = 65536.0;

/// Field tags of a scene animation (`ANMS`).
mod scene_animation_tag {
    pub const START_FRAME: u8 = 24;
    pub const END_FRAME: u8 = 25;
}

/// Field tags of a scene animation layer (`SANM`).
mod scene_animation_layer_tag {
    pub const ENABLED: u8 = 15;
}

/// Field tags of `LAYR`.
mod layer_tag {
    pub const FLAGS: u8 = 32;
    pub const MASK_BITSET: u8 = 35;
}

/// Bits of [`SurfRideLayer::flags`].
mod layer_flag {
    pub const THREE_DIMENSIONAL: u32 = 0x01;
    pub const STENCIL_MASK: u32 = 0x10;
}

/// Field tags of an attribute (`CATR`).
mod attribute_tag {
    /// Index of the cast or animation the attribute belongs to.
    pub const TARGET_INDEX: u8 = 81;
}

/// Field tags of a `NODE` record.
mod node_tag {
    pub const FLAGS: u8 = 48;
    pub const ATTACH_SLICE_INDEX: u8 = 50;
    pub const FIRST_CHILD: u8 = 60;
    pub const NEXT_SIBLING: u8 = 61;
}

/// Bits of [`SurfRideCast::node_flags`]; the methods that read them name where the game does.
mod node_flag {
    pub const DISPLAY_ENABLED: u32 = 0x100;
    pub const INHERIT_MATERIAL_COLOR: u32 = 0x200;
    pub const INHERIT_DISPLAY: u32 = 0x400;
    /// The rotation inherit mode takes bits 16 to 18 (`0x70000`).
    pub const ROTATION_INHERIT_MODE_SHIFT: u32 = 16;
    /// Applied after the shift.
    pub const ROTATION_INHERIT_MODE_BITS: u32 = 0x7;
    pub const INHERIT_ILLUMINATION_COLOR: u32 = 0x80000;
    pub const INHERIT_CROP0: u32 = 0x100000;
    pub const INHERIT_CROP1: u32 = 0x200000;
    pub const PRESERVE_PARENT_SCALE: u32 = 0x01000000;
}

/// Index of a `NODE` link that points nowhere.
const NO_INDEX: i32 = -1;

/// Field tags of a `TRS2` or `TRS3` record. Position, rotation and scale have their own tags in each.
mod transform_tag {
    pub const ILLUMINATION: u8 = 51;
    pub const POSITION_2D: u8 = 52;
    pub const ROTATION_2D: u8 = 53;
    pub const SCALE_2D: u8 = 54;
    pub const POSITION_3D: u8 = 55;
    pub const ROTATION_3D: u8 = 56;
    pub const SCALE_3D: u8 = 57;
    pub const COLOR: u8 = 58;
    pub const VISIBLE: u8 = 59;
}

/// Field tags shared by the items of `DATA` (`CIMG`, `CSLI`, `CNUM`, ...).
mod cast_data_tag {
    pub const PIVOT_X: u8 = 66;
    pub const PIVOT_Y: u8 = 67;
    pub const VERTEX_COLOR: u8 = 68;
    pub const FLAGS: u8 = 73;
    /// Texture and crop index pair in `CREF` and `CRE1`.
    pub const CROP_REFERENCE: u8 = 74;
    pub const PIVOT_TYPE: u8 = 75;
    /// Index of the cast the item belongs to.
    pub const CAST_INDEX: u8 = 81;
}

/// Bits of the flags of `CIMG`, `CSLI` and `CNUM` (tag 73).
mod cast_data_flag {
    pub const BLEND_MODE_BITS: u32 = 0x03;
    pub const BLEND_ADDITIVE: u32 = 1;
    pub const BLEND_SUBTRACT: u32 = 2;
    pub const BLEND_MULTIPLY: u32 = 3;
    pub const FLIP_X: u32 = 0x10;
    pub const FLIP_Y: u32 = 0x20;
    pub const TEXT_PLACEHOLDER: u32 = 0x100;
}

/// Field tags of `TEXT`.
mod text_tag {
    pub const SCALE: u8 = 54;
    pub const FLAGS: u8 = 120;
    pub const FONT_INDEX: u8 = 121;
    pub const DEFAULT_TEXT: u8 = 122;
}

/// Field tags of `CIMG` besides the shared ones.
mod image_tag {
    pub const CROP_INDEX0: u8 = 70;
    pub const CROP1_BLEND: u8 = 76;
    pub const CROP_INDEX1: u8 = 78;
}

/// Field tags of `CSLI` besides the shared ones.
mod slice_tag {
    pub const HORIZONTAL_COUNT: u8 = 129;
    pub const VERTICAL_COUNT: u8 = 130;
}

/// Field tags of a `SLIC` cell besides the width and the height.
mod slice_cell_tag {
    pub const COLOR: u8 = 58;
    pub const CROP_INDEX: u8 = 70;
    pub const FLAGS: u8 = 131;
}

/// A slice cast has at most three columns and three rows.
const MAXIMUM_SLICES_PER_AXIS: u32 = 3;

/// Field tags of `CRFD`.
mod reference_tag {
    pub const SCENE_NAME: u8 = 128;
    pub const LAYER_NAME: u8 = 129;
    pub const ANIMATION_INDEX: u8 = 130;
    pub const ANIMATION_NAME: u8 = 131;
    pub const FRAME: u8 = 132;
}

/// Field tags of `CNUM` besides the shared ones.
mod number_tag {
    pub const ALIGN_FLAGS: u8 = 120;
    pub const FLAG_COUNT: u8 = 128;
    pub const DEFAULT_INTEGER: u8 = 129;
    pub const DEFAULT_FRACTION: u8 = 130;
    pub const DIGIT_WIDTH: u8 = 131;
    pub const DIGIT_HEIGHT: u8 = 132;
    pub const PUNCTUATION_WIDTH: u8 = 133;
    pub const PUNCTUATION_HEIGHT: u8 = 134;
    pub const PUNCTUATION_SPACING: u8 = 135;
    pub const MAXIMUM_DIGITS: u8 = 137;
    pub const DIGIT_SPACING: u8 = 138;
    pub const FRACTION_DIGITS: u8 = 139;
    pub const COMMA_CROP: u8 = 145;
    pub const PLUS_CROP: u8 = 146;
    pub const MINUS_CROP: u8 = 147;
    pub const DOT_CROP: u8 = 148;
}

/// Field tags of `ANIM`.
mod animation_tag {
    pub const LENGTH: u8 = 86;
    pub const FLAGS: u8 = 95;
}

/// Bit of the `ANIM` flags: the animation wraps instead of finishing.
const ANIMATION_FLAG_LOOPING: u32 = 1;

/// The game's default animation length, which leaves the length to the tracks.
const LENGTH_FROM_TRACKS: i32 = -1;

/// Field tags of `MOT `.
mod motion_tag {
    pub const CAST_INDEX: u8 = 81;
}

/// Field tags of `TRK `.
mod track_tag {
    pub const KIND: u8 = 83;
    pub const FLAGS: u8 = 84;
    pub const START_FRAME: u8 = 88;
    pub const END_FRAME: u8 = 89;
}

/// Bit of [`SurfRideTrack::flags`]: the track repeats on its own.
const TRACK_FLAG_REPEAT: u32 = 0x100;

/// Field tags of `KEY `.
mod key_tag {
    /// Starts a new key.
    pub const FRAME: u8 = 90;
    pub const VALUE: u8 = 91;
    pub const INTERPOLATION: u8 = 92;
    pub const IN_SLOPE: u8 = 93;
    pub const OUT_SLOPE: u8 = 94;
}

/// Values of the `KEY ` interpolation field.
mod key_interpolation {
    pub const CONSTANT: u32 = 0;
    pub const LINEAR: u32 = 1;
    pub const HERMITE: u32 = 2;
}

/// Values of a `FontParamData` entry that is present but not a number.
mod font_parameter_fallback {
    pub const POINT_SIZE: f32 = 32.0;
    pub const SCROLL_SPEED: f32 = 40.0;
    pub const SCROLL_WAIT: f32 = 1.0;
}

/// A parsed SurfRide `.srd` project (`PROJ`).
#[derive(Debug, Clone)]
pub struct SurfRideProject {
    pub name: String,
    pub scenes: Vec<SurfRideScene>,
    pub textures: Vec<SurfRideTexture>,
    pub fonts: Vec<SurfRideFont>,
    pub texture_index_by_name: HashMap<String, usize>,
}

/// One font definition (`FONT`) in a SurfRide project.
#[derive(Debug, Clone)]
pub struct SurfRideFont {
    pub name: String,
    pub flags: u32,
    pub size_px: u16,
}

impl SurfRideFont {
    /// Extracts the nominal point/pixel size of this SurfRide font definition.
    ///
    /// CHUNITHM `.srd` `FONT` chunks store `size_px = 0` and encode the font size in the
    /// asset name (e.g. `RFO_SEGAKAKUGOTHIC_DB_24pt.rfz` -> `24.0`).
    #[must_use]
    pub fn point_size(&self) -> Option<f32> {
        if let Some(point_position) = self.name.rfind("pt") {
            let prefix = &self.name[..point_position];
            let digits_start = prefix
                .rfind(|c: char| !c.is_ascii_digit())
                .map_or(0, |i| i + 1);
            if let Ok(v) = prefix[digits_start..].parse::<f32>()
                && v > 0.0
            {
                return Some(v);
            }
        }
        (self.size_px > 0).then_some(f32::from(self.size_px))
    }
}

/// One 3D camera (`CAM `) attached to a SurfRide scene (`SCN `).
#[derive(Debug, Clone, Copy)]
pub struct SurfRideCamera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    /// Vertical field of view in degrees (decoded from SurfRide fixed-point `0x10000 = 360°`).
    pub fov_degrees: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for SurfRideCamera {
    fn default() -> Self {
        Self {
            eye: [0.0, 0.0, default_camera::EYE_Z],
            target: [0.0, 0.0, 0.0],
            fov_degrees: default_camera::FIELD_OF_VIEW_DEGREES,
            near: default_camera::NEAR,
            far: default_camera::FAR,
        }
    }
}

/// One layer entry inside a scene-level animation preset (`SANM`).
#[derive(Debug, Clone)]
pub struct SurfRideSceneAnimationLayer {
    pub animation_name: String,
    pub enabled: bool,
}

/// One scene-level animation preset (`ANMS`).
#[derive(Debug, Clone)]
pub struct SurfRideSceneAnimation {
    pub name: String,
    pub start_frame: i32,
    pub end_frame: i32,
    pub layers: Vec<SurfRideSceneAnimationLayer>,
}

/// Extended shader/compositing parameters parsed from `CATL`/`CATR` `ExtParamData`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SurfRideExtendedParameter {
    pub blend_mode: u8,
    pub layer_kind: i32,
    pub layer: i32,
    pub layer_level: i32,
}

/// One texture atlas (`TEX `) and its rectangle crop list (`CROP`).
#[derive(Debug, Clone)]
pub struct SurfRideTexture {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// `[x0, y0, x1, y1]` in texels.
    pub crops: Vec<[f32; 4]>,
}

/// One SurfRide scene (`SCN `), e.g. `1920x1080`.
#[derive(Debug, Clone)]
pub struct SurfRideScene {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub cameras: Vec<SurfRideCamera>,
    pub scene_animations: Vec<SurfRideSceneAnimation>,
    pub layers: Vec<SurfRideLayer>,
}

impl SurfRideScene {
    /// Returns the primary 3D camera for this scene (or SurfRide's standard default camera).
    #[must_use]
    pub fn active_camera(&self) -> SurfRideCamera {
        self.cameras.first().copied().unwrap_or_default()
    }

    /// Returns indices of all stencil mask layers in this scene that clip `layer_index`.
    #[must_use]
    pub fn mask_layers_for(&self, layer_index: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for (i, layer) in self.layers.iter().enumerate() {
            if layer.is_mask() && layer.targets_layer(layer_index) {
                out.push(i);
            }
        }
        out
    }
}

/// One SurfRide layer (`LAYR`) containing a cast hierarchy and named animations.
#[derive(Debug, Clone)]
pub struct SurfRideLayer {
    pub name: String,
    pub flags: u32,
    /// `LAYR` tag 35: 64-byte bitset linking mask layers (`is_mask()`) to target scene layer indices.
    pub mask_bitset: Vec<u8>,
    pub casts: Vec<SurfRideCast>,
    pub animations: Vec<SurfRideAnimation>,
    pub cast_index_by_name: HashMap<String, usize>,
    pub animation_index_by_name: HashMap<String, usize>,
}

impl SurfRideLayer {
    /// Returns whether this layer uses 3D perspective transforms (`flags & 0x01 != 0`).
    #[must_use]
    pub const fn is_3d(&self) -> bool {
        (self.flags & layer_flag::THREE_DIMENSIONAL) != 0
    }

    /// Returns whether this layer is a SurfRide stencil mask layer (`flags & 0x10 != 0`),
    /// which defines a clipping region rather than drawing color pixels.
    #[must_use]
    pub const fn is_mask(&self) -> bool {
        (self.flags & layer_flag::STENCIL_MASK) != 0
    }

    /// Returns whether bit `layer_index` is set in `mask_bitset` (`LAYR` tag 35).
    #[must_use]
    pub fn targets_layer(&self, layer_index: usize) -> bool {
        self.mask_bitset.get(layer_index / 8).is_some_and(|&byte| (byte & (1 << (layer_index % 8))) != 0)
    }
}

/// One cast node (`NODE` + `TRS2`/`TRS3` + optional `DATA` entry).
#[derive(Debug, Clone)]
pub struct SurfRideCast {
    pub name: String,
    pub node_flags: u32,
    /// Optional parent `CSLI` slice cell index (`NODE` tag 50; `-1` when unattached).
    pub attach_slice_index: i32,
    pub first_child: i32,
    pub next_sibling: i32,
    pub transform: SurfRideTransform,
    pub data: SurfRideCastData,
    pub extended_parameter: Option<SurfRideExtendedParameter>,
    pub font_parameter: Option<SurfRideFontParameter>,
}

impl SurfRideCast {
    /// Returns whether this cast's own static display bit (`NODE` flag `0x100`) is enabled.
    ///
    /// Verified in `chusanApp.exe` (`SrCast::Initialize:0xae3fdd` / `SrCast::Draw:0xae4676`):
    /// bit 8 (`0x100`) of `SRS_CASTNODE->flags` initializes `SrCast->flags & 0x4`, and `SrCast::Draw`
    /// returns immediately when that bit is clear (e.g. disabled rings `Add_ring` / `Add_ring02`).
    /// Synthetic casts with `node_flags == 0` default to enabled.
    #[must_use]
    pub const fn is_display_enabled(&self) -> bool {
        self.node_flags == 0 || (self.node_flags & node_flag::DISPLAY_ENABLED) != 0
    }

    /// Returns whether this cast inherits its parent's material color (`NODE` flag `0x200`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf664`).
    /// Synthetic casts with `node_flags == 0` default to inheriting.
    #[must_use]
    pub const fn inherits_material_color(&self) -> bool {
        self.node_flags == 0 || (self.node_flags & node_flag::INHERIT_MATERIAL_COLOR) != 0
    }

    /// Returns whether this cast inherits its parent's illumination color (`NODE` flag `0x80000`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf697`).
    #[must_use]
    pub const fn inherits_illumination_color(&self) -> bool {
        self.node_flags == 0 || (self.node_flags & node_flag::INHERIT_ILLUMINATION_COLOR) != 0
    }

    /// Returns whether this cast inherits its parent's visibility (`NODE` flag `0x400`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf707`).
    #[must_use]
    pub const fn inherits_display(&self) -> bool {
        self.node_flags == 0 || (self.node_flags & node_flag::INHERIT_DISPLAY) != 0
    }

    /// Returns whether this cast inherits its parent's primary crop index (`NODE` flag `0x100000`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf6c9`).
    #[must_use]
    pub const fn inherits_crop0(&self) -> bool {
        (self.node_flags & node_flag::INHERIT_CROP0) != 0
    }

    /// Returns whether this cast inherits its parent's secondary crop index (`NODE` flag `0x200000`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf6e1`).
    #[must_use]
    pub const fn inherits_crop1(&self) -> bool {
        (self.node_flags & node_flag::INHERIT_CROP1) != 0
    }

    /// Parent rotation/scale override mode (`NODE` flags bits 16..=18, `0x70000`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf459..0xacf643`).
    #[must_use]
    pub const fn rotation_inherit_mode(&self) -> u8 {
        ((self.node_flags >> node_flag::ROTATION_INHERIT_MODE_SHIFT) & node_flag::ROTATION_INHERIT_MODE_BITS) as u8
    }

    /// Whether a 2D parent-inverse cast preserves parent column scale lengths (`NODE` flag `0x1000000`).
    /// Verified in `chusanApp.exe` (`SrLayer::CombineMatrix:0xacf4e6..0xacf5d8`).
    #[must_use]
    pub const fn preserve_parent_scale(&self) -> bool {
        (self.node_flags & node_flag::PRESERVE_PARENT_SCALE) != 0
    }
}

/// Local transform and display state of a cast (`TRS2` or `TRS3`).
#[derive(Debug, Clone, Copy)]
pub struct SurfRideTransform {
    pub position: [f32; 3],
    /// Rotation angles in radians `(rx, ry, rz)`.
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
    pub visible: bool,
    /// Material color RGBA `[0..=1]`.
    pub color: [f32; 4],
    /// Illumination / additive tint color RGBA `[0..=1]`.
    pub illumination: [f32; 4],
}

impl Default for SurfRideTransform {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            visible: true,
            color: [1.0; 4],
            illumination: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

/// Texture + crop index pair from `CREF` / `CRE1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfRideCropReference {
    pub texture_index: i16,
    pub crop_index: i16,
}

/// Blend mode encoded in `CIMG` flags (`tag 73`, bits `0..=1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfRideBlendMode {
    Alpha,
    Additive,
    Subtract,
    Multiply,
}

/// Type-specific cast payload from `DATA`.
#[derive(Debug, Clone)]
pub enum SurfRideCastData {
    Null,
    Image(SurfRideImageData),
    Slice(SurfRideSliceData),
    Reference(SurfRideReferenceData),
    Number(SurfRideNumberData),
    Text(SurfRideTextData),
}

/// `CIMG` image/sprite/solid-rect cast.
#[derive(Debug, Clone)]
pub struct SurfRideImageData {
    pub flags: u32,
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub pivot_type: u8,
    pub crop_index0: i32,
    pub crop_index1: i32,
    /// `CIMG` tag 76: dual-texture combine mode for `crops1` (`0` = none, `1..=4` = mask/modulate/fill).
    pub crop1_blend: i16,
    pub vertex_colors: [[f32; 4]; 4],
    pub crops0: Vec<SurfRideCropReference>,
    pub crops1: Vec<SurfRideCropReference>,
    /// Optional embedded `TEXT` child attached to a `CIMG` text box.
    pub text: Option<SurfRideTextData>,
}

impl SurfRideImageData {
    #[must_use]
    pub const fn blend_mode(&self) -> SurfRideBlendMode {
        match self.flags & cast_data_flag::BLEND_MODE_BITS {
            cast_data_flag::BLEND_ADDITIVE => SurfRideBlendMode::Additive,
            cast_data_flag::BLEND_SUBTRACT => SurfRideBlendMode::Subtract,
            cast_data_flag::BLEND_MULTIPLY => SurfRideBlendMode::Multiply,
            _ => SurfRideBlendMode::Alpha,
        }
    }

    #[must_use]
    pub const fn flip_x(&self) -> bool {
        (self.flags & cast_data_flag::FLIP_X) != 0
    }

    #[must_use]
    pub const fn flip_y(&self) -> bool {
        (self.flags & cast_data_flag::FLIP_Y) != 0
    }

    #[must_use]
    pub const fn is_text_placeholder(&self) -> bool {
        (self.flags & cast_data_flag::TEXT_PLACEHOLDER) != 0 || self.text.is_some()
    }
}

/// One cell of a `CSLI` / `SLIC` 3x1, 1x3, or 3x3 slice cast.
#[derive(Debug, Clone, Copy)]
pub struct SurfRideSliceCell {
    pub flags: u32,
    pub fixed_width: f32,
    pub fixed_height: f32,
    pub crop_index: i32,
    pub color: [f32; 4],
}

/// `CSLI` 9-slice / 3-slice cast.
#[derive(Debug, Clone)]
pub struct SurfRideSliceData {
    pub flags: u32,
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub pivot_type: u8,
    pub h_count: u8,
    pub v_count: u8,
    pub vertex_colors: [[f32; 4]; 4],
    pub crops: Vec<SurfRideCropReference>,
    pub cells: Vec<SurfRideSliceCell>,
}

impl SurfRideSliceData {
    #[must_use]
    pub const fn blend_mode(&self) -> SurfRideBlendMode {
        match self.flags & cast_data_flag::BLEND_MODE_BITS {
            cast_data_flag::BLEND_ADDITIVE => SurfRideBlendMode::Additive,
            cast_data_flag::BLEND_SUBTRACT => SurfRideBlendMode::Subtract,
            cast_data_flag::BLEND_MULTIPLY => SurfRideBlendMode::Multiply,
            _ => SurfRideBlendMode::Alpha,
        }
    }
}

/// `CRFD` reference cast instantiating another layer (within the same or another scene).
#[derive(Debug, Clone)]
pub struct SurfRideReferenceData {
    pub scene_name: String,
    pub layer_name: String,
    pub animation_index: u16,
    pub animation_name: String,
    pub frame: f32,
}

/// `CNUM` bitmap number cast.
#[derive(Debug, Clone)]
pub struct SurfRideNumberData {
    pub flags: u32,
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub pivot_type: u8,
    pub vertex_colors: [[f32; 4]; 4],
    pub flag_count: u32,
    pub align_flags: u32,
    pub default_int: u32,
    pub default_fraction: f32,
    pub digit_width: f32,
    pub digit_height: f32,
    pub punctuation_width: f32,
    pub punctuation_height: f32,
    pub digit_spacing: f32,
    pub max_digits: u16,
    pub punctuation_spacing: f32,
    pub fraction_digits: u16,
    pub comma_crop: i16,
    pub plus_crop: i16,
    pub minus_crop: i16,
    pub dot_crop: i16,
    pub crops: Vec<SurfRideCropReference>,
}

impl SurfRideNumberData {
    #[must_use]
    pub const fn blend_mode(&self) -> SurfRideBlendMode {
        match self.flags & cast_data_flag::BLEND_MODE_BITS {
            cast_data_flag::BLEND_ADDITIVE => SurfRideBlendMode::Additive,
            cast_data_flag::BLEND_SUBTRACT => SurfRideBlendMode::Subtract,
            cast_data_flag::BLEND_MULTIPLY => SurfRideBlendMode::Multiply,
            _ => SurfRideBlendMode::Alpha,
        }
    }
}

/// `TEXT` cast payload (standalone or attached to a `CIMG`).
///
/// Verified in `chusanApp.exe` (`SrTextCast`: `0xad7080..0xad7344`):
/// - `flags` (tag `120`): bits `0x0c` encode horizontal alignment (`0` Left, `4` Center, `8` Right),
///   bits `0x30` encode vertical alignment (`0` Top, `0x10` Middle, `0x20` Bottom).
/// - `font_index` (tag `121`): index into `SurfRideProject::fonts`.
#[derive(Debug, Clone)]
pub struct SurfRideTextData {
    pub flags: u32,
    pub font_index: i16,
    pub default_text: String,
    pub scale: [f32; 2],
}

/// One named layer animation (`ANIM`).
#[derive(Debug, Clone)]
pub struct SurfRideAnimation {
    pub name: String,
    /// Length in frames (tag 86). Negative when the file leaves it to the tracks, the game's default of -1.
    pub end_frame: i32,
    /// Whether the animation wraps instead of finishing (tag 95 bit 0).
    pub looping: bool,
    pub next_animation: Option<String>,
    pub callback_name: Option<String>,
    pub callback_frame: Option<i32>,
    pub motions: Vec<SurfRideMotion>,
}

impl SurfRideAnimation {
    /// Playback length, matching `chusanApp.exe:0x00ae4f03..0x00ae4f51`: the animation's own length
    /// when it is not negative, otherwise the latest track end.
    #[must_use]
    pub fn max_frame(&self) -> f32 {
        if self.end_frame >= 0 {
            return self.end_frame as f32;
        }
        self.motions
            .iter()
            .flat_map(|m| &m.tracks)
            .fold(0.0_f32, |max_f, t| max_f.max(t.end_frame as f32))
    }
}

/// One cast's motion (`MOT `) inside an animation.
#[derive(Debug, Clone)]
pub struct SurfRideMotion {
    pub cast_index: i32,
    pub tracks: Vec<SurfRideTrack>,
}

/// SurfRide track property types (`TRK ` tag 83).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfRideTrackKind {
    PositionX,
    PositionY,
    PositionZ,
    RotationX,
    RotationY,
    RotationZ,
    ScaleX,
    ScaleY,
    ScaleZ,
    MaterialColor,
    Visible,
    Width,
    Height,
    VertexColor(u8),
    CropIndex0,
    IlluminationColor,
    CropIndex1,
    Alpha,
    IlluminationAlpha,
    ReferenceFrame,
    Unknown(u16),
}

impl SurfRideTrackKind {
    #[must_use]
    const fn from_raw(v: u16) -> Self {
        match v {
            0 => Self::PositionX,
            1 => Self::PositionY,
            2 => Self::PositionZ,
            3 => Self::RotationX,
            4 => Self::RotationY,
            5 => Self::RotationZ,
            6 => Self::ScaleX,
            7 => Self::ScaleY,
            8 => Self::ScaleZ,
            9 => Self::MaterialColor,
            10 => Self::Visible,
            11 => Self::Width,
            12 => Self::Height,
            13 => Self::VertexColor(0),
            14 => Self::VertexColor(1),
            15 => Self::VertexColor(2),
            16 => Self::VertexColor(3),
            17 => Self::CropIndex0,
            19 => Self::IlluminationColor,
            20 => Self::CropIndex1,
            21 => Self::Alpha,
            22 => Self::IlluminationAlpha,
            23 => Self::ReferenceFrame,
            other => Self::Unknown(other),
        }
    }
}

/// Keyframe interpolation mode (`KEY ` tag 92).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfRideInterpolation {
    Constant,
    Linear,
    Hermite,
}

/// Keyframe value payload (`KEY ` tag 91).
#[derive(Debug, Clone, Copy)]
pub enum SurfRideKeyValue {
    Float(f32),
    Int(i32),
    Color([f32; 4]),
}

/// One keyframe in a [`SurfRideTrack`].
#[derive(Debug, Clone, Copy)]
pub struct SurfRideKey {
    pub frame: f32,
    pub value: SurfRideKeyValue,
    pub interpolation: SurfRideInterpolation,
    pub in_slope: f32,
    pub out_slope: f32,
}

/// One animated property track (`TRK `).
#[derive(Debug, Clone)]
pub struct SurfRideTrack {
    pub kind: SurfRideTrackKind,
    pub flags: u32,
    pub start_frame: i32,
    pub end_frame: i32,
    pub keys: Vec<SurfRideKey>,
}

impl SurfRideTrack {
    /// Returns whether this track has SurfRide's per-track repeat/loop flag (`tag 84 & 0x100`).
    #[must_use]
    pub const fn is_loop(&self) -> bool {
        (self.flags & TRACK_FLAG_REPEAT) != 0
    }
}

impl SurfRideProject {
    /// Parses a SurfRide `.srd` file from raw bytes.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        let roots = parse_vtbf(data)?;
        let project_node = roots.iter().find(|n| &n.tag == b"PROJ").or_else(|| roots.first())?;
        let name = project_node.string_field(common_tag::NAME).to_owned();

        let mut scenes = Vec::new();
        let mut textures = Vec::new();
        let mut fonts = Vec::new();
        let mut texture_index_by_name = HashMap::new();

        for vtbf_node in &project_node.children {
            match &vtbf_node.tag {
                b"SCN " => scenes.push(parse_scene(vtbf_node)),
                b"TEXL" => {
                    for texture_node in &vtbf_node.children {
                        if &texture_node.tag == b"TEX " {
                            let texture = parse_texture(texture_node);
                            let index = textures.len();
                            if !texture.name.is_empty() {
                                texture_index_by_name.entry(texture.name.clone()).or_insert(index);
                            }
                            textures.push(texture);
                        }
                    }
                }
                b"FONT" => fonts.push(parse_font(vtbf_node)),
                _ => {
                    for sub in &vtbf_node.children {
                        if &sub.tag == b"FONT" {
                            fonts.push(parse_font(sub));
                        }
                    }
                }
            }
        }

        Some(Self { name, scenes, textures, fonts, texture_index_by_name })
    }

    /// Finds a layer by name across all scenes in this project.
    #[must_use]
    pub fn find_layer(&self, layer_name: &str) -> Option<(&SurfRideScene, &SurfRideLayer)> {
        for scene in &self.scenes {
            if let Some(layer) = scene.layers.iter().find(|l| l.name == layer_name) {
                return Some((scene, layer));
            }
        }
        None
    }

    /// Resolves a `(texture_index, crop_index)` reference into `(texture_name, [x0, y0, x1, y1])`.
    #[must_use]
    pub fn resolve_crop(&self, crop_reference: SurfRideCropReference) -> Option<(&str, [f32; 4])> {
        let ti = usize::try_from(crop_reference.texture_index).ok()?;
        let ci = usize::try_from(crop_reference.crop_index).ok()?;
        let texture = self.textures.get(ti)?;
        let rectangle = *texture.crops.get(ci)?;
        Some((texture.name.as_str(), rectangle))
    }
}

fn parse_texture(node: &VtbfNode) -> SurfRideTexture {
    let name = node.string_field(texture_tag::NAME).to_owned();
    let width = node.u32_field(common_tag::WIDTH);
    let height = node.u32_field(common_tag::HEIGHT);
    let mut crops = Vec::new();
    for vtbf_node in &node.children {
        if &vtbf_node.tag == b"CROP" {
            for f in &vtbf_node.fields {
                if f.tag == texture_tag::CROP_RECTANGLE
                    && let VtbfValue::Vector4I16([x0, y0, x1, y1]) = f.value {
                        crops.push([f32::from(x0), f32::from(y0), f32::from(x1), f32::from(y1)]);
                    }
            }
        }
    }
    SurfRideTexture { name, width, height, crops }
}

fn parse_font(node: &VtbfNode) -> SurfRideFont {
    SurfRideFont {
        name: node.string_field(common_tag::NAME).to_owned(),
        flags: node.u32_field(font_tag::FLAGS),
        size_px: node.u32_field(font_tag::SIZE_IN_PIXELS) as u16,
    }
}

fn parse_camera(node: &VtbfNode) -> SurfRideCamera {
    let eye = node.field(camera_tag::EYE).and_then(VtbfValue::as_vector3).unwrap_or([0.0, 0.0, default_camera::EYE_Z]);
    let target = node.field(camera_tag::TARGET).and_then(VtbfValue::as_vector3).unwrap_or([0.0, 0.0, 0.0]);
    let fov_raw = node.i32_field(camera_tag::FIELD_OF_VIEW);
    let fov_degrees = if fov_raw > 0 {
        (fov_raw as f32) * (360.0 / ANGLE_UNITS_PER_TURN)
    } else {
        default_camera::FIELD_OF_VIEW_DEGREES
    };
    let near = node.f32_field(camera_tag::NEAR);
    let far = node.f32_field(camera_tag::FAR);
    SurfRideCamera {
        eye,
        target,
        fov_degrees: fov_degrees.clamp(MINIMUM_FIELD_OF_VIEW_DEGREES, MAXIMUM_FIELD_OF_VIEW_DEGREES),
        near: if near > 0.0 { near } else { default_camera::NEAR },
        far: if far > near.max(0.0) { far } else { default_camera::FAR },
    }
}

fn parse_scene_animation(node: &VtbfNode) -> SurfRideSceneAnimation {
    let name = node.string_field(common_tag::NAME).to_owned();
    let start_frame = node.i32_field(scene_animation_tag::START_FRAME);
    let end_frame = node.i32_field(scene_animation_tag::END_FRAME);
    let mut layers = Vec::new();
    for vtbf_node in &node.children {
        if &vtbf_node.tag == b"SANM" {
            layers.push(SurfRideSceneAnimationLayer {
                animation_name: vtbf_node.string_field(common_tag::NAME).to_owned(),
                enabled: vtbf_node.field(scene_animation_layer_tag::ENABLED).and_then(VtbfValue::as_bool).unwrap_or(true),
            });
        }
    }
    SurfRideSceneAnimation { name, start_frame, end_frame, layers }
}

fn parse_scene(node: &VtbfNode) -> SurfRideScene {
    let name = node.string_field(common_tag::NAME).to_owned();
    let width = node.u32_field(common_tag::WIDTH).max(1) as f32;
    let height = node.u32_field(common_tag::HEIGHT).max(1) as f32;
    let mut cameras = Vec::new();
    let mut scene_animations = Vec::new();
    let mut layers = Vec::new();
    for vtbf_node in &node.children {
        match &vtbf_node.tag {
            b"CAM " => cameras.push(parse_camera(vtbf_node)),
            b"ANMS" => scene_animations.push(parse_scene_animation(vtbf_node)),
            b"LAYR" => layers.push(parse_layer(vtbf_node)),
            _ => {}
        }
    }
    SurfRideScene { name, width, height, cameras, scene_animations, layers }
}

fn decode_argb_i32(raw: &str) -> Option<[f32; 4]> {
    let signed: i32 = raw.trim().parse().ok()?;
    let u = signed as u32;
    Some([
        f32::from(((u >> 16) & 0xff) as u8) / 255.0,
        f32::from(((u >> 8) & 0xff) as u8) / 255.0,
        f32::from((u & 0xff) as u8) / 255.0,
        f32::from(((u >> 24) & 0xff) as u8) / 255.0,
    ])
}

fn parse_extended_parameter(value: &str) -> SurfRideExtendedParameter {
    let mut out = SurfRideExtendedParameter::default();
    for part in value.split(',') {
        let Some((k, v)) = part.split_once('#') else { continue };
        match k.trim() {
            "blendMode" => out.blend_mode = v.trim().parse::<u8>().unwrap_or(0),
            "layerKind" => out.layer_kind = v.trim().parse::<i32>().unwrap_or(0),
            "layer" => out.layer = v.trim().parse::<i32>().unwrap_or(-1),
            "layerLevel" => out.layer_level = v.trim().parse::<i32>().unwrap_or(0),
            _ => {}
        }
    }
    out
}

fn parse_font_parameter(value: &str) -> SurfRideFontParameter {
    let mut out = SurfRideFontParameter::default();
    for part in value.split(',') {
        let Some((k, v)) = part.split_once('#') else { continue };
        let v = v.trim();
        match k.trim() {
            "faceId" => out.face_id = v.parse().unwrap_or(0),
            "vertical" => out.vertical = v.eq_ignore_ascii_case("true") || v == "1",
            "monospaced" => out.monospaced = v.eq_ignore_ascii_case("true") || v == "1",
            "wordWrap" => out.word_wrap = v.eq_ignore_ascii_case("true") || v == "1",
            "diplayShadow" | "displayShadow" => {
                out.display_shadow = v.eq_ignore_ascii_case("true") || v == "1";
            }
            "shadowX" => out.shadow_offset[0] = v.parse().unwrap_or(0.0),
            "shadowY" => out.shadow_offset[1] = v.parse().unwrap_or(0.0),
            "shadowColor" => {
                if let Some(c) = decode_argb_i32(v) {
                    out.shadow_color = c;
                }
            }
            "pointX" => out.point_size[0] = v.parse().unwrap_or(font_parameter_fallback::POINT_SIZE),
            "pointY" => out.point_size[1] = v.parse().unwrap_or(font_parameter_fallback::POINT_SIZE),
            "outline" => out.outline = v.parse().unwrap_or(0.0),
            "outlineColor" => {
                if let Some(c) = decode_argb_i32(v) {
                    out.outline_color = c;
                }
            }
            "italic" => out.italic = v != "0" && !v.eq_ignore_ascii_case("false"),
            "bold" => out.bold = v != "0" && !v.eq_ignore_ascii_case("false"),
            "noWrapPutMode" => out.no_wrap_put_mode = v.parse().unwrap_or(0),
            "scrollSpeed" => out.scroll_speed = v.parse().unwrap_or(font_parameter_fallback::SCROLL_SPEED),
            "scrollWait" => out.scroll_wait = v.parse().unwrap_or(font_parameter_fallback::SCROLL_WAIT),
            _ => {}
        }
    }
    out
}

fn parse_animation_parameter(value: &str) -> (Option<String>, Option<String>, Option<i32>) {
    let mut next_animation = None;
    let mut callback_name = None;
    let mut callback_frame = None;
    for part in value.split(',') {
        let Some((k, v)) = part.split_once('#') else { continue };
        let v = v.trim();
        match k.trim() {
            "nextAnim" if !v.is_empty() => next_animation = Some(v.to_owned()),
            "callbackName" if !v.is_empty() => callback_name = Some(v.to_owned()),
            "callbackFrame" => callback_frame = v.parse::<i32>().ok(),
            _ => {}
        }
    }
    (next_animation, callback_name, callback_frame)
}

fn apply_catl(node: &VtbfNode, casts: &mut [SurfRideCast], animations: &mut [SurfRideAnimation]) {
    for vtbf_node in &node.children {
        if &vtbf_node.tag != b"CATR" {
            continue;
        }
        let target_index = vtbf_node.field(attribute_tag::TARGET_INDEX).and_then(VtbfValue::as_u32).map(|v| v as usize);
        let mut i = 0;
        while i < vtbf_node.fields.len() {
            if vtbf_node.fields[i].tag == common_tag::NAME {
                let key = vtbf_node.fields[i].value.as_str().unwrap_or("");
                let value = vtbf_node.fields.get(i + 1).and_then(|f| f.value.as_str()).unwrap_or("");
                match key {
                    "ExtParamData" => {
                        if let Some(index) = target_index
                            && let Some(cast) = casts.get_mut(index)
                        {
                            cast.extended_parameter = Some(parse_extended_parameter(value));
                        }
                    }
                    "FontParamData" => {
                        if let Some(index) = target_index
                            && let Some(cast) = casts.get_mut(index)
                        {
                            cast.font_parameter = Some(parse_font_parameter(value));
                        }
                    }
                    "AnimParamData" => {
                        if let Some(index) = target_index
                            && let Some(animation) = animations.get_mut(index)
                        {
                            let (next, callback, callback_frame) = parse_animation_parameter(value);
                            animation.next_animation = next;
                            animation.callback_name = callback;
                            animation.callback_frame = callback_frame;
                        }
                    }
                    _ => {}
                }
                i += 2;
            } else {
                i += 1;
            }
        }
    }
}

fn parse_layer(node: &VtbfNode) -> SurfRideLayer {
    let name = node.string_field(common_tag::NAME).to_owned();
    let flags = node.u32_field(layer_tag::FLAGS);
    let mask_bitset = node.bytes_field(layer_tag::MASK_BITSET).to_vec();
    let mut casts = Vec::new();
    let mut animations = Vec::new();
    let mut catl_nodes = Vec::new();

    for vtbf_node in &node.children {
        match &vtbf_node.tag {
            b"CAST" => casts = parse_casts(vtbf_node),
            b"ANIM" => animations.push(parse_animation(vtbf_node)),
            b"CATL" => catl_nodes.push(vtbf_node),
            _ => {}
        }
    }
    for catl in catl_nodes {
        apply_catl(catl, &mut casts, &mut animations);
    }

    let mut cast_index_by_name = HashMap::with_capacity(casts.len());
    for (i, c) in casts.iter().enumerate() {
        cast_index_by_name.entry(c.name.clone()).or_insert(i);
    }
    let mut animation_index_by_name = HashMap::with_capacity(animations.len());
    for (i, a) in animations.iter().enumerate() {
        animation_index_by_name.entry(a.name.clone()).or_insert(i);
    }

    SurfRideLayer { name, flags, mask_bitset, casts, animations, cast_index_by_name, animation_index_by_name }
}

fn record_field<'a>(record: &[&'a VtbfField], tag: u8) -> Option<&'a VtbfValue> {
    record.iter().find(|f| f.tag == tag).map(|f| &f.value)
}

/// Converts SurfRide fixed-point angle (`0x10000` = 360°) to radians.
#[inline]
fn surfride_angle_to_radians(raw: i32) -> f32 {
    (raw as f32) * (std::f32::consts::TAU / ANGLE_UNITS_PER_TURN)
}

fn parse_casts(cast_node: &VtbfNode) -> Vec<SurfRideCast> {
    let mut node_records = Vec::new();
    let mut transform_records: Vec<(bool, Vec<Vec<&VtbfField>>)> = Vec::new();
    let mut data_map: HashMap<usize, SurfRideCastData> = HashMap::new();

    for vtbf_node in &cast_node.children {
        match &vtbf_node.tag {
            b"NODE" => node_records = vtbf_node.split_records(),
            b"TRS2" => transform_records.push((false, vtbf_node.split_records())),
            b"TRS3" => transform_records.push((true, vtbf_node.split_records())),
            b"DATA" => {
                for item in &vtbf_node.children {
                    let cast_index = item.u32_field(cast_data_tag::CAST_INDEX) as usize;
                    if let Some(parsed) = parse_cast_data(item) {
                        data_map.insert(cast_index, parsed);
                    }
                }
            }
            _ => {}
        }
    }

    let (is_3d, transform_list) = transform_records.into_iter().next().unwrap_or((false, Vec::new()));

    let mut casts = Vec::with_capacity(node_records.len());
    for (index, node_record) in node_records.iter().enumerate() {
        let name = record_field(node_record, common_tag::NAME).and_then(VtbfValue::as_str).unwrap_or("").to_owned();
        let node_flags = record_field(node_record, node_tag::FLAGS).and_then(VtbfValue::as_u32).unwrap_or(0);
        let attach_slice_index = record_field(node_record, node_tag::ATTACH_SLICE_INDEX).and_then(VtbfValue::as_i32).unwrap_or(NO_INDEX);
        let first_child = record_field(node_record, node_tag::FIRST_CHILD).and_then(VtbfValue::as_i32).unwrap_or(NO_INDEX);
        let next_sibling = record_field(node_record, node_tag::NEXT_SIBLING).and_then(VtbfValue::as_i32).unwrap_or(NO_INDEX);

        let mut transform = SurfRideTransform::default();
        if let Some(transform_record) = transform_list.get(index) {
            if is_3d {
                if let Some(v) = record_field(transform_record, transform_tag::POSITION_3D).and_then(VtbfValue::as_vector3) {
                    transform.position = v;
                }
                if let Some(VtbfValue::Vector3I32([rx, ry, rz])) = record_field(transform_record, transform_tag::ROTATION_3D) {
                    transform.rotation = [surfride_angle_to_radians(*rx), surfride_angle_to_radians(*ry), surfride_angle_to_radians(*rz)];
                }
                if let Some(v) = record_field(transform_record, transform_tag::SCALE_3D).and_then(VtbfValue::as_vector3) {
                    transform.scale = v;
                }
            } else {
                if let Some([x, y]) = record_field(transform_record, transform_tag::POSITION_2D).and_then(VtbfValue::as_vector2) {
                    transform.position = [x, y, 0.0];
                }
                if let Some(rz) = record_field(transform_record, transform_tag::ROTATION_2D).and_then(VtbfValue::as_i32) {
                    transform.rotation = [0.0, 0.0, surfride_angle_to_radians(rz)];
                }
                if let Some([sx, sy]) = record_field(transform_record, transform_tag::SCALE_2D).and_then(VtbfValue::as_vector2) {
                    transform.scale = [sx, sy, 1.0];
                }
            }
            if let Some(visibility) = record_field(transform_record, transform_tag::VISIBLE).and_then(VtbfValue::as_bool) {
                transform.visible = visibility;
            }
            if let Some(color) = record_field(transform_record, transform_tag::COLOR).and_then(VtbfValue::as_rgba_f32) {
                transform.color = color;
            }
            if let Some(illumination) = record_field(transform_record, transform_tag::ILLUMINATION).and_then(VtbfValue::as_rgba_f32) {
                transform.illumination = illumination;
            }
        }

        let data = data_map.remove(&index).unwrap_or(SurfRideCastData::Null);
        casts.push(SurfRideCast {
            name,
            node_flags,
            attach_slice_index,
            first_child,
            next_sibling,
            transform,
            data,
            extended_parameter: None,
            font_parameter: None,
        });
    }

    for vtbf_node in &cast_node.children {
        if &vtbf_node.tag == b"CATL" {
            apply_catl(vtbf_node, &mut casts, &mut []);
        }
    }

    casts
}

fn collect_crop_references(node: &VtbfNode, tag: [u8; 4]) -> Vec<SurfRideCropReference> {
    let mut out = Vec::new();
    for vtbf_node in &node.children {
        if vtbf_node.tag == tag {
            for f in &vtbf_node.fields {
                if f.tag == cast_data_tag::CROP_REFERENCE
                    && let VtbfValue::Vector2I16([texture_index, crop_index]) = f.value {
                        out.push(SurfRideCropReference { texture_index, crop_index });
                    }
            }
        }
    }
    out
}

fn collect_vertex_colors(node: &VtbfNode) -> [[f32; 4]; 4] {
    let mut columns = [[1.0; 4]; 4];
    let mut i = 0usize;
    for f in &node.fields {
        if f.tag == cast_data_tag::VERTEX_COLOR && i < 4
            && let Some(rgba) = f.value.as_rgba_f32() {
                columns[i] = rgba;
                i += 1;
            }
    }
    columns
}

fn parse_text_node(node: &VtbfNode) -> SurfRideTextData {
    SurfRideTextData {
        flags: node.u32_field(text_tag::FLAGS),
        font_index: node.i32_field(text_tag::FONT_INDEX) as i16,
        default_text: node.string_field(text_tag::DEFAULT_TEXT).to_owned(),
        scale: node.field(text_tag::SCALE).and_then(VtbfValue::as_vector2).unwrap_or([1.0, 1.0]),
    }
}

fn parse_cast_data(item: &VtbfNode) -> Option<SurfRideCastData> {
    match &item.tag {
        b"CIMG" => {
            let text = item.children.iter().find(|c| &c.tag == b"TEXT").map(parse_text_node);
            Some(SurfRideCastData::Image(SurfRideImageData {
                flags: item.u32_field(cast_data_tag::FLAGS),
                width: item.f32_field(common_tag::WIDTH),
                height: item.f32_field(common_tag::HEIGHT),
                pivot: [item.f32_field(cast_data_tag::PIVOT_X), item.f32_field(cast_data_tag::PIVOT_Y)],
                pivot_type: item.u32_field(cast_data_tag::PIVOT_TYPE) as u8,
                crop_index0: item.i32_field(image_tag::CROP_INDEX0),
                crop_index1: item.i32_field(image_tag::CROP_INDEX1),
                crop1_blend: item.i32_field(image_tag::CROP1_BLEND) as i16,
                vertex_colors: collect_vertex_colors(item),
                crops0: collect_crop_references(item, *b"CREF"),
                crops1: collect_crop_references(item, *b"CRE1"),
                text,
            }))
        }
        b"CSLI" => {
            let h_count = item.u32_field(slice_tag::HORIZONTAL_COUNT).clamp(1, MAXIMUM_SLICES_PER_AXIS) as u8;
            let v_count = item.u32_field(slice_tag::VERTICAL_COUNT).clamp(1, MAXIMUM_SLICES_PER_AXIS) as u8;
            let crops = collect_crop_references(item, *b"CREF");
            let mut cells = Vec::new();
            if let Some(slic) = item.children.iter().find(|c| &c.tag == b"SLIC") {
                // `SLIC` stores cells separated by `0xfe` markers (and ending with `0xfd`).
                let mut current_flags = 0u32;
                let mut current_width = 0.0f32;
                let mut current_height = 0.0f32;
                let mut current_crop = 0i32;
                let mut current_color = [1.0f32; 4];
                let mut has_any = false;
                for f in &slic.fields {
                    if (f.tag == record_marker::RECORD_SEPARATOR || f.tag == record_marker::RECORDS_END) && f.raw_type == value_type::MARKER {
                        if has_any {
                            cells.push(SurfRideSliceCell {
                                flags: current_flags,
                                fixed_width: current_width,
                                fixed_height: current_height,
                                crop_index: current_crop,
                                color: current_color,
                            });
                            current_flags = 0;
                            current_width = 0.0;
                            current_height = 0.0;
                            current_crop = 0;
                            current_color = [1.0; 4];
                            has_any = false;
                        }
                        continue;
                    }
                    has_any = true;
                    match f.tag {
                        slice_cell_tag::FLAGS => current_flags = f.value.as_u32().unwrap_or(0),
                        common_tag::WIDTH => current_width = f.value.as_f32().unwrap_or(0.0),
                        common_tag::HEIGHT => current_height = f.value.as_f32().unwrap_or(0.0),
                        slice_cell_tag::CROP_INDEX => current_crop = f.value.as_i32().unwrap_or(0),
                        slice_cell_tag::COLOR => {
                            if let Some(c) = f.value.as_rgba_f32() {
                                current_color = c;
                            }
                        }
                        _ => {}
                    }
                }
                if has_any {
                    cells.push(SurfRideSliceCell {
                        flags: current_flags,
                        fixed_width: current_width,
                        fixed_height: current_height,
                        crop_index: current_crop,
                        color: current_color,
                    });
                }
            }
            Some(SurfRideCastData::Slice(SurfRideSliceData {
                flags: item.u32_field(cast_data_tag::FLAGS),
                width: item.f32_field(common_tag::WIDTH),
                height: item.f32_field(common_tag::HEIGHT),
                pivot: [item.f32_field(cast_data_tag::PIVOT_X), item.f32_field(cast_data_tag::PIVOT_Y)],
                pivot_type: item.u32_field(cast_data_tag::PIVOT_TYPE) as u8,
                h_count,
                v_count,
                vertex_colors: collect_vertex_colors(item),
                crops,
                cells,
            }))
        }
        b"CRFD" => Some(SurfRideCastData::Reference(SurfRideReferenceData {
            scene_name: item.string_field(reference_tag::SCENE_NAME).to_owned(),
            layer_name: item.string_field(reference_tag::LAYER_NAME).to_owned(),
            animation_index: item.u32_field(reference_tag::ANIMATION_INDEX) as u16,
            animation_name: item.string_field(reference_tag::ANIMATION_NAME).to_owned(),
            frame: item.f32_field(reference_tag::FRAME),
        })),
        b"CNUM" => Some(SurfRideCastData::Number(SurfRideNumberData {
            flags: item.u32_field(cast_data_tag::FLAGS),
            width: item.f32_field(common_tag::WIDTH),
            height: item.f32_field(common_tag::HEIGHT),
            pivot: [item.f32_field(cast_data_tag::PIVOT_X), item.f32_field(cast_data_tag::PIVOT_Y)],
            pivot_type: item.u32_field(cast_data_tag::PIVOT_TYPE) as u8,
            vertex_colors: collect_vertex_colors(item),
            flag_count: item.u32_field(number_tag::FLAG_COUNT),
            align_flags: item.u32_field(number_tag::ALIGN_FLAGS),
            default_int: item.u32_field(number_tag::DEFAULT_INTEGER),
            default_fraction: item.f32_field(number_tag::DEFAULT_FRACTION),
            digit_width: item.f32_field(number_tag::DIGIT_WIDTH),
            digit_height: item.f32_field(number_tag::DIGIT_HEIGHT),
            punctuation_width: item.f32_field(number_tag::PUNCTUATION_WIDTH),
            punctuation_height: item.f32_field(number_tag::PUNCTUATION_HEIGHT),
            punctuation_spacing: item.f32_field(number_tag::PUNCTUATION_SPACING),
            max_digits: item.u32_field(number_tag::MAXIMUM_DIGITS).max(1) as u16,
            digit_spacing: item.f32_field(number_tag::DIGIT_SPACING),
            fraction_digits: item.u32_field(number_tag::FRACTION_DIGITS) as u16,
            comma_crop: item.i32_field(number_tag::COMMA_CROP) as i16,
            plus_crop: item.i32_field(number_tag::PLUS_CROP) as i16,
            minus_crop: item.i32_field(number_tag::MINUS_CROP) as i16,
            dot_crop: item.i32_field(number_tag::DOT_CROP) as i16,
            crops: collect_crop_references(item, *b"CREF"),
        })),
        b"TEXT" => Some(SurfRideCastData::Text(parse_text_node(item))),
        _ => None,
    }
}

fn parse_animation(node: &VtbfNode) -> SurfRideAnimation {
    let name = node.string_field(common_tag::NAME).to_owned();
    let end_frame = node.field(animation_tag::LENGTH).and_then(VtbfValue::as_i32).unwrap_or(LENGTH_FROM_TRACKS);
    let looping = node.u32_field(animation_tag::FLAGS) & ANIMATION_FLAG_LOOPING != 0;
    let mut motions = Vec::new();
    let mut next_animation = None;
    let mut callback_name = None;
    let mut callback_frame = None;
    for vtbf_node in &node.children {
        match &vtbf_node.tag {
            b"MOT " => {
                let cast_index = vtbf_node.i32_field(motion_tag::CAST_INDEX);
                let mut tracks = Vec::new();
                for track in &vtbf_node.children {
                    if &track.tag == b"TRK " {
                        tracks.push(parse_track(track));
                    }
                }
                motions.push(SurfRideMotion { cast_index, tracks });
            }
            b"CATR" => {
                let mut i = 0;
                while i < vtbf_node.fields.len() {
                    if vtbf_node.fields[i].tag == common_tag::NAME {
                        if vtbf_node.fields[i].value.as_str() == Some("AnimParamData") {
                            let value = vtbf_node.fields.get(i + 1).and_then(|f| f.value.as_str()).unwrap_or("");
                            (next_animation, callback_name, callback_frame) = parse_animation_parameter(value);
                        }
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            b"CATL" => {
                for catr in &vtbf_node.children {
                    if &catr.tag != b"CATR" {
                        continue;
                    }
                    let mut i = 0;
                    while i < catr.fields.len() {
                        if catr.fields[i].tag == common_tag::NAME {
                            if catr.fields[i].value.as_str() == Some("AnimParamData") {
                                let value = catr.fields.get(i + 1).and_then(|f| f.value.as_str()).unwrap_or("");
                                (next_animation, callback_name, callback_frame) = parse_animation_parameter(value);
                            }
                            i += 2;
                        } else {
                            i += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    SurfRideAnimation { name, end_frame, looping, next_animation, callback_name, callback_frame, motions }
}

fn parse_track(node: &VtbfNode) -> SurfRideTrack {
    let kind = SurfRideTrackKind::from_raw(node.u32_field(track_tag::KIND) as u16);
    let flags = node.u32_field(track_tag::FLAGS);
    let start_frame = node.i32_field(track_tag::START_FRAME);
    let end_frame = node.i32_field(track_tag::END_FRAME);
    let mut keys = Vec::new();

    let is_rotation = matches!(kind, SurfRideTrackKind::RotationX | SurfRideTrackKind::RotationY | SurfRideTrackKind::RotationZ);
    let slope_scale = if is_rotation { std::f32::consts::PI / 180.0 } else { 1.0 };

    for vtbf_node in &node.children {
        if &vtbf_node.tag != b"KEY " {
            continue;
        }
        let mut current: Option<SurfRideKey> = None;
        for f in &vtbf_node.fields {
            match f.tag {
                key_tag::FRAME => {
                    if let Some(k) = current.take() {
                        keys.push(k);
                    }
                    let frame = f
                        .value
                        .as_i32()
                        .map(|v| v as f32)
                        .or_else(|| f.value.as_f32())
                        .unwrap_or(0.0);
                    current = Some(SurfRideKey {
                        frame,
                        value: SurfRideKeyValue::Float(0.0),
                        interpolation: SurfRideInterpolation::Linear,
                        in_slope: 0.0,
                        out_slope: 0.0,
                    });
                }
                key_tag::VALUE => {
                    if let Some(k) = current.as_mut() {
                        k.value = match f.value {
                            VtbfValue::Color(_) => SurfRideKeyValue::Color(f.value.as_rgba_f32().unwrap_or([1.0; 4])),
                            VtbfValue::F32(v) => SurfRideKeyValue::Float(v),
                            _ => {
                                if is_rotation {
                                    SurfRideKeyValue::Float(surfride_angle_to_radians(f.value.as_i32().unwrap_or(0)))
                                } else if matches!(
                                    kind,
                                    SurfRideTrackKind::Visible | SurfRideTrackKind::CropIndex0 | SurfRideTrackKind::CropIndex1
                                ) {
                                    SurfRideKeyValue::Int(f.value.as_i32().unwrap_or(0))
                                } else {
                                    SurfRideKeyValue::Float(f.value.as_f32().unwrap_or(0.0))
                                }
                            }
                        };
                    }
                }
                key_tag::INTERPOLATION => {
                    if let Some(k) = current.as_mut() {
                        k.interpolation = match f.value.as_u32().unwrap_or(key_interpolation::LINEAR) {
                            key_interpolation::CONSTANT => SurfRideInterpolation::Constant,
                            key_interpolation::HERMITE => SurfRideInterpolation::Hermite,
                            _ => SurfRideInterpolation::Linear,
                        };
                    }
                }
                key_tag::IN_SLOPE => {
                    if let Some(k) = current.as_mut() {
                        k.in_slope = f.value.as_f32().unwrap_or(0.0) * slope_scale;
                    }
                }
                key_tag::OUT_SLOPE => {
                    if let Some(k) = current.as_mut() {
                        k.out_slope = f.value.as_f32().unwrap_or(0.0) * slope_scale;
                    }
                }
                _ => {}
            }
        }
        if let Some(k) = current {
            keys.push(k);
        }
    }

    SurfRideTrack { kind, flags, start_frame, end_frame, keys }
}
