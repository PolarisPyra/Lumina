//! `.ugc` export (`FUN_14007a180`, header `FUN_14007a2f0`, notes `FUN_14007b6c0`).

// Rust guideline compliant 2026-10-09

use std::fmt::Write as _;

use chunithm_charting::model::{
    CRUSH_HEAD_ONLY, Chart, Direction, ExAttribute, LongAttribute, Note, NoteKind, PathPoint, TICKS_PER_BAR, TICKS_PER_BEAT, TimeSignature,
    slide_path,
};

/// First line of every export; the version and commit Margrete 1.9.3 reports.
const BANNER: &str = "' Created with Margrete v1.9.3-89c5cdc";

/// Format version written as `@VER`.
const VERSION: i32 = 9;

/// Offset added to a lane before it is written as one character, so lanes -16..=45 fit.
const LANE_BIAS: i32 = 16;

/// Base of the two-character height encoding.
const HEIGHT_BASE: i32 = 36;

/// Note height units per unit of a [`PathPoint`] height.
const PATH_HEIGHT_UNIT: f32 = 16.0;

/// Values of the digits `0-9A-Za-z`; base 36 stops at `Z`.
mod digit {
    pub const NINE: u32 = 9;
    pub const UPPERCASE_A: u32 = 10;
    pub const UPPERCASE_Z: u32 = 35;
    pub const LOWERCASE_A: u32 = 36;
    pub const LOWERCASE_Z: u32 = 61;
}

/// Bytes reserved for the header and for each note, a guess that saves reallocations.
const HEADER_CAPACITY: usize = 2048;
const CAPACITY_PER_NOTE: usize = 24;

/// 2 to the 31st, the first value above the `i32` range.
const I32_LIMIT: f64 = 2_147_483_648.0;

/// Writes `chart` as `.ugc` text.
///
/// `pretty` is Margrete's export option that adds section comments and blank lines between
/// groups. Numbers are written as Margrete's stream writes them: integers in decimal, real numbers
/// with five decimals. Margrete converts the text to UTF-8 when saving; lines end in `\n`.
///
/// # Examples
///
/// ```
/// use chunithm_charting::model::Chart;
///
/// let text = umiguri_charting::ugc::write(&Chart::new_default(), false);
/// assert!(text.contains("@BPM\t0'0\t120.00000\n"));
/// assert!(text.ends_with("@ENDHEAD\n\n"));
/// ```
#[must_use]
pub fn write(chart: &Chart, pretty: bool) -> String {
    let mut w = Writer { chart, pretty, out: String::with_capacity(HEADER_CAPACITY + chart.notes.len() * CAPACITY_PER_NOTE), timeline: 0 };
    w.line(BANNER);
    w.header();
    if pretty {
        w.out.push_str("\n\n' Notes Section\n");
    }
    w.notes(&chart.notes, None);
    w.out
}

struct Writer<'a> {
    chart: &'a Chart,
    pretty: bool,
    out: String,
    /// Timeline of the last `@USETIL`, 0 at the start of the notes.
    timeline: i32,
}

