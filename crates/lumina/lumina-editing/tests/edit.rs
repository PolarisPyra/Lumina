//! Edit commands against the behavior recorded in `docs/editing.md`.

// Rust guideline compliant 2026-10-09

use lumina_editing::adjust::{self, Target};
use lumina_editing::insert::{self, NewNote};
use lumina_editing::long::{self, Joint};
use lumina_editing::{History, MAX_STEPS, NotePath, Object, Selection, clipboard, events, commands, transform};
use chunithm_fumen::model::{
    Bookmark, BpmChange, CRUSH_HEAD_ONLY, Chart, Direction, LongAttribute, Note, NoteKind, ObjectId, ScrollSpeedChange, Tick,
};

fn note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32) -> Note {
    Note::new(kind, attribute, Tick(tick), x, 4)
}

/// A long note of `kind` through `points` (tick, x); the last point is the end.
fn long_note(kind: NoteKind, points: &[(i32, i32)]) -> Note {
    let (&(tick, x), rest) = points.split_first().unwrap();
    let mut head = note(kind, LongAttribute::Begin, tick, x);
    for (i, &(tick, x)) in rest.iter().enumerate() {
        let attribute = if i + 1 == rest.len() { LongAttribute::End } else { LongAttribute::Step };
        head.children.push(note(kind, attribute, tick, x));
    }
    head
}

fn roots(range: std::ops::Range<usize>) -> Selection {
    range.map(|i| Object::Note(NotePath::root(i))).collect()
}

fn chart_with(notes: Vec<Note>) -> Chart {
    let mut chart = Chart::new_default();
    chart.notes = notes;
    chart
}

#[test]
fn undo_and_redo_restore_each_state() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 0, 0), note(NoteKind::Tap, LongAttribute::None, 480, 2)]);
    let original = chart.clone();
    let mut history = History::default();
    assert!(history.record(&mut chart, |c| commands::delete(c, &roots(0..1))));
    let deleted = chart.clone();
    assert!(history.record(&mut chart, |c| c.events.bpm_changes.push(BpmChange {
        id: ObjectId::new(),
        tick: Tick(960),
        bpm: 200.0
    })));
    let added = chart.clone();

    assert!(history.undo(&mut chart));
    assert_eq!(chart, deleted);
    assert!(history.undo(&mut chart));
    assert_eq!(chart, original);
    assert!(!history.undo(&mut chart));
    assert!(history.redo(&mut chart));
    assert!(history.redo(&mut chart));
    assert_eq!(chart, added);
    assert!(!history.can_redo());
}

#[test]
fn history_keeps_the_newest_steps() {
    let mut chart = Chart::new_default();
    let mut history = History::default();
    for i in 0..=MAX_STEPS {
        history.record(&mut chart, |c| c.metadata.title = i.to_string());
    }
    while history.undo(&mut chart) {}
    assert_eq!(chart.metadata.title, "0");
}

#[test]
fn undo_keeps_bookmarks_set_after_the_step() {
    let mut chart = Chart::new_default();
    let mut history = History::default();
    let bpm = BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 150.0 };
    assert!(history.record(&mut chart, |c| c.events.bpm_changes.push(bpm)));
    let bookmark = Bookmark { id: "A".to_owned(), tick: Tick(0), name: "#1".to_owned(), color: 0xff_ffff };
    chart.events.bookmarks.push(bookmark.clone());
    history.mark_modified();
    assert!(history.undo(&mut chart));
    assert!(!chart.events.bpm_changes.contains(&bpm));
    assert_eq!(chart.events.bookmarks, std::slice::from_ref(&bookmark));
    assert!(history.is_modified());
    assert!(history.redo(&mut chart));
    assert!(chart.events.bpm_changes.contains(&bpm));
    assert_eq!(chart.events.bookmarks, [bookmark]);
}

#[test]
fn undo_keeps_reference_images_added_after_the_step() {
    let mut chart = Chart::new_default();
    let mut history = History::default();
    let bpm = BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 150.0 };
    assert!(history.record(&mut chart, |c| c.events.bpm_changes.push(bpm)));
    events::add_reference_image(&mut chart, Tick(960), "a.png".to_owned());
    assert!(history.undo(&mut chart));
    assert!(!chart.events.bpm_changes.contains(&bpm));
    assert_eq!(chart.events.reference_images.len(), 1);
    assert!(history.redo(&mut chart));
    assert_eq!(chart.events.reference_images.len(), 1);
}

#[test]
fn resizing_a_reference_image_keeps_the_other_end_until_the_minimum() {
    let mut chart = Chart::new_default();
    events::add_reference_image(&mut chart, Tick(1920), "a.png".to_owned());
    let span = |chart: &Chart| {
        let image = &chart.events.reference_images[0];
        (image.tick.0, image.parameter)
    };
    // The top end: the bottom stays.
    events::resize_reference_image(&mut chart, 0, Tick(2400), true);
    assert_eq!(span(&chart), (1920, 480));
    events::resize_reference_image(&mut chart, 0, Tick(1800), true);
    assert_eq!(span(&chart), (1920, events::MIN_IMAGE_LENGTH));
    // The bottom end: the top stays, unless the minimum pushes it up.
    events::resize_reference_image(&mut chart, 0, Tick(960), false);
    assert_eq!(span(&chart), (960, 1080));
    events::resize_reference_image(&mut chart, 0, Tick(2400), false);
    assert_eq!(span(&chart), (2400, events::MIN_IMAGE_LENGTH));
}

