//! Engine tests.

use chunithm_fumen::playback::{CompiledChart, PlayNoteKind};
use crate::award::AwardTiming;
use crate::effects::LaneGlowKind;
use crate::frame_timing::{ANSWER_LEAD, AUTOPLAY_LEAD, FRAME, STEP_SOUND_EFFECT_LEAD};
use crate::input::InputState;
use crate::judgment::Judgment;
use crate::judgment_windows::JudgeWindows;
use crate::score::{Rank, ScoreSummary};
use crate::sound_event::SoundEvent;
use lumina_play_settings::{PlaySettings, SkinMode};
use super::PlaySession;
use super::player_input::any_rising_in_span;

use chunithm_fumen::model::{Chart, LongAttribute, Note, NoteKind, Tick};

#[test]
fn score_formula_and_ranks_match_umiguri() {
    let mut s = ScoreSummary { total_notes: 100, judged: 100, justice_critical: 100, ..ScoreSummary::default() };
    s.recompute();
    assert_eq!(s.score, 1_010_000);
    assert_eq!(s.rank(), Rank::SSSPlus);
    assert!(s.is_all_justice());

    s.justice_critical = 0;
    s.justice = 100;
    s.recompute();
    assert_eq!(s.score, 1_000_000);
    assert_eq!(s.rank(), Rank::SS);

    s.justice = 0;
    s.attack = 100;
    s.recompute();
    assert_eq!(s.score, 500_000);
    assert_eq!(s.rank(), Rank::C);
    assert!(s.is_full_combo());
    assert!(!s.is_all_justice());
}

#[test]
fn manual_tap_and_extap_judgments_follow_exact_windows() {
    let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(960), 0, 4); // 1.0s at 120 BPM
    let extap = Note::new(NoteKind::ExTap, LongAttribute::None, Tick(1920), 4, 4); // 2.0s at 120 BPM
    let chart = Chart { notes: vec![tap, extap], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let mut settings = PlaySettings { skin_mode: SkinMode::Umiguri, auto_play: false, ..PlaySettings::default() };
    settings.judgment_timing_a = -100; // cancel fixed -1/60s offset so judge_time == time_secs

    // Press lane 0 at 0.95s (+50ms early = 3.0 frames -> JUSTICE FAST on tapHard).
    let mut input = InputState::default();
    input.set_sensor(0, true);
    input.step_frame();
    let sounds = engine.update(&compiled, 0.95, 1.0 / 60.0, &input, &settings, true);
    assert_eq!(engine.summary.justice, 1);
    assert_eq!(engine.summary.fast, 1);
    assert!(sounds.contains(&SoundEvent::Tap));

    // Press lane 4 at 1.925s (+75ms early = 4.5 frames -> ExTAP is ALWAYS JC!).
    input.clear();
    input.set_sensor(8, true);
    input.step_frame();
    let sounds = engine.update(&compiled, 1.925, 1.0 / 60.0, &input, &settings, true);
    assert_eq!(engine.summary.justice_critical, 1);
    assert!(sounds.contains(&SoundEvent::ExTap));
}

#[test]
fn autoplay_scores_1_010_000_all_justice() {
    let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4);
    let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(960), 4, 4);
    hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1920), 4, 4));
    let chart = Chart { notes: vec![tap, hold], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    for step in 0..180 {
        let t = f64::from(step) / 60.0;
        let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
    }
    assert_eq!(engine.summary.judged, compiled.total_notes);
    assert_eq!(engine.summary.score, 1_010_000);
    assert!(engine.summary.is_all_justice());
}

