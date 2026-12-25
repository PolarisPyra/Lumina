//! SEGA `AVTS` (`.svo`) 3D model parser.
//!
//! Decodes `stevia::Database` (`YABX`), vertex buffers (`.VBO`), index buffers (`.IBO`),
//! embedded `.dds` textures, node hierarchies, materials, and blend/lighting states into
//! GPU-ready triangles.

use std::collections::HashMap;
use std::sync::Arc;

use crate::yabx::{YabxDatabase, YabxValue};
use lumina_graphics::dds::WrapMode;
use lumina_graphics::raster::{BlendMode, GpuTexture, StageLightingModel, StageMaterial};

/// Tag at the start of a `.svo` file. The `u32` entry count follows.
const MAGIC: &[u8; 4] = b"AVTS";
/// Tag of the embedded database.
const YABX_TAG: &[u8; 4] = b"YABX";
/// Tag of an embedded texture.
const DDS_TAG: &[u8; 4] = b"DDS ";
/// Bytes of a tag.
const TAG_SIZE: usize = 4;
/// Size of the header; the entry table follows.
const ARCHIVE_HEADER_SIZE: usize = 0x80;
/// Files that announce more entries are refused.
const MAXIMUM_ARCHIVE_ENTRIES: usize = 2048;

/// An entry of the archive's file table.
mod archive_entry {
    /// Size of the name in front, which ends at its first zero byte.
    pub const NAME_SIZE: usize = 0x200;
    pub const DATA_SIZE: usize = 0x208;
    pub const DATA_OFFSET: usize = 0x20c;
    pub const SIZE: usize = 0x400;
}

/// `stevia::State._blendFactorDst` that marks additive blending.
const ADDITIVE_BLEND_DESTINATION: u32 = 1;
/// `stevia::State._blendFactorSrc` of multiplicative blending.
const MULTIPLY_BLEND_SOURCE: u32 = 8;
/// `stevia::State._blendFactorDst` of multiplicative blending.
const MULTIPLY_BLEND_DESTINATION: u32 = 0;

/// `stevia::State._fillType`.
mod fill_type_code {
    pub const ALPHA_TEST: u32 = 1;
    pub const ALPHA_BLEND: u32 = 2;
}

/// `_variantType`: which value field of a user parameter is set.
mod variant_type {
    /// `_valueF32`.
    pub const FLOAT: u32 = 0;
    /// `_valueS32`.
    pub const INTEGER: u32 = 1;
    /// `_valueColor`.
    pub const COLOR: u32 = 2;
}

/// `tsShaderType` and `seaShaderType` values that change the lighting model.
mod shader_type {
    pub const HALF_LAMBERT: u32 = 3;
    pub const TWO_SIDED: u32 = 4;
}

/// `tsLayerBlendFunction` that multiplies the second base texture (`0` adds, `1` subtracts).
const LAYER_BLEND_MULTIPLY: u32 = 2;

/// `tsLayerBlendFactorSrc` and `tsLayerBlendFactorDst` values.
mod layer_blend_factor {
    pub const ZERO: u32 = 0;
    pub const ONE: u32 = 1;
    pub const SOURCE_ALPHA: u32 = 2;
    pub const INVERSE_SOURCE_ALPHA: u32 = 3;
}

/// Highest `seaSpecularMapType` (default, gloss, environment mask, color mask).
const MAXIMUM_SPECULAR_MAP_TYPE: u32 = 3;
/// `tsNormalMapType` of a compressed normal map.
const COMPRESSED_NORMAL_MAP_TYPE: u32 = 1;
/// From this `Image._alphaMode` on, a base texture makes its material translucent.
const TRANSLUCENT_IMAGE_ALPHA_MODE: u32 = 2;

/// Alpha test reference of a material that has none.
const DEFAULT_ALPHA_REFERENCE: f32 = 0.5;
const DEFAULT_SHININESS: f32 = 24.0_f32;
const DEFAULT_FRESNEL_POWER: f32 = 2.0_f32;
/// A material whose diffuse alpha is below this is translucent.
const OPAQUE_DIFFUSE_ALPHA: f32 = 0.98;
/// An `opacity` parameter below this makes the material translucent.
const OPAQUE_OPACITY: f32 = 0.99;
const MAXIMUM_EMISSIVE: f32 = 2.0;
/// Limit of `tsNormalMapScale` in both directions.
const MAXIMUM_NORMAL_SCALE: f32 = 4.0;
const MAXIMUM_RIM_LIGHT_RATE: f32 = 4.0;
/// Highest channel value of a material color.
const MAXIMUM_COLOR_CHANNEL: f32 = 2.5;

/// Values of the material that stands in when a file has none.
mod stand_in_material {
    /// Source alpha, see `layer_blend_factor`.
    pub const LAYER_BLEND_SOURCE: u8 = 2;
    /// Inverse source alpha, see `layer_blend_factor`.
    pub const LAYER_BLEND_DESTINATION: u8 = 3;
    pub const FRESNEL_POWER: f32 = 2.0;
}

/// Most mip levels taken from a texture file.
const MAXIMUM_TEXTURE_MIPS: usize = 4;

/// Texture layers of a material, see [`SvoMaterial::layer_files`].
pub const TEXTURE_LAYER_COUNT: usize = 6;

/// Indices of [`SvoMaterial::layer_files`](super::SvoMaterial::layer_files).
mod texture_layer {
    pub const BASE: usize = 0;
    pub const SECOND_BASE: usize = 1;
    pub const ENVIRONMENT: usize = 2;
    pub const SPECULAR: usize = 3;
    pub const INCANDESCENCE: usize = 4;
    pub const NORMAL: usize = 5;
}

/// `_elementType` of a vertex element. Types that are not listed take `BYTE4_SIZE` bytes too.
mod vertex_element_type {
    pub const FLOAT2: u32 = 1;
    pub const FLOAT3: u32 = 2;
    pub const FLOAT4: u32 = 3;
    /// Two pairs of a blend weight byte and a bone index byte.
    pub const SKIN: u32 = 8;
}
const FLOAT2_SIZE: usize = 8;
const FLOAT3_SIZE: usize = 12;
const FLOAT4_SIZE: usize = 16;
const BYTE4_SIZE: usize = 4;

/// `_semantics` of a vertex element.
mod vertex_semantic {
    pub const POSITION: u32 = 0;
    /// The first two blend weights and bone indices.
    pub const SKIN0: u32 = 1;
    /// The last two blend weights and bone indices.
    pub const SKIN1: u32 = 2;
    pub const NORMAL: u32 = 3;
    pub const TEXTURE_COORDINATE: u32 = 5;
    pub const TANGENT: u32 = 6;
    pub const COLOR: u32 = 10;
}

/// Shortest vertex that is read, in bytes: a position alone.
const MINIMUM_VERTEX_STRIDE: usize = 12;
/// An `f32` tangent W up to this size counts as `1`, a larger one as its sign.
const MINIMUM_TANGENT_W: f32 = 0.5;
/// A byte tangent W from this on counts as `1`, a smaller one as `-1`.
const POSITIVE_TANGENT_W_BYTE: u8 = 128;

/// `_indexType` of a `u32` index buffer; the others hold `u16`.
const INDEX_TYPE_U32: u32 = 1;
const U32_INDEX_SIZE: usize = 4;
const U16_INDEX_SIZE: usize = 2;
const INDICES_PER_TRIANGLE: usize = 3;
/// `_primitiveType` of a triangle strip; the others are triangle lists.
const PRIMITIVE_TYPE_TRIANGLE_STRIP: u32 = 4;

