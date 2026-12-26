//! Setting chart events: the Insert menu's event commands and Paste use these.
//!
//! See `docs/editing.md` for the behavior each one reproduces. Margrete appends a new event to
//! the end of its list and sorts the lists only when a chart is loaded; these functions insert it
//! in order instead, as the time computations of the model need sorted lists.

// Rust guideline compliant 2026-10-09

use std::mem;

use chunithm_fumen::model::{
    Bookmark, BpmChange, Chart, DEFAULT_BPM, Events, NoteSpeedChange, ObjectId, ReferenceImage, ScrollSpeedChange, Tick,
    TimeSignature,
};

use crate::selection::Object;

/// Lowest BPM a new BPM change gets (`DAT_140398678`).
pub const MIN_NEW_BPM: f64 = 1.0;
/// Speed the speed dialogs show where no change comes before the cursor (`FUN_1400df9f0`).
pub const DEFAULT_SPEED: f64 = 1.0;

/// The BPM of the last change at or before `tick`, or [`DEFAULT_BPM`].
///
/// This is what Insert > BPM Change Event fills its dialog with (`FUN_1400df9f0`).
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{BpmChange, Events, ObjectId, Tick};
///
/// let mut list = Events::default();
/// list.bpm_changes.push(BpmChange { id: ObjectId::new(), tick: Tick(960), bpm: 150.0 });
/// assert_eq!(events::bpm_at(&list, Tick(959)), 120.0);
/// assert_eq!(events::bpm_at(&list, Tick(960)), 150.0);
/// ```
#[must_use]
pub fn bpm_at(events: &Events, tick: Tick) -> f64 {
    events.bpm_changes.iter().take_while(|change| change.tick <= tick).last().map_or(DEFAULT_BPM, |change| change.bpm)
}

/// The speed of the last scroll-speed change on `timeline` at or before `tick`, or
/// [`DEFAULT_SPEED`] (`FUN_1400df9f0`).
///
/// Changes of other timelines are skipped; the walk stops at the first change of `timeline`
/// after `tick`.
#[must_use]
pub fn scroll_speed_at(events: &Events, tick: Tick, timeline: i32) -> f64 {
    events
        .scroll_speeds
        .iter()
        .filter(|change| change.timeline == timeline)
        .take_while(|change| change.tick <= tick)
        .last()
        .map_or(DEFAULT_SPEED, |change| change.speed)
}

/// The speed of the last note-speed change at or before `tick`, or [`DEFAULT_SPEED`]
/// (`FUN_1400df9f0`).
#[must_use]
pub fn note_speed_at(events: &Events, tick: Tick) -> f64 {
    events.note_speeds.iter().take_while(|change| change.tick <= tick).last().map_or(DEFAULT_SPEED, |change| change.speed)
}

/// The `(speed, duration)` of the note-speed event at `tick`, or `(note_speed_at(events, tick), 0)`
/// when no event sits directly at `tick`.
#[must_use]
pub fn note_speed_event_at(events: &Events, tick: Tick) -> (f64, i32) {
    match events.note_speeds.iter().find(|change| change.tick == tick) {
        Some(change) => (change.speed, change.duration),
        None => (note_speed_at(events, tick), 0),
    }
}

/// Sets the BPM at `tick` (`FUN_1400c7d40`).
///
/// A change already at `tick` takes `bpm` as it is; otherwise a new change is added with `bpm`
/// raised to at least [`MIN_NEW_BPM`].
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::set_bpm(&mut chart, Tick(480), 0.5);
/// assert_eq!(events::bpm_at(&chart.events, Tick(480)), 1.0);
/// events::set_bpm(&mut chart, Tick(480), 0.5);
/// assert_eq!(events::bpm_at(&chart.events, Tick(480)), 0.5);
/// ```
pub fn set_bpm(chart: &mut Chart, tick: Tick, bpm: f64) {
    put_bpm(chart, tick, bpm);
}

/// [`set_bpm`], returning where a new change went.
pub(crate) fn put_bpm(chart: &mut Chart, tick: Tick, bpm: f64) -> Option<usize> {
    let list = &mut chart.events.bpm_changes;
    match list.iter_mut().find(|change| change.tick == tick) {
        Some(change) => {
            change.bpm = bpm;
            None
        }
        None => Some(insert_by(list, BpmChange { id: ObjectId::new(), tick, bpm: bpm.max(MIN_NEW_BPM) }, |change| change.tick)),
    }
}

