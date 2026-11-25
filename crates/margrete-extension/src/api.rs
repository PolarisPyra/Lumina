//! The plugin SDK interfaces as Lua objects (`MargretePlugin.h`, SDK version 2).
//!
//! Each `IMargretePlugin*` interface becomes a userdata type with the same method names. Where
//! a C++ method returns `MP_TRUE` and an object through a pointer, the Lua method returns the
//! object or `nil`; info structs become tables with the struct's field names.

// Rust guideline compliant 2026-10-09

use std::cell::RefCell;
use std::rc::Rc;

use mlua::{Lua, Table, UserData, UserDataMethods, UserDataRef};

use crate::session::{
    EventInfo, EventKind, EventRef, Message, NoteInfo, NoteRef, Session, base_note, clone_note, delete_child, flip,
    offset_children, replace_with,
};

/// The session of one invocation; empty once the command has returned.
pub(crate) type Shared = Rc<RefCell<Option<Session>>>;

/// Runs `f` on the session, or fails when the command that made the handle has returned.
fn with<R>(shared: &Shared, f: impl FnOnce(&mut Session) -> R) -> mlua::Result<R> {
    let mut session = shared.borrow_mut();
    let session = session.as_mut().ok_or_else(|| mlua::Error::runtime("the command this object belongs to has returned"))?;
    Ok(f(session))
}

/// Fails unless `other` belongs to the same invocation as `shared`.
fn same(shared: &Shared, other: &Shared) -> mlua::Result<()> {
    if Rc::ptr_eq(shared, other) {
        with(shared, |_| ())
    } else {
        Err(mlua::Error::runtime("the object belongs to another command invocation"))
    }
}

/// `IMargretePluginContext`.
#[derive(Debug)]
pub(crate) struct Context(pub Shared);

/// `IMargretePluginDocument`.
#[derive(Debug)]
struct Document(Shared);

/// `IMargretePluginUndoBuffer`.
#[derive(Debug)]
struct UndoBuffer(Shared);

/// `IMargretePluginChart`.
#[derive(Debug)]
struct ChartObject(Shared);

/// `IMargretePluginNote`.
#[derive(Debug)]
struct NoteObject {
    shared: Shared,
    node: NoteRef,
}

/// `IMargretePluginEvent` and its four kinds.
#[derive(Debug)]
struct EventObject {
    shared: Shared,
    node: EventRef,
}

impl NoteObject {
    fn new(shared: &Shared, node: NoteRef) -> Self {
        Self { shared: Rc::clone(shared), node }
    }
}

impl EventObject {
    fn new(shared: &Shared, node: EventRef) -> Self {
        Self { shared: Rc::clone(shared), node }
    }
}

impl UserData for Context {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getDocument", |_, this, ()| Ok(Document(Rc::clone(&this.0))));
        methods.add_method("getCurrentTick", |_, this, ()| with(&this.0, |session| session.cursor));
        // The view draws the chart as it is once the command returns.
        methods.add_method("update", |_, this, ()| with(&this.0, |_| ()));
        methods.add_method("messageBox", |_, this, (text, caption): (String, Option<String>)| {
            with(&this.0, |session| session.messages.push(Message { text, caption: caption.unwrap_or_default() }))
        });
    }
}

impl UserData for Document {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getChart", |_, this, ()| Ok(ChartObject(Rc::clone(&this.0))));
        methods.add_method("getUndoBuffer", |_, this, ()| Ok(UndoBuffer(Rc::clone(&this.0))));
    }
}

impl UserData for UndoBuffer {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("beginRecording", |_, this, ()| {
            with(&this.0, |session| {
                session.begin_recording();
                true
            })
        });
        methods.add_method("commitRecording", |_, this, ()| with(&this.0, Session::commit_recording));
        methods.add_method("discardRecording", |_, this, ()| with(&this.0, Session::discard_recording));
        methods.add_method("undo", |_, this, ()| with(&this.0, |session| session.step(false)));
        methods.add_method("redo", |_, this, ()| with(&this.0, |session| session.step(true)));
        methods.add_method("canUndo", |_, this, ()| with(&this.0, |session| session.history.can_undo()));
        methods.add_method("canRedo", |_, this, ()| with(&this.0, |session| session.history.can_redo()));
        methods.add_method("isRecording", |_, this, ()| with(&this.0, |session| session.is_recording()));
    }
}

/// Reads a whole-number field of an info table; a missing field is 0, as in a zeroed struct.
fn int(table: &Table, name: &str) -> mlua::Result<i32> {
    Ok(table.get::<Option<i32>>(name)?.unwrap_or_default())
}

