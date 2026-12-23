// SEGA TeaGFX / Stevia GPU-resident `.svo` 3D mesh shader (`DefaultShaderVS.cg` + `DefaultShaderPS.cg`).
//
// Static vertices & indices live permanently in VRAM (`SvoMesh`); per-frame CPU work is reduced to
// uploading compact camera, lighting, bone palette, and per-draw uniform structs.

struct SvoVertex {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv0: vec2<f32>,
    @location(4) uv1: vec2<f32>,
    @location(5) color: vec4<f32>,
    @location(6) blend_weights: vec4<f32>,
    @location(7) blend_indices: vec4<u32>,
}

struct SvoCameraGpu {
    view_proj0: vec4<f32>,
    view_proj1: vec4<f32>,
    view_proj2: vec4<f32>,
    view_proj3: vec4<f32>,
    view0: vec4<f32>,
    view1: vec4<f32>,
    view2: vec4<f32>,
    eye_pos: vec4<f32>,
}

struct SvoLightsGpu {
    ambient: vec4<f32>,
    hemi_dir: vec4<f32>,
    hemi_sky: vec4<f32>,
    hemi_ground: vec4<f32>,
    parallel_dir: array<vec4<f32>, 3>,
    parallel_color: array<vec4<f32>, 3>,
    point_pos_end: array<vec4<f32>, 3>,
    point_color_invspan: array<vec4<f32>, 3>,
    rim_color_bias: vec4<f32>,
    rim_power_enable: vec4<f32>,
    fog_color: vec4<f32>,
    fog_range: vec4<f32>,
    fog_height: vec4<f32>,
    counts: vec4<u32>,
    parallel_masks: vec4<u32>,
    point_masks: vec4<u32>,
}

struct SvoBoneGpu {
    r0: vec4<f32>,
    r1: vec4<f32>,
    r2: vec4<f32>,
}

struct SvoDrawParams {
    bounds: vec4<f32>,
    viewport: vec4<f32>,
    model0: vec4<f32>,
    model1: vec4<f32>,
    model2: vec4<f32>,
    model3: vec4<f32>,
    uv0_xform: vec4<f32>,
    uv1_xform: vec4<f32>,
    diffuse_color: vec4<f32>,
    specular_shininess: vec4<f32>,
    emissive_rim: vec4<f32>,
    mat_ambient_normal: vec4<f32>,
    fresnel: vec4<f32>,
    alpha_clip_fog: vec4<f32>,
    post_grade_tint: vec4<f32>,
    post_grade_adj: vec4<f32>,
    edge_alpha_sb: vec4<f32>,
    indices: vec4<u32>,
    flags: vec4<u32>,
    blend_info: vec4<u32>,
}

@group(0) @binding(0) var<storage, read> svo_cameras: array<SvoCameraGpu>;
@group(0) @binding(1) var<storage, read> svo_lights: array<SvoLightsGpu>;
@group(0) @binding(2) var<storage, read> svo_bones: array<SvoBoneGpu>;

@group(1) @binding(0) var<uniform> draw: SvoDrawParams;

@group(2) @binding(0) var t_base: texture_2d<f32>;
@group(2) @binding(1) var s_base: sampler;
@group(2) @binding(2) var t_multi0: texture_2d<f32>;
@group(2) @binding(3) var s_multi0: sampler;
@group(2) @binding(4) var t_normal: texture_2d<f32>;
@group(2) @binding(5) var s_normal: sampler;
@group(2) @binding(6) var t_spec: texture_2d<f32>;
@group(2) @binding(7) var s_spec: sampler;
@group(2) @binding(8) var t_env: texture_2d<f32>;
@group(2) @binding(9) var s_env: sampler;
@group(2) @binding(10) var t_incand: texture_2d<f32>;
@group(2) @binding(11) var s_incand: sampler;