#[test]
fn autoplay_tracks_air_slide_height_and_completes_end_no_action() {
    let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 2, 4);
    air_slide.height = 80;
    let mut end = Note::new(NoteKind::AirSlide, LongAttribute::EndNoAction, Tick(1440), 10, 4);
    end.height = 120;
    air_slide.children.push(end);

    let chart = Chart { notes: vec![air_slide], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    let mut saw_active_air = false;
    for step in 0..180 {
        let t = f64::from(step) / 60.0;
        let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
        if engine.air_hold_active && engine.air_hand_y.is_some() {
            saw_active_air = true;
        }
    }
    assert!(saw_active_air, "expected active air_hand_y while holding AirSlide");
    assert_eq!(engine.states[0].long_state, 5, "EndNoAction AirSlide must finish at end_time");
}

#[test]
fn award_starts_on_last_judgment_and_result_waits_for_music() {
    let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4); // 0.5s
    let chart = Chart { notes: vec![tap], ..Chart::default() };
    let mut compiled = CompiledChart::compile(&chart, false, true);
    // A non-scoring tail after the last judgment does not delay the award (`0xbce170`).
    compiled.last_note_end_time = 2.0;
    let mut engine = PlaySession::new(&compiled);
    engine.set_bgm_end(Some(8.0));
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();
    engine.seek(&compiled, 0.0);
    engine.update(&compiled, 0.49, 0.49, &input, &settings, true);
    assert!(engine.song_finish_age.is_none());
    // Autoplay judges the TAP half a frame early.
    let events = engine.update(&compiled, 0.4925, 0.0025, &input, &settings, true);
    assert!(events.contains(&SoundEvent::VoiceAllJustice));
    assert_eq!(engine.song_finish_age, Some(0.0));
    // The award is over (3.45 s banner + 2.0 s), but the music is not.
    engine.update(&compiled, 7.4925, 7.0, &input, &settings, true);
    assert_eq!(engine.song_finish_age, Some(7.0));
    assert!(engine.result_ready_age.is_none());
    engine.update(&compiled, 8.0, 0.5075, &input, &settings, true);
    assert_eq!(engine.result_ready_age, Some(0.0));

    let last = 0.5 - AUTOPLAY_LEAD;
    engine.seek(&compiled, 2.25);
    assert!((engine.song_finish_age.unwrap() - (2.25 - last)).abs() < 1e-9);
    assert!(engine.result_ready_age.is_none());
    engine.seek(&compiled, 8.25);
    assert_eq!(engine.result_ready_age, Some(0.25));
    // Without music the result follows the award directly.
    engine.set_bgm_end(None);
    engine.seek(&compiled, 6.0);
    let award_end = last + 207.0 / 60.0 + 2.0;
    assert!((engine.result_ready_age.unwrap() - (6.0 - award_end)).abs() < 1e-9);
}

#[test]
fn award_timing_matches_the_games_wait_states() {
    let clear = AwardTiming::new(false, false, false);
    assert_eq!((clear.banner, clear.gauge_start, clear.result_start), (0.0, 2.0, 2.0));
    let full_combo = AwardTiming::new(false, false, true);
    assert!((full_combo.gauge_start - (205.0 / 60.0 + 2.0)).abs() < 1e-9);
    let all_justice = AwardTiming::new(false, true, true);
    assert!((all_justice.result_start - (207.0 / 60.0 + 2.0)).abs() < 1e-9);
    let failed = AwardTiming::new(true, false, false);
    assert_eq!((failed.gauge_start, failed.result_start), (0.0, 3.0));
}

