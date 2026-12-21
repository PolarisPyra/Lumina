//! End-to-end verification of every official CHUNITHM chart in a local game data directory.
//!
//! Run with:
//! `CHUNITHM_DATA_DIR="/home/polaris/Documents/Chunithm Mate Plus" cargo test -p margrete-app --release --test chunithm_catalog_verify -- --ignored --nocapture`

use std::path::Path;
use std::time::Instant;

use umiguri::chunithm_fs::{catalog_for_dir, decode_chunithm_bgm_to_wav, resolve_chunithm_roots, resolve_cue_awb};
use umiguri::raster::Framebuffer;
use umiguri::render::render_3d_scene;
use umiguri::{ChartMeta, CompiledChart, GameEngine, InputState, UmiguriSettings};

#[test]
#[ignore = "requires CHUNITHM_DATA_DIR pointing to a local CHUNITHM game data directory"]
#[allow(clippy::too_many_lines, reason = "end-to-end verification across catalog, AutoPlay, BGM decode, and 3D render")]
fn verify_all_official_chunithm_charts_parse_compile_and_autoplay() {
    let data_dir = std::env::var("CHUNITHM_DATA_DIR")
        .unwrap_or_else(|_| "/home/polaris/Documents/Chunithm Mate Plus".to_owned());
    let start = Instant::now();
    let catalog = catalog_for_dir(&data_dir).expect("CHUNITHM catalog should load");
    let roots = resolve_chunithm_roots(Path::new(&data_dir)).expect("CHUNITHM roots should resolve");

    let mut total_charts = 0usize;
    let mut parse_errors = 0usize;
    let mut autoplay_passed = 0usize;
    let mut autoplay_zero_note = 0usize;
    let mut autoplay_failed = 0usize;
    let mut stages_resolved = 0usize;
    let mut bgms_resolved = 0usize;

    let settings = UmiguriSettings {
        chunithm_data_dir: data_dir,
        ..UmiguriSettings::default()
    };
    let input = InputState::default();

    for song in &catalog.music {
        if catalog.find_stage_by_num_id(song.stage_num_id).is_some() {
            stages_resolved += 1;
        }
        if resolve_cue_awb(&roots, song.cue_id).is_some() {
            bgms_resolved += 1;
        }
        for fumen in &song.fumens {
            total_charts += 1;
            let bytes = std::fs::read(&fumen.c2s_path).expect("c2s file should be readable");
            let text = String::from_utf8_lossy(&bytes);
            let chart = match margrete_format::c2s::parse(&text) {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("PARSE FAIL {}: {err}", fumen.c2s_path.display());
                    parse_errors += 1;
                    continue;
                }
            };
            let compiled = CompiledChart::compile(&chart, false, true);
            let mut engine = GameEngine::new(&compiled);
            if engine.summary.total_notes == 0 {
                autoplay_zero_note += 1;
                continue;
            }
            let end_time = compiled.prefix_max_end_time.last().copied().unwrap_or(0.0) + 1.0;
            let dt = 1.0 / 30.0;
            let mut t = -0.1;
            while t <= end_time {
                let _ = engine.update(&compiled, t, dt, &input, &settings, true);
                t += dt;
            }
            if engine.summary.miss == 0 && engine.summary.score == 1_010_000 {
                autoplay_passed += 1;
            } else {
                eprintln!(
                    "AUTOPLAY FAIL {} [{}]: score={} miss={} jc={}/{}",
                    song.title,
                    fumen.level_text,
                    engine.summary.score,
                    engine.summary.miss,
                    engine.summary.justice_critical,
                    engine.summary.total_notes
                );
                autoplay_failed += 1;
            }
        }
    }

    // Verify BGM HCA decode + 3D rendering on the first song's highest difficulty chart.
    let sample_song = &catalog.music[0];
    let sample_fumen = sample_song.fumens.last().expect("song has at least one fumen");
    let awb = resolve_cue_awb(&roots, sample_song.cue_id).expect("sample song has .awb");
    let cache_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/test_bgm_cache");
    let wav = decode_chunithm_bgm_to_wav(&awb, &cache_dir).expect("sample HCA BGM should decode to WAV");
    let wav_len = std::fs::metadata(&wav).expect("wav exists").len();
    let _ = std::fs::remove_dir_all(&cache_dir);

    let sample_text = std::fs::read_to_string(&sample_fumen.c2s_path).expect("read sample c2s");
    let sample_chart = margrete_format::c2s::parse(&sample_text).expect("parse sample c2s");
    let sample_compiled = CompiledChart::compile(&sample_chart, false, true);
    let mut sample_engine = GameEngine::new(&sample_compiled);
    sample_engine.seek(&sample_compiled, 10.0);
    let mut fb = Framebuffer::new(1280, 720);
    render_3d_scene(&mut fb, &sample_compiled, &ChartMeta::default(), &sample_engine, &input, &settings);
    let mesh = fb.finish_frame();
    assert!(!mesh.vertices.is_empty(), "3D render must produce vertices for official chart");

    println!(
        "Verified in {:.2}s: {} songs ({} stages resolved, {} BGMs resolved), {}/{} charts parsed (0 errors={}), AutoPlay: {}/{} scored 1,010,000 AJ with 0 misses ({} zero-note charts, {} failed), BGM WAV={} bytes, 3D verts={}",
        start.elapsed().as_secs_f64(),
        catalog.music.len(),
        stages_resolved,
        bgms_resolved,
        total_charts - parse_errors,
        total_charts,
        parse_errors == 0,
        autoplay_passed,
        autoplay_passed + autoplay_failed,
        autoplay_zero_note,
        autoplay_failed,
        wav_len,
        mesh.vertices.len(),
    );

    assert_eq!(parse_errors, 0, "all official .c2s charts must parse cleanly");
    assert_eq!(autoplay_failed, 0, "all official .c2s charts must achieve 1,010,000 AJ in AutoPlay");
    assert_eq!(stages_resolved, catalog.music.len(), "every song must resolve a stage");
    assert_eq!(bgms_resolved, catalog.music.len(), "every song must resolve a BGM .awb");
}
