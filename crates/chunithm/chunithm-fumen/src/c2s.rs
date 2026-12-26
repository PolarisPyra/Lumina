//! Reader for CHUNITHM `.c2s` chart files.

use std::collections::HashMap;

use chunithm_notes::{
    AirColor, AirCrushAxis, AirCrushColor, C2S_TICKS_PER_BAR, CRUSH_COLOUR_NONE, DEFAULT_AIR_LONG_HEIGHT,
    Direction, ExAttribute, ExDirection, FIELD_LANES, LongAttribute, Note, NoteKind, ObjectId, SlideLineStyle,
    SoflanArea, TICKS_PER_BAR, Tick, apply_soflan_areas, c2s_height_to_model, clamp_note_position,
    max_note_tick, model_height_to_c2s, note_outside_standard_field, scale_c2s_ticks, tick_from_c2s,
    tick_to_c2s_bar_tick, ticks_to_c2s_length,
};

use crate::format_error::FormatError;
use crate::model::{
    BpmChange, Chart, DEFAULT_BPM, Difficulty, NoteSpeedChange, ScrollSpeedChange, TimeSignature,
};
/// `CLK_DEF` of a file without one, in `.c2s` ticks: the metronome clicks through the first bar.
const DEFAULT_CLOCK_DEFINITION: i32 = 384;
/// Time signature of a chart that has none: 4/4.
const COMMON_TIME: (i32, i32) = (4, 4);
/// Fraction of a chart constant from which its level is shown with a plus.
const PLUS_LEVEL_FRACTION: f64 = 0.45;
/// Scroll speeds closer than this are the same speed.
const SPEED_TOLERANCE: f64 = 1e-9;
/// Length written for a HOLD without an end point, in model ticks.
const CHILDLESS_HOLD_TICKS: i32 = 384;
/// Bytes reserved for the written chart.
const INITIAL_OUTPUT_CAPACITY: usize = 8192;

/// Columns a record needs to be read, the record name included.
mod minimum_columns {
    /// `MET_DEF`
    pub(super) const METER_DEFINITION: usize = 3;
    /// `CLK`
    pub(super) const CLOCK: usize = 3;
    /// `MET`
    pub(super) const METER: usize = 5;
    /// `BPM`
    pub(super) const BPM: usize = 4;
    /// `SFL`
    pub(super) const SCROLL_SPEED: usize = 5;
    /// `STP`
    pub(super) const STOP: usize = 4;
    /// `SLP`
    pub(super) const TIMELINE_SPEED: usize = 6;
    /// `SLA`
    pub(super) const TIMELINE_AREA: usize = 7;
    /// `DCM`
    pub(super) const NOTE_SPEED: usize = 5;
    /// `TAP`
    pub(super) const TAP: usize = 5;
    /// `CHR`
    pub(super) const EX_TAP: usize = 6;
    /// `FLK`
    pub(super) const FLICK: usize = 6;
    /// `MNE`
    pub(super) const DAMAGE: usize = 5;
    /// `HLD`, `HXD`
    pub(super) const HOLD: usize = 6;
    /// `SLD`, `SLC`, `SXD`, `SXC`
    pub(super) const SLIDE: usize = 7;
    /// `AIR`, `AUL`, `AUR`, `ADW`, `ADL`, `ADR`
    pub(super) const AIR: usize = 5;
    /// `AHD`, `AHX`
    pub(super) const AIR_HOLD: usize = 7;
    /// `ASD`, `ASC`, `ASX`
    pub(super) const AIR_SLIDE: usize = 11;
    /// `ALD`
    pub(super) const AIR_CRUSH: usize = 11;
    /// `ASO` (`id=42`: bar, tick, x0, w0, h0_a, h0_b, dur, x1, w1, h1_a, h1_b, color)
    pub(super) const AIR_STRING: usize = 13;
    /// `HHD`, `HHX` (`id=44`/`45`: bar, tick, x0, w0, h0, dur, x1, w1, h1, extra[, ex_dir])
    pub(super) const HEAVEN_HOLD: usize = 11;
}

/// Index of each column a record can leave out.
mod optional_column {
    /// Effect direction of `HXD`.
    pub(super) const HOLD_EX_DIRECTION: usize = 6;
    /// Effect direction of `HHX`.
    pub(super) const HEAVEN_HOLD_EX_DIRECTION: usize = 11;
    /// End width of a SLIDE segment, absent from `v1.01.00` files.
    pub(super) const SLIDE_END_WIDTH: usize = 7;
    /// `NCL` when a SLIDE segment has no centre line.
    pub(super) const SLIDE_NO_LINE: usize = 8;
    /// Effect direction of `SXD` and `SXC`.
    pub(super) const SLIDE_EX_DIRECTION: usize = 9;
    /// Record name of the note an AIR is attached to.
    pub(super) const AIR_PARENT: usize = 5;
    /// Colour of an AIR.
    pub(super) const AIR_COLOUR: usize = 6;
    /// Colour of an AIR-HOLD.
    pub(super) const AIR_HOLD_COLOUR: usize = 7;
    /// Colour of an AIR-SLIDE.
    pub(super) const AIR_SLIDE_COLOUR: usize = 11;
    /// Colour of an AIR-CRUSH.
    pub(super) const AIR_CRUSH_COLOUR: usize = 11;
    /// Axis of an AIR-CRUSH.
    pub(super) const AIR_CRUSH_AXIS: usize = 12;
}

#[derive(Debug, Clone)]
struct RawSlideSegment {
    file_order: usize,
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    x1: i32,
    w1: i32,
    is_curve: bool,
    ex_direction: Option<Direction>,
    no_line: bool,
}

#[derive(Debug, Clone)]
struct RawAirSlideSegment {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    h0: i32,
    x1: i32,
    w1: i32,
    h1: i32,
    parent: Option<NoteKind>,
    /// When the parent token is `ASD` (`Some(false)`) or `ASC`/`ASX` (`Some(true)`), matches
    /// `chusanApp.exe:0x01237ac8`: only chains onto an open AirSlide whose previous segment has
    /// the matching `no_end_action` flag.
    parent_air_slide_no_action: Option<bool>,
    no_end_action: bool,
    invert: bool,
    air_color: AirColor,
    color: u8,
}

type AttachedNoteMap = HashMap<(i32, i32, i32), Vec<(Option<NoteKind>, Note)>>;

#[derive(Debug, Clone)]
struct RawAirCrushSegment {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    h0: i32,
    x1: i32,
    w1: i32,
    h1: i32,
    interval: i32,
    color: u8,
    axis: ExAttribute,
}

#[derive(Debug, Clone)]
struct RawAirStringSegment {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    h0_a: i32,
    h0_b: i32,
    x1: i32,
    w1: i32,
    h1_a: i32,
    h1_b: i32,
    color: u8,
}

#[derive(Debug, Clone)]
struct RawAirNote {
    tick: i32,
    x: i32,
    w: i32,
    parent: Option<NoteKind>,
    direction: Direction,
    invert: bool,
    air_color: AirColor,
}

#[derive(Debug, Clone)]
struct RawAirHold {
    start_tick: i32,
    end_tick: i32,
    x: i32,
    w: i32,
    parent: Option<NoteKind>,
    parent_is_air_hold: bool,
    no_end_action: bool,
    invert: bool,
    air_color: AirColor,
}