/// Sets the scroll speed of `timeline` at `tick` (`FUN_1400c8780`): a change already there takes
/// `speed`, else a new one is added.
pub fn set_scroll_speed(chart: &mut Chart, tick: Tick, timeline: i32, speed: f64) {
    put_scroll_speed(chart, tick, timeline, speed);
}

/// [`set_scroll_speed`], returning where a new change went.
pub(crate) fn put_scroll_speed(chart: &mut Chart, tick: Tick, timeline: i32, speed: f64) -> Option<usize> {
    let list = &mut chart.events.scroll_speeds;
    match list.iter_mut().find(|change| change.tick == tick && change.timeline == timeline) {
        Some(change) => {
            change.speed = speed;
            None
        }
        None => Some(insert_by(list, ScrollSpeedChange { id: ObjectId::new(), timeline, tick, speed }, |change| change.tick)),
    }
}

/// Sets the note speed at `tick` (`FUN_1400c8b40`): a change already there takes `speed`, else a
/// new one is added.
pub fn set_note_speed(chart: &mut Chart, tick: Tick, speed: f64) {
    put_note_speed(chart, tick, speed);
}

/// Sets the note speed and interval duration (ticks; `0` = step change, `> 0` = CHUNITHM `.c2s`
/// `DCM` interval) at `tick`.
pub fn set_note_speed_with_duration(chart: &mut Chart, tick: Tick, duration: i32, speed: f64) {
    let duration = duration.max(0);
    let list = &mut chart.events.note_speeds;
    match list.iter_mut().find(|change| change.tick == tick) {
        Some(change) => {
            change.speed = speed;
            change.duration = duration;
        }
        None => {
            insert_by(list, NoteSpeedChange { id: ObjectId::new(), tick, duration, speed }, |change| change.tick);
        }
    }
}

/// Inserts or updates a raw CHUNITHM `.c2s` `MET` event `(tick, numerator, denominator)`
/// (`numerator == 0` suppresses barlines in `chusanApp.exe`).
pub fn set_c2s_meter(chart: &mut Chart, tick: Tick, numerator: i32, denominator: i32) {
    let numerator = numerator.max(0);
    let denominator = denominator.max(1);
    if chart.events.c2s_met_events.is_empty() {
        let seeded: Vec<(Tick, i32, i32)> = chart
            .events
            .time_signatures
            .iter()
            .map(|ts| (chart.events.bar_tick(ts.bar.max(0)), ts.numerator.max(1), ts.denominator.max(1)))
            .collect();
        chart.events.c2s_met_events = seeded;
    }
    let list = &mut chart.events.c2s_met_events;
    match list.iter_mut().find(|(met_tick, _, _)| *met_tick == tick) {
        Some(entry) => {
            entry.1 = numerator;
            entry.2 = denominator;
        }
        None => {
            insert_by(list, (tick, numerator, denominator), |&(met_tick, _, _)| met_tick);
        }
    }
}

/// [`set_note_speed`], returning where a new change went.
pub(crate) fn put_note_speed(chart: &mut Chart, tick: Tick, speed: f64) -> Option<usize> {
    let list = &mut chart.events.note_speeds;
    match list.iter_mut().find(|change| change.tick == tick) {
        Some(change) => {
            change.speed = speed;
            None
        }
        None => Some(insert_by(list, NoteSpeedChange { id: ObjectId::new(), tick, duration: 0, speed }, |change| change.tick)),
    }
}

