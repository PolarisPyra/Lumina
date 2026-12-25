//! Canonical CHUNITHM note types, attributes, string-table enums, and [`Note`] tree nodes.

use crate::id::ObjectId;
use crate::time::Tick;

/// Declares a fieldless enum stored as a signed byte in `.mgxc`, with lossless conversions.
macro_rules! byte_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $value:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)+
        }

        impl $name {
            /// Every variant, in declared order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// Returns the on-disk byte value.
            #[must_use]
            pub const fn to_raw(self) -> i8 {
                match self { $(Self::$variant => $value,)+ }
            }

            /// Parses an on-disk byte value.
            #[must_use]
            pub const fn from_raw(raw: i8) -> Option<Self> {
                match raw { $($value => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

byte_enum! {
    /// The kind of a note (`.mgxc` note `type` byte, plus CHUNITHM-native `ASO` and `HHD`/`HHX`).
    NoteKind {
        /// TAP (`TAP`, internal type `0`).
        Tap = 1,
        /// ExTAP (`CHR`, internal type `4`, critical tap with background effect).
        ExTap = 2,
        /// FLICK (`FLK`, internal type `3`).
        Flick = 3,
        /// DAMAGE (`MNE`, internal type `6`).
        Damage = 4,
        /// HOLD (`HLD`/`HXD`, internal type `1`); begin and end are separate records.
        Hold = 5,
        /// SLIDE (`SLD`/`SLC`/`SXD`/`SXC`, internal type `2`); begin, steps, controls and end.
        Slide = 6,
        /// AIR arrow (`AIR`/`AUL`/`AUR`/`ADW`/`ADL`/`ADR`, internal types `5`/`11`).
        Air = 7,
        /// AIR-HOLD (`AHD`/`AHX`, internal type `7`).
        AirHold = 8,
        /// AIR-SLIDE (`ASD`/`ASC`/`ASX`, internal type `8`).
        AirSlide = 9,
        /// AIR-CRUSH / AIR-LADDER (`ALD`, internal type `9`).
        AirCrush = 10,
        /// Click-sound marker (`CLK`, no judgment).
        Click = 11,
        /// Reserved; never created by the editor. Legacy UMIGURI `T` notes (`FUN_140060b10`).
        Reserved12 = 12,
        /// Reserved; never created by the editor. Accepted as a root note (`FUN_140060b10`).
        Reserved13 = 13,
        /// AIR-STRING / AIR-STRIKE (`ASO`, internal type `10`, WORLD'S END / undocumented).
        AirString = 14,
        /// HEAVEN HOLD (`HHD`/`HHX`, internal type `13`, WORLD'S END / undocumented).
        HeavenHold = 15,
    }
}

byte_enum! {
    /// The role of a record inside a long note (`.mgxc` `long_attribute` byte).
    LongAttribute {
        /// Not part of a long note.
        None = 0,
        /// First point of a long note.
        Begin = 1,
        /// Intermediate judged point (SLIDE step, AIR-* action point).
        Step = 2,
        /// Intermediate unjudged control point (`SLC`, `ASC` relay without action).
        Control = 3,
        /// Curve control point (Bezier handle).
        CurveControl = 4,
        /// Last point (judged).
        End = 5,
        /// Last point without an action (`AHX`, `ASC`/`ASX` end without action).
        EndNoAction = 6,
    }
}

byte_enum! {
    /// Direction of AIR arrows, FLICK autoplay effects and ExTAP background effects.
    Direction {
        /// No direction.
        None = 0,
        /// Automatic (FLICK).
        Auto = 1,
        /// Up.
        Up = 2,
        /// Down.
        Down = 3,
        /// Center.
        Center = 4,
        /// Left.
        Left = 5,
        /// Right.
        Right = 6,
        /// Up-left.
        UpLeft = 7,
        /// Up-right.
        UpRight = 8,
        /// Down-left.
        DownLeft = 9,
        /// Down-right.
        DownRight = 10,
        /// Rotate counter-clockwise.
        RotateLeft = 11,
        /// Rotate clockwise.
        RotateRight = 12,
        /// In-out.
        InOut = 13,
        /// Out-in.
        OutIn = 14,
    }
}

byte_enum! {
    /// Extra attribute (`.mgxc` `ex_attribute` byte); meaning depends on the note kind.
    ExAttribute {
        /// No attribute.
        None = 0,
        /// Inverted colour (AIR / AIR-HOLD / AIR-SLIDE).
        Invert = 1,
        /// The long-note end has a note.
        HasNote = 2,
        /// ExTAP judgement on a HOLD / SLIDE / HEAVEN-HOLD head (`HXD`/`HHX`/`SXD`/`SXC`).
        ExJudge = 3,
        /// AIR-CRUSH Y axis (`AxisY`).
        AxisY = 4,
        /// AIR-CRUSH Z axis (`AxisZ`).
        AxisZ = 5,
        /// AIR-CRUSH camera-facing trace (`Trace`).
        Trace = 6,
    }
}

/// ExTAP / Ex-Hold / Ex-Slide background effect direction (`chusanApp.exe:0x01c75ef0`).
///
/// Exact 8-entry table in `chusanApp.exe`:
/// `0=UP, 1=DW, 2=CE, 3=RC, 4=LC, 5=RS, 6=LS, 7=BS`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ExDirection {
    /// `UP` (0).
    #[default]
    Up = 0,
    /// `DW` (1).
    Down = 1,
    /// `CE` (2).
    Center = 2,
    /// `RC` (3, rotate clockwise).
    RotateRight = 3,
    /// `LC` (4, rotate counter-clockwise).
    RotateLeft = 4,
    /// `RS` (5, right slide).
    Right = 5,
    /// `LS` (6, left slide).
    Left = 6,
    /// `BS` (7, both-sides / in-out).
    InOut = 7,
}

impl ExDirection {
    /// Parses a `.c2s` Ex direction token (`0x01c75ef0`).
    #[must_use]
    pub fn from_c2s_str(code: &str) -> Self {
        match code {
            "DW" => Self::Down,
            "CE" => Self::Center,
            "RC" => Self::RotateRight,
            "LC" => Self::RotateLeft,
            "RS" => Self::Right,
            "LS" => Self::Left,
            "BS" => Self::InOut,
            _ => Self::Up,
        }
    }

    /// Formats as a `.c2s` token (`0x01c75ef0`).
    #[must_use]
    pub const fn to_c2s_str(self) -> &'static str {
        match self {
            Self::Up => "UP",
            Self::Down => "DW",
            Self::Center => "CE",
            Self::RotateRight => "RC",
            Self::RotateLeft => "LC",
            Self::Right => "RS",
            Self::Left => "LS",
            Self::InOut => "BS",
        }
    }

    /// Converts to the general [`Direction`] enum.
    #[must_use]
    pub const fn to_direction(self) -> Direction {
        match self {
            Self::Up => Direction::Up,
            Self::Down => Direction::Down,
            Self::Center => Direction::Center,
            Self::RotateRight => Direction::RotateRight,
            Self::RotateLeft => Direction::RotateLeft,
            Self::Right => Direction::Right,
            Self::Left => Direction::Left,
            Self::InOut => Direction::InOut,
        }
    }

    /// Converts from a general [`Direction`] enum, defaulting unknown variants to `Up`.
    #[must_use]
    pub const fn from_direction(direction: Direction) -> Self {
        match direction {
            Direction::Down => Self::Down,
            Direction::Center => Self::Center,
            Direction::RotateRight => Self::RotateRight,
            Direction::RotateLeft => Self::RotateLeft,
            Direction::Right => Self::Right,
            Direction::Left => Self::Left,
            Direction::InOut => Self::InOut,
            _ => Self::Up,
        }
    }
}

/// Explicit AIR / AIR-HOLD / AIR-SLIDE color override (`chusanApp.exe:0x01c75f10`).
///
/// Exact 3-entry table: `0=DEF, 1=GRN, 2=PNK`.
/// Preserving explicit `Green` / `Pink` separately from `Default` avoids collapsing e.g.
/// `AIR ... GRN` into `AIR ... DEF` on `.c2s` round-trips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AirColor {
    /// `DEF` (0): green for UP AIR / AIR-HOLD / AIR-SLIDE, pink for DOWN AIR.
    #[default]
    Default = 0,
    /// `GRN` (1): explicit green (inverts DOWN AIR).
    Green = 1,
    /// `PNK` (2): explicit pink (inverts UP AIR, AIR-HOLD, AIR-SLIDE).
    Pink = 2,
}

impl AirColor {
    /// Parses a `.c2s` AIR color token (`0x01c75f10`), also accepting legacy `INV` for compat.
    #[must_use]
    pub fn from_c2s_str(code: &str, is_down: bool) -> Self {
        match code {
            "GRN" => Self::Green,
            "PNK" => Self::Pink,
            "INV" => {
                if is_down {
                    Self::Green
                } else {
                    Self::Pink
                }
            }
            _ => Self::Default,
        }
    }

    /// Formats as a `.c2s` token (`0x01c75f10`).
    #[must_use]
    pub const fn to_c2s_str(self) -> &'static str {
        match self {
            Self::Default => "DEF",
            Self::Green => "GRN",
            Self::Pink => "PNK",
        }
    }

    /// Whether this color inverts the note's default color (`UP`/`AHD`/`ASD` default green,
    /// `DOWN` defaults pink).
    #[must_use]
    pub const fn is_inverted(self, is_down: bool) -> bool {
        match self {
            Self::Default => false,
            Self::Green => is_down,
            Self::Pink => !is_down,
        }
    }
}

