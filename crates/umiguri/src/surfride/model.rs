//! SEGA SurfRide `.srd` scene graph, texture atlas, cast, and animation data model.
//!
//! Decodes parsed [`VtbfNode`] trees from `vtbf.rs` into structured scenes, layers, casts
//! (`Null`, `Image`/`CIMG`, `Slice`/`CSLI`, `Reference`/`CRFD`, `Number`/`CNUM`, `Text`/`TEXT`),
//! texture crop tables (`TEX `/`CROP`), and animation keyframe tracks (`ANIM`/`MOT `/`TRK `/`KEY `).

use std::collections::HashMap;

use super::vtbf::{VtbfField, VtbfNode, VtbfValue, parse_vtbf};

/// A parsed SurfRide `.srd` project (`PROJ`).
#[derive(Debug, Clone)]
pub struct SrdProject {
    pub name: String,
    pub scenes: Vec<SrdScene>,
    pub textures: Vec<SrdTexture>,
    pub tex_index_by_name: HashMap<String, usize>,
}

/// One texture atlas (`TEX `) and its rectangle crop list (`CROP`).
#[derive(Debug, Clone)]
pub struct SrdTexture {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// `[x0, y0, x1, y1]` in texels.
    pub crops: Vec<[f32; 4]>,
}

/// One SurfRide scene (`SCN `), e.g. `1920x1080`.
#[derive(Debug, Clone)]
pub struct SrdScene {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub layers: Vec<SrdLayer>,
}

/// One SurfRide layer (`LAYR`) containing a cast hierarchy and named animations.
#[derive(Debug, Clone)]
pub struct SrdLayer {
    pub name: String,
    pub flags: u32,
    pub casts: Vec<SrdCast>,
    pub animations: Vec<SrdAnimation>,
    pub cast_index_by_name: HashMap<String, usize>,
    pub anim_index_by_name: HashMap<String, usize>,
}

impl SrdLayer {
    /// Returns whether this layer is a SurfRide stencil mask layer (`flags & 0x10 != 0`),
    /// which defines a clipping region rather than drawing color pixels.
    #[must_use]
    pub const fn is_mask(&self) -> bool {
        (self.flags & 0x10) != 0
    }
}

/// One cast node (`NODE` + `TRS2`/`TRS3` + optional `DATA` entry).
#[derive(Debug, Clone)]
pub struct SrdCast {
    pub name: String,
    pub node_flags: u32,
    pub first_child: i32,
    pub next_sibling: i32,
    pub transform: SrdTransform,
    pub data: SrdCastData,
}

/// Local transform and display state of a cast (`TRS2` or `TRS3`).
#[derive(Debug, Clone, Copy)]
pub struct SrdTransform {
    pub pos: [f32; 3],
    /// Rotation angles in radians `(rx, ry, rz)`.
    pub rot: [f32; 3],
    pub scale: [f32; 3],
    pub visible: bool,
    /// Material color RGBA `[0..=1]`.
    pub color: [f32; 4],
    /// Illumination / additive tint color RGBA `[0..=1]`.
    pub illum: [f32; 4],
}

impl Default for SrdTransform {
    fn default() -> Self {
        Self {
            pos: [0.0; 3],
            rot: [0.0; 3],
            scale: [1.0; 3],
            visible: true,
            color: [1.0; 4],
            illum: [0.0, 0.0, 0.0, 1.0],
        }
    }
}

/// Texture + crop index pair from `CREF` / `CRE1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SrdCropRef {
    pub tex_idx: i16,
    pub crop_idx: i16,
}

/// Blend mode encoded in `CIMG` flags (`tag 73`, bits `0..=1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrdBlendMode {
    Alpha,
    Additive,
    Subtract,
    Multiply,
}

/// Type-specific cast payload from `DATA`.
#[derive(Debug, Clone)]
pub enum SrdCastData {
    Null,
    Image(SrdImageData),
    Slice(SrdSliceData),
    Reference(SrdRefData),
    Number(SrdNumberData),
    Text(SrdTextData),
}

