//! End-to-end verification of every official CHUNITHM chart in a local game data directory.
//!
//! Run with:
//! `CHUNITHM_DATA_DIR="/home/polaris/Documents/Chunithm Mate Plus" cargo test -p lumina-editor --release --test chunithm_catalog_verify -- --ignored --nocapture`

use std::path::Path;
use std::time::Instant;

use chunithm_game_data::installation::{resolve_chunithm_roots, resolve_cue_awb};
use chunithm_rendering::catalog_for_directory;
use lumina_graphics::raster::Framebuffer;
use lumina_game_view::render_3d_scene;
use chunithm_charting::playback::CompiledChart;
use chunithm_gameplay::{GameEngine, InputState};
use lumina_play_settings::PlaySettings;
use chunithm_gameplay::ChartInformation;

#[test]
#[ignore = "requires CHUNITHM_DATA_DIR pointing to a local CHUNITHM game data directory"]
#[allow(
    clippy::too_many_lines,
    reason = "end-to-end verification across catalog, AutoPlay, BGM decode, and 3D render"
)]
fn verify_all_official_chunithm_charts_parse_compile_and_autoplay() {
    let data_directory = std::env::var("CHUNITHM_DATA_DIR")
        .unwrap_or_else(|_| "/home/polaris/Documents/Chunithm Mate Plus".to_owned());
    let start = Instant::now();
    let catalog = catalog_for_directory(&data_directory).expect("CHUNITHM catalog should load");
    let roots =
        resolve_chunithm_roots(Path::new(&data_directory)).expect("CHUNITHM roots should resolve");

    let mut total_charts = 0usize;
    let mut parse_errors = 0usize;
    let mut autoplay_passed = 0usize;
    let mut autoplay_zero_note = 0usize;
    let mut autoplay_failed = 0usize;
    let mut stages_resolved = 0usize;
    let mut bgms_resolved = 0usize;

    let settings = PlaySettings {
        chunithm_data_directory: data_directory,
        ..PlaySettings::default()
    };
    let input = InputState::default();

    for song in &catalog.music {
        if catalog.find_stage_by_number_id(song.stage_number_id).is_some() {
            stages_resolved += 1;
        }
        if resolve_cue_awb(&roots, song.cue_id).is_some() {
            bgms_resolved += 1;
        }
        for fumen in &song.fumens {
            total_charts += 1;
            let bytes = std::fs::read(&fumen.c2s_path).expect("c2s file should be readable");
            let text = String::from_utf8_lossy(&bytes);
            let chart = match chunithm_charting::c2s::parse(&text) {
                Ok(c) => c,
                Err(error) => {
                    eprintln!("PARSE FAIL {}: {error}", fumen.c2s_path.display());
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
            let delta_time = 1.0 / 30.0;
            let mut t = -0.1;
            while t <= end_time {
                let _ = engine.update(&compiled, t, delta_time, &input, &settings, true);
                t += delta_time;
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
    let sample_fumen = sample_song
        .fumens
        .last()
        .expect("song has at least one fumen");
    let awb = resolve_cue_awb(&roots, sample_song.cue_id).expect("sample song has .awb");
    let bgm = chunithm_audio::hca::HcaStream::open(
        std::fs::read(&awb).expect("read awb"),
        0,
        chunithm_audio::hca::CHUNITHM_KEY,
    )
    .expect("sample HCA BGM should decode natively");
    let bgm_frames = bgm.frames();

    let sample_text = std::fs::read_to_string(&sample_fumen.c2s_path).expect("read sample c2s");
    let sample_chart = chunithm_charting::c2s::parse(&sample_text).expect("parse sample c2s");
    let sample_compiled = CompiledChart::compile(&sample_chart, false, true);
    let mut sample_engine = GameEngine::new(&sample_compiled);
    sample_engine.seek(&sample_compiled, 10.0);
    let mut framebuffer = Framebuffer::new(1280, 720);
    render_3d_scene(
        &mut framebuffer,
        &sample_compiled,
        &ChartInformation::default(),
        &sample_engine,
        &input,
        &settings,
    );
    let mesh = framebuffer.finish_frame();
    assert!(
        !mesh.vertices.is_empty(),
        "3D render must produce vertices for official chart"
    );

    println!(
        "Verified in {:.2}s: {} songs ({} stages resolved, {} BGMs resolved), {}/{} charts parsed (0 errors={}), AutoPlay: {}/{} scored 1,010,000 AJ with 0 misses ({} zero-note charts, {} failed), BGM={} frames, 3D verts={}",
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
        bgm_frames,
        mesh.vertices.len(),
    );

    assert_eq!(
        parse_errors, 0,
        "all official .c2s charts must parse cleanly"
    );
    assert_eq!(
        autoplay_failed, 0,
        "all official .c2s charts must achieve 1,010,000 AJ in AutoPlay"
    );
    assert_eq!(
        stages_resolved,
        catalog.music.len(),
        "every song must resolve a stage"
    );
    assert_eq!(
        bgms_resolved,
        catalog.music.len(),
        "every song must resolve a BGM .awb"
    );
}