#[test]
fn manual_step_sound_effect_follows_the_early_grade_and_attack_is_audible() {
    let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(480), 0, 4); // 0.5s
    hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1440), 0, 4)); // 1.5s
    let chart = Chart { notes: vec![hold], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let settings = PlaySettings { skin_mode: SkinMode::Umiguri, auto_play: false, ..PlaySettings::default() };
    let long = JudgeWindows::standard(false).long;
    // `released` seconds of drop are on the timer when the early stage looks at the grade.
    let steps = |released: f64| {
        let mut engine = PlaySession::new(&compiled);
        engine.seek(&compiled, 0.0);
        let input = InputState::default();
        let tail = compiled.notes[0].ticks.last().unwrap().time - settings.judge_offset_seconds();
        engine.states[0].judgment = Some(Judgment::JusticeCritical);
        engine.states[0].long_state = 2;
        engine.states[0].ever_held = true;
        engine.states[0].next_tick = compiled.notes[0].ticks.len() - 1;
        engine.states[0].drop_timer = released;
        let early = engine.update(&compiled, tail - STEP_SOUND_EFFECT_LEAD + 1e-4, 0.0, &input, &settings, true);
        let late = engine.update(&compiled, tail + 1.0 / 60.0, 0.0, &input, &settings, true);
        let count = |sound_events: &[SoundEvent]| sound_events.iter().filter(|e| **e == SoundEvent::HoldStep).count();
        (count(&early), count(&late))
    };
    assert_eq!(steps(0.0), (1, 0));
    assert_eq!(steps(long.limit_attack), (1, 0), "ATTACK sounds the step SE");
    // Too long at the early stage, but the tail forgives two frames.
    assert_eq!(steps(long.limit_attack + FRAME), (0, 1));
    assert_eq!(steps(long.limit_attack + 5.0 * FRAME), (0, 0));
}

#[test]
fn seek_populates_summary_and_air_hold_continuity() {
    let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 0, 4); // 0.5s
    let mut hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(960), 4, 4); // 1.0s..2.0s
    hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1920), 4, 4));
    let mut air_hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(960), 8, 4); // 1.0s..2.0s
    air_hold.height = 80;
    let mut air_end = Note::new(NoteKind::AirHold, LongAttribute::End, Tick(1920), 8, 4);
    air_end.height = 80;
    air_hold.children.push(air_end);

    let chart = Chart { notes: vec![tap, hold, air_hold], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);

    // Seek mid-song (1.5s, inside both ground Hold and AirHold, after Tap).
    engine.seek(&compiled, 1.5);
    assert!(engine.summary.judged >= 2, "prior tap + hold head/ticks should be counted");
    assert_eq!(engine.summary.justice_critical, engine.summary.judged);
    assert_eq!(engine.summary.combo, engine.summary.judged);
    assert!(engine.summary.score > 0, "mid-song seek should compute non-zero score");
    assert_eq!(engine.display_score_u32(), engine.summary.score);
    assert!(engine.air_hold_active, "mid-AirHold seek must activate air_hold_active immediately");
    assert!(engine.air_hand_y.is_some(), "mid-AirHold seek must compute air_hand_y");
    assert!((engine.air_line_alpha - 1.0).abs() < 1e-4);
    assert_ne!(engine.active_ground_long_lanes & (0b1111 << 4), 0, "lanes 4..8 should be marked active for glow suppression");
}

/// An AIR on the end takes the last ticks out of the judgment only (`0x122d572`): the relay and
/// the end still sound and click, in autoplay and in manual play.
#[test]
fn air_ended_long_keeps_its_end_sounds() {
    for auto_play in [true, false] {
        let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(480), 2, 4); // 0.5s
        slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(960), 4, 4)); // 1.0s
        let mut end = Note::new(NoteKind::Slide, LongAttribute::End, Tick(1440), 8, 4); // 1.5s
        end.children.push(Note::new(NoteKind::Air, LongAttribute::None, Tick(1440), 8, 4));
        slide.children.push(end);
        let chart = Chart { notes: vec![slide], ..Chart::default() };
        let compiled = CompiledChart::compile(&chart, false, true);
        let index = compiled.notes.iter().position(|n| n.kind == PlayNoteKind::Slide).unwrap();
        assert!(compiled.notes[index].ticks.iter().all(|t| t.time < 1.5 - 1e-6), "end tick is not judged");
        let settings = PlaySettings { skin_mode: SkinMode::Umiguri, auto_play, ..PlaySettings::default() };
        let mut engine = PlaySession::new(&compiled);
        engine.states[index].judgment = Some(Judgment::JusticeCritical);
        engine.states[index].ever_held = true;
        engine.states[index].long_state = 2;
        let (mut steps, mut guides) = (Vec::new(), Vec::new());
        for f in 0..120 {
            if !auto_play {
                engine.states[index].drop_timer = 0.0; // held throughout
            }
            let t = f64::from(f) / 60.0;
            for sound_event in engine.update(&compiled, t, FRAME, &InputState::default(), &settings, true) {
                match sound_event {
                    SoundEvent::SlideStep => steps.push(t),
                    SoundEvent::Guide => guides.push(t),
                    _ => {}
                }
            }
        }
        assert_eq!(steps.len(), 2, "auto_play={auto_play} {steps:?}");
        assert_eq!(guides.len(), 3, "auto_play={auto_play} {guides:?}");
        for (g, note) in guides.iter().zip([0.5, 1.0, 1.5]) {
            assert!((note - ANSWER_LEAD - g).abs() < FRAME / 2.0, "click one frame early: {guides:?}");
        }
    }
}

