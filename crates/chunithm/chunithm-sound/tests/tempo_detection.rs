//! Tempo detection on real CHUNITHM songs whose BPM is known from their charts.
//! Runs when `CHUNITHM_DATA_DIR` points at the game's `App/data` folder.

use std::path::Path;

use chunithm_sound::open_music_stream;
use lumina_audio::{BpmOptions, DecodedAudio};

/// Chart BPM when every `BPM` line agrees (no tempo changes).
fn constant_bpm(chart: &Path) -> Option<f64> {
    let text = std::fs::read_to_string(chart).ok()?;
    let mut bpms = text
        .lines()
        .filter_map(|l| l.strip_prefix("BPM\t"))
        .filter_map(|l| l.split('\t').nth(2)?.parse::<f64>().ok());
    let first = bpms.next()?;
    bpms.all(|b| (b - first).abs() < 1e-6).then_some(first)
}

#[test]
fn detects_chart_tempo_of_game_songs() {
    let Ok(root) = std::env::var("CHUNITHM_DATA_DIR") else {
        return;
    };
    let a000 = Path::new(&root).join("A000");
    let mut directories: Vec<_> = std::fs::read_dir(a000.join("music"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    directories.sort();
    let (mut tried, mut exact, mut near) = (0, 0, 0);
    for directory in directories {
        let Some(id) = directory
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix("music"))
            .map(str::to_owned)
        else {
            continue;
        };
        let Some(bpm) = constant_bpm(&directory.join(format!("{id}_03.c2s"))) else {
            continue;
        };
        let awb = a000.join(format!("cueFile/cueFile00{id}/music{id}.awb"));
        if !awb.exists() {
            continue;
        }
        let options = BpmOptions {
            min_bpm: bpm * 0.7,
            max_bpm: bpm * 1.4,
        };
        let t = std::time::Instant::now();
        let decoder = open_music_stream(std::fs::read(&awb).unwrap()).unwrap();
        let a = DecodedAudio::decode(decoder).unwrap().analyze(options);
        let error = (a.bpm - bpm).abs();
        tried += 1;
        exact += usize::from(error <= 0.05);
        near += usize::from(error <= 0.5);
        println!(
            "music{id}: chart {bpm:.2} ours {:.2} conf {:.2} offset {:.3}s ({:.0} ms)",
            a.bpm,
            a.confidence,
            a.grid_offset,
            t.elapsed().as_secs_f64() * 1000.0
        );
        if tried == 40 {
            break;
        }
    }
    println!("{exact}/{tried} within 0.05 BPM, {near}/{tried} within 0.5 BPM");
    assert!(tried > 0);
    assert!(exact * 10 >= tried * 8, "{exact}/{tried} exact");
}
