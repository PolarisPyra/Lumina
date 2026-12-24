//! The judgment timing of the game: `App/bin/JudgeTiming.ini` and the variants skills switch to.
//!
//! Every value is in 60 fps frames unless noted. Negative is before the note. The game reads the
//! file at `chusanApp.exe:0xc6d000` and uses its own built-in value for each key that is missing;
//! [`JudgeTiming::default`] holds those values.

use std::collections::BTreeMap;
use std::path::Path;

use crate::ini::IniFile;
use crate::xml::{extract_nested_tag, extract_tag, parse_trailing_u32};

/// Lanes of the field, and the number of note widths with their own slide and flick values.
pub const LANE_COUNT: usize = 16;

/// Limits of the five judgment tiers on one side of a note.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TierLimits {
    pub miss: f32,
    pub attack: f32,
    pub justice: f32,
    pub justice_critical: f32,
    pub justice_heaven: f32,
}

impl TierLimits {
    const fn new(miss: f32, attack: f32, justice: f32, justice_critical: f32, justice_heaven: f32) -> Self {
        Self { miss, attack, justice, justice_critical, justice_heaven }
    }

    /// The same limits on the other side of the note.
    const fn mirrored(self) -> Self {
        Self::new(-self.miss, -self.attack, -self.justice, -self.justice_critical, -self.justice_heaven)
    }
}

/// The window of a note that is hit once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoteWindow {
    /// Shorten the window where it meets the window of the next note on the same lane.
    pub cut: bool,
    /// Give every lane of the note its shortest cut.
    pub minimalize: bool,
    pub fast: TierLimits,
    pub late: TierLimits,
    /// The part before the note that a cut never removes.
    pub fast_fixed: f32,
    /// The part after the note that a cut never removes.
    pub late_fixed: f32,
}

impl NoteWindow {
    const fn symmetric(cut: bool, minimalize: bool, late: TierLimits, late_fixed: f32) -> Self {
        Self { cut, minimalize, fast: late.mirrored(), late, fast_fixed: -late_fixed, late_fixed }
    }
}

/// How long a held note may be released before its next tick loses each tier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReleaseLimits {
    pub justice_heaven: f32,
    pub justice_critical: f32,
    pub justice: f32,
    pub attack: f32,
}

/// `[KEEP]`: HOLD and SLIDE bodies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeepTiming {
    pub offset: f32,
    /// When the sound of a step is decided, before the step.
    pub sound_effect_offset: f32,
    pub release: ReleaseLimits,
}

/// `[MINE]`: damage notes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MineTiming {
    pub offset: f32,
    pub begin: f32,
    pub end: f32,
    /// Frames of touching inside `begin..end` that set the mine off.
    pub touch_limit: f32,
}

/// `[SLIDE.nn]`: where and when a SLIDE of one width takes a touch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideArea {
    /// Lanes covered, spread around the middle of the note.
    pub width: f32,
    pub trigger_fast: f32,
    pub area_fast: f32,
    pub area_late: f32,
    pub trigger_late: f32,
}

/// `[AIR]`: the AIR sensors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirSensorTiming {
    pub offset: f32,
    /// Samples looked back on to find a sensor that is stuck on.
    pub disable_log: i32,
    /// Lit samples in that span that switch the sensor off.
    pub disable_limit: i32,
}

/// `[AIRHOLD]`: AIR-HOLD and AIR-SLIDE bodies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirHoldTiming {
    pub offset: f32,
    /// Highest hand that keeps the hold.
    pub height_up: i32,
    /// Lowest hand that keeps the hold.
    pub height_down: i32,
    pub release: ReleaseLimits,
}

/// How far the hand has to move for an AIR input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AirMotion {
    /// Samples the movement is summed over.
    pub log: i32,
    pub height_absolute: i32,
    pub height_up: i32,
    pub height_down: i32,
}

/// `[AIR.name]`: the window of one kind of AIR input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AirWindow {
    pub offset: f32,
    /// `[AIR.LADDER]` has no movement of its own and uses the one of `[AIR.ACTION]`.
    pub motion: Option<AirMotion>,
    pub fast: TierLimits,
    pub late: TierLimits,
}

/// The kinds of AIR input, in the game's order (`0x195ab9c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirInputKind {
    /// Upward AIR on a HOLD or SLIDE.
    KeepUp,
    KeepDown,
    /// Upward AIR on a TAP, ExTAP or mine.
    TapUp,
    TapDown,
    FlickUp,
    FlickDown,
    Action,
    /// Steps of an AIR ladder (AIR-CRUSH).
    Ladder,
}