/// A shorter node quaternion is ignored.
const MINIMUM_QUATERNION_LENGTH_SQUARED: f32 = 1e-6;
/// Bone palette indices above this are treated as invalid/unset (`0xffff_ffff` is unset).
const MAXIMUM_BONE_INDEX: u32 = 4096;
/// Bytes of the 3x4 `f32` matrix read by [`decode_matrix3x4_bytes`].
const MATRIX_3X4_SIZE: usize = 48;
/// Deepest parent chain that is followed.
const MAXIMUM_NODE_DEPTH: usize = 64;

/// Bits of [`SvoModel::pass_mask`](super::SvoModel::pass_mask).
mod pass_bit {
    pub const OPAQUE: u32 = 0;
    pub const ALPHA: u32 = 1;
    pub const ADDITIVE: u32 = 2;
}

/// `_wrapU` and `_wrapV` of a texture. The others repeat.
mod texture_wrap_code {
    pub const CLAMP: u32 = 1;
    pub const MIRRORED: u32 = 2;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvoLayerBlend {
    None,
    Alpha,
    Additive,
    Multiply,
}

#[derive(Debug, Clone)]
pub struct SvoMaterial {
    pub name: String,
    pub lighting: StageMaterial,
    pub blend: BlendMode,
    pub is_translucent: bool,
    pub alpha_test: bool,
    pub alpha_reference: f32,
    pub transparent_double_side: bool,
    pub use_vertex_color: bool,
    pub cull_back: bool,
    pub wrap: (WrapMode, WrapMode),
    pub texture: Option<GpuTexture>,
    pub texture_name: String,
    pub texture_chunk_name: String,
    pub texture1: Option<GpuTexture>,
    pub texture1_name: String,
    pub texture1_chunk_name: String,
    /// Each layer's original texture file name (stevia `Image._fileName`): base, second base,
    /// environment, specular, incandescence, normal. `MomModelTexChange` matches these.
    pub layer_files: [String; TEXTURE_LAYER_COUNT],
    pub wrap1: (WrapMode, WrapMode),
    pub layer_blend: SvoLayerBlend,
    pub layer_blend_fn: u8,
    pub layer_blend_source: u8,
    pub layer_blend_destination: u8,
    pub environment_texture: Option<GpuTexture>,
    pub environment_wrap: (WrapMode, WrapMode),
    pub specular_texture: Option<GpuTexture>,
    pub specular_wrap: (WrapMode, WrapMode),
    pub specular_map_type: u8,
    pub incandescence_texture: Option<GpuTexture>,
    pub incandescence_wrap: (WrapMode, WrapMode),
    pub incandescence_scale: f32,
    pub normal_texture: Option<GpuTexture>,
    pub normal_wrap: (WrapMode, WrapMode),
    pub normal_compressed: bool,
    pub normal_scale: f32,
    pub use_fresnel: bool,
    pub fresnel_scale: f32,
    pub fresnel_bias: f32,
    pub fresnel_power: f32,
    pub rim_light_rate: f32,
    pub use_edge_alpha: bool,
    pub edge_alpha_power: f32,
    pub edge_alpha_bias: f32,
    pub edge_alpha_scale: f32,
}

/// One draw batch (static GPU-resident mesh expanded from a `stevia::Batch`).
#[derive(Debug, Clone)]
pub struct SvoBatch {
    pub material_index: usize,
    pub gpu_mesh: Arc<gpui::SvoMesh>,
    /// True when the source VBO carried skeletal blend weights/indices (`_semantics == 1`).
    pub is_skinned: bool,
    /// Per-shape bone palette decoded from `stevia::Shape._blendTargetName`, mapping each
    /// vertex blend index slot to its index in [`SvoModel::nodes`].
    pub bone_palette: Vec<Option<usize>>,
}

/// One node in the `stevia::Tree` hierarchy.
#[derive(Debug, Clone)]
pub struct SvoNode {
    pub name: String,
    pub parent: Option<usize>,
    pub translation: [f32; 3],
    /// Euler rotation in radians (converted from `stevia::Node._rotation` which is radians).
    pub rotation: [f32; 3],
    /// Rest-pose quaternion `[x, y, z, w]` from `stevia::Node._quaternion`, when present.
    pub quaternion: Option<[f32; 4]>,
    pub scale: [f32; 3],
    /// Bone palette index from `stevia::Node._blendIndex` (`None` when `0xffff_ffff`).
    pub blend_index: Option<u32>,
    /// Row-major 4x4 inverse bind matrix decoded from `stevia::Node._mtxBind` (3x4 floats).
    pub inverse_bind: Option<[[f32; 4]; 4]>,
    /// Indices into [`SvoModel::batches`] attached to this node.
    pub batches: Vec<usize>,
}

/// Fully parsed `.svo` 3D model.
#[derive(Debug, Clone)]
pub struct SvoModel {
    pub name: String,
    pub nodes: Vec<SvoNode>,
    pub materials: Vec<SvoMaterial>,
    pub batches: Vec<SvoBatch>,
    /// Maps bone palette index `b` -> index into [`Self::nodes`].
    pub bone_node_indices: Vec<Option<usize>>,
    /// Dominant vertex color / diffuse tint useful for `nf_*.afb` rail extraction.
    pub first_vertex_color: Option<[f32; 4]>,
    /// Bitmask of default `SvoPass` passes present (`bit 0` Opaque, `bit 1` Alpha, `bit 2` Additive)
    /// when `blend_hint == 0` and `node_color[3] >= 0.98`.
    pub pass_mask: u8,
    /// Rest-pose mean vertex position in model-local space, used for back-to-front translucent sort.
    pub bounds_centroid: [f32; 3],
    /// Rest-pose per-axis vertex coordinate variance around [`Self::bounds_centroid`] (`mean((p - c)^2)`).
    /// By the parallel-axis identity, `mean(|M*p - eye|^2) = |M*c - eye|^2 + |col0|^2*vx + |col1|^2*vy + |col2|^2*vz`,
    /// which orders nested sky domes and foreground cutouts accurately in O(1) time.
    pub bounds_var_xyz: [f32; 3],
}

impl SvoModel {
    pub fn predecode_textures(&self) {
        for material in &self.materials {
            for texture in [
                material.texture.as_ref(),
                material.texture1.as_ref(),
                material.environment_texture.as_ref(),
                material.specular_texture.as_ref(),
                material.incandescence_texture.as_ref(),
                material.normal_texture.as_ref(),
            ]
            .into_iter()
            .flatten()
            {
                texture.predecode();
            }
        }
    }

    /// Parses an `AVTS` `.svo` blob.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < ARCHIVE_HEADER_SIZE || &data[0..TAG_SIZE] != MAGIC {
            return None;
        }
        let count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
        if count == 0 || count > MAXIMUM_ARCHIVE_ENTRIES || ARCHIVE_HEADER_SIZE + count * archive_entry::SIZE > data.len() {
            return None;
        }

        let mut yabx_slice: Option<&[u8]> = None;
        let mut dds_map: HashMap<String, Arc<[u8]>> = HashMap::new();
        let mut vertex_buffers: HashMap<String, &[u8]> = HashMap::new();
        let mut index_buffers: HashMap<String, &[u8]> = HashMap::new();

