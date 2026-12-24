//! The editing timeline: a vertical lane chart of notes, slides, tempo and timescale marks.
//!
//! It is drawn as the CHUNITHM chart view draws its own (see [`crate::timeline`]): the same
//! black field and grid colours, bar numbers and meters left of the lanes, tempo and timescale
//! labels in columns right of them, and the red cursor line. The field is as wide as the
//! CHUNITHM field and centred, since Project SEKAI has no AIR side view to sit beside.

// Rust guideline compliant 2026-10-09

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{
    App, BorderStyle, Bounds, ContentMask, Hsla, PathBuilder, Pixels, Point, Rgba, TextAlign,
    TextRun, Window, fill, font, point, px, quad,
};
use sekai_charting::ease::lerp;
use sekai_charting::frame::{note_color, segment_color, style_color};
use sekai_charting::kinds::{Action, NoteType};
use sekai_charting::scene::{Bpm, Note, Scene};
use sekai_charting::slide;
use sekai_charting::timing::DEFAULT_METER;

use super::grid::{Grid, HALF_LANES};
use super::skin;
use crate::fonts::UI_FONT;
use crate::i18n;
use crate::palette::{self, colorref};

/// Width of the view the field is laid out for, as the CHUNITHM view lays out its own.
const BASE_WIDTH: f64 = 400.0;
/// What the field is narrower than [`BASE_WIDTH`] by.
const FIELD_INSET: f64 = 128.0;
/// Narrowest field of a narrow view.
const MIN_FIELD_WIDTH: f64 = 100.0;
/// Half-height of a note body in pixels.
const NOTE_HALF: f64 = 6.0;
/// Pieces a connector outline is drawn with.
const CONNECTOR_STEPS: usize = 16;
/// Label text size, the CHUNITHM view's.
const LABEL_SIZE: f32 = 12.0;
/// How far above its row the box of a label starts.
const LABEL_RISE: f64 = 16.0;
/// Gap between the right edge of a measure number and the lanes.
const BAR_NUMBER_GAP: f64 = 4.0;
/// Gap between the right edge of a meter and the lanes.
const SIGNATURE_GAP: f64 = 36.0;
/// Width of one column of event labels, right of the lanes.
const EVENT_COLUMN: f64 = 50.0;
/// Width of the right-aligned box of an event label.
const EVENT_LABEL_WIDTH: f64 = 46.0;
/// Height of the highlight behind a selected event label.
const SELECTED_LABEL_HEIGHT: f64 = 20.0;
/// Half size of the diamond that marks a camera key.
const CAMERA_HALF: f64 = 5.0;
/// Pixels per lane of a toolbar glyph, and the half-width of the note it draws.
const GLYPH_LANE: f64 = 12.0;
const GLYPH_SIZE: f64 = 1.0;
/// How much smaller a toolbar glyph draws than the timeline's note, to sit in a button as
/// the CHUNITHM note glyphs do.
const GLYPH_SCALE: f64 = 0.7;
/// How far a flick's arrow rises above the top of its note.
const ARROW_RISE: f64 = 14.0;
const ARROW_WIDTH: f64 = 16.0;
/// Lanes the timeline draws a line at.
const LANE_LINES: std::ops::RangeInclusive<i32> = -6_i32..=6;
/// Corner radius and border width of a note body in pixels.
const NOTE_CORNER_RADIUS: f32 = 3.0;
const NOTE_BORDER: f32 = 2.0;
/// Height of a trace body as a fraction of a note body's.
const TRACE_HEIGHT: f64 = 0.6;
/// How far a selected note's outline reaches past the note in pixels.
const SELECTION_OUTLINE: f64 = 2.0;
/// Opacity of a fake note.
const FAKE_ALPHA: f32 = 0.5;
/// Opacity of the note a click would place, and of the slide a drag would.
const GHOST_ALPHA: f32 = 0.45;
const GHOST_SLIDE_ALPHA: f32 = 0.25;
/// Opacity of a slide's band while its segment is active, and of any other band.
const ACTIVE_CONNECTOR_ALPHA: f32 = 0.34;
const INACTIVE_CONNECTOR_ALPHA: f32 = 0.22;
/// Opacity of the line along the middle of an inactive band.
const CONNECTOR_CENTRE_ALPHA: f32 = 0.8;
/// How far outside the view a note's row may lie and still be drawn, in pixels.
const NOTE_MARGIN: f64 = 20.0;
/// Index of the label column after the camera column.
const COLUMN_AFTER_CAMERAS: f64 = 3.0;
/// Gap between a note and its drawn arrow in pixels.
const ARROW_GAP: f64 = 4.0;
/// Half-width of a drawn arrow, and how far its tip moves sideways when it leans, in pixels.
const ARROW_HALF_WIDTH: f64 = 7.0;
const ARROW_LEAN: f64 = 7.0;
/// Half-width in lanes that a narrower note or slide is still clicked with.
const SMALLEST_CLICK_SIZE: f64 = 0.4;
/// How far above or below, and beside, a note a click still hits it, in pixels.
const CLICK_SLACK_Y: f64 = 3.0;
const CLICK_SLACK_X: f64 = 2.0;
/// Rounding error allowed where beats and measures are counted.
const COUNT_TOLERANCE: f64 = 1e-9;
/// Largest beat difference of timescale changes that share one label.
const SAME_BEAT_TOLERANCE: f64 = 1e-6;


