//! Compare imported tempo boundaries with the original Mate Plus 384-tick grid.
use chunithm_fumen::model::Tick;
use std::{fs, path::PathBuf};

#[test]
#[ignore = "requires CHUNITHM_DATA_DIR pointing to Mate Plus"]
fn catalog_tempo_boundaries() {
    let root = PathBuf::from(std::env::var_os("CHUNITHM_DATA_DIR").unwrap());
    let mut packs = vec![root.join("App/data/A000")];
    for dir_name in ["option", "options"] {
        if let Ok(entries) = fs::read_dir(root.join(dir_name)) {
            packs.extend(entries.flatten().map(|p| p.path()));
        }
    }
    let mut charts = 0;
    let mut transitions = 0;
    for directory in packs.iter().map(|p| p.join("music")).filter(|p| p.is_dir()) {
        for song in fs::read_dir(directory).unwrap() {
            let song = song.unwrap().path();
            if !song.is_dir() {
                continue;
            }
            for file in fs::read_dir(song).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_none_or(|e| e != "c2s") {
                    continue;
                }
                let text = fs::read_to_string(&path).unwrap();
                let chart = chunithm_fumen::c2s::parse(&text).unwrap();
                let rows: Vec<_> = text
                    .lines()
                    .filter(|line| line.starts_with("BPM\t"))
                    .collect();
                assert_eq!(chart.events.bpm_changes.len(), rows.len(), "{path:?}");
                let mut previous = None;
                let mut seconds = 0.0;
                for (row, change) in rows.iter().zip(&chart.events.bpm_changes) {
                    let fields: Vec<_> = row.split_whitespace().collect();
                    let tick =
                        fields[1].parse::<i32>().unwrap() * 384 + fields[2].parse::<i32>().unwrap();
                    let bpm = fields[3].parse::<f64>().unwrap();
                    if let Some((last, rate)) = previous {
                        seconds += f64::from(tick - last) * 60.0 / (96.0 * rate);
                        transitions += 1;
                    } else {
                        assert_eq!(tick, 0);
                    }
                    assert_eq!(change.tick, Tick(tick * 5), "{path:?}");
                    assert_eq!(change.bpm, bpm);
                    assert!(
                        (chart.events.seconds_at(change.tick) - seconds).abs() < 1e-9,
                        "{path:?} {row}"
                    );
                    previous = Some((tick, bpm));
                }
                charts += 1;
            }
        }
    }
    assert!(charts > 0 && transitions > 0);
    println!("Verified {charts} charts and {transitions} tempo transitions");
}