impl Writer<'_> {
    fn line(&mut self, text: &str) {
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn bar_tick(&self, tick: i32) -> BarTick {
        bar_tick(&self.chart.events.time_signatures, tick)
    }

    fn header(&mut self) {
        let metadata = &self.chart.metadata;
        let flag = |b: bool| if b { "TRUE" } else { "FALSE" };
        if self.pretty {
            self.out.push_str("\n\n' Header Section\n");
        }
        // `fmt::Write` for `String` never fails, so the `writeln!` results here are ignored.
        let _ = writeln!(self.out, "@VER\t{VERSION}");
        let _ = writeln!(self.out, "@EXVER\t{}", metadata.ex_version);
        let _ = writeln!(self.out, "@TITLE\t{}", metadata.title);
        let _ = writeln!(self.out, "@SORT\t{}", metadata.sort_key);
        let _ = writeln!(self.out, "@ARTIST\t{}", metadata.artist);
        if !metadata.genre.is_empty() {
            let _ = writeln!(self.out, "@GENRE\t{}", metadata.genre);
        }
        let _ = writeln!(self.out, "@DESIGN\t{}", metadata.designer);
        let _ = writeln!(self.out, "@DIFF\t{}", metadata.difficulty.to_raw());
        let _ = writeln!(self.out, "@LEVEL\t{}", metadata.play_level);
        if metadata.difficulty.to_raw() == WORLDS_END {
            let _ = writeln!(self.out, "@WEATTR\t{}", metadata.we_attribute);
        }
        let _ = writeln!(self.out, "@CONST\t{:.5}", metadata.chart_constant);
        let _ = writeln!(self.out, "@SONGID\t{}", metadata.song_id);
        if self.pretty {
            self.out.push('\n');
        }
        let _ = writeln!(self.out, "@BGM\t{}", metadata.bgm_file);
        let _ = writeln!(self.out, "@BGMOFS\t{:.5}", metadata.bgm_offset);
        let _ = writeln!(self.out, "@BGMPRV\t{:.5}\t{:.5}", metadata.bgm_preview_start, metadata.bgm_preview_end);
        if self.pretty {
            self.out.push('\n');
        }
        let _ = writeln!(self.out, "@JACKET\t{}", metadata.jacket);
        if metadata.background_scene.is_empty() {
            let _ = writeln!(self.out, "@BGIMG\t{}", metadata.background);
        } else {
            let _ = writeln!(self.out, "@BGSCENE\t{}", metadata.background_scene);
        }
        // PASSIVE is TRUE when the background is not synchronised with playback.
        let _ = writeln!(self.out, "@BGMODE\tPASSIVE\t{}", flag(!metadata.background_sync));
        let _ = writeln!(self.out, "@FLDCOL\t{}", metadata.field_color_index);
        if metadata.field_scene.is_empty() {
            let _ = writeln!(self.out, "@FLDIMG\t{}", metadata.field_background);
        } else {
            let _ = writeln!(self.out, "@FLDSCENE\t{}", metadata.field_scene);
        }
        if self.pretty {
            self.out.push('\n');
        }
        for (name, value) in [
            ("DIFFTTL", metadata.tutorial),
            ("SOFFSET", metadata.start_offset),
            ("CLICK", metadata.use_click),
            ("EXLONG", metadata.ex_long),
            ("BGMWCMP", metadata.bgm_wait_end),
            ("HIPRECISION", true),
            ("EXFIELD", metadata.extended_field),
        ] {
            let _ = writeln!(self.out, "@FLAG\t{name}\t{}", flag(value));
        }
        if self.pretty {
            self.out.push('\n');
        }
        let _ = writeln!(self.out, "@ATINFO\tAUTHORS\t{}", metadata.author_list);
        let _ = writeln!(self.out, "@ATINFO\tSITES\t{}", metadata.author_sites);
        let _ = writeln!(self.out, "@DLURL\t{}", metadata.download_url);
        let _ = writeln!(self.out, "@COPYRIGHT\t{}", metadata.copyright);
        let _ = writeln!(self.out, "@LICENSE\t{}\t{}", metadata.license, metadata.license_url);
        for line in metadata.comment.split_terminator('\n') {
            let _ = writeln!(self.out, "@CMT\t{}", trim_line_end(line));
        }
        let _ = writeln!(self.out, "@TICKS\t{TICKS_PER_BEAT}");
        self.header_events();
    }

    /// The part of the header after `@TICKS`: events, then the main timeline and BPM.
    fn header_events(&mut self) {
        let metadata = &self.chart.metadata;
        let events = &self.chart.events;
        if self.pretty {
            self.out.push('\n');
        }
        for time_signature in events.time_signatures.iter().filter(|time_signature| time_signature.bar >= 0) {
            let _ = writeln!(self.out, "@BEAT\t{}\t{}\t{}", time_signature.bar, time_signature.numerator, time_signature.denominator);
        }
        if self.pretty {
            self.out.push('\n');
        }
        for bpm in &events.bpm_changes {
            let at = bar_tick(&events.time_signatures, bpm.tick.0);
            let _ = writeln!(self.out, "@BPM\t{at}\t{:.5}", bpm.bpm);
        }
        if self.pretty {
            self.out.push('\n');
        }
        for scroll_speed_change in &events.scroll_speeds {
            let at = bar_tick(&events.time_signatures, scroll_speed_change.tick.0);
            let _ = writeln!(self.out, "@TIL\t{}\t{at}\t{:.5}", scroll_speed_change.timeline, scroll_speed_change.speed);
        }
        if self.pretty {
            self.out.push('\n');
        }
        for speed in &events.note_speeds {
            let at = bar_tick(&events.time_signatures, speed.tick.0);
            let _ = writeln!(self.out, "@SPDMOD\t{at}\t{:.5}", speed.speed);
        }
        let _ = writeln!(self.out, "@MAINTIL\t{}", metadata.main_timeline);
        if metadata.main_bpm > 0.0 {
            let _ = writeln!(self.out, "@MAINBPM\t{:.5}", metadata.main_bpm);
        }
        self.out.push_str("@ENDHEAD\n\n");
    }

    fn use_timeline(&mut self, timeline: i32) {
        if timeline != self.timeline {
            let _ = writeln!(self.out, "@USETIL\t{timeline}");
            self.timeline = timeline;
        }
    }

    /// Writes `list`, whose owner is `parent` (`None` for the chart's roots).
    fn notes(&mut self, list: &[Note], parent: Option<&Note>) {
        for note in list {
            let at = self.bar_tick(note.tick.0);
            self.use_timeline(note.timeline);
            self.note(note, at, parent);
            if note.kind != NoteKind::AirCrush {
                self.notes(&note.children, Some(note));
            }
            if self.pretty && parent.is_none() && !note.children.is_empty() {
                self.out.push('\n');
            }
        }
    }

    fn note(&mut self, note: &Note, at: BarTick, parent: Option<&Note>) {
        let (x, w) = (lane(note.x), base36(note.width as u32));
        match note.kind {
            NoteKind::Tap => {
                let _ = writeln!(self.out, "#{at}:t{x}{w}");
            }
            NoteKind::Damage => {
                let _ = writeln!(self.out, "#{at}:d{x}{w}");
            }
            NoteKind::ExTap => {
                let _ = writeln!(self.out, "#{at}:x{x}{w}{}", ex_tap_direction(note.direction));
            }
            NoteKind::Flick => {
                let _ = writeln!(self.out, "#{at}:f{x}{w}{}", flick_direction(note.direction));
            }
            NoteKind::Hold | NoteKind::HeavenHold => match (note.long_attribute, parent) {
                (LongAttribute::Begin, _) => {
                    let _ = writeln!(self.out, "#{at}:h{x}{w}");
                }
                (LongAttribute::End, Some(p)) => {
                    let _ = writeln!(self.out, "#{}>s", note.tick - p.tick);
                }
                _ => {}
            },
            NoteKind::Slide if note.long_attribute == LongAttribute::Begin => self.slide(note, at),
            NoteKind::Air => {
                let heads_air_long = note
                    .children
                    .iter()
                    .any(|c| matches!(c.kind, NoteKind::AirHold | NoteKind::AirSlide) && c.long_attribute == LongAttribute::Begin);
                if !heads_air_long {
                    let invert = invert_flag(note.ex_attribute);
                    let _ = writeln!(self.out, "#{at}:a{x}{w}{}{invert}", air_direction(note.direction));
                }
            }
            NoteKind::AirHold => match (note.long_attribute, parent) {
                (LongAttribute::Begin, Some(p)) => {
                    let _ = writeln!(self.out, "#{at}:H{x}{w}{}", invert_flag(p.ex_attribute));
                }
                (LongAttribute::Step | LongAttribute::End, Some(p)) => {
                    let _ = writeln!(self.out, "#{}>s", note.tick - p.tick);
                }
                (LongAttribute::EndNoAction, Some(p)) => {
                    let _ = writeln!(self.out, "#{}>c", note.tick - p.tick);
                }
                _ => {}
            },
            NoteKind::AirSlide if note.long_attribute == LongAttribute::Begin && parent.is_some() => self.air_slide(note, at),
            NoteKind::AirCrush if note.long_attribute == LongAttribute::Begin => self.air_crush(note, at),
            NoteKind::Click => {
                let _ = writeln!(self.out, "#{at}:c");
            }
            NoteKind::Slide | NoteKind::AirSlide | NoteKind::AirCrush | NoteKind::AirString | NoteKind::Reserved12 | NoteKind::Reserved13 => {}
        }
    }

    fn slide(&mut self, head: &Note, at: BarTick) {
        let path = slide_path(head, self.chart.metadata.extended_field);
        for (i, p) in path.iter().enumerate() {
            self.use_timeline(p.timeline);
            if i == 0 {
                let color = base36(color_code(head.variation));
                let _ = writeln!(self.out, "#{at}:s{}{}{color}", lane(head.x), base36(head.width as u32));
            } else {
                let kind = if p.step { 's' } else { 'c' };
                let _ = writeln!(self.out, "#{}>{kind}{}", p.tick - head.tick, edges(p));
            }
        }
    }

    fn air_slide(&mut self, head: &Note, at: BarTick) {
        let path = slide_path(head, self.chart.metadata.extended_field);
        let ends_without_action = head.children.last().is_some_and(|c| c.long_attribute == LongAttribute::EndNoAction);
        for (i, p) in path.iter().enumerate() {
            self.use_timeline(p.timeline);
            let h = height(p);
            if i == 0 {
                let invert = invert_flag(head.ex_attribute);
                let _ = writeln!(self.out, "#{at}:S{}{}{h}{invert}", lane(head.x), base36(head.width as u32));
            } else {
                let last = i + 1 == path.len();
                let kind = if !p.step || (last && ends_without_action) { 'c' } else { 's' };
                let _ = writeln!(self.out, "#{}>{kind}{}{h}", p.tick - head.tick, edges(p));
            }
        }
    }

    fn air_crush(&mut self, head: &Note, at: BarTick) {
        let axis = match head.ex_attribute {
            ExAttribute::AxisY => 'Y',
            ExAttribute::AxisZ => 'Z',
            _ => 'N',
        };
        let _ = write!(
            self.out,
            "#{at}:C{}{}{}{}{axis},",
            lane(head.x),
            base36(head.width as u32),
            note_height(head.height),
            base36(color_code(head.variation)),
        );
        if head.crush_interval == CRUSH_HEAD_ONLY {
            self.out.push_str("$\n");
        } else {
            let _ = writeln!(self.out, "{}", head.crush_interval);
        }
        for child in &head.children {
            // Points only switch timelines when the crush judges along its whole length.
            if head.crush_interval == 0 {
                self.use_timeline(child.timeline);
            }
            let _ = writeln!(
                self.out,
                "#{}>c{}{}{}",
                child.tick - head.tick,
                lane(child.x),
                base36(child.width as u32),
                note_height(child.height),
            );
        }
    }
}