impl AirInputKind {
    pub const COUNT: usize = 8;
    /// Every kind with its section name.
    const SECTIONS: [(Self, &'static str); Self::COUNT] = [
        (Self::KeepUp, "AIR.KEEPUP"),
        (Self::KeepDown, "AIR.KEEPDOWN"),
        (Self::TapUp, "AIR.TAPUP"),
        (Self::TapDown, "AIR.TAPDOWN"),
        (Self::FlickUp, "AIR.FLICKUP"),
        (Self::FlickDown, "AIR.FLICKDOWN"),
        (Self::Action, "AIR.ACTION"),
        (Self::Ladder, "AIR.LADDER"),
    ];
}

/// `[FLICK.nn]`: the swipe of a FLICK of one width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlickArea {
    /// Lanes watched, spread around the middle of the note.
    pub width: i32,
    /// Lanes the finger has to travel.
    pub travel: f32,
}

/// `[OFFSET]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimingOffsets {
    pub music: f32,
    pub draw: f32,
    /// Read by the game but used nowhere in play.
    pub judge: f32,
    pub answer: f32,
    pub autoplay: f32,
}

/// Everything `JudgeTiming.ini` holds.
#[derive(Debug, Clone, PartialEq)]
pub struct JudgeTiming {
    /// TAP on BASIC and ADVANCED.
    pub tap_easy: NoteWindow,
    /// TAP on EXPERT and up.
    pub tap_hard: NoteWindow,
    pub extended_tap_easy: NoteWindow,
    pub extended_tap_hard: NoteWindow,
    pub flick_tap: NoteWindow,
    pub flick_slash: NoteWindow,
    pub mine_window: NoteWindow,
    pub keep: KeepTiming,
    pub mine: MineTiming,
    /// By note width, `1` first.
    pub slide: [SlideArea; LANE_COUNT],
    pub air: AirSensorTiming,
    pub air_hold: AirHoldTiming,
    /// By [`AirInputKind`].
    pub air_windows: [AirWindow; AirInputKind::COUNT],
    /// By note width, `1` first.
    pub flick: [FlickArea; LANE_COUNT],
    pub offsets: TimingOffsets,
}

/// The built-in values of `chusanApp.exe:0x1d0d92c`.
impl Default for JudgeTiming {
    fn default() -> Self {
        let tap = |outer: f32| NoteWindow::symmetric(true, true, TierLimits::new(outer, outer, 4.0, 2.0, 0.5), 2.0);
        let extended = |outer: f32| NoteWindow::symmetric(true, true, TierLimits::new(outer, outer, outer, outer, 2.0), 2.0);
        let motion = Some(AirMotion { log: 6, height_absolute: 25, height_up: 999, height_down: 999 });
        let even = TierLimits::new(16.0, 16.0, 11.0, 6.0, 6.0);
        let upward_fast = TierLimits::new(-10.0, -10.0, -5.0, 0.0, 0.0);
        let late = TierLimits::new(19.0, 19.0, 14.0, 9.0, 9.0);
        let upward = AirWindow { offset: 0.0, motion, fast: upward_fast, late };
        let downward = AirWindow { offset: 0.0, motion, fast: even.mirrored(), late: even };
        let ladder = TierLimits::new(16.0, 16.0, 16.0, 16.0, 16.0);
        Self {
            tap_easy: tap(6.0),
            tap_hard: tap(5.0),
            extended_tap_easy: extended(6.0),
            extended_tap_hard: extended(5.0),
            flick_tap: NoteWindow::symmetric(true, true, TierLimits::new(5.0, 5.0, 5.0, 2.0, 2.0), 2.0),
            flick_slash: NoteWindow::symmetric(true, true, TierLimits::new(10.0, 10.0, 10.0, 5.0, 5.0), 999.0),
            mine_window: NoteWindow::symmetric(false, false, TierLimits::new(0.0, 0.0, 0.0, 0.0, 0.0), 0.0),
            keep: KeepTiming {
                offset: -0.5,
                sound_effect_offset: -2.0,
                release: ReleaseLimits { justice_heaven: 3.0, justice_critical: 3.0, justice: 6.0, attack: 9.0 },
            },
            mine: MineTiming { offset: 0.0, begin: -2.1, end: 1.0, touch_limit: 2.1 },
            slide: std::array::from_fn(|index| {
                /// The narrowest notes cover slightly less than their width.
                const NARROW: [f32; 3] = [1.9, 2.9, 3.9];
                SlideArea {
                    width: NARROW.get(index).copied().unwrap_or(index as f32 + 1.0),
                    trigger_fast: -9.0,
                    area_fast: -3.0,
                    area_late: 3.0,
                    trigger_late: 9.0,
                }
            }),
            air: AirSensorTiming { offset: 0.0, disable_log: 15, disable_limit: 14 },
            air_hold: AirHoldTiming {
                offset: -0.5,
                height_up: 205,
                height_down: 75,
                release: ReleaseLimits { justice_heaven: 1.0, justice_critical: 12.0, justice: 24.0, attack: 36.0 },
            },
            air_windows: [
                upward,
                downward,
                upward,
                downward,
                AirWindow { late: TierLimits::new(22.0, 22.0, 17.0, 12.0, 12.0), ..upward },
                AirWindow { late, ..downward },
                downward,
                AirWindow { offset: 0.0, motion: None, fast: ladder.mirrored(), late: ladder },
            ],
            flick: std::array::from_fn(|index| {
                const TRAVEL: [f32; LANE_COUNT] = [0.5, 0.625, 0.7, 1.0, 1.0, 1.0, 1.0, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5, 1.5];
                const WIDTH: [i32; LANE_COUNT] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 16];
                FlickArea { width: WIDTH[index], travel: TRAVEL[index] }
            }),
            offsets: TimingOffsets { music: 0.0, draw: 0.0, judge: 0.0, answer: -1.0, autoplay: -0.5 },
        }
    }
}