        for i in 0..count {
            let entry_offset = ARCHIVE_HEADER_SIZE + i * archive_entry::SIZE;
            let name_bytes = &data[entry_offset..entry_offset + archive_entry::NAME_SIZE];
            let nul = name_bytes.iter().position(|&b| b == 0).unwrap_or(archive_entry::NAME_SIZE);
            let name = String::from_utf8_lossy(&name_bytes[..nul]).into_owned();
            let size = read_u32(data, entry_offset + archive_entry::DATA_SIZE) as usize;
            let doff = read_u32(data, entry_offset + archive_entry::DATA_OFFSET) as usize;
            if doff.checked_add(size).is_none_or(|end| end > data.len()) {
                continue;
            }
            let slice = &data[doff..doff + size];
            if slice.len() >= TAG_SIZE && &slice[0..TAG_SIZE] == YABX_TAG {
                yabx_slice = Some(slice);
            } else if slice.len() >= TAG_SIZE && &slice[0..TAG_SIZE] == DDS_TAG {
                dds_map.insert(name, Arc::from(slice));
            } else if std::path::Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("vbo")) {
                vertex_buffers.insert(name, slice);
            } else if std::path::Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("ibo")) {
                index_buffers.insert(name, slice);
            }
        }

        let yabx_database = YabxDatabase::parse(yabx_slice?)?;
        // Decode materials (`stevia::State`).
        let mut state_to_material: HashMap<u16, usize> = HashMap::new();
        let mut materials: Vec<SvoMaterial> = Vec::new();

        for state in yabx_database.by_class("stevia::State") {
            let material_index = materials.len();
            state_to_material.insert(state.id, material_index);

            let name = state.string_field("_name").to_owned();
            let lighting_text = state.string_field("_lighting");
            let mut model = match lighting_text {
                "lambert" => StageLightingModel::Lambert,
                "phong" => StageLightingModel::Phong,
                "halfLambert" | "halflambert" => StageLightingModel::HalfLambert,
                "twoSide" | "twoside" | "twoSided" | "twosided" => StageLightingModel::TwoSided,
                _ => StageLightingModel::Constant,
            };

            let blend_source = state.u32_field("_blendFactorSrc");
            let blend_destination = state.u32_field("_blendFactorDst");
            let blend = if blend_destination == ADDITIVE_BLEND_DESTINATION {
                BlendMode::Additive
            } else if blend_source == MULTIPLY_BLEND_SOURCE && blend_destination == MULTIPLY_BLEND_DESTINATION {
                BlendMode::Multiply
            } else {
                BlendMode::Alpha
            };
            let transparent_double_side = state.u32_field("_transparentDoubleSide") != 0;
            let fill_type = state.u32_field("_fillType");
            let alpha_test = fill_type == fill_type_code::ALPHA_TEST;
            let raw_alpha_reference = state.u32_field("_alphaRef");
            let alpha_reference = if raw_alpha_reference > 0 {
                (raw_alpha_reference.min(255) as f32) / 255.0
            } else {
                DEFAULT_ALPHA_REFERENCE
            };

            let mut diffuse = [1.0_f32; 4];
            let mut diffuse_scale = 1.0_f32;
            let mut ambient = [0.0_f32; 3];
            let mut emissive = [0.0_f32; 3];
            let mut emissive_scale = 1.0_f32;
            let mut specular = [0.0_f32; 3];
            let mut specular_scale = 1.0_f32;
            let mut specular_map_type: u8 = 0;
            let mut shininess = DEFAULT_SHININESS;
            let mut use_vertex_color = true;
            let mut layer_blend_fn: u32 = 0;
            let mut layer_blend_source: u32 = layer_blend_factor::SOURCE_ALPHA;
            let mut layer_blend_destination: u32 = layer_blend_factor::INVERSE_SOURCE_ALPHA;
            let mut normal_compressed = false;
            let mut normal_scale = 1.0_f32;
            let mut use_fresnel = false;
            let mut fresnel_scale = 1.0_f32;
            let mut fresnel_bias = 0.0_f32;
            let mut fresnel_power = DEFAULT_FRESNEL_POWER;
            let mut rim_light_rate = 1.0_f32;
            let mut use_edge_alpha = false;
            let mut edge_alpha_power = 1.0_f32;
            let mut edge_alpha_bias = 0.0_f32;
            let mut edge_alpha_scale = 1.0_f32;
            let alpha_fill = fill_type == fill_type_code::ALPHA_BLEND;
            let mut is_translucent = blend == BlendMode::Additive || transparent_double_side || alpha_fill;

            for &parameter_id in state.references_field("_userParameter") {
                let Some(parameter) = yabx_database.get(parameter_id) else { continue };
                let pname = parameter.string_field("_name");
                let Some(value_object) = yabx_database.get(parameter.u16_field("_value")) else { continue };
                let value_type = value_object.u32_field("_variantType");
                match pname {
                    "diffuse" if value_type == variant_type::COLOR => {
                        if let Some(c) = value_object.get("_valueColor").and_then(YabxValue::as_vector4) {
                            diffuse = sanitize_vector4(c, [1.0; 4]);
                            if diffuse[3] < OPAQUE_DIFFUSE_ALPHA {
                                is_translucent = true;
                            }
                        }
                    }
                    "ambient" if value_type == variant_type::COLOR => {
                        if let Some(c) = value_object.get("_valueColor").and_then(YabxValue::as_vector4) {
                            let s = sanitize_vector4(c, [0.0, 0.0, 0.0, 1.0]);
                            ambient = [s[0], s[1], s[2]];
                        }
                    }
                    "emissive" | "incandescence" if value_type == variant_type::COLOR => {
                        if let Some(c) = value_object.get("_valueColor").and_then(YabxValue::as_vector4) {
                            let s = sanitize_vector4(c, [0.0, 0.0, 0.0, 1.0]);
                            emissive = [
                                (emissive[0] + s[0]).min(MAXIMUM_EMISSIVE),
                                (emissive[1] + s[1]).min(MAXIMUM_EMISSIVE),
                                (emissive[2] + s[2]).min(MAXIMUM_EMISSIVE),
                            ];
                        }
                    }
                    "specular" if value_type == variant_type::COLOR => {
                        if let Some(c) = value_object.get("_valueColor").and_then(YabxValue::as_vector4) {
                            let s = sanitize_vector4(c, [0.0, 0.0, 0.0, 1.0]);
                            specular = [s[0], s[1], s[2]];
                        }
                    }
                    "shininess" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s > 0.0
                        {
                            shininess = s;
                        }
                    }
                    "opacity" if value_type == variant_type::FLOAT => {
                        if let Some(opacity) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && opacity.is_finite()
                            && opacity < OPAQUE_OPACITY
                        {
                            diffuse[3] *= opacity.max(0.0);
                            is_translucent = true;
                        }
                    }
                    "seaAlphaSort" if value_type == variant_type::INTEGER => {
                        if value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0) != 0 {
                            is_translucent = true;
                        }
                    }
                    "tsEnableVertexColor" if value_type == variant_type::INTEGER => {
                        use_vertex_color = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(1) != 0;
                    }
                    "tsDiffuseScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            diffuse_scale *= s;
                        }
                    }
                    "tsSpecularScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            specular_scale *= s;
                        }
                    }
                    "tsIncandescenceScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            emissive_scale *= s;
                        }
                    }
                    "tsLayerBlendFunction" if value_type == variant_type::INTEGER => {
                        layer_blend_fn = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0);
                    }
                    "tsLayerBlendFactorSrc" if value_type == variant_type::INTEGER => {
                        layer_blend_source = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(layer_blend_factor::SOURCE_ALPHA);
                    }
                    "tsLayerBlendFactorDst" if value_type == variant_type::INTEGER => {
                        layer_blend_destination = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(layer_blend_factor::INVERSE_SOURCE_ALPHA);
                    }
                    "tsShaderType" | "seaShaderType" if value_type == variant_type::INTEGER => {
                        if let Some(state_index) = value_object.get("_valueS32").and_then(YabxValue::as_u32) {
                            match state_index {
                                shader_type::HALF_LAMBERT => model = StageLightingModel::HalfLambert,
                                shader_type::TWO_SIDED => model = StageLightingModel::TwoSided,
                                _ => {}
                            }
                        }
                    }
                    "tsNormalMapType" if value_type == variant_type::INTEGER => {
                        normal_compressed = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0) == COMPRESSED_NORMAL_MAP_TYPE;
                    }
                    "seaSpecularMapType" if value_type == variant_type::INTEGER => {
                        specular_map_type = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0).min(MAXIMUM_SPECULAR_MAP_TYPE) as u8;
                    }
                    "tsNormalMapScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            normal_scale = s.clamp(-MAXIMUM_NORMAL_SCALE, MAXIMUM_NORMAL_SCALE);
                        }
                    }
                    "seaUseFresnel" if value_type == variant_type::INTEGER => {
                        use_fresnel = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0) != 0;
                    }
                    "tsFresnelScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            fresnel_scale = s;
                        }
                    }
                    "tsFresnelBias" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            fresnel_bias = s;
                        }
                    }
                    "tsFresnelPower" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s > 0.0
                        {
                            fresnel_power = s;
                        }
                    }
                    "seaRimLightRate" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            rim_light_rate = s.clamp(0.0, MAXIMUM_RIM_LIGHT_RATE);
                        }
                    }
                    "seaEdgeAlpha" if value_type == variant_type::INTEGER => {
                        use_edge_alpha = value_object.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0) != 0;
                    }
                    "seaEdgeAlphaPower" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s > 0.0
                        {
                            edge_alpha_power = s;
                        }
                    }
                    "seaEdgeAlphaBias" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            edge_alpha_bias = s;
                        }
                    }
                    "seaEdgeAlphaScale" if value_type == variant_type::FLOAT => {
                        if let Some(s) = value_object.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                        {
                            edge_alpha_scale = s;
                        }
                    }
                    _ => {}
                }
            }

            for c in 0..3 {
                diffuse[c] *= diffuse_scale;
                specular[c] *= specular_scale;
                emissive[c] *= emissive_scale;
            }

            let mut texture = None;
            let mut texture_name = String::new();
            let mut texture_chunk_name = String::new();
            let mut wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut texture1 = None;
            let mut texture1_name = String::new();
            let mut texture1_chunk_name = String::new();
            let mut layer_files: [String; TEXTURE_LAYER_COUNT] = Default::default();
            let mut wrap1 = (WrapMode::Repeat, WrapMode::Repeat);
            let mut environment_texture = None;
            let mut environment_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut specular_texture = None;
            let mut specular_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut incandescence_texture = None;
            let mut incandescence_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut normal_texture = None;
            let mut normal_wrap = (WrapMode::Repeat, WrapMode::Repeat);

            let texture_references = state.references_field("_texture");
            let mut base_count = 0usize;
            for &texture_id in texture_references {
                let Some(texture_object) = yabx_database.get(texture_id) else { continue };
                let track_type = texture_object.string_field("_textureType");
                let texture_wrap = (
                    stevia_wrap(texture_object.u32_field("_wrapU")),
                    stevia_wrap(texture_object.u32_field("_wrapV")),
                );
                let track_name = texture_object.string_field("_name").to_owned();
                let mut tchunk = String::new();
                let mut tfile = String::new();
                let mut gpu_texture = None;
                if let Some(image_object) = yabx_database.get(texture_object.u16_field("_image")) {
                    image_object.string_field("_fileName").clone_into(&mut tfile);
                    let chunk_name = image_object.string_field("_chunkFileName");
                    chunk_name.clone_into(&mut tchunk);
                    let alpha_mode = image_object.u32_field("_alphaMode");
                    if track_type == "base" && base_count == 0 && alpha_mode >= TRANSLUCENT_IMAGE_ALPHA_MODE && !alpha_test {
                        is_translucent = true;
                    }
                    if let Some(dds_bytes) = dds_map.get(chunk_name) {
                        gpu_texture = Some(GpuTexture::from_owned_dds(Arc::clone(dds_bytes), MAXIMUM_TEXTURE_MIPS));
                    }
                }
                if track_type == "base" || (track_type.is_empty() && base_count == 0) {
                    if base_count == 0 {
                        texture = gpu_texture;
                        texture_name = track_name;
                        texture_chunk_name = tchunk;
                        layer_files[texture_layer::BASE] = tfile;
                        wrap = texture_wrap;
                    } else if base_count == 1 {
                        texture1 = gpu_texture;
                        texture1_name = track_name;
                        texture1_chunk_name = tchunk;
                        layer_files[texture_layer::SECOND_BASE] = tfile;
                        wrap1 = texture_wrap;
                    }
                    base_count += 1;
                } else if track_type == "environment" && environment_texture.is_none() {
                    environment_texture = gpu_texture;
                    environment_wrap = texture_wrap;
                    layer_files[texture_layer::ENVIRONMENT] = tfile;
                } else if track_type == "specular" && specular_texture.is_none() {
                    specular_texture = gpu_texture;
                    specular_wrap = texture_wrap;
                    layer_files[texture_layer::SPECULAR] = tfile;
                } else if matches!(track_type, "incandescence" | "emissive") && incandescence_texture.is_none() {
                    incandescence_texture = gpu_texture;
                    incandescence_wrap = texture_wrap;
                    layer_files[texture_layer::INCANDESCENCE] = tfile;
                } else if matches!(track_type, "normal" | "bump") && normal_texture.is_none() {
                    normal_texture = gpu_texture;
                    normal_wrap = texture_wrap;
                    layer_files[texture_layer::NORMAL] = tfile;
                }
            }
            if texture.is_none()
                && let Some(texture_object) = texture_references.first().and_then(|&texture_id| yabx_database.get(texture_id))
            {
                wrap = (
                    stevia_wrap(texture_object.u32_field("_wrapU")),
                    stevia_wrap(texture_object.u32_field("_wrapV")),
                );
                texture_object.string_field("_name").clone_into(&mut texture_name);
                if let Some(image_object) = yabx_database.get(texture_object.u16_field("_image")) {
                    image_object.string_field("_fileName").clone_into(&mut layer_files[texture_layer::BASE]);
                    let chunk_name = image_object.string_field("_chunkFileName");
                    chunk_name.clone_into(&mut texture_chunk_name);
                    if let Some(dds_bytes) = dds_map.get(chunk_name) {
                        texture = Some(GpuTexture::from_owned_dds(Arc::clone(dds_bytes), MAXIMUM_TEXTURE_MIPS));
                    }
                }
            }

            let layer_blend = if texture1.is_none() {
                SvoLayerBlend::None
            } else if layer_blend_fn == LAYER_BLEND_MULTIPLY || layer_blend_destination == layer_blend_factor::ZERO {
                SvoLayerBlend::Multiply
            } else if layer_blend_source == layer_blend_factor::ONE && layer_blend_destination == layer_blend_factor::ONE {
                SvoLayerBlend::Additive
            } else {
                SvoLayerBlend::Alpha
            };

            materials.push(SvoMaterial {
                name,
                lighting: StageMaterial {
                    model,
                    diffuse,
                    ambient,
                    emissive,
                    specular,
                    shininess,
                    additive: blend == BlendMode::Additive,
                },
                blend,
                is_translucent,
                alpha_test,
                alpha_reference,
                transparent_double_side,
                use_vertex_color,
                cull_back: state.u32_field("_cullMode") == 0,
                wrap,
                texture,
                texture_name,
                texture_chunk_name,
                texture1,
                texture1_name,
                texture1_chunk_name,
                layer_files,
                wrap1,
                layer_blend,
                layer_blend_fn: layer_blend_fn.min(255) as u8,
                layer_blend_source: layer_blend_source.min(255) as u8,
                layer_blend_destination: layer_blend_destination.min(255) as u8,
                environment_texture,
                environment_wrap,
                specular_texture,
                specular_wrap,
                specular_map_type,
                incandescence_texture,
                incandescence_wrap,
                incandescence_scale: emissive_scale,
                normal_texture,
                normal_wrap,
                normal_compressed,
                normal_scale,
                use_fresnel,
                fresnel_scale,
                fresnel_bias,
                fresnel_power,
                rim_light_rate,
                use_edge_alpha,
                edge_alpha_power,
                edge_alpha_bias,
                edge_alpha_scale,
            });
        }

        if materials.is_empty() {
            materials.push(SvoMaterial {
                name: String::from("default"),
                lighting: StageMaterial::default(),
                blend: BlendMode::Alpha,
                is_translucent: false,
                alpha_test: false,
                alpha_reference: DEFAULT_ALPHA_REFERENCE,
                transparent_double_side: false,
                use_vertex_color: true,
                cull_back: false,
                wrap: (WrapMode::Repeat, WrapMode::Repeat),
                texture: None,
                texture_name: String::new(),
                texture_chunk_name: String::new(),
                texture1: None,
                texture1_name: String::new(),
                texture1_chunk_name: String::new(),
                layer_files: Default::default(),
                wrap1: (WrapMode::Repeat, WrapMode::Repeat),
                layer_blend: SvoLayerBlend::None,
                layer_blend_fn: 0,
                layer_blend_source: stand_in_material::LAYER_BLEND_SOURCE,
                layer_blend_destination: stand_in_material::LAYER_BLEND_DESTINATION,
                environment_texture: None,
                environment_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                specular_texture: None,
                specular_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                specular_map_type: 0,
                incandescence_texture: None,
                incandescence_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                incandescence_scale: 1.0,
                normal_texture: None,
                normal_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                normal_compressed: false,
                normal_scale: 1.0,
                use_fresnel: false,
                fresnel_scale: 1.0,
                fresnel_bias: 0.0,
                fresnel_power: stand_in_material::FRESNEL_POWER,
                rim_light_rate: 1.0,
                use_edge_alpha: false,
                edge_alpha_power: 1.0,
                edge_alpha_bias: 0.0,
                edge_alpha_scale: 1.0,
            });
        }

        // Pre-index `stevia::Node` names so each `stevia::Shape._blendTargetName` palette
        // resolves directly to its exact node indices (retail multi-batch skinned models like
        // `st_00011_starpattern.svo` exceed 255 global bones and address bones per shape).
        let raw_nodes: Vec<_> = yabx_database.by_class("stevia::Node").collect();
        let mut full_name_to_node_index: HashMap<&str, usize> = HashMap::with_capacity(raw_nodes.len());
        let mut name_to_node_index: HashMap<&str, usize> = HashMap::with_capacity(raw_nodes.len());
        for (i, n) in raw_nodes.iter().enumerate() {
            let full_name = n.string_field("_fullName");
            if !full_name.is_empty() {
                full_name_to_node_index.entry(full_name).or_insert(i);
            }
            let short_name = n.string_field("_name");
            if !short_name.is_empty() {
                name_to_node_index.entry(short_name).or_insert(i);
            }
        }

        // Decode shapes -> batches.
        let mut shape_to_batch: HashMap<u16, usize> = HashMap::new();
        let mut batches: Vec<SvoBatch> = Vec::new();
        let mut first_vertex_color = None;

        for shape in yabx_database.by_class("stevia::Shape") {
            let material_index = state_to_material.get(&shape.u16_field("_state")).copied().unwrap_or(0);
            let Some(batch_object) = yabx_database.get(shape.u16_field("_batch")) else { continue };
            let Some(&vb_id) = batch_object.references_field("_vertexBufferList").first() else { continue };
            let Some(vb_object) = yabx_database.get(vb_id) else { continue };
            let Some(ib_object) = yabx_database.get(batch_object.u16_field("_indexBuffer")) else { continue };

            let vb_name = vb_object.string_field("_chunkFileName");
            let ib_name = ib_object.string_field("_chunkFileName");
            let Some(&vb_raw) = vertex_buffers.get(vb_name) else { continue };
            let Some(&ib_raw) = index_buffers.get(ib_name) else { continue };

            let stride = vb_object.u32_field("_stride") as usize;
            if stride < MINIMUM_VERTEX_STRIDE {
                continue;
            }
            let total_vertices = (vb_raw.len() / stride).min(vb_object.u32_field("_vertexNumber") as usize);
            if total_vertices == 0 {
                continue;
            }

            let mut position_offset: Option<usize> = None;
            let mut normalized_attribute: Option<(usize, u32)> = None;
            let mut tangent_attribute: Option<(usize, u32)> = None;
            let mut uv_offset: Option<usize> = None;
            let mut uv1_offset: Option<usize> = None;
            let mut column_attribute: Option<(usize, u32)> = None;
            let mut skin0_attribute: Option<(usize, u32)> = None;
            let mut skin1_attribute: Option<(usize, u32)> = None;
            let mut current_offset = 0usize;
            if let Some(yabx_object) = yabx_database.get(vb_object.u16_field("_vertexDeclaration")) {
                for &edge_id in yabx_object.references_field("_vertexElement") {
                    let Some(yabx_object) = yabx_database.get(edge_id) else { continue };
                    let semantic = yabx_object.u32_field("_semantics");
                    let entry_type = yabx_object.u32_field("_elementType");
                    let element_index = yabx_object.u32_field("_index");
                    let entry_size = match entry_type {
                        vertex_element_type::FLOAT2 => FLOAT2_SIZE,
                        vertex_element_type::FLOAT3 => FLOAT3_SIZE,
                        vertex_element_type::FLOAT4 => FLOAT4_SIZE,
                        _ => BYTE4_SIZE,
                    };
                    match (semantic, element_index) {
                        (vertex_semantic::POSITION, 0) => position_offset = Some(current_offset),
                        (vertex_semantic::SKIN0, 0) => skin0_attribute = Some((current_offset, entry_type)),
                        (vertex_semantic::SKIN1, 0) => skin1_attribute = Some((current_offset, entry_type)),
                        (vertex_semantic::NORMAL, 0) => normalized_attribute = Some((current_offset, entry_type)),
                        (vertex_semantic::TEXTURE_COORDINATE, 0) => uv_offset = Some(current_offset),
                        (vertex_semantic::TEXTURE_COORDINATE, 1) => uv1_offset = Some(current_offset),
                        (vertex_semantic::TANGENT, 0) => tangent_attribute = Some((current_offset, entry_type)),
                        (vertex_semantic::COLOR, 0) => column_attribute = Some((current_offset, entry_type)),
                        _ => {}
                    }
                    current_offset += entry_size;
                }
            }
            let position_offset = position_offset.unwrap_or(0);
            let is_skinned = skin0_attribute.is_some();

            let index_start = batch_object.u32_field("_indexStart") as usize;
            let index_number = batch_object.u32_field("_indexNumber") as usize;
            let primitive_type = batch_object.u32_field("_primitiveType");
            let ib_index_number = ib_object.u32_field("_indexNumber") as usize;
            let is_u32_index = ib_object.u32_field("_indexType") == INDEX_TYPE_U32
                || (ib_index_number > 0 && ib_raw.len() == ib_index_number * U32_INDEX_SIZE);
            let index_stride = if is_u32_index { U32_INDEX_SIZE } else { U16_INDEX_SIZE };
            if (index_start + index_number) * index_stride > ib_raw.len() || index_number < INDICES_PER_TRIANGLE {
                continue;
            }

            // Decode triangle indices (prim_type == 4 is TRIANGLE_STRIP, otherwise TRIANGLE_LIST).
            let mut triangle_indices: Vec<u32> = Vec::with_capacity(index_number * INDICES_PER_TRIANGLE);
            let read_index = |k: usize| -> u32 {
                let o = (index_start + k) * index_stride;
                if is_u32_index {
                    u32::from_le_bytes([ib_raw[o], ib_raw[o + 1], ib_raw[o + 2], ib_raw[o + 3]])
                } else {
                    u32::from(u16::from_le_bytes([ib_raw[o], ib_raw[o + 1]]))
                }
            };

            if primitive_type == PRIMITIVE_TYPE_TRIANGLE_STRIP {
                for k in 0..index_number.saturating_sub(2) {
                    let a = read_index(k);
                    let b = read_index(k + 1);
                    let c = read_index(k + 2);
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if (a as usize) >= total_vertices || (b as usize) >= total_vertices || (c as usize) >= total_vertices {
                        continue;
                    }
                    if k & 1 == 0 {
                        triangle_indices.extend_from_slice(&[a, b, c]);
                    } else {
                        triangle_indices.extend_from_slice(&[a, c, b]);
                    }
                }
            } else {
                let mut k = 0;
                while k + 2 < index_number {
                    let (a, b, c) = (read_index(k), read_index(k + 1), read_index(k + 2));
                    k += INDICES_PER_TRIANGLE;
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if (a as usize) < total_vertices && (b as usize) < total_vertices && (c as usize) < total_vertices {
                        triangle_indices.extend_from_slice(&[a, b, c]);
                    }
                }
            }

            if triangle_indices.is_empty() {
                continue;
            }

            // Compact only referenced vertices so multi-batch shared VBOs don't duplicate 32k vertices.
            let mut remap: HashMap<u32, u32> = HashMap::new();
            let mut vertices: Vec<gpui::SvoVertexGpu> = Vec::new();
            for index in &mut triangle_indices {
                let old = *index;
                let new_index = *remap.entry(old).or_insert_with(|| {
                    let base = (old as usize) * stride;
                    let position = [
                        read_f32(vb_raw, base + position_offset),
                        read_f32(vb_raw, base + position_offset + 4),
                        read_f32(vb_raw, base + position_offset + 8),
                    ];
                    let normal = if let Some((no, entry_type)) = normalized_attribute {
                        if entry_type == vertex_element_type::FLOAT3 && base + no + FLOAT3_SIZE <= vb_raw.len() {
                            [
                                read_f32(vb_raw, base + no),
                                read_f32(vb_raw, base + no + 4),
                                read_f32(vb_raw, base + no + 8),
                            ]
                        } else if base + no + 3 < vb_raw.len() {
                            [
                                (f32::from(vb_raw[base + no]) / 255.0) * 2.0 - 1.0,
                                (f32::from(vb_raw[base + no + 1]) / 255.0) * 2.0 - 1.0,
                                (f32::from(vb_raw[base + no + 2]) / 255.0) * 2.0 - 1.0,
                            ]
                        } else {
                            [0.0, 1.0, 0.0]
                        }
                    } else {
                        [0.0, 1.0, 0.0]
                    };
                    let tangent = if let Some((to, entry_type)) = tangent_attribute {
                        if entry_type == vertex_element_type::FLOAT4 && base + to + FLOAT4_SIZE <= vb_raw.len() {
                            let tw = read_f32(vb_raw, base + to + 12);
                            [
                                read_f32(vb_raw, base + to),
                                read_f32(vb_raw, base + to + 4),
                                read_f32(vb_raw, base + to + 8),
                                if tw.abs() > MINIMUM_TANGENT_W { tw.signum() } else { 1.0 },
                            ]
                        } else if entry_type == vertex_element_type::FLOAT3 && base + to + FLOAT3_SIZE <= vb_raw.len() {
                            [
                                read_f32(vb_raw, base + to),
                                read_f32(vb_raw, base + to + 4),
                                read_f32(vb_raw, base + to + 8),
                                1.0,
                            ]
                        } else if base + to + BYTE4_SIZE <= vb_raw.len() {
                            let tw = if vb_raw[base + to + 3] >= POSITIVE_TANGENT_W_BYTE { 1.0 } else { -1.0 };
                            [
                                (f32::from(vb_raw[base + to]) / 255.0) * 2.0 - 1.0,
                                (f32::from(vb_raw[base + to + 1]) / 255.0) * 2.0 - 1.0,
                                (f32::from(vb_raw[base + to + 2]) / 255.0) * 2.0 - 1.0,
                                tw,
                            ]
                        } else {
                            [0.0; 4]
                        }
                    } else {
                        [0.0; 4]
                    };
                    let uv0 = if let Some(uo) = uv_offset {
                        if base + uo + FLOAT2_SIZE <= vb_raw.len() {
                            [read_f32(vb_raw, base + uo), read_f32(vb_raw, base + uo + 4)]
                        } else {
                            [0.0, 0.0]
                        }
                    } else {
                        [0.0, 0.0]
                    };
                    let uv1 = if let Some(uo) = uv1_offset {
                        if base + uo + FLOAT2_SIZE <= vb_raw.len() {
                            [read_f32(vb_raw, base + uo), read_f32(vb_raw, base + uo + 4)]
                        } else {
                            uv0
                        }
                    } else {
                        uv0
                    };
                    let color = if let Some((co, entry_type)) = column_attribute {
                        if entry_type == vertex_element_type::FLOAT4 && base + co + FLOAT4_SIZE <= vb_raw.len() {
                            let c = [
                                read_f32(vb_raw, base + co),
                                read_f32(vb_raw, base + co + 4),
                                read_f32(vb_raw, base + co + 8),
                                read_f32(vb_raw, base + co + 12),
                            ];
                            if first_vertex_color.is_none() {
                                first_vertex_color = Some(c);
                            }
                            c
                        } else if base + co + BYTE4_SIZE <= vb_raw.len() {
                            let c = [
                                f32::from(vb_raw[base + co]) / 255.0,
                                f32::from(vb_raw[base + co + 1]) / 255.0,
                                f32::from(vb_raw[base + co + 2]) / 255.0,
                                f32::from(vb_raw[base + co + 3]) / 255.0,
                            ];
                            if first_vertex_color.is_none() {
                                first_vertex_color = Some(c);
                            }
                            c
                        } else {
                            [1.0; 4]
                        }
                    } else {
                        [1.0; 4]
                    };
                    // Decode Stevia interleaved skinning: `semantic=1` -> `[w0, i0, w1, i1]`, `semantic=2` -> `[w2, i2, w3, i3]`.
                    let mut blend_weights = [0.0_f32; 4];
                    let mut blend_indices = [0_u8; 4];
                    if let Some((s0, entry_type)) = skin0_attribute
                        && entry_type == vertex_element_type::SKIN && base + s0 + BYTE4_SIZE <= vb_raw.len() {
                            blend_weights[0] = f32::from(vb_raw[base + s0]) / 255.0;
                            blend_indices[0] = vb_raw[base + s0 + 1];
                            blend_weights[1] = f32::from(vb_raw[base + s0 + 2]) / 255.0;
                            blend_indices[1] = vb_raw[base + s0 + 3];
                        }
                    if let Some((s1, entry_type)) = skin1_attribute
                        && entry_type == vertex_element_type::SKIN && base + s1 + BYTE4_SIZE <= vb_raw.len() {
                            blend_weights[2] = f32::from(vb_raw[base + s1]) / 255.0;
                            blend_indices[2] = vb_raw[base + s1 + 1];
                            blend_weights[3] = f32::from(vb_raw[base + s1 + 2]) / 255.0;
                            blend_indices[3] = vb_raw[base + s1 + 3];
                        }
                    let id = vertices.len() as u32;
                    vertices.push(gpui::SvoVertexGpu {
                        pos: position,
                        normal,
                        tangent,
                        uv0,
                        uv1,
                        color,
                        blend_weights,
                        blend_indices,
                    });
                    id
                });
                *index = new_index;
            }

            let bone_palette = shape
                .get("_blendTargetName")
                .map(|v| {
                    decode_blend_target_names(v)
                        .into_iter()
                        .map(|target| {
                            full_name_to_node_index
                                .get(target.as_str())
                                .or_else(|| name_to_node_index.get(target.as_str()))
                                .copied()
                        })
                        .collect()
                })
                .unwrap_or_default();

            let batch_index = batches.len();
            batches.push(SvoBatch {
                material_index,
                gpu_mesh: Arc::new(gpui::SvoMesh::new(vertices, triangle_indices, is_skinned)),
                is_skinned,
                bone_palette,
            });
            shape_to_batch.insert(shape.id, batch_index);
        }

        // Decode nodes (`stevia::Node`).
        let mut id_to_index: HashMap<u16, usize> = HashMap::with_capacity(raw_nodes.len());
        for (i, n) in raw_nodes.iter().enumerate() {
            id_to_index.insert(n.id, i);
        }

        let mut nodes: Vec<SvoNode> = Vec::with_capacity(raw_nodes.len());
        let mut bone_node_indices: Vec<Option<usize>> = Vec::new();
        for (node_index, n) in raw_nodes.into_iter().enumerate() {
            let parent = id_to_index.get(&n.u16_field("_parent")).copied();
            let translation = n.get("_translation").and_then(YabxValue::as_vector3).unwrap_or([0.0; 3]);
            let rotation = n.get("_rotation").and_then(YabxValue::as_vector3).unwrap_or([0.0; 3]);
            let quaternion = n.get("_quaternion").and_then(YabxValue::as_vector4).and_then(|q| {
                let length2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
                (length2 > MINIMUM_QUATERNION_LENGTH_SQUARED && length2.is_finite()).then(|| {
                    let inverse = length2.sqrt().recip();
                    [q[0] * inverse, q[1] * inverse, q[2] * inverse, q[3] * inverse]
                })
            });
            let scale = n.get("_scale").and_then(YabxValue::as_vector3).unwrap_or([1.0; 3]);
            let raw_blend_index = n.get("_blendIndex").and_then(YabxValue::as_u32).unwrap_or(u32::MAX);
            let blend_index = (raw_blend_index < MAXIMUM_BONE_INDEX).then_some(raw_blend_index);
            if let Some(bi) = blend_index {
                let bi_usize = bi as usize;
                if bone_node_indices.len() <= bi_usize {
                    bone_node_indices.resize(bi_usize + 1, None);
                }
                bone_node_indices[bi_usize] = Some(node_index);
            }
            let inverse_bind = n.get("_mtxBind").and_then(decode_matrix3x4_bytes);

            let mut node_batches = Vec::new();
            let mesh_id = n.u16_field("_mesh");
            if let Some(mesh_object) = yabx_database.get(mesh_id) {
                for &sid in mesh_object.references_field("_shape") {
                    if let Some(&batch_index) = shape_to_batch.get(&sid) {
                        node_batches.push(batch_index);
                    }
                }
            }

            nodes.push(SvoNode {
                name: n.string_field("_name").to_owned(),
                parent,
                translation,
                rotation,
                quaternion,
                scale,
                blend_index,
                inverse_bind,
                batches: node_batches,
            });
        }

        // Fallback single node if tree has no nodes but batches exist.
        if nodes.is_empty() && !batches.is_empty() {
            nodes.push(SvoNode {
                name: yabx_database.root_name.clone(),
                parent: None,
                translation: [0.0; 3],
                rotation: [0.0; 3],
                quaternion: None,
                scale: [1.0; 3],
                blend_index: None,
                inverse_bind: None,
                batches: (0..batches.len()).collect(),
            });
        }

        let mut pass_mask = 0u8;
        for node in &nodes {
            for &bi in &node.batches {
                if let Some(batch) = batches.get(bi)
                    && let Some(material) = materials.get(batch.material_index)
                {
                    let is_transparent = !material.alpha_test
                        && (material.is_translucent || material.blend != BlendMode::Alpha);
                    if !is_transparent {
                        pass_mask |= 1 << pass_bit::OPAQUE;
                    } else if matches!(material.blend, BlendMode::Additive | BlendMode::Subtract) {
                        pass_mask |= 1 << pass_bit::ADDITIVE;
                    } else {
                        pass_mask |= 1 << pass_bit::ALPHA;
                    }
                }
            }
        }

        let (bounds_centroid, bounds_var_xyz) = compute_rest_bounds(&nodes, &batches);

        Some(Self {
            name: yabx_database.root_name,
            nodes,
            materials,
            batches,
            bone_node_indices,
            first_vertex_color,
            pass_mask,
            bounds_centroid,
            bounds_var_xyz,
        })
    }
}