#[test]
fn clear_drops_the_forced_modified_mark() {
    let mut history = History::default();
    history.mark_modified();
    history.clear();
    assert!(!history.is_modified());
}

#[test]
fn modified_follows_the_saved_step() {
    let mut chart = Chart::new_default();
    let mut history = History::default();
    assert!(!history.is_modified());
    history.record(&mut chart, |c| c.metadata.title = "a".to_owned());
    history.record(&mut chart, |c| c.metadata.title = "b".to_owned());
    history.mark_saved();
    assert!(!history.is_modified());
    history.undo(&mut chart);
    assert!(history.is_modified());
    history.redo(&mut chart);
    assert!(!history.is_modified());
    // A new step after an undo replaces the saved one, which can then never come back.
    history.undo(&mut chart);
    history.record(&mut chart, |c| c.metadata.title = "c".to_owned());
    history.undo(&mut chart);
    history.record(&mut chart, |c| c.metadata.title = "b".to_owned());
    assert_eq!(chart.metadata.title, "b");
    assert!(history.is_modified());
}

#[test]
fn saving_below_the_first_step_makes_undo_to_the_bottom_unmodified() {
    let mut chart = Chart::new_default();
    let mut history = History::default();
    history.record(&mut chart, |c| c.metadata.title = "a".to_owned());
    assert!(history.is_modified());
    history.undo(&mut chart);
    assert!(!history.is_modified());
    history.mark_saved();
    history.redo(&mut chart);
    assert!(history.is_modified());
    history.clear();
    assert!(!history.is_modified());
}

#[test]
fn delete_removes_events_and_keeps_a_lone_end() {
    let mut chart = chart_with(vec![long_note(NoteKind::Hold, &[(0, 0), (480, 0)])]);
    chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 150.0 });
    let selection: Selection = [Object::Note(NotePath::root(0).child(0)), Object::Bpm(1), Object::Bpm(0)].into_iter().collect();
    commands::delete(&mut chart, &selection);
    assert_eq!(chart.notes[0].children.len(), 1, "the only point after the begin stays");
    assert_eq!(chart.events.bpm_changes, []);
}

#[test]
fn flip_vertically_swaps_begin_and_end() {
    let mut chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (480, 4), (960, 8)])]);
    // A note counts at its own tick only, so the span comes from selecting every point.
    let everything = commands::select_all(&chart, |_| true, false);
    transform::flip_vertically(&mut chart, &everything);
    let slide = &chart.notes[0];
    assert_eq!((slide.tick, slide.x, slide.long_attribute), (Tick(0), 8, LongAttribute::Begin));
    let points: Vec<_> = slide.children.iter().map(|c| (c.tick.0, c.x, c.long_attribute)).collect();
    assert_eq!(points, [(480, 4, LongAttribute::Step), (960, 0, LongAttribute::End)]);
}

#[test]
fn flip_vertically_skips_a_slide_with_an_air_on_its_end() {
    let mut slide = long_note(NoteKind::Slide, &[(0, 0), (960, 8)]);
    slide.children[0].children.push(note(NoteKind::Air, LongAttribute::None, 960, 8));
    let mut chart = chart_with(vec![slide, note(NoteKind::Tap, LongAttribute::None, 480, 0)]);
    let before = chart.notes[0].clone();
    transform::flip_vertically(&mut chart, &roots(0..2));
    assert_eq!(chart.notes[0], before);
    assert_eq!(chart.notes[1].tick, Tick(0), "the tap still flips");
}

#[test]
fn scale_truncates_like_single_precision() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 100, 0), note(NoteKind::Tap, LongAttribute::None, 101, 0)]);
    transform::scale_time(&mut chart, &roots(0..2), 0.5);
    assert_eq!(chart.notes[1].tick, Tick(100));
}

#[test]
fn merge_slides_chains_three() {
    let mut chart = chart_with(vec![
        long_note(NoteKind::Slide, &[(960, 8), (1440, 12)]),
        long_note(NoteKind::Slide, &[(0, 0), (480, 4)]),
        long_note(NoteKind::Slide, &[(480, 4), (960, 8)]),
    ]);
    long::merge_slides(&mut chart, &roots(0..3), Joint::Control);
    assert_eq!(chart.notes.len(), 1);
    let attributes: Vec<_> = chart.notes[0].children.iter().map(|c| (c.tick.0, c.long_attribute)).collect();
    assert_eq!(attributes, [(480, LongAttribute::Control), (960, LongAttribute::Control), (1440, LongAttribute::End)]);
}

#[test]
fn merge_air_crushes_needs_matching_height() {
    let crush = |from: i32, to: i32, height: i32| {
        let mut n = long_note(NoteKind::AirCrush, &[(from, 0), (to, 0)]);
        n.height = height;
        n.children[0].height = 80;
        n
    };
    let mut chart = chart_with(vec![crush(0, 480, 80), crush(480, 960, 40)]);
    long::merge_air_crushes(&mut chart, &roots(0..2));
    assert_eq!(chart.notes.len(), 2);
    chart.notes[1].height = 80;
    long::merge_air_crushes(&mut chart, &roots(0..2));
    assert_eq!(chart.notes.len(), 1);
    assert_eq!(chart.notes[0].children[0].long_attribute, LongAttribute::Control);
}