/// `CIMG` image/sprite/solid-rect cast.
#[derive(Debug, Clone)]
pub struct SrdImageData {
    pub flags: u32,
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub crop_idx0: i32,
    pub crop_idx1: i32,
    pub vertex_colors: [[f32; 4]; 4],
    pub crops0: Vec<SrdCropRef>,
    pub crops1: Vec<SrdCropRef>,
    /// Optional embedded `TEXT` child attached to a `CIMG` text box.
    pub text: Option<SrdTextData>,
}

impl SrdImageData {
    #[must_use]
    pub const fn blend_mode(&self) -> SrdBlendMode {
        match self.flags & 0x03 {
            1 => SrdBlendMode::Additive,
            2 => SrdBlendMode::Subtract,
            3 => SrdBlendMode::Multiply,
            _ => SrdBlendMode::Alpha,
        }
    }

    #[must_use]
    pub const fn flip_x(&self) -> bool {
        (self.flags & 0x10) != 0
    }

    #[must_use]
    pub const fn flip_y(&self) -> bool {
        (self.flags & 0x20) != 0
    }

    #[must_use]
    pub const fn is_text_placeholder(&self) -> bool {
        (self.flags & 0x100) != 0 || self.text.is_some()
    }
}

/// One cell of a `CSLI` / `SLIC` 3x1, 1x3, or 3x3 slice cast.
#[derive(Debug, Clone, Copy)]
pub struct SrdSliceCell {
    pub flags: u32,
    pub fixed_width: f32,
    pub fixed_height: f32,
    pub crop_idx: i32,
    pub color: [f32; 4],
}

/// `CSLI` 9-slice / 3-slice cast.
#[derive(Debug, Clone)]
pub struct SrdSliceData {
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub h_count: u8,
    pub v_count: u8,
    pub vertex_colors: [[f32; 4]; 4],
    pub crops: Vec<SrdCropRef>,
    pub cells: Vec<SrdSliceCell>,
}

/// `CRFD` reference cast instantiating another layer (within the same or another scene).
#[derive(Debug, Clone)]
pub struct SrdRefData {
    pub scene_name: String,
    pub layer_name: String,
    pub anim_index: u16,
    pub anim_name: String,
    pub frame: f32,
}

/// `CNUM` bitmap number cast.
#[derive(Debug, Clone)]
pub struct SrdNumberData {
    pub width: f32,
    pub height: f32,
    pub pivot: [f32; 2],
    pub num_flags: u32,
    pub align_flags: u32,
    pub default_int: u32,
    pub default_frac: f32,
    pub digit_w: f32,
    pub digit_h: f32,
    pub punct_w: f32,
    pub punct_h: f32,
    pub digit_spacing: f32,
    pub max_digits: u16,
    pub punct_spacing: f32,
    pub frac_digits: u16,
    pub comma_crop: i16,
    pub plus_crop: i16,
    pub minus_crop: i16,
    pub dot_crop: i16,
    pub crops: Vec<SrdCropRef>,
}

/// `TEXT` cast payload (standalone or attached to a `CIMG`).
#[derive(Debug, Clone)]
pub struct SrdTextData {
    pub font_id: u32,
    pub align: i16,
    pub default_text: String,
    pub scale: [f32; 2],
}

/// One named layer animation (`ANIM`).
#[derive(Debug, Clone)]
pub struct SrdAnimation {
    pub name: String,
    pub end_frame: u32,
    pub motions: Vec<SrdMotion>,
}

impl SrdAnimation {
    #[must_use]
    pub fn max_frame(&self) -> f32 {
        let mut max_f = 0.0_f32;
        for m in &self.motions {
            for t in &m.tracks {
                if t.end_frame != u32::MAX {
                    max_f = max_f.max(t.end_frame as f32);
                }
                if let Some(last) = t.keys.last() {
                    max_f = max_f.max(last.frame);
                }
            }
        }
        max_f
    }
}

