//! The Waveform pane (`CPaneWaveform`): the music drawn along the chart's time axis.
//!
//! The pane shares the chart view's zoom and scroll, so time runs up the pane exactly as it
//! runs up the chart (`FUN_1400b4bb0`). It draws the bar and beat lines, the
//! music's amplitude across, the play line, and a line at the pointer. When zoomed out it
//! fills two envelopes, the clamped double mean and the RMS of each pixel row's samples; when
//! zoomed in it strokes the plain mean. See "Waveform" in `docs/rendering.md`.

// Rust guideline compliant 2026-10-09

#![expect(
    clippy::cast_precision_loss,
    reason = "pixel coordinates and sample indices are far below the 2^24 limit of f32"
)]

use gpui::{
    App, BorderStyle, Bounds, ContentMask, Corners, Edges, FontWeight, Hsla, PathBuilder, Pixels,
    Point, Window, fill, font, point, px, quad, rgb,
};
use lumina_audio::Waveform;
use chunithm_fumen::model::{Chart, TICKS_PER_BAR, Tick};

use crate::fonts::UI_FONT;
use crate::layout::{Layout, ViewState};
use crate::palette::{self, colorref};

/// The first zoom that strokes the mean instead of filling the envelopes.
const LINE_ZOOM: i32 = 8;
/// Margrete's tempo before the first BPM change.
const DEFAULT_BPM: f64 = 120.0;
/// Samples read per bucket before the reads are spread out (`step = bucket / 1024 + 1`).
const BUCKET_READS: i32 = 1024;
/// Outer envelope fill and the mean line (brush `+0x140`).
const ENVELOPE: u32 = 0xe6_5c07;
/// Inner, RMS envelope fill (brush `+0x148`).
const RMS: u32 = 0xed_aa6f;
/// The line at the pointer (brush `+0x150`).
const HOVER: u32 = 0xff_dec9;
/// Size of the bar numbers, from the text format "MS Gothic" 12.
const NUMBER_HEIGHT: f32 = 12.0;
/// Where a bar number sits from the pane's left edge and above its bar line.
const NUMBER_OFFSET: (f32, f32) = (5.0, 16.0);
/// The time signature before the first one of the chart.
const DEFAULT_SIGNATURE: (i32, i32) = (4, 4);
/// View heights the cached outline covers: the view and one more on either side.
const OVERSCAN_SPANS: i32 = 3;
/// Outlines drawn from: the low and high side of the outer and of the RMS envelope.
const OUTLINES: usize = 4;
/// Samples a bucket needs before it is read from the waveform's precomputed ranges.
const MIN_AGGREGATE_BUCKET: i32 = 64;
/// Bars of 4/4 in a quarter note, the unit of BPM.
const BARS_PER_QUARTER: f64 = 0.25;
const SECONDS_PER_MINUTE: f64 = 60.0;

/// The badge beside the hover line. Measures are in pixels, colours match [`crate::chrome::Hint`].
mod tooltip {
    pub const TEXT_SIZE: f32 = 11.0;
    pub const LINE_HEIGHT: f32 = 14.0;
    /// Top of the text in the badge.
    pub const TEXT_TOP: f32 = 4.0;
    /// Space left and right of the text.
    pub const PADDING: f32 = 7.0;
    pub const HEIGHT: f32 = 22.0;
    pub const RADIUS: f32 = 6.0;
    pub const MIN_WIDTH: f32 = 24.0;
    /// Least distance from the pane's sides and top.
    pub const MARGIN: f32 = 5.0;
    /// What the widest badge is narrower than the pane by.
    pub const MARGIN_BOTH_SIDES: f32 = 10.0;
    /// Least distance from the pane's bottom.
    pub const BOTTOM_MARGIN: f32 = 4.0;
    /// Distance from the hover line.
    pub const LINE_GAP: f32 = 5.0;
    pub const BACKGROUND: u32 = 0x1f20_25eb;
    pub const TEXT: u32 = 0xf4_f4f6;
    pub const BORDER_ALPHA: f32 = 0.14;
}

