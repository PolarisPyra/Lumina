use std::sync::Arc;

use super::{hud, skin, stage};
use gpui::{Bounds, ContentMask, MeshBlend, MeshData, MeshDraw, MeshShade, MeshVertex, MeshWrap, Pixels, Window};
use margrete_sekai::frame::{self, NoteSlice, Options, Surface};
use margrete_sekai::scene::Scene;

const NOTE_CAP_UV: f32 = 48.0 / 240.0;

#[expect(clippy::too_many_lines, reason = "renders stage, playfield, notes, VFX, and HUD in one mesh pass")]
pub(crate) fn paint(
    bounds: Bounds<Pixels>,
    scene: &Scene,
    scores: &hud::ScoreTable,
    jacket_bytes: Option<&[u8]>,
    time: f64,
    speed: f64,
    window: &mut Window,
) {
    let (w, h) = (f64::from(f32::from(bounds.size.width)), f64::from(f32::from(bounds.size.height)));
    if w < 1.0 || h < 1.0 {
        return;
    }
    let sk = skin::current();
    let aspect = w / h;
    let shapes = frame::build(scene, time, Options { aspect, speed });
    let mut data = MeshData {
        vertices: Vec::with_capacity((shapes.len() + 1) * 6),
        ..MeshData::default()
    };
    let mut draw = |corners: [[f32; 4]; 4], color, sprite: Option<&skin::Sprite>, uv: [[f32; 2]; 4], blend: MeshBlend| {
        let texture = sprite.map(skin::Sprite::texture);
        let Ok(first) = u32::try_from(data.vertices.len()) else { return };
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
            last.count += 6;
            return;
        }
        data.draws.push(MeshDraw {
            first,
            count: 6,
            shade: if texture.is_some() { MeshShade::TexturedLinear } else { MeshShade::Solid },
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
    for (sprite, [left, top, right, bottom], tint) in stage::backdrop(&sk, jacket_bytes) {
        let point = |x: f32, y: f32| [x / aspect as f32, y, 0.0, 1.0];
        draw(
            [point(left, bottom), point(right, bottom), point(left, top), point(right, top)],
            tint,
            Some(&sprite),
            FULL,
            MeshBlend::Alpha,
        );
    }
    for shape in shapes {
        let quad = shape.quad;
        let sprite: Option<&skin::Sprite> = match shape.surface {
            Surface::HitRing(_) => sk.get(skin::RING).map(Arc::as_ref),
            Surface::HitFlash => sk.get(skin::FLASH).map(Arc::as_ref),
            Surface::Perfect => sk.get(skin::PERFECT).map(Arc::as_ref),
            Surface::Solid | Surface::LaneFlash => None,
            Surface::Lane => sk.get(skin::LANE).map(Arc::as_ref),
            Surface::Divisions => sk.get(skin::DIVISIONS).map(Arc::as_ref),
            Surface::Judge => sk.get(skin::JUDGE).map(Arc::as_ref),
            Surface::Connector { critical, .. } => sk.long_line(critical).map(Arc::as_ref),
            Surface::SimLine => sk.get(skin::SIM_LINE).map(Arc::as_ref),
            Surface::SlideSustain { frame, .. } => sk.trace_eff(frame).map(Arc::as_ref),
            Surface::Note { ty, slice } => {
                if slice == NoteSlice::Full {
                    sk.tick_diamond(ty).map(Arc::as_ref)
                } else {
                    sk.body(ty).map(Arc::as_ref)
                }
            }
            Surface::Arrow { critical, lean, .. } => sk.arrow_for(critical, lean != 0).map(Arc::as_ref),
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
            | Surface::SimLine => MeshBlend::Additive,
            _ => MeshBlend::Alpha,
        };
        let corners = [quad.bl, quad.br, quad.tl, quad.tr].map(|v| [(v.x / aspect) as f32, v.y as f32, 0.0, 1.0]);
        match shape.surface {
            Surface::HitRing(index) => {
                let x = f32::from(index % 4) * 0.25;
                let y = f32::from(index / 4) * 0.25;
                let uv = region(x, x + 0.25, x, x + 0.25, y, y + 0.25);
                draw(corners, color, sprite, uv, blend);
                if let Some(ring2) = sk.get(skin::RING_2) {
                    let c2 = [color[0], color[1], color[2], color[3] * 0.55];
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
                region(12.0 / 1608.0, 1596.0 / 1608.0, 77.0 / 1608.0, 1531.0 / 1608.0, 17.0 / 114.0, 97.0 / 114.0),
                blend,
            ),
            Surface::Note { slice, .. } => {
                let uv = match slice {
                    NoteSlice::Full => FULL,
                    NoteSlice::Left => region(0.0, NOTE_CAP_UV, 0.0, NOTE_CAP_UV, 0.0, 1.0),
                    NoteSlice::Middle => region(NOTE_CAP_UV, 1.0 - NOTE_CAP_UV, NOTE_CAP_UV, 1.0 - NOTE_CAP_UV, 0.0, 1.0),
                    NoteSlice::Right => region(1.0 - NOTE_CAP_UV, 1.0, 1.0 - NOTE_CAP_UV, 1.0, 0.0, 1.0),
                };
                draw(corners, color, sprite, uv, blend);
            }
            Surface::Arrow { lean, down, .. } => {
                let (u0, u1) = if lean > 0 { (1.0, 0.0) } else { (0.0, 1.0) };
                let (v0, v1) = if down { (1.0, 0.0) } else { (0.0, 1.0) };
                draw(corners, color, sprite, region(u0, u1, u0, u1, v0, v1), blend);
            }
            _ => draw(corners, color, sprite, FULL, blend),
        }
    }
    let unit = [hud::HALF_HEIGHT * aspect as f32, hud::HALF_HEIGHT];
    for piece in hud::pieces(&sk, scores, time, aspect as f32) {
        let [left, top, right, bottom] = piece.rect;
        let [u0, v0, u1, v1] = piece.uv;
        let point = |x: f32, y: f32| [x / unit[0], y / unit[1], 0.0, 1.0];
        draw(
            [point(left, bottom), point(right, bottom), point(left, top), point(right, top)],
            piece.color,
            piece.sprite.as_deref(),
            region(u0, u1, u0, u1, v0, v1),
            if piece.additive { MeshBlend::Additive } else { MeshBlend::Alpha },
        );
    }
    window.with_content_mask(Some(ContentMask { bounds }), |window| window.paint_mesh(bounds, Arc::new(data)));
}

type Corners = [[f32; 4]; 4];
type Uvs = [[f32; 2]; 4];

fn lane_strips([bl, br, tl, tr]: Corners) -> impl Iterator<Item = (Corners, Uvs)> {
    let row = move |index: u16| {
        let t = (f32::from(index) / 48.0).powi(2);
        let point = |top: [f32; 4], bottom: [f32; 4]| std::array::from_fn(|i| top[i] + t * (bottom[i] - top[i]));
        let inset = (943.0 / 2048.0) * (1.0 - t);
        let v = (47.0 + 1129.0 * t) / 1176.0;
        (point(tl, bl), point(tr, br), inset, v)
    };
    let mut top = row(0);
    (1..=48).map(move |i| {
        let (l, r, u, v) = top;
        top = row(i);
        let (left, right, inset, bottom) = top;
        ([left, right, l, r], region(inset, 1.0 - inset, u, 1.0 - u, v, bottom))
    })
}

const FULL: [[f32; 2]; 4] = region(0., 1., 0., 1., 0., 1.);
const fn region(l: f32, r: f32, tl: f32, tr: f32, t: f32, b: f32) -> [[f32; 2]; 4] {
    [[l, b], [r, b], [tl, t], [tr, t]]
}
