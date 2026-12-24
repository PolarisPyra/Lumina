//! Command identifiers of Margrete, as its menus, toolbars and accelerators send them.
//!
//! The generated tables in `menus.rs` hold the raw numbers; every other module names them through
//! these constants.

// File.
pub const NEW: u16 = 57600;
pub const OPEN: u16 = 57601;
pub const IMPORT: u16 = 32782;
pub const SAVE: u16 = 57603;
pub const SAVE_AS: u16 = 57604;
pub const CHART_PROPERTY: u16 = 32776;
pub const EXPORT: u16 = 32783;
pub const EXPORT_AS: u16 = 32901;

// View, tools and windows.
pub const ZOOM_IN: u16 = 32786;
pub const ZOOM_OUT: u16 = 32787;
pub const TOGGLE_CONTROL_NOTES: u16 = 32841;
pub const TOGGLE_SLIDE_JUDGING_AREA: u16 = 33051;
pub const TOGGLE_STATUS_BAR: u16 = 59393;
pub const CALCULATE_COMBO: u16 = 32938;
pub const BPM_ANALYZE: u16 = 33004;
pub const CONVERT_TO_IMAGE: u16 = 32955;
pub const PREFERENCES: u16 = 32904;
pub const PROOFREAD: u16 = 32907;
pub const TOGGLE_UMIGURI_PLAY: u16 = 33033;
pub const NEW_WINDOW: u16 = 33024;
pub const TOGGLE_SPLIT: u16 = 32933;
pub const NEXT_PANE: u16 = 57680;
pub const PREVIOUS_PANE: u16 = 57681;
pub const HELP_INDEX: u16 = 32906;
pub const ABOUT: u16 = 57664;

// Edit.
pub const UNDO: u16 = 57643;
pub const REDO: u16 = 57644;
pub const DELETE: u16 = 57632;
pub const CUT: u16 = 57635;
pub const COPY: u16 = 57634;
/// A second Copy, which only the accelerator Ctrl+Shift+C sends.
pub const COPY_SHIFTED: u16 = 32924;
pub const PASTE: u16 = 57637;
pub const PASTE_FLIPPED: u16 = 32826;
pub const SELECT_ALL: u16 = 57642;
pub const UNSELECT: u16 = 32827;
pub const TOGGLE_BEGIN_LINKING: u16 = 32829;
pub const MOVE_TO_TIMELINE: u16 = 32830;
pub const PEN_TOOL: u16 = 32790;
pub const SELECT_TOOL: u16 = 32791;
pub const ERASER_TOOL: u16 = 32792;
pub const ATTRIBUTE_TOOL: u16 = 32837;

// Transform.
pub const FLIP_HORIZONTALLY: u16 = 32843;
pub const FLIP_VERTICALLY: u16 = 32844;
pub const MERGE_SLIDES_STEP: u16 = 32845;
pub const MERGE_SLIDES_CONTROL: u16 = 32846;
pub const SPLIT_SLIDES: u16 = 32848;
pub const SLIDES_TO_AIR_SLIDES: u16 = 32941;
pub const AIR_SLIDES_TO_SLIDES: u16 = 33023;
pub const MERGE_AIR_CRUSHES: u16 = 32948;
pub const SPLIT_AIR_CRUSHES: u16 = 33053;
pub const SCALE_TIME: u16 = 32850;

// Insert.
pub const ZIGZAG_SLIDE: u16 = 32944;
pub const SCRIPT_SLIDE: u16 = 32990;
pub const INSERT_BPM: u16 = 32852;
pub const INSERT_SCROLL_SPEED: u16 = 32856;
pub const INSERT_NOTE_SPEED: u16 = 32999;
pub const INSERT_TIME_SIGNATURE: u16 = 32858;
pub const TOGGLE_BREAKING_MARKER: u16 = 32956;
pub const INSERT_BOOKMARK: u16 = 33010;
pub const EDIT_BOOKMARKS: u16 = 33011;
pub const INSERT_REFERENCE_IMAGE: u16 = 33041;
pub const INSERT_SPEED_CURVE: u16 = 33058;
pub const INSERT_CURVED_SLIDE: u16 = 32860;

// Play.
pub const PLAY_FROM_CURSOR: u16 = 32775;
pub const PLAY_FROM_START: u16 = 32831;
pub const PLAY_AT_SPEED: u16 = 33020;
/// The speed slider next to the Play at Speed button.
pub const PLAY_SPEED_SLIDER: u16 = 33021;
pub const TOGGLE_METRONOME: u16 = 32899;
pub const TOGGLE_FIX_CURSOR: u16 = 32940;

// Combo boxes of the Edit toolbar.
pub const DIVISION_SELECTOR: u16 = 32813;
pub const TIMELINE_SELECTOR: u16 = 32814;

// Note types of the Notes toolbar.
pub const NOTE_TAP: u16 = 32793;
pub const NOTE_EX_TAP: u16 = 32794;
pub const NOTE_FLICK: u16 = 32795;
pub const NOTE_HOLD: u16 = 32796;
pub const NOTE_SLIDE_CONTROL: u16 = 32797;
pub const NOTE_SLIDE_STEP: u16 = 32798;
pub const NOTE_AIR_UP: u16 = 32799;
pub const NOTE_AIR_UP_LEFT: u16 = 32800;
pub const NOTE_AIR_UP_RIGHT: u16 = 32801;
pub const NOTE_AIR_DOWN: u16 = 32802;
pub const NOTE_AIR_DOWN_LEFT: u16 = 32803;
pub const NOTE_AIR_DOWN_RIGHT: u16 = 32805;
pub const NOTE_AIR_HOLD: u16 = 32806;
pub const NOTE_AIR_SLIDE_STEP: u16 = 32807;
pub const NOTE_AIR_SLIDE_CONTROL: u16 = 32808;
/// AIR-CRUSH with its combo interval.
pub const NOTE_AIR_CRUSH_INTERVAL: u16 = 32809;
pub const NOTE_AIR_CRUSH_CONTROL: u16 = 32810;
pub const NOTE_DAMAGE: u16 = 32811;
pub const NOTE_CLICK: u16 = 33028;

// Images.
/// The toolbar image of the Events row of the Visible Notes list.
pub const EVENTS_IMAGE: u16 = 33047;