/// AIR-CRUSH (`ALD`) / AIR-STRING (`ASO`) color table (`chusanApp.exe:0x01c75f20`).
///
/// Exact 16-entry table:
/// `0=DEF, 1=RED, 2=ORN, 3=YEL, 4=LIM, 5=GRN, 6=AQA, 7=CYN, 8=DGR, 9=BLU, 10=PPL, 11=VLT, 12=PNK, 13=GRY, 14=BLK, 15=NON`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AirCrushColor {
    #[default]
    Default = 0,
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Lime = 4,
    Green = 5,
    Aqua = 6,
    Cyan = 7,
    DeepGreen = 8,
    Blue = 9,
    Purple = 10,
    Violet = 11,
    Pink = 12,
    Grey = 13,
    Black = 14,
    None = 15,
}

impl AirCrushColor {
    /// Parses a `.c2s` `ALD`/`ASO` color token (`0x01c75f20`).
    #[must_use]
    pub fn from_c2s_str(code: &str) -> Self {
        match code {
            "RED" => Self::Red,
            "ORN" => Self::Orange,
            "YEL" => Self::Yellow,
            "LIM" => Self::Lime,
            "GRN" => Self::Green,
            "AQA" => Self::Aqua,
            "CYN" => Self::Cyan,
            "DGR" => Self::DeepGreen,
            "BLU" => Self::Blue,
            "PPL" => Self::Purple,
            "VLT" => Self::Violet,
            "PNK" => Self::Pink,
            "GRY" => Self::Grey,
            "BLK" => Self::Black,
            "NON" => Self::None,
            _ => Self::Default,
        }
    }