/// Sets the time signature from `bar` on (`FUN_1400c80f0`).
///
/// A time signature already at `bar` takes the new fraction; otherwise one is added. When a
/// later time signature follows, the bars between keep at least their length: there were `gap`
/// bars of the old fraction up to it, which make `ceil(gap × old / new)` bars of the new one, and
/// every later time signature moves by the difference. Notes and other events do not move.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, ObjectId, TimeSignature};
///
/// let mut chart = Chart::new_default();
/// chart.events.time_signatures = vec![
///     TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 },
///     TimeSignature { id: ObjectId::new(), bar: 4, numerator: 4, denominator: 4 },
/// ];
/// // Two bars of 4/4 make three bars of 3/4 (rounded up from 2.67).
/// events::set_time_signature(&mut chart, 2, 3, 4);
/// let bars: Vec<i32> = chart.events.time_signatures.iter().map(|ts| ts.bar).collect();
/// assert_eq!(bars, [0, 2, 5]);
/// ```
pub fn set_time_signature(chart: &mut Chart, bar: i32, numerator: i32, denominator: i32) {
    if numerator <= 0 {
        let tick = chart.events.bar_tick(bar.max(0));
        set_c2s_meter(chart, tick, 0, denominator.max(1));
        return;
    }
    let list = &mut chart.events.time_signatures;
    let mut gap = 0;
    // Margrete starts from 0 before the first time signature; with none before `bar`, the
    // division below gives a new length of 0 bars.
    let mut old_ratio = 0.0;
    for time_signature in list.iter() {
        if bar < time_signature.bar {
            gap = time_signature.bar - bar;
            break;
        }
        old_ratio = ratio(time_signature);
    }
    let new = TimeSignature { id: ObjectId::new(), bar, numerator, denominator };
    match list.iter_mut().find(|time_signature| time_signature.bar == bar) {
        Some(time_signature) => *time_signature = new,
        None => {
            insert_by(list, new, |time_signature| time_signature.bar);
        }
    }
    if gap > 0 {
        let length = (f64::from(gap) / (ratio(&new) / old_ratio)).ceil();
        let shift = (length - f64::from(gap)) as i32;
        for time_signature in list.iter_mut().filter(|time_signature| time_signature.bar > bar) {
            time_signature.bar += shift;
        }
    }
    if !chart.events.c2s_met_events.is_empty() {
        let tick = chart.events.bar_tick(bar.max(0));
        set_c2s_meter(chart, tick, numerator, denominator.max(1));
    }
}

/// Adds a breaking marker at `bar`, or removes the one already there (`FUN_1400c9f00`).
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::Chart;
///
/// let mut chart = Chart::new_default();
/// events::toggle_breaking_marker(&mut chart, 3);
/// assert_eq!(chart.events.breaking_markers, [3]);
/// events::toggle_breaking_marker(&mut chart, 3);
/// assert!(chart.events.breaking_markers.is_empty());
/// ```
pub fn toggle_breaking_marker(chart: &mut Chart, bar: i32) {
    let list = &mut chart.events.breaking_markers;
    match list.iter().position(|&marker| marker == bar) {
        Some(at) => {
            list.remove(at);
        }
        None => {
            insert_by(list, bar, |&marker| marker);
        }
    }
}

/// The position text of `tick`, `bar' offset` with a 1-based bar, as in `1' 0`.
///
/// The bookmark dialogs show positions this way (`FUN_14003a4f0`, `FUN_1400065d0`).
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Events, Tick};
///
/// assert_eq!(events::position_text(&Events::default(), Tick(1920 + 1440)), "2' 1440");
/// ```
#[must_use]
pub fn position_text(events: &Events, tick: Tick) -> String {
    let (bar, offset) = events.bar_offset_at(tick);
    format!("{}' {offset}", bar + 1)
}

/// The name a new bookmark at `tick` gets (`FUN_1400e2090`, `FUN_140006fd0`).
///
/// It numbers the bookmark after the ones the chart has and adds its position and time in
/// seconds with six decimals.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Events, Tick};
///
/// assert_eq!(events::new_bookmark_name(&Events::default(), Tick(1920)), "#1 | 2' 0 (2.000000 s)");
/// ```
#[must_use]
pub fn new_bookmark_name(events: &Events, tick: Tick) -> String {
    let number = events.bookmarks.len() + 1;
    format!("#{number} | {} ({:.6} s)", position_text(events, tick), events.seconds_at(tick))
}