/// One cast's motion (`MOT `) inside an animation.
#[derive(Debug, Clone)]
pub struct SrdMotion {
    pub cast_idx: i32,
    pub tracks: Vec<SrdTrack>,
}

/// SurfRide track property types (`TRK ` tag 83).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrdTrackKind {
    PosX,
    PosY,
    PosZ,
    RotX,
    RotY,
    RotZ,
    ScaleX,
    ScaleY,
    ScaleZ,
    MaterialColor,
    Visible,
    Width,
    Height,
    VertexColor(u8),
    CropIdx0,
    IllumColor,
    CropIdx1,
    Alpha,
    IllumAlpha,
    Unknown(u16),
}

impl SrdTrackKind {
    #[must_use]
    const fn from_raw(v: u16) -> Self {
        match v {
            0 => Self::PosX,
            1 => Self::PosY,
            2 => Self::PosZ,
            3 => Self::RotX,
            4 => Self::RotY,
            5 => Self::RotZ,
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
            17 => Self::CropIdx0,
            19 => Self::IllumColor,
            20 => Self::CropIdx1,
            21 => Self::Alpha,
            22 => Self::IllumAlpha,
            other => Self::Unknown(other),
        }
    }
}

/// Keyframe interpolation mode (`KEY ` tag 92).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrdInterp {
    Constant,
    Linear,
    Hermite,
}

/// Keyframe value payload (`KEY ` tag 91).
#[derive(Debug, Clone, Copy)]
pub enum SrdKeyValue {
    Float(f32),
    Int(i32),
    Color([f32; 4]),
}

/// One keyframe in a [`SrdTrack`].
#[derive(Debug, Clone, Copy)]
pub struct SrdKey {
    pub frame: f32,
    pub value: SrdKeyValue,
    pub interp: SrdInterp,
    pub in_slope: f32,
    pub out_slope: f32,
}

/// One animated property track (`TRK `).
#[derive(Debug, Clone)]
pub struct SrdTrack {
    pub kind: SrdTrackKind,
    pub flags: u32,
    pub start_frame: u32,
    pub end_frame: u32,
    pub keys: Vec<SrdKey>,
}

impl SrdTrack {
    /// Returns whether this track has SurfRide's per-track repeat/loop flag (`tag 84 & 0x100`).
    #[must_use]
    pub const fn is_loop(&self) -> bool {
        (self.flags & 0x100) != 0
    }
}

impl SrdProject {
    /// Parses a SurfRide `.srd` file from raw bytes.
    #[must_use]
    pub fn parse(data: &[u8]) -> Option<Self> {
        let roots = parse_vtbf(data)?;
        let proj = roots.iter().find(|n| &n.tag == b"PROJ").or_else(|| roots.first())?;
        let name = proj.str_field(3).to_owned();

        let mut scenes = Vec::new();
        let mut textures = Vec::new();
        let mut tex_index_by_name = HashMap::new();

        for ch in &proj.children {
            match &ch.tag {
                b"SCN " => scenes.push(parse_scene(ch)),
                b"TEXL" => {
                    for tex_node in &ch.children {
                        if &tex_node.tag == b"TEX " {
                            let tex = parse_texture(tex_node);
                            let idx = textures.len();
                            if !tex.name.is_empty() {
                                tex_index_by_name.entry(tex.name.clone()).or_insert(idx);
                            }
                            textures.push(tex);
                        }
                    }
                }
                _ => {}
            }
        }

        Some(Self { name, scenes, textures, tex_index_by_name })
    }

    /// Finds a layer by name across all scenes in this project.
    #[must_use]
    pub fn find_layer(&self, layer_name: &str) -> Option<(&SrdScene, &SrdLayer)> {
        for scene in &self.scenes {
            if let Some(layer) = scene.layers.iter().find(|l| l.name == layer_name) {
                return Some((scene, layer));
            }
        }
        None
    }