#[test]
fn seek_does_not_replay_notes_just_before_the_start() {
    let notes = [460, 480].map(|t| Note::new(NoteKind::Tap, LongAttribute::None, Tick(t), 0, 4)).to_vec();
    let compiled = CompiledChart::compile(&Chart { notes, ..Chart::default() }, false, true);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let mut engine = PlaySession::new(&compiled);
    engine.seek(&compiled, 0.5);
    let sound_events = engine.update(&compiled, 0.5, 0.0, &InputState::default(), &settings, true);
    assert_eq!(sound_events.iter().filter(|e| **e == SoundEvent::Tap).count(), 1, "only the note at the start sounds");
}

#[test]
fn slide_control_vertices_emit_no_hit_or_guide_sounds() {
    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(480), 2, 4); // 0.5s
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Control, Tick(720), 4, 4)); // 0.75s (SLC)
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Control, Tick(960), 6, 4)); // 1.0s (SLC)
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(1440), 8, 4)); // 1.5s (SLD tail)

    let chart = Chart { notes: vec![slide], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    let mut tap_times = Vec::new();
    let mut slide_step_times = Vec::new();
    let mut guide_times = Vec::new();
    for step in 0..120 {
        let t = f64::from(step) / 60.0;
        for sound_event in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
            match sound_event {
                SoundEvent::Tap => tap_times.push(t),
                SoundEvent::SlideStep => slide_step_times.push(t),
                SoundEvent::Guide => guide_times.push(t),
                _ => {}
            }
        }
    }
    assert_eq!(tap_times.len(), 1, "Tap sound must fire only once at slide head");
    assert!((tap_times[0] - 0.5).abs() < 0.03);
    assert_eq!(slide_step_times.len(), 1, "Control vertices must not fire SlideStep");
    // The tail's SE leads its judgment by two frames (`KEEP.SEOFFSET`).
    assert!((slide_step_times[0] - (1.5 - STEP_SOUND_EFFECT_LEAD)).abs() < 1.0 / 60.0 + 1e-6);
    assert_eq!(guide_times.len(), 2, "Guide must fire only at head and end, not Control vertices");
}

#[test]
fn decorative_air_crush_emits_no_guide_or_hit_sfx_and_never_activates_air_line() {
    let mut decoration = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(480), 2, 4);
    decoration.height = 16;
    decoration.crush_interval = 0; // Decorative trace (`head_judged = false`).
    let mut end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(1440), 10, 4);
    end.height = 16;
    decoration.children.push(end);

    let chart = Chart { notes: vec![decoration], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    assert_eq!(compiled.total_notes, 0, "decorative AirCrush must add 0 combo");

    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    for step in 0..120 {
        let t = f64::from(step) / 60.0;
        let events = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
        assert!(!events.contains(&SoundEvent::Guide), "decorative AirCrush must not emit Guide at t={t}");
        assert!(!events.contains(&SoundEvent::AirCrush), "decorative AirCrush must not emit AirCrush SFX at t={t}");
        assert!(!engine.air_hold_active, "decorative AirCrush must not activate air judge line at t={t}");
    }
}

