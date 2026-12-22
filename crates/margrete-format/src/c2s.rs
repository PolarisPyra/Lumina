//! Reader for CHUNITHM `.c2s` chart files.

use std::collections::HashMap;

use margrete_model::{
    BpmChange, CRUSH_COLOUR_NONE, Chart, DEFAULT_BPM, Difficulty, Direction, ExAttr, FIELD_LANES,
    LongAttr, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, TICKS_PER_BEAT, Tick,
    TimeSignature,
};

use crate::FormatError;

#[derive(Debug, Clone)]
struct RawSlideSeg {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    x1: i32,
    w1: i32,
    is_curve: bool,
    ex_dir: Option<Direction>,
    no_line: bool,
}

#[derive(Debug, Clone)]
struct RawAirSlideSeg {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    w0: i32,
    h0: i32,
    x1: i32,
    w1: i32,
    h1: i32,
    parent: Option<NoteKind>,
    parent_is_air_slide: bool,
    no_end_action: bool,
    invert: bool,
    color: u8,
}

type AttachedNoteMap = HashMap<(i32, i32, i32), Vec<(Option<NoteKind>, Note)>>;

#[derive(Debug, Clone)]
struct RawAirCrushSeg {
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
}

#[derive(Debug, Clone)]
struct RawAirNote {
    tick: i32,
    x: i32,
    w: i32,
    parent: Option<NoteKind>,
    dir: Direction,
    invert: bool,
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
}

#[derive(Debug, Clone, Copy)]
struct SoflanArea {
    start_tick: i32,
    end_tick: i32,
    x0: i32,
    x1: i32,
    timeline: i32,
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
    let mut resolution: i32 = 384;
    let mut def_bpm: f64 = DEFAULT_BPM;
    let mut def_met: (i32, i32) = (4, 4);
    let mut met_changes: Vec<(i32, i32, i32, i32)> = Vec::new();
    let mut recognized_lines = 0usize;

