use std::sync::Arc;

use super::skin::{self, SekaiSkin, Sprite};
use sekai_charting::kinds::Action;
use sekai_charting::scene::Scene;

pub(super) const HALF_HEIGHT: f32 = 5.0;
const PIXELS_PER_UNIT: f32 = 108.0;
const DIGIT_PIXELS_PER_UNIT: f32 = 100.0;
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

/// Score weight of traces and ticks, against 1 for every other judged note.
const LIGHT_NOTE_WEIGHT: f64 = 0.1;
/// Factor on the score weight of a critical note.
const CRITICAL_WEIGHT: f64 = 2.0;
/// Score, before the combo bonus, that each point of [`POWER`] gives over the whole level.
const SCORE_PER_POWER: f64 = 4.0;
/// Combo between two steps of the combo bonus.
const COMBO_BONUS_INTERVAL: usize = 100;
/// Steps after which the combo bonus stops growing.
const COMBO_BONUS_STEPS: usize = 10;
/// What one step adds to the combo bonus factor.
const COMBO_BONUS_STEP: f64 = 0.01;
/// Pieces reserved for one drawing of the HUD.
const PIECE_CAPACITY: usize = 80;
/// Pixels a solid line of scale 1 is wide and high.
const LINE_PIXELS: f32 = 4.0;

/// The life panel: positions from the top right corner and sizes in world units, end caps in
/// pixels.
mod life_layout {
    pub const BASE_X: f32 = -2.351_9;
    pub const BASE_Y: f32 = -0.433;
    pub const BASE_SIZE: [f32; 2] = [3.510_5, 0.75];
    pub const BASE_CAPS: [f32; 2] = [139.0, 27.0];
    pub const PAUSE_X: f32 = -0.61;
    pub const PAUSE_Y: f32 = -0.522;
    pub const GAUGE_X: f32 = -2.404_6;
    pub const GAUGE_Y: f32 = -0.52;
    pub const GAUGE_SIZE: [f32; 2] = [2.45, 0.144];
    pub const GAUGE_CAPS: [f32; 2] = [11.0, 11.0];
    pub const HEART_X: f32 = -3.799;
    pub const HEART_Y: f32 = -0.53;
    /// Left edge of the bar that fills the gauge.
    pub const BAR_LEFT: f32 = -3.630_2;
    pub const DIGIT_PLACES: u32 = 4;
    /// Centre of the last digit.
    pub const DIGITS_X: f32 = -1.276;
    pub const DIGITS_Y: f32 = -0.243_6;
    pub const DIGIT_SCALE: f32 = 0.63;
    /// Distance between the centres of two digits.
    pub const DIGIT_STEP: f32 = 0.204_75;
}