/// What the pane draws in one paint.
pub struct Scene<'a> {
    /// The chart whose bars and tempo place the music.
    pub chart: &'a Chart,
    /// Chart mutation version, used to invalidate the cached waveform outline.
    pub chart_version: u64,
    /// The decoded music, or `None` while it loads or when there is none.
    pub wave: Option<&'a Waveform>,
    /// Monotonic generation identifying the loaded waveform buffer.
    pub wave_generation: u64,
    /// The chart view's zoom.
    pub zoom: i32,
    /// The chart view's scroll.
    pub scroll: i32,
    /// Tick of the play line: the cursor, or the playback position while playing.
    pub line_tick: i32,
    /// The pointer's height in the pane, while it is over the pane.
    pub hover: Option<f32>,
    /// Tooltip label shown beside the hover line (time / BGM offset).
    pub tooltip: Option<&'a str>,
}

/// Key identifying the scroll-independent geometry inputs of a computed [`Trace`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct TraceKey {
    chart_version: u64,
    wave_generation: u64,
    bgm_offset_bits: u64,
    zoom: i32,
    width_bits: u32,
    height_bits: u32,
    extended_field: bool,
}

/// Cached overscanned waveform outline reused across hover, cursor, playhead, and smooth scroll
/// repaints (`3x` pane height around `cached_bottom_tick`, translated by exact Y delta per frame).
#[derive(Debug, Default)]
pub struct TraceCache {
    key: TraceKey,
    cached_bottom_tick: i32,
    cached_span: i32,
    trace: Option<Trace>,
}

impl TraceCache {
    /// Drops any cached outline polygons to release memory.
    pub fn clear(&mut self) {
        self.trace = None;
    }
}

/// Converts a window `y` coordinate over the waveform pane into its chart tick.
pub fn tick_at(
    bounds: Bounds<Pixels>,
    zoom: i32,
    scroll: i32,
    extended_field: bool,
    y: Pixels,
) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "pane sizes are small whole pixels"
    )]
    let state = ViewState {
        width: f32::from(bounds.size.width) as i32,
        height: f32::from(bounds.size.height) as i32,
        zoom,
        scroll,
        extended_field,
    };
    let layout = Layout::new(state);
    #[expect(clippy::cast_possible_truncation, reason = "local pixel coordinate")]
    layout.tick_at(f32::from(y - bounds.origin.y) as i32)
}

/// Paints the pane into `bounds`, reusing `cache` when only the playhead or hover line moved.
///
/// Everything is clipped to `bounds`: the lines of the last visible bar reach past the pane's top,
/// where they would cross the header.
pub fn paint(
    bounds: Bounds<Pixels>,
    scene: &Scene<'_>,
    cache: &mut TraceCache,
    window: &mut Window,
    context: &mut App,
) {
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        paint_contents(bounds, scene, cache, window, context);
    });
}

fn paint_contents(
    bounds: Bounds<Pixels>,
    scene: &Scene<'_>,
    cache: &mut TraceCache,
    window: &mut Window,
    context: &mut App,
) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    #[expect(
        clippy::cast_possible_truncation,
        reason = "pane sizes are small whole pixels"
    )]
    let state = ViewState {
        width: width as i32,
        height: height as i32,
        zoom: scene.zoom,
        scroll: scene.scroll,
        extended_field: scene.chart.metadata.extended_field,
    };
    let layout = Layout::new(state);
    let mut painter = Painter {
        origin: bounds.origin,
        width,
        window,
        context,
    };
    painter
        .window
        .paint_quad(fill(bounds, colorref(palette::BACKGROUND, 1.0)));
    painter.measures(scene.chart, &layout);
    if let Some(wave) = scene.wave.filter(|wave| !wave.is_empty()) {
        let key = TraceKey {
            chart_version: scene.chart_version,
            wave_generation: scene.wave_generation,
            bgm_offset_bits: scene.chart.metadata.bgm_offset.to_bits(),
            zoom: scene.zoom,
            width_bits: width.to_bits(),
            height_bits: height.to_bits(),
            extended_field: scene.chart.metadata.extended_field,
        };
        let covers_scroll = cache.trace.is_some()
            && cache.key == key
            && cache.cached_span == layout.span
            && (layout.bottom_tick - cache.cached_bottom_tick).abs() <= cache.cached_span;
        if !covers_scroll {
            let overscan_layout = Layout {
                height: layout.height.saturating_mul(OVERSCAN_SPANS),
                bottom_tick: layout.bottom_tick.saturating_sub(layout.span),
                span: layout.span.saturating_mul(OVERSCAN_SPANS),
                ..layout
            };
            cache.trace = Some(trace(
                scene.chart,
                wave,
                &overscan_layout,
                scene.zoom,
                width,
            ));
            cache.key = key;
            cache.cached_bottom_tick = layout.bottom_tick;
            cache.cached_span = layout.span;
        }
        if let Some(cached) = &cache.trace {
            let delta_y = (f64::from(layout.bottom_tick - cache.cached_bottom_tick)
                * f64::from(layout.height)
                / f64::from(layout.span)
                - f64::from(layout.height)) as f32;
            match cached {
                Trace::Envelope { outer, inner } => {
                    painter.polygon(outer, delta_y, colorref(ENVELOPE, 1.0));
                    painter.polygon(inner, delta_y, colorref(RMS, 1.0));
                }
                Trace::Mean(points) => {
                    painter.polyline(points, delta_y, colorref(ENVELOPE, 1.0));
                }
            }
        }
    }
    if layout.shows(scene.line_tick) {
        painter.hline(
            layout.y(scene.line_tick) as f32,
            colorref(palette::CURSOR, 1.0),
        );
    }
    if let Some(y) = scene.hover {
        painter.hline(y, colorref(HOVER, 1.0));
        if let Some(text) = scene.tooltip {
            painter.tooltip(text, y, height);
        }
    }
}