const FLAG_USE_VERTEX_COLOR: u32 = 1u << 0u;
const FLAG_IS_SKINNED: u32 = 1u << 1u;
const FLAG_USE_VERTEX_ALPHA: u32 = 1u << 2u;
const FLAG_HAS_TEX_BASE: u32 = 1u << 3u;
const FLAG_HAS_TEX_MULTI0: u32 = 1u << 4u;
const FLAG_HAS_TEX_NORMAL: u32 = 1u << 5u;
const FLAG_NORMAL_DXT5NM: u32 = 1u << 6u;
const FLAG_HAS_TEX_SPECULAR: u32 = 1u << 7u;
const FLAG_HAS_TEX_ENV: u32 = 1u << 8u;
const FLAG_HAS_TEX_INCAND: u32 = 1u << 9u;
const FLAG_USE_FRESNEL: u32 = 1u << 10u;
const FLAG_OPAQUE_ALPHA_ONE: u32 = 1u << 11u;
const FLAG_HAS_POST_GRADE: u32 = 1u << 12u;
const FLAG_USE_EDGE_ALPHA: u32 = 1u << 13u;
const FLAG_USE_RIM_LIGHT: u32 = 1u << 14u;
const SPEC_MAP_TYPE_SHIFT: u32 = 15u;

struct SvoVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) world_tangent: vec4<f32>,
    @location(3) uv0: vec2<f32>,
    @location(4) uv1: vec2<f32>,
    @location(5) color: vec4<f32>,
}

fn mul_row4(r0: vec4<f32>, r1: vec4<f32>, r2: vec4<f32>, r3: vec4<f32>, v: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(dot(r0, v), dot(r1, v), dot(r2, v), dot(r3, v));
}

fn mul_normal_cofactor(r0: vec3<f32>, r1: vec3<f32>, r2: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let c0 = cross(r1, r2);
    let c1 = cross(r2, r0);
    let c2 = cross(r0, r1);
    return vec3<f32>(dot(c0, n), dot(c1, n), dot(c2, n));
}

