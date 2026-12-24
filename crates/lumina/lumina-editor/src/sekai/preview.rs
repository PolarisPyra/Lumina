use std::sync::Arc;

use super::{hud, skin, stage};
use gpui::{
    Bounds, ContentMask, MeshBlend, MeshData, MeshDraw, MeshShade, MeshVertex, MeshWrap, Pixels,
    Window,
};
use sekai_charting::frame::{self, NoteSlice, Options, Surface};
use sekai_charting::scene::Scene;

const NOTE_CAP_UV: f32 = 48.0 / 240.0;

/// Vertices of a quad drawn as two triangles.
const VERTICES_PER_QUAD: u32 = 6;
/// Vertices reserved for each quad, as many as [`VERTICES_PER_QUAD`].
const VERTEX_CAPACITY_PER_QUAD: usize = 6;
/// Frames in one row of the hit ring texture.
const HIT_RING_COLUMNS: u8 = 4;
/// Side of one hit ring frame as a fraction of the texture.
const HIT_RING_CELL: f32 = 0.25;
/// Opacity of the second hit ring over the first.
const SECOND_RING_ALPHA: f32 = 0.55;
/// Strips the lane is cut into, so its texture follows the perspective.
const LANE_STRIPS: u16 = 48;
/// [`LANE_STRIPS`] as a divisor of the strip index.
const LANE_STRIP_DIVISOR: f32 = 48.0;

/// The line in the judgment line texture, in pixels.
mod judge_texture {
    pub const WIDTH: f32 = 1608.0;
    pub const HEIGHT: f32 = 114.0;
    pub const BOTTOM_LEFT: f32 = 12.0;
    pub const BOTTOM_RIGHT: f32 = 1596.0;
    pub const TOP_LEFT: f32 = 77.0;
    pub const TOP_RIGHT: f32 = 1531.0;
    pub const TOP: f32 = 17.0;
    pub const BOTTOM: f32 = 97.0;
}

/// The lanes in the lane textures, in pixels.
mod lane_texture {
    pub const WIDTH: f32 = 2048.0;
    pub const HEIGHT: f32 = 1176.0;
    /// Left edge of the lanes at their far end; the near end fills the width.
    pub const FAR_LEFT: f32 = 943.0;
    /// Row of the far end.
    pub const FAR_TOP: f32 = 47.0;
    /// Rows from the far end to the near end.
    pub const LENGTH: f32 = 1129.0;
}