/// A note to draw translucent where a click would place it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Ghost {
    /// Type to place.
    pub ty: NoteType,
    /// Beat.
    pub beat: f64,
    /// Lane.
    pub lane: f64,
    /// Half-width.
    pub size: f64,
    /// For a slide being dragged out: the tail's beat and lane.
    pub tail: Option<(f64, f64)>,
}

/// A timescale change as the timeline labels it.
#[derive(Debug, Clone)]
pub(crate) struct ScaleMark {
    /// Entity index.
    pub entity: usize,
    /// Beat.
    pub beat: f64,
    /// Label, such as `×1.5`.
    pub label: String,
}

/// Everything one timeline frame shows.
#[derive(Debug)]
pub(crate) struct Marks {
    /// Resolved level.
    pub scene: Rc<Scene>,
    /// Timescale changes of every group.
    pub scales: Rc<Vec<ScaleMark>>,
    /// Camera keys: entity index and beat.
    pub cameras: Rc<Vec<(usize, f64)>>,
    /// Pixel mapping.
    pub grid: Grid,
    /// Selected entity indices.
    pub selection: HashSet<usize>,
    /// Playhead beat.
    pub cursor: f64,
    /// Placement preview.
    pub ghost: Option<Ghost>,
}

/// The grid for a timeline `width` by `height` pixels scrolled to `bottom` at `beat_px`.
///
/// The field is as wide as the CHUNITHM view's field, 272 pixels in any view at least 400 wide,
/// and centred.
#[must_use]
pub(crate) fn layout(width: f64, height: f64, bottom: f64, beat_px: f64) -> Grid {
    let field = (width.min(BASE_WIDTH) - FIELD_INSET).max(MIN_FIELD_WIDTH);
    Grid {
        bottom,
        beat_px,
        height,
        centre: (width / 2.0).floor(),
        lane_px: field / (2.0 * HALF_LANES),
    }
}

/// A CHUNITHM palette colour, opaque.
fn bgr(value: u32) -> Hsla {
    colorref(value, 1.0)
}

fn color(rgb: [f32; 3], alpha: f32) -> Hsla {
    Rgba {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        a: alpha,
    }
    .into()
}

/// Pixel geometry helper bound to the timeline's origin.
struct Painter<'w, 'c> {
    origin: Point<Pixels>,
    /// Device-independent pixels per painted unit.
    scale: f64,
    window: &'w mut Window,
    context: &'c mut App,
}

