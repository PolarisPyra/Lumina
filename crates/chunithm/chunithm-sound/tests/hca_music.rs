//! Checks trimmed HCA lengths against Mate Plus `Waveform.NumSamples`. Needs `CHUNITHM_DATA_DIR`
//! (the Mate Plus root or its `App/data`).

use chunithm_sound::hca::{CHUNITHM_KEY, HcaStream};
use std::path::PathBuf;

#[test]
fn music_matches_acb_sample_counts() {
    let Some(root) = std::env::var_os("CHUNITHM_DATA_DIR").map(PathBuf::from) else {
        return;
    };
    for (file, frames) in [
        (
            "App/data/A000/cueFile/cueFile000003/music0003.awb",
            6_169_963,
        ),
        (
            "options/A001/cueFile/cueFile003005/music3005.awb",
            5_438_400,
        ),
    ] {
        let Some(path) = [root.join(file), root.join("../..").join(file)]
            .into_iter()
            .find(|p| p.is_file())
        else {
            continue;
        };
        let mut stream = HcaStream::open(std::fs::read(&path).unwrap(), 0, CHUNITHM_KEY).unwrap();
        assert_eq!(stream.frames(), frames, "{file}");
        let mut buffer = vec![0.0; 4096 * stream.channels()];
        let mut total = 0u64;
        loop {
            let n = stream.read(&mut buffer);
            if n == 0 {
                break;
            }
            total += (n / stream.channels()) as u64;
        }
        assert_eq!(total, frames, "{file}: frames read");
        println!("{file}: {total} frames");
        // Seeking mid-stream reproduces the sequential decode exactly.
        let ch = stream.channels();
        let target = frames / 3 + 517;
        stream.seek(0);
        let mut sequence = vec![0.0; (target as usize + 2048) * ch];
        assert_eq!(stream.read(&mut sequence), sequence.len());
        stream.seek(target);
        let mut jumped = vec![0.0; 2048 * ch];
        assert_eq!(stream.read(&mut jumped), jumped.len());
        assert_eq!(&sequence[target as usize * ch..], &jumped[..], "{file}: seek");
    }
}