/// The score panel: positions from the top left corner and sizes in world units, end caps in
/// pixels.
mod score_layout {
    pub const BASE_X: f32 = 3.786_2;
    pub const BASE_Y: f32 = -0.42;
    pub const BASE_SIZE: [f32; 2] = [5.248_4, 0.75];
    pub const BASE_CAPS: [f32; 2] = [138.0, 31.0];
    pub const GAUGE_X: f32 = 3.791_9;
    pub const GAUGE_Y: f32 = -0.52;
    pub const GAUGE_SIZE: [f32; 2] = [4.926_4, 0.223_4];
    pub const GAUGE_CAPS: [f32; 2] = [11.0, 11.0];
    /// Height of the bar that fills the gauge.
    pub const BAR_HEIGHT: f32 = 0.22;
    /// Height of the rank letters above the gauge marks.
    pub const MARK_LETTER_Y: f32 = -0.104_8;
    /// Offset of a mark's line from the mark.
    pub const MARK_LINE_OFFSET_X: f32 = 0.000_7;
    pub const MARK_LINE_Y: f32 = -0.496_3;
    pub const MARK_LINE_SCALE_X: f32 = 0.858;
    pub const MARK_LINE_SCALE_Y: f32 = 7.335_2;
    pub const MARK_Y: f32 = -0.329_8;
    pub const DIGIT_SHADOW_COLOR: [f32; 4] = [0.466_7, 0.466_7, 0.666_7, 1.0];
    pub const LEADING_ZERO_COLOR: [f32; 4] = [0.8, 0.8, 1.0, 1.0];
    /// Largest score that [`DIGIT_PLACES`] digits show.
    pub const LARGEST_SCORE: u32 = 99_999_999;
    pub const DIGIT_PLACES: u32 = 8;
    /// Centre of the last digit.
    pub const DIGITS_X: f32 = 3.689;
    pub const DIGITS_Y: f32 = -0.937;
    pub const DIGIT_SCALE: f32 = 0.94;
    /// Distance between the centres of two digits at scale 1.
    pub const DIGIT_STEP: f32 = 0.305;
    /// The solid box behind the rank letter.
    pub const RANK_BOX_X: f32 = 0.698_5;
    pub const RANK_BOX_Y: f32 = -0.560_2;
    pub const RANK_BOX_SCALE_X: f32 = 26.066_7;
    pub const RANK_BOX_SCALE_Y: f32 = 35.672_6;
    pub const RANK_BOX_COLOR: [f32; 4] = [0.266_7, 0.266_7, 0.4, 1.0];
    pub const RANK_LETTER_X: f32 = 0.693_3;
    pub const RANK_LETTER_Y: f32 = -0.471;
    pub const RANK_LABEL_X: f32 = 0.695_9;
    pub const RANK_LABEL_Y: f32 = -1.048_9;
}

/// The combo counter: positions from the centre of the view in world units, durations in seconds
/// since the last hit.
mod combo_layout {
    pub const POP_DURATION: f64 = 0.085;
    /// How much larger than normal the digits are at the moment of a hit.
    pub const POP_GROWTH: f32 = 0.14;
    pub const GLOW_DURATION: f64 = 0.18;
    /// Opacity of the glow between hits.
    pub const GLOW_ALPHA: f32 = 0.75;
    /// Opacity a hit adds to the glow.
    pub const GLOW_HIT_ALPHA: f32 = 0.25;
    pub const LABEL_POSITION: [f32; 2] = [6.241, 1.513];
    /// Centre of the row of digits.
    pub const DIGITS_X: f32 = 6.217;
    pub const DIGITS_Y: f32 = 0.607;
}

pub(super) struct Piece {
    pub sprite: Option<Arc<Sprite>>,
    pub rectangle: [f32; 4],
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
        let weight = |n: &sekai_charting::scene::Note| -> Option<f64> {
            let base = match n.ty.action {
                Action::Damage | Action::Anchor | Action::HiddenDamageTick => return None,
                Action::Trace | Action::Tick | Action::HiddenTick => LIGHT_NOTE_WEIGHT,
                _ => 1.0,
            };
            Some(if n.ty.critical { base * CRITICAL_WEIGHT } else { base })
        };
        let mut judged: Vec<(f64, f64)> = scene
            .notes
            .iter()
            .filter_map(|n| Some((n.time, weight(n)?)))
            .collect();
        judged.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total_weight: f64 = judged.iter().map(|j| j.1).sum();
        if total_weight <= 0.0 {
            return Self {
                entries: Vec::new(),
                total: 0.0,
            };
        }
        let unit = POWER * SCORE_PER_POWER / total_weight;
        let bonus = |combo: usize| 1.0 + (combo / COMBO_BONUS_INTERVAL).min(COMBO_BONUS_STEPS) as f64 * COMBO_BONUS_STEP;
        let mut cumulative = 0.0;
        let mut entries = Vec::with_capacity(judged.len());
        for (i, &(at, w)) in judged.iter().enumerate() {
            cumulative += unit * w * bonus(i + 1);
            entries.push((at, cumulative));
        }
        Self {
            entries,
            total: cumulative,
        }
    }

    fn at(&self, time: f64) -> Play {
        if self.total <= 0.0 {
            return Play {
                combo: 0,
                score: 0,
                ratio: 0.0,
                since_last_hit: f64::INFINITY,
            };
        }
        let count = self.entries.partition_point(|&(at, _)| at <= time);
        let (now, since_last_hit) = if count == 0 {
            (0.0, f64::INFINITY)
        } else {
            let (last_t, score) = self.entries[count - 1];
            (score, (time - last_t).max(0.0))
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "score is non-negative and bounded"
        )]
        let score = now as u32;
        Play {
            combo: u32::try_from(count).unwrap_or(u32::MAX),
            score,
            ratio: now / self.total,
            since_last_hit,
        }
    }
}