/// Parses a CHUNITHM `.c2s` chart text into a [`Chart`].
///
/// # Errors
/// Returns [`FormatError::Malformed`] if the input contains no valid header or chart lines.
#[allow(clippy::too_many_lines, reason = "single-pass c2s record parser covering all CHUNITHM note and event opcodes")]
pub fn parse(text: &str) -> Result<Chart, FormatError> {
    let mut chart = Chart::new_default();
    chart.events.time_signatures.clear();
    chart.events.bpm_changes.clear();
    let mut resolution: i32 = C2S_TICKS_PER_BAR;
    let mut clock_definition: i32 = DEFAULT_CLOCK_DEFINITION;
    let mut definition_bpm: f64 = DEFAULT_BPM;
    let mut definition_met: (i32, i32) = COMMON_TIME;
    let mut met_changes: Vec<(i32, i32, i32, i32)> = Vec::new();
    let mut clock_events: Vec<(i32, i32)> = Vec::new();
    let mut recognized_lines = 0usize;

    // First pass: header + meter events so we can map (bar, tick) -> absolute Tick accurately.
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        match columns[0] {
            "VERSION" => {
                recognized_lines += 1;
                if columns.len() >= 3 {
                    chart.metadata.c2s_version = Some((columns[1].trim().to_owned(), columns[2].trim().to_owned()));
                }
            }
            "MUSIC" => {
                recognized_lines += 1;
                if let Some(id) = columns.get(1).and_then(|s| s.trim().parse::<i32>().ok()) {
                    chart.metadata.c2s_music_id = Some(id);
                }
            }
            "SEQUENCEID" => {
                recognized_lines += 1;
                if let Some(id) = columns.get(1).and_then(|s| s.trim().parse::<i32>().ok()) {
                    chart.metadata.c2s_sequence_id = Some(id);
                }
            }
            "CLK_DEF" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(v) = columns[1].trim().parse::<i32>() {
                    clock_definition = v.max(0);
                }
            }
            "CLK" if columns.len() >= minimum_columns::CLOCK => {
                recognized_lines += 1;
                if let (Ok(bar), Ok(tick)) = (columns[1].trim().parse::<i32>(), columns[2].trim().parse::<i32>()) {
                    clock_events.push((bar, tick));
                }
            }
            "DIFFICULT" if columns.len() >= 2 => {
                recognized_lines += 1;
                chart.metadata.difficulty = match columns[1].trim() {
                    "00" | "0" => Difficulty::Basic,
                    "01" | "1" => Difficulty::Advanced,
                    "02" | "2" => Difficulty::Expert,
                    "04" | "4" => Difficulty::Ultima,
                    "05" | "5" => Difficulty::WorldsEnd,
                    _ => Difficulty::Master,
                };
            }
            "LEVEL" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(value) = columns[1].trim().parse::<f64>()
                    && value > 0.0
                {
                    chart.metadata.chart_constant = value;
                    let whole = value.floor() as i32;
                    let fraction = value - f64::from(whole);
                    chart.metadata.play_level = if fraction >= PLUS_LEVEL_FRACTION {
                        format!("{whole}+")
                    } else {
                        whole.to_string()
                    };
                }
            }
            "CREATOR" if columns.len() >= 2 => {
                recognized_lines += 1;
                columns[1].trim().clone_into(&mut chart.metadata.designer);
            }
            "BPM_DEF" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(bpm) = columns[1].trim().parse::<f64>()
                    && bpm > 0.0
                {
                    definition_bpm = bpm;
                    chart.metadata.main_bpm = bpm;
                    let b1 = columns.get(2).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(bpm);
                    let b2 = columns.get(3).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(bpm);
                    let b3 = columns.get(4).and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(bpm);
                    chart.metadata.c2s_bpm_def = Some([bpm, b1, b2, b3]);
                }
            }
            "MET_DEF" if columns.len() >= minimum_columns::METER_DEFINITION => {
                recognized_lines += 1;
                // CHUNITHM .c2s stores MET_DEF as <denominator> <numerator> (e.g. `MET_DEF 4 6` = 6/4).
                if let (Ok(denominator), Ok(number)) = (columns[1].trim().parse::<i32>(), columns[2].trim().parse::<i32>())
                    && number > 0
                    && denominator > 0
                {
                    definition_met = (number, denominator);
                }
            }
            "RESOLUTION" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(r) = columns[1].trim().parse::<i32>()
                    && r > 0
                {
                    resolution = r;
                }
            }
            "TUTORIAL" if columns.len() >= 2 => {
                recognized_lines += 1;
                chart.metadata.tutorial = columns[1].trim() != "0";
            }
            "PROGJUDGE_BPM" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(v) = columns[1].trim().parse::<f64>()
                    && v > 0.0
                {
                    chart.metadata.progress_judge_bpm = v;
                }
            }
            "PROGJUDGE_AER" if columns.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(v) = columns[1].trim().parse::<f64>() {
                    chart.metadata.progress_judge_aer = v;
                }
            }
            "MET" if columns.len() >= minimum_columns::METER => {
                recognized_lines += 1;
                // CHUNITHM .c2s stores MET as <bar> <tick> <denominator> <numerator> on a fixed 4/4 grid.
                // Preserve `number == 0` / `denominator == 0` records for exact barline suppression (`0x0122992c`).
                if let (Ok(bar), Ok(tick), Ok(denominator), Ok(number)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                ) && number >= 0
                    && denominator >= 0
                {
                    met_changes.push((bar, tick, number, denominator));
                }
            }
            _ => {}
        }
    }

    if recognized_lines == 0 {
        return Err(FormatError::malformed("not a CHUNITHM .c2s chart", 0));
    }

    let scale_c2s = |ticks: i32| -> i32 { scale_c2s_ticks(ticks, resolution) };

    // Every (bar, tick) coordinate in CHUNITHM .c2s files (notes, BPM, MET, SFL, etc.)
    // lives on a fixed 4/4 grid of `resolution` ticks per measure, independent of MET.
    let bar_to_tick = |bar: i32, tick_in_bar: i32| -> i32 { tick_from_c2s(bar, tick_in_bar, resolution).0 };

    // Preserve raw fixed-grid MET events (including `number == 0` / `denominator == 0` barline suppression)
    // for exact CHUNITHM barline generation (`chusanApp.exe:0x0122992c`).
    let mut raw_met_by_tick: Vec<(i32, i32, i32)> = met_changes
        .iter()
        .map(|&(bar, tick, number, denominator)| (bar_to_tick(bar, tick).max(0), number, denominator))
        .collect();
    raw_met_by_tick.sort_by_key(|&(tick, _, _)| tick);
    let mut dedup_raw_met: Vec<(i32, i32, i32)> = Vec::new();
    for (tick, number, denominator) in raw_met_by_tick {
        if let Some(last) = dedup_raw_met.last_mut()
            && last.0 == tick
        {
            *last = (tick, number, denominator);
        } else {
            dedup_raw_met.push((tick, number, denominator));
        }
    }
    if dedup_raw_met.first().is_none_or(|&(tick, _, _)| tick != 0) {
        dedup_raw_met.insert(0, (0, definition_met.0, definition_met.1));
    }
    chart.events.c2s_met_events = dedup_raw_met
        .iter()
        .map(|&(tick, number, denominator)| (Tick(tick), number, denominator))
        .collect();
    chart.events.c2s_clock_definition_ticks = Some(scale_c2s(clock_definition));
    chart.events.c2s_clock_ticks = clock_events
        .into_iter()
        .map(|(bar, tick)| Tick(bar_to_tick(bar, tick).max(0)))
        .collect();

    // Convert non-zero fixed-grid MET events into sorted musical-bar TimeSignatures for the editor
    // so bar lines align with each MET position without dividing by zero on suppressed ranges.
    let mut met_by_tick: Vec<(i32, i32, i32)> = met_changes
        .into_iter()
        .filter(|&(_, _, number, denominator)| number > 0 && denominator > 0)
        .map(|(bar, tick, number, denominator)| (bar_to_tick(bar, tick).max(0), number, denominator))
        .collect();
    met_by_tick.sort_by_key(|&(tick, _, _)| tick);
    let mut dedup_met: Vec<(i32, i32, i32)> = Vec::new();
    for (tick, number, denominator) in met_by_tick {
        if let Some(last) = dedup_met.last_mut()
            && last.0 == tick
        {
            *last = (tick, number, denominator);
        } else {
            dedup_met.push((tick, number, denominator));
        }
    }
    if dedup_met.first().is_none_or(|&(tick, _, _)| tick != 0) {
        dedup_met.insert(0, (0, definition_met.0, definition_met.1));
    }
    let mut current_bar = 0_i32;
    let mut current_tick = 0_i64;
    let mut current_numerator = dedup_met[0].1;
    let mut current_denominator = dedup_met[0].2;
    for (entry_index, &(tick, number, denominator)) in dedup_met.iter().enumerate() {
        let bar = if entry_index == 0 {
            0
        } else {
            let bar_length = (i64::from(TICKS_PER_BAR) * i64::from(current_numerator) / i64::from(current_denominator)).max(1);
            let delta_ticks = (i64::from(tick) - current_tick).max(0);
            let delta_bars = ((delta_ticks + bar_length / 2) / bar_length) as i32;
            current_bar + delta_bars
        };
        if let Some(last) = chart.events.time_signatures.last_mut()
            && last.bar == bar
        {
            last.numerator = number;
            last.denominator = denominator;
        } else {
            chart.events.time_signatures.push(TimeSignature {
                id: ObjectId::new(),
                bar,
                numerator: number,
                denominator,
            });
        }
        current_bar = bar;
        current_tick = i64::from(tick);
        current_numerator = number;
        current_denominator = denominator;
    }

    let mut ground_notes_ordered: Vec<(usize, Note)> = Vec::new();
    let mut slide_segments: Vec<RawSlideSegment> = Vec::new();
    let mut air_notes: Vec<RawAirNote> = Vec::new();
    let mut air_holds: Vec<RawAirHold> = Vec::new();
    let mut air_slide_segments: Vec<RawAirSlideSegment> = Vec::new();
    let mut air_crush_segments: Vec<RawAirCrushSegment> = Vec::new();
    let mut air_string_segments: Vec<RawAirStringSegment> = Vec::new();
    let mut soflan_areas: Vec<SoflanArea> = Vec::new();
    let mut sfl_events: Vec<(i32, i32, i32, f64)> = Vec::new();

    // Second pass: events and notes.
    for (file_order, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        match columns[0] {
            "BPM" if columns.len() >= minimum_columns::BPM => {
                if let (Ok(bar), Ok(t), Ok(bpm)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<f64>(),
                ) && bpm > 0.0
                {
                    let tick = Tick(bar_to_tick(bar, t));
                    chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick, bpm });
                }
            }
            "SFL" if columns.len() >= minimum_columns::SCROLL_SPEED => {
                if let (Ok(bar), Ok(t), Ok(duration), Ok(speed)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<f64>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration);
                    sfl_events.push((0, start, end, speed));
                }
            }
            // Opcode `0x11` (`SFE`) is parsed as a valid 4-column record and ignored by `chusanApp.exe`
            // (falls through to the unknown/ignored record arm).
            "STP" if columns.len() >= minimum_columns::STOP => {
                if let (Ok(bar), Ok(t), Ok(duration)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration);
                    sfl_events.push((0, start, end, 0.0));
                }
            }
            "SLP" if columns.len() >= minimum_columns::TIMELINE_SPEED => {
                if let (Ok(bar), Ok(t), Ok(duration), Ok(speed), Ok(timeline)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<f64>(),
                    columns[5].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration);
                    sfl_events.push((timeline, start, end, speed));
                }
            }
            "SLA" if columns.len() >= minimum_columns::TIMELINE_AREA => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(duration), Ok(timeline)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<i32>(),
                    columns[6].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration);
                    soflan_areas.push(SoflanArea {
                        start_tick: Tick(start),
                        end_tick: Tick(end),
                        x0: x,
                        x1: x + w,
                        timeline,
                    });
                }
            }
            "DCM" if columns.len() >= minimum_columns::NOTE_SPEED => {
                if let (Ok(bar), Ok(t), Ok(duration), Ok(speed)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<f64>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let dur_ticks = scale_c2s(duration).max(0);
                    chart.events.note_speeds.push(NoteSpeedChange {
                        id: ObjectId::new(),
                        tick: Tick(start),
                        duration: dur_ticks,
                        speed,
                    });
                }
            }
            "CLK" if columns.len() >= minimum_columns::CLOCK => {
                if let (Ok(bar), Ok(t)) = (columns[1].trim().parse::<i32>(), columns[2].trim().parse::<i32>()) {
                    let tick = Tick(bar_to_tick(bar, t));
                    ground_notes_ordered.push((file_order, Note::new(NoteKind::Click, LongAttribute::None, tick, 0, FIELD_LANES)));
                }
            }
            "TAP" if columns.len() >= minimum_columns::TAP => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&columns[1..5]) {
                    let (x, w) = clamp_note_position(x, w);
                    ground_notes_ordered.push((file_order, Note::new(NoteKind::Tap, LongAttribute::None, Tick(bar_to_tick(bar, t)), x, w)));
                }
            }
            "CHR" if columns.len() >= minimum_columns::EX_TAP => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&columns[1..5]) {
                    let (x, w) = clamp_note_position(x, w);
                    let mut note = Note::new(NoteKind::ExTap, LongAttribute::None, Tick(bar_to_tick(bar, t)), x, w);
                    note.direction = ExDirection::from_c2s_str(columns[5].trim()).to_direction();
                    ground_notes_ordered.push((file_order, note));
                }
            }
            "FLK" if columns.len() >= minimum_columns::FLICK => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&columns[1..5]) {
                    let (x, w) = clamp_note_position(x, w);
                    let mut note = Note::new(NoteKind::Flick, LongAttribute::None, Tick(bar_to_tick(bar, t)), x, w);
                    note.direction = match columns[5].trim() {
                        "L" => Direction::Left,
                        "R" => Direction::Right,
                        _ => Direction::Auto,
                    };
                    ground_notes_ordered.push((file_order, note));
                }
            }
            "MNE" if columns.len() >= minimum_columns::DAMAGE => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&columns[1..5]) {
                    let (x, w) = clamp_note_position(x, w);
                    ground_notes_ordered.push((file_order, Note::new(NoteKind::Damage, LongAttribute::None, Tick(bar_to_tick(bar, t)), x, w)));
                }
            }
            "HLD" | "HXD" if columns.len() >= minimum_columns::HOLD => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(duration)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<i32>(),
                ) {
                    let (x, w) = clamp_note_position(x, w);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(1);
                    let mut begin = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(start), x, w);
                    if columns[0] == "HXD" {
                        begin.ex_attribute = ExAttribute::ExJudge;
                        begin.direction = columns
                            .get(optional_column::HOLD_EX_DIRECTION)
                            .map_or(Direction::Up, |s| ExDirection::from_c2s_str(s.trim()).to_direction());
                    }
                    let end_note = Note::new(NoteKind::Hold, LongAttribute::End, Tick(end), x, w);
                    begin.children.push(end_note);
                    ground_notes_ordered.push((file_order, begin));
                }
            }
            "HHD" | "HHX" if columns.len() >= minimum_columns::HEAVEN_HOLD => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(h0), Ok(duration), Ok(x1), Ok(w1), Ok(h1)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<f64>(),
                    columns[6].trim().parse::<i32>(),
                    columns[7].trim().parse::<i32>(),
                    columns[8].trim().parse::<i32>(),
                    columns[9].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_note_position(x0, w0);
                    let (x1, w1) = clamp_note_position(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(1);
                    let extra = columns[10].trim().parse::<i32>().unwrap_or(0);
                    let mut begin = Note::new(NoteKind::HeavenHold, LongAttribute::Begin, Tick(start), x0, w0);
                    begin.height = c2s_height_to_model(h0);
                    begin.secondary_height = extra;
                    if columns[0] == "HHX" {
                        begin.ex_attribute = ExAttribute::ExJudge;
                        begin.direction = columns
                            .get(optional_column::HEAVEN_HOLD_EX_DIRECTION)
                            .map_or(Direction::Up, |s| ExDirection::from_c2s_str(s.trim()).to_direction());
                    }
                    let mut end_note = Note::new(NoteKind::HeavenHold, LongAttribute::End, Tick(end), x1, w1);
                    end_note.height = c2s_height_to_model(h1);
                    begin.children.push(end_note);
                    ground_notes_ordered.push((file_order, begin));
                }
            }
            "SLD" | "SLC" | "SXD" | "SXC" if columns.len() >= minimum_columns::SLIDE => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(duration), Ok(x1)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<i32>(),
                    columns[6].trim().parse::<i32>(),
                ) {
                    // v1.01.00 `.c2s` omits end width (`columns[7]`), defaulting to `w0`.
                    let w1 = columns.get(optional_column::SLIDE_END_WIDTH).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(w0);
                    let (x0, w0) = clamp_note_position(x0, w0);
                    let (x1, w1) = clamp_note_position(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(0);
                    let is_curve = matches!(columns[0], "SLC" | "SXC");
                    let is_ex = matches!(columns[0], "SXD" | "SXC");
                    let no_line = columns.get(optional_column::SLIDE_NO_LINE).is_some_and(|s| s.trim() == "NCL");
                    let ex_direction = is_ex.then(|| {
                        columns
                            .get(optional_column::SLIDE_EX_DIRECTION)
                            .map_or(Direction::Up, |s| ExDirection::from_c2s_str(s.trim()).to_direction())
                    });
                    slide_segments.push(RawSlideSegment {
                        file_order,
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        x1,
                        w1,
                        is_curve,
                        ex_direction,
                        no_line,
                    });
                }
            }
            "AIR" | "AUL" | "AUR" | "ADW" | "ADL" | "ADR" if columns.len() >= minimum_columns::AIR => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&columns[1..5]) {
                    let (x, w) = clamp_note_position(x, w);
                    let direction = match columns[0] {
                        "AUL" => Direction::UpLeft,
                        "AUR" => Direction::UpRight,
                        "ADW" => Direction::Down,
                        "ADL" => Direction::DownLeft,
                        "ADR" => Direction::DownRight,
                        _ => Direction::Up,
                    };
                    let is_down = matches!(columns[0], "ADW" | "ADL" | "ADR");
                    let color_token = columns.get(optional_column::AIR_COLOUR).map_or("DEF", |s| s.trim());
                    let air_color = AirColor::from_c2s_str(color_token, is_down);
                    let invert = air_color.is_inverted(is_down);
                    let parent = columns.get(optional_column::AIR_PARENT).and_then(|s| parse_parent_kind(s.trim()));
                    air_notes.push(RawAirNote { tick: bar_to_tick(bar, t), x, w, parent, direction, invert, air_color });
                }
            }
            "AHD" | "AHX" if columns.len() >= minimum_columns::AIR_HOLD => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(duration)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[6].trim().parse::<i32>(),
                ) {
                    let (x, w) = clamp_note_position(x, w);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(0);
                    let parent_token = columns[5].trim();
                    let parent_is_air_hold = matches!(parent_token, "AHD" | "AHX");
                    let parent = parse_parent_kind(parent_token);
                    let color_token = columns.get(optional_column::AIR_HOLD_COLOUR).map_or("DEF", |s| s.trim());
                    let air_color = AirColor::from_c2s_str(color_token, false);
                    let invert = air_color.is_inverted(false);
                    air_holds.push(RawAirHold {
                        start_tick: start,
                        end_tick: end,
                        x,
                        w,
                        parent,
                        parent_is_air_hold,
                        // `chusanApp.exe:0x01237600`: opcode 0x25 (`AHD`) has an end Air-Action,
                        // opcode 0x26 (`AHX`, エアホールド終端なし) omits the end Air-Action.
                        no_end_action: columns[0] == "AHX",
                        invert,
                        air_color,
                    });
                }
            }
            "ASD" | "ASC" | "ASX" if columns.len() >= minimum_columns::AIR_SLIDE => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(h0), Ok(duration), Ok(x1), Ok(w1), Ok(h1)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[6].trim().parse::<f64>(),
                    columns[7].trim().parse::<i32>(),
                    columns[8].trim().parse::<i32>(),
                    columns[9].trim().parse::<i32>(),
                    columns[10].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_note_position(x0, w0);
                    let (x1, w1) = clamp_note_position(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(0);
                    let parent_token = columns[5].trim();
                    let parent_air_slide_no_action = match parent_token {
                        "ASD" => Some(false),
                        "ASC" | "ASX" => Some(true),
                        _ => None,
                    };
                    let parent = parse_parent_kind(parent_token);
                    let color_token = columns.get(optional_column::AIR_SLIDE_COLOUR).map_or("DEF", |s| s.trim());
                    let air_color = AirColor::from_c2s_str(color_token, false);
                    let color = AirCrushColor::from_c2s_str(color_token).to_variation_byte();
                    let invert = air_color.is_inverted(false);
                    air_slide_segments.push(RawAirSlideSegment {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0: c2s_height_to_model(h0),
                        x1,
                        w1,
                        h1: c2s_height_to_model(h1),
                        parent,
                        parent_air_slide_no_action,
                        no_end_action: matches!(columns[0], "ASC" | "ASX"),
                        invert,
                        air_color,
                        color,
                    });
                }
            }
            "ALD" if columns.len() >= minimum_columns::AIR_CRUSH => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(interval), Ok(h0), Ok(duration), Ok(x1), Ok(w1), Ok(h1)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<i32>(),
                    columns[6].trim().parse::<f64>(),
                    columns[7].trim().parse::<i32>(),
                    columns[8].trim().parse::<i32>(),
                    columns[9].trim().parse::<i32>(),
                    columns[10].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_note_position(x0, w0);
                    let (x1, w1) = clamp_note_position(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(0);
                    let color = columns
                        .get(optional_column::AIR_CRUSH_COLOUR)
                        .map_or(AirCrushColor::Default.to_variation_byte(), |s| {
                            AirCrushColor::from_c2s_str(s.trim()).to_variation_byte()
                        });
                    let axis = columns
                        .get(optional_column::AIR_CRUSH_AXIS)
                        .map_or(ExAttribute::None, |s| AirCrushAxis::from_c2s_str(s.trim()).to_ex_attribute());
                    air_crush_segments.push(RawAirCrushSegment {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0: c2s_height_to_model(h0),
                        x1,
                        w1,
                        h1: c2s_height_to_model(h1),
                        interval: scale_c2s(interval),
                        color,
                        axis,
                    });
                }
            }
            "ASO" if columns.len() >= minimum_columns::AIR_STRING => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(h0_a), Ok(h0_b), Ok(duration), Ok(x1), Ok(w1), Ok(h1_a), Ok(h1_b)) = (
                    columns[1].trim().parse::<i32>(),
                    columns[2].trim().parse::<i32>(),
                    columns[3].trim().parse::<i32>(),
                    columns[4].trim().parse::<i32>(),
                    columns[5].trim().parse::<f64>(),
                    columns[6].trim().parse::<f64>(),
                    columns[7].trim().parse::<i32>(),
                    columns[8].trim().parse::<i32>(),
                    columns[9].trim().parse::<i32>(),
                    columns[10].trim().parse::<f64>(),
                    columns[11].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_note_position(x0, w0);
                    let (x1, w1) = clamp_note_position(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s(duration).max(0);
                    let color = AirCrushColor::from_c2s_str(columns[12].trim()).to_variation_byte();
                    air_string_segments.push(RawAirStringSegment {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0_a: c2s_height_to_model(h0_a),
                        h0_b: c2s_height_to_model(h0_b),
                        x1,
                        w1,
                        h1_a: c2s_height_to_model(h1_a),
                        h1_b: c2s_height_to_model(h1_b),
                        color,
                    });
                }
            }
            _ => {}
        }
    }

    // Ensure at least one BPM change at tick 0.
    chart.events.bpm_changes.sort_by_key(|b| b.tick);
    if chart.events.bpm_changes.first().is_none_or(|b| b.tick.0 != 0) {
        chart.events.bpm_changes.insert(
            0,
            BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: definition_bpm },
        );
    }

    // Convert SFL/SLP/STP intervals into ScrollSpeedChange events per timeline.
    // Matches `chusanApp.exe` `soflan_eval_core` (`0x01234500`): overlapping intervals
    // accumulate additively in `(speed - 1.0)` around base speed `1.0`.
    if !sfl_events.is_empty() {
        chart.events.scroll_speeds.clear();
        let mut by_timeline: HashMap<i32, Vec<(i32, f64)>> = HashMap::new();
        for (timeline, s, e, speed) in sfl_events {
            if e <= s {
                continue;
            }
            let delta = speed - 1.0;
            let deltas = by_timeline.entry(timeline).or_default();
            deltas.push((s, delta));
            deltas.push((e, -delta));
        }
        by_timeline.entry(0).or_default();
        let mut timelines: Vec<i32> = by_timeline.keys().copied().collect();
        timelines.sort_unstable();
        for timeline in timelines {
            let mut deltas = by_timeline.remove(&timeline).unwrap_or_default();
            deltas.sort_by_key(|&(tick, _)| tick);
            let mut running_delta = 0.0_f64;
            let mut last_speed = 1.0_f64;
            let mut has_tick_zero = false;
            let mut i = 0;
            while i < deltas.len() {
                let tick = deltas[i].0;
                while i < deltas.len() && deltas[i].0 == tick {
                    running_delta += deltas[i].1;
                    i += 1;
                }
                if running_delta.abs() < SPEED_TOLERANCE {
                    running_delta = 0.0;
                }
                let speed = 1.0 + running_delta;
                if tick == 0 || (speed - last_speed).abs() > SPEED_TOLERANCE {
                    if tick == 0 {
                        has_tick_zero = true;
                    } else if !has_tick_zero && timeline == 0 {
                        chart.events.scroll_speeds.push(ScrollSpeedChange {
                            id: ObjectId::new(),
                            timeline: 0,
                            tick: Tick(0),
                            speed: 1.0,
                        });
                        has_tick_zero = true;
                    }
                    chart.events.scroll_speeds.push(ScrollSpeedChange {
                        id: ObjectId::new(),
                        timeline,
                        tick: Tick(tick),
                        speed,
                    });
                    last_speed = speed;
                }
            }
            if timeline == 0 && !has_tick_zero {
                chart.events.scroll_speeds.push(ScrollSpeedChange {
                    id: ObjectId::new(),
                    timeline: 0,
                    tick: Tick(0),
                    speed: 1.0,
                });
            }
        }
    }

    // Chain SLIDE segments into NoteKind::Slide trees and restore exact `chusanApp.exe`
    // `notes[]` file order (where slides live at their first segment's file position).
    let slides = build_slides(slide_segments);
    ground_notes_ordered.extend(slides);
    ground_notes_ordered.sort_by_key(|(order, _)| *order);
    let mut ground_notes: Vec<Note> = ground_notes_ordered.into_iter().map(|(_, n)| n).collect();

    // Map each ground note's attachment point `(tick, x, w, kind)` to its `notes[]` indices so
    // `build_air_holds` / `build_air_slides` resolve converging chains in exact `chusanApp.exe`
    // parent-note index order (`0x01237a55`).
    let mut parent_slot_orders: HashMap<(i32, i32, i32, NoteKind), Vec<usize>> = HashMap::new();
    for (note_index, g) in ground_notes.iter().enumerate() {
        if matches!(g.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) {
            if let Some(end) = g.children.iter().find(|c| c.long_attribute == LongAttribute::End) {
                parent_slot_orders.entry((end.tick.0, end.x, end.width, g.kind)).or_default().push(note_index);
            }
        } else {
            parent_slot_orders.entry((g.tick.0, g.x, g.width, g.kind)).or_default().push(note_index);
        }
    }

    // Build AIR-HOLDs and AIR-SLIDEs (respecting parent-gated chaining from `chusanApp.exe`).
    let mut air_longs: Vec<(i32, i32, i32, Option<NoteKind>, Note)> =
        build_air_holds(air_holds, &mut parent_slot_orders);
    air_longs.extend(build_air_slides(air_slide_segments, &mut parent_slot_orders));

    // Build AIR-CRUSH and AIR-STRING (`ASO`) trees (root notes).
    let air_crushes = build_air_crushes(air_crush_segments);
    let air_strings = build_air_strings(air_string_segments);

    // Attach AIR arrows + AIR-HOLD/AIR-SLIDE onto matching ground notes (or Hold/Slide ends).
    // Matches `chusanApp.exe:0x01237460`, `0x01237680`, `0x01237930` (`ScoreReader.cpp`):
    // - `AIR` records attach to the first ground note (or Hold/Slide END, never BEGIN) without an
    //   existing Air (`0x01235550`).
    // - `AHD`/`ASD` with a ground-note parent ALSO attach to the first matching ground note without
    //   an existing Air (synthesizing their own `Air(Up)` wrapper) rather than merging onto a
    //   separate `AIR` record when multiple notes share `(tick, x, w)` (e.g. converging slides).
    // - Only if no free matching ground note exists (synthetic `.c2s` with both `AIR` and `AHD` on
    //   one ground note) do we fall back to attaching onto an existing `Air` arrow.
    let mut air_by_key: AttachedNoteMap = HashMap::new();
    for a in air_notes {
        let mut note = Note::new(NoteKind::Air, LongAttribute::None, Tick(a.tick), a.x, a.w);
        note.direction = a.direction;
        note.air_color = a.air_color;
        if a.invert {
            note.ex_attribute = ExAttribute::Invert;
        }
        air_by_key.entry((a.tick, a.x, a.w)).or_default().push((a.parent, note));
    }

    let mut ground_air_longs: AttachedNoteMap = HashMap::new();
    let mut standalone_air_longs: Vec<Note> = Vec::new();
    for (tick, x, w, parent, long_note) in air_longs {
        if parent.is_some() {
            ground_air_longs.entry((tick, x, w)).or_default().push((parent, long_note));
        } else {
            standalone_air_longs.push(long_note);
        }
    }

    // Pass 1: attach explicit `AIR` records (strict parent-kind match, Hold/HeavenHold/Slide END only).
    for g in &mut ground_notes {
        if matches!(g.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) {
            let parent_kind = g.kind;
            for child in &mut g.children {
                if child.long_attribute == LongAttribute::End {
                    attach_air_to_note(child, parent_kind, true, &mut air_by_key);
                }
            }
        } else {
            attach_air_to_note(g, g.kind, true, &mut air_by_key);
        }
    }
    // Pass 2: attach `AHD`/`ASD` with ground-note parent to free ground notes (or Hold/HeavenHold/Slide END),
    // synthesizing their implicit `Air(Up)` wrapper.
    for g in &mut ground_notes {
        if matches!(g.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) {
            let parent_kind = g.kind;
            for child in &mut g.children {
                if child.long_attribute == LongAttribute::End {
                    attach_air_long_to_note(child, parent_kind, true, &mut ground_air_longs);
                }
            }
        } else {
            attach_air_long_to_note(g, g.kind, true, &mut ground_air_longs);
        }
    }
    // Pass 3: fallback for any remaining `AHD`/`ASD` whose `(tick, x, w)` only had a ground note
    // that already received an explicit `AIR` (e.g. synthetic charts with both `AIR` and `AHD`).
    if !ground_air_longs.is_empty() {
        for g in &mut ground_notes {
            if matches!(g.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) {
                let parent_kind = g.kind;
                for child in &mut g.children {
                    if child.long_attribute == LongAttribute::End {
                        attach_air_long_to_existing_air(child, parent_kind, &mut ground_air_longs);
                    }
                }
            } else {
                attach_air_long_to_existing_air(g, g.kind, &mut ground_air_longs);
            }
        }
    }
    // Pass 4: fallback for untyped (`NONE`/missing) `AIR` attachments.
    if !air_by_key.is_empty() {
        for g in &mut ground_notes {
            if matches!(g.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide) {
                let parent_kind = g.kind;
                for child in &mut g.children {
                    if child.long_attribute == LongAttribute::End {
                        attach_air_to_note(child, parent_kind, false, &mut air_by_key);
                    }
                }
            } else {
                attach_air_to_note(g, g.kind, false, &mut air_by_key);
            }
        }
    }

    // Any remaining unattached Air notes and standalone `NONE` AirHold/AirSlide become roots.
    for (_, list) in air_by_key {
        ground_notes.extend(list.into_iter().map(|(_, n)| n));
    }
    for (_, list) in ground_air_longs {
        for (_, long_note) in list {
            let mut air = Note::new(NoteKind::Air, LongAttribute::None, long_note.tick, long_note.x, long_note.width);
            air.direction = Direction::Up;
            air.air_color = long_note.air_color;
            if long_note.ex_attribute == ExAttribute::Invert {
                air.ex_attribute = ExAttribute::Invert;
            }
            air.children.push(long_note);
            ground_notes.push(air);
        }
    }
    ground_notes.extend(standalone_air_longs);
    ground_notes.extend(air_crushes);
    ground_notes.extend(air_strings);

    // Apply SLA (Soflan Area) timeline assignments using exact `chusanApp.exe:0x0122edb0`
    // half-open `[start, end)` + `+2.5` model-tick tolerance + max-timeline semantics.
    if !soflan_areas.is_empty() {
        for note in &mut ground_notes {
            apply_soflan_areas(note, &soflan_areas);
        }
    }

    // Enable extended field (`[-16, 32)`) automatically when the chart contains out-of-bounds notes
    // (e.g. `2999_04.c2s`), keeping standard 16-lane charts unaffected.
    chart.metadata.extended_field = ground_notes.iter().any(note_outside_standard_field);

    ground_notes.sort_by_key(|n| (n.tick.0, n.x));
    chart.notes = ground_notes;
    chart.events.note_speeds.sort_by_key(|e| e.tick);
    Ok(chart)
}