/// `@DIFF` value of WORLD'S END, the only difficulty that writes `@WEATTR`.
const WORLDS_END: i32 = 4;

/// A position as bar and tick within the bar, written `bar'tick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BarTick {
    bar: i32,
    tick: i64,
}

impl std::fmt::Display for BarTick {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}'{}", self.bar, self.tick)
    }
}

/// Splits `tick` into bar and offset under `signatures`, as the export does.
///
/// Bars start 4/4. A bar whose length rounds to zero ticks makes Margrete divide by zero; the
/// port writes offset 0 instead.
fn bar_tick(signatures: &[TimeSignature], tick: i32) -> BarTick {
    if tick == 0 {
        return BarTick { bar: 0, tick: 0 };
    }
    let (mut bar, mut start, mut ratio) = (0, 0, 1.0);
    for time_signature in signatures {
        let next = truncate(f64::from(time_signature.bar.wrapping_sub(bar).wrapping_mul(TICKS_PER_BAR)) * ratio).wrapping_add(start);
        if tick <= next {
            break;
        }
        ratio = f64::from(time_signature.numerator) / f64::from(time_signature.denominator);
        start = next;
        bar = time_signature.bar;
    }
    let offset = tick.wrapping_sub(start);
    let bar_ticks = i64::from(truncate(ratio * f64::from(TICKS_PER_BAR)));
    BarTick {
        bar: bar.wrapping_add(truncate(f64::from(offset) / f64::from(TICKS_PER_BAR) / ratio)),
        tick: i64::from(offset).checked_rem(bar_ticks).unwrap_or(0),
    }
}