    /// Formats as a `.c2s` token (`0x01c75f20`).
    #[must_use]
    pub const fn to_c2s_str(self) -> &'static str {
        match self {
            Self::Default => "DEF",
            Self::Red => "RED",
            Self::Orange => "ORN",
            Self::Yellow => "YEL",
            Self::Lime => "LIM",
            Self::Green => "GRN",
            Self::Aqua => "AQA",
            Self::Cyan => "CYN",
            Self::DeepGreen => "DGR",
            Self::Blue => "BLU",
            Self::Purple => "PPL",
            Self::Violet => "VLT",
            Self::Pink => "PNK",
            Self::Grey => "GRY",
            Self::Black => "BLK",
            Self::None => "NON",
        }
    }

    /// Converts to the `.mgxc` `Note::variation` byte (`CRUSH_COLOUR_NONE = 35` for `None`).
    #[must_use]
    pub const fn to_variation_byte(self) -> u8 {
        match self {
            Self::None => CRUSH_COLOUR_NONE,
            other => other as u8,
        }
    }

    /// Converts from a `.mgxc` `Note::variation` byte.
    #[must_use]
    pub const fn from_variation_byte(byte: u8) -> Self {
        match byte {
            1 => Self::Red,
            2 => Self::Orange,
            3 => Self::Yellow,
            4 => Self::Lime,
            5 => Self::Green,
            6 => Self::Aqua,
            7 => Self::Cyan,
            8 => Self::DeepGreen,
            9 => Self::Blue,
            10 => Self::Purple,
            11 => Self::Violet,
            12 => Self::Pink,
            13 => Self::Grey,
            14 => Self::Black,
            CRUSH_COLOUR_NONE | 15 => Self::None,
            _ => Self::Default,
        }
    }
}

