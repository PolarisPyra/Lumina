//! Note archetypes and the small enums note fields store.
//!
//! Note archetype names follow one grammar:
//! `[Fake][Normal|Critical][Head|Tail][Tap|Flick|Trace|TraceFlick|Release]Note`,
//! `[Fake][Normal|Critical]TickNote`, `[Fake]DamageNote`, `[Fake]AnchorNote` and the
//! export-only `[Fake]TransientHidden[Damage]TickNote`. [`NoteType`] parses and builds them.

// Rust guideline compliant 2026-10-09

use std::fmt;

/// Bytes reserved for an archetype name; longer names still work.
const ARCHETYPE_NAME_CAPACITY: usize = 32;

/// Where a note sits in a slide.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Role {
    /// Not the first or last note of a slide.
    #[default]
    Single,
    /// The start of a slide.
    Head,
    /// The end of a slide.
    Tail,
}

/// What a note asks of the player.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Action {
    /// Tap.
    #[default]
    Tap,
    /// Tap and flick.
    Flick,
    /// Touch at the time; no tap needed.
    Trace,
    /// Touch and flick.
    TraceFlick,
    /// Release (slide ends only; a single release is legal but rare).
    Release,
    /// A slide tick, visible as a diamond.
    Tick,
    /// A note that must not be touched.
    Damage,
    /// An invisible slide control point.
    Anchor,
    /// An export-only judged tick attached to a slide.
    HiddenTick,
    /// An export-only damage tick attached to a damage slide.
    HiddenDamageTick,
}

impl Action {
    const fn name(self) -> &'static str {
        match self {
            Self::Tap => "Tap",
            Self::Flick => "Flick",
            Self::Trace => "Trace",
            Self::TraceFlick => "TraceFlick",
            Self::Release => "Release",
            Self::Tick => "Tick",
            Self::Damage => "Damage",
            Self::Anchor => "Anchor",
            Self::HiddenTick => "TransientHiddenTick",
            Self::HiddenDamageTick => "TransientHiddenDamageTick",
        }
    }

    /// Whether the action takes a Normal/Critical and Head/Tail prefix.
    const fn is_judged(self) -> bool {
        matches!(
            self,
            Self::Tap | Self::Flick | Self::Trace | Self::TraceFlick | Self::Release
        )
    }

    /// Whether the note shows a flick arrow.
    #[must_use]
    pub const fn is_flick(self) -> bool {
        matches!(self, Self::Flick | Self::TraceFlick)
    }

    /// Whether the note uses the slim trace body.
    #[must_use]
    pub const fn is_trace(self) -> bool {
        matches!(self, Self::Trace | Self::TraceFlick)
    }
}

/// The parsed archetype name of a note.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct NoteType {
    /// Drawn but never judged.
    pub fake: bool,
    /// Gold rather than the normal color.
    pub critical: bool,
    /// Place in a slide.
    pub role: Role,
    /// What the note asks of the player.
    pub action: Action,
}

impl NoteType {
    /// Parses an archetype name, or returns `None` when it does not name a note.
    #[must_use]
    pub fn parse(archetype: &str) -> Option<Self> {
        let mut rest = archetype.strip_suffix("Note")?;
        let mut note_type = Self::default();
        if let Some(r) = rest.strip_prefix("Fake") {
            note_type.fake = true;
            rest = r;
        }
        match rest {
            "Damage" => note_type.action = Action::Damage,
            "Anchor" => note_type.action = Action::Anchor,
            "TransientHiddenTick" => note_type.action = Action::HiddenTick,
            "TransientHiddenDamageTick" => note_type.action = Action::HiddenDamageTick,
            _ => {
                if let Some(r) = rest.strip_prefix("Normal") {
                    rest = r;
                } else {
                    let r = rest.strip_prefix("Critical")?;
                    note_type.critical = true;
                    rest = r;
                }
                if rest == "Tick" {
                    note_type.action = Action::Tick;
                    return Some(note_type);
                }
                if let Some(r) = rest.strip_prefix("Head") {
                    note_type.role = Role::Head;
                    rest = r;
                } else if let Some(r) = rest.strip_prefix("Tail") {
                    note_type.role = Role::Tail;
                    rest = r;
                }
                note_type.action = match rest {
                    "Tap" => Action::Tap,
                    "Flick" => Action::Flick,
                    "Trace" => Action::Trace,
                    "TraceFlick" => Action::TraceFlick,
                    "Release" => Action::Release,
                    _ => return None,
                };
            }
        }
        Some(note_type)
    }

