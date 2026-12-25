//! Tests of the CHUNITHM judge (`chusanApp.exe` parity).

use chunithm_charting::c2s::parse as parse_c2s;
use chunithm_charting::playback::CompiledChart;
use lumina_play_settings::{PlaySettings, SkinMode};

use crate::engine::GameEngine;
use crate::input::{GROUND_SENSOR_COUNT, InputState};
use crate::judgment::{Judgment, TimingDetail};
use crate::note_judge::{JudgeSound, LoopCue};
use crate::sound_event::SoundEvent;

const FRAME: f64 = 1.0 / 60.0;

fn chunithm_settings(auto_play: bool) -> PlaySettings {
    PlaySettings { skin_mode: SkinMode::ChunithmData, auto_play, ..PlaySettings::default() }
}

fn compile(c2s: &str) -> CompiledChart {
    let chart = parse_c2s(c2s).expect("valid C2S test chart");
    CompiledChart::compile(&chart, false, false)
}

#[test]
fn autoplay_scores_all_justice_critical_across_all_note_types() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
TAP\t1\t0\t0\t4
CHR\t1\t96\t4\t4\tCN
FLK\t1\t192\t8\t4\tL
MNE\t1\t288\t12\t4
HLD\t2\t0\t0\t4\t192
SLD\t2\t192\t4\t4\t192\t8\t4\tSLD
TAP\t3\t0\t4\t4
AUP\t3\t0\t4\t4\tTAP
AHD\t3\t0\t4\t4\t192\t3\t0\t4\t4\tAUP
TAP\t4\t0\t8\t4
AUR\t4\t0\t8\t4\tTAP
ASC\t4\t0\t8\t4\t192\t10\t4\t5.0\t4.0\t4\t8\t4\tAUR
ALD\t5\t0\t0\t4\t192\t4\t4\t10.0\t10.0\t48\tPNK
ALD\t6\t0\t4\t4\t192\t4\t4\t10.0\t10.0\t0\tDEF
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new(&compiled);
    let settings = chunithm_settings(true);
    let input = InputState::default();

    let mut saw_long_start = false;
    let mut saw_long_end = false;
    let mut saw_extap = false;
    let mut saw_air_hold = false;
    for step in 0..=960 {
        let t = f64::from(step) * FRAME;
        let events = engine.update(&compiled, t, FRAME, &input, &settings, true);
        if events.contains(&SoundEvent::ExTap) {
            saw_extap = true;
        }
        if events.contains(&SoundEvent::AirHold) {
            saw_air_hold = true;
        }
        for cue in engine.last_judge_sounds() {
            if matches!(cue, JudgeSound::LongStart { cue: LoopCue::Hold | LoopCue::Slide, .. }) {
                saw_long_start = true;
            }
            if matches!(cue, JudgeSound::LongEnd { .. }) {
                saw_long_end = true;
            }
        }
    }

    assert_eq!(engine.summary.judged, compiled.total_notes);
    assert_eq!(engine.summary.justice_critical, compiled.total_notes);
    assert_eq!(engine.summary.miss, 0);
    assert_eq!(engine.summary.score, 1_010_000);
    assert!(saw_long_start, "expected Hold/Slide LongStart cue");
    assert!(saw_long_end, "expected LongEnd cue");
    assert!(saw_extap, "expected ExTap cue");
    assert!(saw_air_hold, "expected AirHold cue");
}

#[test]
fn manual_tap_windows_and_window_cutting_match_chusan() {
    // Two TAPs on the same lane 8 frames apart at 120 BPM (bar 1 tick 0 = 2.0s, tick 25.6 -> use 24 ticks = 0.125s = 7.5f).
    // With hard tap late miss = 5f and fast miss = -5f, 7.5f apart cuts the shared boundary at 3.75f.
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
TAP\t1\t0\t0\t4
TAP\t1\t24\t0\t4
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(false);
    let mut input = InputState::default();

    // Advance up to 2.0s + 3.0 frames (still late Justice on note 0 because cut is 3.75f).
    for step in 0..123 {
        let t = f64::from(step) * FRAME;
        input.step_frame();
        engine.update(&compiled, t, FRAME, &input, &settings, true);
    }
    // Press lane 0 at 2.0s + 3.0f (step 123 = 2.05s): hits note 0 as Late Justice.
    input.set_sensor(0, true);
    input.step_frame();
    engine.update(&compiled, 123.0 * FRAME, FRAME, &input, &settings, true);
    assert_eq!(engine.states[0].judgment, Some(Judgment::Justice));
    assert_eq!(engine.summary.late_j, 1);
    assert_eq!(engine.states[1].judgment, None, "second note must not be stolen on the same press");

    // Release and press again right inside note 1's [-0.5, +0.5) JusticeHeaven window
    // (note 1 is at 2.125s = 127.5f; step 127 = -0.5f is inclusive on the fast boundary).
    input.set_sensor(0, false);
    for step in 124..127 {
        input.step_frame();
        engine.update(&compiled, f64::from(step) * FRAME, FRAME, &input, &settings, true);
    }
    input.set_sensor(0, true);
    input.step_frame();
    engine.update(&compiled, 127.0 * FRAME, FRAME, &input, &settings, true);
    assert_eq!(engine.states[1].judgment, Some(Judgment::JusticeCritical));
    assert_eq!(engine.summary.fast_jc + engine.summary.late_jc, 0, "innermost JusticeHeaven has no FAST/LATE detail");
}