/// Adds `bookmark`, or replaces the bookmark with the same id (`FUN_1400ca5b0`).
///
/// The list stays sorted by tick; a new bookmark goes after those at the same tick. Returns
/// whether the list changed order or length, which is when Margrete re-sorts it: a replaced
/// bookmark that keeps its tick keeps its place and gives `false`.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Bookmark, Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// let mark = Bookmark { id: "a".into(), tick: Tick(960), name: "Verse".into(), color: 0xffffff };
/// assert!(events::set_bookmark(&mut chart, mark.clone()));
/// assert!(!events::set_bookmark(&mut chart, Bookmark { name: "Chorus".into(), ..mark }));
/// assert_eq!(chart.events.bookmarks[0].name, "Chorus");
/// ```
pub fn set_bookmark(chart: &mut Chart, bookmark: Bookmark) -> bool {
    let list = &mut chart.events.bookmarks;
    if let Some(at) = list.iter().position(|old| old.id == bookmark.id) {
        if list[at].tick == bookmark.tick {
            list[at] = bookmark;
            return false;
        }
        list.remove(at);
    }
    insert_by(list, bookmark, |mark| mark.tick);
    true
}

/// Removes the bookmark with `id` (`FUN_1400ca710`) and returns whether there was one.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Bookmark, Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::set_bookmark(&mut chart, Bookmark { id: "a".into(), tick: Tick(0), name: String::new(), color: 0 });
/// assert!(events::delete_bookmark(&mut chart, "a"));
/// assert!(!events::delete_bookmark(&mut chart, "a"));
/// ```
pub fn delete_bookmark(chart: &mut Chart, id: &str) -> bool {
    let list = &mut chart.events.bookmarks;
    let before = list.len();
    list.retain(|mark| mark.id != id);
    list.len() != before
}

/// Length in ticks of a new reference image, one 4/4 bar (`0x780`, `FUN_1400df9f0` case
/// `0x8111`).
pub const NEW_IMAGE_LENGTH: i32 = 1920;
/// Shortest length a drag of a reference image's end leaves it (`0x78`, `FUN_1400ab540`).
pub const MIN_IMAGE_LENGTH: i32 = 120;

/// Adds a reference image of [`NEW_IMAGE_LENGTH`] ticks whose bottom edge is at `tick`
/// (Insert > Reference Image, `FUN_1400df9f0` case `0x8111`).
///
/// Margrete appends it to the end of the list without sorting, and so does this function.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::add_reference_image(&mut chart, Tick(960), "a.png".to_owned());
/// assert_eq!(chart.events.reference_images[0].parameter, events::NEW_IMAGE_LENGTH);
/// ```
pub fn add_reference_image(chart: &mut Chart, tick: Tick, path: String) {
    chart.events.reference_images.push(ReferenceImage { tick, parameter: NEW_IMAGE_LENGTH, path });
}

/// Removes the reference image at `index` (`FUN_1400ab7d0`); `false` if there is none.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::add_reference_image(&mut chart, Tick(0), "a.png".to_owned());
/// assert!(events::delete_reference_image(&mut chart, 0));
/// assert!(!events::delete_reference_image(&mut chart, 0));
/// ```
pub fn delete_reference_image(chart: &mut Chart, index: usize) -> bool {
    let list = &mut chart.events.reference_images;
    let found = index < list.len();
    if found {
        list.remove(index);
    }
    found
}

/// Moves the reference image at `index` so that its bottom edge is at `tick`, keeping its
/// length (`FUN_1400ab6a0`). Nothing happens if there is no such image.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::add_reference_image(&mut chart, Tick(0), "a.png".to_owned());
/// events::move_reference_image(&mut chart, 0, Tick(480));
/// assert_eq!(chart.events.reference_images[0].tick, Tick(480));
/// ```
pub fn move_reference_image(chart: &mut Chart, index: usize, tick: Tick) {
    if let Some(image) = chart.events.reference_images.get_mut(index) {
        image.tick = tick;
    }
}