#[test]
fn split_air_crush_keeps_interval_and_color() {
    let mut crush = long_note(NoteKind::AirCrush, &[(0, 0), (480, 2), (960, 4)]);
    crush.crush_interval = 240;
    crush.variation = 3;
    let mut chart = chart_with(vec![crush]);
    long::split_air_crushes(&mut chart, Tick(480));
    let new = &chart.notes[1];
    assert_eq!((new.tick, new.x, new.crush_interval, new.variation), (Tick(480), 2, 240, 3));
    assert_eq!(chart.notes[0].children[0].long_attribute, LongAttribute::End);
    long::split_air_crushes(&mut chart, Tick(960));
    assert_eq!(chart.notes.len(), 2, "an end is never split");
}

#[test]
fn slide_becomes_air_slide_and_back() {
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 0);
    tap.children.push(note(NoteKind::Air, LongAttribute::None, 0, 0));
    let mut slide = long_note(NoteKind::Slide, &[(0, 0), (480, 4), (960, 8)]);
    slide.children[0].long_attribute = LongAttribute::CurveControl;
    let mut chart = chart_with(vec![slide, tap]);

    long::slides_to_air_slides(&mut chart, &roots(0..2));
    assert_eq!(chart.notes.len(), 1);
    let air = &chart.notes[0].children[0];
    assert_eq!(air.direction, Direction::Up);
    let air_slide = &air.children[0];
    assert_eq!(air_slide.kind, NoteKind::AirSlide);
    assert_eq!(air_slide.children[0].long_attribute, LongAttribute::Control);

    long::air_slides_to_slides(&mut chart, Tick(0));
    assert_eq!(chart.notes.len(), 2);
    assert!(chart.notes[0].children[0].children.is_empty(), "the AIR stays on the tap");
    assert_eq!(chart.notes[1].kind, NoteKind::Slide);
}

#[test]
fn copy_then_paste_round_trips_notes_and_events() {
    let mut chart =
        chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 960, 2), long_note(NoteKind::Hold, &[(1440, 0), (1920, 0)])]);
    chart.events.scroll_speeds.push(ScrollSpeedChange { id: ObjectId::new(), timeline: 0, tick: Tick(960), speed: 2.0 });
    let mut selection = roots(0..2);
    selection.insert(Object::ScrollSpeed(chart.events.scroll_speeds.len() - 1));
    let text = clipboard::copy(&chart, &selection, Some(Tick(1920))).unwrap();

    let mut target = Chart::new_default();
    commands::paste(&mut target, clipboard::parse(&text).unwrap(), Tick(0), 3, false);
    assert_eq!(target.notes[0].tick, Tick(0));
    assert_eq!(target.notes[1].children[0].tick, Tick(960));
    let pasted = ScrollSpeedChange { id: ObjectId::new(), timeline: 3, tick: Tick(0), speed: 2.0 };
    assert_eq!(target.events.scroll_speeds, [Chart::new_default().events.scroll_speeds[0], pasted]);
}

#[test]
fn copy_keeps_the_gap_from_a_cursor_below_the_selection() {
    let chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 960, 2)]);
    let mut target = Chart::new_default();
    let text = clipboard::copy(&chart, &roots(0..1), Some(Tick(480))).unwrap();
    commands::paste(&mut target, clipboard::parse(&text).unwrap(), Tick(1920), 0, false);
    assert_eq!(target.notes[0].tick, Tick(2400));
}

#[test]
fn paste_leaves_the_selection_on_the_same_events() {
    let mut chart = Chart::new_default();
    chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(1920), bpm: 150.0 });
    let mut selection: Selection = [Object::Bpm(1), Object::Bpm(0)].into_iter().collect();
    let mut clip = Chart::default();
    clip.events.bpm_changes = vec![
        BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 90.0 },
        BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 100.0 },
    ];
    let inserted = commands::paste(&mut chart, clip, Tick(480), 0, false);
    assert_eq!(inserted, [Object::Bpm(1), Object::Bpm(2)]);
    selection.shift_for_inserted(&inserted);
    let ticks: Vec<_> = selection
        .iter()
        .map(|o| match o {
            Object::Bpm(i) => chart.events.bpm_changes[*i].tick.0,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(ticks, [1920, 0]);
}

#[test]
fn paste_replaces_a_bpm_at_the_same_tick_and_clamps_new_ones() {
    let mut target = Chart::new_default();
    let mut clip = Chart::default();
    clip.events.bpm_changes = vec![
        BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 0.5 },
        BpmChange { id: ObjectId::new(), tick: Tick(480), bpm: 0.5 },
    ];
    commands::paste(&mut target, clip, Tick(0), 0, false);
    let bpms: Vec<_> = target.events.bpm_changes.iter().map(|b| (b.tick.0, b.bpm)).collect();
    assert_eq!(bpms, [(0, 0.5), (480, 1.0)]);
}

#[test]
fn select_all_honors_the_note_filter() {
    let mut hold = long_note(NoteKind::Hold, &[(0, 0), (480, 0)]);
    hold.children[0].children.push(note(NoteKind::Air, LongAttribute::None, 480, 0));
    let chart = chart_with(vec![hold, note(NoteKind::Tap, LongAttribute::None, 0, 0)]);
    let selection = commands::select_all(&chart, |k| k != NoteKind::Air, true);
    assert_eq!(selection.notes().collect::<Vec<_>>(), [&NotePath::root(1)]);
    assert!(selection.contains(&Object::Bpm(0)));
    assert!(selection.contains(&Object::TimeSignature(0)));
}