@vertex
fn vs_svo(v: SvoVertex) -> SvoVarying {
    var local_pos = v.pos;
    var local_nrm = v.normal;
    var local_tan = v.tangent.xyz;

    let flags = draw.flags.x;
    let bone_count = draw.indices.w;
    if (flags & FLAG_IS_SKINNED) != 0u && bone_count > 0u {
        let base_bone = draw.indices.z;
        var sp = vec3<f32>(0.0);
        var sn = vec3<f32>(0.0);
        var st = vec3<f32>(0.0);
        var wsum = 0.0;

        let w = v.blend_weights;
        let bi = v.blend_indices;
        if w.x > 1e-4 && bi.x < bone_count {
            let b = svo_bones[base_bone + bi.x];
            let p4 = vec4<f32>(v.pos, 1.0);
            sp += vec3<f32>(dot(b.r0, p4), dot(b.r1, p4), dot(b.r2, p4)) * w.x;
            sn += vec3<f32>(dot(b.r0.xyz, v.normal), dot(b.r1.xyz, v.normal), dot(b.r2.xyz, v.normal)) * w.x;
            st += vec3<f32>(dot(b.r0.xyz, v.tangent.xyz), dot(b.r1.xyz, v.tangent.xyz), dot(b.r2.xyz, v.tangent.xyz)) * w.x;
            wsum += w.x;
        }
        if w.y > 1e-4 && bi.y < bone_count {
            let b = svo_bones[base_bone + bi.y];
            let p4 = vec4<f32>(v.pos, 1.0);
            sp += vec3<f32>(dot(b.r0, p4), dot(b.r1, p4), dot(b.r2, p4)) * w.y;
            sn += vec3<f32>(dot(b.r0.xyz, v.normal), dot(b.r1.xyz, v.normal), dot(b.r2.xyz, v.normal)) * w.y;
            st += vec3<f32>(dot(b.r0.xyz, v.tangent.xyz), dot(b.r1.xyz, v.tangent.xyz), dot(b.r2.xyz, v.tangent.xyz)) * w.y;
            wsum += w.y;
        }
        if w.z > 1e-4 && bi.z < bone_count {
            let b = svo_bones[base_bone + bi.z];
            let p4 = vec4<f32>(v.pos, 1.0);
            sp += vec3<f32>(dot(b.r0, p4), dot(b.r1, p4), dot(b.r2, p4)) * w.z;
            sn += vec3<f32>(dot(b.r0.xyz, v.normal), dot(b.r1.xyz, v.normal), dot(b.r2.xyz, v.normal)) * w.z;
            st += vec3<f32>(dot(b.r0.xyz, v.tangent.xyz), dot(b.r1.xyz, v.tangent.xyz), dot(b.r2.xyz, v.tangent.xyz)) * w.z;
            wsum += w.z;
        }
        if w.w > 1e-4 && bi.w < bone_count {
            let b = svo_bones[base_bone + bi.w];
            let p4 = vec4<f32>(v.pos, 1.0);
            sp += vec3<f32>(dot(b.r0, p4), dot(b.r1, p4), dot(b.r2, p4)) * w.w;
            sn += vec3<f32>(dot(b.r0.xyz, v.normal), dot(b.r1.xyz, v.normal), dot(b.r2.xyz, v.normal)) * w.w;
            st += vec3<f32>(dot(b.r0.xyz, v.tangent.xyz), dot(b.r1.xyz, v.tangent.xyz), dot(b.r2.xyz, v.tangent.xyz)) * w.w;
            wsum += w.w;
        }
        if wsum > 1e-4 {
            let inv = 1.0 / wsum;
            local_pos = sp * inv;
            local_nrm = sn * inv;
            local_tan = st * inv;
        }
    }

    let wp4 = mul_row4(draw.model0, draw.model1, draw.model2, draw.model3, vec4<f32>(local_pos, 1.0));
    let world_pos = wp4.xyz;

    // Cofactor normal transform handles non-uniform and mirrored (negative determinant) scales.
    var wn = mul_normal_cofactor(draw.model0.xyz, draw.model1.xyz, draw.model2.xyz, local_nrm);
    let det = dot(draw.model0.xyz, cross(draw.model1.xyz, draw.model2.xyz));
    if det < 0.0 {
        wn = -wn;
    }
    let wn_len = length(wn);
    if wn_len > 1e-6 {
        wn = wn / wn_len;
    } else {
        wn = vec3<f32>(0.0, 1.0, 0.0);
    }

    var wt = vec3<f32>(
        dot(draw.model0.xyz, local_tan),
        dot(draw.model1.xyz, local_tan),
        dot(draw.model2.xyz, local_tan),
    );
    let wt_len = length(wt);
    if wt_len > 1e-6 {
        wt = wt / wt_len;
    }
    let tan_w = select(v.tangent.w, -v.tangent.w, det < 0.0);

    let cam = svo_cameras[draw.indices.x];
    let p = mul_row4(cam.view_proj0, cam.view_proj1, cam.view_proj2, cam.view_proj3, vec4<f32>(world_pos, 1.0));

    let sx = 2.0 * draw.bounds.z / draw.viewport.x;
    let ox = 2.0 * draw.bounds.x / draw.viewport.x - 1.0;
    let sy = 2.0 * draw.bounds.w / draw.viewport.y;
    let oy = 1.0 - 2.0 * draw.bounds.y / draw.viewport.y;

    let depth_test = draw.blend_info.x != 0u;
    var z = 0.0;
    if depth_test {
        // Projective-linear Reverse-Z matching `mesh.wgsl` (`-w -> 0.999w`, `+w -> 0.001w`),
        // keeping `z` strictly linear in `(p.z, p.w)` so GPU near/far clipping is exact.
        z = 0.5 * p.w - 0.499 * p.z;
    }

    var vc = vec4<f32>(1.0);
    if (flags & FLAG_USE_VERTEX_COLOR) != 0u {
        vc = v.color;
    } else if (flags & FLAG_USE_VERTEX_ALPHA) != 0u {
        vc = vec4<f32>(1.0, 1.0, 1.0, v.color.a);
    }

    var out: SvoVarying;
    out.position = vec4<f32>(
        p.x * 0.5 * sx + p.w * (0.5 * sx + ox),
        p.y * 0.5 * sy + p.w * (oy - 0.5 * sy),
        z,
        p.w,
    );
    out.world_pos = world_pos;
    out.world_normal = wn;
    out.world_tangent = vec4<f32>(wt, tan_w);
    out.uv0 = v.uv0 * draw.uv0_xform.xy + draw.uv0_xform.zw;
    out.uv1 = v.uv1 * draw.uv1_xform.xy + draw.uv1_xform.zw;
    out.color = vc;
    return out;
}