/// Moves one end of the reference image at `index` to `tick` (`FUN_1400ab540`). Nothing
/// happens if there is no such image.
///
/// With `top` the bottom edge stays and the length becomes `tick` minus it. Otherwise the
/// bottom edge moves to `tick` and the length changes by as much the other way, so the top
/// stays. Either way the length is then raised to at least [`MIN_IMAGE_LENGTH`]; for the
/// bottom end that moves the top, as in Margrete.
///
/// # Examples
///
/// ```
/// use lumina_editing::events;
/// use chunithm_fumen::model::{Chart, Tick};
///
/// let mut chart = Chart::new_default();
/// events::add_reference_image(&mut chart, Tick(0), "a.png".to_owned());
/// events::resize_reference_image(&mut chart, 0, Tick(480), false);
/// let image = &chart.events.reference_images[0];
/// assert_eq!((image.tick, image.parameter), (Tick(480), 1440));
/// ```
pub fn resize_reference_image(chart: &mut Chart, index: usize, tick: Tick, top: bool) {
    let Some(image) = chart.events.reference_images.get_mut(index) else { return };
    let length = if top {
        tick.0 - image.tick.0
    } else {
        let old = mem::replace(&mut image.tick, tick);
        image.parameter + old.0 - tick.0
    };
    image.parameter = length.max(MIN_IMAGE_LENGTH);
}

/// Moves the chart event named by `object` to `to_tick` (`MargreteViewMouseActionMoveEvent`).
///
/// Returns the moved event's new [`Object`] index after re-sorting its event list, or `None` if
/// the event cannot move there (e.g. another event of the same kind already occupies `to_tick`,
/// or `object` is a bar-0 time signature or a note).
pub fn move_event(chart: &mut Chart, object: &Object, to_tick: Tick) -> Option<Object> {
    let target = Tick(to_tick.0.max(0));
    match *object {
        Object::Bpm(index) => {
            let id = chart.events.bpm_changes.get(index)?.id;
            if chart.events.bpm_changes.iter().enumerate().any(|(i, e)| i != index && e.tick == target) {
                return None;
            }
            chart.events.bpm_changes[index].tick = target;
            chart.events.bpm_changes.sort_by_key(|e| e.tick);
            let new_index = chart.events.bpm_changes.iter().position(|e| e.id == id)?;
            Some(Object::Bpm(new_index))
        }
        Object::ScrollSpeed(index) => {
            let (id, timeline) = {
                let scroll_speed_change = chart.events.scroll_speeds.get(index)?;
                (scroll_speed_change.id, scroll_speed_change.timeline)
            };
            if chart
                .events
                .scroll_speeds
                .iter()
                .enumerate()
                .any(|(i, e)| i != index && e.timeline == timeline && e.tick == target)
            {
                return None;
            }
            chart.events.scroll_speeds[index].tick = target;
            chart.events.scroll_speeds.sort_by_key(|e| e.tick);
            let new_index = chart.events.scroll_speeds.iter().position(|e| e.id == id)?;
            Some(Object::ScrollSpeed(new_index))
        }
        Object::NoteSpeed(index) => {
            let id = chart.events.note_speeds.get(index)?.id;
            if chart.events.note_speeds.iter().enumerate().any(|(i, e)| i != index && e.tick == target) {
                return None;
            }
            chart.events.note_speeds[index].tick = target;
            chart.events.note_speeds.sort_by_key(|e| e.tick);
            let new_index = chart.events.note_speeds.iter().position(|e| e.id == id)?;
            Some(Object::NoteSpeed(new_index))
        }
        Object::TimeSignature(index) => {
            let (id, current_bar) = {
                let time_signature = chart.events.time_signatures.get(index)?;
                (time_signature.id, time_signature.bar)
            };
            if current_bar == 0 {
                return None;
            }
            let bar = chart.events.bar_offset_at(target).0.max(1);
            if chart.events.time_signatures.iter().enumerate().any(|(i, time_signature)| i != index && time_signature.bar == bar) {
                return None;
            }
            chart.events.time_signatures[index].bar = bar;
            chart.events.time_signatures.sort_by_key(|time_signature| time_signature.bar);
            let new_index = chart.events.time_signatures.iter().position(|time_signature| time_signature.id == id)?;
            Some(Object::TimeSignature(new_index))
        }
        Object::Note(_) => None,
    }
}

/// The length of a bar of `time_signature` in whole notes.
fn ratio(time_signature: &TimeSignature) -> f64 {
    f64::from(time_signature.numerator) / f64::from(time_signature.denominator)
}

