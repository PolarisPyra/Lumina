//! Note and channel lines (`FUN_14006bfb0`).
//!
//! A key is `mmmTL` or `mmmTLG`: a three-digit bar, a type, a lane and, for long notes, a
//! group channel, each one base-36 character. The value is a list of two-character pairs that
//! split the bar evenly; `00` is empty.

// Rust guideline compliant 2026-10-09

use margrete_model::{Direction, LongAttr, NoteKind, ObjectId, TimeSignature};

use super::{BpmRef, Importer, RawNote};
use crate::error::FormatError;
use crate::ugc::read::text::{self, Units};
use crate::ugc::write::truncate;

/// Number of bar digits at the start of a note key.
const BAR_DIGITS: usize = 3;

/// Measure length lines: type 0, lane 2.
const MEASURE_LANE: i32 = 2;

/// BPM reference lines: type 0, lane 8.
const BPM_LANE: i32 = 8;

/// Beats in a measure-length value (`DAT_140398650` = 0.25 converts beats to whole notes).
const BEATS_PER_WHOLE: f64 = 4.0;

/// Denominator the measure length is first expressed in (`DAT_140398748`, `0x400`).
const LENGTH_DENOMINATOR: i32 = 1024;

/// The denominator a measure length falls back to when it is 0.
const ZERO_LENGTH_DENOMINATOR: i32 = 4;

/// Note widths are clamped to this range (`DAT_140398678`, `DAT_1403986e0`).
const MIN_WIDTH: f64 = 1.0;
const MAX_WIDTH: f64 = 16.0;

/// Sort priority of end notes, which come before other notes on the same tick.
const PRIORITY_END: i32 = 10;

/// Sort priority of AIRs, which come after ground notes on the same tick.
const PRIORITY_AIR: i32 = 5;

/// Applies one line whose key is not a header key.
///
/// # Errors
///
/// Fails on a note key of three characters or fewer, and on a hold, slide or air-hold key of
/// fewer than five characters with a non-empty pair, where `std::wstring::substr` throws.
pub(super) fn parse(st: &mut Importer, key: &Units, value: &Units, line: u64) -> Result<(), FormatError> {
    if text::eq(key, "HISPEED") {
        st.timeline = text::int(value);
        return Ok(());
    }
    if text::eq(key, "NOSPEED") {
        return Ok(());
    }
    if text::eq(key, "MEASUREBS") {
        st.bar_offset = text::int(value);
        return Ok(());
    }
    if text::eq(key, "MEASUREHS") {
        st.chart.meta.main_timeline = text::int(value);
        return Ok(());
    }
    // Digits and `:` pass this check (`(u - '0') as u16 <= 10`).
    let bar_text = &key[..key.len().min(BAR_DIGITS)];
    if bar_text.iter().any(|&u| u.wrapping_sub(0x30) > 10) {
        return Ok(());
    }
    let bar = st.bar_offset.wrapping_add(text::int(bar_text));
    let x = text::base36(text::substr(key, 4, usize::from(key.len() != 4), line)?);
    let line_type = text::base36(text::substr(key, 3, 1, line)?);

    if line_type == 0 && x == MEASURE_LANE {
        st.chart.events.time_signatures.push(measure_length(bar, text::float(value)));
        return Ok(());
    }

    let count = (value.len() / 2) as i32;
    for (index, &[c0, c1]) in value.as_chunks::<2>().0.iter().enumerate() {
        if c0 == u16::from(b'0') && c1 == c0 {
            continue;
        }
        let index = index as i32;
        if line_type == 0 && x == BPM_LANE {
            st.bpm_refs.push(BpmRef { bar, index, count, id: text::base36(&[c0, c1]) });
            continue;
        }
        // Long-note lines read the group even for a pair that makes no note.
        let group = if matches!(line_type, 2..=4) { group(key, line)? } else { 0 };
        let Some((kind, attr, direction)) = classify(line_type, c0) else {
            continue;
        };
        let priority = if attr == LongAttr::End {
            PRIORITY_END
        } else if kind == NoteKind::Air {
            PRIORITY_AIR
        } else {
            0
        };
        st.notes.push(RawNote {
            kind,
            attr,
            direction,
            x,
            width: truncate(f64::from(text::base36(&[c1])).clamp(MIN_WIDTH, MAX_WIDTH)),
            timeline: st.timeline,
            bar,
            index,
            count,
            tick: 0,
            priority,
            group,
            children: Vec::new(),
        });
    }
    Ok(())
}