pub(super) fn pieces(skin: &SekaiSkin, scores: &ScoreTable, time: f64, aspect: f32) -> Vec<Piece> {
    let play = scores.at(time);
    let mut out = Vec::with_capacity(PIECE_CAPACITY);
    life(skin, &mut out, [HALF_HEIGHT * aspect, HALF_HEIGHT]);
    score(skin, &mut out, [-HALF_HEIGHT * aspect, HALF_HEIGHT], &play);
    combo(skin, &mut out, play.combo, play.since_last_hit);
    out
}

fn life(skin: &SekaiSkin, out: &mut Vec<Piece>, anchor: [f32; 2]) {
    let at = |x: f32, y: f32| [anchor[0] + x, anchor[1] + y];
    sliced(
        out,
        skin.get(skin::HUD_LIFE_BASE),
        at(life_layout::BASE_X, life_layout::BASE_Y),
        life_layout::BASE_SIZE,
        life_layout::BASE_CAPS,
        WHITE,
    );
    simple(out, skin.get(skin::HUD_PAUSE), at(life_layout::PAUSE_X, life_layout::PAUSE_Y), 1.0, WHITE);
    sliced(
        out,
        skin.get(skin::HUD_GAUGE_BASE),
        at(life_layout::GAUGE_X, life_layout::GAUGE_Y),
        life_layout::GAUGE_SIZE,
        life_layout::GAUGE_CAPS,
        WHITE,
    );
    simple(out, skin.get(skin::HUD_HEART), at(life_layout::HEART_X, life_layout::HEART_Y), 1.0, WHITE);
    tiled(
        out,
        skin.get(skin::HUD_LIFE_BAR),
        at(life_layout::BAR_LEFT, life_layout::GAUGE_Y),
        life_layout::GAUGE_SIZE,
        life_layout::GAUGE_CAPS,
    );
    digits(
        skin,
        out,
        LIFE,
        life_layout::DIGIT_PLACES,
        at(life_layout::DIGITS_X, life_layout::DIGITS_Y),
        life_layout::DIGIT_SCALE,
        life_layout::DIGIT_STEP,
        |_| (WHITE, WHITE),
    );
}