#[test]
fn judged_air_crush_emits_step_sfx_and_activates_air_line_and_dcm_spans_duration() {
    use chunithm_fumen::model::{NoteSpeedChange, ObjectId};

    let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(480), 4, 4);
    crush.height = 16;
    crush.crush_interval = 240; // Steps at 480, 720, 960 (3 steps).
    let mut end = Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(960), 4, 4);
    end.height = 80;
    crush.children.push(end);

    // DCM range `[480, 960)` at `2.0x` should apply to both tick 480 and tick 720, resetting at 960.
    let mut chart = Chart { notes: vec![crush], ..Chart::default() };
    chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(480), duration: 0, speed: 2.0 });
    chart.events.note_speeds.push(NoteSpeedChange { id: ObjectId::new(), tick: Tick(960), duration: 0, speed: 1.0 });

    let compiled = CompiledChart::compile(&chart, false, true);
    assert_eq!(compiled.total_notes, 3, "head + 2 interval ticks = 3 judged steps");
    assert!((compiled.notes[0].path[0].note_speed - 2.0).abs() < 1e-6);
    assert!((compiled.notes[0].ticks[0].note_speed - 2.0).abs() < 1e-6, "mid-DCM tick must inherit 2.0x");
    assert!((compiled.notes[0].ticks[1].note_speed - 1.0).abs() < 1e-6, "post-DCM tick must reset to 1.0x");

    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    let mut guide_count = 0usize;
    let mut crush_sfx = 0usize;
    let mut saw_air_line = false;
    for step in 0..100 {
        let t = f64::from(step) / 60.0;
        for sound_event in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
            match sound_event {
                SoundEvent::Guide => guide_count += 1,
                SoundEvent::AirCrush => crush_sfx += 1,
                _ => {}
            }
        }
        if engine.air_hold_active {
            saw_air_line = true;
        }
    }
    assert_eq!(guide_count, 3, "each judged AirCrush step emits one Guide click");
    assert_eq!(crush_sfx, 3, "each judged AirCrush step emits one AirCrush hit SFX");
    assert!(saw_air_line, "judged AirCrush must activate air judge line while active");
}

#[test]
fn out_of_bounds_notes_do_not_glow_edge_lanes_or_trigger_edge_sensors() {
    let left_out_of_bounds = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), -16, 4);
    let right_out_of_bounds = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 28, 4);
    let mut out_of_bounds_hold = Note::new(NoteKind::Hold, LongAttribute::Begin, Tick(480), -8, 4);
    out_of_bounds_hold.children.push(Note::new(NoteKind::Hold, LongAttribute::End, Tick(1440), -8, 4));
    let mut chart = Chart { notes: vec![left_out_of_bounds, right_out_of_bounds, out_of_bounds_hold], ..Chart::default() };
    chart.metadata.extended_field = true;
    let compiled = CompiledChart::compile(&chart, false, true);

    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();
    let _ = engine.update(&compiled, 0.55, 1.0 / 60.0, &input, &settings, true);
    assert_eq!(engine.active_ground_long_lanes, 0, "OOB Hold must not mark lane 0 active");
    assert_eq!(engine.lane_glows[0].kind, LaneGlowKind::None, "left OOB Tap must not glow lane 0");
    assert_eq!(engine.lane_glows[15].kind, LaneGlowKind::None, "right OOB Tap must not glow lane 15");

    let mut rising = [false; 32];
    rising[0] = true;
    rising[31] = true;
    assert!(!any_rising_in_span(&rising, -16, 4));
    assert!(!any_rising_in_span(&rising, 28, 4));
}