fn parse_parent_kind(code: &str) -> Option<NoteKind> {
    match code {
        "TAP" => Some(NoteKind::Tap),
        "CHR" => Some(NoteKind::ExTap),
        "FLK" => Some(NoteKind::Flick),
        "MNE" => Some(NoteKind::Damage),
        "HLD" | "HXD" => Some(NoteKind::Hold),
        "HHD" | "HHX" => Some(NoteKind::HeavenHold),
        "SLD" | "SLC" | "SXD" | "SXC" => Some(NoteKind::Slide),
        _ => None,
    }
}

fn take_matching_entry(
    map: &mut AttachedNoteMap,
    key: (i32, i32, i32),
    note_kind: NoteKind,
    strict: bool,
) -> Option<Note> {
    let list = map.get_mut(&key)?;
    let entry_index = if strict {
        list.iter().position(|(p, _)| *p == Some(note_kind))
    } else {
        list.iter().position(|(p, _)| p.is_none())
    }?;
    let (_, note) = list.remove(entry_index);
    if list.is_empty() {
        map.remove(&key);
    }
    Some(note)
}

fn attach_air_to_note(
    note: &mut Note,
    note_kind: NoteKind,
    strict: bool,
    air_by_key: &mut AttachedNoteMap,
) {
    let key = (note.tick.0, note.x, note.width);
    let has_air = note.children.iter().any(|c| c.kind == NoteKind::Air);
    if !has_air
        && let Some(arrow) = take_matching_entry(air_by_key, key, note_kind, strict)
    {
        note.children.push(arrow);
    }
}