/// The group channel, the key's sixth character.
fn group(key: &Units, line: u64) -> Result<i32, FormatError> {
    Ok(text::base36(text::substr(key, 5, usize::from(key.len() != 5), line)?))
}

/// The note a pair makes on a line of type `line_type`, from the pair's first character.
fn classify(line_type: i32, c0: u16) -> Option<(NoteKind, LongAttr, Direction)> {
    use Direction as D;
    use LongAttr as A;
    use NoteKind as K;
    let c = u8::try_from(c0).ok()?;
    Some(match (line_type, c) {
        (1, b'1') => (K::Tap, A::None, D::None),
        (1, b'2') => (K::ExTap, A::None, D::Up),
        (1, b'3') => (K::Flick, A::None, D::None),
        (1, b'4') => (K::Damage, A::None, D::None),
        (1, b'5') => (K::ExTap, A::None, D::Center),
        (1, b'6') => (K::ExTap, A::None, D::Down),
        (2, b'1') => (K::Hold, A::Begin, D::None),
        (2, b'2') => (K::Hold, A::End, D::None),
        (3, b'1') => (K::Slide, A::Begin, D::None),
        (3, b'2') => (K::Slide, A::End, D::None),
        (3, b'3') => (K::Slide, A::Step, D::None),
        (3, b'4') => (K::Slide, A::CurveControl, D::None),
        (3, b'5') => (K::Slide, A::Control, D::None),
        (4, b'1') => (K::AirHold, A::Begin, D::None),
        (4, b'2') => (K::AirHold, A::End, D::None),
        (4, b'3') => (K::AirHold, A::Step, D::None),
        (5, b'1') => (K::Air, A::None, D::Up),
        (5, b'2') => (K::Air, A::None, D::Down),
        (5, b'3') => (K::Air, A::None, D::UpLeft),
        (5, b'4') => (K::Air, A::None, D::UpRight),
        (5, b'5') => (K::Air, A::None, D::DownLeft),
        (5, b'6') => (K::Air, A::None, D::DownRight),
        _ => return None,
    })
}

/// A measure length in beats as a time signature.
///
/// The length is rounded down to 1024ths of a whole note, the fraction is reduced, and halves
/// and wholes are written as quarters (1/1 becomes 4/4, 1/2 becomes 2/4). No bar check is made.
fn measure_length(bar: i32, beats: f64) -> TimeSignature {
    let n = truncate((beats / BEATS_PER_WHOLE * f64::from(LENGTH_DENOMINATOR)).floor());
    if n == 0 {
        return TimeSignature { id: ObjectId::new(), bar, numerator: 0, denominator: ZERO_LENGTH_DENOMINATOR };
    }
    // Euclid's algorithm as compiled; `%` keeps the dividend's sign.
    let (mut a, mut b) = if n < LENGTH_DENOMINATOR { (LENGTH_DENOMINATOR, n) } else { (n, LENGTH_DENOMINATOR) };
    while a.wrapping_rem(b) != 0 {
        (a, b) = (b, a.wrapping_rem(b));
    }
    let mut g = b;
    match LENGTH_DENOMINATOR / g {
        1 => g /= 4,
        2 => g /= 2,
        _ => {}
    }
    TimeSignature { id: ObjectId::new(), bar, numerator: n.wrapping_div(g), denominator: LENGTH_DENOMINATOR / g }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_lengths_reduce_to_quarters() {
        let sig = |beats| {
            let ts = measure_length(0, beats);
            (ts.numerator, ts.denominator)
        };
        assert_eq!(sig(4.0), (4, 4));
        assert_eq!(sig(2.0), (2, 4));
        assert_eq!(sig(3.0), (3, 4));
        assert_eq!(sig(3.5), (7, 8));
        assert_eq!(sig(8.0), (8, 4));
        assert_eq!(sig(0.001), (0, 4));
        // A negative divisor survives the reduction.
        assert_eq!(sig(-2.0), (1, -2));
    }
}