/// Axis orientation for AIR-CRUSH (`ALD`) trace ribbons (`chusanApp.exe:0x01c75f60`).
///
/// Exact 4-entry table: `0=DEF, 1=AxisY, 2=AxisZ, 3=Trace`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AirCrushAxis {
    /// Horizontal `±X` ribbon (`DEF`, `0x00c41a5c`).
    #[default]
    Default = 0,
    /// Vertical `±Y` ribbon (`AxisY`, `0x00c41b85`).
    AxisY = 1,
    /// Depth-aligned `±Z` ribbon with `3.0x` half-width (`AxisZ`, `0x00c41ae6`).
    AxisZ = 2,
    /// Thin camera-facing trace ribbon (`Trace`, `0x00c41629`, `hw = 0.5` cabinet units).
    Trace = 3,
}

impl AirCrushAxis {
    /// Parses a `.c2s` `ALD` axis token (`0x01c75f60`).
    #[must_use]
    pub fn from_c2s_str(code: &str) -> Self {
        match code {
            "AxisY" => Self::AxisY,
            "AxisZ" => Self::AxisZ,
            "Trace" => Self::Trace,
            _ => Self::Default,
        }
    }

    /// Formats as a `.c2s` token (`0x01c75f60`).
    #[must_use]
    pub const fn to_c2s_str(self) -> &'static str {
        match self {
            Self::Default => "DEF",
            Self::AxisY => "AxisY",
            Self::AxisZ => "AxisZ",
            Self::Trace => "Trace",
        }
    }

    /// Converts from a [`Note::ex_attribute`] value.
    #[must_use]
    pub const fn from_ex_attribute(attr: ExAttribute) -> Self {
        match attr {
            ExAttribute::AxisY => Self::AxisY,
            ExAttribute::AxisZ => Self::AxisZ,
            ExAttribute::Trace => Self::Trace,
            _ => Self::Default,
        }
    }

    /// Converts to a [`Note::ex_attribute`] value.
    #[must_use]
    pub const fn to_ex_attribute(self) -> ExAttribute {
        match self {
            Self::Default => ExAttribute::None,
            Self::AxisY => ExAttribute::AxisY,
            Self::AxisZ => ExAttribute::AxisZ,
            Self::Trace => ExAttribute::Trace,
        }
    }
}

/// Center-line visibility style for SLIDE notes (`chusanApp.exe:0x01c75f70`).
///
/// Exact 2-entry table: `0=SLD, 1=NCL`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SlideLineStyle {
    /// Standard slide with center guide line (`SLD`, 0).
    #[default]
    Slide = 0,
    /// Slide without center guide line (`NCL`, 1, `0x01236ac9`).
    NoCenterLine = 1,
}

impl SlideLineStyle {
    /// Parses a `.c2s` slide line-style token (`0x01c75f70`).
    #[must_use]
    pub fn from_c2s_str(code: &str) -> Self {
        if code == "NCL" { Self::NoCenterLine } else { Self::Slide }
    }

    /// Formats as a `.c2s` token (`0x01c75f70`).
    #[must_use]
    pub const fn to_c2s_str(self) -> &'static str {
        match self {
            Self::Slide => "SLD",
            Self::NoCenterLine => "NCL",
        }
    }
}

/// What an AIR note sits on, which determines the movement it requires (`chusanApp.exe:0x00c559e0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AirSeat {
    /// A TAP, an ExTAP, a DAMAGE note, or nothing.
    Tap,
    /// The end of a HOLD, HEAVEN-HOLD, or SLIDE.
    Long,
    /// A FLICK note.
    Flick,
}

/// Maximum AIR height (`.mgxc` v4 clamps heights to this value).
pub const MAX_AIR_HEIGHT: i32 = 360;

/// AIR-HOLD and AIR-SLIDE height of a note that stores none (Margrete's standard, 5.0 C2S units).
pub const DEFAULT_AIR_LONG_HEIGHT: i32 = 80;

