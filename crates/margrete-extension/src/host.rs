//! Loading an extension and invoking its command (`FUN_1400ee160`, `FUN_1400e2b50`).

// Rust guideline compliant 2026-10-09

use std::cell::RefCell;
use std::fmt;
use std::path::Path;
use std::rc::Rc;

use margrete_edit::History;
use margrete_model::{Chart, Tick};
use mlua::{Function, Lua, LuaOptions, StdLib, Table, Value};

use crate::api::{self, Context};
use crate::session::{Message, Session};

/// Why an extension could not be loaded.
#[derive(Debug)]
pub struct LoadError {
    message: String,
}

impl LoadError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LoadError {}

impl From<mlua::Error> for LoadError {
    fn from(error: mlua::Error) -> Self {
        Self::new(error.to_string())
    }
}

/// A loaded extension: its own Lua state and the command the script returned.
///
/// The script runs once when it is loaded and must return a table with an `invoke` function
/// and optionally a `commandName` text, the counterparts of `IMargretePluginCommand`. The
/// global `mp` holds the SDK constants.
///
/// # Examples
///
/// ```no_run
/// use std::path::Path;
/// use margrete_edit::History;
/// use margrete_extension::Extension;
/// use margrete_model::{Chart, Tick};
///
/// let extension = Extension::load(Path::new("plugins/MargretePluginSample.lua"))?;
/// let done = extension.invoke(Chart::new_default(), History::default(), Tick(0));
/// assert!(done.error.is_none());
/// # Ok::<(), margrete_extension::LoadError>(())
/// ```
pub struct Extension {
    lua: Lua,
    invoke: Function,
    command_name: Option<String>,
}

impl fmt::Debug for Extension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Extension").field("command_name", &self.command_name).finish_non_exhaustive()
    }
}

/// What a command invocation left behind.
#[derive(Debug)]
pub struct Invocation {
    /// The chart after the command.
    pub chart: Chart,
    /// The history with the command's undo steps.
    pub history: History,
    /// Message boxes to show, in order.
    pub messages: Vec<Message>,
    /// The error the command raised, if it failed.
    pub error: Option<String>,
}

impl Extension {
    /// Runs the Lua file at `path` and takes the command it returns.
    ///
    /// # Errors
    ///
    /// Returns a [`LoadError`] when the file cannot be read or run, or does not return a table
    /// with an `invoke` function.
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        Self::from_chunk(&std::fs::read(path).map_err(|error| LoadError::new(error.to_string()))?, &path.to_string_lossy())
    }

    /// [`load`](Self::load) for a script in memory; `name` appears in Lua error messages.
    ///
    /// # Errors
    ///
    /// As for [`load`](Self::load).
    pub fn from_chunk(source: &[u8], name: &str) -> Result<Self, LoadError> {
        // Like the Script SLIDE runner, everything but the debug library.
        let lua = Lua::new_with(StdLib::ALL_SAFE, LuaOptions::new())?;
        lua.globals().set("mp", api::constants(&lua)?)?;
        let Value::Table(command) = lua.load(source).set_name(format!("@{name}")).eval::<Value>()? else {
            return Err(LoadError::new("the script must return a table with an invoke function"));
        };
        let command: Table = command;
        let Value::Function(invoke) = command.get("invoke")? else {
            return Err(LoadError::new("the returned table has no invoke function"));
        };
        let command_name = command.get::<Option<String>>("commandName")?.filter(|name| !name.is_empty());
        Ok(Self { lua, invoke, command_name })
    }

    /// The menu text the command asks for (`getCommandName`); the caller falls back to the
    /// description's title.
    #[must_use]
    pub fn command_name(&self) -> Option<&str> {
        self.command_name.as_deref()
    }

    /// Calls `invoke(ctx)` on `chart` with the cursor at `cursor` and returns the result.
    ///
    /// Margrete ignores what `invoke` returns, and so does this. Changes made outside
    /// `beginRecording` and `commitRecording` become an undo step of their own.
    #[expect(clippy::missing_panics_doc, reason = "only this method takes the session out, so it is always there")]
    pub fn invoke(&self, chart: Chart, history: History, cursor: Tick) -> Invocation {
        let shared = Rc::new(RefCell::new(Some(Session::new(chart, history, cursor.0))));
        let result = self.invoke.call::<Value>(Context(Rc::clone(&shared)));
        let session = shared.borrow_mut().take().expect("only invoke takes the session out");
        let error = result.err().map(|error| error.to_string());
        let (chart, history, messages) = session.finish(error.is_none());
        // Handles the script kept now fail instead of reaching into a finished session.
        self.lua.gc_collect().ok();
        Invocation { chart, history, messages, error }
    }
}