fn score(skin: &SekaiSkin, out: &mut Vec<Piece>, anchor: [f32; 2], play: &Play) {
    let at = |x: f32, y: f32| [anchor[0] + x, anchor[1] + y];
    sliced(
        out,
        skin.get(skin::HUD_SCORE_BASE),
        at(score_layout::BASE_X, score_layout::BASE_Y),
        score_layout::BASE_SIZE,
        score_layout::BASE_CAPS,
        WHITE,
    );
    sliced(
        out,
        skin.get(skin::HUD_GAUGE_BASE),
        at(score_layout::GAUGE_X, score_layout::GAUGE_Y),
        score_layout::GAUGE_SIZE,
        score_layout::GAUGE_CAPS,
        WHITE,
    );
    let fill = gauge_fill(play.ratio) * GAUGE_WIDTH;
    if fill > 0.0 {
        tiled(
            out,
            skin.get(skin::HUD_SCORE_BAR),
            at(GAUGE_LEFT, score_layout::GAUGE_Y),
            [fill, score_layout::BAR_HEIGHT],
            [0.0, 0.0],
        );
    }
    for (x, letter) in MARKS
        .into_iter()
        .zip([skin::HUD_C, skin::HUD_B, skin::HUD_A, skin::HUD_S])
    {
        simple(out, skin.get(letter), at(x, score_layout::MARK_LETTER_Y), 1.0, WHITE);
        let [lx, ly] = at(x + score_layout::MARK_LINE_OFFSET_X, score_layout::MARK_LINE_Y);
        let half = [LINE_PIXELS / PIXELS_PER_UNIT * score_layout::MARK_LINE_SCALE_X / 2.0, LINE_PIXELS / PIXELS_PER_UNIT * score_layout::MARK_LINE_SCALE_Y / 2.0];
        out.push(Piece {
            sprite: None,
            rectangle: [lx - half[0], ly + half[1], lx + half[0], ly - half[1]],
            uv: FULL,
            color: WHITE,
            additive: false,
        });
        simple(out, skin.get(skin::HUD_MARK), at(x, score_layout::MARK_Y), 1.0, WHITE);
    }
    let shadow = score_layout::DIGIT_SHADOW_COLOR;
    let lead = score_layout::LEADING_ZERO_COLOR;
    let score = play.score.min(score_layout::LARGEST_SCORE);
    digits(
        skin,
        out,
        score,
        score_layout::DIGIT_PLACES,
        at(score_layout::DIGITS_X, score_layout::DIGITS_Y),
        score_layout::DIGIT_SCALE,
        score_layout::DIGIT_STEP * score_layout::DIGIT_SCALE,
        |i| {
            (
                shadow,
                if i > 0 && score < 10_u32.pow(i) {
                    lead
                } else {
                    WHITE
                },
            )
        },
    );
    let [bx, by] = at(score_layout::RANK_BOX_X, score_layout::RANK_BOX_Y);
    let half = [LINE_PIXELS / PIXELS_PER_UNIT * score_layout::RANK_BOX_SCALE_X / 2.0, LINE_PIXELS / PIXELS_PER_UNIT * score_layout::RANK_BOX_SCALE_Y / 2.0];
    out.push(Piece {
        sprite: None,
        rectangle: [bx - half[0], by + half[1], bx + half[0], by - half[1]],
        uv: FULL,
        color: score_layout::RANK_BOX_COLOR,
        additive: false,
    });
    let rank = THRESHOLDS.iter().filter(|&&t| play.ratio >= t).count();
    if play.score > 0 {
        let letter = [
            skin::HUD_RANK_D,
            skin::HUD_RANK_C,
            skin::HUD_RANK_B,
            skin::HUD_RANK_A,
            skin::HUD_RANK_S,
        ][rank];
        simple(out, skin.get(letter), at(score_layout::RANK_LETTER_X, score_layout::RANK_LETTER_Y), 1.0, WHITE);
    }
    simple(
        out,
        skin.get(skin::HUD_RANK_LABEL),
        at(score_layout::RANK_LABEL_X, score_layout::RANK_LABEL_Y),
        1.0,
        RANK_COLORS[rank],
    );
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
fn combo(skin: &SekaiSkin, out: &mut Vec<Piece>, combo: u32, since_last_hit: f64) {
    if combo == 0 {
        return;
    }
    let pop = if since_last_hit < combo_layout::POP_DURATION {
        1.0 + combo_layout::POP_GROWTH * (1.0 - (since_last_hit / combo_layout::POP_DURATION) as f32)
    } else {
        1.0
    };
    let glow_a = if since_last_hit < combo_layout::GLOW_DURATION {
        combo_layout::GLOW_ALPHA + combo_layout::GLOW_HIT_ALPHA * (1.0 - (since_last_hit / combo_layout::GLOW_DURATION) as f32)
    } else {
        combo_layout::GLOW_ALPHA
    };
    simple_pixels_per_unit_blend(
        out,
        skin.get(skin::HUD_COMBO_GLOW),
        combo_layout::LABEL_POSITION,
        pop,
        PIXELS_PER_UNIT,
        [1.0, 1.0, 1.0, glow_a],
        true,
    );
    simple(out, skin.get(skin::HUD_COMBO), combo_layout::LABEL_POSITION, 1.0, WHITE);
    let text = combo.to_string();
    let count = text.len() as f32;
    for (i, ch) in text.bytes().enumerate() {
        let x = combo_layout::DIGITS_X + (i as f32 - (count - 1.0) / 2.0) * COMBO_ADVANCE * pop;
        simple(
            out,
            skin.get(skin::COMBO_DIGITS[usize::from(ch - b'0')]),
            [x, combo_layout::DIGITS_Y],
            pop,
            WHITE,
        );
    }
}

#[expect(
    clippy::cast_precision_loss,
    clippy::too_many_arguments,
    reason = "slot indices are single digits"
)]
fn digits(
    skin: &SekaiSkin,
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
        simple_pixels_per_unit(
            out,
            skin.get(skin::DIGIT_SHADOWS[digit(i)]),
            slot(i),
            scale,
            DIGIT_PIXELS_PER_UNIT,
            tint(i).0,
        );
    }
    for i in 0..places {
        simple_pixels_per_unit(
            out,
            skin.get(skin::DIGITS[digit(i)]),
            slot(i),
            scale,
            DIGIT_PIXELS_PER_UNIT,
            tint(i).1,
        );
    }
}

