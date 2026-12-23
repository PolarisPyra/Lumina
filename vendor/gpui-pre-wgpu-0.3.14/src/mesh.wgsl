// Retained-mesh shader (margrete patch, see vendor/README.md). Compiled as its own module for
// every backend, including WebGL2: vertices come from a vertex buffer, not a storage buffer.
// Bind group 0 (globals) is shared with the other pipelines but unused here. The pipeline's
// viewport pins depth to the batch's draw order, so `z` is always 0.
//
// Reproduces the umiguri software rasterizer's sampling rules: one mip level picked from the
// larger axis footprint, nearest or bilinear inside that level, vertex-color modulation clamped
// to 2.5 (rgb) / 2.0 (alpha), and analytic AA for field lines and horizontal lines. Blending happens on the stored (gamma-space) surface values.

struct MeshVertex {
    @location(0) pos: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) aa: vec4<f32>,
    @location(4) extra: vec4<f32>,
}

struct MeshParams {
    // Mesh bounds in device pixels: origin xy, size zw.
    bounds: vec4<f32>,
    // Surface size in xy.
    viewport: vec4<f32>,
    // Texture base size xy, max mip level z.
    tex: vec4<f32>,
    // Second texture base size xy, max mip level z (for SHADE_TEXTURED_DUAL_MULTIPLY).
    tex1: vec4<f32>,
    // x: shade, y: cover flag, z: 3D depth-test flag.
    mode: vec4<u32>,
}

@group(1) @binding(0) var<uniform> params: MeshParams;
@group(2) @binding(0) var t_mesh: texture_2d<f32>;
@group(2) @binding(1) var s_mesh: sampler;
@group(3) @binding(0) var t_mesh1: texture_2d<f32>;
@group(3) @binding(1) var s_mesh1: sampler;

const SHADE_SOLID: u32 = 0u;
const SHADE_TEXTURED: u32 = 1u;
const SHADE_TEXTURED_LINEAR: u32 = 2u;
const SHADE_FIELD_LINE: u32 = 3u;
const SHADE_HLINE: u32 = 4u;
const SHADE_TEXTURED_DUAL_MULTIPLY: u32 = 5u;
const SHADE_TEXTURED_DUAL_LUMA_MASK: u32 = 6u;
const SHADE_TEXTURED_DUAL_TINT_LUMA_MASK: u32 = 7u;

struct MeshVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) aa: vec4<f32>,
    @location(3) @interpolate(flat) extra: vec4<f32>,
    @location(4) fog: f32,
    @location(5) uv1: vec2<f32>,
}

@vertex
fn vs_mesh(v: MeshVertex) -> MeshVarying {
    let p = v.pos;
    // Clip space of the mesh maps onto `bounds`; rewrite it into surface clip space while keeping
    // `w`, so attribute interpolation stays perspective-correct.
    let sx = 2.0 * params.bounds.z / params.viewport.x;
    let ox = 2.0 * params.bounds.x / params.viewport.x - 1.0;
    let sy = 2.0 * params.bounds.w / params.viewport.y;
    let oy = 1.0 - 2.0 * params.bounds.y / params.viewport.y;
    var z = 0.0;
    if params.mode.z != 0u {
        z = clamp(0.5 * p.w - 0.499 * p.z, 0.001 * p.w, 0.999 * p.w);
    }
    var pos = vec4<f32>(
        p.x * 0.5 * sx + p.w * (0.5 * sx + ox),
        p.y * 0.5 * sy + p.w * (oy - 0.5 * sy),
        z,
        p.w,
    );
    if params.mode.x == SHADE_FIELD_LINE || params.mode.x == SHADE_HLINE {
        // `v.uv.xy` holds a device-pixel expansion so AA quads keep full coverage under scaling.
        pos.x += v.uv.x * (2.0 / params.viewport.x) * p.w;
        pos.y -= v.uv.y * (2.0 / params.viewport.y) * p.w;
    }
    var out: MeshVarying;
    out.position = pos;
    out.uv = v.uv.xy;
    out.color = v.color;
    out.aa = v.aa;
    out.extra = v.extra;
    out.fog = v.uv.z;
    out.uv1 = v.extra.zw;
    return out;
}

