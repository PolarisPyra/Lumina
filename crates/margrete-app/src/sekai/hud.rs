use std::sync::Arc;

use super::skin::{self, SekaiSkin, Sprite};
use margrete_sekai::kinds::Action;
use margrete_sekai::scene::Scene;

pub(super) const HALF_HEIGHT: f32 = 5.0;
const PPU: f32 = 108.0;
const DIGIT_PPU: f32 = 100.0;
const LIFE: u32 = 1000;
const POWER: f64 = 250_000.0;
const GAUGE_LEFT: f32 = 1.332;
const GAUGE_WIDTH: f32 = 4.923;
const MARKS: [f32; 4] = [3.731_1, 4.369, 4.991, 5.624];
const THRESHOLDS: [f64; 4] = [0.3, 0.55, 0.75, 0.95];
const RANK_COLORS: [[f32; 4]; 5] = [
    [0.452, 1.0, 0.8, 1.0],
    [0.332, 0.993, 0.97, 1.0],
    [0.47, 0.678, 1.0, 1.0],
    [0.882, 0.541, 1.0, 1.0],
    [1.0, 0.557, 0.776, 1.0],
];
const COMBO_ADVANCE: f32 = 0.9;

pub(super) struct Piece {
    pub sprite: Option<Arc<Sprite>>,
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
    pub additive: bool,
}

struct Play {
    combo: u32,
    score: u32,
    ratio: f64,
    since_last_hit: f64,
}

pub(super) struct ScoreTable {
    entries: Vec<(f64, f64)>,
    total: f64,
}

impl ScoreTable {
    #[expect(clippy::cast_precision_loss, reason = "the bonus step is at most ten")]
    pub(super) fn build(scene: &Scene) -> Self {
        let weight = |n: &margrete_sekai::scene::Note| -> Option<f64> {
            let base = match n.ty.action {
                Action::Damage | Action::Anchor | Action::HiddenDamageTick => return None,
                Action::Trace | Action::Tick | Action::HiddenTick => 0.1,
                _ => 1.0,
            };
            Some(if n.ty.critical { base * 2.0 } else { base })
        };
        let mut judged: Vec<(f64, f64)> = scene.notes.iter().filter_map(|n| Some((n.time, weight(n)?))).collect();
        judged.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total_weight: f64 = judged.iter().map(|j| j.1).sum();
        if total_weight <= 0.0 {
            return Self { entries: Vec::new(), total: 0.0 };
        }
        let unit = POWER * 4.0 / total_weight;
        let bonus = |combo: usize| 1.0 + (combo / 100).min(10) as f64 * 0.01;
        let mut cum = 0.0;
        let mut entries = Vec::with_capacity(judged.len());
        for (i, &(at, w)) in judged.iter().enumerate() {
            cum += unit * w * bonus(i + 1);
            entries.push((at, cum));
        }
        Self { entries, total: cum }
    }

    fn at(&self, time: f64) -> Play {
        if self.total <= 0.0 {
            return Play { combo: 0, score: 0, ratio: 0.0, since_last_hit: f64::INFINITY };
        }
        let count = self.entries.partition_point(|&(at, _)| at <= time);
        let (now, since_last_hit) = if count == 0 {
            (0.0, f64::INFINITY)
        } else {
            let (last_t, score) = self.entries[count - 1];
            (score, (time - last_t).max(0.0))
        };
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "score is non-negative and bounded")]
        let score = now as u32;
        Play { combo: u32::try_from(count).unwrap_or(u32::MAX), score, ratio: now / self.total, since_last_hit }
    }
}

pub(super) fn pieces(sk: &SekaiSkin, scores: &ScoreTable, time: f64, aspect: f32) -> Vec<Piece> {
    let play = scores.at(time);
    let mut out = Vec::with_capacity(80);
    life(sk, &mut out, [HALF_HEIGHT * aspect, HALF_HEIGHT]);
    score(sk, &mut out, [-HALF_HEIGHT * aspect, HALF_HEIGHT], &play);
    combo(sk, &mut out, play.combo, play.since_last_hit);
    out
}