/// Inserts `item` after the last element whose key is at or before its own.
/// Inserts `item` after every element whose key is not greater, and returns its index.
fn insert_by<T, K: PartialOrd>(list: &mut Vec<T>, item: T, key: impl Fn(&T) -> K) -> usize {
    let at = list.partition_point(|x| key(x) <= key(&item));
    list.insert(at, item);
    at
}

#[cfg(test)]
mod tests {
    use super::{scroll_speed_at, set_scroll_speed, set_time_signature};
    use chunithm_fumen::model::{Chart, ObjectId, Tick, TimeSignature};

    fn bars(chart: &Chart) -> Vec<(i32, i32, i32)> {
        chart.events.time_signatures.iter().map(|time_signature| (time_signature.bar, time_signature.numerator, time_signature.denominator)).collect()
    }

    #[test]
    fn a_time_signature_at_an_existing_bar_replaces_its_fraction() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 }];
        set_time_signature(&mut chart, 0, 7, 8);
        assert_eq!(bars(&chart), [(0, 7, 8)]);
    }

    #[test]
    fn later_time_signatures_move_by_the_change_in_bars() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![
            TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 4, numerator: 3, denominator: 4 },
            TimeSignature { id: ObjectId::new(), bar: 8, numerator: 4, denominator: 4 },
        ];
        // Two bars of 4/4 are four bars of 2/4.
        set_time_signature(&mut chart, 2, 2, 4);
        assert_eq!(bars(&chart), [(0, 4, 4), (2, 2, 4), (6, 3, 4), (10, 4, 4)]);
        // Replacing 2/4 by 8/4 at bar 2: four bars of 2/4 are one bar of 8/4.
        set_time_signature(&mut chart, 2, 8, 4);
        assert_eq!(bars(&chart), [(0, 4, 4), (2, 8, 4), (3, 3, 4), (7, 4, 4)]);
    }

    #[test]
    fn nothing_moves_after_the_last_time_signature() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![TimeSignature { id: ObjectId::new(), bar: 0, numerator: 4, denominator: 4 }];
        set_time_signature(&mut chart, 3, 5, 4);
        assert_eq!(bars(&chart), [(0, 4, 4), (3, 5, 4)]);
    }

    #[test]
    fn with_no_time_signature_before_the_bar_the_later_ones_move_onto_it() {
        let mut chart = Chart::new_default();
        chart.events.time_signatures = vec![TimeSignature { id: ObjectId::new(), bar: 5, numerator: 3, denominator: 4 }];
        set_time_signature(&mut chart, 2, 4, 4);
        assert_eq!(bars(&chart), [(2, 4, 4), (2, 3, 4)]);
    }

    #[test]
    fn scroll_speeds_are_matched_on_the_timeline() {
        let mut chart = Chart::new_default();
        set_scroll_speed(&mut chart, Tick(0), 1, 2.0);
        set_scroll_speed(&mut chart, Tick(0), 0, -1.5);
        set_scroll_speed(&mut chart, Tick(0), 1, 3.0);
        assert_eq!(chart.events.scroll_speeds.len(), 2);
        assert_eq!(scroll_speed_at(&chart.events, Tick(10), 1), 3.0);
        assert_eq!(scroll_speed_at(&chart.events, Tick(10), 0), -1.5);
        assert_eq!(scroll_speed_at(&chart.events, Tick(10), 2), 1.0);
    }

    #[test]
    fn move_event_moves_and_resorts_without_clobbering() {
        use super::{move_event, set_bpm, set_note_speed};
        use crate::Object;

        let mut chart = Chart::new_default();
        set_bpm(&mut chart, Tick(480), 150.0);
        set_bpm(&mut chart, Tick(960), 180.0);
        // Move the 150 BPM event past the 180 BPM event.
        let moved = move_event(&mut chart, &Object::Bpm(1), Tick(1440));
        assert_eq!(moved, Some(Object::Bpm(2)));
        assert_eq!(chart.events.bpm_changes[2].tick, Tick(1440));
        assert_eq!(chart.events.bpm_changes[2].bpm, 150.0);
        // Refuses collision with existing event at Tick(960).
        assert_eq!(move_event(&mut chart, &Object::Bpm(2), Tick(960)), None);

        // Scroll speed respects timeline isolation.
        set_scroll_speed(&mut chart, Tick(480), 0, 2.0);
        set_scroll_speed(&mut chart, Tick(960), 1, 3.0);
        // Moving timeline 0's event to Tick(960) succeeds because the existing one is on timeline 1.
        let moved_scroll = move_event(&mut chart, &Object::ScrollSpeed(1), Tick(960));
        assert!(moved_scroll.is_some());

        // Note speed moves cleanly.
        set_note_speed(&mut chart, Tick(480), 1.5);
        assert_eq!(move_event(&mut chart, &Object::NoteSpeed(0), Tick(720)), Some(Object::NoteSpeed(0)));
        assert_eq!(chart.events.note_speeds[0].tick, Tick(720));

        // Time signature at bar 0 cannot move; bar 2 can move to bar 4.
        set_time_signature(&mut chart, 2, 3, 4);
        assert_eq!(move_event(&mut chart, &Object::TimeSignature(0), Tick(1920)), None);
        assert_eq!(move_event(&mut chart, &Object::TimeSignature(1), Tick(1920 * 3)), Some(Object::TimeSignature(1)));
        assert_eq!(chart.events.time_signatures[1].bar, 3);
    }

    #[test]
    fn timed_dcm_and_c2s_met_zero_events_round_trip_cleanly() {
        use super::{note_speed_event_at, set_c2s_meter, set_note_speed_with_duration};

        let mut chart = Chart::new_default();
        set_note_speed_with_duration(&mut chart, Tick(960), 480, 0.5);
        assert_eq!(note_speed_event_at(&chart.events, Tick(960)), (0.5, 480));
        assert_eq!(note_speed_event_at(&chart.events, Tick(1440)), (0.5, 0));
        set_note_speed_with_duration(&mut chart, Tick(960), 0, 2.0);
        assert_eq!(note_speed_event_at(&chart.events, Tick(960)), (2.0, 0));

        // MET 0 via set_time_signature seeds c2s_met_events without corrupting time_signatures.
        set_time_signature(&mut chart, 2, 0, 4);
        assert_eq!(bars(&chart), [(0, 4, 4)]);
        assert_eq!(chart.events.c2s_met_events, [(Tick(0), 4, 4), (Tick(3840), 0, 4)]);

        // Mid-bar MET 0 and restoring bar 2 to 4/4 keep c2s_met_events sorted and in sync.
        set_c2s_meter(&mut chart, Tick(2400), 0, 4);
        assert_eq!(chart.events.c2s_met_events, [(Tick(0), 4, 4), (Tick(2400), 0, 4), (Tick(3840), 0, 4)]);
        set_time_signature(&mut chart, 2, 3, 4);
        assert_eq!(chart.events.c2s_met_events, [(Tick(0), 4, 4), (Tick(2400), 0, 4), (Tick(3840), 3, 4)]);
    }
}