/// The music's outline in pane coordinates.
#[derive(Debug, PartialEq)]
enum Trace {
    /// Zoomed out: the double-mean polygon and the RMS polygon drawn over it.
    Envelope {
        outer: Vec<(f32, f32)>,
        inner: Vec<(f32, f32)>,
    },
    /// Zoomed in: the mean of each bucket, joined.
    Mean(Vec<(f32, f32)>),
}

/// One stretch of constant tempo and the samples it covers.
struct Segment {
    ticks: (i32, i32),
    samples: (i32, i32),
}

/// Sums over one bucket's samples.
#[derive(Default)]
struct Bucket {
    count: (u32, u32),
    sum: (f64, f64),
    squares: (f64, f64),
}

/// Lists the points of the music's outline (`FUN_1400b4bb0`).
///
/// The music is cut where the tempo changes. Each stretch is cut into buckets of as many
/// samples as one pixel row of it holds, and each bucket yields one point per outline.
fn trace(chart: &Chart, wave: &Waveform, layout: &Layout, zoom: i32, width: f32) -> Trace {
    let events = &chart.events;
    let offset = chart.metadata.bgm_offset;
    let index = |tick: i32| wave.index_at(events.seconds_at(Tick(tick)) - offset);
    let (low, high) = (index(layout.bottom_tick), index(layout.top_tick()));
    let length = i32::try_from(wave.len()).unwrap_or(i32::MAX);
    let x = |value: f64| width * 0.5 * value as f32 + width * 0.5;
    let mut lists: [Vec<(f32, f32)>; OUTLINES] = Default::default();
    let mut mean = Vec::new();
    for segment in segments(chart, wave, layout.top_tick(), length) {
        let (start, end) = segment.samples;
        if !(low <= end && start <= high && start < end) {
            continue;
        }
        let rows =
            layout.y_exact(f64::from(segment.ticks.0)) - layout.y_exact(f64::from(segment.ticks.1));
        #[expect(
            clippy::cast_possible_truncation,
            reason = "truncated to whole samples as Margrete does"
        )]
        // Margrete loops forever on an empty bucket; one sample is the least that advances.
        let bucket = ((f64::from(end - start) / rows) as i32).max(1);
        let step = bucket / BUCKET_READS + 1;
        let advance = (bucket + step - 1) / step * step;
        // Buckets wholly below the view hold nothing to draw; skipping them keeps the rest aligned.
        let mut j = start + (low - start).max(0) / advance * advance;
        let mut done = false;
        while j < end && !done {
            let bucket_end = (j + bucket).min(end);
            let mut sums = Bucket::default();
            let (mut lowest, mut highest) = (f64::INFINITY, f64::NEG_INFINITY);
            if bucket >= MIN_AGGREGATE_BUCKET && j >= low && j >= 0 && bucket_end <= high {
                let aggregate = wave.query_range(
                    j.unsigned_abs() as usize,
                    bucket_end.unsigned_abs() as usize,
                );
                lowest = f64::from(aggregate.min);
                highest = f64::from(aggregate.max);
                sums.count = (aggregate.negative_count, aggregate.positive_count);
                sums.sum = (aggregate.negative_sum, aggregate.positive_sum);
                sums.squares = (aggregate.negative_squared, aggregate.positive_squared);
                j = bucket_end;
            } else {
                let mut index = j;
                while index < bucket_end {
                    if index > high {
                        done = true;
                        break;
                    }
                    if index >= low && index >= 0 {
                        let value = f64::from(wave.sample(index.unsigned_abs() as usize));
                        lowest = lowest.min(value);
                        highest = highest.max(value);
                        if value >= 0.0 {
                            sums.count.1 += 1;
                            sums.sum.1 += value;
                            sums.squares.1 += value * value;
                        } else {
                            sums.count.0 += 1;
                            sums.sum.0 += value;
                            sums.squares.0 += value * value;
                        }
                    }
                    index += step;
                }
                j = index;
            }
            let (negative, positive) = (f64::from(sums.count.0), f64::from(sums.count.1));
            if negative + positive == 0.0 {
                continue;
            }
            let fraction = f64::from(j - start) / f64::from(end - start);
            let tick = f64::from(segment.ticks.0) * (1.0 - fraction)
                + f64::from(segment.ticks.1) * fraction;
            let y = layout.y_exact(tick).round() as f32;
            if zoom >= LINE_ZOOM {
                mean.push((x((sums.sum.0 + sums.sum.1) / (negative + positive)), y));
                continue;
            }
            let average = |sum: f64, count: f64| if count > 0.0 { sum / count } else { 0.0 };
            let rms = |squares: f64, count: f64| {
                if count > 0.0 {
                    (squares / count).sqrt()
                } else {
                    0.0
                }
            };
            let values = [
                (2.0 * average(sums.sum.1, positive)).min(highest),
                (2.0 * average(sums.sum.0, negative)).max(lowest),
                rms(sums.squares.1, positive).min(highest),
                (-rms(sums.squares.0, negative)).max(lowest),
            ];
            for (list, value) in lists.iter_mut().zip(values) {
                list.push((x(value), y));
            }
        }
        if done {
            break;
        }
    }
    if zoom >= LINE_ZOOM {
        return Trace::Mean(mean);
    }
    let [mut outer, negative, mut inner, negative_rms] = lists;
    outer.extend(negative.into_iter().rev());
    inner.extend(negative_rms.into_iter().rev());
    Trace::Envelope { outer, inner }
}