#[expect(
    clippy::too_many_lines,
    reason = "renders stage, playfield, notes, VFX, and HUD in one mesh pass"
)]
pub(crate) fn paint(
    bounds: Bounds<Pixels>,
    scene: &Scene,
    scores: &hud::ScoreTable,
    jacket_bytes: Option<&[u8]>,
    time: f64,
    speed: f64,
    window: &mut Window,
) {
    let (w, h) = (
        f64::from(f32::from(bounds.size.width)),
        f64::from(f32::from(bounds.size.height)),
    );
    if w < 1.0 || h < 1.0 {
        return;
    }
    let skin = skin::current();
    let aspect = w / h;
    let shapes = frame::build(scene, time, Options { aspect, speed });
    let mut data = MeshData {
        vertices: Vec::with_capacity((shapes.len() + 1) * VERTEX_CAPACITY_PER_QUAD),
        ..MeshData::default()
    };
    let mut draw = |corners: [[f32; 4]; 4],
                    color,
                    sprite: Option<&skin::Sprite>,
                    uv: [[f32; 2]; 4],
                    blend: MeshBlend| {
        let texture = sprite.map(skin::Sprite::texture);
        let Ok(first) = u32::try_from(data.vertices.len()) else {
            return;
        };
        for i in [0, 1, 2, 1, 3, 2] {
            data.vertices.push(MeshVertex {
                pos: corners[i],
                color,
                uv: [uv[i][0], uv[i][1], 0.0, 0.0],
                ..MeshVertex::default()
            });
        }
        if let Some(last) = data.draws.last_mut()
            && last.texture.as_ref().map(|t| t.id()) == texture.as_ref().map(|t| t.id())
            && last.blend == blend
        {
            last.count += VERTICES_PER_QUAD;
            return;
        }
        data.draws.push(MeshDraw {
            first,
            count: VERTICES_PER_QUAD,
            shade: if texture.is_some() {
                MeshShade::TexturedLinear
            } else {
                MeshShade::Solid
            },
            texture,
            texture1: None,
            blend,
            cover: false,
            wrap: [MeshWrap::Clamp; 2],
            wrap1: [MeshWrap::Clamp; 2],
            max_lod: sprite.map_or(0, skin::Sprite::max_lod),
            max_lod1: 0,
        });
    };
    for (sprite, [left, top, right, bottom], tint) in stage::backdrop(&skin, jacket_bytes) {
        let point = |x: f32, y: f32| [x / aspect as f32, y, 0.0, 1.0];
        draw(
            [
                point(left, bottom),
                point(right, bottom),
                point(left, top),
                point(right, top),
            ],
            tint,
            Some(&sprite),
            FULL,
            MeshBlend::Alpha,
        );
    }
    for shape in shapes {
        let quad = shape.quad;
        let sprite: Option<&skin::Sprite> = match shape.surface {
            Surface::HitRing(_) => skin.get(skin::RING).map(Arc::as_ref),
            Surface::HitFlash => skin.get(skin::FLASH).map(Arc::as_ref),
            Surface::Perfect => skin.get(skin::PERFECT).map(Arc::as_ref),
            Surface::Solid | Surface::LaneFlash => None,
            Surface::Lane => skin.get(skin::LANE).map(Arc::as_ref),
            Surface::Divisions => skin.get(skin::DIVISIONS).map(Arc::as_ref),
            Surface::Judge => skin.get(skin::JUDGE).map(Arc::as_ref),
            Surface::Connector { critical, .. } => skin.long_line(critical).map(Arc::as_ref),
            Surface::SimultaneousLine => skin.get(skin::SIMULTANEOUS_LINE).map(Arc::as_ref),
            Surface::SlideSustain { frame, .. } => skin.trace_effect(frame).map(Arc::as_ref),
            Surface::Note { ty: note_type, slice } => {
                if slice == NoteSlice::Full {
                    skin.tick_diamond(note_type).map(Arc::as_ref)
                } else {
                    skin.body(note_type).map(Arc::as_ref)
                }
            }
            Surface::Arrow { critical, lean, .. } => {
                skin.arrow_for(critical, lean != 0).map(Arc::as_ref)
            }
        };
        let keep_tint = matches!(
            shape.surface,
            Surface::HitRing(_)
                | Surface::HitFlash
                | Surface::LaneFlash
                | Surface::SlideSustain { .. }
                | Surface::Connector { tinted: true, .. }
        );
        let color = if sprite.is_some() && !keep_tint {
            [1.0, 1.0, 1.0, shape.color[3]]
        } else {
            shape.color
        };
        let blend = match shape.surface {
            Surface::HitRing(_)
            | Surface::HitFlash
            | Surface::LaneFlash
            | Surface::SlideSustain { .. }
            | Surface::SimultaneousLine => MeshBlend::Additive,
            _ => MeshBlend::Alpha,
        };
        let corners = [quad.bottom_left, quad.bottom_right, quad.top_left, quad.top_right]
            .map(|v| [(v.x / aspect) as f32, v.y as f32, 0.0, 1.0]);
        match shape.surface {
            Surface::HitRing(index) => {
                let x = f32::from(index % HIT_RING_COLUMNS) * HIT_RING_CELL;
                let y = f32::from(index / HIT_RING_COLUMNS) * HIT_RING_CELL;
                let uv = region(x, x + HIT_RING_CELL, x, x + HIT_RING_CELL, y, y + HIT_RING_CELL);
                draw(corners, color, sprite, uv, blend);
                if let Some(ring2) = skin.get(skin::RING_2) {
                    let c2 = [color[0], color[1], color[2], color[3] * SECOND_RING_ALPHA];
                    draw(corners, c2, Some(ring2), uv, blend);
                }
            }
            Surface::Lane | Surface::Divisions => {
                for (strip, uv) in lane_strips(corners) {
                    draw(strip, color, sprite, uv, blend);
                }
            }
            Surface::Judge => draw(
                corners,
                color,
                sprite,
                region(
                    judge_texture::BOTTOM_LEFT / judge_texture::WIDTH,
                    judge_texture::BOTTOM_RIGHT / judge_texture::WIDTH,
                    judge_texture::TOP_LEFT / judge_texture::WIDTH,
                    judge_texture::TOP_RIGHT / judge_texture::WIDTH,
                    judge_texture::TOP / judge_texture::HEIGHT,
                    judge_texture::BOTTOM / judge_texture::HEIGHT,
                ),
                blend,
            ),
            Surface::Note { slice, .. } => {
                let uv = match slice {
                    NoteSlice::Full => FULL,
                    NoteSlice::Left => region(0.0, NOTE_CAP_UV, 0.0, NOTE_CAP_UV, 0.0, 1.0),
                    NoteSlice::Middle => region(
                        NOTE_CAP_UV,
                        1.0 - NOTE_CAP_UV,
                        NOTE_CAP_UV,
                        1.0 - NOTE_CAP_UV,
                        0.0,
                        1.0,
                    ),
                    NoteSlice::Right => {
                        region(1.0 - NOTE_CAP_UV, 1.0, 1.0 - NOTE_CAP_UV, 1.0, 0.0, 1.0)
                    }
                };
                draw(corners, color, sprite, uv, blend);
            }
            Surface::Arrow { lean, down, .. } => {
                let (u0, u1) = if lean > 0 { (1.0, 0.0) } else { (0.0, 1.0) };
                let (v0, v1) = if down { (1.0, 0.0) } else { (0.0, 1.0) };
                draw(
                    corners,
                    color,
                    sprite,
                    region(u0, u1, u0, u1, v0, v1),
                    blend,
                );
            }
            _ => draw(corners, color, sprite, FULL, blend),
        }
    }
    let unit = [hud::HALF_HEIGHT * aspect as f32, hud::HALF_HEIGHT];
    for piece in hud::pieces(&skin, scores, time, aspect as f32) {
        let [left, top, right, bottom] = piece.rectangle;
        let [u0, v0, u1, v1] = piece.uv;
        let point = |x: f32, y: f32| [x / unit[0], y / unit[1], 0.0, 1.0];
        draw(
            [
                point(left, bottom),
                point(right, bottom),
                point(left, top),
                point(right, top),
            ],
            piece.color,
            piece.sprite.as_deref(),
            region(u0, u1, u0, u1, v0, v1),
            if piece.additive {
                MeshBlend::Additive
            } else {
                MeshBlend::Alpha
            },
        );
    }
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        window.paint_mesh(bounds, Arc::new(data));
    });
}