impl Painter<'_, '_> {
    fn at(&self, x: f64, y: f64) -> Point<Pixels> {
        point(
            self.origin.x + px((x * self.scale) as f32),
            self.origin.y + px((y * self.scale) as f32),
        )
    }

    fn rectangle(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Hsla) {
        let b = Bounds::from_corners(
            self.at(x0.min(x1), y0.min(y1)),
            self.at(x0.max(x1), y0.max(y1)),
        );
        self.window.paint_quad(fill(b, c));
    }

    fn sprite(&mut self, sprite: &skin::Sprite, rectangle: [f64; 4], alpha: f32) {
        let [l, t, r, b] = rectangle;
        let bounds = Bounds::from_corners(self.at(l, t), self.at(r, b));
        let width = f32::from(bounds.size.width) * self.window.scale_factor();
        self.window
            .paint_image(
                bounds,
                bounds,
                gpui::Corners::default(),
                sprite.image(alpha, width),
                0,
                false,
            )
            .ok();
    }

    fn note_box(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: Hsla, border: Option<Hsla>) {
        let b = Bounds::from_corners(self.at(x0, y0), self.at(x1, y1));
        let (w, bc) = border.map_or((0.0, c), |b| (NOTE_BORDER, b));
        self.window
            .paint_quad(quad(b, px(NOTE_CORNER_RADIUS), c, px(w), bc, BorderStyle::default()));
    }

    fn polygon(&mut self, points: &[(f64, f64)], c: Hsla) {
        let Some(&(x, y)) = points.first() else {
            return;
        };
        let mut builder = PathBuilder::fill();
        builder.move_to(self.at(x, y));
        for &(x, y) in &points[1..] {
            builder.line_to(self.at(x, y));
        }
        builder.close();
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, c);
        }
    }

    /// A label starting at `x`, or ending there when `right`, in the box that sits on row `y`.
    fn text(&mut self, text: String, x: f64, y: f64, c: Hsla, right: bool) {
        let run = TextRun {
            len: text.len(),
            font: font(UI_FONT),
            color: c,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = self
            .window
            .text_system()
            .shape_line(text.into(), px(LABEL_SIZE), &[run], None);
        let x = if right {
            x - f64::from(f32::from(line.width))
        } else {
            x
        };
        let origin = self.at(x, y - LABEL_RISE);
        // A label that cannot be rasterized is left out; the grid stays usable without it.
        line.paint(
            origin,
            px(LABEL_SIZE),
            TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }
}

/// Paints the timeline into `bounds`.
pub(crate) fn paint(bounds: Bounds<Pixels>, marks: &Marks, window: &mut Window, context: &mut App) {
    // Notes and labels near the edges must not spill over the surrounding panes.
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        paint_clipped(bounds, marks, window, context);
    });
}