fn region(lanes: (i32, i32), ticks: (i32, i32)) -> commands::Region {
    commands::Region { lanes, ticks: (Tick(ticks.0), Tick(ticks.1)) }
}

#[test]
fn region_selects_a_long_note_only_when_all_of_it_is_inside() {
    let chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (480, 8), (960, 4)])]);
    let all = commands::select_region(&chart, |_| true, region((0, 12), (0, 960)), false);
    assert_eq!(
        all,
        [NotePath::root(0), NotePath::root(0).child(0), NotePath::root(0).child(1)].map(Object::Note).into_iter().collect()
    );
    // The step at lanes 8..12 sticks out of lanes 0..11, the end out of ticks 0..959.
    assert!(commands::select_region(&chart, |_| true, region((0, 11), (0, 960)), false).is_empty());
    assert!(commands::select_region(&chart, |_| true, region((0, 12), (0, 959)), false).is_empty());
    assert!(commands::select_region(&chart, |kind| kind != NoteKind::Slide, region((0, 12), (0, 960)), false).is_empty());
}

#[test]
fn region_with_shift_selects_each_note_inside() {
    let mut click = note(NoteKind::Click, LongAttribute::None, 240, 0);
    click.width = 1;
    let chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (480, 8), (960, 4)]), click]);
    let step = Object::Note(NotePath::root(0).child(0));
    let picked = commands::select_region(&chart, |_| true, region((8, 12), (240, 480)), true);
    assert_eq!(picked, std::iter::once(step.clone()).collect());
    // A CLICK is selected only by a region over all 16 lanes.
    let wide = commands::select_region(&chart, |_| true, region((0, 16), (240, 480)), true);
    assert_eq!(wide, [step, Object::Note(NotePath::root(1))].into_iter().collect());
}

#[test]
fn region_bounds_of_an_air_crush_follow_its_interpolated_steps() {
    // The step halfway between lanes 0..4 and 8..12 covers lanes 4..8.
    let mut crush = long_note(NoteKind::AirCrush, &[(0, 0), (240, 0), (480, 8)]);
    crush.children[0].width = 16;
    let chart = chart_with(vec![crush]);
    assert_eq!(commands::select_region(&chart, |_| true, region((0, 12), (0, 480)), false).iter().count(), 3);
    assert!(commands::select_region(&chart, |_| true, region((1, 12), (0, 480)), false).is_empty());
}

#[test]
fn moving_a_slide_step_past_its_neighbor_reorders_the_slide() {
    let slide = long_note(NoteKind::Slide, &[(0, 0), (240, 2), (480, 4), (960, 6)]);
    let mut chart = chart_with(vec![slide]);
    let first_step = Object::Note(NotePath::root(0).child(0));
    let selection: Selection = [first_step].into_iter().collect();

    let moved = commands::move_selection(&mut chart, &selection, 1, 480).unwrap();

    let ticks: Vec<i32> = chart.notes[0].children.iter().map(|c| c.tick.0).collect();
    assert_eq!(ticks, [480, 720, 960]);
    assert_eq!(chart.notes[0].children[1].x, 3);
    assert!(moved.contains(&Object::Note(NotePath::root(0).child(1))));
}

#[test]
fn a_move_that_breaks_a_slide_changes_nothing() {
    let slide = long_note(NoteKind::Slide, &[(0, 0), (240, 2), (480, 4), (960, 6)]);
    let mut chart = chart_with(vec![slide]);
    let original = chart.clone();
    let step = |i| -> Selection { [Object::Note(NotePath::root(0).child(i))].into_iter().collect() };

    // Onto the other step, onto the end, and before the begin.
    assert_eq!(commands::move_selection(&mut chart, &step(0), 0, 240), None);
    assert_eq!(commands::move_selection(&mut chart, &step(1), 0, 480), None);
    assert_eq!(commands::move_selection(&mut chart, &step(0), 0, -240), None);
    assert_eq!(chart, original);
}

#[test]
fn notes_on_a_moved_hold_follow_it_sideways() {
    let mut hold = long_note(NoteKind::Hold, &[(0, 0), (480, 0)]);
    hold.children[0].children.push(note(NoteKind::Air, LongAttribute::None, 480, 0));
    let mut chart = chart_with(vec![hold, note(NoteKind::Tap, LongAttribute::None, 0, 8)]);

    // The end cannot leave its AIR behind in time.
    let end = NotePath::root(0).child(0);
    let alone: Selection = [Object::Note(end.clone())].into_iter().collect();
    assert_eq!(commands::move_selection(&mut chart, &alone, 3, 240), None);

    // Together they move in time. Only the end returns to the lane of the begin; Margrete
    // ties the AIR to that lane only when the begin moves too.
    let both: Selection = [Object::Note(end.clone()), Object::Note(end.child(0))].into_iter().collect();
    assert_eq!(commands::move_selection(&mut chart, &both, 3, 240), Some(both));
    let moved = &chart.notes[0].children[0];
    assert_eq!((moved.x, moved.tick, moved.children[0].x, moved.children[0].tick), (0, Tick(720), 3, Tick(720)));

    // The begin takes the end and the AIR along sideways.
    commands::move_selection(&mut chart, &roots(0..1), 5, 0).unwrap();
    let end = &chart.notes[0].children[0];
    assert_eq!((chart.notes[0].x, end.x, end.children[0].x), (5, 5, 5));
    assert_eq!(chart.notes[1].x, 8);
}