    /// Resolves a `(tex_idx, crop_idx)` reference into `(texture_name, [x0, y0, x1, y1])`.
    #[must_use]
    pub fn resolve_crop(&self, crop_ref: SrdCropRef) -> Option<(&str, [f32; 4])> {
        let ti = usize::try_from(crop_ref.tex_idx).ok()?;
        let ci = usize::try_from(crop_ref.crop_idx).ok()?;
        let tex = self.textures.get(ti)?;
        let rect = *tex.crops.get(ci)?;
        Some((tex.name.as_str(), rect))
    }
}

fn parse_texture(node: &VtbfNode) -> SrdTexture {
    let name = node.str_field(97).to_owned();
    let width = node.u32_field(64);
    let height = node.u32_field(65);
    let mut crops = Vec::new();
    for ch in &node.children {
        if &ch.tag == b"CROP" {
            for f in &ch.fields {
                if f.tag == 101
                    && let VtbfValue::Vec4I16([x0, y0, x1, y1]) = f.value {
                        crops.push([f32::from(x0), f32::from(y0), f32::from(x1), f32::from(y1)]);
                    }
            }
        }
    }
    SrdTexture { name, width, height, crops }
}

fn parse_scene(node: &VtbfNode) -> SrdScene {
    let name = node.str_field(3).to_owned();
    let width = node.u32_field(64).max(1) as f32;
    let height = node.u32_field(65).max(1) as f32;
    let mut layers = Vec::new();
    for ch in &node.children {
        if &ch.tag == b"LAYR" {
            layers.push(parse_layer(ch));
        }
    }
    SrdScene { name, width, height, layers }
}

fn parse_layer(node: &VtbfNode) -> SrdLayer {
    let name = node.str_field(3).to_owned();
    let flags = node.u32_field(32);
    let mut casts = Vec::new();
    let mut animations = Vec::new();

    for ch in &node.children {
        match &ch.tag {
            b"CAST" => casts = parse_casts(ch),
            b"ANIM" => animations.push(parse_animation(ch)),
            _ => {}
        }
    }

    let mut cast_index_by_name = HashMap::with_capacity(casts.len());
    for (i, c) in casts.iter().enumerate() {
        cast_index_by_name.entry(c.name.clone()).or_insert(i);
    }
    let mut anim_index_by_name = HashMap::with_capacity(animations.len());
    for (i, a) in animations.iter().enumerate() {
        anim_index_by_name.entry(a.name.clone()).or_insert(i);
    }

    SrdLayer { name, flags, casts, animations, cast_index_by_name, anim_index_by_name }
}

fn rec_field<'a>(rec: &[&'a VtbfField], tag: u8) -> Option<&'a VtbfValue> {
    rec.iter().find(|f| f.tag == tag).map(|f| &f.value)
}

/// Converts SurfRide fixed-point angle (`0x10000` = 360°) to radians.
#[inline]
fn srd_angle_to_rad(raw: i32) -> f32 {
    (raw as f32) * (std::f32::consts::TAU / 65536.0)
}