/// The stretches of constant tempo up to `top_tick`, with the samples each covers.
///
/// The seconds of each tempo change add up as in `FUN_140048b30`, from 120 BPM at tick 0.
fn segments(chart: &Chart, wave: &Waveform, top_tick: i32, length: i32) -> Vec<Segment> {
    let offset = chart.metadata.bgm_offset;
    let bars_per_second = |bpm: f64| bpm * BARS_PER_QUARTER / SECONDS_PER_MINUTE;
    let (mut tick, mut bpm, mut seconds) = (0, DEFAULT_BPM, 0.0);
    let mut sample = wave.index_at(-offset);
    let mut ends: Vec<(i32, f64)> = Vec::new();
    for change in &chart.events.bpm_changes {
        let end = change.tick.0;
        seconds += f64::from(end - tick) / f64::from(TICKS_PER_BAR) / bars_per_second(bpm);
        ends.push((end, seconds));
        (tick, bpm) = (end, change.bpm);
    }
    ends.push((top_tick, chart.events.seconds_at(Tick(top_tick))));
    let mut segments = Vec::new();
    let mut start_tick = 0;
    for (end_tick, end_seconds) in ends {
        if start_tick < end_tick {
            let end_sample = wave.index_at(end_seconds - offset).min(length);
            segments.push(Segment {
                ticks: (start_tick, end_tick),
                samples: (sample, end_sample),
            });
            sample = end_sample;
        }
        start_tick = end_tick;
    }
    segments
}

