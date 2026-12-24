//! Verify live callbacks and the clock using the bundled test fixture at zero gain.
use lumina_playback::{Engine, Volumes};
use std::path::Path;
use std::time::Duration;

fn main() -> Result<(), &'static str> {
    let mut engine = Engine::open(Volumes {
        music: 0.,
        tap: 0.,
        metronome: 0.,
    });
    let before = engine.output_statistics().ok_or("no active audio backend")?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/sine-1s.flac");
    engine
        .load_music(Some(&path))
        .ok_or("cannot open fixture")?;
    engine.prepare_music(0., 1.);
    engine.play_music();
    std::thread::sleep(Duration::from_millis(300));
    engine.pause_playback();
    std::thread::sleep(Duration::from_millis(50));
    let progress = engine.music_progress_ms().ok_or("missing sample clock")?;
    std::thread::sleep(Duration::from_millis(100));
    if progress == 0 || engine.music_progress_ms() != Some(progress) {
        return Err("clock failed to start or freeze");
    }
    engine.resume_playback();
    std::thread::sleep(Duration::from_millis(200));
    let after = engine.output_statistics().ok_or("lost output")?;
    println!("{after:?}");
    if after.callbacks <= before.callbacks
        || engine.music_progress_ms().is_none_or(|ms| ms <= progress)
    {
        return Err("clock failed to resume");
    }
    engine.stop_music();
    Ok(())
}