/// Converts like `cvttsd2si`: truncates, and gives `i32::MIN` for NaN or out-of-range values.
pub(crate) fn truncate(value: f64) -> i32 {
    if value.is_nan() || value >= I32_LIMIT || value < -I32_LIMIT { i32::MIN } else { value as i32 }
}

/// One character for a lane: `0-9A-Za-z` for lanes -16..=45, `z` above.
fn lane(x: i32) -> char {
    let v = x.wrapping_add(LANE_BIAS) as u32;
    match v {
        0..=digit::NINE => char::from(b'0' + v as u8),
        digit::UPPERCASE_A..=digit::UPPERCASE_Z => char::from(b'A' + (v - digit::UPPERCASE_A) as u8),
        digit::LOWERCASE_A..=digit::LOWERCASE_Z => char::from(b'a' + (v - digit::LOWERCASE_A) as u8),
        _ => 'z',
    }
}

/// One base-36 digit, `0-9A-Z`, with `Z` for anything larger (and for negatives, read unsigned).
fn base36(v: u32) -> char {
    match v {
        0..=digit::NINE => char::from(b'0' + v as u8),
        digit::UPPERCASE_A..=digit::UPPERCASE_Z => char::from(b'A' + (v - digit::UPPERCASE_A) as u8),
        _ => 'Z',
    }
}