fn overlap(px: f32, lo: f32, hi: f32) -> f32 {
    return clamp(min(px + 1.0, hi) - max(px, lo), 0.0, 1.0);
}

fn shade_field_line(in: MeshVarying, local: vec2<f32>) -> vec4<f32> {
    let w = params.bounds.z;
    let h = params.bounds.w;
    let px = floor(local.x);
    let py = floor(local.y);
    let y_far = in.aa.x * h;
    let dy = in.aa.y * h;
    let y_lo = min(y_far, y_far + dy);
    let y_hi = max(y_far, y_far + dy);
    if py < floor(y_lo) || py > ceil(y_hi) {
        return vec4<f32>(0.0);
    }
    let t = clamp((py + 0.5 - y_far) / dy, 0.0, 1.0);
    let xl = mix(in.aa.z, in.extra.x, t) * w;
    let xr = mix(in.aa.w, in.extra.y, t) * w;
    let left = min(xl, xr);
    let right = max(xl, xr);
    let w_px = max(right - left, 0.0);
    let iw = mix(in.extra.z, in.extra.w, t);
    var v = t;
    if iw > 1e-7 {
        v = clamp(in.extra.w * t / iw, 0.0, 1.0);
    }
    var u = 0.5;
    var cov = 0.0;
    if w_px >= 1.5 {
        cov = overlap(px, left, right);
        u = clamp((px + 0.5 - left) / w_px, 0.0, 1.0);
    } else {
        let xc = 0.5 * (left + right);
        let r = max(0.5 * w_px, 0.65);
        let scale = clamp(w_px / (2.0 * r), 0.22, 1.0);
        cov = overlap(px, xc - r, xc + r) * scale;
    }
    let s = textureSampleLevel(t_mesh, s_mesh, vec2<f32>(u, v), 0.0);
    return vec4<f32>(s.rgb, s.a * cov);
}

fn shade_hline(in: MeshVarying, local: vec2<f32>) -> vec4<f32> {
    let w = params.bounds.z;
    let h = params.bounds.w;
    let px = floor(local.x);
    let py = floor(local.y);
    let sy = in.aa.x * h;
    let x_left = in.aa.y * w;
    let x_right = in.aa.z * w;
    let wy = max(0.0, 1.0 - abs(py + 0.5 - sy));
    if wy <= 0.004 {
        return vec4<f32>(0.0);
    }
    let cov = overlap(px, x_left, x_right) * wy;
    if cov <= 0.004 {
        return vec4<f32>(0.0);
    }
    let span = max(x_right - x_left, 1.0);
    let center = 0.5 * (x_left + x_right);
    let t = clamp(1.0 - abs(px + 0.5 - center) * 2.0 / span, 0.0, 1.0);
    let c = mix(in.color, in.extra, t);
    return vec4<f32>(clamp(c.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), clamp(c.a * cov, 0.0, 1.0));
}