#[expect(
    clippy::many_single_char_names,
    reason = "short names for painter, edges and theme"
)]
fn paint_clipped(bounds: Bounds<Pixels>, marks: &Marks, window: &mut Window, context: &mut App) {
    let grid = marks.grid;
    let width = f64::from(f32::from(bounds.size.width));
    let mut p = Painter {
        origin: bounds.origin,
        scale: 1.0,
        window,
        context,
    };
    p.rectangle(0.0, 0.0, width, grid.height, bgr(palette::BACKGROUND));
    let (l, r) = (grid.x(-HALF_LANES), grid.x(HALF_LANES));
    for lane in LANE_LINES {
        let x = grid.x(f64::from(lane)).floor();
        let c = bgr(if lane % 2 == 0 {
            palette::GRID_MAJOR
        } else {
            palette::GRID_MINOR
        });
        p.rectangle(x, 0.0, x + 1.0, grid.height, c);
    }
    paint_beats(&mut p, marks, l, r);
    paint_events(&mut p, marks, r);
    paint_connectors(&mut p, marks);
    let (low, high) = (grid.bottom - 1.0, grid.top() + 1.0);
    for note in marks
        .scene
        .notes
        .iter()
        .filter(|n| n.beat >= low && n.beat <= high)
    {
        let selected = marks.selection.contains(&note.entity);
        paint_note(
            &mut p,
            &grid,
            note.ty,
            note.beat,
            note.lane,
            note.size,
            NoteStyle::of(note, selected),
        );
    }
    if let Some(ghost) = marks.ghost {
        let style = NoteStyle {
            alpha: GHOST_ALPHA,
            selected: false,
            style: None,
            direction: 0,
        };
        if let Some((beat, lane)) = ghost.tail {
            let points = [
                (grid.x(ghost.lane - ghost.size), grid.y(ghost.beat)),
                (grid.x(lane - ghost.size), grid.y(beat)),
                (grid.x(lane + ghost.size), grid.y(beat)),
                (grid.x(ghost.lane + ghost.size), grid.y(ghost.beat)),
            ];
            p.polygon(
                &points,
                color(
                    segment_color(sekai_charting::kinds::Base::Normal).unwrap_or([1.0; 3]),
                    GHOST_SLIDE_ALPHA,
                ),
            );
            paint_note(&mut p, &grid, ghost.ty, beat, lane, ghost.size, style);
        }
        paint_note(
            &mut p, &grid, ghost.ty, ghost.beat, ghost.lane, ghost.size, style,
        );
    }
    let y = grid.y(marks.cursor).floor();
    p.rectangle(l, y, r + 1.0, y + 1.0, bgr(palette::CURSOR));
}

/// Bar and beat lines, with measure numbers and meters left of the lanes.
fn paint_beats(p: &mut Painter<'_, '_>, marks: &Marks, l: f64, r: f64) {
    let grid = marks.grid;
    let (bottom, top) = (grid.bottom.max(0.0), grid.top());
    // Measures follow each tempo change's meter from its beat.
    let bpms = &marks.scene.bpms;
    let mut measure = 1_u32;
    let mut previous_meter = None;
    for (i, bpm) in bpms.iter().enumerate() {
        let end = bpms.get(i + 1).map_or(f64::INFINITY, |b| b.beat);
        let meter = if bpm.meter > 0.0 { bpm.meter } else { DEFAULT_METER };
        // A meter is labelled where it starts, as the CHUNITHM view labels a time signature.
        let mut starts_meter = previous_meter != Some(meter);
        previous_meter = Some(meter);
        let mut at = bpm.beat;
        while at < end && at <= top {
            if at >= bottom - meter {
                let y = grid.y(at).floor();
                p.rectangle(l, y, r + 1.0, y + 1.0, bgr(palette::BAR_LINE));
                p.text(
                    measure.to_string(),
                    l - BAR_NUMBER_GAP,
                    y,
                    bgr(palette::FOREGROUND),
                    true,
                );
                if starts_meter {
                    p.text(
                        format!("{}/4", trim(meter)),
                        l - SIGNATURE_GAP,
                        y,
                        bgr(palette::SIGNATURE),
                        true,
                    );
                }
                let mut beat = at + 1.0;
                while beat < (at + meter).min(end) - COUNT_TOLERANCE {
                    let y = grid.y(beat).floor();
                    p.rectangle(l, y, r + 1.0, y + 1.0, bgr(palette::GRID_MAJOR));
                    beat += 1.0;
                }
            }
            starts_meter = false;
            measure += 1;
            at += meter;
        }
        if at > top {
            break;
        }
    }
}