#[test]
fn moved_events_keep_tick_order_and_stay_selected() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 0, 0)]);
    chart.events.bpm_changes = vec![
        BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 120.0 },
        BpmChange { id: ObjectId::new(), tick: Tick(480), bpm: 150.0 },
    ];
    let selection: Selection = [Object::Bpm(0), Object::TimeSignature(0)].into_iter().collect();

    let moved = commands::move_selection(&mut chart, &selection, 4, 960).unwrap();

    let bpms: Vec<(i32, f64)> = chart.events.bpm_changes.iter().map(|e| (e.tick.0, e.bpm)).collect();
    assert_eq!(bpms, [(480, 150.0), (960, 120.0)]);
    assert_eq!(moved, [Object::Bpm(1), Object::TimeSignature(0)].into_iter().collect());
    assert_eq!(chart.notes[0].x, 0);
}

fn new_note(kind: NoteKind, attribute: LongAttribute, tick: i32, x: i32) -> NewNote {
    NewNote {
        kind,
        long_attribute: attribute,
        direction: Direction::None,
        x,
        width: 4,
        tick: Tick(tick),
        timeline: 0,
        length: 240,
        crush_interval: 0,
        height: insert::DEFAULT_HEIGHT,
    }
}

#[test]
fn an_air_sits_on_its_ground_note_and_only_one_fits() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 480, 6), long_note(NoteKind::Hold, &[(0, 0), (480, 0)])]);
    let air = NewNote { direction: Direction::Up, timeline: 3, ..new_note(NoteKind::Air, LongAttribute::None, 0, 0) };
    let tap = NotePath::root(0);

    assert_eq!(insert::insert(&mut chart, &air, Some(&tap)), Some(tap.child(0)));
    let placed = &chart.notes[0].children[0];
    assert_eq!((placed.x, placed.tick, placed.timeline, placed.direction), (6, Tick(480), 0, Direction::Up));

    let before = chart.clone();
    assert_eq!(insert::insert(&mut chart, &air, Some(&tap)), None, "a second AIR");
    assert_eq!(insert::insert(&mut chart, &air, Some(&NotePath::root(1))), None, "an AIR on a HOLD begin");
    assert_eq!(chart, before);
    assert!(insert::insert(&mut chart, &air, Some(&NotePath::root(1).child(0))).is_some(), "an AIR on a HOLD end");
    // Standalone AIR (`NONE`-parent floating AIR gimmick) can be created with `parent == None`.
    assert_eq!(insert::insert(&mut chart, &air, None), Some(NotePath::root(2)), "standalone AIR");
    assert_eq!(chart.notes[2].kind, NoteKind::Air);
    assert_eq!(chart.notes[2].timeline, 3);
}

#[test]
fn an_air_hold_begins_on_its_air_and_brings_an_end() {
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 480, 6);
    tap.children.push(note(NoteKind::Air, LongAttribute::None, 480, 6));
    let mut chart = chart_with(vec![tap]);
    let air = NotePath::root(0).child(0);
    let begin = new_note(NoteKind::AirHold, LongAttribute::Begin, 960, 0);

    let end = insert::insert(&mut chart, &begin, Some(&air));
    assert_eq!(end, Some(air.child(0).child(0)));
    let placed = &chart.notes[0].children[0].children[0];
    assert_eq!((placed.x, placed.tick, placed.long_attribute), (6, Tick(480), LongAttribute::Begin));
    assert_eq!((placed.children[0].tick, placed.children[0].long_attribute), (Tick(720), LongAttribute::End));
    assert_eq!(insert::insert(&mut chart, &begin, Some(&air)), None, "a second AIR-HOLD on one AIR");
}

#[test]
fn a_slide_step_must_lie_inside_its_slide_on_a_free_tick() {
    let mut chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (480, 4), (960, 8)])]);
    let slide = NotePath::root(0);
    let step = |tick| new_note(NoteKind::Slide, LongAttribute::Step, tick, 2);

    for tick in [0, 480, 960, 1200] {
        assert_eq!(insert::insert(&mut chart, &step(tick), Some(&slide)), None, "tick {tick}");
    }
    assert_eq!(insert::insert(&mut chart, &step(720), None), None);
    assert_eq!(insert::insert(&mut chart, &step(720), Some(&slide)), Some(slide.child(1)));
    let ticks: Vec<i32> = chart.notes[0].children.iter().map(|child| child.tick.0).collect();
    assert_eq!(ticks, [480, 720, 960]);
}

#[test]
fn moved_slide_step_stays_inside_and_keeps_points_in_time_order() {
    let mut chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (240, 2), (480, 4), (960, 6)])]);
    let slide = NotePath::root(0);
    let to = |tick| Target { tick: Some(tick), ..Target::default() };
    // Past the next step: the two trade places.
    assert_eq!(adjust::move_note(&mut chart, &slide.child(0), to(720), true), Some(slide.child(1)));
    let ticks = |chart: &Chart| chart.notes[0].children.iter().map(|point| point.tick.0).collect::<Vec<_>>();
    assert_eq!(ticks(&chart), [480, 720, 960]);
    assert_eq!(chart.notes[0].children[1].x, 2);
    // Not onto another point, the begin or the end.
    for tick in [480, 0, 960, 1200] {
        assert_eq!(adjust::move_note(&mut chart, &slide.child(1), to(tick), true), Some(slide.child(1)));
        assert_eq!(ticks(&chart), [480, 720, 960]);
    }
    // The end stays after the point before it.
    assert_eq!(adjust::move_note(&mut chart, &slide.child(2), to(720), true), Some(slide.child(2)));
    assert_eq!(ticks(&chart), [480, 720, 960]);
    adjust::move_note(&mut chart, &slide.child(2), to(840), true);
    assert_eq!(ticks(&chart), [480, 720, 840]);
}