#[cfg(test)]
mod bookmark_tests {
    use super::set_bookmark;
    use chunithm_fumen::model::{Bookmark, Chart, Tick};

    fn mark(id: &str, tick: i32) -> Bookmark {
        Bookmark { id: id.into(), tick: Tick(tick), name: id.into(), color: 0xff_ffff }
    }

    fn ids(chart: &Chart) -> Vec<&str> {
        chart.events.bookmarks.iter().map(|mark| mark.id.as_str()).collect()
    }

    #[test]
    fn new_bookmarks_go_after_those_at_the_same_tick() {
        let mut chart = Chart::new_default();
        for (id, tick) in [("b", 960), ("a", 0), ("c", 960)] {
            assert!(set_bookmark(&mut chart, mark(id, tick)));
        }
        assert_eq!(ids(&chart), ["a", "b", "c"]);
    }

    #[test]
    fn a_bookmark_that_moves_is_sorted_again() {
        let mut chart = Chart::new_default();
        set_bookmark(&mut chart, mark("a", 0));
        set_bookmark(&mut chart, mark("b", 960));
        assert!(set_bookmark(&mut chart, mark("a", 1920)));
        assert_eq!(ids(&chart), ["b", "a"]);
        assert_eq!(chart.events.bookmarks[1].tick, Tick(1920));
    }
}