/// Tempo and timescale labels and camera keys, each in its column right of the lanes.
#[expect(
    clippy::many_single_char_names,
    reason = "short names for painter, edges and geometry"
)]
fn paint_events(p: &mut Painter<'_, '_>, marks: &Marks, r: f64) {
    let grid = marks.grid;
    let visible = |beat: f64| beat >= grid.bottom - 1.0 && beat <= grid.top() + 1.0;
    let column = |index: f64| r + index * EVENT_COLUMN;
    let highlight = colorref(palette::SELECTION, palette::SELECTION_FILL_ALPHA);
    for bpm in marks.scene.bpms.iter().filter(|b| visible(b.beat)) {
        let y = grid.y(bpm.beat).floor();
        p.text(
            format!("{:.2}", bpm.bpm),
            column(0.0) + EVENT_LABEL_WIDTH,
            y,
            bgr(palette::BPM),
            true,
        );
        p.rectangle(r, y, column(1.0), y + 1.0, bgr(palette::BPM));
    }
    // Changes that share a beat (common at beat 0 across groups) get one label.
    let shown: Vec<&ScaleMark> = marks.scales.iter().filter(|m| visible(m.beat)).collect();
    for run in shown.chunk_by(|a, b| (a.beat - b.beat).abs() < SAME_BEAT_TOLERANCE) {
        let picked = run.iter().find(|m| marks.selection.contains(&m.entity));
        let mark = picked.unwrap_or(&run[0]);
        let y = grid.y(mark.beat).floor();
        let (left, right) = (column(1.0), column(2.0));
        if picked.is_some() {
            p.rectangle(left, y - SELECTED_LABEL_HEIGHT, right, y, highlight);
        }
        let label = if run.len() > 1 {
            format!("{} +{}", mark.label, run.len() - 1)
        } else {
            mark.label.clone()
        };
        p.text(
            label,
            left + EVENT_LABEL_WIDTH,
            y,
            bgr(palette::SCROLL_SPEED),
            true,
        );
        p.rectangle(r, y, right, y + 1.0, bgr(palette::SCROLL_SPEED));
    }
    for &(c, beat) in marks.cameras.iter() {
        if !visible(beat) {
            continue;
        }
        let y = grid.y(beat).floor();
        let x = column(2.0) + 2.0 * CAMERA_HALF;
        let h = CAMERA_HALF;
        if marks.selection.contains(&c) {
            p.rectangle(
                x - 2.0 * h,
                y - SELECTED_LABEL_HEIGHT,
                column(COLUMN_AFTER_CAMERAS) + EVENT_COLUMN,
                y,
                highlight,
            );
        }
        let tone = bgr(palette::FOREGROUND);
        p.polygon(&[(x, y - h), (x + h, y), (x, y + h), (x - h, y)], tone);
        p.text(
            i18n::ui("Camera", "カメラ").to_owned(),
            x + 2.0 * h,
            y,
            tone,
            false,
        );
    }
}

/// Paints the note `note_type` places as a toolbar glyph, centred in `bounds`: drawn as the
/// timeline draws the note, so the note palette shows what a click places.
pub(crate) fn paint_glyph(bounds: Bounds<Pixels>, note_type: NoteType, window: &mut Window, context: &mut App) {
    let (width, height) = (
        f64::from(f32::from(bounds.size.width)) / GLYPH_SCALE,
        f64::from(f32::from(bounds.size.height)) / GLYPH_SCALE,
    );
    let skin = skin::current();
    let rise = if note_type.action.is_flick() {
        skin.arrow(note_type.critical)
            .map_or(0.0, |a| a.aspect() * ARROW_WIDTH / 2.0)
    } else {
        0.0
    };
    let grid = Grid {
        bottom: 0.0,
        beat_px: 1.0,
        height: (height / 2.0 + rise).round(),
        centre: width / 2.0,
        lane_px: GLYPH_LANE,
    };
    let mut p = Painter {
        origin: bounds.origin,
        scale: GLYPH_SCALE,
        window,
        context,
    };
    let style = NoteStyle {
        alpha: if note_type.fake { FAKE_ALPHA } else { 1.0 },
        selected: false,
        style: None,
        direction: 0,
    };
    paint_note(&mut p, &grid, note_type, 0.0, 0.0, GLYPH_SIZE, style);
}