#[test]
fn move_drops_the_parts_that_do_not_fit() {
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 480, 10);
    tap.children.push(note(NoteKind::Air, LongAttribute::None, 480, 10));
    let mut chart = chart_with(vec![tap]);
    let tap = NotePath::root(0);
    // Too far right: the note still moves in time, and its AIR with it.
    adjust::move_note(&mut chart, &tap, Target { x: Some(13), tick: Some(960), ..Target::default() }, true);
    assert_eq!((chart.notes[0].x, chart.notes[0].tick.0), (10, 960));
    assert_eq!((chart.notes[0].children[0].x, chart.notes[0].children[0].tick.0), (10, 960));
    // Resizing from the left edge moves the lanes and the width together.
    adjust::move_note(&mut chart, &tap, Target { x: Some(8), width: Some(6), ..Target::default() }, true);
    assert_eq!((chart.notes[0].x, chart.notes[0].width), (8, 6));
    assert_eq!((chart.notes[0].children[0].x, chart.notes[0].children[0].width), (8, 6));
    adjust::move_note(&mut chart, &tap, Target { width: Some(9), height: Some(200), ..Target::default() }, true);
    assert_eq!((chart.notes[0].width, chart.notes[0].height), (6, 0));
    // An AIR has no position of its own.
    assert_eq!(adjust::move_note(&mut chart, &tap.child(0), Target { tick: Some(0), ..Target::default() }, true), None);
}

#[test]
fn unlinked_begin_moves_alone_and_stays_before_its_points() {
    let mut chart = chart_with(vec![long_note(NoteKind::Slide, &[(0, 0), (480, 4), (960, 6)])]);
    let slide = NotePath::root(0);
    adjust::move_note(&mut chart, &slide, Target { x: Some(2), tick: Some(240), ..Target::default() }, false);
    assert_eq!((chart.notes[0].x, chart.notes[0].tick.0), (2, 240));
    assert_eq!((chart.notes[0].children[0].x, chart.notes[0].children[0].tick.0), (4, 480));
    adjust::move_note(&mut chart, &slide, Target { x: Some(3), tick: Some(480), ..Target::default() }, false);
    assert_eq!((chart.notes[0].x, chart.notes[0].tick.0), (3, 240));
}

#[test]
fn linked_slide_move_and_resize_keep_all_children_inside_field() {
    // Begin at x=6 (w=2), step at x=2 (w=4), end at x=0 (w=4).
    let mut slide = Note::new(NoteKind::Slide, LongAttribute::Begin, Tick(0), 6, 2);
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::Step, Tick(480), 2, 4));
    slide.children.push(Note::new(NoteKind::Slide, LongAttribute::End, Tick(960), 0, 4));
    let mut chart = chart_with(vec![slide]);
    let root = NotePath::root(0);

    // Moving begin left by 2 would push the end to x=-2: lateral shift is dropped, tick still moves.
    adjust::move_note(&mut chart, &root, Target { x: Some(4), tick: Some(240), ..Target::default() }, true);
    assert_eq!((chart.notes[0].x, chart.notes[0].tick.0), (6, 240));
    assert_eq!((chart.notes[0].children[0].x, chart.notes[0].children[0].tick.0), (2, 720));
    assert_eq!((chart.notes[0].children[1].x, chart.notes[0].children[1].tick.0), (0, 1200));

    // Moving begin right by 8 fits all points (begin=14..16, step=10..14, end=8..12).
    adjust::move_note(&mut chart, &root, Target { x: Some(14), ..Target::default() }, true);
    assert_eq!(chart.notes[0].x, 14);
    assert_eq!(chart.notes[0].children[0].x, 10);
    assert_eq!(chart.notes[0].children[1].x, 8);

    // Resizing begin narrower by 4 would shrink step/end below width 1: rejected.
    chart.notes[0].width = 6;
    chart.notes[0].x = 8;
    chart.notes[0].children[0].width = 2;
    adjust::move_note(&mut chart, &root, Target { width: Some(4), ..Target::default() }, true);
    assert_eq!(chart.notes[0].width, 6);
    assert_eq!(chart.notes[0].children[0].width, 2);
}

#[test]
fn commit_records_a_drag_as_one_step() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 0, 0)]);
    let before = chart.clone();
    let mut history = History::default();
    assert!(!history.commit(&before, &chart));
    for tick in [240, 480] {
        adjust::move_note(&mut chart, &NotePath::root(0), Target { tick: Some(tick), ..Target::default() }, true);
    }
    assert!(history.commit(&before, &chart));
    assert!(history.undo(&mut chart));
    assert_eq!(chart, before);
    assert!(!history.can_undo());
}

