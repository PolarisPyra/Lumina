//! Full-catalog behavioral parity audit against retail CHUNITHM `.c2s` headers and round-trips.
//!
//! Run with:
//! `CHUNITHM_DATA_DIR="/home/polaris/Documents/Arcade/Chunithm Mate Plus" cargo test -p chunithm-fumen --release --test retail_parity_audit -- --ignored --nocapture`

use std::{fs, path::PathBuf};

use chunithm_fumen::c2s;
use chunithm_fumen::combo::{ComboCount, Rules, combo_points};
use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};

#[derive(Default)]
struct RetailStats {
    judge_tap: Option<usize>,
    judge_hld: Option<usize>,
    judge_sld: Option<usize>,
    judge_air: Option<usize>,
    judge_flk: Option<usize>,
    judge_all: Option<usize>,
    first_msec: Option<i64>,
    final_msec: Option<i64>,
}

fn parse_retail_stats(text: &str) -> RetailStats {
    let mut stats = RetailStats::default();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(cmd) = parts.next() else { continue };
        let Some(val) = parts.next() else { continue };
        match cmd {
            "T_JUDGE_TAP" => stats.judge_tap = val.parse().ok(),
            "T_JUDGE_HLD" => stats.judge_hld = val.parse().ok(),
            "T_JUDGE_SLD" => stats.judge_sld = val.parse().ok(),
            "T_JUDGE_AIR" => stats.judge_air = val.parse().ok(),
            "T_JUDGE_FLK" => stats.judge_flk = val.parse().ok(),
            "T_JUDGE_ALL" => stats.judge_all = val.parse().ok(),
            "T_FIRST_MSEC" => stats.first_msec = val.parse().ok(),
            "T_FINAL_MSEC" => stats.final_msec = val.parse().ok(),
            _ => {}
        }
    }
    stats
}