fn parse_casts(cast_node: &VtbfNode) -> Vec<SrdCast> {
    let mut node_recs = Vec::new();
    let mut trs_recs: Vec<(bool, Vec<Vec<&VtbfField>>)> = Vec::new();
    let mut data_map: HashMap<usize, SrdCastData> = HashMap::new();

    for ch in &cast_node.children {
        match &ch.tag {
            b"NODE" => node_recs = ch.split_records(),
            b"TRS2" => trs_recs.push((false, ch.split_records())),
            b"TRS3" => trs_recs.push((true, ch.split_records())),
            b"DATA" => {
                for item in &ch.children {
                    let cast_idx = item.u32_field(81) as usize;
                    if let Some(parsed) = parse_cast_data(item) {
                        data_map.insert(cast_idx, parsed);
                    }
                }
            }
            _ => {}
        }
    }

    let (is_3d, trs_list) = trs_recs.into_iter().next().unwrap_or((false, Vec::new()));

    let mut casts = Vec::with_capacity(node_recs.len());
    for (idx, nrec) in node_recs.iter().enumerate() {
        let name = rec_field(nrec, 3).and_then(VtbfValue::as_str).unwrap_or("").to_owned();
        let node_flags = rec_field(nrec, 48).and_then(VtbfValue::as_u32).unwrap_or(0);
        let first_child = rec_field(nrec, 60).and_then(VtbfValue::as_i32).unwrap_or(-1);
        let next_sibling = rec_field(nrec, 61).and_then(VtbfValue::as_i32).unwrap_or(-1);

        let mut transform = SrdTransform::default();
        if let Some(trec) = trs_list.get(idx) {
            if is_3d {
                if let Some(v) = rec_field(trec, 55).and_then(VtbfValue::as_vec3) {
                    transform.pos = v;
                }
                if let Some(VtbfValue::Vec3I32([rx, ry, rz])) = rec_field(trec, 56) {
                    transform.rot = [srd_angle_to_rad(*rx), srd_angle_to_rad(*ry), srd_angle_to_rad(*rz)];
                }
                if let Some(v) = rec_field(trec, 57).and_then(VtbfValue::as_vec3) {
                    transform.scale = v;
                }
            } else {
                if let Some([x, y]) = rec_field(trec, 52).and_then(VtbfValue::as_vec2) {
                    transform.pos = [x, y, 0.0];
                }
                if let Some(rz) = rec_field(trec, 53).and_then(VtbfValue::as_i32) {
                    transform.rot = [0.0, 0.0, srd_angle_to_rad(rz)];
                }
                if let Some([sx, sy]) = rec_field(trec, 54).and_then(VtbfValue::as_vec2) {
                    transform.scale = [sx, sy, 1.0];
                }
            }
            if let Some(vis) = rec_field(trec, 59).and_then(VtbfValue::as_bool) {
                transform.visible = vis;
            }
            if let Some(col) = rec_field(trec, 58).and_then(VtbfValue::as_rgba_f32) {
                transform.color = col;
            }
            if let Some(illum) = rec_field(trec, 51).and_then(VtbfValue::as_rgba_f32) {
                transform.illum = illum;
            }
        }

        let data = data_map.remove(&idx).unwrap_or(SrdCastData::Null);
        casts.push(SrdCast { name, node_flags, first_child, next_sibling, transform, data });
    }

    casts
}

fn collect_crop_refs(node: &VtbfNode, tag: [u8; 4]) -> Vec<SrdCropRef> {
    let mut out = Vec::new();
    for ch in &node.children {
        if ch.tag == tag {
            for f in &ch.fields {
                if f.tag == 74
                    && let VtbfValue::Vec2I16([tex_idx, crop_idx]) = f.value {
                        out.push(SrdCropRef { tex_idx, crop_idx });
                    }
            }
        }
    }
    out
}

fn collect_vertex_colors(node: &VtbfNode) -> [[f32; 4]; 4] {
    let mut cols = [[1.0; 4]; 4];
    let mut i = 0usize;
    for f in &node.fields {
        if f.tag == 68 && i < 4
            && let Some(rgba) = f.value.as_rgba_f32() {
                cols[i] = rgba;
                i += 1;
            }
    }
    cols
}

fn parse_text_node(node: &VtbfNode) -> SrdTextData {
    SrdTextData {
        font_id: node.u32_field(120),
        align: node.i32_field(121) as i16,
        default_text: node.str_field(122).to_owned(),
        scale: node.field(54).and_then(VtbfValue::as_vec2).unwrap_or([1.0, 1.0]),
    }
}