impl JudgeTiming {
    /// Reads one `.ini` file; `None` when it cannot be opened.
    #[must_use]
    pub fn read(path: &Path) -> Option<Self> {
        Some(Self::parse(&std::fs::read(path).ok()?))
    }

    /// Reads the text of a `JudgeTiming.ini`.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Self {
        let ini = IniFile::parse(bytes);
        let mut timing = Self::default();
        for (section, window) in [
            ("TAP.EASY", &mut timing.tap_easy),
            ("TAP.HARD", &mut timing.tap_hard),
            ("EXT.EASY", &mut timing.extended_tap_easy),
            ("EXT.HARD", &mut timing.extended_tap_hard),
            ("FLICK.TAP", &mut timing.flick_tap),
            ("FLICK.SLASH", &mut timing.flick_slash),
            ("MINE", &mut timing.mine_window),
        ] {
            let section = Section { ini: &ini, name: section };
            section.flag("CUT", &mut window.cut);
            section.flag("MINIMALIZE", &mut window.minimalize);
            section.tiers("FAST", &mut window.fast);
            section.tiers("LATE", &mut window.late);
            section.decimal("FAST_FIX", &mut window.fast_fixed);
            section.decimal("LATE_FIX", &mut window.late_fixed);
        }
        let keep = Section { ini: &ini, name: "KEEP" };
        keep.decimal("OFFSET", &mut timing.keep.offset);
        keep.decimal("SEOFFSET", &mut timing.keep.sound_effect_offset);
        keep.release(&mut timing.keep.release);
        let mine = Section { ini: &ini, name: "MINE" };
        mine.decimal("OFFSET", &mut timing.mine.offset);
        mine.decimal("IN", &mut timing.mine.begin);
        mine.decimal("OUT", &mut timing.mine.end);
        mine.decimal("NG", &mut timing.mine.touch_limit);
        for (width, area) in (1..).zip(&mut timing.slide) {
            let name = format!("SLIDE.{width:02}");
            let section = Section { ini: &ini, name: &name };
            section.decimal("WIDTH", &mut area.width);
            section.decimal("TRIG_FAST", &mut area.trigger_fast);
            section.decimal("AREA_FAST", &mut area.area_fast);
            section.decimal("AREA_LATE", &mut area.area_late);
            section.decimal("TRIG_LATE", &mut area.trigger_late);
        }
        let air = Section { ini: &ini, name: "AIR" };
        air.decimal("OFFSET", &mut timing.air.offset);
        air.integer("DIS_LOG", &mut timing.air.disable_log);
        air.integer("DIS_LIMIT", &mut timing.air.disable_limit);
        let air_hold = Section { ini: &ini, name: "AIRHOLD" };
        air_hold.decimal("OFFSET", &mut timing.air_hold.offset);
        air_hold.integer("HEIGHT_UP", &mut timing.air_hold.height_up);
        air_hold.integer("HEIGHT_DOWN", &mut timing.air_hold.height_down);
        air_hold.release(&mut timing.air_hold.release);
        for (kind, name) in AirInputKind::SECTIONS {
            let section = Section { ini: &ini, name };
            let window = &mut timing.air_windows[kind as usize];
            section.decimal("OFFSET", &mut window.offset);
            if let Some(motion) = &mut window.motion {
                section.integer("LOG", &mut motion.log);
                section.integer("HEIGHT_ABS", &mut motion.height_absolute);
                section.integer("HEIGHT_UP", &mut motion.height_up);
                section.integer("HEIGHT_DOWN", &mut motion.height_down);
            }
            section.tiers("FAST", &mut window.fast);
            section.tiers("LATE", &mut window.late);
        }
        for (width, area) in (1..).zip(&mut timing.flick) {
            let name = format!("FLICK.{width:02}");
            let section = Section { ini: &ini, name: &name };
            section.integer("WIDTH", &mut area.width);
            section.decimal("WIDTH_MOVE", &mut area.travel);
        }
        let offsets = Section { ini: &ini, name: "OFFSET" };
        offsets.decimal("MUSIC", &mut timing.offsets.music);
        offsets.decimal("DRAW", &mut timing.offsets.draw);
        offsets.decimal("JUDGE", &mut timing.offsets.judge);
        offsets.decimal("ANSWER", &mut timing.offsets.answer);
        offsets.decimal("AUTOPLAY", &mut timing.offsets.autoplay);
        timing
    }

    #[must_use]
    pub const fn air_window(&self, kind: AirInputKind) -> &AirWindow {
        &self.air_windows[kind as usize]
    }

    /// The slide area of a note `width` lanes wide.
    #[must_use]
    pub fn slide_area(&self, width: usize) -> &SlideArea {
        &self.slide[width.clamp(1, LANE_COUNT) - 1]
    }

    /// The flick area of a note `width` lanes wide.
    #[must_use]
    pub fn flick_area(&self, width: usize) -> &FlickArea {
        &self.flick[width.clamp(1, LANE_COUNT) - 1]
    }
}