// Exact SEGA TeaGFX `DefaultPSFuncTex.h` `getAlpha`.
fn teagfx_get_alpha(factor: u32, dst: vec4<f32>, src: vec4<f32>) -> vec3<f32> {
    switch factor {
        case 0u: { return vec3<f32>(0.0); }
        case 1u: { return vec3<f32>(1.0); }
        case 2u: { return vec3<f32>(src.a); }
        case 3u: { return vec3<f32>(1.0 - src.a); }
        case 4u: { return vec3<f32>(dst.a); }
        case 5u: { return vec3<f32>(1.0 - dst.a); }
        default: { return vec3<f32>(1.0); }
    }
}

// Exact SEGA TeaGFX `DefaultPSFuncTex.h` `getBaseMap` + `combineTexture`.
fn teagfx_combine_multi(dst: vec4<f32>, src: vec4<f32>, packed: u32) -> vec4<f32> {
    let fn_id = packed & 0xffu;
    let src_fac = (packed >> 8u) & 0xffu;
    let dst_fac = (packed >> 16u) & 0xffu;
    let sa = teagfx_get_alpha(src_fac, dst, src);
    let da = teagfx_get_alpha(dst_fac, dst, src);
    let s = src.rgb * sa;
    let d = dst.rgb * da;
    switch fn_id {
        case 1u: {
            return vec4<f32>(max(d - s, vec3<f32>(0.0)), dst.a);
        }
        case 2u: {
            // Multiply combines RGB and modulates alpha (matches `ntt_airlad*.svo` `tsLayerBlendFunction = 2`).
            return vec4<f32>(src.rgb * dst.rgb, src.a * dst.a);
        }
        default: {
            return vec4<f32>(s + d, dst.a);
        }
    }
}

fn light_mask_matches(light_mask: u32, node_mask: u32) -> bool {
    return light_mask == 0u || node_mask == 0u || (light_mask & node_mask) != 0u;
}

fn eval_diffuse_term(ndl: f32, model: u32) -> f32 {
    switch model {
        case 3u: {
            // TeaGFX Half-Lambert: `(N·L * 0.5 + 0.5)^2`
            let hl = ndl * 0.5 + 0.5;
            return hl * hl;
        }
        case 4u: {
            // TeaGFX Two-Sided: `N·L < 0 ? -N·L * 0.25 : N·L * 0.75`
            return select(ndl * 0.75, -ndl * 0.25, ndl < 0.0);
        }
        default: {
            return max(ndl, 0.0);
        }
    }
}

fn eval_fog_factor(lights: SvoLightsGpu, world_pos: vec3<f32>, eye_pos: vec3<f32>, node_mask: u32) -> f32 {
    let mode = lights.counts.z;
    if mode == 0u || !light_mask_matches(lights.point_masks.w, node_mask) {
        return 0.0;
    }
    let dist = length(world_pos - eye_pos);
    let end_d = lights.fog_range.x;
    let inv_span = lights.fog_range.y;
    let min_a = clamp(lights.fog_range.z, 0.0, 1.0);
    let max_a = clamp(lights.fog_range.w, min_a, 1.0);
    let min_vis = 1.0 - max_a;
    let max_vis = 1.0 - min_a;
    if mode == 1u {
        // Mode 1: standard linear fog (`DefaultCommonFunc.h:106-108`)
        let vis = clamp((end_d - dist) * inv_span, 0.0, 1.0);
        return clamp(1.0 - vis, min_a, max_a);
    }
    // Mode 2 (Dreamcast fog) & Mode 3 (Height fog): `DefaultCommonFunc.h:111-122`
    var vis = clamp((end_d - dist) * inv_span + min_vis, min_vis, max_vis);
    if mode == 3u {
        let h_start = lights.fog_height.x;
        let h_end = lights.fog_height.y;
        let h_dist_end = lights.fog_height.z;
        let h_dist_inv = lights.fog_height.w;
        let h_vis = clamp((h_dist_end - dist) * h_dist_inv, 0.0, 1.0);
        vis = clamp(vis - (1.0 - h_vis) * smoothstep(h_start, h_end, world_pos.y), 0.0, 1.0);
    }
    return clamp(1.0 - vis, 0.0, 1.0);
}