    /// The archetype name level data stores for this type.
    #[must_use]
    pub fn archetype(self) -> String {
        let mut name = String::with_capacity(ARCHETYPE_NAME_CAPACITY);
        if self.fake {
            name.push_str("Fake");
        }
        if self.action.is_judged() || self.action == Action::Tick {
            name.push_str(if self.critical { "Critical" } else { "Normal" });
        }
        if self.action.is_judged() {
            match self.role {
                Role::Single => {}
                Role::Head => name.push_str("Head"),
                Role::Tail => name.push_str("Tail"),
            }
        }
        name.push_str(self.action.name());
        name.push_str("Note");
        name
    }

    /// Whether the export step generates notes of this type rather than the charter.
    #[must_use]
    pub const fn is_transient(self) -> bool {
        matches!(self.action, Action::HiddenTick | Action::HiddenDamageTick)
    }

    /// Whether the note is drawn (anchors and hidden ticks are not).
    #[must_use]
    pub const fn is_visible(self) -> bool {
        !matches!(
            self.action,
            Action::Anchor | Action::HiddenTick | Action::HiddenDamageTick
        )
    }
}

impl fmt::Display for NoteType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.archetype())
    }
}

macro_rules! value_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $value:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vmeta])* $variant = $value),+
        }

        impl $name {
            /// Every value in order.
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            /// The variant level data stores as `value`; unknown values read as the default.
            #[must_use]
            pub fn from_f64(value: f64) -> Self {
                $(if value == f64::from($value) { return Self::$variant; })+
                Self::default()
            }

            /// The value level data stores.
            #[must_use]
            pub const fn value(self) -> u8 {
                self as u8
            }

            /// The variant's name.
            #[must_use]
            pub const fn label(self) -> &'static str {
                match self { $(Self::$variant => stringify!($variant)),+ }
            }
        }
    };
}

value_enum! {
    /// The color theme of a note, connector or lane (`style`, `laneColor`).
    Style {
        /// The note kind's own colors.
        #[default]
        Default = 0,
        /// Gray.
        Neutral = 1,
        /// Red.
        Red = 2,
        /// Green.
        Green = 3,
        /// Blue.
        Blue = 4,
        /// Yellow.
        Yellow = 5,
        /// Purple.
        Purple = 6,
        /// Cyan.
        Cyan = 7,
        /// Black.
        Black = 8,
    }
}

value_enum! {
    /// Flick direction (`direction`).
    Direction {
        /// Upward, any angle.
        #[default]
        UpOmni = 0,
        /// Up and to the left.
        UpLeft = 1,
        /// Up and to the right.
        UpRight = 2,
        /// Downward, any angle.
        DownOmni = 3,
        /// Down and to the left.
        DownLeft = 4,
        /// Down and to the right.
        DownRight = 5,
    }
}

impl Direction {
    /// Whether the flick points down the stage.
    #[must_use]
    pub const fn is_down(self) -> bool {
        matches!(self, Self::DownOmni | Self::DownLeft | Self::DownRight)
    }

    /// Horizontal lean of the arrow: -1 left, 0 straight, 1 right.
    #[must_use]
    pub const fn lean(self) -> i8 {
        match self {
            Self::UpLeft | Self::DownLeft => -1,
            Self::UpRight | Self::DownRight => 1,
            Self::UpOmni | Self::DownOmni => 0,
        }
    }
}

value_enum! {
    /// Z layer of a guide connector (`segmentLayer`).
    Layer {
        /// Above other connectors.
        #[default]
        Top = 0,
        /// Below other connectors.
        Bottom = 1,
        /// Below the notes and the stage cover.
        Under = 2,
        /// Above everything.
        Over = 3,
    }
}

value_enum! {
    /// How a connector segment is drawn (`segmentPresentation`).
    Presentation {
        /// On the stage.
        #[default]
        Default = 0,
        /// Across the whole screen.
        FullScreen = 1,
    }
}