    // First pass: header + meter events so we can map (bar, tick) -> absolute Tick accurately.
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols[0] {
            "VERSION" | "MUSIC" | "SEQUENCEID" | "CLK_DEF" => {
                recognized_lines += 1;
            }
            "DIFFICULT" if cols.len() >= 2 => {
                recognized_lines += 1;
                chart.meta.difficulty = match cols[1].trim() {
                    "00" | "0" => Difficulty::Basic,
                    "01" | "1" => Difficulty::Advanced,
                    "02" | "2" => Difficulty::Expert,
                    "04" | "4" => Difficulty::Ultima,
                    "05" | "5" => Difficulty::WorldsEnd,
                    _ => Difficulty::Master,
                };
            }
            "LEVEL" if cols.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(val) = cols[1].trim().parse::<f64>()
                    && val > 0.0
                {
                    chart.meta.chart_constant = val;
                    let whole = val.floor() as i32;
                    let frac = val - f64::from(whole);
                    chart.meta.play_level = if frac >= 0.45 {
                        format!("{whole}+")
                    } else {
                        whole.to_string()
                    };
                }
            }
            "CREATOR" if cols.len() >= 2 => {
                recognized_lines += 1;
                cols[1].trim().clone_into(&mut chart.meta.designer);
            }
            "BPM_DEF" if cols.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(bpm) = cols[1].trim().parse::<f64>()
                    && bpm > 0.0
                {
                    def_bpm = bpm;
                    chart.meta.main_bpm = bpm;
                }
            }
            "MET_DEF" if cols.len() >= 3 => {
                recognized_lines += 1;
                // CHUNITHM .c2s stores MET_DEF as <denominator> <numerator> (e.g. `MET_DEF 4 6` = 6/4).
                if let (Ok(den), Ok(num)) = (cols[1].trim().parse::<i32>(), cols[2].trim().parse::<i32>())
                    && num > 0
                    && den > 0
                {
                    def_met = (num, den);
                }
            }
            "RESOLUTION" if cols.len() >= 2 => {
                recognized_lines += 1;
                if let Ok(r) = cols[1].trim().parse::<i32>()
                    && r > 0
                {
                    resolution = r;
                }
            }
            "TUTORIAL" if cols.len() >= 2 => {
                recognized_lines += 1;
                chart.meta.tutorial = cols[1].trim() != "0";
            }
            "MET" if cols.len() >= 5 => {
                recognized_lines += 1;
                // CHUNITHM .c2s stores MET as <bar> <tick> <denominator> <numerator> on a fixed 4/4 grid.
                if let (Ok(bar), Ok(tick), Ok(den), Ok(num)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                ) && num > 0
                    && den > 0
                {
                    met_changes.push((bar, tick, num, den));
                }
            }
            _ => {}
        }
    }

    if recognized_lines == 0 {
        return Err(FormatError::malformed("not a CHUNITHM .c2s chart", 0));
    }

    let scale_c2s_ticks = |ticks: i32| -> i32 {
        // c2s RESOLUTION is ticks per 4/4 bar (typically 384 = 96/beat); model is 480/beat (1920/bar).
        let num = i64::from(ticks) * i64::from(TICKS_PER_BEAT * 4);
        (num / i64::from(resolution)) as i32
    };

    // Every (bar, tick) coordinate in CHUNITHM .c2s files (notes, BPM, MET, SFL, etc.)
    // lives on a fixed 4/4 grid of `resolution` ticks per measure, independent of MET.
    let bar_to_tick = |bar: i32, tick_in_bar: i32| -> i32 {
        let c2s_ticks = i64::from(bar) * i64::from(resolution) + i64::from(tick_in_bar);
        ((c2s_ticks * i64::from(TICKS_PER_BEAT * 4)) / i64::from(resolution)) as i32
    };

    // Convert fixed-grid MET events into sorted musical-bar TimeSignatures so bar lines align
    // with each MET position without distorting fixed-grid note or BPM timestamps.
    let mut met_by_tick: Vec<(i32, i32, i32)> = met_changes
        .into_iter()
        .map(|(bar, tick, num, den)| (bar_to_tick(bar, tick).max(0), num, den))
        .collect();
    met_by_tick.sort_by_key(|&(tick, _, _)| tick);
    let mut dedup_met: Vec<(i32, i32, i32)> = Vec::new();
    for (tick, num, den) in met_by_tick {
        if let Some(last) = dedup_met.last_mut()
            && last.0 == tick
        {
            *last = (tick, num, den);
        } else {
            dedup_met.push((tick, num, den));
        }
    }
    if dedup_met.first().is_none_or(|&(tick, _, _)| tick != 0) {
        dedup_met.insert(0, (0, def_met.0, def_met.1));
    }
    let mut cur_bar = 0_i32;
    let mut cur_tick = 0_i64;
    let mut cur_num = dedup_met[0].1;
    let mut cur_den = dedup_met[0].2;
    for (idx, &(tick, num, den)) in dedup_met.iter().enumerate() {
        let bar = if idx == 0 {
            0
        } else {
            let bar_len = (i64::from(TICKS_PER_BEAT * 4) * i64::from(cur_num) / i64::from(cur_den)).max(1);
            let delta_ticks = (i64::from(tick) - cur_tick).max(0);
            let delta_bars = ((delta_ticks + bar_len / 2) / bar_len) as i32;
            cur_bar + delta_bars
        };
        if let Some(last) = chart.events.time_signatures.last_mut()
            && last.bar == bar
        {
            last.numerator = num;
            last.denominator = den;
        } else {
            chart.events.time_signatures.push(TimeSignature {
                id: ObjectId::new(),
                bar,
                numerator: num,
                denominator: den,
            });
        }
        cur_bar = bar;
        cur_tick = i64::from(tick);
        cur_num = num;
        cur_den = den;
    }

    let mut ground_notes: Vec<Note> = Vec::new();
    let mut slide_segs: Vec<RawSlideSeg> = Vec::new();
    let mut air_notes: Vec<RawAirNote> = Vec::new();
    let mut air_holds: Vec<RawAirHold> = Vec::new();
    let mut air_slide_segs: Vec<RawAirSlideSeg> = Vec::new();
    let mut air_crush_segs: Vec<RawAirCrushSeg> = Vec::new();
    let mut soflan_areas: Vec<SoflanArea> = Vec::new();
    let mut sfl_events: Vec<(i32, i32, i32, f64)> = Vec::new();

    // Second pass: events and notes.
    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        match cols[0] {
            "BPM" if cols.len() >= 4 => {
                if let (Ok(bar), Ok(t), Ok(bpm)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<f64>(),
                ) && bpm > 0.0
                {
                    let tick = Tick(bar_to_tick(bar, t));
                    chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick, bpm });
                }
            }
            "SFL" if cols.len() >= 5 => {
                if let (Ok(bar), Ok(t), Ok(dur), Ok(speed)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<f64>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur);
                    sfl_events.push((0, start, end, speed));
                }
            }
            "STP" if cols.len() >= 4 => {
                if let (Ok(bar), Ok(t), Ok(dur)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur);
                    sfl_events.push((0, start, end, 0.0));
                }
            }
            "SLP" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(dur), Ok(speed), Ok(tl)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<f64>(),
                    cols[5].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur);
                    sfl_events.push((tl, start, end, speed));
                }
            }
            "SLA" if cols.len() >= 7 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(dur), Ok(tl)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[5].trim().parse::<i32>(),
                    cols[6].trim().parse::<i32>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur);
                    soflan_areas.push(SoflanArea { start_tick: start, end_tick: end, x0: x, x1: x + w, timeline: tl });
                }
            }
            "DCM" if cols.len() >= 5 => {
                if let (Ok(bar), Ok(t), Ok(dur), Ok(speed)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<f64>(),
                ) {
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur);
                    chart.events.note_speeds.push(NoteSpeedChange {
                        id: ObjectId::new(),
                        tick: Tick(start),
                        speed,
                    });
                    if end > start {
                        chart.events.note_speeds.push(NoteSpeedChange {
                            id: ObjectId::new(),
                            tick: Tick(end),
                            speed: 1.0,
                        });
                    }
                }
            }
            "CLK" if cols.len() >= 3 => {
                if let (Ok(bar), Ok(t)) = (cols[1].trim().parse::<i32>(), cols[2].trim().parse::<i32>()) {
                    let tick = Tick(bar_to_tick(bar, t));
                    ground_notes.push(Note::new(NoteKind::Click, LongAttr::None, tick, 0, 16));
                }
            }
            "TAP" if cols.len() >= 5 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    ground_notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w));
                }
            }
            "CHR" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    let mut note = Note::new(NoteKind::ExTap, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w);
                    note.direction = parse_ex_dir(cols[5].trim());
                    ground_notes.push(note);
                }
            }
            "FLK" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    let mut note = Note::new(NoteKind::Flick, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w);
                    note.direction = match cols[5].trim() {
                        "L" => Direction::Left,
                        "R" => Direction::Right,
                        _ => Direction::Auto,
                    };
                    ground_notes.push(note);
                }
            }
            "MNE" if cols.len() >= 5 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    ground_notes.push(Note::new(NoteKind::Damage, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w));
                }
            }
            "HLD" | "HXD" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(dur)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[5].trim().parse::<i32>(),
                ) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let mut begin = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(start), x, w);
                    if cols[0] == "HXD" {
                        begin.ex_attr = ExAttr::ExJudge;
                        begin.direction = cols.get(6).map_or(Direction::Up, |s| parse_ex_dir(s.trim()));
                    }
                    let end_note = Note::new(NoteKind::Hold, LongAttr::End, Tick(end), x, w);
                    begin.children.push(end_note);
                    ground_notes.push(begin);
                }
            }
            "SLD" | "SLC" | "SXD" | "SXC" if cols.len() >= 7 => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(dur), Ok(x1)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[5].trim().parse::<i32>(),
                    cols[6].trim().parse::<i32>(),
                ) {
                    // v1.01.00 `.c2s` omits end width (`cols[7]`), defaulting to `w0`.
                    let w1 = cols.get(7).and_then(|s| s.trim().parse::<i32>().ok()).unwrap_or(w0);
                    let (x0, w0) = clamp_c2s_pos(x0, w0);
                    let (x1, w1) = clamp_c2s_pos(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let is_curve = matches!(cols[0], "SLC" | "SXC");
                    let is_ex = matches!(cols[0], "SXD" | "SXC");
                    let no_line = cols.get(8).is_some_and(|s| s.trim() == "NCL");
                    let ex_dir = is_ex.then(|| cols.get(9).map_or(Direction::Up, |s| parse_ex_dir(s.trim())));
                    slide_segs.push(RawSlideSeg {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        x1,
                        w1,
                        is_curve,
                        ex_dir,
                        no_line,
                    });
                }
            }
            "AIR" | "AUL" | "AUR" | "ADW" | "ADL" | "ADR" if cols.len() >= 5 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    let dir = match cols[0] {
                        "AUL" => Direction::UpLeft,
                        "AUR" => Direction::UpRight,
                        "ADW" => Direction::Down,
                        "ADL" => Direction::DownLeft,
                        "ADR" => Direction::DownRight,
                        _ => Direction::Up,
                    };
                    let is_down = matches!(cols[0], "ADW" | "ADL" | "ADR");
                    // Matches `chusanApp.exe` / `ChuniToUmiguri`: UP defaults to green (inverted by
                    // `PNK`), DOWN defaults to pink (inverted by `GRN`); accept `INV` for compat.
                    let invert = cols.get(6).is_some_and(|s| match s.trim() {
                        "INV" => true,
                        "GRN" => is_down,
                        "PNK" => !is_down,
                        _ => false,
                    });
                    let parent = cols.get(5).and_then(|s| parse_parent_kind(s.trim()));
                    air_notes.push(RawAirNote { tick: bar_to_tick(bar, t), x, w, parent, dir, invert });
                }
            }
            "AHD" | "AHX" if cols.len() >= 7 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w), Ok(dur)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[6].trim().parse::<i32>(),
                ) {
                    let (x, w) = clamp_c2s_pos(x, w);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let parent_tok = cols[5].trim();
                    let parent_is_air_hold = matches!(parent_tok, "AHD" | "AHX");
                    let parent = parse_parent_kind(parent_tok);
                    let invert = cols.get(7).is_some_and(|s| matches!(s.trim(), "PNK" | "INV"));
                    air_holds.push(RawAirHold {
                        start_tick: start,
                        end_tick: end,
                        x,
                        w,
                        parent,
                        parent_is_air_hold,
                        // `chusanApp.exe:0x01237600`: opcode 0x25 (`AHD`) has an end Air-Action,
                        // opcode 0x26 (`AHX`, エアホールド終端なし) omits the end Air-Action.
                        no_end_action: cols[0] == "AHX",
                        invert,
                    });
                }
            }
            "ASD" | "ASC" | "ASX" if cols.len() >= 11 => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(h0), Ok(dur), Ok(x1), Ok(w1), Ok(h1)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[6].trim().parse::<f64>(),
                    cols[7].trim().parse::<i32>(),
                    cols[8].trim().parse::<i32>(),
                    cols[9].trim().parse::<i32>(),
                    cols[10].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_c2s_pos(x0, w0);
                    let (x1, w1) = clamp_c2s_pos(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let parent_tok = cols[5].trim();
                    let parent_is_air_slide = matches!(parent_tok, "ASD" | "ASC" | "ASX");
                    let parent = parse_parent_kind(parent_tok);
                    let color_tok = cols.get(11).map_or("DEF", |s| s.trim());
                    let color = parse_color_code(color_tok);
                    let invert = matches!(color_tok, "PNK" | "INV");
                    air_slide_segs.push(RawAirSlideSeg {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0: c2s_height(h0),
                        x1,
                        w1,
                        h1: c2s_height(h1),
                        parent,
                        parent_is_air_slide,
                        no_end_action: matches!(cols[0], "ASC" | "ASX"),
                        invert,
                        color,
                    });
                }
            }
            "ALD" if cols.len() >= 11 => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(interval), Ok(h0), Ok(dur), Ok(x1), Ok(w1), Ok(h1)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[5].trim().parse::<i32>(),
                    cols[6].trim().parse::<f64>(),
                    cols[7].trim().parse::<i32>(),
                    cols[8].trim().parse::<i32>(),
                    cols[9].trim().parse::<i32>(),
                    cols[10].trim().parse::<f64>(),
                ) {
                    let (x0, w0) = clamp_c2s_pos(x0, w0);
                    let (x1, w1) = clamp_c2s_pos(x1, w1);
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let color = cols.get(11).map_or(0, |s| parse_color_code(s.trim()));
                    air_crush_segs.push(RawAirCrushSeg {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0: c2s_height(h0),
                        x1,
                        w1,
                        h1: c2s_height(h1),
                        interval: scale_c2s_ticks(interval),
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
            BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: def_bpm },
        );
    }

    // Convert SFL/SLP/STP intervals into ScrollSpeedChange events per timeline.
    // Matches `chusanApp.exe` `soflan_eval_core` (`0x01234500`): overlapping intervals
    // accumulate additively in `(speed - 1.0)` around base speed `1.0`.
    if !sfl_events.is_empty() {
        chart.events.scroll_speeds.clear();
        let mut by_tl: HashMap<i32, Vec<(i32, f64)>> = HashMap::new();
        for (tl, s, e, spd) in sfl_events {
            if e <= s {
                continue;
            }
            let delta = spd - 1.0;
            let deltas = by_tl.entry(tl).or_default();
            deltas.push((s, delta));
            deltas.push((e, -delta));
        }
        by_tl.entry(0).or_default();
        let mut tls: Vec<i32> = by_tl.keys().copied().collect();
        tls.sort_unstable();
        for tl in tls {
            let mut deltas = by_tl.remove(&tl).unwrap_or_default();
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
                if running_delta.abs() < 1e-9 {
                    running_delta = 0.0;
                }
                let speed = 1.0 + running_delta;
                if tick == 0 || (speed - last_speed).abs() > 1e-9 {
                    if tick == 0 {
                        has_tick_zero = true;
                    } else if !has_tick_zero && tl == 0 {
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
                        timeline: tl,
                        tick: Tick(tick),
                        speed,
                    });
                    last_speed = speed;
                }
            }
            if tl == 0 && !has_tick_zero {
                chart.events.scroll_speeds.push(ScrollSpeedChange {
                    id: ObjectId::new(),
                    timeline: 0,
                    tick: Tick(0),
                    speed: 1.0,
                });
            }
        }
    }

    // Chain SLIDE segments into NoteKind::Slide trees.
    let slides = build_slides(slide_segs);
    ground_notes.extend(slides);

    // Build AIR-HOLDs and AIR-SLIDEs (respecting parent-gated chaining from `chusanApp.exe`).
    let mut air_longs: Vec<(i32, i32, i32, Option<NoteKind>, Note)> = build_air_holds(air_holds);
    air_longs.extend(build_air_slides(air_slide_segs));

    // Build AIR-CRUSH trees (root notes).
    let air_crushes = build_air_crushes(air_crush_segs);

    // Attach AIR arrows + AIR-HOLD/AIR-SLIDE onto matching ground notes (or Hold/Slide ends).
    let mut air_by_key: AttachedNoteMap = HashMap::new();
    for a in air_notes {
        let mut note = Note::new(NoteKind::Air, LongAttr::None, Tick(a.tick), a.x, a.w);
        note.direction = a.dir;
        if a.invert {
            note.ex_attr = ExAttr::Invert;
        }
        air_by_key.entry((a.tick, a.x, a.w)).or_default().push((a.parent, note));
    }

    // Attach AirHold/AirSlide onto matching Air arrow first if present (matching parent kind
    // first, then falling back to any arrow at the same position). When an AirHold/AirSlide has
    // a ground-note parent (`TAP`/`CHR`/`FLK`/`MNE`/`HLD`/`SLD`) without an explicit `AIR` record
    // (common in older `.c2s` charts like `0436_03.c2s`), synthesize an `AIR` (`Direction::Up`)
    // wrapper so the arrow is attached; standalone `NONE` AirHold/AirSlide notes remain bare.
    let mut standalone_air_longs: Vec<Note> = Vec::new();
    for (tick, x, w, parent, long_note) in air_longs {
        let attached = air_by_key.get_mut(&(tick, x, w)).and_then(|arrows| {
            let exact = parent.and_then(|pk| {
                arrows.iter().position(|(ap, an)| *ap == Some(pk) && an.children.is_empty())
            });
            let idx = exact.or_else(|| arrows.iter().position(|(_, an)| an.children.is_empty()));
            idx.map(|i| &mut arrows[i].1)
        });
        if let Some(arrow) = attached {
            arrow.children.push(long_note);
        } else if parent.is_some() {
            let mut air = Note::new(NoteKind::Air, LongAttr::None, Tick(tick), x, w);
            air.direction = Direction::Up;
            air.children.push(long_note);
            air_by_key.entry((tick, x, w)).or_default().push((parent, air));
        } else {
            standalone_air_longs.push(long_note);
        }
    }

    // Pass 1: strict parent-kind match (`cols[5]` matches `TAP`/`CHR`/`FLK`/`MNE`/`HLD`/`SLD`).
    for g in &mut ground_notes {
        attach_air_to_note(g, g.kind, true, &mut air_by_key);
        if matches!(g.kind, NoteKind::Hold | NoteKind::Slide) {
            let parent_kind = g.kind;
            for child in &mut g.children {
                if child.long_attr == LongAttr::End {
                    attach_air_to_note(child, parent_kind, true, &mut air_by_key);
                }
            }
        }
    }
    // Pass 2: fallback for untyped (`NONE`/missing) Air attachments.
    for g in &mut ground_notes {
        attach_air_to_note(g, g.kind, false, &mut air_by_key);
        if matches!(g.kind, NoteKind::Hold | NoteKind::Slide) {
            let parent_kind = g.kind;
            for child in &mut g.children {
                if child.long_attr == LongAttr::End {
                    attach_air_to_note(child, parent_kind, false, &mut air_by_key);
                }
            }
        }
    }

    // Any remaining unattached Air notes and standalone `NONE` AirHold/AirSlide become roots.
    for (_, list) in air_by_key {
        ground_notes.extend(list.into_iter().map(|(_, n)| n));
    }
    ground_notes.extend(standalone_air_longs);
    ground_notes.extend(air_crushes);

    // Apply SLA (Soflan Area) timeline assignments.
    if !soflan_areas.is_empty() {
        for note in &mut ground_notes {
            apply_soflan_areas(note, &soflan_areas);
        }
    }

    // Enable extended field (`[-16, 32)`) automatically when the chart contains out-of-bounds notes
    // (e.g. `2999_04.c2s`), keeping standard 16-lane charts unaffected.
    chart.meta.extended_field = ground_notes.iter().any(note_outside_standard_field);

    ground_notes.sort_by_key(|n| (n.tick.0, n.x));
    chart.notes = ground_notes;
    chart.events.note_speeds.sort_by_key(|e| e.tick);
    Ok(chart)
}

