//! Reader for CHUNITHM `.c2s` chart files.

use std::collections::HashMap;

use margrete_model::{
    BpmChange, CRUSH_COLOUR_NONE, Chart, DEFAULT_BPM, Difficulty, Direction, ExAttr, LongAttr,
    MAX_AIR_HEIGHT, Note, NoteKind, NoteSpeedChange, ObjectId, ScrollSpeedChange, TICKS_PER_BEAT,
    Tick, TimeSignature,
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
    is_curve: bool,
    color: u8,
}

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
    dir: Direction,
    invert: bool,
}

#[derive(Debug, Clone)]
struct RawAirHold {
    start_tick: i32,
    end_tick: i32,
    x: i32,
    w: i32,
    ex: bool,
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
    let mut met_changes: Vec<(i32, i32, i32)> = Vec::new();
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
                if let (Ok(num), Ok(den)) = (cols[1].trim().parse::<i32>(), cols[2].trim().parse::<i32>())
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
                if let (Ok(bar), Ok(num), Ok(den)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                ) && num > 0
                    && den > 0
                {
                    met_changes.push((bar, num, den));
                }
            }
            _ => {}
        }
    }

    if recognized_lines == 0 {
        return Err(FormatError::malformed("not a CHUNITHM .c2s chart", 0));
    }

    // Build sorted unique time signatures.
    met_changes.sort_by_key(|&(bar, _, _)| bar);
    let mut dedup_met: Vec<(i32, i32, i32)> = Vec::new();
    for (bar, num, den) in met_changes {
        if let Some(last) = dedup_met.last_mut()
            && last.0 == bar
        {
            *last = (bar, num, den);
        } else {
            dedup_met.push((bar, num, den));
        }
    }
    if dedup_met.first().is_none_or(|&(b, _, _)| b != 0) {
        dedup_met.insert(0, (0, def_met.0, def_met.1));
    }
    for &(bar, num, den) in &dedup_met {
        chart.events.time_signatures.push(TimeSignature {
            id: ObjectId::new(),
            bar,
            numerator: num,
            denominator: den,
        });
    }

    let scale_c2s_ticks = |ticks: i32| -> i32 {
        // c2s RESOLUTION is ticks per 4/4 bar (typically 384 = 96/beat); model is 480/beat (1920/bar).
        let num = i64::from(ticks) * i64::from(TICKS_PER_BEAT * 4);
        (num / i64::from(resolution)) as i32
    };

    let bar_to_tick = |target_bar: i32, tick_in_bar: i32| -> i32 {
        let mut acc_ticks: i64 = 0;
        let mut cur_bar = 0i32;
        let mut cur_num = def_met.0;
        let mut cur_den = def_met.1;
        for &(mb, mn, md) in &dedup_met {
            if mb >= target_bar {
                break;
            }
            if mb > cur_bar {
                let bars = i64::from(mb - cur_bar);
                acc_ticks += bars * i64::from(TICKS_PER_BEAT * 4) * i64::from(cur_num) / i64::from(cur_den);
                cur_bar = mb;
            }
            cur_num = mn;
            cur_den = md;
        }
        if target_bar > cur_bar {
            let bars = i64::from(target_bar - cur_bar);
            acc_ticks += bars * i64::from(TICKS_PER_BEAT * 4) * i64::from(cur_num) / i64::from(cur_den);
        }
        acc_ticks as i32 + scale_c2s_ticks(tick_in_bar)
    };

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
                    ground_notes.push(Note::new(NoteKind::Tap, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w));
                }
            }
            "CHR" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
                    let mut note = Note::new(NoteKind::ExTap, LongAttr::None, Tick(bar_to_tick(bar, t)), x, w);
                    note.direction = parse_ex_dir(cols[5].trim());
                    ground_notes.push(note);
                }
            }
            "FLK" if cols.len() >= 6 => {
                if let (Ok(bar), Ok(t), Ok(x), Ok(w)) = parse_4i(&cols[1..5]) {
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
            "SLD" | "SLC" | "SXD" | "SXC" if cols.len() >= 8 => {
                if let (Ok(bar), Ok(t), Ok(x0), Ok(w0), Ok(dur), Ok(x1), Ok(w1)) = (
                    cols[1].trim().parse::<i32>(),
                    cols[2].trim().parse::<i32>(),
                    cols[3].trim().parse::<i32>(),
                    cols[4].trim().parse::<i32>(),
                    cols[5].trim().parse::<i32>(),
                    cols[6].trim().parse::<i32>(),
                    cols[7].trim().parse::<i32>(),
                ) {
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
                    let dir = match cols[0] {
                        "AUL" => Direction::UpLeft,
                        "AUR" => Direction::UpRight,
                        "ADW" => Direction::Down,
                        "ADL" => Direction::DownLeft,
                        "ADR" => Direction::DownRight,
                        _ => Direction::Up,
                    };
                    let invert = cols.get(6).is_some_and(|s| s.trim() == "INV");
                    air_notes.push(RawAirNote { tick: bar_to_tick(bar, t), x, w, dir, invert });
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
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    air_holds.push(RawAirHold {
                        start_tick: start,
                        end_tick: end,
                        x,
                        w,
                        ex: cols[0] == "AHX",
                    });
                }
            }
            "ASD" | "ASC" if cols.len() >= 11 => {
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
                    let start = bar_to_tick(bar, t);
                    let end = start + scale_c2s_ticks(dur).max(1);
                    let color = cols.get(11).map_or(0, |s| parse_color_code(s.trim()));
                    air_slide_segs.push(RawAirSlideSeg {
                        start_tick: start,
                        end_tick: end,
                        x0,
                        w0,
                        h0: c2s_height(h0),
                        x1,
                        w1,
                        h1: c2s_height(h1),
                        is_curve: cols[0] == "ASC",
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

    // Convert SFL/SLP intervals into ScrollSpeedChange events per timeline.
    if !sfl_events.is_empty() {
        let mut by_tl: HashMap<i32, Vec<(i32, i32, f64)>> = HashMap::new();
        for (tl, s, e, spd) in sfl_events {
            by_tl.entry(tl).or_default().push((s, e, spd));
        }
        let mut tls: Vec<i32> = by_tl.keys().copied().collect();
        tls.sort_unstable();
        for tl in tls {
            let mut segs = by_tl.remove(&tl).unwrap_or_default();
            segs.sort_by_key(|&(s, e, _)| (s, e));
            let mut changes: Vec<(i32, f64)> = Vec::new();
            for (i, &(s, e, spd)) in segs.iter().enumerate() {
                changes.push((s, spd));
                let next_starts_at_end = segs.get(i + 1).is_some_and(|&(ns, _, _)| ns <= e);
                if e > s && !next_starts_at_end {
                    changes.push((e, 1.0));
                }
            }
            for (tick, speed) in changes {
                chart.events.scroll_speeds.push(ScrollSpeedChange {
                    id: ObjectId::new(),
                    timeline: tl,
                    tick: Tick(tick),
                    speed,
                });
            }
        }
    }

    // Chain SLIDE segments into NoteKind::Slide trees.
    let slides = build_slides(slide_segs);
    ground_notes.extend(slides);

    // Build AIR-HOLDs and AIR-SLIDEs.
    let mut air_longs: Vec<(i32, i32, i32, Note)> = Vec::new();
    for ah in air_holds {
        let mut begin = Note::new(NoteKind::AirHold, LongAttr::Begin, Tick(ah.start_tick), ah.x, ah.w);
        begin.height = 80;
        if ah.ex {
            begin.ex_attr = ExAttr::ExJudge;
        }
        let mut end = Note::new(NoteKind::AirHold, LongAttr::End, Tick(ah.end_tick), ah.x, ah.w);
        end.height = 80;
        begin.children.push(end);
        air_longs.push((ah.start_tick, ah.x, ah.w, begin));
    }
    for (start_tick, x0, w0, note) in build_air_slides(air_slide_segs) {
        air_longs.push((start_tick, x0, w0, note));
    }

    // Build AIR-CRUSH trees (root notes).
    let air_crushes = build_air_crushes(air_crush_segs);

    // Attach AIR arrows + AIR-HOLD/AIR-SLIDE onto matching ground notes (or Hold/Slide ends).
    let mut air_by_key: HashMap<(i32, i32, i32), Vec<Note>> = HashMap::new();
    for a in air_notes {
        let mut note = Note::new(NoteKind::Air, LongAttr::None, Tick(a.tick), a.x, a.w);
        note.direction = a.dir;
        if a.invert {
            note.ex_attr = ExAttr::Invert;
        }
        air_by_key.entry((a.tick, a.x, a.w)).or_default().push(note);
    }

    // Attach AirHold/AirSlide onto matching Air arrow first if present, else directly onto ground note.
    let mut orphan_air_longs: HashMap<(i32, i32, i32), Vec<Note>> = HashMap::new();
    for (tick, x, w, long_note) in air_longs {
        if let Some(arrows) = air_by_key.get_mut(&(tick, x, w))
            && let Some(arrow) = arrows.first_mut()
        {
            arrow.children.push(long_note);
        } else {
            orphan_air_longs.entry((tick, x, w)).or_default().push(long_note);
        }
    }

    // Attach collected Air notes to ground notes (and to Hold/Slide End children).
    for g in &mut ground_notes {
        attach_air_to_note(g, &mut air_by_key, &mut orphan_air_longs);
        if matches!(g.kind, NoteKind::Hold | NoteKind::Slide) {
            for child in &mut g.children {
                if child.long_attr == LongAttr::End {
                    attach_air_to_note(child, &mut air_by_key, &mut orphan_air_longs);
                }
            }
        }
    }

    // Any remaining unattached Air notes become standalone roots (rare edge cases in WE charts).
    for (_, list) in air_by_key {
        ground_notes.extend(list);
    }
    for (_, list) in orphan_air_longs {
        ground_notes.extend(list);
    }
    ground_notes.extend(air_crushes);

    // Apply SLA (Soflan Area) timeline assignments.
    if !soflan_areas.is_empty() {
        for note in &mut ground_notes {
            apply_soflan_areas(note, &soflan_areas);
        }
    }

    ground_notes.sort_by_key(|n| (n.tick.0, n.x));
    chart.notes = ground_notes;
    chart.events.note_speeds.sort_by_key(|e| e.tick);
    Ok(chart)
}

fn attach_air_to_note(
    note: &mut Note,
    air_by_key: &mut HashMap<(i32, i32, i32), Vec<Note>>,
    orphan_air_longs: &mut HashMap<(i32, i32, i32), Vec<Note>>,
) {
    let key = (note.tick.0, note.x, note.width);
    if let Some(arrows) = air_by_key.remove(&key) {
        note.children.extend(arrows);
    }
    if let Some(longs) = orphan_air_longs.remove(&key) {
        note.children.extend(longs);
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
            let attr = if i + 1 == len {
                LongAttr::End
            } else if seg.is_curve {
                LongAttr::CurveControl
            } else {
                LongAttr::Step
            };
            begin.children.push(Note::new(NoteKind::Slide, attr, Tick(seg.end_tick), seg.x1, seg.w1));
        }
        out.push(begin);
    }
    out
}

fn build_air_slides(mut segs: Vec<RawAirSlideSeg>) -> Vec<(i32, i32, i32, Note)> {
    segs.sort_by_key(|s| (s.start_tick, s.x0, s.w0, s.h0));
    let mut chains: Vec<Vec<RawAirSlideSeg>> = Vec::new();
    let mut end_index: HashMap<(i32, i32, i32, i32), Vec<usize>> = HashMap::new();

    for seg in segs {
        let key = (seg.start_tick, seg.x0, seg.w0, seg.h0);
        let attached = end_index.get_mut(&key).and_then(Vec::pop);
        if let Some(chain_idx) = attached {
            let end_key = (seg.end_tick, seg.x1, seg.w1, seg.h1);
            chains[chain_idx].push(seg);
            end_index.entry(end_key).or_default().push(chain_idx);
        } else {
            let chain_idx = chains.len();
            let end_key = (seg.end_tick, seg.x1, seg.w1, seg.h1);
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
        let len = chain.len();
        for (i, seg) in chain.iter().enumerate() {
            let attr = if i + 1 == len {
                LongAttr::End
            } else if seg.is_curve {
                LongAttr::CurveControl
            } else {
                LongAttr::Step
            };
            let mut pt = Note::new(NoteKind::AirSlide, attr, Tick(seg.end_tick), seg.x1, seg.w1);
            pt.height = seg.h1;
            begin.children.push(pt);
        }
        out.push((first.start_tick, first.x0, first.w0, begin));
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
    (h * 16.0).round().clamp(0.0, f64::from(MAX_AIR_HEIGHT)) as i32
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
        "GRN" | "DGR" => 5,
        "AQA" => 6,
        "CYN" => 7,
        "BLU" => 9,
        "VLT" => 10,
        "PPL" => 11,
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
        4 => "YGR",
        5 => "GRN",
        6 => "SBL",
        7 => "CYN",
        8 => "BLU",
        9 => "VLT",
        10 => "PPL",
        11 => "MGN",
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

fn tick_to_c2s_pos(chart: &Chart, tick: i32) -> (i32, i32) {
    let mut sigs: Vec<(i32, i32, i32)> = chart
        .events
        .time_signatures
        .iter()
        .map(|ts| (ts.bar, ts.numerator.max(1), ts.denominator.max(1)))
        .collect();
    sigs.sort_by_key(|&(bar, _, _)| bar);
    if sigs.is_empty() || sigs[0].0 != 0 {
        sigs.insert(0, (0, 4, 4));
    }

    let mut cur_bar = 0_i32;
    let mut cur_tick = 0_i32;
    let target = tick.max(0);
    for idx in 0..sigs.len() {
        let (_, num, den) = sigs[idx];
        let bar_ticks_480 = (TICKS_PER_BEAT * 4 * num / den).max(1);
        let next_bar = sigs.get(idx + 1).map_or(i32::MAX, |&(b, _, _)| b);
        let bars_in_span = next_bar.saturating_sub(cur_bar);
        let span_ticks = i64::from(bars_in_span) * i64::from(bar_ticks_480);
        let rem = i64::from(target) - i64::from(cur_tick);
        if rem < span_ticks || next_bar == i32::MAX {
            let add_bars = (rem / i64::from(bar_ticks_480)) as i32;
            let in_bar_480 = (rem % i64::from(bar_ticks_480)) as i32;
            let in_bar_384 = ((f64::from(in_bar_480) * 384.0) / f64::from(TICKS_PER_BEAT)).round() as i32;
            return (cur_bar + add_bars, in_bar_384);
        }
        cur_bar = next_bar;
        cur_tick = cur_tick.saturating_add(span_ticks as i32);
    }
    (0, 0)
}

fn ticks_to_c2s_len(dt_480: i32) -> i32 {
    ((f64::from(dt_480.max(0)) * 384.0) / f64::from(TICKS_PER_BEAT)).round() as i32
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
    let _ = writeln!(out, "MET_DEF\t{num0}\t{den0}");
    let _ = writeln!(out, "RESOLUTION\t384");
    let _ = writeln!(out, "CLK_DEF\t384");
    let _ = writeln!(out, "PROGJUDGE_BPM\t240.000");
    let _ = writeln!(out, "PROGJUDGE_AER\t0.999");
    let _ = writeln!(out, "TUTORIAL\t0");
    let _ = writeln!(out);

    for bpm in &chart.events.bpm_changes {
        let (m, t) = tick_to_c2s_pos(chart, bpm.tick.0);
        let _ = writeln!(out, "BPM\t{m}\t{t}\t{:.3}", bpm.bpm);
    }
    for ts in &chart.events.time_signatures {
        let _ = writeln!(out, "MET\t{}\t0\t{}\t{}", ts.bar.max(0), ts.numerator.max(1), ts.denominator.max(1));
    }
    for sfl in &chart.events.scroll_speeds {
        let (m, t) = tick_to_c2s_pos(chart, sfl.tick.0);
        let _ = writeln!(out, "SFL\t{m}\t{t}\t0\t{:.6}", sfl.speed);
    }
    for dcm in &chart.events.note_speeds {
        let (m, t) = tick_to_c2s_pos(chart, dcm.tick.0);
        let _ = writeln!(out, "DCM\t{m}\t{t}\t0\t{:.6}", dcm.speed);
    }
    let _ = writeln!(out);

    let write_air_child = |out: &mut String, child: &Note, parent_op: &str| {
        let (m, t) = tick_to_c2s_pos(chart, child.tick.0);
        let op = match child.direction {
            Direction::Down => "ADW",
            Direction::Left | Direction::UpLeft => "AUL",
            Direction::Right | Direction::UpRight => "AUR",
            Direction::DownLeft => "ADL",
            Direction::DownRight => "ADR",
            _ => "AUP",
        };
        let _ = writeln!(out, "{op}\t{m}\t{t}\t{}\t{}\t{parent_op}", child.x, child.width);
    };

    for note in &chart.notes {
        let (m, t) = tick_to_c2s_pos(chart, note.tick.0);
        match note.kind {
            NoteKind::Tap => {
                let _ = writeln!(out, "TAP\t{m}\t{t}\t{}\t{}", note.x, note.width);
                for ch in &note.children {
                    if ch.kind == NoteKind::Air {
                        write_air_child(&mut out, ch, "TAP");
                    }
                }
            }
            NoteKind::ExTap => {
                let _ = writeln!(out, "CHR\t{m}\t{t}\t{}\t{}\t{}", note.x, note.width, c2s_dir_str(note.direction));
                for ch in &note.children {
                    if ch.kind == NoteKind::Air {
                        write_air_child(&mut out, ch, "CHR");
                    }
                }
            }
            NoteKind::Flick => {
                let _ = writeln!(out, "FLK\t{m}\t{t}\t{}\t{}\t{}", note.x, note.width, c2s_dir_str(note.direction));
                for ch in &note.children {
                    if ch.kind == NoteKind::Air {
                        write_air_child(&mut out, ch, "FLK");
                    }
                }
            }
            NoteKind::Damage => {
                let _ = writeln!(out, "MNE\t{m}\t{t}\t{}\t{}", note.x, note.width);
            }
            NoteKind::Hold => {
                let end_tick = note.children.last().map_or(note.tick.0 + 384, |c| c.tick.0);
                let len = ticks_to_c2s_len(end_tick - note.tick.0).max(1);
                let _ = writeln!(out, "HLD\t{m}\t{t}\t{}\t{}\t{len}", note.x, note.width);
                for ch in &note.children {
                    for air in &ch.children {
                        if air.kind == NoteKind::Air {
                            write_air_child(&mut out, air, "HLD");
                        }
                    }
                }
            }
            NoteKind::Slide => {
                let mut prev_tick = note.tick.0;
                let mut prev_x = note.x;
                let mut prev_w = note.width;
                for ch in &note.children {
                    if ch.kind == NoteKind::Air {
                        write_air_child(&mut out, ch, "SLD");
                        continue;
                    }
                    let (sm, st) = tick_to_c2s_pos(chart, prev_tick);
                    let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                    let op = if ch.long_attr == LongAttr::CurveControl { "SLC" } else { "SLD" };
                    let _ = writeln!(out, "{op}\t{sm}\t{st}\t{prev_x}\t{prev_w}\t{len}\t{}\t{}", ch.x, ch.width);
                    for air in &ch.children {
                        if air.kind == NoteKind::Air {
                            write_air_child(&mut out, air, op);
                        }
                    }
                    prev_tick = ch.tick.0;
                    prev_x = ch.x;
                    prev_w = ch.width;
                }
            }
            NoteKind::Air => {
                write_air_child(&mut out, note, "NONE");
            }
            NoteKind::AirHold => {
                let end_tick = note.children.last().map_or(note.tick.0 + 384, |c| c.tick.0);
                let len = ticks_to_c2s_len(end_tick - note.tick.0).max(1);
                let _ = writeln!(out, "AHD\t{m}\t{t}\t{}\t{}\t{len}", note.x, note.width);
            }
            NoteKind::AirSlide => {
                let mut prev_tick = note.tick.0;
                let mut prev_x = note.x;
                let mut prev_w = note.width;
                let mut prev_h = f64::from(note.height) / 16.0;
                for ch in &note.children {
                    let (sm, st) = tick_to_c2s_pos(chart, prev_tick);
                    let len = ticks_to_c2s_len(ch.tick.0 - prev_tick).max(1);
                    let h1 = f64::from(ch.height) / 16.0;
                    let op = if ch.long_attr == LongAttr::CurveControl { "ASC" } else { "ASL" };
                    let _ = writeln!(
                        out,
                        "{op}\t{sm}\t{st}\t{prev_x}\t{prev_w}\t{prev_h:.2}\t{len}\t{}\t{}\t{h1:.2}\t{}",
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
            NoteKind::AirCrush => {
                let mut prev_tick = note.tick.0;
                let mut prev_x = note.x;
                let mut prev_w = note.width;
                let mut prev_h = f64::from(note.height) / 16.0;
                let interval = ticks_to_c2s_len(note.crush_interval.max(0));
                for ch in &note.children {
                    let (sm, st) = tick_to_c2s_pos(chart, prev_tick);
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
}