fn parse_cast_data(item: &VtbfNode) -> Option<SrdCastData> {
    match &item.tag {
        b"CIMG" => {
            let text = item.children.iter().find(|c| &c.tag == b"TEXT").map(parse_text_node);
            Some(SrdCastData::Image(SrdImageData {
                flags: item.u32_field(73),
                width: item.f32_field(64),
                height: item.f32_field(65),
                pivot: [item.f32_field(66), item.f32_field(67)],
                crop_idx0: item.i32_field(70),
                crop_idx1: item.i32_field(78),
                vertex_colors: collect_vertex_colors(item),
                crops0: collect_crop_refs(item, *b"CREF"),
                crops1: collect_crop_refs(item, *b"CRE1"),
                text,
            }))
        }
        b"CSLI" => {
            let h_count = item.u32_field(129).clamp(1, 3) as u8;
            let v_count = item.u32_field(130).clamp(1, 3) as u8;
            let crops = collect_crop_refs(item, *b"CREF");
            let mut cells = Vec::new();
            if let Some(slic) = item.children.iter().find(|c| &c.tag == b"SLIC") {
                // `SLIC` stores cells separated by `0xfe` markers (and ending with `0xfd`).
                let mut cur_flags = 0u32;
                let mut cur_w = 0.0f32;
                let mut cur_h = 0.0f32;
                let mut cur_crop = 0i32;
                let mut cur_col = [1.0f32; 4];
                let mut has_any = false;
                for f in &slic.fields {
                    if (f.tag == 0xfe || f.tag == 0xfd) && f.raw_type == 0 {
                        if has_any {
                            cells.push(SrdSliceCell {
                                flags: cur_flags,
                                fixed_width: cur_w,
                                fixed_height: cur_h,
                                crop_idx: cur_crop,
                                color: cur_col,
                            });
                            cur_flags = 0;
                            cur_w = 0.0;
                            cur_h = 0.0;
                            cur_crop = 0;
                            cur_col = [1.0; 4];
                            has_any = false;
                        }
                        continue;
                    }
                    has_any = true;
                    match f.tag {
                        131 => cur_flags = f.value.as_u32().unwrap_or(0),
                        64 => cur_w = f.value.as_f32().unwrap_or(0.0),
                        65 => cur_h = f.value.as_f32().unwrap_or(0.0),
                        70 => cur_crop = f.value.as_i32().unwrap_or(0),
                        58 => {
                            if let Some(c) = f.value.as_rgba_f32() {
                                cur_col = c;
                            }
                        }
                        _ => {}
                    }
                }
                if has_any {
                    cells.push(SrdSliceCell {
                        flags: cur_flags,
                        fixed_width: cur_w,
                        fixed_height: cur_h,
                        crop_idx: cur_crop,
                        color: cur_col,
                    });
                }
            }
            Some(SrdCastData::Slice(SrdSliceData {
                width: item.f32_field(64),
                height: item.f32_field(65),
                pivot: [item.f32_field(66), item.f32_field(67)],
                h_count,
                v_count,
                vertex_colors: collect_vertex_colors(item),
                crops,
                cells,
            }))
        }
        b"CRFD" => Some(SrdCastData::Reference(SrdRefData {
            scene_name: item.str_field(128).to_owned(),
            layer_name: item.str_field(129).to_owned(),
            anim_index: item.u32_field(130) as u16,
            anim_name: item.str_field(131).to_owned(),
            frame: item.f32_field(132),
        })),
        b"CNUM" => Some(SrdCastData::Number(SrdNumberData {
            width: item.f32_field(64),
            height: item.f32_field(65),
            pivot: [item.f32_field(66), item.f32_field(67)],
            num_flags: item.u32_field(128),
            align_flags: item.u32_field(120),
            default_int: item.u32_field(129),
            default_frac: item.f32_field(130),
            digit_w: item.f32_field(131),
            digit_h: item.f32_field(132),
            punct_w: item.f32_field(133),
            punct_h: item.f32_field(134),
            punct_spacing: item.f32_field(135),
            max_digits: item.u32_field(137).max(1) as u16,
            digit_spacing: item.f32_field(138),
            frac_digits: item.u32_field(139) as u16,
            comma_crop: item.i32_field(145) as i16,
            plus_crop: item.i32_field(146) as i16,
            minus_crop: item.i32_field(147) as i16,
            dot_crop: item.i32_field(148) as i16,
            crops: collect_crop_refs(item, *b"CREF"),
        })),
        b"TEXT" => Some(SrdCastData::Text(parse_text_node(item))),
        _ => None,
    }
}