fn attach_air_long_to_note(
    note: &mut Note,
    note_kind: NoteKind,
    strict: bool,
    air_longs: &mut AttachedNoteMap,
) {
    let key = (note.tick.0, note.x, note.width);
    let has_air = note.children.iter().any(|c| c.kind == NoteKind::Air);
    if !has_air
        && let Some(long_note) = take_matching_entry(air_longs, key, note_kind, strict)
    {
        let mut air = Note::new(NoteKind::Air, LongAttribute::None, note.tick, note.x, note.width);
        air.direction = Direction::Up;
        air.air_color = long_note.air_color;
        if long_note.ex_attribute == ExAttribute::Invert {
            air.ex_attribute = ExAttribute::Invert;
        }
        air.children.push(long_note);
        note.children.push(air);
    }
}

fn attach_air_long_to_existing_air(
    note: &mut Note,
    note_kind: NoteKind,
    air_longs: &mut AttachedNoteMap,
) {
    let key = (note.tick.0, note.x, note.width);
    if let Some(air) = note.children.iter_mut().find(|c| c.kind == NoteKind::Air && c.children.is_empty())
        && let Some(long_note) = take_matching_entry(air_longs, key, note_kind, true)
    {
        air.children.push(long_note);
    }
}

fn pop_lowest_chain<K: Eq + std::hash::Hash>(
    index: &mut HashMap<K, Vec<usize>>,
    key: &K,
) -> Option<usize> {
    let bucket = index.get_mut(key)?;
    let (position, &min_index) = bucket.iter().enumerate().min_by_key(|&(_, &entry_index)| entry_index)?;
    bucket.swap_remove(position);
    if bucket.is_empty() {
        index.remove(key);
    }
    Some(min_index)
}

fn pop_lowest_prioritized_chain<K: Eq + std::hash::Hash>(
    index: &mut HashMap<K, Vec<(usize, usize)>>,
    key: &K,
) -> Option<(usize, usize)> {
    let bucket = index.get_mut(key)?;
    let (position, &best) = bucket.iter().enumerate().min_by_key(|&(_, &pair)| pair)?;
    bucket.swap_remove(position);
    if bucket.is_empty() {
        index.remove(key);
    }
    Some(best)
}

fn take_parent_order(
    parent_slots: &mut HashMap<(i32, i32, i32, NoteKind), Vec<usize>>,
    tick: i32,
    x: i32,
    w: i32,
    parent: Option<NoteKind>,
) -> usize {
    let Some(kind) = parent else {
        return usize::MAX;
    };
    pop_lowest_chain(parent_slots, &(tick, x, w, kind)).unwrap_or(usize::MAX)
}

fn build_slides(segments: Vec<RawSlideSegment>) -> Vec<(usize, Note)> {
    // Matches `chusanApp.exe:0x01236ac9`: process segments in file order and scan `notes` from
    // index `0`, attaching to the lowest-index open chain whose tail matches `(tick, x, w, no_line)`.
    let mut chains: Vec<Vec<RawSlideSegment>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32, bool), Vec<usize>> = HashMap::new();

    for segment in segments {
        let key = (segment.start_tick, segment.x0, segment.w0, segment.no_line);
        let attached = pop_lowest_chain(&mut end_index, &key);
        if let Some(chain_index) = attached {
            let end_key = (segment.end_tick, segment.x1, segment.w1, segment.no_line);
            chains[chain_index].push(segment);
            end_index.entry(end_key).or_default().push(chain_index);
        } else {
            let chain_index = chains.len();
            let end_key = (segment.end_tick, segment.x1, segment.w1, segment.no_line);
            chains.push(vec![segment]);
            end_index.entry(end_key).or_default().push(chain_index);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let file_order = first.file_order;
        let mut begin = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(first.start_tick), first.x0, first.w0);
        if let Some(direction) = first.ex_direction {
            begin.ex_attribute = ExAttribute::ExJudge;
            begin.direction = direction;
        }
        if first.no_line {
            begin.no_line = true;
            begin.variation = CRUSH_COLOUR_NONE;
        }
        let length = chain.len();
        for (i, segment) in chain.iter().enumerate() {
            // In chusanApp.exe (`SlideData::init`), SLC/SXC segments are pre-tessellated on-curve
            // linear vertices with `is_joint = false` (no relay bar, no guide/hit SE), while the
            // final segment always ends with a tail joint.
            let attribute = if i + 1 == length {
                LongAttribute::End
            } else if segment.is_curve {
                LongAttribute::Control
            } else {
                LongAttribute::Step
            };
            begin.children.push(Note::new(NoteKind::Slide, attribute, Tick(segment.end_tick), segment.x1, segment.w1));
        }
        out.push((file_order, begin));
    }
    out
}

fn build_air_holds(
    segments: Vec<RawAirHold>,
    parent_slots: &mut HashMap<(i32, i32, i32, NoteKind), Vec<usize>>,
) -> Vec<(i32, i32, i32, Option<NoteKind>, Note)> {
    // Matches `chusanApp.exe:0x012375d9..0x012377e1`:
    // - Process in file order and attach to the lowest parent-note-order chain when parent is
    //   `AHD`/`AHX` (`0x12376cb`: `AHX` skips emitting an interior AirAction but still extends).
    // - An interior joint gets `Step` if the preceding segment was `AHD`, or `Control` if `AHX`.
    // - The tail gets `End` if `AHD`, or `EndNoAction` if `AHX`.
    let mut chains: Vec<Vec<RawAirHold>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32), Vec<(usize, usize)>> = HashMap::new();

    for segment in segments {
        let attached = if segment.parent_is_air_hold {
            pop_lowest_prioritized_chain(&mut end_index, &(segment.start_tick, segment.x, segment.w))
        } else {
            None
        };
        let end_key = (segment.end_tick, segment.x, segment.w);
        let (priority, chain_index) = if let Some((priority, chain_index)) = attached {
            chains[chain_index].push(segment);
            (priority, chain_index)
        } else {
            let priority = take_parent_order(parent_slots, segment.start_tick, segment.x, segment.w, segment.parent);
            let chain_index = chains.len();
            chains.push(vec![segment]);
            (priority, chain_index)
        };
        end_index.entry(end_key).or_default().push((priority, chain_index));
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(first.start_tick), first.x, first.w);
        begin.height = DEFAULT_AIR_LONG_HEIGHT;
        begin.air_color = first.air_color;
        if first.invert {
            begin.ex_attribute = ExAttribute::Invert;
        }
        let length = chain.len();
        for (i, segment) in chain.iter().enumerate() {
            let attribute = if i + 1 == length {
                if segment.no_end_action { LongAttribute::EndNoAction } else { LongAttribute::End }
            } else if segment.no_end_action {
                LongAttribute::Control
            } else {
                LongAttribute::Step
            };
            let mut point = Note::new(NoteKind::AirHold, attribute, Tick(segment.end_tick), segment.x, segment.w);
            point.height = DEFAULT_AIR_LONG_HEIGHT;
            begin.children.push(point);
        }
        out.push((first.start_tick, first.x, first.w, first.parent, begin));
    }
    out
}

type AirSlideKey = (i32, i32, i32, i32, bool);