#[test]
fn a_double_click_switches_a_point_to_its_other_form() {
    let mut slide = Note::new(NoteKind::AirSlide, LongAttribute::Begin, Tick(0), 0, 4);
    slide.children.push(Note::new(NoteKind::AirSlide, LongAttribute::Step, Tick(240), 0, 4));
    slide.children.push(Note::new(NoteKind::AirSlide, LongAttribute::CurveControl, Tick(360), 0, 4));
    slide.children.push(Note::new(NoteKind::AirSlide, LongAttribute::End, Tick(480), 0, 4));
    let mut crush = Note::new(NoteKind::AirCrush, LongAttribute::Begin, Tick(0), 0, 4);
    crush.crush_interval = 120;
    crush.children.push(Note::new(NoteKind::AirCrush, LongAttribute::Control, Tick(240), 0, 4));
    crush.children.push(Note::new(NoteKind::AirCrush, LongAttribute::End, Tick(480), 0, 4));
    let mut chart = Chart::new_default();
    chart.notes.extend([slide, crush, Note::new(NoteKind::Tap, LongAttribute::None, Tick(0), 0, 4)]);
    let (slide, crush) = (NotePath::root(0), NotePath::root(1));

    // A begin, a curve control point and a plain note have no other form.
    assert!(!commands::switch(&mut chart, &slide, 240));
    assert!(!commands::switch(&mut chart, &slide.child(1), 240));
    assert!(!commands::switch(&mut chart, &crush.child(0), 240));
    assert!(!commands::switch(&mut chart, &NotePath::root(2), 240));

    assert!(commands::switch(&mut chart, &slide.child(0), 240));
    assert!(commands::switch(&mut chart, &slide.child(2), 240));
    let attributes: Vec<_> = chart.notes[0].children.iter().map(|point| point.long_attribute).collect();
    assert_eq!(attributes, [LongAttribute::Control, LongAttribute::CurveControl, LongAttribute::EndNoAction]);
    assert!(commands::switch(&mut chart, &slide.child(0), 240));
    assert!(commands::switch(&mut chart, &slide.child(2), 240));
    let attributes: Vec<_> = chart.notes[0].children.iter().map(|point| point.long_attribute).collect();
    assert_eq!(attributes, [LongAttribute::Step, LongAttribute::CurveControl, LongAttribute::End]);

    // The begin switches the judgments off and on, the end between the head and every snap.
    let mut intervals = Vec::new();
    for point in [crush.clone(), crush.clone(), crush.child(1), crush.child(1), crush.child(1)] {
        assert!(commands::switch(&mut chart, &point, 240));
        intervals.push(chart.notes[1].crush_interval);
    }
    assert_eq!(intervals, [0, 240, CRUSH_HEAD_ONLY, 240, CRUSH_HEAD_ONLY]);
}

#[test]
fn the_eraser_takes_an_air_slide_with_its_only_end() {
    let slide = |points: &[(i32, i32)]| {
        let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 0);
        let mut air = note(NoteKind::Air, LongAttribute::None, 0, 0);
        air.children.push(long_note(NoteKind::AirSlide, points));
        tap.children.push(air);
        tap
    };
    let mut chart = chart_with(vec![slide(&[(0, 0), (240, 2), (480, 4)]), long_note(NoteKind::Slide, &[(0, 8), (480, 8)])]);
    let begin = NotePath::root(0).child(0).child(0);

    // With a step left the end goes and the step becomes the end.
    commands::erase(&mut chart, &begin.child(1));
    let points: Vec<_> = begin.get(&chart.notes).unwrap().children.iter().map(|p| (p.long_attribute, p.tick.0)).collect();
    assert_eq!(points, [(LongAttribute::End, 240)]);
    // The last end takes the AIR-SLIDE with it and leaves the AIR.
    commands::erase(&mut chart, &begin.child(0));
    assert_eq!(chart.notes[0].children[0].children.len(), 0);
    // The only end of a SLIDE stays, and a begin goes with everything below it.
    commands::erase(&mut chart, &NotePath::root(1).child(0));
    assert_eq!(chart.notes[1].children.len(), 1);
    commands::erase(&mut chart, &NotePath::root(1));
    assert_eq!(chart.notes.len(), 1);
}

#[test]
fn slide_points_become_begin_controls_and_end() {
    use insert::SlidePoint;
    let mut chart = Chart::new_default();
    let point = |x, offset| SlidePoint { x, width: 4, offset };
    assert_eq!(insert::insert_slide_points(&mut chart, &[point(0, 0)], Tick(960), 2), None);
    assert_eq!(chart.notes.len(), 0);

    let path = insert::insert_slide_points(&mut chart, &[point(1, 0), point(2, 30), point(0, 60)], Tick(960), 2);
    assert_eq!(path, Some(NotePath::root(0)));
    let begin = &chart.notes[0];
    assert_eq!(
        (begin.kind, begin.long_attribute, begin.tick, begin.x, begin.timeline),
        (NoteKind::Slide, LongAttribute::Begin, Tick(960), 1, 2)
    );
    let children: Vec<_> = begin.children.iter().map(|n| (n.long_attribute, n.tick, n.x, n.height, n.timeline)).collect();
    assert_eq!(
        children,
        [(LongAttribute::Control, Tick(990), 2, insert::DEFAULT_HEIGHT, 2), (LongAttribute::End, Tick(1020), 0, insert::DEFAULT_HEIGHT, 2)]
    );
}

#[test]
fn scaling_stretches_the_selection_about_its_anchor() {
    let hold = long_note(NoteKind::Hold, &[(480, 0), (960, 0)]);
    let mut chart = chart_with(vec![hold, note(NoteKind::Tap, LongAttribute::None, 720, 4)]);
    let mut selection = roots(0..2);
    selection.insert(Object::Note(NotePath::root(0).child(0)));

    // The top handle holds the first tick; dragged to 1440 it doubles the selection.
    let kept = commands::scale_selection(&mut chart, &selection, 480, 2.0);

    assert_eq!(kept, selection);
    assert_eq!((chart.notes[0].tick, chart.notes[0].children[0].tick, chart.notes[1].tick), (Tick(480), Tick(1440), Tick(960)));
    // Truncation toward zero on either side of the anchor.
    assert_eq!(commands::scale_tick(481, 480, 0.5), 480);
    assert_eq!(commands::scale_tick(479, 480, 0.5), 480);
}

