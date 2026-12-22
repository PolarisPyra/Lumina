//! SEGA `AVTS` (`.svo`) 3D model parser.
//!
//! Decodes `stevia::Database` (`YABX`), vertex buffers (`.VBO`), index buffers (`.IBO`),
//! embedded `.dds` textures, node hierarchies, materials, and blend/lighting states into
//! GPU-ready triangles.

use std::collections::HashMap;
use std::sync::Arc;

use crate::acroarts::yabx::{YabxDb, YabxValue};
use crate::dds::WrapMode;
use crate::raster::{BlendMode, GpuTexture, StageLightingModel, StageMaterial};

/// One decoded vertex of an `.svo` mesh.
#[derive(Debug, Clone, Copy)]
pub struct SvoVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub uv1: [f32; 2],
    pub color: [f32; 4],
    pub blend_weights: [f32; 4],
    pub blend_indices: [u8; 4],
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
    pub alpha_ref: f32,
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
    pub wrap1: (WrapMode, WrapMode),
    pub layer_blend: SvoLayerBlend,
    pub env_texture: Option<GpuTexture>,
    pub env_wrap: (WrapMode, WrapMode),
    pub specular_texture: Option<GpuTexture>,
    pub specular_wrap: (WrapMode, WrapMode),
    pub incandescence_texture: Option<GpuTexture>,
    pub incandescence_wrap: (WrapMode, WrapMode),
    pub normal_texture: Option<GpuTexture>,
    pub normal_cpu: Option<Arc<crate::dds::Texture>>,
    pub normal_wrap: (WrapMode, WrapMode),
}

/// One draw batch (triangle list expanded from a `stevia::Batch` triangle strip).
#[derive(Debug, Clone)]
pub struct SvoBatch {
    pub material_index: usize,
    pub vertices: Vec<SvoVertex>,
    /// Triangle indices (`indices.len() % 3 == 0`).
    pub indices: Vec<u32>,
    /// True when the source VBO carried skeletal blend weights/indices (`_semantics == 1`).
    pub is_skinned: bool,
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
    pub blend_index: Option<u8>,
    /// Row-major 4x4 inverse bind matrix decoded from `stevia::Node._mtxBind` (3x4 floats).
    pub inv_bind: Option<[[f32; 4]; 4]>,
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
}

impl SvoModel {
    pub fn predecode_textures(&self) {
        for mat in &self.materials {
            if let Some(tex) = &mat.texture {
                tex.predecode();
            }
            if let Some(tex) = &mat.texture1 {
                tex.predecode();
            }
            if let Some(tex) = &mat.env_texture {
                tex.predecode();
            }
        }
    }