const WHITE: [f32; 4] = [1.0; 4];
const FULL: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

#[expect(
    clippy::cast_precision_loss,
    reason = "sprite sizes are far below 2^24"
)]
fn size(sprite: &Sprite) -> [f32; 2] {
    let (w, h) = sprite.pixels().dimensions();
    [w as f32, h as f32]
}

fn simple(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    scale: f32,
    color: [f32; 4],
) {
    simple_pixels_per_unit(out, sprite, at, scale, PIXELS_PER_UNIT, color);
}

fn simple_pixels_per_unit(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    scale: f32,
    pixels_per_unit: f32,
    color: [f32; 4],
) {
    simple_pixels_per_unit_blend(out, sprite, at, scale, pixels_per_unit, color, false);
}

fn simple_pixels_per_unit_blend(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    scale: f32,
    pixels_per_unit: f32,
    color: [f32; 4],
    additive: bool,
) {
    let Some(sprite) = sprite else { return };
    let [w, h] = size(sprite).map(|s| s / pixels_per_unit * scale / 2.0);
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rectangle: [at[0] - w, at[1] + h, at[0] + w, at[1] - h],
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
    let [l, r] = caps.map(|c| c / PIXELS_PER_UNIT);
    let [top, bottom] = [at[1] + extent[1] / 2.0, at[1] - extent[1] / 2.0];
    let right = left + extent[0];
    let [ul, ur] = [caps[0] / width, 1.0 - caps[1] / width];
    for (x0, x1, u0, u1) in [
        (left, left + l, 0.0, ul),
        (left + l, right - r, ul, ur),
        (right - r, right, ur, 1.0),
    ] {
        if x1 > x0 {
            out.push(Piece {
                sprite: Some(Arc::clone(sprite)),
                rectangle: [x0, top, x1, bottom],
                uv: [u0, 0.0, u1, 1.0],
                color,
                additive: false,
            });
        }
    }
}