value_enum! {
    /// The sound a note plays when hit (`effectKind`).
    Effect {
        /// The note kind's own sound.
        #[default]
        Default = 0,
        /// Silent.
        None = 1,
        /// Normal tap.
        NormalizedBasic = 2,
        /// Normal flick.
        NormalizedFlick = 3,
        /// Normal trace.
        NormalizedTrace = 4,
        /// Normal tick.
        NormalizedTick = 5,
        /// Critical tap.
        CriticalBasic = 6,
        /// Critical flick.
        CriticalFlick = 7,
        /// Critical trace.
        CriticalTrace = 8,
        /// Critical tick.
        CriticalTick = 9,
        /// Damage.
        Damage = 10,
    }
}

value_enum! {
    /// How a timescale change reaches the next one (`transitionStyle`).
    Transition {
        /// Notes move at the eased speed; skips jump the field.
        #[default]
        Timescale = 0,
        /// Notes scroll at the destination speed; skips move them by distance.
        Scroll = 1,
    }
}

/// The number a [`Segment`] is stored as.
mod segment_kind {
    /// Plain kinds, one per base.
    pub const NORMAL: u8 = 1;
    pub const CRITICAL: u8 = 2;
    pub const DAMAGE: u8 = 3;
    /// Added to a plain or colored kind that is fake.
    pub const FAKE_OFFSET: u8 = 50;
    /// A colored kind is its plain kind times this, plus the color.
    pub const COLORED_BASE_STEP: u8 = 10;
    /// A guide is this plus its color.
    pub const GUIDE_OFFSET: u8 = 100;

    /// Colored kinds, from neutral to black.
    pub const COLORED_NORMAL_FIRST: u8 = 11;
    pub const COLORED_NORMAL_LAST: u8 = 18;
    pub const COLORED_CRITICAL_FIRST: u8 = 21;
    pub const COLORED_CRITICAL_LAST: u8 = 28;
    pub const COLORED_DAMAGE_FIRST: u8 = 31;
    pub const COLORED_DAMAGE_LAST: u8 = 38;
    pub const GUIDE_FIRST: u8 = 101;
    pub const GUIDE_LAST: u8 = 108;

    /// The fake forms of the plain and of the colored kinds.
    pub const FAKE_PLAIN_FIRST: u8 = 51;
    pub const FAKE_PLAIN_LAST: u8 = 53;
    pub const FAKE_COLORED_FIRST: u8 = 61;
    pub const FAKE_COLORED_LAST: u8 = 88;
}

/// The base kind of a connector segment, without color or fakeness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Base {
    /// No connector.
    None,
    /// A held slide.
    Normal,
    /// A held critical slide.
    Critical,
    /// A slide that must not be touched.
    Damage,
    /// A decorative guide line.
    Guide,
}

/// The connector kind after a note (`segmentKind`).
///
/// Encodes base kind, fakeness and color: 1–3 are normal, critical and damage; adding 50
/// makes them fake; 11–18, 21–28 and 31–38 are the colored forms (with fakes 50 higher), and
/// 101–108 are guides in the eight colors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Segment(pub u8);

impl Segment {
    /// No connector.
    pub const NONE: Self = Self(0);
    /// An active normal slide.
    pub const NORMAL: Self = Self(1);
    /// An active critical slide.
    pub const CRITICAL: Self = Self(2);
    /// A damage slide.
    pub const DAMAGE: Self = Self(3);

    /// The kind stored as `value`; values outside `0..=255` read as none.
    #[must_use]
    pub fn from_f64(value: f64) -> Self {
        if (0.0..=255.0).contains(&value) && value.fract() == 0.0 {
            Self(value as u8)
        } else {
            Self::NONE
        }
    }

    /// Builds a kind from its parts; guides ignore `fake`, and plain guides are neutral.
    #[must_use]
    pub const fn new(base: Base, fake: bool, style: Style) -> Self {
        let fake = if fake { segment_kind::FAKE_OFFSET } else { 0 };
        let style = style as u8;
        match base {
            Base::None => Self(0),
            Base::Guide => Self(segment_kind::GUIDE_OFFSET + if style == 0 { 1 } else { style }),
            Base::Normal | Base::Critical | Base::Damage => {
                let index = match base {
                    Base::Normal => segment_kind::NORMAL,
                    Base::Critical => segment_kind::CRITICAL,
                    _ => segment_kind::DAMAGE,
                };
                if style == 0 {
                    Self(index + fake)
                } else {
                    Self(index * segment_kind::COLORED_BASE_STEP + style + fake)
                }
            }
        }
    }

