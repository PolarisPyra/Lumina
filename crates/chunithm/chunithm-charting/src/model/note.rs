//! Notes and their attributes.

// Rust guideline compliant 2026-10-09

use crate::model::id::ObjectId;
use crate::model::time::Tick;

/// Declares a fieldless enum stored as a signed byte in `.mgxc`, with lossless conversions.
macro_rules! byte_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident = $value:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$vmeta])* $variant,)+
        }

        impl $name {
            /// Every variant, in on-disk value order.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// Returns the on-disk byte value.
            #[must_use]
            pub fn to_raw(self) -> i8 {
                match self { $(Self::$variant => $value,)+ }
            }

            /// Parses an on-disk byte value; `None` for values Margrete does not define.
            #[must_use]
            pub fn from_raw(raw: i8) -> Option<Self> {
                match raw { $($value => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

byte_enum! {
    /// The kind of a note (`.mgxc` note `type` byte).
    NoteKind {
        /// TAP.
        Tap = 1,
        /// ExTAP (critical tap with a background effect).
        ExTap = 2,
        /// FLICK.
        Flick = 3,
        /// DAMAGE (mine).
        Damage = 4,
        /// HOLD; begin, steps and end are separate records.
        Hold = 5,
        /// SLIDE; begin, steps, controls and end are separate records.
        Slide = 6,
        /// AIR arrow placed on a ground note.
        Air = 7,
        /// AIR-HOLD.
        AirHold = 8,
        /// AIR-SLIDE.
        AirSlide = 9,
        /// AIR-CRUSH.
        AirCrush = 10,
        /// Click-sound marker (no judgement).
        Click = 11,
        /// Reserved; never created by the editor. The loader accepts it as a root note (`FUN_140060b10`).
        Reserved12 = 12,
        /// Reserved; never created by the editor. The loader accepts it as a root note (`FUN_140060b10`).
        Reserved13 = 13,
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
        /// Intermediate unjudged control point.
        Control = 3,
        /// Curve control point (Bezier handle).
        CurveControl = 4,
        /// Last point.
        End = 5,
        /// Last point without an action (AIR-HOLD/AIR-SLIDE end without note).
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
        /// Inverted colour (AIR).
        Invert = 1,
        /// The long-note end has a note.
        HasNote = 2,
        /// Awesome ExTAP judgement.
        ExJudge = 3,
        /// AIR-CRUSH Y axis.
        AxisY = 4,
        /// AIR-CRUSH Z axis.
        AxisZ = 5,
        /// AIR-CRUSH camera-facing trace (`Trace` in CHUNITHM `.c2s`).
        Trace = 6,
    }
}

/// Notes are laid out on 16 lanes; the extended field adds 16 on each side (x from -16, 48 lanes).
pub const FIELD_LANES: i32 = 16;

/// Maximum AIR height (`.mgxc` v4 clamps heights to this value).
pub const MAX_AIR_HEIGHT: i32 = 360;
/// AIR-HOLD and AIR-SLIDE height of a note that stores none (Margrete's standard).
pub const DEFAULT_AIR_LONG_HEIGHT: i32 = 80;

/// `crush_interval` value meaning "only the head of the AIR-CRUSH is judged".
pub const CRUSH_HEAD_ONLY: i32 = i32::MAX;

/// AIR-CRUSH `variation` meaning "no colour".
pub const CRUSH_COLOUR_NONE: u8 = 35;

/// A note and the notes attached to it.
///
/// Long notes own their steps, controls and end as `children`. A ground note (or a HOLD/SLIDE end)
/// owns the AIR and AIR-HOLD/AIR-SLIDE placed on it; an AIR owns the AIR-HOLD/AIR-SLIDE it heads.
/// This mirrors how Margrete rebuilds the tree from the flat `dat2` list.
///
/// Two notes are equal when their fields and children are, whatever their ids.
#[derive(Debug)]
pub struct Note {
    /// Which note this is; see [`ObjectId`].
    pub id: ObjectId,
    /// Note kind.
    pub kind: NoteKind,
    /// Role inside a long note.
    pub long_attribute: LongAttribute,
    /// Direction attribute.
    pub direction: Direction,
    /// Extra attribute.
    pub ex_attribute: ExAttribute,
    /// AIR-CRUSH line colour index; 0 for other kinds.
    pub variation: u8,
    /// Leftmost lane (0-based; may be negative on the extended field).
    pub x: i32,
    /// Width in lanes (at least 1).
    pub width: i32,
    /// AIR height (0..=`MAX_AIR_HEIGHT`).
    pub height: i32,
    /// Position on the timeline.
    pub tick: Tick,
    /// Scroll-speed timeline this note belongs to.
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
            x: self.x,
            width: self.width,
            height: self.height,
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
        self.x = source.x;
        self.width = source.width;
        self.height = source.height;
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
            x,
            width,
            height,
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
            && *x == other.x
            && *width == other.width
            && *height == other.height
            && *tick == other.tick
            && *timeline == other.timeline
            && *crush_interval == other.crush_interval
            && *children == other.children
    }
}

impl Note {
    /// Creates a note with no attributes and no children.
    #[must_use]
    pub fn new(kind: NoteKind, long_attribute: LongAttribute, tick: Tick, x: i32, width: i32) -> Self {
        Self {
            id: ObjectId::new(),
            kind,
            long_attribute,
            direction: Direction::None,
            ex_attribute: ExAttribute::None,
            variation: 0,
            x,
            width,
            height: 0,
            tick,
            timeline: 0,
            crush_interval: 0,
            children: Vec::new(),
        }
    }

    /// Whether this record starts a new top-level note when read from a flat list.
    #[must_use]
    pub fn is_root(&self) -> bool {
        match self.kind {
            NoteKind::Hold | NoteKind::Slide | NoteKind::AirCrush => self.long_attribute == LongAttribute::Begin,
            NoteKind::Air | NoteKind::AirHold | NoteKind::AirSlide => false,
            NoteKind::Tap
            | NoteKind::ExTap
            | NoteKind::Flick
            | NoteKind::Damage
            | NoteKind::Click
            | NoteKind::Reserved12
            | NoteKind::Reserved13 => true,
        }
    }

    /// Whether later records may attach to this one (see `Note` for the ownership rules).
    #[must_use]
    pub fn accepts_children(&self) -> bool {
        match self.kind {
            NoteKind::Hold | NoteKind::Slide => matches!(self.long_attribute, LongAttribute::Begin | LongAttribute::End),
            NoteKind::AirHold | NoteKind::AirSlide | NoteKind::AirCrush => self.long_attribute == LongAttribute::Begin,
            // An AIR heads the AIR-HOLD/AIR-SLIDE that follows it.
            NoteKind::Air => true,
            _ => self.is_root(),
        }
    }

    /// Gives this note and its descendants new ids, for a note made from another one.
    pub fn renew_ids(&mut self) {
        self.id = ObjectId::new();
        for child in &mut self.children {
            child.renew_ids();
        }
    }

    /// Visits this note and all descendants in file (pre-) order.
    pub fn walk<'a>(&'a self, visit: &mut impl FnMut(&'a Note)) {
        visit(self);
        for child in &self.children {
            child.walk(visit);
        }
    }
}