/// One section of the file; a key that is missing leaves the built-in value.
struct Section<'a> {
    ini: &'a IniFile,
    name: &'a str,
}

impl Section<'_> {
    fn decimal(&self, key: &str, value: &mut f32) {
        if let Some(read) = self.ini.decimal(self.name, key) {
            *value = read;
        }
    }

    fn integer(&self, key: &str, value: &mut i32) {
        if let Some(read) = self.ini.integer(self.name, key) {
            *value = read;
        }
    }

    fn flag(&self, key: &str, value: &mut bool) {
        if let Some(read) = self.ini.integer(self.name, key) {
            *value = read == 1;
        }
    }

    fn tiers(&self, side: &str, limits: &mut TierLimits) {
        self.decimal(&format!("{side}_MIS"), &mut limits.miss);
        self.decimal(&format!("{side}_ATK"), &mut limits.attack);
        self.decimal(&format!("{side}_JUS"), &mut limits.justice);
        self.decimal(&format!("{side}_JCR"), &mut limits.justice_critical);
        self.decimal(&format!("{side}_JHV"), &mut limits.justice_heaven);
    }

    fn release(&self, limits: &mut ReleaseLimits) {
        self.decimal("KEEP_JHV", &mut limits.justice_heaven);
        self.decimal("KEEP_JCR", &mut limits.justice_critical);
        self.decimal("KEEP_JUS", &mut limits.justice);
        self.decimal("KEEP_ATK", &mut limits.attack);
    }
}

/// Adds the `iniFile` entries of `pack`, the timings a skill can switch to, by their ID.
pub(crate) fn scan_judge_timing_variants(pack: &Path, out: &mut BTreeMap<u32, JudgeTiming>) {
    let Ok(entries) = std::fs::read_dir(pack.join("iniFile")) else { return };
    for entry in entries.flatten() {
        let directory = entry.path();
        let Ok(xml) = std::fs::read_to_string(directory.join("IniFile.xml")) else { continue };
        let Some(relative) = extract_nested_tag(&xml, "iniFile", "path") else { continue };
        let Some(timing) = JudgeTiming::read(&directory.join(relative)) else { continue };
        let number = extract_nested_tag(&xml, "name", "id")
            .and_then(|id| id.parse().ok())
            .unwrap_or_else(|| parse_trailing_u32(extract_tag(&xml, "dataName").unwrap_or_default()));
        out.insert(number, timing);
    }
}

#[cfg(test)]
mod tests;