    /// The base kind; unknown values read as none.
    #[must_use]
    pub const fn base(self) -> Base {
        match self.unfaked() {
            segment_kind::NORMAL | segment_kind::COLORED_NORMAL_FIRST..=segment_kind::COLORED_NORMAL_LAST => Base::Normal,
            segment_kind::CRITICAL | segment_kind::COLORED_CRITICAL_FIRST..=segment_kind::COLORED_CRITICAL_LAST => Base::Critical,
            segment_kind::DAMAGE | segment_kind::COLORED_DAMAGE_FIRST..=segment_kind::COLORED_DAMAGE_LAST => Base::Damage,
            segment_kind::GUIDE_FIRST..=segment_kind::GUIDE_LAST => Base::Guide,
            _ => Base::None,
        }
    }

    const fn unfaked(self) -> u8 {
        match self.0 {
            segment_kind::FAKE_PLAIN_FIRST..=segment_kind::FAKE_PLAIN_LAST
            | segment_kind::FAKE_COLORED_FIRST..=segment_kind::FAKE_COLORED_LAST => self.0 - segment_kind::FAKE_OFFSET,
            v => v,
        }
    }

    /// Whether the segment is drawn but not judged.
    #[must_use]
    pub const fn is_fake(self) -> bool {
        matches!(
            self.0,
            segment_kind::FAKE_PLAIN_FIRST..=segment_kind::FAKE_PLAIN_LAST
                | segment_kind::FAKE_COLORED_FIRST..=segment_kind::FAKE_COLORED_LAST
        )
    }

    /// Whether the segment is a held slide (judged unless fake).
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self.base(), Base::Normal | Base::Critical)
    }

    /// The color.
    #[must_use]
    pub const fn style(self) -> Style {
        let v = self.unfaked();
        let index = match v {
            segment_kind::COLORED_NORMAL_FIRST..=segment_kind::COLORED_DAMAGE_LAST => v % segment_kind::COLORED_BASE_STEP,
            segment_kind::GUIDE_FIRST..=segment_kind::GUIDE_LAST => v - segment_kind::GUIDE_OFFSET,
            _ => 0,
        };
        match index {
            1 => Style::Neutral,
            2 => Style::Red,
            3 => Style::Green,
            4 => Style::Blue,
            5 => Style::Yellow,
            6 => Style::Purple,
            7 => Style::Cyan,
            8 => Style::Black,
            _ => Style::Default,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_reference_archetype() {
        let names = [
            "NormalTapNote",
            "CriticalHeadTraceFlickNote",
            "FakeNormalTailReleaseNote",
            "CriticalTickNote",
            "DamageNote",
            "FakeAnchorNote",
            "TransientHiddenTickNote",
            "FakeTransientHiddenDamageTickNote",
            "NormalHeadFlickNote",
            "CriticalTailTapNote",
        ];
        for name in names {
            let note_type = NoteType::parse(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(note_type.archetype(), name);
        }
        assert_eq!(NoteType::parse("Connector"), None);
        assert_eq!(NoteType::parse("NormalNote"), None);
        assert_eq!(NoteType::parse("HeadTapNote"), None);
    }

    #[test]
    fn decodes_segments() {
        assert_eq!(Segment(1).base(), Base::Normal);
        assert_eq!(Segment(52).base(), Base::Critical);
        assert!(Segment(52).is_fake());
        assert_eq!(Segment(37).style(), Style::Cyan);
        assert_eq!(Segment(87).base(), Base::Damage);
        assert_eq!(Segment(105).base(), Base::Guide);
        assert_eq!(Segment(105).style(), Style::Yellow);
        for value in [0, 1, 2, 3, 51, 52, 53, 11, 18, 28, 38, 61, 78, 88, 101, 108] {
            let s = Segment(value);
            assert_eq!(Segment::new(s.base(), s.is_fake(), s.style()), s, "{value}");
        }
    }
}