fn parse_animation(node: &VtbfNode) -> SrdAnimation {
    let name = node.str_field(3).to_owned();
    let end_frame = node.u32_field(80);
    let mut motions = Vec::new();
    for ch in &node.children {
        if &ch.tag == b"MOT " {
            let cast_idx = ch.i32_field(81);
            let mut tracks = Vec::new();
            for trk in &ch.children {
                if &trk.tag == b"TRK " {
                    tracks.push(parse_track(trk));
                }
            }
            motions.push(SrdMotion { cast_idx, tracks });
        }
    }
    SrdAnimation { name, end_frame, motions }
}

fn parse_track(node: &VtbfNode) -> SrdTrack {
    let kind = SrdTrackKind::from_raw(node.u32_field(83) as u16);
    let flags = node.u32_field(84);
    let start_frame = node.u32_field(88);
    let end_frame = node.u32_field(89);
    let mut keys = Vec::new();

    let is_rot = matches!(kind, SrdTrackKind::RotX | SrdTrackKind::RotY | SrdTrackKind::RotZ);
    let slope_scale = if is_rot { std::f32::consts::PI / 180.0 } else { 1.0 };

    for ch in &node.children {
        if &ch.tag != b"KEY " {
            continue;
        }
        let mut cur: Option<SrdKey> = None;
        for f in &ch.fields {
            match f.tag {
                90 => {
                    if let Some(k) = cur.take() {
                        keys.push(k);
                    }
                    let frame = f
                        .value
                        .as_i32()
                        .map(|v| v as f32)
                        .or_else(|| f.value.as_f32())
                        .unwrap_or(0.0);
                    cur = Some(SrdKey {
                        frame,
                        value: SrdKeyValue::Float(0.0),
                        interp: SrdInterp::Linear,
                        in_slope: 0.0,
                        out_slope: 0.0,
                    });
                }
                91 => {
                    if let Some(k) = cur.as_mut() {
                        k.value = match f.value {
                            VtbfValue::Color(_) => SrdKeyValue::Color(f.value.as_rgba_f32().unwrap_or([1.0; 4])),
                            VtbfValue::F32(v) => SrdKeyValue::Float(v),
                            _ => {
                                if is_rot {
                                    SrdKeyValue::Float(srd_angle_to_rad(f.value.as_i32().unwrap_or(0)))
                                } else if matches!(
                                    kind,
                                    SrdTrackKind::Visible | SrdTrackKind::CropIdx0 | SrdTrackKind::CropIdx1
                                ) {
                                    SrdKeyValue::Int(f.value.as_i32().unwrap_or(0))
                                } else {
                                    SrdKeyValue::Float(f.value.as_f32().unwrap_or(0.0))
                                }
                            }
                        };
                    }
                }
                92 => {
                    if let Some(k) = cur.as_mut() {
                        k.interp = match f.value.as_u32().unwrap_or(1) {
                            0 => SrdInterp::Constant,
                            2 => SrdInterp::Hermite,
                            _ => SrdInterp::Linear,
                        };
                    }
                }
                93 => {
                    if let Some(k) = cur.as_mut() {
                        k.in_slope = f.value.as_f32().unwrap_or(0.0) * slope_scale;
                    }
                }
                94 => {
                    if let Some(k) = cur.as_mut() {
                        k.out_slope = f.value.as_f32().unwrap_or(0.0) * slope_scale;
                    }
                }
                _ => {}
            }
        }
        if let Some(k) = cur {
            keys.push(k);
        }
    }

    SrdTrack { kind, flags, start_frame, end_frame, keys }
}