/// The measure and the beat in it at `beat`, both from 1, as the timeline numbers them: each
/// tempo change starts a measure of its meter.
#[must_use]
pub(crate) fn measure_at(bpms: &[Bpm], beat: f64) -> (u32, u32) {
    let mut measure = 1_u32;
    let mut start = 0.0;
    let mut meter = DEFAULT_METER;
    for (i, bpm) in bpms.iter().enumerate() {
        (start, meter) = (bpm.beat, if bpm.meter > 0.0 { bpm.meter } else { DEFAULT_METER });
        let Some(end) = bpms.get(i + 1).map(|b| b.beat).filter(|&end| beat >= end) else {
            break;
        };
        measure += ((end - start) / meter - COUNT_TOLERANCE).ceil().max(0.0) as u32;
    }
    let into = (beat - start).max(0.0);
    let whole = (into / meter + COUNT_TOLERANCE).floor();
    (
        measure + whole as u32,
        ((into - whole * meter) + COUNT_TOLERANCE).floor() as u32 + 1,
    )
}

/// Short decimal text: integers without a fraction, others to three places.
pub(crate) fn trim(value: f64) -> String {
    let text = format!("{value:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn paint_connectors(p: &mut Painter<'_, '_>, marks: &Marks) {
    let grid = marks.grid;
    let scene: &Scene = &marks.scene;
    let (low, high) = (grid.bottom, grid.top());
    for c in &scene.slides.connectors {
        let (Some(head), Some(tail)) = (scene.note(c.head), scene.note(c.tail)) else {
            continue;
        };
        if tail.beat < low || head.beat > high {
            continue;
        }
        let Some(segment_note) = scene.note(c.segment_head) else {
            continue;
        };
        let segment = segment_note.segment;
        let Some(rgb) = style_color(segment.style()).or(segment_color(segment.base())) else {
            continue;
        };
        let alpha = if segment.is_active() { ACTIVE_CONNECTOR_ALPHA } else { INACTIVE_CONNECTOR_ALPHA } * segment_note.segment_alpha as f32;
        let outline = outline(scene, head, tail);
        let mut points: Vec<(f64, f64)> = outline
            .iter()
            .map(|&(b, lane, size)| (grid.x(lane - size), grid.y(b)))
            .collect();
        points.extend(
            outline
                .iter()
                .rev()
                .map(|&(b, lane, size)| (grid.x(lane + size), grid.y(b))),
        );
        p.polygon(&points, color(rgb, alpha));
        if !segment.is_active() {
            let centre: Vec<(f64, f64)> = outline
                .iter()
                .map(|&(b, lane, _)| (grid.x(lane), grid.y(b)))
                .collect();
            for pair in centre.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                p.polygon(
                    &[
                        (a.0 - 1.0, a.1),
                        (b.0 - 1.0, b.1),
                        (b.0 + 1.0, b.1),
                        (a.0 + 1.0, a.1),
                    ],
                    color(rgb, CONNECTOR_CENTRE_ALPHA),
                );
            }
        }
    }
}

/// Beat, lane and half-width along a connector, eased as the engine eases it.
fn outline(scene: &Scene, head: &Note, tail: &Note) -> Vec<(f64, f64, f64)> {
    (0..=CONNECTOR_STEPS)
        .map(|k| {
            #[expect(clippy::cast_precision_loss, reason = "step counts are small")]
            let beat = lerp(head.beat, tail.beat, k as f64 / CONNECTOR_STEPS as f64);
            let time = scene.tempo.time(beat);
            let (_, f) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), time);
            (
                beat,
                lerp(head.lane, tail.lane, f),
                lerp(head.size, tail.size, f).max(0.0),
            )
        })
        .collect()
}

/// How one note is drawn.
#[derive(Debug, Clone, Copy)]
struct NoteStyle {
    alpha: f32,
    selected: bool,
    style: Option<[f32; 3]>,
    direction: i8,
}

impl NoteStyle {
    fn of(note: &Note, selected: bool) -> Self {
        let lean = note.direction.lean();
        Self {
            alpha: if note.ty.fake { FAKE_ALPHA } else { 1.0 },
            selected,
            style: style_color(note.style),
            direction: if note.direction.is_down() {
                -2 - lean.signum()
            } else {
                lean
            },
        }
    }
}