fn life(sk: &SekaiSkin, out: &mut Vec<Piece>, anchor: [f32; 2]) {
    let at = |x: f32, y: f32| [anchor[0] + x, anchor[1] + y];
    sliced(out, sk.get(skin::HUD_LIFE_BASE), at(-2.351_9, -0.433), [3.510_5, 0.75], [139.0, 27.0], WHITE);
    simple(out, sk.get(skin::HUD_PAUSE), at(-0.61, -0.522), 1.0, WHITE);
    sliced(out, sk.get(skin::HUD_GAUGE_BASE), at(-2.404_6, -0.52), [2.45, 0.144], [11.0, 11.0], WHITE);
    simple(out, sk.get(skin::HUD_HEART), at(-3.799, -0.53), 1.0, WHITE);
    tiled(out, sk.get(skin::HUD_LIFE_BAR), at(-3.630_2, -0.52), [2.45, 0.144], [11.0, 11.0]);
    digits(sk, out, LIFE, 4, at(-1.276, -0.243_6), 0.63, 0.204_75, |_| (WHITE, WHITE));
}

fn score(sk: &SekaiSkin, out: &mut Vec<Piece>, anchor: [f32; 2], play: &Play) {
    let at = |x: f32, y: f32| [anchor[0] + x, anchor[1] + y];
    sliced(out, sk.get(skin::HUD_SCORE_BASE), at(3.786_2, -0.42), [5.248_4, 0.75], [138.0, 31.0], WHITE);
    sliced(out, sk.get(skin::HUD_GAUGE_BASE), at(3.791_9, -0.52), [4.926_4, 0.223_4], [11.0, 11.0], WHITE);
    let fill = gauge_fill(play.ratio) * GAUGE_WIDTH;
    if fill > 0.0 {
        tiled(out, sk.get(skin::HUD_SCORE_BAR), at(GAUGE_LEFT, -0.52), [fill, 0.22], [0.0, 0.0]);
    }
    for (x, letter) in MARKS.into_iter().zip([skin::HUD_C, skin::HUD_B, skin::HUD_A, skin::HUD_S]) {
        simple(out, sk.get(letter), at(x, -0.104_8), 1.0, WHITE);
        let [lx, ly] = at(x + 0.000_7, -0.496_3);
        let half = [4.0 / PPU * 0.858 / 2.0, 4.0 / PPU * 7.335_2 / 2.0];
        out.push(Piece {
            sprite: None,
            rect: [lx - half[0], ly + half[1], lx + half[0], ly - half[1]],
            uv: FULL,
            color: WHITE,
            additive: false,
        });
        simple(out, sk.get(skin::HUD_MARK), at(x, -0.329_8), 1.0, WHITE);
    }
    let shadow = [0.466_7, 0.466_7, 0.666_7, 1.0];
    let lead = [0.8, 0.8, 1.0, 1.0];
    let score = play.score.min(99_999_999);
    digits(sk, out, score, 8, at(3.689, -0.937), 0.94, 0.305 * 0.94, |i| {
        (shadow, if i > 0 && score < 10_u32.pow(i) { lead } else { WHITE })
    });
    let [bx, by] = at(0.698_5, -0.560_2);
    let half = [4.0 / PPU * 26.066_7 / 2.0, 4.0 / PPU * 35.672_6 / 2.0];
    out.push(Piece {
        sprite: None,
        rect: [bx - half[0], by + half[1], bx + half[0], by - half[1]],
        uv: FULL,
        color: [0.266_7, 0.266_7, 0.4, 1.0],
        additive: false,
    });
    let rank = THRESHOLDS.iter().filter(|&&t| play.ratio >= t).count();
    if play.score > 0 {
        let letter = [skin::HUD_RANK_D, skin::HUD_RANK_C, skin::HUD_RANK_B, skin::HUD_RANK_A, skin::HUD_RANK_S][rank];
        simple(out, sk.get(letter), at(0.693_3, -0.471), 1.0, WHITE);
    }
    simple(out, sk.get(skin::HUD_RANK_LABEL), at(0.695_9, -1.048_9), 1.0, RANK_COLORS[rank]);
}

fn gauge_fill(ratio: f64) -> f32 {
    let marks = MARKS.map(|x| f64::from((x - GAUGE_LEFT) / GAUGE_WIDTH));
    let stops = [
        (0.0, 0.0),
        (THRESHOLDS[0], marks[0]),
        (THRESHOLDS[1], marks[1]),
        (THRESHOLDS[2], marks[2]),
        (THRESHOLDS[3], marks[3]),
        (1.0, 1.0),
    ];
    let ratio = ratio.clamp(0.0, 1.0);
    stops.windows(2).find(|w| ratio <= w[1].0).map_or(1.0, |w| {
        let t = (ratio - w[0].0) / (w[1].0 - w[0].0);
        (w[0].1 + t * (w[1].1 - w[0].1)) as f32
    })
}