fn compute_rest_bounds(nodes: &[SvoNode], batches: &[SvoBatch]) -> ([f32; 3], [f32; 3]) {
    fn resolve(
        index: usize,
        nodes: &[SvoNode],
        local: &[[[f32; 4]; 4]],
        world: &mut [[[f32; 4]; 4]],
        resolved: &mut [bool],
        depth: usize,
    ) {
        if resolved[index] || depth > MAXIMUM_NODE_DEPTH {
            return;
        }
        resolved[index] = true;
        if let Some(p) = nodes[index].parent
            && p < nodes.len()
        {
            resolve(p, nodes, local, world, resolved, depth + 1);
            let a = world[p];
            let b = local[index];
            let mut out = [[0.0_f32; 4]; 4];
            for r in 0..4 {
                for c in 0..4 {
                    out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
                }
            }
            world[index] = out;
        } else {
            world[index] = local[index];
        }
    }

    let n = nodes.len();
    let mut local_matrices = vec![
        [
            [1.0_f32, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        n
    ];
    for (i, node) in nodes.iter().enumerate() {
        let [tx, ty, tz] = node.translation;
        let [scale_x, scale_y, scale_z] = node.scale;
        let rotation = if let Some([qx, qy, qz, qw]) = node.quaternion {
            let xx = qx * qx;
            let yy = qy * qy;
            let zz = qz * qz;
            let xy = qx * qy;
            let xz = qx * qz;
            let yz = qy * qz;
            let wx = qw * qx;
            let wy = qw * qy;
            let wz = qw * qz;
            [
                [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
                [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
                [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
            ]
        } else {
            let (sin_x, cos_x) = node.rotation[0].sin_cos();
            let (sin_y, cos_y) = node.rotation[1].sin_cos();
            let (sin_z, cos_z) = node.rotation[2].sin_cos();
            [
                [cos_y * cos_z, sin_x * sin_y * cos_z - cos_x * sin_z, cos_x * sin_y * cos_z + sin_x * sin_z],
                [cos_y * sin_z, sin_x * sin_y * sin_z + cos_x * cos_z, cos_x * sin_y * sin_z - sin_x * cos_z],
                [-sin_y, sin_x * cos_y, cos_x * cos_y],
            ]
        };
        local_matrices[i] = [
            [rotation[0][0] * scale_x, rotation[0][1] * scale_y, rotation[0][2] * scale_z, tx],
            [rotation[1][0] * scale_x, rotation[1][1] * scale_y, rotation[1][2] * scale_z, ty],
            [rotation[2][0] * scale_x, rotation[2][1] * scale_y, rotation[2][2] * scale_z, tz],
            [0.0, 0.0, 0.0, 1.0],
        ];
    }

    let mut world_matrices = local_matrices.clone();
    let mut resolved = vec![false; n];
    for i in 0..n {
        resolve(i, nodes, &local_matrices, &mut world_matrices, &mut resolved, 0);
    }

    let mut sum = [0.0_f64; 3];
    let mut sum2 = [0.0_f64; 3];
    let mut count = 0_u64;
    for (ni, node) in nodes.iter().enumerate() {
        let m = world_matrices[ni];
        for &bi in &node.batches {
            let Some(batch) = batches.get(bi) else { continue };
            for v in &batch.gpu_mesh.vertices {
                let p = if batch.is_skinned {
                    v.pos
                } else {
                    [
                        m[0][0] * v.pos[0] + m[0][1] * v.pos[1] + m[0][2] * v.pos[2] + m[0][3],
                        m[1][0] * v.pos[0] + m[1][1] * v.pos[1] + m[1][2] * v.pos[2] + m[1][3],
                        m[2][0] * v.pos[0] + m[2][1] * v.pos[1] + m[2][2] * v.pos[2] + m[2][3],
                    ]
                };
                if p.iter().all(|x| x.is_finite()) {
                    for k in 0..3 {
                        let d = f64::from(p[k]);
                        sum[k] += d;
                        sum2[k] += d * d;
                    }
                    count += 1;
                }
            }
        }
    }
    if count == 0 {
        return ([0.0; 3], [0.0; 3]);
    }
    let inverse = 1.0 / (count as f64);
    let mut centroid = [0.0_f32; 3];
    let mut var_xyz = [0.0_f32; 3];
    for k in 0..3 {
        let mean = sum[k] * inverse;
        let var = (sum2[k] * inverse - mean * mean).max(0.0);
        centroid[k] = mean as f32;
        var_xyz[k] = var as f32;
    }
    (centroid, var_xyz)
}

/// Decodes `stevia::Shape._blendTargetName` (`u32` count followed by `count` entries of
/// `u16` byte length including trailing NUL + ASCII/UTF-8 node full name).
fn decode_blend_target_names(value: &YabxValue) -> Vec<String> {
    let YabxValue::Bytes(bytes) = value else {
        return Vec::new();
    };
    if bytes.len() < 4 {
        return Vec::new();
    }
    let count = read_u32(bytes, 0) as usize;
    let mut cursor = 4usize;
    let mut out = Vec::with_capacity(count.min(256));
    for _ in 0..count {
        if cursor + 2 > bytes.len() {
            break;
        }
        let len = usize::from(u16::from_le_bytes([bytes[cursor], bytes[cursor + 1]]));
        cursor += 2;
        if cursor + len > bytes.len() {
            break;
        }
        let raw = &bytes[cursor..cursor + len];
        cursor += len;
        let nul = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
        out.push(String::from_utf8_lossy(&raw[..nul]).into_owned());
    }
    out
}

fn decode_matrix3x4_bytes(value: &YabxValue) -> Option<[[f32; 4]; 4]> {
    let YabxValue::Bytes(bytes) = value else {
        return None;
    };
    if bytes.len() < MATRIX_3X4_SIZE {
        return None;
    }
    let f = |i: usize| read_f32(bytes, i * 4);
    let m = [
        [f(0), f(1), f(2), f(3)],
        [f(4), f(5), f(6), f(7)],
        [f(8), f(9), f(10), f(11)],
        [0.0, 0.0, 0.0, 1.0],
    ];
    m.iter().flatten().all(|x| x.is_finite()).then_some(m)
}

fn stevia_wrap(v: u32) -> WrapMode {
    match v {
        texture_wrap_code::CLAMP => WrapMode::Clamp,
        texture_wrap_code::MIRRORED => WrapMode::MirroredRepeat,
        _ => WrapMode::Repeat,
    }
}

fn sanitize_vector4(v: [f32; 4], fallback: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| if v[i].is_finite() { v[i].clamp(0.0, MAXIMUM_COLOR_CHANNEL) } else { fallback[i] })
}

#[inline]
fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

#[inline]
fn read_f32(data: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

#[cfg(test)]
mod tests {
    use super::decode_blend_target_names;
    use crate::yabx::YabxValue;

    #[test]
    fn decode_blend_target_names_parses_counted_length_prefixed_strings() {
        let mut raw = Vec::new();
        raw.extend_from_slice(&2_u32.to_le_bytes());
        for s in ["|root|bone_a_01\0", "|root|bone_b_02\0"] {
            raw.extend_from_slice(&(s.len() as u16).to_le_bytes());
            raw.extend_from_slice(s.as_bytes());
        }
        let names = decode_blend_target_names(&YabxValue::Bytes(raw));
        assert_eq!(names, vec!["|root|bone_a_01", "|root|bone_b_02"]);
    }

    #[test]
    #[ignore = "needs CHUNITHM data"]
    fn retail_stages_resolve_all_skinned_bone_palettes() {
        let Ok(root) = std::env::var("LUMINA_CHUSAN_DATA") else { return };
        let mut stack = vec![std::path::PathBuf::from(root)];
        let mut skinned_batches = 0usize;
        let mut max_global_bones = 0usize;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("afb")) {
                    let Ok(bytes) = std::fs::read(&path) else { continue };
                    let Some(scene) = crate::afnc::AfncScene::parse(&bytes) else { continue };
                    for res in &scene.resources {
                        if let crate::afnc::AfrcResource::Svo(svo) = res {
                            max_global_bones = max_global_bones.max(svo.bone_node_indices.len());
                            for (bi, batch) in svo.batches.iter().enumerate() {
                                if !batch.is_skinned {
                                    continue;
                                }
                                skinned_batches += 1;
                                assert!(
                                    !batch.bone_palette.is_empty(),
                                    "{}: {} batch {bi} missing bone palette",
                                    path.display(),
                                    svo.name
                                );
                                assert!(
                                    batch.bone_palette.iter().all(Option::is_some),
                                    "{}: {} batch {bi} has unresolved bone palette entry",
                                    path.display(),
                                    svo.name
                                );
                                let max_idx = batch.bone_palette.len();
                                for v in &batch.gpu_mesh.vertices {
                                    for k in 0..4 {
                                        if v.blend_weights[k] > 0.0 {
                                            assert!(
                                                usize::from(v.blend_indices[k]) < max_idx,
                                                "{}: {} batch {bi} vertex bone index {} >= palette len {max_idx}",
                                                path.display(),
                                                svo.name,
                                                v.blend_indices[k]
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(skinned_batches >= 250, "expected >= 250 skinned retail batches, got {skinned_batches}");
        assert!(max_global_bones > 255, "expected retail models with >255 bones (e.g. st_00011_starpattern), got {max_global_bones}");
    }
}