#[test]
fn celebration_and_result_sound_effect_cues_fire_once_at_exact_thresholds_and_reset_on_seek() {
    let tap = Note::new(NoteKind::Tap, LongAttribute::None, Tick(480), 4, 4); // 0.5s at 120 BPM
    let chart = Chart { notes: vec![tap], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    let mut result_events: Vec<(f64, SoundEvent)> = Vec::new();
    for step in 0..720 {
        let t = f64::from(step) / 60.0;
        for sound_event in engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true) {
            match sound_event {
                SoundEvent::VoiceFullCombo
                | SoundEvent::VoiceAllJustice
                | SoundEvent::VoiceNewRecord
                | SoundEvent::VoiceRank(_)
                | SoundEvent::ResultFullCombo
                | SoundEvent::ResultPerfect
                | SoundEvent::ResultSuccess
                | SoundEvent::ResultFailed
                | SoundEvent::ResultBgmStart
                | SoundEvent::ResultBgmStop
                | SoundEvent::ResultScore
                | SoundEvent::ResultRankS
                | SoundEvent::ResultRankSPlus
                | SoundEvent::ResultRankSS
                | SoundEvent::ResultRankSSPlus
                | SoundEvent::ResultRankSSS
                | SoundEvent::ResultRankSSSPlus
                | SoundEvent::ResultDetail => result_events.push((t, sound_event)),
                _ => {}
            }
        }
    }

    let kinds: Vec<SoundEvent> = result_events.iter().map(|(_, e)| *e).collect();
    assert_eq!(
        kinds,
        vec![
            SoundEvent::VoiceAllJustice,
            SoundEvent::ResultSuccess,
            SoundEvent::ResultBgmStart,
            SoundEvent::ResultScore,
            SoundEvent::VoiceNewRecord,
            SoundEvent::ResultRankSSSPlus,
            SoundEvent::VoiceRank(Rank::SSSPlus),
            SoundEvent::ResultPerfect,
            SoundEvent::ResultDetail,
        ],
        "AJC autoplay must emit exact chusanApp.exe celebration voice, Result BGM, and Result cue sequence"
    );
    // Verify timestamps are strictly monotonic across Phase 1 -> Phase 2 -> Phase 3 steps.
    for w in result_events.windows(2) {
        assert!(w[1].0 >= w[0].0, "cue timestamps must be non-decreasing: {:?} vs {:?}", w[0], w[1]);
    }

    // Seeking back to 0.0 must reset `celebration_sound_effect_mask` so replaying triggers cues again.
    engine.seek(&compiled, 0.0);
    let mut saw_aj_voice_again = false;
    for step in 0..120 {
        let t = f64::from(step) / 60.0;
        if engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true).contains(&SoundEvent::VoiceAllJustice) {
            saw_aj_voice_again = true;
        }
    }
    assert!(saw_aj_voice_again, "seeking back to start must re-arm celebration voice cues");
}

#[test]
fn missed_air_slide_and_air_hold_do_not_activate_air_hold_bar_or_end_flash() {
    let mut air_slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(480), 2, 4);
    air_slide.height = 80;
    let mut slide_end = Note::new(NoteKind::AirSlide, LongAttribute::EndNoAction, Tick(1440), 10, 4);
    slide_end.height = 100;
    air_slide.children.push(slide_end);

    let mut air_hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(1920), 6, 4);
    air_hold.height = 80;
    let mut hold_end = Note::new(NoteKind::AirHold, LongAttribute::End, Tick(2880), 6, 4);
    hold_end.height = 80;
    air_hold.children.push(hold_end);

    let chart = Chart { notes: vec![air_slide, air_hold], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new_chunithm(&compiled);
    let settings = PlaySettings { skin_mode: SkinMode::Umiguri, auto_play: false, ..PlaySettings::default() };
    let input = InputState::default();

    let mut saw_released_slide = false;
    let mut saw_released_hold = false;
    for step in 0..240 {
        let t = f64::from(step) / 60.0;
        let _ = engine.update(&compiled, t, 1.0 / 60.0, &input, &settings, true);
        if engine.states[0].long_state == crate::sustain_state::RELEASED {
            saw_released_slide = true;
        }
        if engine.states[1].long_state == crate::sustain_state::RELEASED {
            saw_released_hold = true;
        }
        assert!(
            !engine.air_hold_active,
            "missed AirSlide/AirHold must never set KeyBeamManager+0xac (air_hold_active) at t={t:.3}s"
        );
        assert!(
            !engine.flashes.iter().any(|f| f.kind == crate::HitEffectKind::AirHoldEnd),
            "missed AirSlide/AirHold must not emit AirHoldEnd flash at t={t:.3}s"
        );
    }
    assert!(saw_released_slide, "unheld AirSlide must enter sustain_state::RELEASED");
    assert!(saw_released_hold, "unheld AirHold must enter sustain_state::RELEASED");
}