/// Two ASCII characters formatted without allocating a `String`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TwoChars(char, char);

impl std::fmt::Display for TwoChars {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(self.0)?;
        f.write_char(self.1)
    }
}

/// An AIR height as two base-36 digits.
fn note_height(h: i32) -> TwoChars {
    TwoChars(base36((h / HEIGHT_BASE) as u32), base36((h % HEIGHT_BASE) as u32))
}

/// The height of a cached point (truncated) as two base-36 digits.
fn height(p: &PathPoint) -> TwoChars {
    note_height((p.height * PATH_HEIGHT_UNIT) as i32)
}

/// The lane and width of a cached point, from its rounded edges.
fn edges(p: &PathPoint) -> TwoChars {
    let (left, right) = (p.left_lane(), p.right_lane());
    TwoChars(lane(left), base36(right.wrapping_sub(left) as u32))
}

/// `.ugc` colour code of an AIR-CRUSH or SLIDE `variation` (`FUN_14004b000`).
fn color_code(variation: u8) -> u32 {
    match variation {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 5,
        5 => 6,
        6 => 9,
        7 => 10,
        8 => 11,
        10 => 12,
        11 => 13,
        12 => 4,
        13 => 7,
        14 => 8,
        15 => 34,
        35 => 35,
        _ => 0,
    }
}

fn invert_flag(attribute: ExAttribute) -> char {
    if attribute == ExAttribute::Invert { 'I' } else { 'N' }
}

fn ex_tap_direction(d: Direction) -> char {
    match d {
        Direction::Down => 'D',
        Direction::Center => 'C',
        Direction::Left => 'L',
        Direction::Right => 'R',
        Direction::RotateLeft => 'A',
        Direction::RotateRight => 'W',
        Direction::InOut => 'I',
        Direction::OutIn => 'O',
        _ => 'U',
    }
}

fn flick_direction(d: Direction) -> char {
    match d {
        Direction::Left => 'L',
        Direction::Right => 'R',
        _ => 'A',
    }
}

fn air_direction(d: Direction) -> &'static str {
    match d {
        Direction::Down => "DC",
        Direction::UpLeft => "UL",
        Direction::UpRight => "UR",
        Direction::DownLeft => "DL",
        Direction::DownRight => "DR",
        _ => "UC",
    }
}

/// Strips one `\r` or `\n` from each end of a comment line, as the export does.
fn trim_line_end(line: &str) -> &str {
    let line = line.strip_prefix(['\r', '\n']).unwrap_or(line);
    line.strip_suffix(['\r', '\n']).unwrap_or(line)
}

#[cfg(test)]
mod tests {
    use chunithm_charting::model::ObjectId;

    use super::*;

    fn ts(bar: i32, numerator: i32, denominator: i32) -> TimeSignature {
        TimeSignature { id: ObjectId::new(), bar, numerator, denominator }
    }

    #[test]
    fn bar_tick_follows_time_signatures() {
        let signatures = [ts(0, 4, 4), ts(2, 3, 4)];
        assert_eq!(bar_tick(&signatures, 0).to_string(), "0'0");
        assert_eq!(bar_tick(&signatures, 1920 + 480).to_string(), "1'480");
        assert_eq!(bar_tick(&signatures, 3840).to_string(), "2'0");
        assert_eq!(bar_tick(&signatures, 3840 + 1440 + 10).to_string(), "3'10");
    }

    #[test]
    fn characters_cover_their_ranges() {
        assert_eq!([lane(-16), lane(-7), lane(-6), lane(19), lane(20), lane(45), lane(46)], ['0', '9', 'A', 'Z', 'a', 'z', 'z']);
        assert_eq!([base36(0), base36(35), base36(36), base36(u32::MAX)], ['0', 'Z', 'Z', 'Z']);
        assert_eq!(note_height(80).to_string(), "28");
    }

    #[test]
    fn comment_lines_lose_one_line_end() {
        assert_eq!(trim_line_end("\rab\r"), "ab");
        assert_eq!(trim_line_end("\r"), "");
    }
}