    /// Parses an `AVTS` `.svo` blob.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 0x80 || &data[0..4] != b"AVTS" {
            return None;
        }
        let count = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
        if count == 0 || count > 2048 || 0x80 + count * 0x400 > data.len() {
            return None;
        }

        let mut yabx_slice: Option<&[u8]> = None;
        let mut dds_map: HashMap<String, Arc<[u8]>> = HashMap::new();
        let mut vbo_map: HashMap<String, &[u8]> = HashMap::new();
        let mut ibo_map: HashMap<String, &[u8]> = HashMap::new();

        for i in 0..count {
            let eoff = 0x80 + i * 0x400;
            let name_bytes = &data[eoff..eoff + 0x200];
            let nul = name_bytes.iter().position(|&b| b == 0).unwrap_or(0x200);
            let name = String::from_utf8_lossy(&name_bytes[..nul]).into_owned();
            let sz = read_u32(data, eoff + 0x208) as usize;
            let doff = read_u32(data, eoff + 0x20c) as usize;
            if doff.checked_add(sz).is_none_or(|end| end > data.len()) {
                continue;
            }
            let slice = &data[doff..doff + sz];
            if slice.len() >= 4 && &slice[0..4] == b"YABX" {
                yabx_slice = Some(slice);
            } else if slice.len() >= 4 && &slice[0..4] == b"DDS " {
                dds_map.insert(name, Arc::from(slice));
            } else if std::path::Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("vbo")) {
                vbo_map.insert(name, slice);
            } else if std::path::Path::new(&name).extension().is_some_and(|e| e.eq_ignore_ascii_case("ibo")) {
                ibo_map.insert(name, slice);
            }
        }

        let db = YabxDb::parse(yabx_slice?)?;

        // Decode materials (`stevia::State`).
        let mut state_to_mat: HashMap<u16, usize> = HashMap::new();
        let mut materials: Vec<SvoMaterial> = Vec::new();

        for state in db.by_class("stevia::State") {
            let mat_idx = materials.len();
            state_to_mat.insert(state.id, mat_idx);

            let name = state.str_field("_name").to_owned();
            let lighting_str = state.str_field("_lighting");
            let model = match lighting_str {
                "lambert" => StageLightingModel::Lambert,
                "phong" => StageLightingModel::Phong,
                _ => StageLightingModel::Constant,
            };

            let blend_src = state.u32_field("_blendFactorSrc");
            let blend_dst = state.u32_field("_blendFactorDst");
            let blend = if blend_dst == 1 {
                BlendMode::Additive
            } else if blend_src == 8 && blend_dst == 0 {
                BlendMode::Multiply
            } else {
                BlendMode::Alpha
            };
            let transparent_double_side = state.u32_field("_transparentDoubleSide") != 0;
            let fill_type = state.u32_field("_fillType");
            let alpha_test = fill_type == 1;
            let raw_alpha_ref = state.u32_field("_alphaRef");
            let alpha_ref = if raw_alpha_ref > 0 {
                (raw_alpha_ref.min(255) as f32) / 255.0
            } else {
                0.5
            };

            let mut diffuse = [1.0_f32; 4];
            let mut diffuse_scale = 1.0_f32;
            let mut ambient = [0.0_f32; 3];
            let mut emissive = [0.0_f32; 3];
            let mut emissive_scale = 1.0_f32;
            let mut specular = [0.0_f32; 3];
            let mut specular_scale = 1.0_f32;
            let mut shininess = 24.0_f32;
            let mut use_vertex_color = true;
            let mut layer_blend_fn: u32 = 0;
            let mut layer_blend_src: u32 = 2;
            let mut layer_blend_dst: u32 = 3;
            let alpha_fill = fill_type == 2;
            let mut is_translucent = blend == BlendMode::Additive || transparent_double_side || alpha_fill;

            for &pid in state.refs_field("_userParameter") {
                let Some(param) = db.get(pid) else { continue };
                let pname = param.str_field("_name");
                let Some(val_obj) = db.get(param.u16_field("_value")) else { continue };
                let vtype = val_obj.u32_field("_variantType");
                match pname {
                    "diffuse" if vtype == 2 => {
                        if let Some(c) = val_obj.get("_valueColor").and_then(YabxValue::as_vec4) {
                            diffuse = sanitize_vec4(c, [1.0; 4]);
                            if diffuse[3] < 0.98 {
                                is_translucent = true;
                            }
                        }
                    }
                    "ambient" if vtype == 2 => {
                        if let Some(c) = val_obj.get("_valueColor").and_then(YabxValue::as_vec4) {
                            let s = sanitize_vec4(c, [0.0, 0.0, 0.0, 1.0]);
                            ambient = [s[0], s[1], s[2]];
                        }
                    }
                    "emissive" | "incandescence" if vtype == 2 => {
                        if let Some(c) = val_obj.get("_valueColor").and_then(YabxValue::as_vec4) {
                            let s = sanitize_vec4(c, [0.0, 0.0, 0.0, 1.0]);
                            emissive = [
                                (emissive[0] + s[0]).min(2.0),
                                (emissive[1] + s[1]).min(2.0),
                                (emissive[2] + s[2]).min(2.0),
                            ];
                        }
                    }
                    "specular" if vtype == 2 => {
                        if let Some(c) = val_obj.get("_valueColor").and_then(YabxValue::as_vec4) {
                            let s = sanitize_vec4(c, [0.0, 0.0, 0.0, 1.0]);
                            specular = [s[0], s[1], s[2]];
                        }
                    }
                    "shininess" if vtype == 0 => {
                        if let Some(s) = val_obj.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s > 0.0
                        {
                            shininess = s;
                        }
                    }
                    "opacity" if vtype == 0 => {
                        if let Some(op) = val_obj.get("_valueF32").and_then(YabxValue::as_f32)
                            && op.is_finite()
                            && op < 0.99
                        {
                            diffuse[3] *= op.max(0.0);
                            is_translucent = true;
                        }
                    }
                    "seaAlphaSort" if vtype == 1 => {
                        if val_obj.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0) != 0 {
                            is_translucent = true;
                        }
                    }
                    "tsEnableVertexColor" if vtype == 1 => {
                        use_vertex_color = val_obj.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(1) != 0;
                    }
                    "tsDiffuseScale" if vtype == 0 => {
                        if let Some(s) = val_obj.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            diffuse_scale *= s;
                        }
                    }
                    "tsSpecularScale" if vtype == 0 => {
                        if let Some(s) = val_obj.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            specular_scale *= s;
                        }
                    }
                    "tsIncandescenceScale" if vtype == 0 => {
                        if let Some(s) = val_obj.get("_valueF32").and_then(YabxValue::as_f32)
                            && s.is_finite()
                            && s >= 0.0
                        {
                            emissive_scale *= s;
                        }
                    }
                    "tsLayerBlendFunction" if vtype == 1 => {
                        layer_blend_fn = val_obj.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(0);
                    }
                    "tsLayerBlendFactorSrc" if vtype == 1 => {
                        layer_blend_src = val_obj.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(2);
                    }
                    "tsLayerBlendFactorDst" if vtype == 1 => {
                        layer_blend_dst = val_obj.get("_valueS32").and_then(YabxValue::as_u32).unwrap_or(3);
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
            let mut wrap1 = (WrapMode::Repeat, WrapMode::Repeat);
            let mut env_texture = None;
            let mut env_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut specular_texture = None;
            let mut specular_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut incandescence_texture = None;
            let mut incandescence_wrap = (WrapMode::Repeat, WrapMode::Repeat);
            let mut normal_texture = None;
            let mut normal_cpu = None;
            let mut normal_wrap = (WrapMode::Repeat, WrapMode::Repeat);

            let tex_refs = state.refs_field("_texture");
            let mut base_count = 0usize;
            for &tid in tex_refs {
                let Some(tex_obj) = db.get(tid) else { continue };
                let ttype = tex_obj.str_field("_textureType");
                let twrap = (
                    stevia_wrap(tex_obj.u32_field("_wrapU")),
                    stevia_wrap(tex_obj.u32_field("_wrapV")),
                );
                let tname = tex_obj.str_field("_name").to_owned();
                let mut tchunk = String::new();
                let mut tgpu = None;
                if let Some(img_obj) = db.get(tex_obj.u16_field("_image")) {
                    let chunk_name = img_obj.str_field("_chunkFileName");
                    chunk_name.clone_into(&mut tchunk);
                    let alpha_mode = img_obj.u32_field("_alphaMode");
                    if ttype == "base" && base_count == 0 && alpha_mode >= 2 && !alpha_test {
                        is_translucent = true;
                    }
                    if let Some(dds_bytes) = dds_map.get(chunk_name) {
                        tgpu = Some(GpuTexture::from_owned_dds(Arc::clone(dds_bytes), 4));
                    }
                }
                if ttype == "base" || (ttype.is_empty() && base_count == 0) {
                    if base_count == 0 {
                        texture = tgpu;
                        texture_name = tname;
                        texture_chunk_name = tchunk;
                        wrap = twrap;
                    } else if base_count == 1 {
                        texture1 = tgpu;
                        texture1_name = tname;
                        texture1_chunk_name = tchunk;
                        wrap1 = twrap;
                    }
                    base_count += 1;
                } else if ttype == "environment" && env_texture.is_none() {
                    env_texture = tgpu;
                    env_wrap = twrap;
                } else if ttype == "specular" && specular_texture.is_none() {
                    specular_texture = tgpu;
                    specular_wrap = twrap;
                } else if matches!(ttype, "incandescence" | "emissive") && incandescence_texture.is_none() {
                    incandescence_texture = tgpu;
                    incandescence_wrap = twrap;
                } else if matches!(ttype, "normal" | "bump") && normal_texture.is_none() {
                    normal_texture = tgpu;
                    normal_wrap = twrap;
                    if let Some(dds_bytes) = dds_map.get(tchunk.as_str()) {
                        normal_cpu = Some(Arc::new(crate::dds::Texture::from_dds_2d(dds_bytes)));
                    }
                }
            }
            if texture.is_none()
                && let Some(tex_obj) = tex_refs.first().and_then(|&tid| db.get(tid))
            {
                wrap = (
                    stevia_wrap(tex_obj.u32_field("_wrapU")),
                    stevia_wrap(tex_obj.u32_field("_wrapV")),
                );
                tex_obj.str_field("_name").clone_into(&mut texture_name);
                if let Some(img_obj) = db.get(tex_obj.u16_field("_image")) {
                    let chunk_name = img_obj.str_field("_chunkFileName");
                    chunk_name.clone_into(&mut texture_chunk_name);
                    if let Some(dds_bytes) = dds_map.get(chunk_name) {
                        texture = Some(GpuTexture::from_owned_dds(Arc::clone(dds_bytes), 4));
                    }
                }
            }

            let layer_blend = if texture1.is_none() {
                SvoLayerBlend::None
            } else if layer_blend_fn == 2 || layer_blend_dst == 0 {
                SvoLayerBlend::Multiply
            } else if layer_blend_src == 1 && layer_blend_dst == 1 {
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
                alpha_ref,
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
                wrap1,
                layer_blend,
                env_texture,
                env_wrap,
                specular_texture,
                specular_wrap,
                incandescence_texture,
                incandescence_wrap,
                normal_texture,
                normal_cpu,
                normal_wrap,
            });
        }

        if materials.is_empty() {
            materials.push(SvoMaterial {
                name: String::from("default"),
                lighting: StageMaterial::default(),
                blend: BlendMode::Alpha,
                is_translucent: false,
                alpha_test: false,
                alpha_ref: 0.5,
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
                wrap1: (WrapMode::Repeat, WrapMode::Repeat),
                layer_blend: SvoLayerBlend::None,
                env_texture: None,
                env_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                specular_texture: None,
                specular_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                incandescence_texture: None,
                incandescence_wrap: (WrapMode::Repeat, WrapMode::Repeat),
                normal_texture: None,
                normal_cpu: None,
                normal_wrap: (WrapMode::Repeat, WrapMode::Repeat),
            });
        }

        // Decode shapes -> batches.
        let mut shape_to_batch: HashMap<u16, usize> = HashMap::new();
        let mut batches: Vec<SvoBatch> = Vec::new();
        let mut first_vertex_color = None;

        for shape in db.by_class("stevia::Shape") {
            let mat_idx = state_to_mat.get(&shape.u16_field("_state")).copied().unwrap_or(0);
            let Some(batch_obj) = db.get(shape.u16_field("_batch")) else { continue };
            let Some(&vb_id) = batch_obj.refs_field("_vertexBufferList").first() else { continue };
            let Some(vb_obj) = db.get(vb_id) else { continue };
            let Some(ib_obj) = db.get(batch_obj.u16_field("_indexBuffer")) else { continue };

            let vb_name = vb_obj.str_field("_chunkFileName");
            let ib_name = ib_obj.str_field("_chunkFileName");
            let Some(&vb_raw) = vbo_map.get(vb_name) else { continue };
            let Some(&ib_raw) = ibo_map.get(ib_name) else { continue };

            let stride = vb_obj.u32_field("_stride") as usize;
            if stride < 12 {
                continue;
            }
            let total_verts = (vb_raw.len() / stride).min(vb_obj.u32_field("_vertexNumber") as usize);
            if total_verts == 0 {
                continue;
            }

            let mut pos_off: Option<usize> = None;
            let mut norm_attr: Option<(usize, u32)> = None;
            let mut uv_off: Option<usize> = None;
            let mut uv1_off: Option<usize> = None;
            let mut col_attr: Option<(usize, u32)> = None;
            let mut skin0_attr: Option<(usize, u32)> = None;
            let mut skin1_attr: Option<(usize, u32)> = None;
            let mut cur_off = 0usize;
            if let Some(vd) = db.get(vb_obj.u16_field("_vertexDeclaration")) {
                for &eid in vd.refs_field("_vertexElement") {
                    let Some(el) = db.get(eid) else { continue };
                    let sem = el.u32_field("_semantics");
                    let etype = el.u32_field("_elementType");
                    let eidx = el.u32_field("_index");
                    let esize = match etype {
                        1 => 8,
                        2 => 12,
                        3 => 16,
                        _ => 4,
                    };
                    match (sem, eidx) {
                        (0, 0) => pos_off = Some(cur_off),
                        (1, 0) => skin0_attr = Some((cur_off, etype)),
                        (2, 0) => skin1_attr = Some((cur_off, etype)),
                        (3, 0) => norm_attr = Some((cur_off, etype)),
                        (5, 0) => uv_off = Some(cur_off),
                        (5, 1) => uv1_off = Some(cur_off),
                        (10, 0) => col_attr = Some((cur_off, etype)),
                        _ => {}
                    }
                    cur_off += esize;
                }
            }
            let pos_off = pos_off.unwrap_or(0);
            let is_skinned = skin0_attr.is_some();

            let idx_start = batch_obj.u32_field("_indexStart") as usize;
            let idx_num = batch_obj.u32_field("_indexNumber") as usize;
            let prim_type = batch_obj.u32_field("_primitiveType");
            if (idx_start + idx_num) * 2 > ib_raw.len() || idx_num < 3 {
                continue;
            }

            // Decode triangle indices (prim_type == 4 is TRIANGLE_STRIP, otherwise TRIANGLE_LIST).
            let mut tri_indices: Vec<u32> = Vec::with_capacity(idx_num * 3);
            let read_idx = |k: usize| -> u32 {
                let o = (idx_start + k) * 2;
                u32::from(u16::from_le_bytes([ib_raw[o], ib_raw[o + 1]]))
            };

            if prim_type == 4 {
                for k in 0..idx_num.saturating_sub(2) {
                    let a = read_idx(k);
                    let b = read_idx(k + 1);
                    let c = read_idx(k + 2);
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if (a as usize) >= total_verts || (b as usize) >= total_verts || (c as usize) >= total_verts {
                        continue;
                    }
                    if k & 1 == 0 {
                        tri_indices.extend_from_slice(&[a, b, c]);
                    } else {
                        tri_indices.extend_from_slice(&[a, c, b]);
                    }
                }
            } else {
                let mut k = 0;
                while k + 2 < idx_num {
                    let (a, b, c) = (read_idx(k), read_idx(k + 1), read_idx(k + 2));
                    k += 3;
                    if a == b || b == c || a == c {
                        continue;
                    }
                    if (a as usize) < total_verts && (b as usize) < total_verts && (c as usize) < total_verts {
                        tri_indices.extend_from_slice(&[a, b, c]);
                    }
                }
            }

            if tri_indices.is_empty() {
                continue;
            }

            // Compact only referenced vertices so multi-batch shared VBOs don't duplicate 32k vertices.
            let mut remap: HashMap<u32, u32> = HashMap::new();
            let mut vertices: Vec<SvoVertex> = Vec::new();
            for idx in &mut tri_indices {
                let old = *idx;
                let new_idx = *remap.entry(old).or_insert_with(|| {
                    let base = (old as usize) * stride;
                    let pos = [
                        read_f32(vb_raw, base + pos_off),
                        read_f32(vb_raw, base + pos_off + 4),
                        read_f32(vb_raw, base + pos_off + 8),
                    ];
                    let normal = if let Some((no, etype)) = norm_attr {
                        if etype == 2 && base + no + 12 <= vb_raw.len() {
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
                    let uv = if let Some(uo) = uv_off {
                        if base + uo + 8 <= vb_raw.len() {
                            [read_f32(vb_raw, base + uo), read_f32(vb_raw, base + uo + 4)]
                        } else {
                            [0.0, 0.0]
                        }
                    } else {
                        [0.0, 0.0]
                    };
                    let uv1 = if let Some(uo) = uv1_off {
                        if base + uo + 8 <= vb_raw.len() {
                            [read_f32(vb_raw, base + uo), read_f32(vb_raw, base + uo + 4)]
                        } else {
                            uv
                        }
                    } else {
                        uv
                    };
                    let color = if let Some((co, etype)) = col_attr {
                        if etype == 3 && base + co + 16 <= vb_raw.len() {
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
                        } else if base + co + 4 <= vb_raw.len() {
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
                    // Decode Stevia interleaved skinning: `sem=1` -> `[w0, i0, w1, i1]`, `sem=2` -> `[w2, i2, w3, i3]`.
                    let mut blend_weights = [0.0_f32; 4];
                    let mut blend_indices = [0_u8; 4];
                    if let Some((s0, etype)) = skin0_attr
                        && etype == 8 && base + s0 + 4 <= vb_raw.len() {
                            blend_weights[0] = f32::from(vb_raw[base + s0]) / 255.0;
                            blend_indices[0] = vb_raw[base + s0 + 1];
                            blend_weights[1] = f32::from(vb_raw[base + s0 + 2]) / 255.0;
                            blend_indices[1] = vb_raw[base + s0 + 3];
                        }
                    if let Some((s1, etype)) = skin1_attr
                        && etype == 8 && base + s1 + 4 <= vb_raw.len() {
                            blend_weights[2] = f32::from(vb_raw[base + s1]) / 255.0;
                            blend_indices[2] = vb_raw[base + s1 + 1];
                            blend_weights[3] = f32::from(vb_raw[base + s1 + 2]) / 255.0;
                            blend_indices[3] = vb_raw[base + s1 + 3];
                        }
                    let id = vertices.len() as u32;
                    vertices.push(SvoVertex {
                        pos,
                        normal,
                        uv,
                        uv1,
                        color,
                        blend_weights,
                        blend_indices,
                    });
                    id
                });
                *idx = new_idx;
            }

            let batch_idx = batches.len();
            batches.push(SvoBatch {
                material_index: mat_idx,
                vertices,
                indices: tri_indices,
                is_skinned,
            });
            shape_to_batch.insert(shape.id, batch_idx);
        }

        // Decode nodes (`stevia::Node`).
        let raw_nodes: Vec<_> = db.by_class("stevia::Node").collect();
        let mut id_to_idx: HashMap<u16, usize> = HashMap::with_capacity(raw_nodes.len());
        for (i, n) in raw_nodes.iter().enumerate() {
            id_to_idx.insert(n.id, i);
        }

        let mut nodes: Vec<SvoNode> = Vec::with_capacity(raw_nodes.len());
        let mut bone_node_indices: Vec<Option<usize>> = Vec::new();
        for (node_idx, n) in raw_nodes.into_iter().enumerate() {
            let parent = id_to_idx.get(&n.u16_field("_parent")).copied();
            let translation = n.get("_translation").and_then(YabxValue::as_vec3).unwrap_or([0.0; 3]);
            let rotation = n.get("_rotation").and_then(YabxValue::as_vec3).unwrap_or([0.0; 3]);
            let quaternion = n.get("_quaternion").and_then(YabxValue::as_vec4).and_then(|q| {
                let len2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3];
                (len2 > 1e-6 && len2.is_finite()).then(|| {
                    let inv = len2.sqrt().recip();
                    [q[0] * inv, q[1] * inv, q[2] * inv, q[3] * inv]
                })
            });
            let scale = n.get("_scale").and_then(YabxValue::as_vec3).unwrap_or([1.0; 3]);
            let raw_bidx = n.get("_blendIndex").and_then(YabxValue::as_u32).unwrap_or(u32::MAX);
            let blend_index = (raw_bidx < 255).then_some(raw_bidx as u8);
            if let Some(bi) = blend_index {
                let bi_usize = usize::from(bi);
                if bone_node_indices.len() <= bi_usize {
                    bone_node_indices.resize(bi_usize + 1, None);
                }
                bone_node_indices[bi_usize] = Some(node_idx);
            }
            let inv_bind = n.get("_mtxBind").and_then(decode_mat3x4_bytes);

            let mut node_batches = Vec::new();
            let mesh_id = n.u16_field("_mesh");
            if let Some(mesh_obj) = db.get(mesh_id) {
                for &sid in mesh_obj.refs_field("_shape") {
                    if let Some(&bidx) = shape_to_batch.get(&sid) {
                        node_batches.push(bidx);
                    }
                }
            }

            nodes.push(SvoNode {
                name: n.str_field("_name").to_owned(),
                parent,
                translation,
                rotation,
                quaternion,
                scale,
                blend_index,
                inv_bind,
                batches: node_batches,
            });
        }

        // Fallback single node if tree has no nodes but batches exist.
        if nodes.is_empty() && !batches.is_empty() {
            nodes.push(SvoNode {
                name: db.root_name.clone(),
                parent: None,
                translation: [0.0; 3],
                rotation: [0.0; 3],
                quaternion: None,
                scale: [1.0; 3],
                blend_index: None,
                inv_bind: None,
                batches: (0..batches.len()).collect(),
            });
        }

        Some(Self {
            name: db.root_name,
            nodes,
            materials,
            batches,
            bone_node_indices,
            first_vertex_color,
        })
    }
}

fn decode_mat3x4_bytes(val: &YabxValue) -> Option<[[f32; 4]; 4]> {
    let YabxValue::Bytes(bytes) = val else {
        return None;
    };
    if bytes.len() < 48 {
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
        1 => WrapMode::Clamp,
        2 => WrapMode::MirroredRepeat,
        _ => WrapMode::Repeat,
    }
}

fn sanitize_vec4(v: [f32; 4], fallback: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| if v[i].is_finite() { v[i].clamp(0.0, 2.5) } else { fallback[i] })
}

#[inline]
fn read_u32(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

#[inline]
fn read_f32(data: &[u8], off: usize) -> f32 {
    f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}