struct Painter<'a> {
    origin: Point<Pixels>,
    width: f32,
    window: &'a mut Window,
    context: &'a mut App,
}

impl Painter<'_> {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origin.x + px(x), self.origin.y + px(y))
    }

    fn rectangle(&mut self, left: f32, top: f32, right: f32, bottom: f32, color: Hsla) {
        self.window.paint_quad(fill(
            Bounds::from_corners(self.at(left, top), self.at(right, bottom)),
            color,
        ));
    }

    /// A one pixel line across the pane centered on `y`, like a Direct2D line of width 1.
    fn hline(&mut self, y: f32, color: Hsla) {
        self.rectangle(0.0, y - 0.5, self.width, y + 0.5, color);
    }

    /// The bar lines, their numbers, and the beat and half-beat lines between them.
    ///
    /// A time signature takes effect at its bar; a bar lasts `numerator * 1920 / denominator`.
    fn measures(&mut self, chart: &Chart, layout: &Layout) {
        let mut signatures = chart.events.time_signatures.iter().peekable();
        let (mut numerator, mut denominator) = DEFAULT_SIGNATURE;
        let mut tick = 0;
        for bar in 0.. {
            while let Some(signature) = signatures.next_if(|s| s.bar <= bar) {
                (numerator, denominator) = (signature.numerator, signature.denominator);
            }
            if denominator <= 0 || numerator <= 0 || tick > layout.top_tick() {
                break;
            }
            let length = numerator * TICKS_PER_BAR / denominator;
            if length <= 0 {
                break;
            }
            if tick + length >= layout.bottom_tick {
                let y = layout.y(tick) as f32;
                self.hline(y, colorref(palette::BAR_LINE, 1.0));
                self.number(bar + 1, y);
                let beat = TICKS_PER_BAR / denominator;
                for k in 1.. {
                    let half = k * beat / 2;
                    if half >= length {
                        break;
                    }
                    let color = if k % 2 == 1 {
                        palette::GRID_MINOR
                    } else {
                        palette::GRID_MAJOR
                    };
                    self.hline(layout.y(tick + half) as f32, colorref(color, 1.0));
                }
            }
            tick += length;
        }
    }

    fn number(&mut self, number: i32, y: f32) {
        let text = number.to_string();
        let run = gpui::TextRun {
            len: text.len(),
            font: font(UI_FONT),
            color: colorref(palette::FOREGROUND, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            self.window
                .text_system()
                .shape_line(text.into(), px(NUMBER_HEIGHT), &[run], None);
        let origin = self.at(NUMBER_OFFSET.0, y - NUMBER_OFFSET.1);
        // A number that cannot be rasterized is left out; the lines still mark the bars.
        line.paint(
            origin,
            px(NUMBER_HEIGHT),
            gpui::TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }

    /// Draws a compact dark tooltip badge above (or below, near the top) the hover line.
    fn tooltip(&mut self, text: &str, y: f32, pane_height: f32) {
        let mut badge_font = font(UI_FONT);
        badge_font.weight = FontWeight::MEDIUM;
        let run = gpui::TextRun {
            len: text.len(),
            font: badge_font,
            color: rgb(tooltip::TEXT).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            self.window
                .text_system()
                .shape_line(text.to_owned().into(), px(tooltip::TEXT_SIZE), &[run], None);
        let pad_x = tooltip::PADDING;
        let box_width = (f32::from(line.width) + pad_x * 2.0)
            .min((self.width - tooltip::MARGIN_BOTH_SIDES).max(tooltip::MIN_WIDTH));
        let box_height = tooltip::HEIGHT;
        let left = (self.width - box_width - tooltip::MARGIN).max(tooltip::MARGIN);
        let top = if y - box_height - tooltip::LINE_GAP >= tooltip::MARGIN {
            y - box_height - tooltip::LINE_GAP
        } else {
            (y + tooltip::LINE_GAP)
                .min((pane_height - box_height - tooltip::BOTTOM_MARGIN).max(tooltip::BOTTOM_MARGIN))
        };
        let background: Hsla = gpui::rgba(tooltip::BACKGROUND).into();
        let border = Hsla {
            h: 0.0,
            s: 0.0,
            l: 1.0,
            a: tooltip::BORDER_ALPHA,
        };
        let bounds = Bounds::from_corners(
            self.at(left, top),
            self.at(left + box_width, top + box_height),
        );
        self.window.paint_quad(quad(
            bounds,
            Corners::all(px(tooltip::RADIUS)),
            background,
            Edges::all(px(1.0)),
            border,
            BorderStyle::Solid,
        ));
        line.paint(
            self.at(left + pad_x, top + tooltip::TEXT_TOP),
            px(tooltip::LINE_HEIGHT),
            gpui::TextAlign::Left,
            None,
            self.window,
            self.context,
        )
        .ok();
    }

    fn trace(&self, builder: &mut PathBuilder, points: &[(f32, f32)], delta_y: f32) {
        for (i, &(x, y)) in points.iter().enumerate() {
            let at = self.at(x, y + delta_y);
            if i == 0 {
                builder.move_to(at);
            } else {
                builder.line_to(at);
            }
        }
    }

    fn polygon(&mut self, points: &[(f32, f32)], delta_y: f32, color: Hsla) {
        if points.len() < 3 {
            return;
        }
        let mut builder = PathBuilder::fill();
        self.trace(&mut builder, points, delta_y);
        builder.close();
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, color);
        }
    }

    fn polyline(&mut self, points: &[(f32, f32)], delta_y: f32, color: Hsla) {
        if points.len() < 2 {
            return;
        }
        let mut builder = PathBuilder::stroke(px(1.0));
        self.trace(&mut builder, points, delta_y);
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn layout(zoom: i32, scroll: i32) -> Layout {
        Layout::new(ViewState {
            width: 200,
            height: 400,
            zoom,
            scroll,
            extended_field: false,
        })
    }

    #[test]
    fn one_tempo_is_one_segment_up_to_the_top() {
        let chart = Chart::default();
        let wave = Waveform::from_mono(vec![0.0; 1000], 1000);
        let parts = segments(&chart, &wave, 1920, 2000);
        assert_eq!(parts.len(), 1);
        // One bar at 120 BPM lasts two seconds.
        assert_eq!((parts[0].ticks, parts[0].samples), ((0, 1920), (0, 2000)));
    }

    #[test]
    fn a_square_wave_fills_both_envelopes_to_its_amplitude() {
        let chart = Chart::default();
        let samples = (0..100_000)
            .map(|i| if i % 2 == 0 { 0.5 } else { -0.5 })
            .collect();
        let wave = Waveform::from_mono(samples, 1000);
        let view = layout(1, 0);
        let Trace::Envelope { outer, inner } = trace(&chart, &wave, &view, 1, 200.0) else {
            panic!("zoom 1 fills envelopes");
        };
        assert_ne!(outer.len(), 0);
        assert_eq!(outer.len(), inner.len());
        // Twice the mean is clamped to the peak, and the RMS of a square wave is its peak.
        assert!(outer.iter().all(|&(x, _)| near(x, 150.0) || near(x, 50.0)));
        assert!(inner.iter().all(|&(x, _)| near(x, 150.0) || near(x, 50.0)));
        // The outline runs up the positive side and back down the negative side.
        assert!(outer.first().unwrap().1 > outer[outer.len() / 2 - 1].1);
    }

    #[test]
    fn zooming_in_strokes_the_mean() {
        let chart = Chart::default();
        let wave = Waveform::from_mono(vec![0.25; 100_000], 1000);
        let Trace::Mean(points) = trace(&chart, &wave, &layout(LINE_ZOOM, 0), LINE_ZOOM, 200.0)
        else {
            panic!("zoom 8 strokes the mean");
        };
        assert_ne!(points.len(), 0);
        assert!(points.iter().all(|&(x, _)| near(x, 125.0)));
    }

    #[test]
    fn silence_past_the_music_draws_on_the_center_line() {
        let chart = Chart::default();
        let wave = Waveform::from_mono(vec![0.5; 10], 1000);
        let Trace::Mean(points) = trace(&chart, &wave, &layout(LINE_ZOOM, 0), LINE_ZOOM, 200.0)
        else {
            panic!("zoom 8 strokes the mean");
        };
        assert!(points.iter().any(|&(x, _)| near(x, 100.0)));
    }
}
