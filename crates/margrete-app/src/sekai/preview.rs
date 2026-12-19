//! The perspective playfield preview, drawn as one GPU mesh.

// Rust guideline compliant 2026-10-09

use std::sync::Arc;

use super::skin;
use gpui::{Bounds, ContentMask, MeshBlend, MeshData, MeshDraw, MeshShade, MeshVertex, MeshWrap, Pixels, Window};
use margrete_sekai::frame::Surface;
use margrete_sekai::frame::{self, Options};
use margrete_sekai::scene::Scene;

/// Paints `scene` at `time` seconds into `bounds`, with notes at `speed`.
pub(crate) fn paint(bounds: Bounds<Pixels>, scene: &Scene, time: f64, speed: f64, window: &mut Window) {
    let (w, h) = (f64::from(f32::from(bounds.size.width)), f64::from(f32::from(bounds.size.height)));
    if w < 1.0 || h < 1.0 {
        return;
    }
    let aspect = w / h;
    let shapes = frame::build(scene, time, Options { aspect, speed });
    let mut data = MeshData { vertices: Vec::with_capacity((shapes.len() + 1) * 6), draws: Vec::new() };
    let mut draw = |corners: [[f32; 4]; 4], color, sprite: Option<&'static skin::Sprite>, uv: [[f32; 2]; 4]| {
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
        {
            last.count += 6;
            return;
        }
        data.draws.push(MeshDraw {
            first,
            count: 6,
            shade: if texture.is_some() { MeshShade::TexturedLinear } else { MeshShade::Solid },
            texture,
            blend: MeshBlend::Alpha,
            cover: false,
            wrap: [MeshWrap::Clamp; 2],
            max_lod: sprite.map_or(0, skin::Sprite::max_lod),
        });
    };
    backdrop(&mut draw);
    for shape in shapes {
        let quad = shape.quad;
        let sprite: Option<&skin::Sprite> = match shape.surface {
            Surface::HitRing(_) => Some(&skin::RING),
            Surface::HitFlash => Some(&skin::FLASH),
            Surface::Perfect => Some(&skin::PERFECT),
            Surface::Solid => None,
            Surface::Lane => Some(&skin::LANE),
            Surface::Divisions => Some(&skin::DIVISIONS),
            Surface::Judge => Some(&skin::JUDGE),
            Surface::Note(ty) => skin::body(ty),
            Surface::Arrow { critical } => Some(if critical { &skin::ARROW_CRITICAL } else { &skin::ARROW }),
        };
        let color = if sprite.is_some() && !matches!(shape.surface, Surface::HitRing(_) | Surface::HitFlash) {
            [1.0, 1.0, 1.0, shape.color[3]]
        } else {
            shape.color
        };
        let corners = [quad.bl, quad.br, quad.tl, quad.tr].map(|v| [(v.x / aspect) as f32, v.y as f32, 0.0, 1.0]);
        match shape.surface {
            Surface::HitRing(index) => {
                let x = f32::from(index % 4) * 0.25;
                let y = f32::from(index / 4) * 0.25;
                draw(corners, color, sprite, region(x, x + 0.25, x, x + 0.25, y, y + 0.25));
            }
            Surface::Lane | Surface::Divisions => {
                for (strip, uv) in lane_strips(corners) {
                    draw(strip, color, sprite, uv);
                }
            }
            Surface::Judge => draw(
                corners,
                color,
                sprite,
                region(12.0 / 1608.0, 1596.0 / 1608.0, 77.0 / 1608.0, 1531.0 / 1608.0, 17.0 / 114.0, 97.0 / 114.0),
            ),
            _ => draw(corners, color, sprite, FULL),
        }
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

fn backdrop(draw: &mut impl FnMut([[f32; 4]; 4], [f32; 4], Option<&'static skin::Sprite>, [[f32; 2]; 4])) {
    let mut layer = |rect: [f32; 4], sprite: &'static skin::Sprite, color, uv| {
        let [l, t, r, b] = rect;
        let point = |x: f32, y: f32| [2. * x / 739. - 1., 1. - 2. * y / 415., 0., 1.];
        draw([point(l, b), point(r, b), point(l, t), point(r, t)], color, Some(sprite), uv);
    };
    layer([0., 0., 739., 415.], &skin::BACKGROUND, [0.038, 0.066, 0.23, 1.], FULL);
    let jacket = region(0.176, 0.824, 0.176, 0.824, 0., 1.);
    for (rect, screen) in [
        ([96., 78., 199., 134.], &*skin::LEFT),
        ([450., 12., 554., 85.], &*skin::RIGHT),
        ([585., 104., 637., 144.], &*skin::RIGHT),
        ([166., 100., 310., 202.], &*skin::LEFT),
    ] {
        layer(rect, &skin::ART, [0.35, 0.38, 0.56, 0.54], jacket);
        layer(rect, screen, [0.55, 0.48, 0.76, 0.86], FULL);
    }
    layer([268., 18., 473., 233.], &skin::SCREEN, [0.55, 0.46, 0.78, 1.], FULL);
    layer([277., 45., 463., 224.], &skin::ART, [0.82, 0.82, 0.91, 0.91], jacket);
    layer([292., 177., 451., 211.], &skin::LOGO, [1.; 4], FULL);
    layer([277., 254., 463., 433.], &skin::ART, [0.64, 0.6, 0.79, 0.72], region(0.176, 0.824, 0.176, 0.824, 1., 0.));
    layer([292., 267., 451., 301.], &skin::LOGO, [1., 1., 1., 0.42], region(0., 1., 0., 1., 1., 0.));
    layer([268., 248., 473., 431.], &skin::REFLECTION, [0.6, 0.54, 0.79, 0.65], FULL);
    layer([-48., 242., 787., 448.], &skin::FLOOR, [1.; 4], FULL);
}