#[test]
fn manual_hold_keep_release_grace_and_mine_avoidance() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
HLD\t1\t0\t0\t4\t192
MNE\t2\t0\t8\t4
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(false);
    let mut input = InputState::default();

    // Hold lane 0 from bar 1 (2.0s = frame 120) through bar 1.5 (3.0s = frame 180).
    // Do NOT touch lane 8..12 for the mine at bar 2 (4.0s = frame 240).
    for step in 0..=260 {
        let t = f64::from(step) * FRAME;
        input.set_sensor(0, (120..=182).contains(&step));
        input.step_frame();
        engine.update(&compiled, t, FRAME, &input, &settings, true);
    }

    assert_eq!(engine.summary.judged, compiled.total_notes);
    assert_eq!(engine.summary.justice_critical, compiled.total_notes);
    assert_eq!(engine.summary.miss, 0);
}

#[test]
fn manual_mine_triggers_miss_when_touched_past_limit() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
MNE\t1\t0\t4\t4
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(false);
    let mut input = InputState::default();
    input.set_sensor(8, true); // lane 4 held across mine window

    let mut saw_damage = false;
    for step in 0..=135 {
        input.step_frame();
        let events = engine.update(&compiled, f64::from(step) * FRAME, FRAME, &input, &settings, true);
        if events.contains(&SoundEvent::Damage) {
            saw_damage = true;
        }
    }

    assert_eq!(engine.states[0].judgment, Some(Judgment::Miss));
    assert!(saw_damage, "touching a DAMAGE note past touch_limit must emit Damage sound");
}

#[test]
fn manual_flick_press_and_slash_combines_grades() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
FLK\t1\t0\t4\t4\tL
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(false);
    let mut input = InputState::default();

    let mut saw_flick = false;
    for step in 0..=135 {
        // Press lane 5 at frame 120 (exact 2.0s), then slash across to lane 7 at frame 122 (travel = 2.0 >= 1.0).
        input.set_sensor(10, step == 120 || step == 121);
        input.set_sensor(14, step == 122 || step == 123);
        input.step_frame();
        let events = engine.update(&compiled, f64::from(step) * FRAME, FRAME, &input, &settings, true);
        if events.contains(&SoundEvent::Flick) {
            saw_flick = true;
        }
    }

    assert_eq!(engine.states[0].judgment, Some(Judgment::JusticeCritical));
    assert!(saw_flick, "completed slash must emit Flick cue");
}

#[test]
fn manual_air_and_air_hold_respond_to_infrared_beam_motion() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
TAP\t1\t0\t4\t4
AUP\t1\t0\t4\t4\tTAP
AHD\t1\t0\t4\t4\t192\t1\t0\t4\t4\tAUP
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(false);
    let mut input = InputState::default();

    for step in 0..=210 {
        // Press ground TAP at frame 120.
        input.set_sensor(8, step == 120);
        // Raise hand smoothly across beams 0 -> 1 -> 2 -> 3 (step <= 50 per frame so MAX_HAND_STEP does not filter it)
        // and hold in the air through frame 185.
        for beam in 0..6 {
            let on = match step {
                118 => beam == 0,
                119 => beam == 1,
                120 => beam == 2,
                121..=185 => beam == 3,
                _ => false,
            };
            input.set_sensor(GROUND_SENSOR_COUNT + beam, on);
        }
        input.step_frame();
        engine.update(&compiled, f64::from(step) * FRAME, FRAME, &input, &settings, true);
    }

    assert_eq!(engine.summary.judged, compiled.total_notes);
    assert_eq!(engine.summary.miss, 0, "air raise and sustained beam must clear AIR + AIR HOLD");
    assert_eq!(engine.summary.justice_critical, compiled.total_notes);
    assert!(engine.popups.iter().all(|p| p.detail == TimingDetail::Exact || p.judgment == Judgment::JusticeCritical));
}

#[test]
fn seek_mid_hold_continues_smoothly_under_chunithm_judge() {
    let c2s = "\
VERSION\t1.15.00\t1.15.00
BPM_DEF\t120.000\t120.000\t120.000\t120.000
MET_DEF\t4\t4
RESOLUTION\t384
CLK_DEF\t384
BPM\t0\t0\t120.000
MET\t0\t0\t4\t4
HLD\t1\t0\t0\t4\t384
";
    let compiled = compile(c2s);
    let mut engine = GameEngine::new_chunithm(&compiled);
    let settings = chunithm_settings(true);
    let input = InputState::default();

    // Seek directly into the middle of the HOLD (bar 1.5 = 3.0s).
    engine.seek(&compiled, 3.0);
    assert!(engine.summary.judged > 0 && engine.summary.judged < compiled.total_notes);

    for step in 180..=300 {
        engine.update(&compiled, f64::from(step) * FRAME, FRAME, &input, &settings, true);
    }
    assert_eq!(engine.summary.judged, compiled.total_notes);
    assert_eq!(engine.summary.miss, 0);
    assert_eq!(engine.summary.score, 1_010_000);
}