// Exact SEGA TeaGFX `DefaultPEColor2.cg` (`FilterColor2@sea` `0x69ae50`):
//   shaderParam0 = (tint.rgb, saturation)
//   shaderParam1 = (brightness - 0.5, contrast, gamma, power)
fn eval_pe_color2(rgb_in: vec3<f32>) -> vec3<f32> {
    let p0 = draw.post_grade_tint;
    let p1 = draw.post_grade_adj;
    var rgb = max(rgb_in, vec3<f32>(0.0));
    rgb = pow(rgb + vec3<f32>(1.0), vec3<f32>(p1.w)) - vec3<f32>(1.0);
    rgb = pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(p1.z)) + vec3<f32>(p1.x);
    rgb = max(vec3<f32>(0.0), rgb * p1.y + vec3<f32>(0.5));
    let mono = dot(rgb, vec3<f32>(0.299, 0.587, 0.114)) * p0.rgb;
    return mix(mono, rgb, p0.w);
}

fn apply_post_grade(rgb_in: vec3<f32>, is_additive: bool) -> vec3<f32> {
    var rgb: vec3<f32>;
    if is_additive {
        // Preserve zero on black edges of additive cards when brightness > 0 or contrast < 1.
        rgb = max(eval_pe_color2(rgb_in) - eval_pe_color2(vec3<f32>(0.0)), vec3<f32>(0.0));
    } else {
        rgb = eval_pe_color2(rgb_in);
    }
    let bloom_lift = bitcast<f32>(draw.blend_info.w);
    if bloom_lift > 1e-3 {
        let luma = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
        if luma > 0.65 {
            rgb += vec3<f32>((luma - 0.65) * bloom_lift);
        }
    }
    return clamp(rgb, vec3<f32>(0.0), vec3<f32>(2.5));
}