#[expect(clippy::cast_precision_loss, reason = "a combo has at most ten digits")]
fn combo(sk: &SekaiSkin, out: &mut Vec<Piece>, combo: u32, since_last_hit: f64) {
    if combo == 0 {
        return;
    }
    let pop = if since_last_hit < 0.085 {
        1.0 + 0.14 * (1.0 - (since_last_hit / 0.085) as f32)
    } else {
        1.0
    };
    let glow_a = if since_last_hit < 0.18 {
        0.75 + 0.25 * (1.0 - (since_last_hit / 0.18) as f32)
    } else {
        0.75
    };
    simple_ppu_blend(out, sk.get(skin::HUD_COMBO_GLOW), [6.241, 1.513], pop, PPU, [1.0, 1.0, 1.0, glow_a], true);
    simple(out, sk.get(skin::HUD_COMBO), [6.241, 1.513], 1.0, WHITE);
    let text = combo.to_string();
    let count = text.len() as f32;
    for (i, ch) in text.bytes().enumerate() {
        let x = 6.217 + (i as f32 - (count - 1.0) / 2.0) * COMBO_ADVANCE * pop;
        simple(out, sk.get(skin::COMBO_DIGITS[usize::from(ch - b'0')]), [x, 0.607], pop, WHITE);
    }
}

#[expect(clippy::cast_precision_loss, clippy::too_many_arguments, reason = "slot indices are single digits")]
fn digits(
    sk: &SekaiSkin,
    out: &mut Vec<Piece>,
    value: u32,
    places: u32,
    right: [f32; 2],
    scale: f32,
    step: f32,
    tint: impl Fn(u32) -> ([f32; 4], [f32; 4]),
) {
    let digit = |i: u32| (value / 10_u32.pow(i) % 10) as usize;
    let slot = |i: u32| [right[0] - i as f32 * step, right[1]];
    for i in 0..places {
        simple_ppu(out, sk.get(skin::DIGIT_SHADOWS[digit(i)]), slot(i), scale, DIGIT_PPU, tint(i).0);
    }
    for i in 0..places {
        simple_ppu(out, sk.get(skin::DIGITS[digit(i)]), slot(i), scale, DIGIT_PPU, tint(i).1);
    }
}

const WHITE: [f32; 4] = [1.0; 4];
const FULL: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[expect(clippy::cast_precision_loss, reason = "sprite sizes are far below 2^24")]
fn size(sprite: &Sprite) -> [f32; 2] {
    let (w, h) = sprite.pixels().dimensions();
    [w as f32, h as f32]
}

fn simple(out: &mut Vec<Piece>, sprite: Option<&Arc<Sprite>>, at: [f32; 2], scale: f32, color: [f32; 4]) {
    simple_ppu(out, sprite, at, scale, PPU, color);
}

fn simple_ppu(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    scale: f32,
    ppu: f32,
    color: [f32; 4],
) {
    simple_ppu_blend(out, sprite, at, scale, ppu, color, false);
}

fn simple_ppu_blend(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    scale: f32,
    ppu: f32,
    color: [f32; 4],
    additive: bool,
) {
    let Some(sprite) = sprite else { return };
    let [w, h] = size(sprite).map(|s| s / ppu * scale / 2.0);
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rect: [at[0] - w, at[1] + h, at[0] + w, at[1] - h],
        uv: FULL,
        color,
        additive,
    });
}

fn sliced(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    extent: [f32; 2],
    caps: [f32; 2],
    color: [f32; 4],
) {
    let Some(sprite) = sprite else { return };
    let left = at[0] - extent[0] / 2.0;
    let width = size(sprite)[0];
    let [l, r] = caps.map(|c| c / PPU);
    let [top, bottom] = [at[1] + extent[1] / 2.0, at[1] - extent[1] / 2.0];
    let right = left + extent[0];
    let [ul, ur] = [caps[0] / width, 1.0 - caps[1] / width];
    for (x0, x1, u0, u1) in [(left, left + l, 0.0, ul), (left + l, right - r, ul, ur), (right - r, right, ur, 1.0)] {
        if x1 > x0 {
            out.push(Piece {
                sprite: Some(Arc::clone(sprite)),
                rect: [x0, top, x1, bottom],
                uv: [u0, 0.0, u1, 1.0],
                color,
                additive: false,
            });
        }
    }
}