/// Reads a number field of an info table; a missing field is 0.
fn real(table: &Table, name: &str) -> mlua::Result<f64> {
    Ok(table.get::<Option<f64>>(name)?.unwrap_or_default())
}

/// The `MP_NOTEINFO` table of `info`.
fn note_table(lua: &Lua, info: NoteInfo) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    for (name, value) in [
        ("type", info.kind),
        ("longAttr", info.long_attr),
        ("direction", info.direction),
        ("exAttr", info.ex_attr),
        ("variationId", info.variation),
        ("x", info.x),
        ("width", info.width),
        ("height", info.height),
        ("tick", info.tick),
        ("timelineId", info.timeline),
        ("optionValue", info.option),
    ] {
        table.set(name, value)?;
    }
    Ok(table)
}

/// The note info in an `MP_NOTEINFO` table.
///
/// # Errors
///
/// Fails when a field is not a whole number or the chart cannot hold the note. Margrete
/// takes any values; the port's chart has no room for an unknown type or direction.
fn note_info(table: &Table) -> mlua::Result<NoteInfo> {
    let info = NoteInfo {
        kind: int(table, "type")?,
        long_attr: int(table, "longAttr")?,
        direction: int(table, "direction")?,
        ex_attr: int(table, "exAttr")?,
        variation: int(table, "variationId")?,
        x: int(table, "x")?,
        width: int(table, "width")?,
        height: int(table, "height")?,
        tick: int(table, "tick")?,
        timeline: int(table, "timelineId")?,
        option: int(table, "optionValue")?,
    };
    info.to_note().map_err(mlua::Error::runtime)?;
    Ok(info)
}

/// The `MP_EVENT_*INFO` table of `info`.
fn event_table(lua: &Lua, info: EventInfo) -> mlua::Result<Table> {
    let table = lua.create_table()?;
    match info {
        EventInfo::TimelineSpeed { timeline, tick, speed } => {
            table.set("timelineId", timeline)?;
            table.set("tick", tick)?;
            table.set("speed", speed)?;
        }
        EventInfo::NoteSpeedModifier { tick, speed } => {
            table.set("tick", tick)?;
            table.set("speed", speed)?;
        }
        EventInfo::Bpm { tick, bpm } => {
            table.set("tick", tick)?;
            table.set("bpm", bpm)?;
        }
        EventInfo::BeatChange { bar, beats_per_bar, beat_unit } => {
            table.set("bar", bar)?;
            table.set("beatsPerBar", beats_per_bar)?;
            table.set("beatUnit", beat_unit)?;
        }
    }
    Ok(table)
}

/// The info of an event of `kind` in its `MP_EVENT_*INFO` table.
fn event_info(kind: EventKind, table: &Table) -> mlua::Result<EventInfo> {
    Ok(match kind {
        EventKind::TimelineSpeed => EventInfo::TimelineSpeed {
            timeline: int(table, "timelineId")?,
            tick: int(table, "tick")?,
            speed: real(table, "speed")?,
        },
        EventKind::NoteSpeedModifier => EventInfo::NoteSpeedModifier { tick: int(table, "tick")?, speed: real(table, "speed")? },
        EventKind::Bpm => EventInfo::Bpm { tick: int(table, "tick")?, bpm: real(table, "bpm")? },
        EventKind::BeatChange => EventInfo::BeatChange {
            bar: int(table, "bar")?,
            beats_per_bar: int(table, "beatsPerBar")?,
            beat_unit: int(table, "beatUnit")?,
        },
    })
}