type Corners = [[f32; 4]; 4];
type Uvs = [[f32; 2]; 4];

fn lane_strips([bottom_left, bottom_right, top_left, top_right]: Corners) -> impl Iterator<Item = (Corners, Uvs)> {
    let row = move |index: u16| {
        let t = (f32::from(index) / LANE_STRIP_DIVISOR).powi(2);
        let point = |top: [f32; 4], bottom: [f32; 4]| {
            std::array::from_fn(|i| top[i] + t * (bottom[i] - top[i]))
        };
        let inset = (lane_texture::FAR_LEFT / lane_texture::WIDTH) * (1.0 - t);
        let v = (lane_texture::FAR_TOP + lane_texture::LENGTH * t) / lane_texture::HEIGHT;
        (point(top_left, bottom_left), point(top_right, bottom_right), inset, v)
    };
    let mut top = row(0);
    (1..=LANE_STRIPS).map(move |i| {
        let (l, r, u, v) = top;
        top = row(i);
        let (left, right, inset, bottom) = top;
        (
            [left, right, l, r],
            region(inset, 1.0 - inset, u, 1.0 - u, v, bottom),
        )
    })
}

const FULL: [[f32; 2]; 4] = region(0., 1., 0., 1., 0., 1.);
const fn region(left: f32, right: f32, top_left: f32, top_right: f32, top: f32, bottom: f32) -> [[f32; 2]; 4] {
    [[left, bottom], [right, bottom], [top_left, top], [top_right, top]]
}