#[expect(
    clippy::many_single_char_names,
    reason = "short names for painter, geometry and style"
)]
fn paint_note(
    p: &mut Painter<'_, '_>,
    grid: &Grid,
    note_type: NoteType,
    beat: f64,
    lane: f64,
    size: f64,
    s: NoteStyle,
) {
    let y = grid.y(beat);
    if y < -NOTE_MARGIN || y > grid.height + NOTE_MARGIN {
        return;
    }
    let rgb = s.style.unwrap_or_else(|| note_color(note_type));
    let c = color(rgb, s.alpha);
    let border = s.selected.then(|| bgr(palette::HIGHLIGHT));
    let (x0, x1) = (grid.x(lane - size), grid.x(lane + size));
    let xc = grid.x(lane);
    let skin = skin::current();
    let sprite = skin.body(note_type).filter(|_| s.style.is_none());
    match note_type.action {
        Action::Tick | Action::HiddenTick | Action::HiddenDamageTick => {
            let h = NOTE_HALF + 1.0;
            if let Some(b) = border {
                p.polygon(
                    &[
                        (xc, y - h - SELECTION_OUTLINE),
                        (xc + h + SELECTION_OUTLINE, y),
                        (xc, y + h + SELECTION_OUTLINE),
                        (xc - h - SELECTION_OUTLINE, y),
                    ],
                    b,
                );
            }
            if let Some(sprite) = sprite {
                p.sprite(sprite, [xc - h, y - h, xc + h, y + h], s.alpha);
                return;
            }
            p.polygon(&[(xc, y - h), (xc + h, y), (xc, y + h), (xc - h, y)], c);
        }
        Action::Anchor => {
            let h = NOTE_HALF - 1.0;
            let ring = border.unwrap_or(c);
            p.note_box(
                xc - h,
                y - h,
                xc + h,
                y + h,
                gpui::transparent_black(),
                Some(ring),
            );
        }
        action => {
            let h = if action.is_trace() {
                NOTE_HALF * TRACE_HEIGHT
            } else {
                NOTE_HALF
            };
            if let Some(sprite) = sprite {
                if let Some(b) = border {
                    p.note_box(
                        x0 - 1.0,
                        y - h - SELECTION_OUTLINE,
                        x1 + 1.0,
                        y + h + SELECTION_OUTLINE,
                        gpui::transparent_black(),
                        Some(b),
                    );
                }
                p.sprite(sprite, [x0 + 1.0, y - h, x1 - 1.0, y + h], s.alpha);
            } else {
                p.note_box(x0 + 1.0, y - h, x1 - 1.0, y + h, c, border);
            }
            if action.is_flick()
                && s.direction == 0
                && s.style.is_none()
                && let Some(arrow) = skin.arrow(note_type.critical)
            {
                let half = ARROW_WIDTH / 2.0;
                p.sprite(
                    arrow,
                    [
                        xc - half,
                        y - h - arrow.aspect() * ARROW_WIDTH,
                        xc + half,
                        y - h,
                    ],
                    s.alpha,
                );
            } else if action.is_flick() {
                paint_arrow(p, xc, y - h, s.direction, color(rgb, s.alpha));
            }
        }
    }
}

/// A flick arrow above a note: `direction` -1/0/1 lean up, -3..-1 lean down.
fn paint_arrow(p: &mut Painter<'_, '_>, x: f64, top: f64, direction: i8, c: Hsla) {
    let (down, lean) = if direction <= -2 {
        (true, f64::from(-direction - 2))
    } else {
        (false, f64::from(direction))
    };
    let (base, tip) = if down {
        (top - ARROW_RISE, top - ARROW_GAP)
    } else {
        (top - ARROW_GAP, top - ARROW_RISE)
    };
    p.polygon(
        &[(x - ARROW_HALF_WIDTH, base), (x + ARROW_HALF_WIDTH, base), (x + lean * ARROW_LEAN, tip)],
        c,
    );
}