fn tiled(out: &mut Vec<Piece>, sprite: Option<&Arc<Sprite>>, at: [f32; 2], extent: [f32; 2], caps: [f32; 2]) {
    let Some(sprite) = sprite else { return };
    let width = size(sprite)[0];
    let [l, r] = caps.map(|c| c / PPU);
    let [top, bottom] = [at[1] + extent[1] / 2.0, at[1] - extent[1] / 2.0];
    let (left, right) = (at[0], at[0] + extent[0]);
    if extent[0] < l + r {
        let u = (extent[0] * PPU / width).min(1.0);
        out.push(Piece {
            sprite: Some(Arc::clone(sprite)),
            rect: [left, top, right, bottom],
            uv: [0.0, 0.0, u, 1.0],
            color: WHITE,
            additive: false,
        });
        return;
    }
    let ul = caps[0] / width;
    let middle = ((right - r - (left + l)) * PPU / width).min(1.0 - ul - caps[1] / width);
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rect: [left, top, left + l, bottom],
        uv: [0.0, 0.0, ul, 1.0],
        color: WHITE,
        additive: false,
    });
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rect: [left + l, top, right - r, bottom],
        uv: [ul, 0.0, ul + middle, 1.0],
        color: WHITE,
        additive: false,
    });
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rect: [right - r, top, right, bottom],
        uv: [1.0 - caps[1] / width, 0.0, 1.0, 1.0],
        color: WHITE,
        additive: false,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "writes an image for inspection"]
    fn render() {
        draw(&Scene::default(), 0.0, "lumina-hud.png");
        let note = |i: u32| margrete_sekai::scene::Note {
            entity: 0,
            ty: margrete_sekai::kinds::NoteType::default(),
            beat: 0.0,
            time: f64::from(i),
            lane: 0.0,
            size: 1.0,
            direction: margrete_sekai::kinds::Direction::default(),
            style: margrete_sekai::kinds::Style::default(),
            segment: margrete_sekai::kinds::Segment::default(),
            segment_alpha: 1.0,
            ease: margrete_sekai::ease::Ease::default(),
            group: None,
            stage: None,
            attached: false,
        };
        let scene = Scene { notes: (0..200).map(note).collect(), ..Scene::default() };
        draw(&scene, 122.5, "lumina-hud-play.png");
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::many_single_char_names,
        reason = "pixel math"
    )]
    fn draw(scene: &Scene, time: f64, name: &str) {
        let sk = skin::current();
        let (w, h) = (1280_u32, 720_u32);
        let aspect = w as f32 / h as f32;
        let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 255]));
        let mut blit = |sprite: Option<&Sprite>, [l, t, r, b]: [f32; 4], [u0, v0, u1, v1]: [f32; 4], c: [f32; 4]| {
            let px = |x: f32| (x * 0.5 + 0.5) * w as f32;
            let py = |y: f32| (0.5 - y * 0.5) * h as f32;
            let (x0, x1, y0, y1) = (px(l), px(r), py(t), py(b));
            for y in (y0.max(0.0) as u32)..(y1.min(h as f32) as u32) {
                for x in (x0.max(0.0) as u32)..(x1.min(w as f32) as u32) {
                    let fx = (x as f32 + 0.5 - x0) / (x1 - x0);
                    let fy = (y as f32 + 0.5 - y0) / (y1 - y0);
                    let mut s = [255.0_f32; 4];
                    if let Some(sp) = sprite {
                        let p = sp.pixels();
                        let tx = ((u0 + fx * (u1 - u0)) * p.width() as f32).clamp(0.0, p.width() as f32 - 1.0) as u32;
                        let ty = ((v0 + fy * (v1 - v0)) * p.height() as f32).clamp(0.0, p.height() as f32 - 1.0) as u32;
                        s = p.get_pixel(tx, ty).0.map(f32::from);
                    }
                    let a = s[3] / 255.0 * c[3];
                    let d = img.get_pixel_mut(x, y);
                    for i in 0..3 {
                        d.0[i] = (f32::from(d.0[i]) * (1.0 - a) + s[i] * c[i] * a) as u8;
                    }
                }
            }
        };
        for (sprite, [l, t, r, b], tint) in super::super::stage::backdrop(&sk, None) {
            blit(Some(&sprite), [l / aspect, t, r / aspect, b], [0.0, 0.0, 1.0, 1.0], tint);
        }
        let unit = [HALF_HEIGHT * aspect, HALF_HEIGHT];
        let scores = ScoreTable::build(scene);
        for p in pieces(&sk, &scores, time, aspect) {
            let [l, t, r, b] = p.rect;
            blit(p.sprite.as_deref(), [l / unit[0], t / unit[1], r / unit[0], b / unit[1]], p.uv, p.color);
        }
        let mut path = std::env::temp_dir();
        path.push(name);
        img.save(path).expect("the render must save");
    }
}