#[cfg(test)]
mod tests {
    use margrete_model::{LongAttr, NoteKind};

    use super::*;

    fn run(source: &str, chart: Chart) -> Invocation {
        let extension = Extension::from_chunk(source.as_bytes(), "test").expect("the test script loads");
        extension.invoke(chart, History::default(), Tick(960))
    }

    #[test]
    fn scripts_must_return_a_command() {
        assert!(Extension::from_chunk(b"return 1", "test").is_err());
        assert!(Extension::from_chunk(b"return {}", "test").is_err());
        assert!(Extension::from_chunk(b"error('no')", "test").is_err());
        let extension = Extension::from_chunk(b"return { commandName = 'Do it', invoke = function() end }", "test").unwrap();
        assert_eq!(extension.command_name(), Some("Do it"));
    }

    #[test]
    fn the_sample_inserts_its_notes_and_tempo() {
        let source = include_str!("../../../samples/extensions/MargretePluginSample.lua");
        let done = run(source, Chart::new_default());
        assert_eq!(done.error, None);
        assert_eq!(done.messages, [Message { text: "Inserted some objects!".into(), caption: "MargretePluginSample".into() }]);
        let notes = &done.chart.notes;
        assert_eq!(notes.len(), 2);
        let slide = &notes[0];
        assert_eq!((slide.kind, slide.long_attr, slide.x, slide.tick), (NoteKind::Slide, LongAttr::Begin, 4, Tick(960)));
        let ends: Vec<_> = slide.children.iter().map(|child| (child.long_attr, child.x, child.tick.0)).collect();
        assert_eq!(ends, [(LongAttr::Step, 8, 1440), (LongAttr::End, 6, 1920)]);
        assert_eq!(slide.children[1].children[0].kind, NoteKind::Air);
        let crush = &notes[1];
        assert_eq!((crush.kind, crush.crush_interval, crush.height, crush.tick), (NoteKind::AirCrush, 480, 100, Tick(2400)));
        assert_eq!((crush.children[0].x, crush.children[0].width, crush.children[0].tick), (6, 8, Tick(2880)));
        let bpms: Vec<_> = done.chart.events.bpm_changes.iter().map(|change| (change.tick.0, change.bpm)).collect();
        assert_eq!(bpms, [(0, 120.0), (960, 240.0)]);
        let mut chart = done.chart;
        let mut history = done.history;
        assert!(history.undo(&mut chart), "the recording is one undo step");
        assert_eq!(chart, Chart::new_default());
        assert!(!history.can_undo());
    }

    #[test]
    fn find_returns_events_in_the_chart() {
        let done = run(
            "return { invoke = function(ctx)
                local chart = ctx:getDocument():getChart()
                local bpm = chart:findEventBpm(0)
                bpm:setInfo{ tick = 0, bpm = 150 }
                assert(chart:findEventBpm(1) == nil)
                assert(chart:findEventBeatChange(0):getInfo().beatsPerBar == 4)
                assert(chart:findEventTimelineSpeed(0, 0):getType() == mp.EVENT_TIMELINESPEED)
            end }",
            Chart::new_default(),
        );
        assert_eq!(done.error, None);
        assert_eq!(done.chart.events.bpm_changes[0].bpm, 150.0);
    }

    #[test]
    fn errors_discard_an_open_recording() {
        let done = run(
            "return { invoke = function(ctx)
                local doc = ctx:getDocument()
                doc:getUndoBuffer():beginRecording()
                doc:getChart():offsetNotes(5)
                error('stop')
            end }",
            Chart::new_default(),
        );
        assert!(done.error.is_some_and(|error| error.contains("stop")));
        assert_eq!(done.chart, Chart::new_default());
    }

    #[test]
    fn invalid_note_info_is_an_error() {
        let done = run(
            "return { invoke = function(ctx)
                local note = ctx:getDocument():getChart():createNote()
                note:setInfo{ type = 0 }
            end }",
            Chart::new_default(),
        );
        assert!(done.error.is_some_and(|error| error.contains("type 0")));
    }

    #[test]
    fn kept_handles_fail_after_the_command() {
        let extension = Extension::from_chunk(
            b"local kept
            return { invoke = function(ctx)
                if kept then return kept:getCurrentTick() end
                kept = ctx
            end }",
            "test",
        )
        .unwrap();
        assert!(extension.invoke(Chart::new_default(), History::default(), Tick(0)).error.is_none());
        let again = extension.invoke(Chart::new_default(), History::default(), Tick(0));
        assert!(again.error.is_some_and(|error| error.contains("has returned")));
    }
}
