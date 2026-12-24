//! Runs a script's `main` and collects the SLIDE points it produced.
//!
//! Ported from `FUN_14003d7f0`. The Lua state is created and the file is executed once; later
//! runs with new variable values reuse the state, so globals the script sets survive between
//! runs, as in the original dialog.

// Rust guideline compliant 2026-10-09

use std::fmt;
use std::path::{Path, PathBuf};

use mlua::{Function, Lua, LuaOptions, StdLib, Table, Value};

use crate::header::truncate_f64;

/// The highest lane a SLIDE point may start on.
const MAX_X: i32 = 15;
/// The number of lanes; a point's width is limited to the lanes right of its start.
const LANE_COUNT: i32 = 16;

/// One SLIDE point produced by a script, after clamping and filtering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Element {
    /// The starting lane, 0 to 15.
    pub x: i32,
    /// The width in lanes, 1 to `16 - x`.
    pub width: i32,
    /// The tick relative to the insertion point, or absolute after
    /// [`run_from`](ScriptRunner::run_from); strictly increasing between elements.
    pub tick: i32,
}

/// Why a run failed; shown to the user in an error message box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunError {
    /// The kind of failure.
    pub status: RunErrorStatus,
    /// The Lua error message, empty when the error value was not a string or number.
    pub message: String,
}

/// The kind of a [`RunError`], from the `lua_pcall` status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunErrorStatus {
    /// `LUA_ERRRUN`: `main` raised an error or is not a function.
    Runtime,
    /// `LUA_ERRMEM`: the Lua state could not allocate.
    Memory,
}

impl RunErrorStatus {
    /// Returns the original's status text, the first line of the message box.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Runtime => "Runtime error.",
            Self::Memory => "Memory allocation error.",
        }
    }
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\r\n{}", self.status.text(), self.message)
    }
}

impl std::error::Error for RunError {}

impl RunError {
    fn from_lua(error: &mlua::Error) -> Self {
        let status = if matches!(error, mlua::Error::MemoryError(_)) { RunErrorStatus::Memory } else { RunErrorStatus::Runtime };
        Self { status, message: error.to_string() }
    }
}

/// A script loaded into its own Lua state, ready to run with variable values.
#[derive(Debug)]
pub struct ScriptRunner {
    path: PathBuf,
    state: Option<State>,
}

/// The Lua state and the `pcall` wrapper captured before the script could replace `pcall`.
#[derive(Debug)]
struct State {
    lua: Lua,
    protected_call: Function,
}

impl ScriptRunner {
    /// Prepares to run the script at `path`; the file is loaded on the first [`run`](Self::run).
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), state: None }
    }

    /// Returns the script file this runner loads.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Publishes the variable values as globals, calls `main` and returns its SLIDE points.
    ///
    /// Before the call `g_Elements` is set to a new empty table; afterwards each array entry's
    /// `x`, `width` and `tick` fields are read as numbers (anything else counts as 0) and
    /// truncated. `x` is clamped to 0..=15, `width` to 1..=16-x, and entries whose tick is not
    /// greater than the last kept tick (starting from -1) are dropped.
    ///
    /// Errors while loading or executing the file are ignored, as in the original; they surface
    /// as a missing `main`. The original crashes on a non-table `g_Elements` or entry; here those
    /// count as no entries and are skipped.
    ///
    /// # Errors
    ///
    /// Returns a [`RunError`] when `main` fails or the Lua state cannot be created.
    pub fn run<'a>(&mut self, values: impl IntoIterator<Item = (&'a str, i32)>) -> Result<Vec<Element>, RunError> {
        self.run_from(0, values)
    }

    /// Like [`run`](Self::run), but adds `base` to each tick before truncating and filtering.
    ///
    /// This is how a Curved SLIDE reads its points (`FUN_1400a2890`): the tick is
    /// `(int)(lua_tick + base)`, and an entry is kept only when that absolute tick is greater
    /// than the last kept one, starting from -1.
    ///
    /// # Errors
    ///
    /// Returns a [`RunError`] when `main` fails or the Lua state cannot be created.
    pub fn run_from<'a>(
        &mut self,
        base: i32,
        values: impl IntoIterator<Item = (&'a str, i32)>,
    ) -> Result<Vec<Element>, RunError> {
        let state = match &mut self.state {
            Some(state) => state,
            None => self.state.insert(State::load(&self.path).map_err(|error| RunError::from_lua(&error))?),
        };
        state.run(base, values)
    }
}

impl State {
    fn load(path: &Path) -> mlua::Result<Self> {
        // The original calls luaL_openlibs; the debug library is left out (see docs/formats.md).
        let lua = Lua::new_with(StdLib::ALL_SAFE, LuaOptions::new())?;
        let protected_call: Function = lua.load("local pcall = pcall; return function(f) return pcall(f) end").eval()?;
        if let Ok(chunk) = lua.load(path).into_function() {
            // Errors in the chunk's top level are not reported by the original either.
            let _ = protected_call.call::<Value>(chunk);
        }
        Ok(Self { lua, protected_call })
    }

    fn run<'a>(&self, base: i32, values: impl IntoIterator<Item = (&'a str, i32)>) -> Result<Vec<Element>, RunError> {
        let globals = self.lua.globals();
        let lua_error = |error: mlua::Error| RunError::from_lua(&error);
        globals.set("g_Elements", self.lua.create_table().map_err(lua_error)?).map_err(lua_error)?;
        for (name, value) in values {
            globals.set(name, i64::from(value)).map_err(lua_error)?;
        }
        let main: Value = globals.get("main").map_err(lua_error)?;
        let (ok, error): (bool, Value) = self.protected_call.call(main).map_err(lua_error)?;
        if !ok {
            let message = self.lua.coerce_string(error).ok().flatten().map(|text| text.to_string_lossy()).unwrap_or_default();
            return Err(RunError { status: RunErrorStatus::Runtime, message });
        }
        let Value::Table(elements) = globals.get("g_Elements").map_err(lua_error)? else { return Ok(Vec::new()) };
        self.collect(&elements, base).map_err(lua_error)
    }

    fn collect(&self, elements: &Table, base: i32) -> mlua::Result<Vec<Element>> {
        let mut kept = Vec::new();
        let mut last_tick = -1;
        for index in 1..=elements.raw_len() {
            let Value::Table(entry) = elements.raw_get(index)? else { continue };
            let width = self.field(&entry, "width")?;
            let x = self.field(&entry, "x")?.clamp(0, MAX_X);
            let width = width.clamp(1, LANE_COUNT - x);
            let tick = truncate_f64(self.number(&entry, "tick")? + f64::from(base));
            if tick > last_tick {
                kept.push(Element { x, width, tick });
                last_tick = tick;
            }
        }
        Ok(kept)
    }

    /// Reads a field like `lua_getfield` plus `lua_tonumberx`, truncated to `i32`.
    fn field(&self, entry: &Table, name: &str) -> mlua::Result<i32> {
        Ok(truncate_f64(self.number(entry, name)?))
    }

    /// Reads a field like `lua_getfield` plus `lua_tonumberx`; anything but a number is 0.
    fn number(&self, entry: &Table, name: &str) -> mlua::Result<f64> {
        let value: Value = entry.get(name)?;
        Ok(self.lua.coerce_number(value)?.unwrap_or(0.0))
    }
}