#[test]
fn air_hold_bar_transitions_and_autoplay_keeps_ir_bars_off() {
    let mut air_hold = Note::new(NoteKind::AirHold, LongAttribute::Begin, Tick(1920), 6, 4);
    air_hold.height = 80;
    let mut hold_end = Note::new(NoteKind::AirHold, LongAttribute::End, Tick(3840), 6, 4);
    hold_end.height = 80;
    air_hold.children.push(hold_end);

    let chart = Chart { notes: vec![air_hold], ..Chart::default() };
    let compiled = CompiledChart::compile(&chart, false, true);
    let mut engine = PlaySession::new_chunithm(&compiled);
    let settings = PlaySettings { auto_play: true, ..PlaySettings::default() };
    let input = InputState::default();

    assert!(
        (engine.air_hold_bar_elapsed - 1.0).abs() < 1e-6,
        "initial air_hold_bar_elapsed must be settled at 1.0 so the bar starts hidden"
    );

    let mut saw_rising_edge = false;
    let mut saw_active_advance = false;
    let mut saw_falling_edge = false;
    let mut prev_active = false;
    let dt = 1.0 / 60.0;

    for step in 0..360 {
        let t = f64::from(step) * dt;
        let _ = engine.update(&compiled, t, dt, &input, &settings, true);

        // `KeyBeamManager::update` (`0x00b59b98`) + `getAirHeight` (`0x00c6a5d0`): autoplay
        // reports no physical IR beam cut (`None`) and locks Keep bar height ratio to `1.0`.
        assert_eq!(engine.air_ir_height_mm, None, "autoplay must never light IR float bars at t={t:.3}s");
        assert!(
            (engine.air_hold_height_ratio - 1.0).abs() < 1e-6,
            "autoplay must lock air_hold_height_ratio to 1.0 at t={t:.3}s"
        );

        if !prev_active && engine.air_hold_active {
            saw_rising_edge = true;
            assert!(
                engine.air_hold_bar_elapsed < 1e-6,
                "rising edge of air_hold_active must reset air_hold_bar_elapsed to 0.0 for 30f fade-in"
            );
        } else if prev_active && engine.air_hold_active && engine.air_hold_bar_elapsed > 0.1 {
            saw_active_advance = true;
        } else if prev_active && !engine.air_hold_active {
            saw_falling_edge = true;
            assert!(
                engine.air_hold_bar_elapsed < 1e-6,
                "falling edge of air_hold_active must reset air_hold_bar_elapsed to 0.0 for 30f fade-out"
            );
        }
        prev_active = engine.air_hold_active;
    }

    assert!(saw_rising_edge, "autoplay AirHold must activate air_hold_active");
    assert!(saw_active_advance, "air_hold_bar_elapsed must advance while AirHold is active");
    assert!(saw_falling_edge, "ending AirHold must deactivate air_hold_active and start fade-out");

    // Seeking settles `air_hold_bar_elapsed` back to `1.0` so no ghost fade persists after scrub.
    engine.seek(&compiled, 0.0);
    assert!((engine.air_hold_bar_elapsed - 1.0).abs() < 1e-6);
    assert_eq!(engine.air_ir_height_mm, None);
    assert!((engine.air_hold_height_ratio - 1.0).abs() < 1e-6);
}