@fragment
fn fs_mesh(in: MeshVarying) -> @location(0) vec4<f32> {
    let size = params.tex.xy;
    let size1 = params.tex1.xy;
    // Derivatives first, while control flow is still uniform.
    let du = dpdx(in.uv.x) * size.x;
    let dv = dpdy(in.uv.y) * size.y;
    let rho = max(abs(du), abs(dv));
    var lod = 0.0;
    if rho > 1.0 {
        lod = clamp(log2(rho) - 0.25, 0.0, params.tex.z);
    }
    let du1 = dpdx(in.uv1.x) * size1.x;
    let dv1 = dpdy(in.uv1.y) * size1.y;
    let rho1 = max(abs(du1), abs(dv1));
    var lod1 = 0.0;
    if rho1 > 1.0 {
        lod1 = clamp(log2(rho1) - 0.25, 0.0, params.tex1.z);
    }
    let local = in.position.xy - params.bounds.xy;

    var color = vec4<f32>(0.0);
    switch params.mode.x {
        case SHADE_TEXTURED, SHADE_TEXTURED_LINEAR: {
            var uv = in.uv;
            // `extra.x` flags a texel clamp rectangle in `aa` (inclusive texel indices, base level).
            if in.extra.x > 0.5 {
                let half_tex = min(vec2<f32>(0.5 * exp2(lod)), 0.5 * (in.aa.zw - in.aa.xy + 1.0));
                uv = clamp(uv, (in.aa.xy + half_tex) / size, (in.aa.zw + 1.0 - half_tex) / size);
            }
            let texel = textureSampleLevel(t_mesh, s_mesh, uv, lod);
            let m = clamp(in.color, vec4<f32>(0.0), vec4<f32>(2.5, 2.5, 2.5, 2.0));
            color = min(texel * m, vec4<f32>(1.0));
        }
        case SHADE_TEXTURED_DUAL_MULTIPLY: {
            let texel0 = textureSampleLevel(t_mesh, s_mesh, in.uv, lod);
            let texel1 = textureSampleLevel(t_mesh1, s_mesh1, in.uv1, lod1);
            let m = clamp(in.color, vec4<f32>(0.0), vec4<f32>(2.5, 2.5, 2.5, 2.0));
            color = min(texel0 * texel1 * m, vec4<f32>(1.0));
        }
        case SHADE_TEXTURED_DUAL_LUMA_MASK: {
            let texel0 = textureSampleLevel(t_mesh, s_mesh, in.uv, lod);
            let texel1 = textureSampleLevel(t_mesh1, s_mesh1, in.uv1, lod1);
            let luma = dot(texel1.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let m = clamp(in.color, vec4<f32>(0.0), vec4<f32>(2.5, 2.5, 2.5, 2.0));
            color = min(vec4<f32>(texel0.rgb, texel0.a * luma) * m, vec4<f32>(1.0));
        }
        case SHADE_TEXTURED_DUAL_TINT_LUMA_MASK: {
            let texel0 = textureSampleLevel(t_mesh, s_mesh, in.uv, lod);
            let texel1 = textureSampleLevel(t_mesh1, s_mesh1, in.uv1, lod1);
            let luma = dot(texel1.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let m = clamp(in.color, vec4<f32>(0.0), vec4<f32>(2.5, 2.5, 2.5, 2.0));
            color = min(vec4<f32>(texel0.rgb * texel1.rgb, texel0.a * luma) * m, vec4<f32>(1.0));
        }
        case SHADE_FIELD_LINE: {
            color = shade_field_line(in, local);
        }
        case SHADE_HLINE: {
            color = shade_hline(in, local);
        }
        default: {
            color = clamp(in.color, vec4<f32>(0.0), vec4<f32>(1.0));
        }
    }

    let is_3d_mode = params.mode.x == SHADE_SOLID
        || params.mode.x == SHADE_TEXTURED
        || params.mode.x == SHADE_TEXTURED_LINEAR
        || params.mode.x == SHADE_TEXTURED_DUAL_MULTIPLY;
    let cutoff = select(0.5 / 255.0, in.aa.a, is_3d_mode && in.extra.x <= 0.5 && in.aa.a > 0.0);
    if color.a <= cutoff {
        discard;
    }
    if is_3d_mode && in.extra.x <= 0.5 && in.fog > 0.0 {
        color = vec4<f32>(mix(color.rgb, in.aa.rgb, clamp(in.fog, 0.0, 1.0)), color.a);
    }
    if params.mode.y != 0u {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    if params.mode.w != 0u {
        color = vec4<f32>(mix(vec3<f32>(1.0), color.rgb, color.a), 1.0);
    }
    return color;
}