fn eval_svo_shade(
    in: SvoVarying,
    base: vec4<f32>,
    s_nrm: vec4<f32>,
    s_spc: vec4<f32>,
    s_inc: vec4<f32>,
    dp1: vec3<f32>,
    dp2: vec3<f32>,
    duv1: vec2<f32>,
    duv2: vec2<f32>,
    initial_alpha: f32,
) -> vec4<f32> {
    let flags = draw.flags.x;
    var out_alpha = initial_alpha;

    let cam = svo_cameras[draw.indices.x];
    let lights = svo_lights[draw.indices.y];
    let to_eye = cam.eye_pos.xyz - in.world_pos;
    let eye_len = max(length(to_eye), 1e-5);
    let V = to_eye / eye_len;

    // World-space normal (with per-pixel TeaGFX TBN normal mapping when present).
    var N = normalize(in.world_normal);
    if (flags & FLAG_HAS_TEX_NORMAL) != 0u {
        var tn: vec3<f32>;
        if (flags & FLAG_NORMAL_DXT5NM) != 0u {
            let xy = s_nrm.ag * 2.0 - vec2<f32>(1.0);
            let z = sqrt(max(1.0 - dot(xy, xy), 0.0));
            tn = vec3<f32>(xy, z);
        } else {
            tn = s_nrm.rgb * 2.0 - vec3<f32>(1.0);
        }
        let nscale = draw.mat_ambient_normal.w;
        tn = normalize(vec3<f32>(tn.xy * nscale, max(tn.z, 0.05)));

        var T: vec3<f32>;
        var B: vec3<f32>;
        if abs(in.world_tangent.w) > 0.5 && dot(in.world_tangent.xyz, in.world_tangent.xyz) > 1e-4 {
            T = normalize(in.world_tangent.xyz - N * dot(N, in.world_tangent.xyz));
            B = cross(T, N) * in.world_tangent.w;
        } else {
            let dp2perp = cross(dp2, N);
            let dp1perp = cross(N, dp1);
            let t_raw = dp2perp * duv1.x + dp1perp * duv2.x;
            let b_raw = dp2perp * duv1.y + dp1perp * duv2.y;
            let invmax = inverseSqrt(max(dot(t_raw, t_raw), dot(b_raw, b_raw)) + 1e-8);
            T = t_raw * invmax;
            B = b_raw * invmax;
        }
        N = normalize(T * tn.x + B * tn.y + N * tn.z);
    }

    let ndv = clamp(dot(N, V), 0.0, 1.0);
    var fn_val = 1.0;
    if (flags & FLAG_USE_FRESNEL) != 0u {
        fn_val = clamp(pow(1.0 - ndv, max(draw.fresnel.z, 0.01)) * draw.fresnel.x + draw.fresnel.y, 0.0, 1.0);
    }

    let lighting_model = draw.flags.y;
    let node_mask = draw.flags.w;
    let base_albedo = base.rgb * in.color.rgb * draw.diffuse_color.rgb;
    var lit_rgb: vec3<f32>;

    // Exact SEGA TeaGFX `DefaultPSFuncTex.h:291-325` `getSpecularMask`:
    //   type 0: specMask = specTex.rgb * specularBase.rgb; envMask = luma(specMask);
    //   type 1: shininess = specTex.a * 256.0;
    //   type 2: envMask = specTex.a;
    //   type 3: specMask = specTex.rgb * mix(1.0, specularBase.rgb, specTex.a);
    let spec_type = (flags >> SPEC_MAP_TYPE_SHIFT) & 3u;
    var spec_mask_rgb = draw.specular_shininess.rgb;
    var shininess = max(draw.specular_shininess.w, 1.0);
    var env_mask = dot(spec_mask_rgb, vec3<f32>(0.299, 0.587, 0.114));
    if (flags & FLAG_HAS_TEX_SPECULAR) != 0u {
        spec_mask_rgb = s_spc.rgb * draw.specular_shininess.rgb;
        env_mask = dot(spec_mask_rgb, vec3<f32>(0.299, 0.587, 0.114));
        if spec_type == 1u {
            shininess = max(s_spc.a * 256.0, 1.0);
        } else if spec_type == 2u {
            env_mask = s_spc.a;
        } else if spec_type == 3u {
            spec_mask_rgb = s_spc.rgb * mix(vec3<f32>(1.0), draw.specular_shininess.rgb, s_spc.a);
            env_mask = dot(spec_mask_rgb, vec3<f32>(0.299, 0.587, 0.114));
        }
    } else if env_mask <= 1e-4 {
        env_mask = 1.0;
    }

    if lighting_model == 0u {
        lit_rgb = base_albedo;
    } else {
        var diff_acc = lights.ambient.rgb + draw.mat_ambient_normal.rgb;
        if draw.blend_info.y == 0u
            && lights.hemi_dir.w > 0.5
            && light_mask_matches(lights.counts.w, node_mask)
        {
            let t = clamp(dot(N, lights.hemi_dir.xyz) * 0.5 + 0.5, 0.0, 1.0);
            diff_acc += mix(lights.hemi_ground.rgb, lights.hemi_sky.rgb, t);
        }

        let do_spec = lighting_model >= 2u;
        var spec_acc = vec3<f32>(0.0);

        let p_count = min(lights.counts.x, 3u);
        for (var i = 0u; i < p_count; i++) {
            var lmask = 0u;
            if i == 0u { lmask = lights.parallel_masks.x; }
            else if i == 1u { lmask = lights.parallel_masks.y; }
            else { lmask = lights.parallel_masks.z; }
            if !light_mask_matches(lmask, node_mask) {
                continue;
            }
            let L = lights.parallel_dir[i].xyz;
            let lc = lights.parallel_color[i].rgb;
            let ndl = dot(N, L);
            diff_acc += lc * eval_diffuse_term(ndl, lighting_model);
            if do_spec && ndl > 0.0 {
                let H = normalize(L + V);
                let sp = pow(max(dot(N, H), 0.0), shininess);
                spec_acc += lc * sp;
            }
        }

        let pt_count = min(lights.counts.y, 3u);
        for (var i = 0u; i < pt_count; i++) {
            var lmask = 0u;
            if i == 0u { lmask = lights.point_masks.x; }
            else if i == 1u { lmask = lights.point_masks.y; }
            else { lmask = lights.point_masks.z; }
            if !light_mask_matches(lmask, node_mask) {
                continue;
            }
            let to_l = lights.point_pos_end[i].xyz - in.world_pos;
            let dist = max(length(to_l), 1e-5);
            let attn = clamp((lights.point_pos_end[i].w - dist) * lights.point_color_invspan[i].w, 0.0, 1.0);
            if attn <= 0.0 {
                continue;
            }
            let L = to_l / dist;
            let lc = lights.point_color_invspan[i].rgb * attn;
            let ndl = dot(N, L);
            diff_acc += lc * eval_diffuse_term(ndl, lighting_model);
            if do_spec && ndl > 0.0 {
                let H = normalize(L + V);
                let sp = pow(max(dot(N, H), 0.0), shininess);
                spec_acc += lc * sp;
            }
        }

        lit_rgb = base_albedo * diff_acc + spec_acc * spec_mask_rgb * fn_val;

        if (flags & FLAG_USE_RIM_LIGHT) != 0u && lights.rim_power_enable.y > 0.5 && light_mask_matches(lights.parallel_masks.w, node_mask) {
            let rim = pow(clamp(1.0 - abs(dot(N, V)), 0.0, 1.0), max(lights.rim_power_enable.x, 0.5));
            lit_rgb += lights.rim_color_bias.rgb * (lights.rim_color_bias.w * draw.emissive_rim.w * rim);
        }
    }

    // Sphere environment map (`DefaultPSFunc.h`).
    if (flags & FLAG_HAS_TEX_ENV) != 0u {
        let view_n = vec3<f32>(
            dot(cam.view0.xyz, N),
            dot(cam.view1.xyz, N),
            dot(cam.view2.xyz, N),
        );
        let env_uv = vec2<f32>(view_n.x * 0.5 + 0.5, 0.5 - view_n.y * 0.5);
        let s_env_col = textureSampleLevel(t_env, s_env, env_uv, 0.0);
        lit_rgb += s_env_col.rgb * (draw.fresnel.w * env_mask * fn_val);
    }

    // Incandescence (`DefaultPSFuncTex.h` `getIncandescence`: `inc + incandescenceBase`).
    if (flags & FLAG_HAS_TEX_INCAND) != 0u {
        lit_rgb += s_inc.rgb + draw.emissive_rim.rgb;
    } else {
        lit_rgb += draw.emissive_rim.rgb;
    }

    // Exact SEGA TeaGFX `DSF_EDGEALPHA` (`DefaultPSFunc.h`):
    // `edge = pow(1.0 - abs(dot(V, N)), power) * scale + bias; color.a = saturate(color.a - edge);`
    if (flags & FLAG_USE_EDGE_ALPHA) != 0u {
        let ea = pow(1.0 - abs(dot(V, N)), max(draw.edge_alpha_sb.w, 0.01)) * draw.edge_alpha_sb.x + draw.edge_alpha_sb.y;
        out_alpha = clamp(out_alpha - ea, 0.0, 1.0);
    }

    let is_additive = draw.blend_info.y != 0u;
    let is_multiply = draw.blend_info.z != 0u;

    if draw.alpha_clip_fog.w > 0.5 {
        let fog = eval_fog_factor(lights, in.world_pos, cam.eye_pos.xyz, node_mask);
        if fog > 1e-4 {
            var fog_col = lights.fog_color.rgb;
            if is_additive {
                fog_col = vec3<f32>(0.0);
            } else if is_multiply {
                fog_col = vec3<f32>(1.0);
            }
            lit_rgb = mix(lit_rgb, fog_col, fog);
        }
    }

    // Post-effect `FilterColor2` (`DefaultPEColor2.cg`) runs after scene fog in TeaGFX.
    if (flags & FLAG_HAS_POST_GRADE) != 0u && !is_multiply {
        lit_rgb = apply_post_grade(lit_rgb, is_additive);
    }

    if (flags & FLAG_OPAQUE_ALPHA_ONE) != 0u {
        out_alpha = 1.0;
    }

    lit_rgb = clamp(lit_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    out_alpha = clamp(out_alpha, 0.0, 1.0);

    if is_multiply {
        lit_rgb = mix(vec3<f32>(1.0), lit_rgb, out_alpha);
        out_alpha = 1.0;
    }

    return vec4<f32>(lit_rgb, out_alpha);
}

// Early-Z-preserving fragment entry point (no `discard` anywhere) for opaque/translucent draws
// without alpha-test or Z-slab clip. Uniform flag checks skip all unused texture fetches.
@fragment
fn fs_svo_nodiscard(in: SvoVarying) -> @location(0) vec4<f32> {
    let flags = draw.flags.x;
    var base = vec4<f32>(1.0);
    if (flags & FLAG_HAS_TEX_BASE) != 0u {
        base = textureSample(t_base, s_base, in.uv0);
    }
    if (flags & FLAG_HAS_TEX_MULTI0) != 0u {
        let s_tex1 = textureSample(t_multi0, s_multi0, in.uv1);
        base = teagfx_combine_multi(base, s_tex1, draw.flags.z);
    }
    var s_nrm = vec4<f32>(0.5, 0.5, 1.0, 1.0);
    var dp1 = vec3<f32>(0.0);
    var dp2 = vec3<f32>(0.0);
    var duv1 = vec2<f32>(0.0);
    var duv2 = vec2<f32>(0.0);
    if (flags & FLAG_HAS_TEX_NORMAL) != 0u {
        s_nrm = textureSample(t_normal, s_normal, in.uv0);
        dp1 = dpdx(in.world_pos);
        dp2 = dpdy(in.world_pos);
        duv1 = dpdx(in.uv0);
        duv2 = dpdy(in.uv0);
    }
    var s_spc = vec4<f32>(1.0);
    if (flags & FLAG_HAS_TEX_SPECULAR) != 0u {
        s_spc = textureSample(t_spec, s_spec, in.uv0);
    }
    var s_inc = vec4<f32>(0.0);
    if (flags & FLAG_HAS_TEX_INCAND) != 0u {
        s_inc = textureSample(t_incand, s_incand, in.uv0);
    }
    let out_alpha = clamp(base.a * in.color.a * draw.diffuse_color.a, 0.0, 2.0);
    return eval_svo_shade(in, base, s_nrm, s_spc, s_inc, dp1, dp2, duv1, duv2, out_alpha);
}

// Clipping fragment entry point used only when alpha-test or FieldMask Z-slab clip is active.
@fragment
fn fs_svo_discard(in: SvoVarying) -> @location(0) vec4<f32> {
    let flags = draw.flags.x;
    var base = vec4<f32>(1.0);
    if (flags & FLAG_HAS_TEX_BASE) != 0u {
        base = textureSample(t_base, s_base, in.uv0);
    }
    if (flags & FLAG_HAS_TEX_MULTI0) != 0u {
        let s_tex1 = textureSample(t_multi0, s_multi0, in.uv1);
        base = teagfx_combine_multi(base, s_tex1, draw.flags.z);
    }
    var s_nrm = vec4<f32>(0.5, 0.5, 1.0, 1.0);
    var dp1 = vec3<f32>(0.0);
    var dp2 = vec3<f32>(0.0);
    var duv1 = vec2<f32>(0.0);
    var duv2 = vec2<f32>(0.0);
    if (flags & FLAG_HAS_TEX_NORMAL) != 0u {
        s_nrm = textureSample(t_normal, s_normal, in.uv0);
        dp1 = dpdx(in.world_pos);
        dp2 = dpdy(in.world_pos);
        duv1 = dpdx(in.uv0);
        duv2 = dpdy(in.uv0);
    }
    var s_spc = vec4<f32>(1.0);
    if (flags & FLAG_HAS_TEX_SPECULAR) != 0u {
        s_spc = textureSample(t_spec, s_spec, in.uv0);
    }
    var s_inc = vec4<f32>(0.0);
    if (flags & FLAG_HAS_TEX_INCAND) != 0u {
        s_inc = textureSample(t_incand, s_incand, in.uv0);
    }

    if draw.alpha_clip_fog.z > 0.5
        && (in.world_pos.z < draw.alpha_clip_fog.y || in.world_pos.z > draw.edge_alpha_sb.z)
    {
        discard;
    }

    let out_alpha = clamp(base.a * in.color.a * draw.diffuse_color.a, 0.0, 2.0);
    let alpha_ref = draw.alpha_clip_fog.x;
    if alpha_ref >= 0.0 && out_alpha < alpha_ref {
        discard;
    }

    return eval_svo_shade(in, base, s_nrm, s_spc, s_inc, dp1, dp2, duv1, duv2, out_alpha);
}
