use super::*;
use crate::installation::resolve_chunithm_roots;
use crate::{ChunithmDatabase, test_support::game_folder};

#[test]
fn a_missing_key_keeps_the_built_in_value() {
    assert_eq!(JudgeTiming::parse(b""), JudgeTiming::default());
    let timing = JudgeTiming::parse(b"[TAP.HARD]\r\nFAST_JUS = -3.5\r\nCUT = 0\r\n[AIR.LADDER]\r\nLOG = 3\r\n");
    assert_eq!(timing.tap_hard.fast.justice, -3.5);
    assert!(!timing.tap_hard.cut);
    assert_eq!(timing.tap_hard.late, JudgeTiming::default().tap_hard.late);
    assert_eq!(timing.air_window(AirInputKind::Ladder).motion, None);
}

/// The retail file repeats the built-in values except for these keys.
#[test]
fn retail_file_differs_from_the_built_in_values_only_where_known() {
    let Some(folder) = game_folder() else { return };
    let read = JudgeTiming::read(&folder.join("App/bin/JudgeTiming.ini")).expect("the install has JudgeTiming.ini");
    let mut expected = JudgeTiming::default();
    for tap in [&mut expected.tap_easy, &mut expected.tap_hard] {
        (tap.fast.justice_heaven, tap.late.justice_heaven) = (-1.0, 1.0);
    }
    for (extended, outer) in [(&mut expected.extended_tap_easy, 6.0), (&mut expected.extended_tap_hard, 5.0)] {
        extended.minimalize = false;
        (extended.fast.justice_heaven, extended.late.justice_heaven) = (-outer, outer);
    }
    expected.flick_slash.cut = false;
    expected.flick_slash.minimalize = false;
    expected.mine.offset = 0.00001;
    expected.air_hold.release.justice_heaven = 12.0;
    assert_eq!(read, expected);
}

#[test]
fn skill_variants_are_found_by_their_number() {
    let Some(folder) = game_folder() else { return };
    let roots = resolve_chunithm_roots(&folder).expect("a CHUNITHM folder");
    let database = ChunithmDatabase::load(&roots);
    assert_eq!(database.judge_timing_variants.keys().copied().collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    let strict = database.judge_timing(Some(1));
    assert_eq!((strict.tap_hard.late.attack, strict.tap_hard.late.justice, strict.tap_hard.late.justice_critical), (3.0, 2.0, 1.0));
    assert_eq!(database.judge_timing(None).tap_hard.late.attack, 5.0);
}