impl UserData for ChartObject {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("createNote", |_, this, ()| {
            let node = with(&this.0, |session| session.new_note(NoteInfo::default()))?;
            Ok(NoteObject::new(&this.0, node))
        });
        methods.add_method("getNotesCount", |_, this, ()| with(&this.0, |session| session.roots.len()));
        methods.add_method("getNote", |_, this, index: usize| {
            let node = with(&this.0, |session| session.roots.get(index).cloned())?;
            Ok(node.map(|node| NoteObject::new(&this.0, node)))
        });
        methods.add_method("appendNote", |_, this, note: UserDataRef<NoteObject>| {
            same(&this.0, &note.shared)?;
            with(&this.0, |session| session.append_note(&note.node))
        });
        methods.add_method("deleteNote", |_, this, note: UserDataRef<NoteObject>| {
            same(&this.0, &note.shared)?;
            with(&this.0, |session| session.delete_note(&note.node))
        });
        methods.add_method("offsetNotes", |_, this, tick: i32| with(&this.0, |session| session.offset_notes(tick)));
        methods.add_method("createEvent", |_, this, name: String| {
            let Some(kind) = EventKind::ALL.into_iter().find(|kind| kind.name() == name) else { return Ok(None) };
            let node = with(&this.0, |session| session.create_event(kind))?;
            Ok(Some(EventObject::new(&this.0, node)))
        });
        methods.add_method("appendEvent", |_, this, event: UserDataRef<EventObject>| {
            same(&this.0, &event.shared)?;
            with(&this.0, |session| session.append_event(&event.node))
        });
        methods.add_method("deleteEvent", |_, this, event: UserDataRef<EventObject>| {
            same(&this.0, &event.shared)?;
            with(&this.0, |session| session.delete_event(&event.node))
        });
        methods.add_method("findEventTimelineSpeed", |_, this, (at, id): (i32, i32)| {
            find(
                &this.0,
                EventKind::TimelineSpeed,
                |info| matches!(info, EventInfo::TimelineSpeed { tick, timeline, .. } if tick == at && timeline == id),
            )
        });
        methods.add_method("findEventNoteSpeedModifier", |_, this, at: i32| {
            find(
                &this.0,
                EventKind::NoteSpeedModifier,
                |info| matches!(info, EventInfo::NoteSpeedModifier { tick, .. } if tick == at),
            )
        });
        methods.add_method("findEventBpm", |_, this, at: i32| {
            find(&this.0, EventKind::Bpm, |info| matches!(info, EventInfo::Bpm { tick, .. } if tick == at))
        });
        methods.add_method("findEventBeatChange", |_, this, at: i32| {
            find(&this.0, EventKind::BeatChange, |info| matches!(info, EventInfo::BeatChange { bar, .. } if bar == at))
        });
    }
}

/// The first event of `kind` that `matches`, as an object.
fn find(shared: &Shared, kind: EventKind, matches: impl Fn(EventInfo) -> bool) -> mlua::Result<Option<EventObject>> {
    let node = with(shared, |session| session.find_event(kind, matches))?;
    Ok(node.map(|node| EventObject::new(shared, node)))
}

impl UserData for NoteObject {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getId", |_, this, ()| with(&this.shared, |_| this.node.borrow().id));
        methods.add_method("getInfo", |lua, this, ()| {
            with(&this.shared, |_| ())?;
            note_table(lua, this.node.borrow().info)
        });
        methods.add_method("setInfo", |_, this, table: Table| {
            let info = note_info(&table)?;
            with(&this.shared, |_| this.node.borrow_mut().info = info)
        });
        methods.add_method("getChildrenCount", |_, this, ()| with(&this.shared, |_| this.node.borrow().children.len()));
        methods.add_method("getChild", |_, this, index: usize| {
            let child = with(&this.shared, |_| this.node.borrow().children.get(index).cloned())?;
            Ok(child.map(|child| NoteObject::new(&this.shared, child)))
        });
        methods.add_method("getParent", |_, this, ()| {
            let parent = with(&this.shared, |_| this.node.borrow().parent.upgrade())?;
            Ok(parent.map(|parent| NoteObject::new(&this.shared, parent)))
        });
        methods.add_method("appendChild", |_, this, child: UserDataRef<NoteObject>| {
            same(&this.shared, &child.shared)?;
            with(&this.shared, |session| session.append_child(&this.node, &child.node))
        });
        methods.add_method("deleteChild", |_, this, child: UserDataRef<NoteObject>| {
            same(&this.shared, &child.shared)?;
            Ok(delete_child(&this.node, &child.node))
        });
        methods.add_method("clone", |_, this, ()| {
            with(&this.shared, |_| ())?;
            Ok(NoteObject::new(&this.shared, clone_note(&this.node)))
        });
        methods.add_method("replaceWith", |_, this, (source, sort): (UserDataRef<NoteObject>, Option<bool>)| {
            same(&this.shared, &source.shared)?;
            if !source.node.borrow().info.is_valid() {
                return Err(mlua::Error::runtime("the source note has no valid info"));
            }
            replace_with(&this.node, &source.node, sort.unwrap_or_default());
            Ok(())
        });
        methods.add_method("copyInfoTo", |_, this, target: UserDataRef<NoteObject>| {
            same(&this.shared, &target.shared)?;
            let info = this.node.borrow().info;
            if !info.is_valid() {
                return Err(mlua::Error::runtime("the note has no valid info"));
            }
            target.node.borrow_mut().info = info;
            Ok(())
        });
        methods.add_method("getBaseNote", |_, this, ()| {
            with(&this.shared, |_| ())?;
            Ok(NoteObject::new(&this.shared, base_note(&this.node)))
        });
        methods.add_method("offsetChild", |_, this, tick: i32| with(&this.shared, |_| offset_children(&this.node, tick)));
        methods.add_method("flipH", |_, this, recursive: Option<bool>| {
            with(&this.shared, |_| flip(&this.node, recursive.unwrap_or_default()))
        });
    }
}