/// `crush_interval` value meaning "only the head of the AIR-CRUSH is judged".
pub const CRUSH_HEAD_ONLY: i32 = i32::MAX;

/// AIR-CRUSH `variation` meaning "no colour" (`NON`).
pub const CRUSH_COLOUR_NONE: u8 = 35;

/// A canonical CHUNITHM note and the notes attached to it.
///
/// Long notes own their steps, controls and end as `children`. A ground note (or a HOLD/SLIDE end)
/// owns the AIR and AIR-HOLD/AIR-SLIDE placed on it; an AIR owns the AIR-HOLD/AIR-SLIDE it heads.
///
/// Two notes are equal when their domain fields and children match, regardless of [`ObjectId`].
#[derive(Debug)]
pub struct Note {
    /// Process-unique identity across edits; see [`ObjectId`].
    pub id: ObjectId,
    /// Note kind.
    pub kind: NoteKind,
    /// Role inside a long note.
    pub long_attribute: LongAttribute,
    /// Direction attribute (AIR arrow, FLICK, ExTAP/Ex-long effect).
    pub direction: Direction,
    /// Extra attribute (`Invert`, `HasNote`, `ExJudge`, `AxisY`/`AxisZ`/`Trace`).
    pub ex_attribute: ExAttribute,
    /// AIR-CRUSH / AIR-STRING line colour index (0..=14 or `CRUSH_COLOUR_NONE`); 0 for other kinds.
    pub variation: u8,
    /// Explicit `.c2s` AIR / AIR-HOLD / AIR-SLIDE color override (`0x01c75f10`).
    pub air_color: AirColor,
    /// `true` for SLIDE notes authored with `NCL` (no center guide line, `0x01c75f70`).
    pub no_line: bool,
    /// Leftmost lane (0-based; may be negative on the extended field `[-16, 32)`).
    pub x: i32,
    /// Width in lanes (at least 1).
    pub width: i32,
    /// AIR height in internal units (`16` units = `1.0` `.c2s` height unit; `0..=MAX_AIR_HEIGHT`).
    pub height: i32,
    /// Secondary height column used by `ASO` (AirString); 0 for all other note kinds.
    pub secondary_height: i32,
    /// Position on the timeline.
    pub tick: Tick,
    /// Scroll-speed timeline (`SLA` area id) this note belongs to.
    pub timeline: i32,
    /// AIR-CRUSH begin only: judgement interval in ticks, 0 = trace-like, `CRUSH_HEAD_ONLY`.
    pub crush_interval: i32,
    /// Attached notes in file order.
    pub children: Vec<Note>,
}

impl Clone for Note {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            kind: self.kind,
            long_attribute: self.long_attribute,
            direction: self.direction,
            ex_attribute: self.ex_attribute,
            variation: self.variation,
            air_color: self.air_color,
            no_line: self.no_line,
            x: self.x,
            width: self.width,
            height: self.height,
            secondary_height: self.secondary_height,
            tick: self.tick,
            timeline: self.timeline,
            crush_interval: self.crush_interval,
            children: self.children.clone(),
        }
    }

    fn clone_from(&mut self, source: &Self) {
        self.id = source.id;
        self.kind = source.kind;
        self.long_attribute = source.long_attribute;
        self.direction = source.direction;
        self.ex_attribute = source.ex_attribute;
        self.variation = source.variation;
        self.air_color = source.air_color;
        self.no_line = source.no_line;
        self.x = source.x;
        self.width = source.width;
        self.height = source.height;
        self.secondary_height = source.secondary_height;
        self.tick = source.tick;
        self.timeline = source.timeline;
        self.crush_interval = source.crush_interval;
        self.children.clone_from(&source.children);
    }
}

impl PartialEq for Note {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            id: _,
            kind,
            long_attribute,
            direction,
            ex_attribute,
            variation,
            air_color,
            no_line,
            x,
            width,
            height,
            secondary_height,
            tick,
            timeline,
            crush_interval,
            children,
        } = self;
        *kind == other.kind
            && *long_attribute == other.long_attribute
            && *direction == other.direction
            && *ex_attribute == other.ex_attribute
            && *variation == other.variation
            && *air_color == other.air_color
            && *no_line == other.no_line
            && *x == other.x
            && *width == other.width
            && *height == other.height
            && *secondary_height == other.secondary_height
            && *tick == other.tick
            && *timeline == other.timeline
            && *crush_interval == other.crush_interval
            && *children == other.children
    }
}