/// The entity index of the topmost note under pixel (`x`, `y`).
#[must_use]
pub(crate) fn hit(scene: &Scene, grid: &Grid, x: f64, y: f64) -> Option<usize> {
    scene
        .notes
        .iter()
        .rev()
        .find(|n| {
            let delta_y = (grid.y(n.beat) - y).abs();
            let half = n.size.max(SMALLEST_CLICK_SIZE);
            delta_y <= NOTE_HALF + CLICK_SLACK_Y
                && x >= grid.x(n.lane - half) - CLICK_SLACK_X
                && x <= grid.x(n.lane + half) + CLICK_SLACK_X
        })
        .map(|n| n.entity)
}

/// The head entity of the slide connector under pixel (`x`, `y`).
#[must_use]
pub(crate) fn connector_hit(scene: &Scene, grid: &Grid, x: f64, y: f64) -> Option<usize> {
    let beat = grid.beat(y);
    scene.slides.connectors.iter().find_map(|c| {
        let (head, tail) = (scene.note(c.head)?, scene.note(c.tail)?);
        if beat < head.beat || beat > tail.beat || head.beat >= tail.beat {
            return None;
        }
        let time = scene.tempo.time(beat);
        let (_, f) = slide::fractions(head.ease, (head.time, 0.0), (tail.time, 1.0), time);
        let lane = lerp(head.lane, tail.lane, f);
        let size = lerp(head.size, tail.size, f).max(SMALLEST_CLICK_SIZE);
        let l = grid.lane(x);
        (l >= lane - size && l <= lane + size).then_some(c.head)
    })
}

/// Lane and half-width of the slide starting at connector head `head` at `beat`.
#[must_use]
pub(crate) fn connector_span(scene: &Scene, head: usize, beat: f64) -> Option<(f64, f64)> {
    let c = scene.slides.connectors.iter().find(|c| c.head == head)?;
    let (head, tail) = (scene.note(c.head)?, scene.note(c.tail)?);
    let (_, f) = slide::fractions(
        head.ease,
        (head.time, 0.0),
        (tail.time, 1.0),
        scene.tempo.time(beat),
    );
    Some((lerp(head.lane, tail.lane, f), lerp(head.size, tail.size, f)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bpm(beat: f64, meter: f64) -> Bpm {
        Bpm {
            entity: 0,
            beat,
            bpm: 120.0,
            meter,
        }
    }

    #[test]
    fn the_field_is_as_wide_as_the_chunithm_field_and_centred() {
        let grid = layout(801.0, 600.0, 0.0, 96.0);
        let (l, r) = (grid.x(-HALF_LANES), grid.x(HALF_LANES));
        assert!((r - l - 272.0).abs() < 1e-9);
        assert!((l + r - 800.0).abs() < 1e-9);
        let narrow = layout(300.0, 600.0, 0.0, 96.0);
        assert!((narrow.x(HALF_LANES) - narrow.x(-HALF_LANES) - 172.0).abs() < 1e-9);
    }

    #[test]
    fn measures_follow_each_tempo_changes_meter() {
        assert_eq!(measure_at(&[], 0.0), (1, 1));
        assert_eq!(measure_at(&[bpm(0.0, 4.0)], 5.5), (2, 2));
        // Three bars of 4/4, then 3/4 from beat 12.
        let bpms = [bpm(0.0, 4.0), bpm(12.0, 3.0)];
        assert_eq!(measure_at(&bpms, 11.0), (3, 4));
        assert_eq!(measure_at(&bpms, 12.0), (4, 1));
        assert_eq!(measure_at(&bpms, 17.0), (5, 3));
        // A change mid-bar cuts that bar short; the next one starts at the change.
        let bpms = [bpm(0.0, 4.0), bpm(6.0, 4.0)];
        assert_eq!(measure_at(&bpms, 6.0), (3, 1));
    }
}