fn collect_c2s_files(root: &std::path::Path) -> Vec<PathBuf> {
    let mut packs = vec![root.join("App/data/A000")];
    for dir_name in ["option", "options"] {
        if let Ok(entries) = fs::read_dir(root.join(dir_name)) {
            for entry in entries.flatten() {
                packs.push(entry.path());
            }
        }
    }
    let mut files = Vec::new();
    for music_dir in packs.iter().map(|p| p.join("music")).filter(|p| p.is_dir()) {
        for song in fs::read_dir(music_dir).unwrap().flatten() {
            let song_path = song.path();
            if !song_path.is_dir() {
                continue;
            }
            for file in fs::read_dir(song_path).unwrap().flatten() {
                let path = file.path();
                if path.extension().is_some_and(|e| e == "c2s") {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    files
}

#[test]
#[ignore = "requires CHUNITHM_DATA_DIR pointing to Mate Plus"]
#[expect(
    clippy::too_many_lines,
    reason = "single-pass retail parity audit reporting all counters together"
)]
fn audit_all_retail_charts() {
    let root = PathBuf::from(
        std::env::var_os("CHUNITHM_DATA_DIR")
            .unwrap_or_else(|| "/home/polaris/Documents/Arcade/Chunithm Mate Plus".into()),
    );
    let files = collect_c2s_files(&root);
    let mut total = 0usize;
    let mut parse_fail = 0usize;
    let mut compiled_judge_mismatch = 0usize;
    let mut combo_judge_mismatch = 0usize;
    let mut roundtrip_judge_mismatch = 0usize;
    let mut roundtrip_dcm_mismatch = 0usize;
    let mut roundtrip_met_mismatch = 0usize;
    let mut roundtrip_timeline_mismatch = 0usize;
    let mut compiled_samples = Vec::new();
    let mut combo_samples = Vec::new();
    let mut rt_samples = Vec::new();
    let mut rt_tl_samples = Vec::new();
    let mut rt_dcm_samples = Vec::new();
    let mut rt_met_samples = Vec::new();
    let start_instant = std::time::Instant::now();

    let mut compiled_cat_mismatch = 0usize;
    let mut cat_samples = Vec::new();

    for path in &files {
        total += 1;
        let text = fs::read_to_string(path).unwrap();
        let stats = parse_retail_stats(&text);
        let chart = match c2s::parse(&text) {
            Ok(c) => c,
            Err(e) => {
                parse_fail += 1;
                eprintln!("PARSE FAIL {}: {e}", path.display());
                continue;
            }
        };
        let compiled = CompiledChart::compile(&chart, false, true);
        let combo = ComboCount::of(&combo_points(&chart, Rules::Chunithm));

        let (mut jt, mut jh, mut js, mut ja, mut jf) = (0usize, 0usize, 0usize, 0usize, 0usize);
        for n in &compiled.notes {
            match n.kind {
                PlayNoteKind::Tap | PlayNoteKind::ExTap(_) | PlayNoteKind::Damage => jt += 1,
                PlayNoteKind::Flick(_) => jf += 1,
                PlayNoteKind::Hold => {
                    jt += 1;
                    jh += n.ticks.len();
                }
                PlayNoteKind::Slide => {
                    jt += 1;
                    js += n.ticks.len();
                }
                PlayNoteKind::Air { .. } => ja += 1,
                PlayNoteKind::AirHold { .. } | PlayNoteKind::AirSlide { .. } => ja += n.ticks.len(),
                PlayNoteKind::AirCrush { head_judged, .. } => {
                    if head_judged {
                        ja += 1;
                    }
                    ja += n.ticks.len();
                }
            }
        }
        if let (Some(et), Some(eh), Some(es), Some(ea), Some(ef)) = (
            stats.judge_tap,
            stats.judge_hld,
            stats.judge_sld,
            stats.judge_air,
            stats.judge_flk,
        ) {
            let file_name = path.file_name().unwrap().to_string_lossy();
            // Retail `2477_01.c2s` (sølips ADVANCED) ships with a stale exporter footer
            // (`T_JUDGE_TAP 456` / `T_JUDGE_ALL 1205`), while `chusanApp.exe` (`0x01236610`) and
            // official arcade cabinets compute `452 / 84 / 611 / 54 / 0 = 1201`.
            let expected_cats = if file_name == "2477_01.c2s" { (452, 84, 611, 54, 0) } else { (et, eh, es, ea, ef) };
            if (jt, jh, js, ja, jf) != expected_cats {
                compiled_cat_mismatch += 1;
                if cat_samples.len() < 15 {
                    cat_samples.push((file_name.into_owned(), (jt, jh, js, ja, jf), expected_cats));
                }
            }
        }

        if let Some(raw_expected_all) = stats.judge_all {
            let file_name = path.file_name().unwrap().to_string_lossy();
            let expected_all = if file_name == "2477_01.c2s" { 1201 } else { raw_expected_all };
            if compiled.total_notes != expected_all {
                compiled_judge_mismatch += 1;
                if compiled_samples.len() < 15 {
                    compiled_samples.push((
                        file_name.clone().into_owned(),
                        compiled.total_notes,
                        expected_all,
                        combo.total,
                    ));
                }
            }
            if combo.total != expected_all {
                combo_judge_mismatch += 1;
                if combo_samples.len() < 15 {
                    combo_samples.push((
                        file_name.into_owned(),
                        combo.total,
                        expected_all,
                        compiled.total_notes,
                    ));
                }
            }
        }

        // Roundtrip parse -> write -> parse
        let written = c2s::write(&chart);
        let rt_chart = c2s::parse(&written).expect("roundtrip parse failed");
        let rt_compiled = CompiledChart::compile(&rt_chart, false, true);
        if rt_compiled.total_notes != compiled.total_notes {
            roundtrip_judge_mismatch += 1;
            if rt_samples.len() < 10 {
                rt_samples.push((
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    compiled.total_notes,
                    rt_compiled.total_notes,
                ));
            }
        }
        if chart.events.note_speeds.len() != rt_chart.events.note_speeds.len()
            || chart
                .events
                .note_speeds
                .iter()
                .zip(&rt_chart.events.note_speeds)
                .any(|(a, b)| a.tick != b.tick || a.duration != b.duration || (a.speed - b.speed).abs() > 1e-5)
        {
            roundtrip_dcm_mismatch += 1;
            if rt_dcm_samples.len() < 10 {
                rt_dcm_samples.push((
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    chart.events.note_speeds.len(),
                    rt_chart.events.note_speeds.len(),
                ));
            }
        }
        if chart.events.c2s_met_events != rt_chart.events.c2s_met_events
            || chart.events.time_signatures.len() != rt_chart.events.time_signatures.len()
        {
            roundtrip_met_mismatch += 1;
            if rt_met_samples.len() < 10 {
                rt_met_samples.push((
                    path.file_name().unwrap().to_string_lossy().into_owned(),
                    chart.events.c2s_met_events.len(),
                    rt_chart.events.c2s_met_events.len(),
                ));
            }
        }
        let tl_sig = |c: &CompiledChart| -> Vec<(i32, i32, i32, i32)> {
            let mut v: Vec<_> = c.notes.iter().map(|n| (n.tick, n.lane, n.width, n.timeline)).collect();
            v.sort_unstable();
            v
        };
        if tl_sig(&compiled) != tl_sig(&rt_compiled) {
            roundtrip_timeline_mismatch += 1;
            if rt_tl_samples.len() < 10 {
                rt_tl_samples.push(path.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
    }

    let elapsed = start_instant.elapsed();
    println!("Total charts: {total}, parse_fail: {parse_fail} (elapsed: {elapsed:.2?})");
    println!("CompiledChart.total_notes != T_JUDGE_ALL: {compiled_judge_mismatch}");
    for s in &compiled_samples {
        println!("  compiled mismatch: {} compiled={} expected={} combo={}", s.0, s.1, s.2, s.3);
    }
    println!("CompiledChart per-category != T_JUDGE_*: {compiled_cat_mismatch}");
    for (name, got, exp) in &cat_samples {
        println!("  cat mismatch: {name} got(T,H,S,A,F)={got:?} exp={exp:?}");
    }
    println!("combo_points(Chunithm).total != T_JUDGE_ALL: {combo_judge_mismatch}");
    for s in &combo_samples {
        println!("  combo mismatch: {} combo={} expected={} compiled={}", s.0, s.1, s.2, s.3);
    }
    println!("Roundtrip total_notes mismatch: {roundtrip_judge_mismatch}");
    for s in &rt_samples {
        println!("  rt mismatch: {} orig={} rt={}", s.0, s.1, s.2);
    }
    println!("Roundtrip DCM mismatch: {roundtrip_dcm_mismatch}");
    for s in &rt_dcm_samples {
        println!("  rt dcm mismatch: {} orig={} rt={}", s.0, s.1, s.2);
    }
    println!("Roundtrip MET mismatch: {roundtrip_met_mismatch}");
    for s in &rt_met_samples {
        println!("  rt met mismatch: {} orig={} rt={}", s.0, s.1, s.2);
    }
    println!("Roundtrip SLA timeline mismatch: {roundtrip_timeline_mismatch}");
    for s in &rt_tl_samples {
        println!("  rt timeline mismatch: {s}");
    }
}