fn tiled(
    out: &mut Vec<Piece>,
    sprite: Option<&Arc<Sprite>>,
    at: [f32; 2],
    extent: [f32; 2],
    caps: [f32; 2],
) {
    let Some(sprite) = sprite else { return };
    let width = size(sprite)[0];
    let [l, r] = caps.map(|c| c / PIXELS_PER_UNIT);
    let [top, bottom] = [at[1] + extent[1] / 2.0, at[1] - extent[1] / 2.0];
    let (left, right) = (at[0], at[0] + extent[0]);
    if extent[0] < l + r {
        let u = (extent[0] * PIXELS_PER_UNIT / width).min(1.0);
        out.push(Piece {
            sprite: Some(Arc::clone(sprite)),
            rectangle: [left, top, right, bottom],
            uv: [0.0, 0.0, u, 1.0],
            color: WHITE,
            additive: false,
        });
        return;
    }
    let ul = caps[0] / width;
    let middle = ((right - r - (left + l)) * PIXELS_PER_UNIT / width).min(1.0 - ul - caps[1] / width);
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rectangle: [left, top, left + l, bottom],
        uv: [0.0, 0.0, ul, 1.0],
        color: WHITE,
        additive: false,
    });
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rectangle: [left + l, top, right - r, bottom],
        uv: [ul, 0.0, ul + middle, 1.0],
        color: WHITE,
        additive: false,
    });
    out.push(Piece {
        sprite: Some(Arc::clone(sprite)),
        rectangle: [right - r, top, right, bottom],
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
        let note = |i: u32| sekai_charting::scene::Note {
            entity: 0,
            ty: sekai_charting::kinds::NoteType::default(),
            beat: 0.0,
            time: f64::from(i),
            lane: 0.0,
            size: 1.0,
            direction: sekai_charting::kinds::Direction::default(),
            style: sekai_charting::kinds::Style::default(),
            segment: sekai_charting::kinds::Segment::default(),
            segment_alpha: 1.0,
            ease: sekai_charting::ease::Ease::default(),
            group: None,
            stage: None,
            attached: false,
        };
        let scene = Scene {
            notes: (0..200).map(note).collect(),
            ..Scene::default()
        };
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
        let skin = skin::current();
        let (w, h) = (1280_u32, 720_u32);
        let aspect = w as f32 / h as f32;
        let mut image = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 255]));
        let mut blit = |sprite: Option<&Sprite>,
                        [l, t, r, b]: [f32; 4],
                        [u0, v0, u1, v1]: [f32; 4],
                        c: [f32; 4]| {
            let px = |x: f32| (x * 0.5 + 0.5) * w as f32;
            let py = |y: f32| (0.5 - y * 0.5) * h as f32;
            let (x0, x1, y0, y1) = (px(l), px(r), py(t), py(b));
            for y in (y0.max(0.0) as u32)..(y1.min(h as f32) as u32) {
                for x in (x0.max(0.0) as u32)..(x1.min(w as f32) as u32) {
                    let fx = (x as f32 + 0.5 - x0) / (x1 - x0);
                    let fy = (y as f32 + 0.5 - y0) / (y1 - y0);
                    let mut s = [255.0_f32; 4];
                    if let Some(sprite) = sprite {
                        let p = sprite.pixels();
                        let tx = ((u0 + fx * (u1 - u0)) * p.width() as f32)
                            .clamp(0.0, p.width() as f32 - 1.0)
                            as u32;
                        let ty = ((v0 + fy * (v1 - v0)) * p.height() as f32)
                            .clamp(0.0, p.height() as f32 - 1.0)
                            as u32;
                        s = p.get_pixel(tx, ty).0.map(f32::from);
                    }
                    let a = s[3] / 255.0 * c[3];
                    let d = image.get_pixel_mut(x, y);
                    for i in 0..3 {
                        d.0[i] = (f32::from(d.0[i]) * (1.0 - a) + s[i] * c[i] * a) as u8;
                    }
                }
            }
        };
        for (sprite, [l, t, r, b], tint) in super::super::stage::backdrop(&skin, None) {
            blit(
                Some(&sprite),
                [l / aspect, t, r / aspect, b],
                [0.0, 0.0, 1.0, 1.0],
                tint,
            );
        }
        let unit = [HALF_HEIGHT * aspect, HALF_HEIGHT];
        let scores = ScoreTable::build(scene);
        for p in pieces(&skin, &scores, time, aspect) {
            let [l, t, r, b] = p.rectangle;
            blit(
                p.sprite.as_deref(),
                [l / unit[0], t / unit[1], r / unit[0], b / unit[1]],
                p.uv,
                p.color,
            );
        }
        let mut path = std::env::temp_dir();
        path.push(name);
        image.save(path).expect("the render must save");
    }
}