#[test]
fn scaling_keeps_attached_notes_after_their_root() {
    let mut tap = note(NoteKind::Tap, LongAttribute::None, 0, 0);
    let mut air = note(NoteKind::Air, LongAttribute::None, 0, 0);
    let mut air_hold = long_note(NoteKind::AirHold, &[(0, 0), (240, 0)]);
    air_hold.children[0].tick = Tick(240);
    air.children.push(air_hold);
    tap.children.push(air);
    let mut chart = chart_with(vec![tap]);

    // Only the TAP is scaled about the bottom handle's anchor; its notes are pushed up.
    commands::scale_selection(&mut chart, &roots(0..1), 960, 0.5);

    let tap = &chart.notes[0];
    let air = &tap.children[0];
    assert_eq!(tap.tick, Tick(480));
    assert_eq!((air.tick, air.children[0].tick, air.children[0].children[0].tick), (Tick(480), Tick(480), Tick(481)));
}

#[test]
fn a_scaled_event_replaces_the_one_it_lands_on() {
    let mut chart = chart_with(Vec::new());
    chart.events.bpm_changes = vec![
        BpmChange { id: ObjectId::new(), tick: Tick(0), bpm: 120.0 },
        BpmChange { id: ObjectId::new(), tick: Tick(480), bpm: 150.0 },
        BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 180.0 },
    ];
    let til = |timeline, tick| ScrollSpeedChange { id: ObjectId::new(), timeline, tick: Tick(tick), speed: 1.0 };
    chart.events.scroll_speeds = vec![til(0, 480), til(1, 960), til(0, 960)];
    let selection: Selection = [Object::Bpm(2), Object::ScrollSpeed(2), Object::TimeSignature(0)].into_iter().collect();

    let kept = commands::scale_selection(&mut chart, &selection, 0, 0.5);

    let bpm: Vec<(Tick, f64)> = chart.events.bpm_changes.iter().map(|e| (e.tick, e.bpm)).collect();
    assert_eq!(bpm, [(Tick(0), 120.0), (Tick(480), 180.0)]);
    // Only the change of the same timeline is replaced.
    let til: Vec<(i32, Tick)> = chart.events.scroll_speeds.iter().map(|e| (e.timeline, e.tick)).collect();
    assert_eq!(til, [(0, Tick(480)), (1, Tick(960))]);
    let expected: Selection = [Object::Bpm(1), Object::ScrollSpeed(0), Object::TimeSignature(0)].into_iter().collect();
    assert_eq!(kept, expected);
}

#[test]
fn a_selection_follows_its_objects_through_edits() {
    let mut chart = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 0, 0), note(NoteKind::Tap, LongAttribute::None, 480, 2)]);
    chart.events.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 200.0 });
    let mut other: Selection = [Object::Note(NotePath::root(1)), Object::Bpm(1)].into_iter().collect();
    let mut history = History::default();

    // Another view inserts a BPM change before the selected one and deletes the first note:
    // the selection follows the second note and the BPM change to their new places.
    let before = chart.clone();
    assert!(history.record(&mut chart, |c| {
        events::set_bpm(c, Tick(480), 150.0);
        commands::delete(c, &roots(0..1));
    }));
    other.follow(&before, &chart);
    assert_eq!(other.iter().cloned().collect::<Vec<_>>(), [Object::Note(NotePath::root(0)), Object::Bpm(2)]);
    assert_eq!(other.detached().count(), 0);

    // Deleting a selected note leaves it detached, as it was; undo selects it again.
    let before = chart.clone();
    assert!(history.record(&mut chart, |c| commands::delete(c, &roots(0..1))));
    other.follow(&before, &chart);
    assert_eq!(other.iter().cloned().collect::<Vec<_>>(), [Object::Bpm(2)]);
    let detached: Vec<_> = other.detached().cloned().collect();
    assert!(matches!(&detached[..], [lumina_editing::Detached::Note(n)] if n.tick == Tick(480) && n.x == 2));

    let before = chart.clone();
    assert!(history.undo(&mut chart));
    other.follow(&before, &chart);
    assert!(other.contains(&Object::Note(NotePath::root(0))));
    assert_eq!(other.detached().count(), 0);
}

#[test]
fn pasting_makes_new_objects() {
    let mut source = chart_with(vec![note(NoteKind::Tap, LongAttribute::None, 0, 0)]);
    source.notes[0].children.push(note(NoteKind::Air, LongAttribute::None, 0, 0));
    let text = umiguri_charting::mgcf::write(&source);
    let mut chart = Chart::new_default();
    for cursor in [0, 480] {
        let clip = clipboard::parse(&text).unwrap();
        commands::paste(&mut chart, clip, Tick(cursor), 0, false);
    }
    let mut ids = Vec::new();
    for root in &chart.notes {
        root.walk(&mut |n| ids.push(n.id));
    }
    let unique: std::collections::HashSet<_> = ids.iter().collect();
    assert_eq!((ids.len(), unique.len()), (4, 4));
}