fn clamp_c2s_pos(x: i32, w: i32) -> (i32, i32) {
    // Matches `chusanApp.exe:0x012358c4` `NotePosFixed(-16, 32)` and width clamp `1..=16`.
    let w = w.clamp(1, FIELD_LANES);
    let x = x.clamp(-FIELD_LANES, 2 * FIELD_LANES - w);
    (x, w)
}

fn note_outside_standard_field(note: &Note) -> bool {
    note.x < 0
        || note.x + note.width > FIELD_LANES
        || note.children.iter().any(note_outside_standard_field)
}

fn parse_parent_kind(code: &str) -> Option<NoteKind> {
    match code {
        "TAP" => Some(NoteKind::Tap),
        "CHR" => Some(NoteKind::ExTap),
        "FLK" => Some(NoteKind::Flick),
        "MNE" => Some(NoteKind::Damage),
        "HLD" | "HXD" => Some(NoteKind::Hold),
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
    let idx = if strict {
        list.iter().position(|(p, _)| *p == Some(note_kind))
    } else {
        list.iter().position(|(p, _)| p.is_none())
    }?;
    let (_, note) = list.remove(idx);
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

fn apply_soflan_areas(note: &mut Note, areas: &[SoflanArea]) {
    let t = note.tick.0;
    let x_end = note.x + note.width;
    for area in areas {
        if t >= area.start_tick && t <= area.end_tick && note.x >= area.x0 && x_end <= area.x1 {
            note.timeline = area.timeline;
            break;
        }
    }
    for child in &mut note.children {
        apply_soflan_areas(child, areas);
    }
}

fn build_slides(mut segs: Vec<RawSlideSeg>) -> Vec<Note> {
    segs.sort_by_key(|s| (s.start_tick, s.x0, s.w0));
    let mut chains: Vec<Vec<RawSlideSeg>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();

    for seg in segs {
        let key = (seg.start_tick, seg.x0, seg.w0);
        let attached = end_index.get_mut(&key).and_then(Vec::pop);
        if let Some(chain_idx) = attached {
            let end_key = (seg.end_tick, seg.x1, seg.w1);
            chains[chain_idx].push(seg);
            end_index.entry(end_key).or_default().push(chain_idx);
        } else {
            let chain_idx = chains.len();
            let end_key = (seg.end_tick, seg.x1, seg.w1);
            chains.push(vec![seg]);
            end_index.entry(end_key).or_default().push(chain_idx);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(first.start_tick), first.x0, first.w0);
        if let Some(dir) = first.ex_dir {
            begin.ex_attr = ExAttr::ExJudge;
            begin.direction = dir;
        }
        if first.no_line {
            begin.variation = CRUSH_COLOUR_NONE;
        }
        let len = chain.len();
        for (i, seg) in chain.iter().enumerate() {
            // In chusanApp.exe (`SlideData::init`), SLC/SXC segments are pre-tessellated on-curve
            // linear vertices with `is_joint = false` (no relay bar, no guide/hit SE), while the
            // final segment always ends with a tail joint.
            let attr = if i + 1 == len {
                LongAttr::End
            } else if seg.is_curve {
                LongAttr::Control
            } else {
                LongAttr::Step
            };
            begin.children.push(Note::new(NoteKind::Slide, attr, Tick(seg.end_tick), seg.x1, seg.w1));
        }
        out.push(begin);
    }
    out
}

fn build_air_holds(mut segs: Vec<RawAirHold>) -> Vec<(i32, i32, i32, Option<NoteKind>, Note)> {
    // Matches `chusanApp.exe:0x012375d9..0x012377e1`:
    // - Only segments whose parent token is `AHD`/`AHX` chain onto a previous AirHold end.
    // - An interior joint gets `Step` if the preceding segment was `AHD`, or `Control` if `AHX`.
    // - The tail gets `End` if `AHD`, or `EndNoAction` if `AHX`.
    segs.sort_by_key(|s| (s.start_tick, s.parent_is_air_hold, s.x, s.w));
    let mut chains: Vec<Vec<RawAirHold>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();

    for seg in segs {
        let attached = if seg.parent_is_air_hold {
            end_index.get_mut(&(seg.start_tick, seg.x, seg.w)).and_then(Vec::pop)
        } else {
            None
        };
        let end_key = (seg.end_tick, seg.x, seg.w);
        if let Some(chain_idx) = attached {
            chains[chain_idx].push(seg);
            end_index.entry(end_key).or_default().push(chain_idx);
        } else {
            let chain_idx = chains.len();
            chains.push(vec![seg]);
            end_index.entry(end_key).or_default().push(chain_idx);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirHold, LongAttr::Begin, Tick(first.start_tick), first.x, first.w);
        begin.height = 80;
        if first.invert {
            begin.ex_attr = ExAttr::Invert;
        }
        let len = chain.len();
        for (i, seg) in chain.iter().enumerate() {
            let attr = if i + 1 == len {
                if seg.no_end_action { LongAttr::EndNoAction } else { LongAttr::End }
            } else if seg.no_end_action {
                LongAttr::Control
            } else {
                LongAttr::Step
            };
            let mut pt = Note::new(NoteKind::AirHold, attr, Tick(seg.end_tick), seg.x, seg.w);
            pt.height = 80;
            begin.children.push(pt);
        }
        out.push((first.start_tick, first.x, first.w, first.parent, begin));
    }
    out
}

fn build_air_slides(mut segs: Vec<RawAirSlideSeg>) -> Vec<(i32, i32, i32, Option<NoteKind>, Note)> {
    // Matches `chusanApp.exe:0x012378fa..0x01237914`: only segments with parent `ASD`/`ASC`/`ASX`
    // chain onto an existing AirSlide; ground-parent records always start a new AirSlide.
    segs.sort_by_key(|s| (s.start_tick, s.parent_is_air_slide, s.x0, s.w0, s.h0));
    let mut chains: Vec<Vec<RawAirSlideSeg>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32, i32), Vec<usize>> = HashMap::new();

    for seg in segs {
        let attached = if seg.parent_is_air_slide {
            end_index.get_mut(&(seg.start_tick, seg.x0, seg.w0, seg.h0)).and_then(Vec::pop)
        } else {
            None
        };
        let end_key = (seg.end_tick, seg.x1, seg.w1, seg.h1);
        if let Some(chain_idx) = attached {
            chains[chain_idx].push(seg);
            end_index.entry(end_key).or_default().push(chain_idx);
        } else {
            let chain_idx = chains.len();
            chains.push(vec![seg]);
            end_index.entry(end_key).or_default().push(chain_idx);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirSlide, LongAttr::Begin, Tick(first.start_tick), first.x0, first.w0);
        begin.height = first.h0;
        begin.variation = first.color;
        if first.invert {
            begin.ex_attr = ExAttr::Invert;
        }
        let len = chain.len();
        for (i, seg) in chain.iter().enumerate() {
            let attr = if i + 1 == len {
                // `chusanApp.exe:0x012378b0`: `ASC` (`0x28`) / `ASX` omit the end Air-Action box;
                // `ASD` (`0x27`) places one.
                if seg.no_end_action { LongAttr::EndNoAction } else { LongAttr::End }
            } else if seg.no_end_action {
                LongAttr::Control
            } else {
                LongAttr::Step
            };
            let mut pt = Note::new(NoteKind::AirSlide, attr, Tick(seg.end_tick), seg.x1, seg.w1);
            pt.height = seg.h1;
            begin.children.push(pt);
        }
        out.push((first.start_tick, first.x0, first.w0, first.parent, begin));
    }
    out
}

type AirCrushKey = (i32, i32, i32, i32, i32, u8);

fn build_air_crushes(mut segs: Vec<RawAirCrushSeg>) -> Vec<Note> {
    segs.sort_by_key(|s| (s.start_tick, s.x0, s.w0, s.h0, s.interval));
    let mut chains: Vec<Vec<RawAirCrushSeg>> = Vec::new();
    let mut end_index: HashMap<AirCrushKey, Vec<usize>> = HashMap::new();

    for seg in segs {
        let key = (seg.start_tick, seg.x0, seg.w0, seg.h0, seg.interval, seg.color);
        let attached = end_index.get_mut(&key).and_then(Vec::pop);
        if let Some(chain_idx) = attached {
            let end_key = (seg.end_tick, seg.x1, seg.w1, seg.h1, seg.interval, seg.color);
            chains[chain_idx].push(seg);
            end_index.entry(end_key).or_default().push(chain_idx);
        } else {
            let chain_idx = chains.len();
            let end_key = (seg.end_tick, seg.x1, seg.w1, seg.h1, seg.interval, seg.color);
            chains.push(vec![seg]);
            end_index.entry(end_key).or_default().push(chain_idx);
        }
    }

    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        let first = &chain[0];
        let mut begin = Note::new(NoteKind::AirCrush, LongAttr::Begin, Tick(first.start_tick), first.x0, first.w0);
        begin.height = first.h0;
        begin.variation = first.color;
        begin.crush_interval = first.interval;
        let len = chain.len();
        for (i, seg) in chain.iter().enumerate() {
            let attr = if i + 1 == len { LongAttr::End } else { LongAttr::Control };
            let mut pt = Note::new(NoteKind::AirCrush, attr, Tick(seg.end_tick), seg.x1, seg.w1);
            pt.height = seg.h1;
            begin.children.push(pt);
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

fn parse_4i(cols: &[&str]) -> FourInts {
    (
        cols[0].trim().parse::<i32>(),
        cols[1].trim().parse::<i32>(),
        cols[2].trim().parse::<i32>(),
        cols[3].trim().parse::<i32>(),
    )
}

fn c2s_height(h: f64) -> i32 {
    (h * 16.0).round().max(0.0) as i32
}

fn parse_ex_dir(code: &str) -> Direction {
    match code {
        "DW" => Direction::Down,
        "CE" => Direction::Center,
        "LS" => Direction::Left,
        "RS" => Direction::Right,
        "LC" => Direction::RotateLeft,
        "RC" => Direction::RotateRight,
        "BS" => Direction::InOut,
        _ => Direction::Up,
    }
}

fn parse_color_code(code: &str) -> u8 {
    match code {
        "RED" => 1,
        "ORN" => 2,
        "YEL" => 3,
        "LIM" => 4,
        "GRN" => 5,
        "AQA" => 6,
        "CYN" => 7,
        "DGR" => 8,
        "BLU" => 9,
        "PPL" => 10,
        "VLT" => 11,
        "PNK" => 12,
        "GRY" => 13,
        "BLK" => 14,
        "NON" => CRUSH_COLOUR_NONE,
        _ => 0,
    }
}

fn c2s_color_str(color: u8) -> &'static str {
    match color {
        0 => "DEF",
        1 => "RED",
        2 => "ORN",
        3 => "YEL",
        4 => "LIM",
        5 => "GRN",
        6 => "AQA",
        7 => "CYN",
        8 => "DGR",
        9 => "BLU",
        10 => "PPL",
        11 => "VLT",
        12 => "PNK",
        13 => "GRY",
        14 => "BLK",
        CRUSH_COLOUR_NONE => "NON",
        _ => "DEF",
    }
}

fn c2s_dir_str(dir: Direction) -> &'static str {
    match dir {
        Direction::Down => "DW",
        Direction::Left | Direction::UpLeft => "LC",
        Direction::Right | Direction::UpRight => "RC",
        Direction::DownLeft => "LD",
        Direction::DownRight => "RD",
        _ => "UP",
    }
}

fn tick_to_c2s_pos(tick: i32) -> (i32, i32) {
    let target = tick.max(0);
    let bar_ticks = TICKS_PER_BEAT * 4;
    let bar = target / bar_ticks;
    let rem = target % bar_ticks;
    let in_bar_384 = ((i64::from(rem) * 384 + i64::from(bar_ticks / 2)) / i64::from(bar_ticks)) as i32;
    if in_bar_384 >= 384 { (bar + 1, 0) } else { (bar, in_bar_384) }
}

fn ticks_to_c2s_len(dt_480: i32) -> i32 {
    let bar_ticks = i64::from(TICKS_PER_BEAT * 4);
    ((i64::from(dt_480.max(0)) * 384 + bar_ticks / 2) / bar_ticks) as i32
}

/// Serializes a [`Chart`] into native CHUNITHM `.c2s` format (384 TPB).
#[must_use]
#[allow(clippy::too_many_lines, reason = "single-pass c2s serializer covering all CHUNITHM note and event opcodes")]
pub fn write(chart: &Chart) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(8192);
    let diff_code = match chart.meta.difficulty {
        Difficulty::Basic => 0,
        Difficulty::Advanced => 1,
        Difficulty::Expert => 2,
        Difficulty::Master => 3,
        Difficulty::Ultima => 4,
        Difficulty::WorldsEnd => 5,
    };
    let bpm0 = chart.events.bpm_changes.first().map_or(DEFAULT_BPM, |b| b.bpm);
    let (num0, den0) = chart
        .events
        .time_signatures
        .first()
        .map_or((4, 4), |m| (m.numerator.max(1), m.denominator.max(1)));
    let level = if chart.meta.chart_constant > 0.0 {
        chart.meta.chart_constant
    } else {
        chart.meta.play_level.trim_end_matches('+').parse::<f64>().unwrap_or(1.0)
    };

    let _ = writeln!(out, "VERSION\t1.13.00\t1.13.00");
    let _ = writeln!(out, "MUSIC\t0");
    let _ = writeln!(out, "SEQUENCEID\t0");
    let _ = writeln!(out, "DIFFICULT\t{diff_code:02}");
    let _ = writeln!(out, "LEVEL\t{level:.1}");
    let _ = writeln!(out, "CREATOR\t{}", chart.meta.designer);
    let _ = writeln!(out, "BPM_DEF\t{bpm0:.3}\t{bpm0:.3}\t{bpm0:.3}\t{bpm0:.3}");
    let _ = writeln!(out, "MET_DEF\t{den0}\t{num0}");
    let _ = writeln!(out, "RESOLUTION\t384");
    let _ = writeln!(out, "CLK_DEF\t384");
    let _ = writeln!(out, "PROGJUDGE_BPM\t240.000");
    let _ = writeln!(out, "PROGJUDGE_AER\t0.999");
    let _ = writeln!(out, "TUTORIAL\t0");
    let _ = writeln!(out);

    for bpm in &chart.events.bpm_changes {
        let (m, t) = tick_to_c2s_pos(bpm.tick.0);
        let _ = writeln!(out, "BPM\t{m}\t{t}\t{:.3}", bpm.bpm);
    }
    for ts in &chart.events.time_signatures {
        let (m, t) = tick_to_c2s_pos(chart.events.bar_tick(ts.bar.max(0)).0);
        let _ = writeln!(out, "MET\t{m}\t{t}\t{}\t{}", ts.denominator.max(1), ts.numerator.max(1));
    }
    for sfl in &chart.events.scroll_speeds {
        let (m, t) = tick_to_c2s_pos(sfl.tick.0);
        let _ = writeln!(out, "SFL\t{m}\t{t}\t0\t{:.6}", sfl.speed);
    }
    for dcm in &chart.events.note_speeds {
        let (m, t) = tick_to_c2s_pos(dcm.tick.0);
        let _ = writeln!(out, "DCM\t{m}\t{t}\t0\t{:.6}", dcm.speed);
    }
    let _ = writeln!(out);

    let write_air_long = |out: &mut String, long_note: &Note, parent_op: &str| match long_note.kind {
        NoteKind::AirHold => {
            let color = if long_note.ex_attr == ExAttr::Invert { "PNK" } else { "DEF" };
            let mut prev_tick = long_note.tick.0;
            let mut prev_op = parent_op;
            for ch in &long_note.children {
                let (sm, st) = tick_to_c2s_pos(prev_tick);
                let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                let op = if matches!(ch.long_attr, LongAttr::Control | LongAttr::EndNoAction) {
                    "AHX"
                } else {
                    "AHD"
                };
                let _ = writeln!(out, "{op}\t{sm}\t{st}\t{}\t{}\t{prev_op}\t{len}\t{color}", long_note.x, long_note.width);
                prev_tick = ch.tick.0;
                prev_op = op;
            }
        }
        NoteKind::AirSlide => {
            let color = if long_note.ex_attr == ExAttr::Invert {
                "PNK"
            } else {
                c2s_color_str(long_note.variation)
            };
            let mut prev_tick = long_note.tick.0;
            let mut prev_x = long_note.x;
            let mut prev_w = long_note.width;
            let mut prev_h = f64::from(long_note.height) / 16.0;
            let mut prev_op = parent_op;
            for ch in &long_note.children {
                let (sm, st) = tick_to_c2s_pos(prev_tick);
                let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                let h1 = f64::from(ch.height) / 16.0;
                let op = if matches!(
                    ch.long_attr,
                    LongAttr::Control | LongAttr::CurveControl | LongAttr::EndNoAction
                ) {
                    "ASC"
                } else {
                    "ASD"
                };
                let _ = writeln!(
                    out,
                    "{op}\t{sm}\t{st}\t{prev_x}\t{prev_w}\t{prev_op}\t{prev_h:.2}\t{len}\t{}\t{}\t{h1:.2}\t{color}",
                    ch.x,
                    ch.width,
                );
                prev_tick = ch.tick.0;
                prev_x = ch.x;
                prev_w = ch.width;
                prev_h = h1;
                prev_op = op;
            }
        }
        _ => {}
    };

    let write_air_child = |out: &mut String, child: &Note, parent_op: &str| {
        let (m, t) = tick_to_c2s_pos(child.tick.0);
        let (op, is_down) = match child.direction {
            Direction::Down => ("ADW", true),
            Direction::Left | Direction::UpLeft => ("AUL", false),
            Direction::Right | Direction::UpRight => ("AUR", false),
            Direction::DownLeft => ("ADL", true),
            Direction::DownRight => ("ADR", true),
            _ => ("AIR", false),
        };
        let color = if child.ex_attr == ExAttr::Invert {
            if is_down { "GRN" } else { "PNK" }
        } else {
            "DEF"
        };
        let _ = writeln!(out, "{op}\t{m}\t{t}\t{}\t{}\t{parent_op}\t{color}", child.x, child.width);
        for sub in &child.children {
            write_air_long(out, sub, parent_op);
        }
    };

    let write_attached_airs = |out: &mut String, children: &[Note], parent_op: &str| {
        for ch in children {
            match ch.kind {
                NoteKind::Air => write_air_child(out, ch, parent_op),
                NoteKind::AirHold | NoteKind::AirSlide => write_air_long(out, ch, parent_op),
                _ => {}
            }
        }
    };

    for note in &chart.notes {
        let (m, t) = tick_to_c2s_pos(note.tick.0);
        match note.kind {
            NoteKind::Tap => {
                let _ = writeln!(out, "TAP\t{m}\t{t}\t{}\t{}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "TAP");
            }
            NoteKind::ExTap => {
                let _ = writeln!(out, "CHR\t{m}\t{t}\t{}\t{}\t{}", note.x, note.width, c2s_dir_str(note.direction));
                write_attached_airs(&mut out, &note.children, "CHR");
            }
            NoteKind::Flick => {
                let _ = writeln!(out, "FLK\t{m}\t{t}\t{}\t{}\t{}", note.x, note.width, c2s_dir_str(note.direction));
                write_attached_airs(&mut out, &note.children, "FLK");
            }
            NoteKind::Damage => {
                let _ = writeln!(out, "MNE\t{m}\t{t}\t{}\t{}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "MNE");
            }
            NoteKind::Hold => {
                let end_tick = note.children.last().map_or(note.tick.0 + 384, |c| c.tick.0);
                let len = ticks_to_c2s_len(end_tick - note.tick.0).max(1);
                let _ = writeln!(out, "HLD\t{m}\t{t}\t{}\t{}\t{len}", note.x, note.width);
                write_attached_airs(&mut out, &note.children, "HLD");
                for ch in &note.children {
                    if ch.kind == NoteKind::Hold {
                        write_attached_airs(&mut out, &ch.children, "HLD");
                    }
                }
            }
            NoteKind::Slide => {
                let mut prev_tick = note.tick.0;
                let mut prev_x = note.x;
                let mut prev_w = note.width;
                for ch in &note.children {
                    if ch.kind != NoteKind::Slide {
                        write_attached_airs(&mut out, std::slice::from_ref(ch), "SLD");
                        continue;
                    }
                    let (sm, st) = tick_to_c2s_pos(prev_tick);
                    let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                    let op = if matches!(ch.long_attr, LongAttr::Control | LongAttr::CurveControl) {
                        "SLC"
                    } else {
                        "SLD"
                    };
                    let _ = writeln!(out, "{op}\t{sm}\t{st}\t{prev_x}\t{prev_w}\t{len}\t{}\t{}", ch.x, ch.width);
                    write_attached_airs(&mut out, &ch.children, op);
                    prev_tick = ch.tick.0;
                    prev_x = ch.x;
                    prev_w = ch.width;
                }
            }
            NoteKind::Air => {
                write_air_child(&mut out, note, "NONE");
            }
            NoteKind::AirHold | NoteKind::AirSlide => {
                write_air_long(&mut out, note, "NONE");
            }
            NoteKind::AirCrush => {
                let mut prev_tick = note.tick.0;
                let mut prev_x = note.x;
                let mut prev_w = note.width;
                let mut prev_h = f64::from(note.height) / 16.0;
                let interval = ticks_to_c2s_len(note.crush_interval.max(0));
                for ch in &note.children {
                    let (sm, st) = tick_to_c2s_pos(prev_tick);
                    let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                    let h1 = f64::from(ch.height) / 16.0;
                    let _ = writeln!(
                        out,
                        "ALD\t{sm}\t{st}\t{prev_x}\t{prev_w}\t{interval}\t{prev_h:.2}\t{len}\t{}\t{}\t{h1:.2}\t{}",
                        ch.x,
                        ch.width,
                        c2s_color_str(note.variation)
                    );
                    prev_tick = ch.tick.0;
                    prev_x = ch.x;
                    prev_w = ch.width;
                    prev_h = h1;
                }
            }
            NoteKind::Click | NoteKind::Reserved12 | NoteKind::Reserved13 => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(chart.meta.difficulty, Difficulty::Master);
        assert_eq!(chart.meta.play_level, "13+");
        assert_eq!(chart.meta.designer, "Tester");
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
        assert_eq!(slides[0].children[0].long_attr, LongAttr::Control);
        assert_eq!(slides[0].children[1].long_attr, LongAttr::End);
    }

    #[test]
    fn write_roundtrips_fixed_grid_and_met_order() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![
            TimeSignature { id: ObjectId::new(), bar: 0, numerator: 6, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 2, numerator: 4, denominator: 4 },
        ];
        // Hold of 1 beat (480 model ticks = 96 c2s ticks) at tick 1920 (bar 1, tick 0).
        let mut hold = Note::new(NoteKind::Hold, LongAttr::Begin, Tick(1920), 0, 4);
        hold.children.push(Note::new(NoteKind::Hold, LongAttr::End, Tick(2400), 0, 4));
        chart.notes.push(hold);

        // Slide with Control vertex + End.
        let mut slide = Note::new(NoteKind::Slide, LongAttr::Begin, Tick(3840), 2, 4);
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::Control, Tick(4320), 6, 4));
        slide.children.push(Note::new(NoteKind::Slide, LongAttr::End, Tick(4800), 10, 4));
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
        assert_eq!(re_slide.children[0].long_attr, LongAttr::Control);
        assert_eq!(re_slide.children[1].long_attr, LongAttr::End);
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
        for &(code, idx) in &expected {
            assert_eq!(parse_color_code(code), idx, "parse_color_code({code})");
            assert_eq!(c2s_color_str(idx), code, "c2s_color_str({idx})");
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
        assert_eq!(slides[0].children[0].long_attr, LongAttr::EndNoAction);
        assert_eq!(slides[1].children.len(), 1);
        assert_eq!(slides[1].children[0].long_attr, LongAttr::End);

        let written = write(&chart);
        assert!(written.contains("ASC\t1\t0\t0\t2\tNONE\t5.00\t96\t0\t2\t15.00\tDEF\n"), "{written}");
        assert!(written.contains("ASD\t2\t0\t4\t4\tNONE\t5.00\t96\t8\t4\t5.00\tDEF\n"), "{written}");
        let reparsed = parse(&written).expect("reparse ASC/ASD");
        let re_slides: Vec<&Note> = reparsed.notes.iter().filter(|n| n.kind == NoteKind::AirSlide).collect();
        assert_eq!(re_slides[0].children[0].long_attr, LongAttr::EndNoAction);
        assert_eq!(re_slides[1].children[0].long_attr, LongAttr::End);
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
        assert!(!chart.meta.extended_field);

        let taps: Vec<&Note> = chart.notes.iter().filter(|n| n.kind == NoteKind::Tap).collect();
        assert_eq!(taps.len(), 5);
        assert_eq!(taps[0].children[0].ex_attr, ExAttr::Invert, "AIR + PNK must invert");
        assert_eq!(taps[1].children[0].ex_attr, ExAttr::None, "AIR + GRN is default (not inverted)");
        assert_eq!(taps[2].children[0].ex_attr, ExAttr::Invert, "ADW + GRN must invert");
        assert_eq!(taps[3].children[0].ex_attr, ExAttr::None, "ADW + PNK is default (not inverted)");

        let air = &taps[4].children[0];
        assert_eq!(air.kind, NoteKind::Air);
        assert_eq!(air.children.len(), 1, "chained AHD/AHX must merge into one AirHold");
        let ah = &air.children[0];
        assert_eq!(ah.kind, NoteKind::AirHold);
        assert_eq!(ah.ex_attr, ExAttr::None, "AHX must not set ExJudge");
        let attrs: Vec<LongAttr> = ah.children.iter().map(|c| c.long_attr).collect();
        assert_eq!(attrs, vec![LongAttr::Step, LongAttr::Control, LongAttr::Step, LongAttr::EndNoAction]);

        let written = write(&chart);
        assert!(written.contains("AIR\t1\t0\t0\t4\tTAP\tPNK\n"), "{written}");
        assert!(written.contains("ADW\t1\t192\t8\t4\tTAP\tGRN\n"), "{written}");
        assert!(written.contains("AHD\t2\t0\t4\t4\tTAP\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHX\t2\t96\t4\t4\tAHD\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHD\t2\t192\t4\t4\tAHX\t96\tDEF\n"), "{written}");
        assert!(written.contains("AHX\t2\t288\t4\t4\tAHD\t96\tDEF\n"), "{written}");

        let reparsed = parse(&written).expect("reparse written AHD/AHX");
        let re_ah = &reparsed.notes.iter().filter(|n| n.kind == NoteKind::Tap).nth(4).unwrap().children[0].children[0];
        let re_attrs: Vec<LongAttr> = re_ah.children.iter().map(|c| c.long_attr).collect();
        assert_eq!(re_attrs, attrs);
    }

    #[test]
    fn air_slide_chaining_parent_disambiguation_and_legacy_7col_sld() {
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
        assert_eq!(tap_bar2_start.children[0].children[0].children[0].long_attr, LongAttr::Step);
        assert_eq!(tap_bar2_start.children[0].children[0].children[1].long_attr, LongAttr::EndNoAction);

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
        let slide_end = slide.children.iter().find(|c| c.long_attr == LongAttr::End).unwrap();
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
AIR\t1\t0\t-16\t4\tMNE\tDEF
TAP\t1\t96\t28\t4
ALD\t2\t0\t4\t4\t0\t99.0\t96\t4\t4\t99.0\tDEF
";
        let chart = parse(sample).expect("parse OOB + high ALD");
        assert!(chart.meta.extended_field, "OOB notes must enable extended_field");

        let mine = chart.notes.iter().find(|n| n.kind == NoteKind::Damage).unwrap();
        assert_eq!((mine.x, mine.width), (-16, 4), "NotePosFixed clamps x to [-16, 32 - w]");
        assert_eq!(mine.children.len(), 1, "AIR must attach to clamped MNE");

        let tap = chart.notes.iter().find(|n| n.kind == NoteKind::Tap).unwrap();
        assert_eq!((tap.x, tap.width), (28, 4));

        let ald = chart.notes.iter().find(|n| n.kind == NoteKind::AirCrush).unwrap();
        assert_eq!(ald.height, 1584, "h = 99.0 must not truncate at 360");
        assert_eq!(ald.children[0].height, 1584);
    }
}