impl Note {
    /// Creates a note with default attributes and no children.
    #[must_use]
    pub fn new(kind: NoteKind, long_attribute: LongAttribute, tick: Tick, x: i32, width: i32) -> Self {
        Self {
            id: ObjectId::new(),
            kind,
            long_attribute,
            direction: Direction::None,
            ex_attribute: ExAttribute::None,
            variation: 0,
            air_color: AirColor::Default,
            no_line: false,
            x,
            width,
            height: 0,
            secondary_height: 0,
            tick,
            timeline: 0,
            crush_interval: 0,
            children: Vec::new(),
        }
    }

    /// Whether this record starts a new top-level note when read from a flat list.
    #[must_use]
    pub const fn is_root(&self) -> bool {
        match self.kind {
            NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide | NoteKind::AirCrush => {
                matches!(self.long_attribute, LongAttribute::Begin)
            }
            NoteKind::Air | NoteKind::AirHold | NoteKind::AirSlide => false,
            NoteKind::Tap
            | NoteKind::ExTap
            | NoteKind::Flick
            | NoteKind::Damage
            | NoteKind::Click
            | NoteKind::AirString
            | NoteKind::Reserved12
            | NoteKind::Reserved13 => true,
        }
    }

    /// Whether later records may attach to this one.
    #[must_use]
    pub const fn accepts_children(&self) -> bool {
        match self.kind {
            NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide => {
                matches!(self.long_attribute, LongAttribute::Begin | LongAttribute::End)
            }
            NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush => {
                matches!(self.long_attribute, LongAttribute::Begin)
            }
            NoteKind::Air => true,
            _ => self.is_root(),
        }
    }

    /// Whether this note is a ground sustain (HOLD, HEAVEN-HOLD, or SLIDE).
    #[must_use]
    pub const fn is_ground_long(&self) -> bool {
        matches!(self.kind, NoteKind::Hold | NoteKind::HeavenHold | NoteKind::Slide)
    }

    /// Whether this note is an AIR sustain (AIR-HOLD or AIR-SLIDE).
    #[must_use]
    pub const fn is_air_long(&self) -> bool {
        matches!(self.kind, NoteKind::AirHold | NoteKind::AirSlide)
    }

    /// Whether this note's AIR arrow points downward.
    #[must_use]
    pub const fn is_air_down(&self) -> bool {
        matches!(self.direction, Direction::Down | Direction::DownLeft | Direction::DownRight)
    }

    /// Whether this AIR / AIR-HOLD / AIR-SLIDE uses inverted colors.
    #[must_use]
    pub const fn is_air_inverted(&self) -> bool {
        matches!(self.ex_attribute, ExAttribute::Invert) || self.air_color.is_inverted(self.is_air_down())
    }

    /// Returns the resolved [`AirCrushAxis`] for an AIR-CRUSH note.
    #[must_use]
    pub const fn air_crush_axis(&self) -> AirCrushAxis {
        AirCrushAxis::from_ex_attribute(self.ex_attribute)
    }

    /// Returns the resolved [`SlideLineStyle`] for a SLIDE note.
    #[must_use]
    pub const fn slide_line_style(&self) -> SlideLineStyle {
        if self.no_line || (matches!(self.kind, NoteKind::Slide) && self.variation == CRUSH_COLOUR_NONE) {
            SlideLineStyle::NoCenterLine
        } else {
            SlideLineStyle::Slide
        }
    }

    /// Gives this note and its descendants fresh ids, for a note cloned into a new entity.
    pub fn renew_ids(&mut self) {
        self.id = ObjectId::new();
        for child in &mut self.children {
            child.renew_ids();
        }
    }

    /// Visits this note and all descendants in pre-order.
    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Self)) {
        visit(self);
        for child in &self.children {
            child.walk(visit);
        }
    }

    /// Visits this note and all descendants mutably in pre-order.
    pub fn walk_mut(&mut self, visit: &mut impl FnMut(&mut Self)) {
        visit(self);
        for child in &mut self.children {
            child.walk_mut(visit);
        }
    }
}