fn build_air_slides(
    segments: Vec<RawAirSlideSegment>,
    parent_slots: &mut HashMap<(i32, i32, i32, NoteKind), Vec<usize>>,
) -> Vec<(i32, i32, i32, Option<NoteKind>, Note)> {
    // Matches `chusanApp.exe:0x012378fa..0x01237ad0`: process in file order and attach to the
    // lowest parent-note-order chain when parent is `ASD`/`ASC`/`ASX` AND the chain's last segment
    // has the matching `no_end_action` flag (`0x1237ac8`); ground-parent records start a new chain.
    let mut chains: Vec<Vec<RawAirSlideSegment>> = Vec::new();
    let mut end_index: HashMap<AirSlideKey, Vec<(usize, usize)>> = HashMap::new();

    for segment in segments {
        let attached = segment.parent_air_slide_no_action.and_then(|parent_no_action| {
            pop_lowest_prioritized_chain(&mut end_index, &(segment.start_tick, segment.x0, segment.w0, segment.h0, parent_no_action))
        });
        let end_key = (segment.end_tick, segment.x1, segment.w1, segment.h1, segment.no_end_action);
        let (priority, chain_index) = if let Some((priority, chain_index)) = attached {
            chains[chain_index].push(segment);
            (priority, chain_index)
        } else {
            let priority = take_parent_order(parent_slots, segment.start_tick, segment.x0, segment.w0, segment.parent);
            let chain_index = chains.len();
            chains.push(vec![segment]);
            (priority, chain_index)
        };
        end_index.entry(end_key).or_default().push((priority, chain_index));
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(first.start_tick), first.x0, first.w0);
        begin.height = first.h0;
        begin.variation = first.color;
        begin.air_color = first.air_color;
        if first.invert {
            begin.ex_attribute = ExAttribute::Invert;
        }
        let length = chain.len();
        for (i, segment) in chain.iter().enumerate() {
            let attribute = if i + 1 == length {
                // `chusanApp.exe:0x012378b0`: `ASC` (`0x28`) / `ASX` omit the end Air-Action box;
                // `ASD` (`0x27`) places one.
                if segment.no_end_action { LongAttribute::EndNoAction } else { LongAttribute::End }
            } else if segment.no_end_action {
                LongAttribute::Control
            } else {
                LongAttribute::Step
            };
            let mut point = Note::new(NoteKind::AirSlide, attribute, Tick(segment.end_tick), segment.x1, segment.w1);
            point.height = segment.h1;
            begin.children.push(point);
        }
        out.push((first.start_tick, first.x0, first.w0, first.parent, begin));
    }
    out
}

type AirCrushKey = (i32, i32, i32, i32, i32, u8, ExAttribute);

fn build_air_crushes(segments: Vec<RawAirCrushSegment>) -> Vec<Note> {
    let mut chains: Vec<Vec<RawAirCrushSegment>> = Vec::new();
    let mut end_index: HashMap<AirCrushKey, Vec<usize>> = HashMap::new();

    for segment in segments {
        let key = (segment.start_tick, segment.x0, segment.w0, segment.h0, segment.interval, segment.color, segment.axis);
        let attached = pop_lowest_chain(&mut end_index, &key);
        if let Some(chain_index) = attached {
            let end_key = (segment.end_tick, segment.x1, segment.w1, segment.h1, segment.interval, segment.color, segment.axis);
            chains[chain_index].push(segment);
            end_index.entry(end_key).or_default().push(chain_index);
        } else {
            let chain_index = chains.len();
            let end_key = (segment.end_tick, segment.x1, segment.w1, segment.h1, segment.interval, segment.color, segment.axis);
            chains.push(vec![segment]);
            end_index.entry(end_key).or_default().push(chain_index);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(first.start_tick), first.x0, first.w0);
        begin.height = first.h0;
        begin.variation = first.color;
        begin.ex_attribute = first.axis;
        begin.crush_interval = first.interval;
        let length = chain.len();
        for (i, segment) in chain.iter().enumerate() {
            let attribute = if i + 1 == length { LongAttribute::End } else { LongAttribute::Control };
            let mut point = Note::new(NoteKind::AirCrush, attribute, Tick(segment.end_tick), segment.x1, segment.w1);
            point.height = segment.h1;
            begin.children.push(point);
        }
        out.push(begin);
    }
    out
}

type AirStringKey = (i32, i32, i32, i32, i32, u8);

fn build_air_strings(segments: Vec<RawAirStringSegment>) -> Vec<Note> {
    let mut chains: Vec<Vec<RawAirStringSegment>> = Vec::new();
    let mut end_index: HashMap<AirStringKey, Vec<usize>> = HashMap::new();

    for segment in segments {
        let key = (segment.start_tick, segment.x0, segment.w0, segment.h0_a, segment.h0_b, segment.color);
        let attached = pop_lowest_chain(&mut end_index, &key);
        let end_key = (segment.end_tick, segment.x1, segment.w1, segment.h1_a, segment.h1_b, segment.color);
        if let Some(chain_index) = attached {
            chains[chain_index].push(segment);
            end_index.entry(end_key).or_default().push(chain_index);
        } else {
            let chain_index = chains.len();
            chains.push(vec![segment]);
            end_index.entry(end_key).or_default().push(chain_index);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirString, LongAttribute::Begin, Tick(first.start_tick), first.x0, first.w0);
        begin.height = first.h0_a;
        begin.secondary_height = first.h0_b;
        begin.variation = first.color;
        let length = chain.len();
        for (i, segment) in chain.iter().enumerate() {
            let attribute = if i + 1 == length { LongAttribute::End } else { LongAttribute::Control };
            let mut point = Note::new(NoteKind::AirString, attribute, Tick(segment.end_tick), segment.x1, segment.w1);
            point.height = segment.h1_a;
            point.secondary_height = segment.h1_b;
            begin.children.push(point);
        }
        out.push(begin);
    }
    out
}

type FourInts = (
    Result<i32, std::num::ParseIntError>,
    Result<i32, std::num::ParseIntError>,
    Result<i32, std::num::ParseIntError>,
    Result<i32, std::num::ParseIntError>,
);

fn parse_4i(columns: &[&str]) -> FourInts {
    (
        columns[0].trim().parse::<i32>(),
        columns[1].trim().parse::<i32>(),
        columns[2].trim().parse::<i32>(),
        columns[3].trim().parse::<i32>(),
    )
}

fn collect_sla_areas(note: &Note, c2s_timeline: &impl Fn(i32) -> i32, out: &mut Vec<(i32, i32, i32, i32)>) {
    let timeline = c2s_timeline(note.timeline);
    if timeline > 0 {
        out.push((note.tick.0, note.x, note.width, timeline));
    }
    for child in &note.children {
        collect_sla_areas(child, c2s_timeline, out);
    }
}