impl UserData for EventObject {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("getId", |_, this, ()| with(&this.shared, |_| this.node.borrow().id));
        methods.add_method("getType", |_, this, ()| with(&this.shared, |_| this.node.borrow().info.kind().name()));
        methods.add_method("getInfo", |lua, this, ()| {
            with(&this.shared, |_| ())?;
            event_table(lua, this.node.borrow().info)
        });
        methods.add_method("setInfo", |_, this, table: Table| {
            let kind = this.node.borrow().info.kind();
            let info = event_info(kind, &table)?;
            with(&this.shared, |_| this.node.borrow_mut().info = info)
        });
        methods.add_method("replaceWith", |_, this, source: UserDataRef<EventObject>| {
            same(&this.shared, &source.shared)?;
            copy_event(&source.node, &this.node)
        });
        methods.add_method("copyInfoTo", |_, this, target: UserDataRef<EventObject>| {
            same(&this.shared, &target.shared)?;
            copy_event(&this.node, &target.node)
        });
    }
}

/// Copies the info of `source` into `target` of the same kind.
fn copy_event(source: &EventRef, target: &EventRef) -> mlua::Result<()> {
    if Rc::ptr_eq(source, target) {
        return Ok(());
    }
    let info = source.borrow().info;
    if info.kind() != target.borrow().info.kind() {
        return Err(mlua::Error::runtime("the events are of different kinds"));
    }
    target.borrow_mut().info = info;
    Ok(())
}

/// The `mp` table: the SDK's `MP_*` constants without the prefix, and the event names.
pub(crate) fn constants(lua: &Lua) -> mlua::Result<Table> {
    use margrete_model::{CRUSH_HEAD_ONLY, Direction, ExAttr, LongAttr, NoteKind};

    let table = lua.create_table()?;
    let kinds = [
        ("TAP", NoteKind::Tap),
        ("EXTAP", NoteKind::ExTap),
        ("FLICK", NoteKind::Flick),
        ("DAMAGE", NoteKind::Damage),
        ("HOLD", NoteKind::Hold),
        ("SLIDE", NoteKind::Slide),
        ("AIR", NoteKind::Air),
        ("AIRHOLD", NoteKind::AirHold),
        ("AIRSLIDE", NoteKind::AirSlide),
        ("AIRCRUSH", NoteKind::AirCrush),
        ("CLICK", NoteKind::Click),
    ];
    for (name, kind) in kinds {
        table.set(format!("NOTETYPE_{name}"), kind.to_raw())?;
    }
    let long = [
        ("NONE", LongAttr::None),
        ("BEGIN", LongAttr::Begin),
        ("STEP", LongAttr::Step),
        ("CONTROL", LongAttr::Control),
        ("CURVE_CONTROL", LongAttr::CurveControl),
        ("END", LongAttr::End),
        ("END_NOACT", LongAttr::EndNoAction),
    ];
    for (name, attr) in long {
        table.set(format!("NOTELONGATTR_{name}"), attr.to_raw())?;
    }
    let directions = [
        ("NONE", Direction::None),
        ("AUTO", Direction::Auto),
        ("UP", Direction::Up),
        ("DOWN", Direction::Down),
        ("CENTER", Direction::Center),
        ("LEFT", Direction::Left),
        ("RIGHT", Direction::Right),
        ("UPLEFT", Direction::UpLeft),
        ("UPRIGHT", Direction::UpRight),
        ("DOWNLEFT", Direction::DownLeft),
        ("DOWNRIGHT", Direction::DownRight),
        ("ROTATE_LEFT", Direction::RotateLeft),
        ("ROTATE_RIGHT", Direction::RotateRight),
        ("INOUT", Direction::InOut),
        ("OUTIN", Direction::OutIn),
    ];
    for (name, direction) in directions {
        table.set(format!("NOTEDIR_{name}"), direction.to_raw())?;
    }
    let ex = [("NONE", ExAttr::None), ("INVERT", ExAttr::Invert), ("HAS_NOTE", ExAttr::HasNote), ("EXJDG", ExAttr::ExJudge)];
    for (name, attr) in ex {
        table.set(format!("NOTEEXATTR_{name}"), attr.to_raw())?;
    }
    // A crush interval of 0 draws the whole trace; the largest one only the head.
    table.set("OPTIONVALUE_AIRCRUSH_TRACELIKE", 0)?;
    table.set("OPTIONVALUE_AIRCRUSH_HEADONLY", CRUSH_HEAD_ONLY)?;
    for kind in EventKind::ALL {
        table.set(format!("EVENT_{}", kind.name().to_ascii_uppercase()), kind.name())?;
    }
    Ok(table)
}