/// Serializes a [`Chart`] into native CHUNITHM `.c2s` format (384 TPB).
#[must_use]
#[allow(clippy::too_many_lines, reason = "single-pass c2s serializer covering all CHUNITHM note and event opcodes")]
pub fn write(chart: &Chart) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(INITIAL_OUTPUT_CAPACITY);
    let difficulty_code = match chart.metadata.difficulty {
        Difficulty::Basic => 0,
        Difficulty::Advanced => 1,
        Difficulty::Expert => 2,
        Difficulty::Master => 3,
        Difficulty::Ultima => 4,
        Difficulty::WorldsEnd => 5,
    };
    let bpm0 = chart.events.bpm_changes.first().map_or(DEFAULT_BPM, |b| b.bpm);
    let bpm_def = chart.metadata.c2s_bpm_def.unwrap_or([bpm0, bpm0, bpm0, bpm0]);
    let (numerator0, denominator0) = chart
        .events
        .time_signatures
        .first()
        .map_or(COMMON_TIME, |m| (m.numerator.max(1), m.denominator.max(1)));
    let level = if chart.metadata.chart_constant > 0.0 {
        chart.metadata.chart_constant
    } else {
        chart.metadata.play_level.trim_end_matches('+').parse::<f64>().unwrap_or(1.0)
    };
    let (ver_a, ver_b) = chart
        .metadata
        .c2s_version
        .as_ref()
        .map_or(("1.13.00", "1.13.00"), |(a, b)| (a.as_str(), b.as_str()));
    let music_id = chart.metadata.c2s_music_id.unwrap_or(0);
    let sequence_id = chart.metadata.c2s_sequence_id.unwrap_or(0);
    let to_pos = |tick: Tick| tick_to_c2s_bar_tick(tick, C2S_TICKS_PER_BAR);
    let to_len = |delta: i32| ticks_to_c2s_length(delta, C2S_TICKS_PER_BAR);
    let clock_def = chart
        .events
        .c2s_clock_definition_ticks
        .map_or(DEFAULT_CLOCK_DEFINITION, to_len);
    let tutorial_flag = i32::from(chart.metadata.tutorial);

    let _ = writeln!(out, "VERSION\t{ver_a}\t{ver_b}");
    let _ = writeln!(out, "MUSIC\t{music_id}");
    let _ = writeln!(out, "SEQUENCEID\t{sequence_id}");
    let _ = writeln!(out, "DIFFICULT\t{difficulty_code:02}");
    let _ = writeln!(out, "LEVEL\t{level:.1}");
    let _ = writeln!(out, "CREATOR\t{}", chart.metadata.designer);
    let _ = writeln!(out, "BPM_DEF\t{:.3}\t{:.3}\t{:.3}\t{:.3}", bpm_def[0], bpm_def[1], bpm_def[2], bpm_def[3]);
    let _ = writeln!(out, "MET_DEF\t{denominator0}\t{numerator0}");
    let _ = writeln!(out, "RESOLUTION\t384");
    let _ = writeln!(out, "CLK_DEF\t{clock_def}");
    let _ = writeln!(out, "PROGJUDGE_BPM\t{:.3}", chart.metadata.progress_judge_bpm);
    let _ = writeln!(out, "PROGJUDGE_AER\t{:.3}", chart.metadata.progress_judge_aer);
    let _ = writeln!(out, "TUTORIAL\t{tutorial_flag}");
    let _ = writeln!(out);

    for bpm in &chart.events.bpm_changes {
        let (m, t) = to_pos(bpm.tick);
        let _ = writeln!(out, "BPM\t{m}\t{t}\t{:.3}", bpm.bpm);
    }
    if chart.events.c2s_met_events.is_empty() {
        for time_signature in &chart.events.time_signatures {
            let (m, t) = to_pos(chart.events.bar_tick(time_signature.bar.max(0)));
            let _ = writeln!(out, "MET\t{m}\t{t}\t{}\t{}", time_signature.denominator.max(1), time_signature.numerator.max(1));
        }
    } else {
        for &(met_tick, number, denominator) in &chart.events.c2s_met_events {
            let (m, t) = to_pos(met_tick);
            let _ = writeln!(out, "MET\t{m}\t{t}\t{denominator}\t{number}");
        }
    }
    // Scroll speeds are step changes per timeline; `chusanApp.exe` reads them as additive
    // `(speed - 1)` intervals (`soflan_eval_core` `0x01234500`), so each non-unit step is written
    // as one interval lasting until the next change on its timeline (`SFL` for the main
    // timeline, `SLP ... timeline` otherwise). Non-main notes get a 1-tick half-open `SLA` below.
    let main_timeline = chart.metadata.main_timeline;
    let c2s_timeline = |timeline: i32| {
        if timeline == main_timeline {
            0
        } else if timeline == 0 {
            main_timeline
        } else {
            timeline
        }
    };
    let c2s_abs = |tick: i32| {
        let (m, t) = to_pos(Tick(tick));
        m * C2S_TICKS_PER_BAR + t
    };
    let mut chart_end = 0_i32;
    for n in &chart.notes {
        chart_end = chart_end.max(max_note_tick(n).0);
    }
    for e in &chart.events.scroll_speeds {
        chart_end = chart_end.max(e.tick.0);
    }
    chart_end += TICKS_PER_BAR;
    let mut speeds: Vec<(i32, i32, f64)> =
        chart.events.scroll_speeds.iter().map(|s| (c2s_timeline(s.timeline), s.tick.0, s.speed)).collect();
    speeds.sort_by_key(|&(timeline, tick, _)| (timeline, tick));
    for (i, &(timeline, tick, speed)) in speeds.iter().enumerate() {
        if (speed - 1.0).abs() <= SPEED_TOLERANCE {
            continue;
        }
        let end = speeds.get(i + 1).filter(|n| n.0 == timeline).map_or(chart_end.max(tick + 1), |n| n.1);
        let duration = c2s_abs(end) - c2s_abs(tick);
        if duration <= 0 {
            continue;
        }
        let (m, t) = to_pos(Tick(tick));
        if timeline == 0 {
            let _ = writeln!(out, "SFL\t{m}\t{t}\t{duration}\t{speed:.6}");
        } else {
            let _ = writeln!(out, "SLP\t{m}\t{t}\t{duration}\t{speed:.6}\t{timeline}");
        }
    }
    let mut areas: Vec<(i32, i32, i32, i32)> = Vec::new();
    for n in &chart.notes {
        collect_sla_areas(n, &c2s_timeline, &mut areas);
    }
    // `chusanApp.exe:0x0122edb0` checks half-open `[start, end)` with `+0.5` c2s-tick tolerance
    // and picks the maximum matching timeline (> 0). Emit 1-c2s-tick intervals so each note at
    // `tick` matches `[tick, tick + 1)` without spilling onto `tick + 1`.
    areas.sort_by_key(|&(tick, x, w, timeline)| (tick, x, w, timeline));
    areas.dedup();
    for (tick, x, w, timeline) in areas {
        let (m, t) = to_pos(Tick(tick));
        let _ = writeln!(out, "SLA\t{m}\t{t}\t{x}\t{w}\t1\t{timeline}");
    }
    for (i, note_speed_change) in chart.events.note_speeds.iter().enumerate() {
        let (m, t) = to_pos(note_speed_change.tick);
        let duration = if note_speed_change.duration > 0 {
            to_len(note_speed_change.duration).max(1)
        } else {
            if (note_speed_change.speed - 1.0).abs() <= SPEED_TOLERANCE {
                continue;
            }
            let end_tick = chart
                .events
                .note_speeds
                .get(i + 1)
                .map_or(chart_end.max(note_speed_change.tick.0 + 1), |next| next.tick.0);
            (c2s_abs(end_tick) - c2s_abs(note_speed_change.tick.0)).max(1)
        };
        let _ = writeln!(out, "DCM\t{m}\t{t}\t{duration}\t{:.6}", note_speed_change.speed);
    }
    let _ = writeln!(out);

    let write_air_long = |out: &mut String, long_note: &Note, parent_opcode: &str| match long_note.kind {
        NoteKind::AirHold => {
            let color = if long_note.air_color != AirColor::Default {
                long_note.air_color.to_c2s_str()
            } else if long_note.ex_attribute == ExAttribute::Invert {
                "PNK"
            } else {
                "DEF"
            };
            let mut previous_tick = long_note.tick.0;
            let mut previous_opcode = parent_opcode;
            for child in &long_note.children {
                let (bar, bar_tick) = to_pos(Tick(previous_tick));
                // Zero-length `AHD` segments exist in retail charts (e.g. `2999_01` bar 113).
                let length = to_len(child.tick.0 - previous_tick);
                let operation = if matches!(child.long_attribute, LongAttribute::Control | LongAttribute::EndNoAction) {
                    "AHX"
                } else {
                    "AHD"
                };
                let _ = writeln!(out, "{operation}\t{bar}\t{bar_tick}\t{}\t{}\t{previous_opcode}\t{length}\t{color}", long_note.x, long_note.width);
                previous_tick = child.tick.0;
                previous_opcode = operation;
            }
        }
        NoteKind::AirSlide => {
            let color = if long_note.air_color != AirColor::Default {
                long_note.air_color.to_c2s_str()
            } else if long_note.ex_attribute == ExAttribute::Invert {
                "PNK"
            } else {
                AirCrushColor::from_variation_byte(long_note.variation).to_c2s_str()
            };
            let mut previous_tick = long_note.tick.0;
            let mut previous_x = long_note.x;
            let mut previous_width = long_note.width;
            let mut previous_height = model_height_to_c2s(long_note.height);
            let mut previous_opcode = parent_opcode;
            for child in &long_note.children {
                let (bar, bar_tick) = to_pos(Tick(previous_tick));
                let length = to_len(child.tick.0 - previous_tick);
                let h1 = model_height_to_c2s(child.height);
                let operation = if matches!(
                    child.long_attribute,
                    LongAttribute::Control | LongAttribute::CurveControl | LongAttribute::EndNoAction
                ) {
                    "ASC"
                } else {
                    "ASD"
                };
                let _ = writeln!(
                    out,
                    "{operation}\t{bar}\t{bar_tick}\t{previous_x}\t{previous_width}\t{previous_opcode}\t{previous_height:.2}\t{length}\t{}\t{}\t{h1:.2}\t{color}",
                    child.x,
                    child.width,
                );
                previous_tick = child.tick.0;
                previous_x = child.x;
                previous_width = child.width;
                previous_height = h1;
                previous_opcode = operation;
            }
        }
        _ => {}
    };

    let write_air_child = |out: &mut String, child: &Note, parent_opcode: &str| {
        let has_air_long = child
            .children
            .iter()
            .any(|s| matches!(s.kind, NoteKind::AirHold | NoteKind::AirSlide));
        if !has_air_long || child.direction != Direction::Up {
            let (m, t) = to_pos(child.tick);
            let (operation, is_down) = match child.direction {
                Direction::Down => ("ADW", true),
                Direction::Left | Direction::UpLeft => ("AUL", false),
                Direction::Right | Direction::UpRight => ("AUR", false),
                Direction::DownLeft => ("ADL", true),
                Direction::DownRight => ("ADR", true),
                _ => ("AIR", false),
            };
            let color = if child.air_color != AirColor::Default {
                child.air_color.to_c2s_str()
            } else if child.ex_attribute == ExAttribute::Invert {
                if is_down { "GRN" } else { "PNK" }
            } else {
                "DEF"
            };
            let _ = writeln!(out, "{operation}\t{m}\t{t}\t{}\t{}\t{parent_opcode}\t{color}", child.x, child.width);
        }
        for sub in &child.children {
            write_air_long(out, sub, parent_opcode);
        }
    };

    let write_attached_airs = |out: &mut String, children: &[Note], parent_opcode: &str| {
        for child in children {
            match child.kind {
                NoteKind::Air => write_air_child(out, child, parent_opcode),
                NoteKind::AirHold | NoteKind::AirSlide => write_air_long(out, child, parent_opcode),
                _ => {}
            }
        }
    };

    for note in &chart.notes {
        let (m, t) = to_pos(note.tick);
        match note.kind {
            NoteKind::Tap => {
                let _ = writeln!(out, "TAP\t{m}\t{t}\t{}\t{}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "TAP");
            }
            NoteKind::ExTap => {
                let direction_name = ExDirection::from_direction(note.direction).to_c2s_str();
                let _ = writeln!(out, "CHR\t{m}\t{t}\t{}\t{}\t{direction_name}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "CHR");
            }
            NoteKind::Flick => {
                let flick_direction = if note.direction == Direction::Right { "R" } else { "L" };
                let _ = writeln!(out, "FLK\t{m}\t{t}\t{}\t{}\t{flick_direction}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "FLK");
            }
            NoteKind::Damage => {
                let _ = writeln!(out, "MNE\t{m}\t{t}\t{}\t{}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "MNE");
            }
            NoteKind::Hold => {
                let end_tick = note.children.last().map_or(note.tick.0 + CHILDLESS_HOLD_TICKS, |c| c.tick.0);
                let length = to_len(end_tick - note.tick.0).max(1);
                if note.ex_attribute == ExAttribute::ExJudge {
                    let direction_name = ExDirection::from_direction(note.direction).to_c2s_str();
                    let _ = writeln!(out, "HXD\t{m}\t{t}\t{}\t{}\t{length}\t{direction_name}", note.x, note.width);
                } else {
                    let _ = writeln!(out, "HLD\t{m}\t{t}\t{}\t{}\t{length}", note.x, note.width);
                }
                write_attached_airs(&mut out, &note.children, "HLD");
                for child in &note.children {
                    if child.kind == NoteKind::Hold {
                        write_attached_airs(&mut out, &child.children, "HLD");
                    }
                }
            }
            NoteKind::HeavenHold => {
                let end = note.children.iter().find(|c| c.kind == NoteKind::HeavenHold);
                let end_tick = end.map_or(note.tick.0 + CHILDLESS_HOLD_TICKS, |c| c.tick.0);
                let length = to_len(end_tick - note.tick.0).max(1);
                let (x1, w1, h1) = end.map_or((note.x, note.width, model_height_to_c2s(note.height)), |c| {
                    (c.x, c.width, model_height_to_c2s(c.height))
                });
                let h0 = model_height_to_c2s(note.height);
                if note.ex_attribute == ExAttribute::ExJudge {
                    let direction_name = ExDirection::from_direction(note.direction).to_c2s_str();
                    let _ = writeln!(
                        out,
                        "HHX\t{m}\t{t}\t{}\t{}\t{h0:.2}\t{length}\t{x1}\t{w1}\t{h1:.2}\t{}\t{direction_name}",
                        note.x, note.width, note.secondary_height
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "HHD\t{m}\t{t}\t{}\t{}\t{h0:.2}\t{length}\t{x1}\t{w1}\t{h1:.2}\t{}",
                        note.x, note.width, note.secondary_height
                    );
                }
                write_attached_airs(&mut out, &note.children, "HHD");
                for child in &note.children {
                    if child.kind == NoteKind::HeavenHold {
                        write_attached_airs(&mut out, &child.children, "HHD");
                    }
                }
            }
            NoteKind::Slide => {
                let mut previous_tick = note.tick.0;
                let mut previous_x = note.x;
                let mut previous_width = note.width;
                let line_style = note.slide_line_style();
                let line_column = if line_style == SlideLineStyle::NoCenterLine { "\tNCL" } else { "" };
                let mut first_segment = true;
                for child in &note.children {
                    if child.kind != NoteKind::Slide {
                        write_attached_airs(&mut out, std::slice::from_ref(child), "SLD");
                        continue;
                    }
                    let (bar, bar_tick) = to_pos(Tick(previous_tick));
                    let length = to_len(child.tick.0 - previous_tick).max(1);
                    let is_curve = matches!(child.long_attribute, LongAttribute::Control | LongAttribute::CurveControl);
                    let operation = if is_curve { "SLC" } else { "SLD" };
                    if first_segment && note.ex_attribute == ExAttribute::ExJudge {
                        // Ex slides mark only their first segment (`SXD`/`SXC`, line column then direction).
                        let ex_opcode = if is_curve { "SXC" } else { "SXD" };
                        let line = line_style.to_c2s_str();
                        let direction_name = ExDirection::from_direction(note.direction).to_c2s_str();
                        let _ = writeln!(
                            out,
                            "{ex_opcode}\t{bar}\t{bar_tick}\t{previous_x}\t{previous_width}\t{length}\t{}\t{}\t{line}\t{direction_name}",
                            child.x,
                            child.width
                        );
                    } else {
                        let _ = writeln!(out, "{operation}\t{bar}\t{bar_tick}\t{previous_x}\t{previous_width}\t{length}\t{}\t{}{line_column}", child.x, child.width);
                    }
                    first_segment = false;
                    write_attached_airs(&mut out, &child.children, operation);
                    previous_tick = child.tick.0;
                    previous_x = child.x;
                    previous_width = child.width;
                }
            }
            NoteKind::Air => {
                write_air_child(&mut out, note, "NONE");
            }
            NoteKind::AirHold | NoteKind::AirSlide => {
                write_air_long(&mut out, note, "NONE");
            }
            NoteKind::AirCrush => {
                let mut previous_tick = note.tick.0;
                let mut previous_x = note.x;
                let mut previous_width = note.width;
                let mut previous_height = model_height_to_c2s(note.height);
                let interval = to_len(note.crush_interval.max(0));
                let color_str = AirCrushColor::from_variation_byte(note.variation).to_c2s_str();
                let axis = note.air_crush_axis();
                for child in &note.children {
                    let (bar, bar_tick) = to_pos(Tick(previous_tick));
                    let length = to_len(child.tick.0 - previous_tick).max(1);
                    let h1 = model_height_to_c2s(child.height);
                    let _ = writeln!(
                        out,
                        "ALD\t{bar}\t{bar_tick}\t{previous_x}\t{previous_width}\t{interval}\t{previous_height:.2}\t{length}\t{}\t{}\t{h1:.2}\t{color_str}{}",
                        child.x,
                        child.width,
                        if axis == AirCrushAxis::Default {
                            String::new()
                        } else {
                            format!("\t{}", axis.to_c2s_str())
                        }
                    );
                    previous_tick = child.tick.0;
                    previous_x = child.x;
                    previous_width = child.width;
                    previous_height = h1;
                }
            }
            NoteKind::AirString => {
                let mut previous_tick = note.tick.0;
                let mut previous_x = note.x;
                let mut previous_width = note.width;
                let mut previous_h_a = model_height_to_c2s(note.height);
                let mut previous_h_b = model_height_to_c2s(note.secondary_height);
                let color_str = AirCrushColor::from_variation_byte(note.variation).to_c2s_str();
                for child in &note.children {
                    let (bar, bar_tick) = to_pos(Tick(previous_tick));
                    let length = to_len(child.tick.0 - previous_tick).max(1);
                    let h1_a = model_height_to_c2s(child.height);
                    let h1_b = model_height_to_c2s(child.secondary_height);
                    let _ = writeln!(
                        out,
                        "ASO\t{bar}\t{bar_tick}\t{previous_x}\t{previous_width}\t{previous_h_a:.2}\t{previous_h_b:.2}\t{length}\t{}\t{}\t{h1_a:.2}\t{h1_b:.2}\t{color_str}",
                        child.x, child.width
                    );
                    previous_tick = child.tick.0;
                    previous_x = child.x;
                    previous_width = child.width;
                    previous_h_a = h1_a;
                    previous_h_b = h1_b;
                }
            }
            NoteKind::Click => {
                let _ = writeln!(out, "CLK\t{m}\t{t}");
            }
            NoteKind::Reserved12 | NoteKind::Reserved13 => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note_signature(n: &Note, out: &mut Vec<String>) {
        out.push(format!(
            "{:?} {:?} {} {} {} {} tl{} {:?} {:?} {}",
            n.kind, n.long_attribute, n.tick.0, n.x, n.width, n.height, n.timeline, n.direction, n.ex_attribute, n.variation
        ));
        for c in &n.children {
            note_signature(c, out);
        }
    }

    fn chart_signature(c: &Chart) -> (Vec<String>, Vec<String>) {
        let mut notes = Vec::new();
        for n in &c.notes {
            note_signature(n, &mut notes);
        }
        notes.sort();
        let mut speeds: Vec<String> =
            c.events.scroll_speeds.iter().map(|e| format!("tl{} {} {:.6}", e.timeline, e.tick.0, e.speed)).collect();
        speeds.sort();
        (notes, speeds)
    }

    #[test]
    fn write_preserves_timelines_ex_notes_and_directions() {
        let sample = "\
VERSION\t1.13.00\t1.13.00
BPM_DEF\t195.000\t195.000\t195.000\t195.000
MET_DEF\t4\t4
RESOLUTION\t384

BPM\t0\t0\t195.000
MET\t0\t0\t4\t4
SLP\t2\t0\t384\t0.250000\t0
SLP\t3\t0\t24\t1000.000000\t6
SLP\t3\t24\t360\t-1.000000\t6
SLP\t3\t0\t96\t-1.000000\t2
SLA\t3\t0\t0\t4\t96\t6
SLA\t3\t96\t0\t4\t1\t2

CLK\t0\t0
CHR\t1\t0\t0\t4\tLS
CHR\t1\t0\t4\t4\tRS
CHR\t1\t0\t8\t4\tLC
CHR\t1\t0\t12\t4\tBS
FLK\t1\t192\t0\t4\tL
FLK\t1\t192\t4\t4\tR
HXD\t3\t0\t0\t4\t96\tDW
TAP\t3\t0\t4\t4
SXC\t4\t0\t0\t4\t48\t2\t4\tSLD\tCE
SLD\t4\t48\t2\t4\t48\t4\t4\tSLD
ASC\t5\t0\t0\t6\tTAP\t6.0\t96\t0\t4\t1.0\tDEF
ASC\t5\t96\t0\t4\tASC\t1.0\t0\t0\t4\t1.0\tDEF
ASC\t5\t96\t0\t4\tASC\t1.0\t96\t0\t4\t2.0\tDEF
TAP\t5\t0\t0\t6
";
        let a = parse(sample).expect("parse");
        let b = parse(&write(&a)).expect("reparse");
        assert_eq!(chart_signature(&a), chart_signature(&b));
        assert!(a.notes.iter().any(|n| n.timeline == 6), "SLA must assign timeline 6");
        assert!(a.events.scroll_speeds.iter().any(|s| s.timeline == 6));
    }

    #[test]
    fn parses_basic_c2s() {
        let sample = "\
VERSION\t1.08.00\t1.08.00
MUSIC\t3
DIFFICULT\t03
LEVEL\t13.5
CREATOR\tTester
BPM_DEF\t170.000\t170.000\t170.000\t170.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t170.000
MET\t0\t0\t4\t4
TAP\t1\t0\t4\t4
CHR\t1\t192\t8\t4\tUP
HLD\t2\t0\t0\t4\t192
AIR\t2\t192\t0\t4\tHLD
SLD\t3\t0\t0\t4\t192\t4\t4
SLC\t3\t192\t4\t4\t192\t8\t4
ALD\t4\t0\t4\t4\t0\t1.0\t384\t8\t4\t2.0\tCYN
";
        let chart = parse(sample).expect("parse sample c2s");
        assert_eq!(chart.metadata.difficulty, Difficulty::Master);
        assert_eq!(chart.metadata.play_level, "13+");
        assert_eq!(chart.metadata.designer, "Tester");
        assert_eq!(chart.events.bpm_changes.len(), 1);
        assert_eq!(chart.notes.len(), 5);
        // Hold at bar 2 should have End child with attached Air arrow.
        let hold = chart.notes.iter().find(|n| n.kind == NoteKind::Hold).unwrap();
        assert_eq!(hold.children.len(), 1);
        assert_eq!(hold.children[0].children.len(), 1);
        assert_eq!(hold.children[0].children[0].kind, NoteKind::Air);
        // Slide at bar 3 should chain into 2 children (Step + End).
        let slide = chart.notes.iter().find(|n| n.kind == NoteKind::Slide).unwrap();
        assert_eq!(slide.children.len(), 2);
    }

    #[test]
    fn non_4_4_met_keeps_fixed_grid_timing_and_chains_slides() {
        // Matches real CHUNITHM charts like music0045 (6/4 -> 8/4 -> 4/4) and music0024 (8/4).
        let sample = "\
VERSION\t1.08.00\t1.08.00
BPM_DEF\t252.000\t252.000\t252.000\t252.000
MET_DEF\t4\t6
RESOLUTION\t384
BPM\t0\t0\t252.000
MET\t0\t0\t4\t6
MET\t46\t192\t4\t8
MET\t70\t192\t4\t4
TAP\t3\t192\t0\t8
SLC\t5\t352\t8\t4\t64\t10\t4
SLD\t6\t32\t10\t4\t64\t12\t4
";
        let chart = parse(sample).expect("parse non-4/4 c2s");

        // Time signatures decoded as (numerator, denominator) at exact musical bar indices.
        assert_eq!(chart.events.time_signatures.len(), 3);
        assert_eq!((chart.events.time_signatures[0].bar, chart.events.time_signatures[0].numerator, chart.events.time_signatures[0].denominator), (0, 6, 4));
        assert_eq!((chart.events.time_signatures[1].bar, chart.events.time_signatures[1].numerator, chart.events.time_signatures[1].denominator), (31, 8, 4));
        assert_eq!((chart.events.time_signatures[2].bar, chart.events.time_signatures[2].numerator, chart.events.time_signatures[2].denominator), (43, 4, 4));
        assert_eq!(chart.events.bar_tick(31), Tick((46 * 384 + 192) * 5));
        assert_eq!(chart.events.bar_tick(43), Tick((70 * 384 + 192) * 5));

        // TAP at bar 3, tick 192 is always on the fixed 4/4 grid: 1344 c2s ticks = 6720 model ticks = 3.3333s at 252 BPM.
        let tap = chart.notes.iter().find(|n| n.kind == NoteKind::Tap).unwrap();
        assert_eq!(tap.tick, Tick(6720));
        assert!((chart.events.seconds_at(tap.tick) - (14.0 * 60.0 / 252.0)).abs() < 1e-6);

        // Slide crossing bar 5 -> bar 6 must chain into ONE Slide root (not two!), with SLC -> LongAttr::Control.
        let slides: Vec<&Note> = chart.notes.iter().filter(|n| n.kind == NoteKind::Slide).collect();
        assert_eq!(slides.len(), 1, "bar-crossing slide must remain a single chained Slide");
        assert_eq!(slides[0].children.len(), 2);
        assert_eq!(slides[0].children[0].long_attribute, LongAttribute::Control);
        assert_eq!(slides[0].children[1].long_attribute, LongAttribute::End);
    }

    #[test]
    fn write_roundtrips_fixed_grid_and_met_order() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![
            TimeSignature { id: ObjectId::new(), bar: 0, numerator: 6, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 2, numerator: 4, denominator: 4 },
        ];
        // Hold of 1 beat (480 model ticks = 96 c2s ticks) at tick 1920 (bar 1, tick 0).
        let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(1920), 0, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(2400), 0, 4));
        chart.notes.push(hold);

        // Slide with Control vertex + End.
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(3840), 2, 4);
        slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Control, Tick(4320), 6, 4));
        slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(4800), 10, 4));
        chart.notes.push(slide);

        let text = write(&chart);
        assert!(text.contains("MET_DEF\t4\t6\n"), "MET_DEF must write denominator then numerator");
        assert!(text.contains("MET\t3\t0\t4\t4\n"), "2 bars of 6/4 = 3 fixed 4/4 bars");
        assert!(text.contains("HLD\t1\t0\t0\t4\t96\n"), "480 model ticks = 96 c2s ticks");
        assert!(text.contains("SLC\t2\t0\t2\t4\t96\t6\t4\n"), "Control vertex writes SLC");

        let reparsed = parse(&text).expect("reparse written c2s");
        assert_eq!(reparsed.events.time_signatures.len(), 2);
        assert_eq!((reparsed.events.time_signatures[0].numerator, reparsed.events.time_signatures[0].denominator), (6, 4));
        assert_eq!((reparsed.events.time_signatures[1].bar, reparsed.events.time_signatures[1].numerator, reparsed.events.time_signatures[1].denominator), (2, 4, 4));
        let re_hold = reparsed.notes.iter().find(|n| n.kind == NoteKind::Hold).unwrap();
        assert_eq!(re_hold.tick, Tick(1920));
        assert_eq!(re_hold.children[0].tick, Tick(2400));
        let re_slide = reparsed.notes.iter().find(|n| n.kind == NoteKind::Slide).unwrap();
        assert_eq!(re_slide.children.len(), 2);
        assert_eq!(re_slide.children[0].long_attribute, LongAttribute::Control);
        assert_eq!(re_slide.children[1].long_attribute, LongAttribute::End);
    }

    #[test]
    fn stp_and_overlapping_sfl_accumulate_additively_like_chusan_app() {
        // Matches `chusanApp.exe` `soflan_eval_core` (`0x01234500`):
        // effective_speed(t) = 1.0 + sum_{seg covering t} (seg.speed - 1.0).
        let sample = "\
VERSION\t1.08.00\t1.08.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
SFL\t0\t0\t384\t0.500000
STP\t0\t96\t96
SFL\t1\t0\t192\t2.000000
";
        let chart = parse(sample).expect("parse stp/sfl sample");
        let speeds: Vec<(i32, f64)> = chart
            .events
            .scroll_speeds
            .iter()
            .filter(|s| s.timeline == 0)
            .map(|s| (s.tick.0, s.speed))
            .collect();
        // Tick 0: 0.5; tick 480 (96*5): 1.0 + (-0.5) + (-1.0) = -0.5; tick 960 (192*5): back to 0.5;
        // tick 1920 (384*5): 1.0 + (2.0 - 1.0) = 2.0 (adjacent SFL); tick 2880 (576*5): 1.0.
        assert_eq!(speeds.len(), 5, "got speeds: {speeds:?}");
        assert_eq!(speeds[0].0, 0);
        assert!((speeds[0].1 - 0.5).abs() < 1e-6);
        assert_eq!(speeds[1].0, 480);
        assert!((speeds[1].1 - (-0.5)).abs() < 1e-6);
        assert_eq!(speeds[2].0, 960);
        assert!((speeds[2].1 - 0.5).abs() < 1e-6);
        assert_eq!(speeds[3].0, 1920);
        assert!((speeds[3].1 - 2.0).abs() < 1e-6);
        assert_eq!(speeds[4].0, 2880);
        assert!((speeds[4].1 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ald_color_codes_match_chusan_app_table() {
        // Exact `chusanApp.exe` `0x1c75f20` table: DEF=0..BLK=14, NON=CRUSH_COLOUR_NONE.
        let expected = [
            ("DEF", 0u8),
            ("RED", 1),
            ("ORN", 2),
            ("YEL", 3),
            ("LIM", 4),
            ("GRN", 5),
            ("AQA", 6),
            ("CYN", 7),
            ("DGR", 8),
            ("BLU", 9),
            ("PPL", 10),
            ("VLT", 11),
            ("PNK", 12),
            ("GRY", 13),
            ("BLK", 14),
            ("NON", CRUSH_COLOUR_NONE),
        ];
        for &(code, entry_index) in &expected {
            let parsed = AirCrushColor::from_c2s_str(code);
            assert_eq!(parsed.to_variation_byte(), entry_index, "AirCrushColor::from_c2s_str({code})");
            assert_eq!(AirCrushColor::from_variation_byte(entry_index).to_c2s_str(), code, "to_c2s_str({entry_index})");
        }
    }

    #[test]
    fn standalone_asc_parses_as_end_no_action_and_roundtrips() {
        let sample = "\
VERSION\t1.08.00\t1.08.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
ASC\t1\t0\t0\t2\tNONE\t5.0\t96\t0\t2\t15.0\tDEF
ASD\t2\t0\t4\t4\tNONE\t5.0\t96\t8\t4\t5.0\tDEF
";
        let chart = parse(sample).expect("parse ASC/ASD sample");
        let slides: Vec<&Note> = chart.notes.iter().filter(|n| n.kind == NoteKind::AirSlide).collect();
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].children.len(), 1);
        assert_eq!(slides[0].children[0].long_attribute, LongAttribute::EndNoAction);
        assert_eq!(slides[1].children.len(), 1);
        assert_eq!(slides[1].children[0].long_attribute, LongAttribute::End);

        let written = write(&chart);
        assert!(written.contains("ASC\t1\t0\t0\t2\tNONE\t5.00\t96\t0\t2\t15.00\tDEF\n"), "{written}");
        assert!(written.contains("ASD\t2\t0\t4\t4\tNONE\t5.00\t96\t8\t4\t5.00\tDEF\n"), "{written}");
        let reparsed = parse(&written).expect("reparse ASC/ASD");
        let re_slides: Vec<&Note> = reparsed.notes.iter().filter(|n| n.kind == NoteKind::AirSlide).collect();
        assert_eq!(re_slides[0].children[0].long_attribute, LongAttribute::EndNoAction);
        assert_eq!(re_slides[1].children[0].long_attribute, LongAttribute::End);
    }

    #[test]
    fn air_inversion_and_ahd_ahx_chaining_match_chusan_app() {
        let sample = "\
VERSION\t1.13.00\t1.13.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
TAP\t1\t0\t0\t4
AIR\t1\t0\t0\t4\tTAP\tPNK
TAP\t1\t96\t4\t4
AIR\t1\t96\t4\t4\tTAP\tGRN
TAP\t1\t192\t8\t4
ADW\t1\t192\t8\t4\tTAP\tGRN
TAP\t1\t288\t12\t4
ADW\t1\t288\t12\t4\tTAP\tPNK
TAP\t2\t0\t4\t4
AIR\t2\t0\t4\t4\tTAP\tDEF
AHD\t2\t0\t4\t4\tTAP\t96\tDEF
AHX\t2\t96\t4\t4\tAHD\t96\tDEF
AHD\t2\t192\t4\t4\tAHX\t96\tDEF
AHX\t2\t288\t4\t4\tAHD\t96\tDEF
";
        let chart = parse(sample).expect("parse AIR/AHD/AHX sample");
        assert!(!chart.metadata.extended_field);

        let taps: Vec<&Note> = chart.notes.iter().filter(|n| n.kind == NoteKind::Tap).collect();
        assert_eq!(taps.len(), 5);
        assert_eq!(taps[0].children[0].ex_attribute, ExAttribute::Invert, "AIR + PNK must invert");
        assert_eq!(taps[1].children[0].ex_attribute, ExAttribute::None, "AIR + GRN is default (not inverted)");
        assert_eq!(taps[2].children[0].ex_attribute, ExAttribute::Invert, "ADW + GRN must invert");
        assert_eq!(taps[3].children[0].ex_attribute, ExAttribute::None, "ADW + PNK is default (not inverted)");

        let air = &taps[4].children[0];
        assert_eq!(air.kind, NoteKind::Air);
        assert_eq!(air.children.len(), 1, "chained AHD/AHX must merge into one AirHold");
        let note = &air.children[0];
        assert_eq!(note.kind, NoteKind::AirHold);
        assert_eq!(note.ex_attribute, ExAttribute::None, "AHX must not set ExJudge");
        let attributes: Vec<LongAttribute> = note.children.iter().map(|c| c.long_attribute).collect();
        assert_eq!(attributes, vec![LongAttribute::Step, LongAttribute::Control, LongAttribute::Step, LongAttribute::EndNoAction]);

        let written = write(&chart);
        assert!(written.contains("AIR\t1\t0\t0\t4\tTAP\tPNK\n"), "{written}");
        assert!(written.contains("ADW\t1\t192\t8\t4\tTAP\tGRN\n"), "{written}");
        assert!(written.contains("AHD\t2\t0\t4\t4\tTAP\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHX\t2\t96\t4\t4\tAHD\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHD\t2\t192\t4\t4\tAHX\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHX\t2\t288\t4\t4\tAHD\t96\tDEF\n"), "{written}");

        let reparsed = parse(&written).expect("reparse written AHD/AHX");
        let re_ah = &reparsed.notes.iter().filter(|n| n.kind == NoteKind::Tap).nth(4).unwrap().children[0].children[0];
        let re_attributes: Vec<LongAttribute> = re_ah.children.iter().map(|c| c.long_attribute).collect();
        assert_eq!(re_attributes, attributes);
    }

    #[test]
    fn air_slide_chaining_parent_disambiguation_and_legacy_7column_sld() {
        let sample = "\
VERSION\t1.01.00\t1.01.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
MNE\t1\t0\t4\t4
TAP\t1\t0\t4\t4
AIR\t1\t0\t4\t4\tMNE\tDEF
ADW\t1\t0\t4\t4\tTAP\tDEF
TAP\t2\t0\t0\t4
ASD\t2\t0\t0\t4\tTAP\t5.0\t96\t4\t4\t5.0\tDEF
ASC\t2\t96\t4\t4\tASD\t5.0\t96\t8\t4\t5.0\tDEF
TAP\t2\t192\t8\t4
ASD\t2\t192\t8\t4\tTAP\t5.0\t96\t12\t4\t5.0\tDEF
SLD\t3\t0\t2\t4\t96\t6
";
        let chart = parse(sample).expect("parse disambiguation + legacy SLD");
        let mine = chart.notes.iter().find(|n| n.kind == NoteKind::Damage).unwrap();
        assert_eq!(mine.children.len(), 1);
        assert_eq!(mine.children[0].direction, Direction::Up);

        let tap_bar1 = chart.notes.iter().find(|n| n.kind == NoteKind::Tap && n.tick == Tick(1920)).unwrap();
        assert_eq!(tap_bar1.children.len(), 1);
        assert_eq!(tap_bar1.children[0].direction, Direction::Down);

        // Bar 2 tick 0 TAP has one 2-segment AirSlide (ASD -> ASC) with an implicit AIR-UP wrapper,
        // while bar 2 tick 192 TAP starts a fresh AirSlide with its own implicit AIR-UP wrapper.
        let tap_bar2_start = chart.notes.iter().find(|n| n.kind == NoteKind::Tap && n.tick == Tick(3840)).unwrap();
        assert_eq!(tap_bar2_start.children.len(), 1);
        assert_eq!(tap_bar2_start.children[0].kind, NoteKind::Air);
        assert_eq!(tap_bar2_start.children[0].direction, Direction::Up);
        assert_eq!(tap_bar2_start.children[0].children.len(), 1);
        assert_eq!(tap_bar2_start.children[0].children[0].kind, NoteKind::AirSlide);
        assert_eq!(tap_bar2_start.children[0].children[0].children.len(), 2);
        assert_eq!(tap_bar2_start.children[0].children[0].children[0].long_attribute, LongAttribute::Step);
        assert_eq!(tap_bar2_start.children[0].children[0].children[1].long_attribute, LongAttribute::EndNoAction);

        let tap_bar2_mid = chart.notes.iter().find(|n| n.kind == NoteKind::Tap && n.tick == Tick(4800)).unwrap();
        assert_eq!(tap_bar2_mid.children.len(), 1);
        assert_eq!(tap_bar2_mid.children[0].kind, NoteKind::Air);
        assert_eq!(tap_bar2_mid.children[0].direction, Direction::Up);
        assert_eq!(tap_bar2_mid.children[0].children.len(), 1);
        assert_eq!(tap_bar2_mid.children[0].children[0].kind, NoteKind::AirSlide);
        assert_eq!(tap_bar2_mid.children[0].children[0].children.len(), 1);

        // v1.01.00 7-column SLD defaults end width to start width (4).
        let slide = chart.notes.iter().find(|n| n.kind == NoteKind::Slide).unwrap();
        assert_eq!(slide.children.len(), 1);
        assert_eq!((slide.children[0].x, slide.children[0].width), (6, 4));
    }

    #[test]
    fn implicit_air_up_synthesized_for_legacy_ahd_without_air_record() {
        // Matches older `.c2s` charts such as `0436_03.c2s` (`AHD` directly on `TAP` or `SLD` end).
        let sample = "\
VERSION\t1.01.00\t1.01.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
TAP\t1\t0\t6\t4
AHD\t1\t0\t6\t4\tTAP\t64
SLD\t2\t0\t2\t4\t96\t6\t4
AHD\t2\t96\t6\t4\tSLD\t96
";
        let chart = parse(sample).expect("parse legacy AHD without explicit AIR");
        let tap = chart.notes.iter().find(|n| n.kind == NoteKind::Tap).unwrap();
        assert_eq!(tap.children.len(), 1);
        assert_eq!(tap.children[0].kind, NoteKind::Air);
        assert_eq!(tap.children[0].direction, Direction::Up);
        assert_eq!(tap.children[0].children.len(), 1);
        assert_eq!(tap.children[0].children[0].kind, NoteKind::AirHold);

        let slide = chart.notes.iter().find(|n| n.kind == NoteKind::Slide).unwrap();
        let slide_end = slide.children.iter().find(|c| c.long_attribute == LongAttribute::End).unwrap();
        assert_eq!(slide_end.children.len(), 1);
        assert_eq!(slide_end.children[0].kind, NoteKind::Air);
        assert_eq!(slide_end.children[0].direction, Direction::Up);
        assert_eq!(slide_end.children[0].children[0].kind, NoteKind::AirHold);
    }

    #[test]
    fn extended_field_and_high_ald_height_match_chusan_app() {
        let sample = "\
VERSION\t1.13.00\t1.13.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
BPM\t0\t0\t120.000
MNE\t1\t0\t-20\t4
AIR\t1\t0\t0\t1\tMNE\tDEF
TAP\t1\t96\t28\t4
ALD\t2\t0\t4\t4\t0\t99.0\t96\t4\t4\t99.0\tDEF
";
        let chart = parse(sample).expect("parse OOB + high ALD");
        assert!(chart.metadata.extended_field, "OOB notes must enable extended_field");

        // Exact `chusanApp.exe:0x01232760` (`NotePosFixed(-16, 32)`): x=-20, w=4 shrinks w by 4
        // (min 1) and resets x to 0.
        let mine = chart.notes.iter().find(|n| n.kind == NoteKind::Damage).unwrap();
        assert_eq!((mine.x, mine.width), (0, 1), "NotePosFixed(-16, 32) resets x < -16 to 0 and shrinks width");
        assert_eq!(mine.children.len(), 1, "AIR must attach to clamped MNE");

        let tap = chart.notes.iter().find(|n| n.kind == NoteKind::Tap).unwrap();
        assert_eq!((tap.x, tap.width), (28, 4));

        let note = chart.notes.iter().find(|n| n.kind == NoteKind::AirCrush).unwrap();
        assert_eq!(note.height, 1584, "h = 99.0 must not truncate at 360");
        assert_eq!(note.children[0].height, 1584);
    }

    #[test]
    fn sla_half_open_max_timeline_and_undocumented_opcodes_roundtrip() {
        // Exercises ALTER EGO's exact SLA pattern (half-open `[start, end)` + max timeline),
        // plus `DCM` duration, `SFE`, `ASO`, `HHD`, and `HHX`.
        let sample = "\
VERSION\t1.13.00\t1.13.00
MUSIC\t2978
SEQUENCEID\t0
BPM_DEF\t195.000\t195.000\t195.000\t195.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
PROGJUDGE_BPM\t240.000
PROGJUDGE_AER\t0.999
TUTORIAL\t0

BPM\t0\t0\t195.000
MET\t0\t0\t4\t4
SFE\t0\t0\t96\t1.0
DCM\t1\t0\t96\t2.000000
SLA\t123\t0\t0\t16\t96\t15
SLA\t123\t0\t0\t8\t96\t20
HLD\t123\t72\t1\t3\t24
TAP\t123\t72\t1\t3
ASO\t2\t0\t0\t4\t1.00\t2.00\t96\t4\t4\t3.00\t4.00\tCYN
HHD\t3\t0\t0\t4\t5.00\t96\t4\t4\t5.00\t0
HHX\t4\t0\t8\t4\t5.00\t96\t8\t4\t5.00\t1\tRS
";
        let chart = parse(sample).expect("parse SLA + DCM + ASO + HHD/HHX");
        // Both HLD head (123:72) and TAP (123:72) are inside `[0, 8)` so max timeline 20 wins over 15;
        // HLD end is at 123:96 which equals SLA end, so half-open `[start, end)` leaves end on tl 0.
        let hold = chart.notes.iter().find(|n| n.kind == NoteKind::Hold).unwrap();
        assert_eq!(hold.timeline, 20);
        assert_eq!(hold.children[0].timeline, 0);

        assert_eq!(chart.events.note_speeds.len(), 1);
        assert_eq!(chart.events.note_speeds[0].duration, 480);

        assert!(chart.notes.iter().any(|n| n.kind == NoteKind::AirString));
        assert_eq!(chart.notes.iter().filter(|n| n.kind == NoteKind::HeavenHold).count(), 2);

        let written = write(&chart);
        let reparsed = parse(&written).expect("reparse written c2s");
        assert_eq!(chart_signature(&chart), chart_signature(&reparsed));
        assert_eq!(reparsed.events.note_speeds.len(), 1);
        assert_eq!(reparsed.events.note_speeds[0].duration, 480);
        assert_eq!(reparsed.metadata.c2s_music_id, Some(2978));
    }
}
