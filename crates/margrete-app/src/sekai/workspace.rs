//! The Project SEKAI editor of the main window: the level, its timeline, library, preview and
//! inspector.
//!
//! The shell switches its chart slot to [`Workspace::timeline`] in the Project SEKAI mode, docks
//! the library, preview and inspector as panes around it, and draws the editor's controls on its
//! own toolbar rows and status bar from the accessors here. Menu and toolbar commands reach the
//! editor as [`Command`]s; keys the shell's accelerators leave go to [`Workspace::key`].

// Rust guideline compliant 2026-10-09

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Bounds, FocusHandle, Focusable, Hsla, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PathPromptOptions, Pixels, Point, PromptLevel, ScrollDelta, ScrollEvent, SharedString, Task, Window,
    canvas, div, fill, prelude::*,
};
use margrete_audio::{Engine, Volumes};
use margrete_sekai::chart::{Chart, Entity as Record};
use margrete_sekai::edit::{self, Spot};
use margrete_sekai::frame::DEFAULT_SPEED;
use margrete_sekai::kinds::{Action, NoteType, Role};

use super::document::Document;
use super::form::{Form, Target};
use super::grid::{Grid, snap_beat, snap_lane};
use super::hud::ScoreTable;
use super::library::{self, Add};
use super::timeline::{self, Ghost, Marks, ScaleMark, measure_at, trim};
use super::{is_level, preview};
use crate::i18n;
use crate::shell::FrameClock;

const PLAYBACK_TIMER_INTERVAL: Duration = Duration::from_micros(8_333);
const VSYNC_GRACE: Duration = Duration::from_millis(60);

/// Snap divisions per measure of 4/4 the Division selector offers.
pub(crate) const DIVISIONS: [u32; 9] = [4, 8, 12, 16, 24, 32, 48, 64, 192];
/// Note half-widths the Width selector offers.
pub(crate) const SIZES: [f64; 9] = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0];
/// Pixels per beat at the ends of the zoom range.
const ZOOM: (f64, f64) = (16.0, 1200.0);
/// Factor one Zoom In or Zoom Out applies to the pixels per beat.
const ZOOM_STEP: f64 = 1.25;
/// Steps of the preview's note speed, and its range.
pub(crate) const SPEED_STEP: f64 = 0.5;
pub(crate) const SPEED_RANGE: (f64, f64) = (1.0, 12.0);
/// Where the playhead sits while playing, as a fraction of the timeline from the bottom.
const FOLLOW: f64 = 0.25;
/// Seconds playback runs past the last note.
const TAIL: f64 = 2.0;

/// What a press on the timeline does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tool {
    Select,
    Tap,
    Flick,
    Trace,
    Slide,
    Tick,
    Damage,
}

impl Tool {
    /// The note tools in the order of the note row and of the number keys 1 to 6.
    pub(crate) const NOTES: [Self; 6] = [Self::Tap, Self::Flick, Self::Trace, Self::Slide, Self::Tick, Self::Damage];

    /// The tool's tooltip.
    pub(crate) const fn tip(self) -> &'static str {
        match self {
            Self::Select => "Select and drag notes",
            Self::Tap => "Place tap notes",
            Self::Flick => "Place flick notes",
            Self::Trace => "Place trace notes",
            Self::Slide => "Drag out a slide",
            Self::Tick => "Add a tick to a slide",
            Self::Damage => "Place damage notes",
        }
    }

    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::Select => "S",
            Self::Tap => "1",
            Self::Flick => "2",
            Self::Trace => "3",
            Self::Slide => "4",
            Self::Tick => "5",
            Self::Damage => "6",
        }
    }

    /// The note type the tool places; none for Select.
    pub(crate) const fn note(self, critical: bool, fake: bool) -> Option<NoteType> {
        let (role, action) = match self {
            Self::Select => return None,
            Self::Tap => (Role::Single, Action::Tap),
            Self::Flick => (Role::Single, Action::Flick),
            Self::Trace => (Role::Single, Action::Trace),
            Self::Slide => (Role::Head, Action::Tap),
            Self::Tick => (Role::Single, Action::Tick),
            Self::Damage => (Role::Single, Action::Damage),
        };
        let critical = critical && !matches!(action, Action::Damage);
        Some(NoteType { fake, critical, role, action })
    }
}

/// What the shell's menus, toolbar and accelerators ask of the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    New,
    Save,
    SaveAs,
    Undo,
    Redo,
    Delete,
    SelectAll,
    Unselect,
    /// Starts playback from the playhead, or stops it.
    Play,
    ZoomIn,
    ZoomOut,
    Pen,
    Select,
}

/// A press being dragged on the timeline.
#[derive(Debug, Clone, Copy)]
enum Drag {
    /// Moving the selection; `applied` is the offset already applied, `started` whether the
    /// move has made its undo step.
    Move { beat: f64, lane: f64, applied: (f64, f64), started: bool },
    /// Dragging out a slide from `head` to `tail` (beat, lane).
    Slide { head: Spot, tail: (f64, f64) },
    /// Moving the playhead.
    Scrub,
}

struct Play {
    started: Instant,
    from: f64,
    frame_clock: FrameClock,
    last_vsync: Option<Instant>,
    time: f64,
    taps: Vec<f64>,
    next: usize,
    _music: Option<Task<()>>,
    _timer: Task<()>,
}

impl Play {
    fn real_now(&self) -> f64 {
        self.from + self.started.elapsed().as_secs_f64()
    }
}

struct CachedMarks {
    revision: u64,
    scales: Rc<Vec<ScaleMark>>,
    cameras: Rc<Vec<(usize, f64)>>,
    scores: Rc<ScoreTable>,
}

/// The Project SEKAI editor: its level and the editing state of its timeline.
pub(crate) struct Workspace {
    doc: Document,
    revision: u64,
    /// The timeline's focus, which keys need when the shell passes them on.
    focus: FocusHandle,
    tool: Tool,
    /// The note tool the Pen picks: the last one used.
    pen: Tool,
    critical: bool,
    fake: bool,
    size: f64,
    division: u32,
    /// Beat at the bottom of the timeline.
    bottom: f64,
    beat_px: f64,
    /// Playhead beat.
    cursor: f64,
    selection: HashSet<usize>,
    drag: Option<Drag>,
    ghost: Option<Ghost>,
    /// Where the timeline was last painted.
    timeline_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    play: Option<Play>,
    engine: Option<Engine>,
    music: Option<PathBuf>,
    /// Note speed of the preview, 1 to 12.
    speed: f64,
    status: SharedString,
    form: Option<Form>,
    marks_cache: Option<CachedMarks>,
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Workspace {
    /// A workspace on the level at `path`, or on a new level.
    pub(crate) fn new(path: Option<&Path>, cx: &mut Context<'_, Self>) -> Self {
        cx.background_spawn(async { super::skin::preload() }).detach();
        let prewarm = cx
            .background_executor()
            .spawn(async move { Engine::open(Volumes { music: 0.8, tap: 0.6, metronome: 0.5 }) });
        cx.spawn(async move |this, cx| {
            let engine = prewarm.await;
            let _ = this.update(cx, |this, _| {
                if this.engine.is_none() {
                    this.engine = Some(engine);
                }
            });
        })
        .detach();
        let mut status = SharedString::from("New level");
        let doc = match path.map(Document::open) {
            Some(Ok(doc)) => {
                status = format!("Opened {}", doc.title()).into();
                doc
            }
            Some(Err(message)) => {
                status = message.into();
                Document::new()
            }
            None => Document::new(),
        };
        Self {
            doc,
            revision: 0,
            focus: cx.focus_handle(),
            tool: Tool::Select,
            pen: Tool::Tap,
            critical: false,
            fake: false,
            size: 1.5,
            division: 16,
            bottom: -0.5,
            beat_px: 96.0,
            cursor: 0.0,
            selection: HashSet::new(),
            drag: None,
            ghost: None,
            timeline_bounds: Rc::new(Cell::new(None)),
            play: None,
            engine: None,
            music: None,
            speed: DEFAULT_SPEED,
            status,
            form: None,
            marks_cache: None,
        }
    }

    fn changed(&mut self, cx: &mut Context<'_, Self>) {
        self.revision += 1;
        cx.notify();
    }

    /// Applies `change` as one undo step.
    fn apply<R>(&mut self, cx: &mut Context<'_, Self>, change: impl FnOnce(&mut Chart) -> R) -> R {
        let result = self.doc.edit(change);
        self.changed(cx);
        result
    }

    fn say(&mut self, message: impl Into<SharedString>, cx: &mut Context<'_, Self>) {
        self.status = message.into();
        cx.notify();
    }

    // Selection and the library.

    /// Selects `entity` alone and moves the playhead to `beat`.
    pub(super) fn pick(&mut self, entity: usize, beat: f64, cx: &mut Context<'_, Self>) {
        self.selection.clear();
        self.selection.insert(entity);
        self.cursor = beat.max(0.0);
        self.reveal(beat);
        cx.notify();
    }

    /// Scrolls so `beat` is in view.
    fn reveal(&mut self, beat: f64) {
        let span = self.visible_beats();
        if beat < self.bottom || beat > self.bottom + span {
            self.bottom = beat - span * FOLLOW;
        }
    }

    fn visible_beats(&self) -> f64 {
        let height = self.timeline_bounds.get().map_or(600.0, |b| f64::from(f32::from(b.size.height)));
        height / self.beat_px
    }

    /// Adds a track entity at the playhead and selects it.
    pub(super) fn add(&mut self, add: Add, cx: &mut Context<'_, Self>) {
        let beat = snap_beat(self.cursor, self.division);
        let bpm = self.doc.scene().tempo.bpm(beat);
        let index = self.apply(cx, |chart| {
            let push = |chart: &mut Chart, archetype: &str| {
                chart.entities_mut().push(Record::new(archetype));
                let index = chart.entities().len() - 1;
                edit::ensure_name(chart, index);
                index
            };
            match add {
                Add::Bpm => {
                    let index = push(chart, "#BPM_CHANGE");
                    let e = &mut chart.entities_mut()[index];
                    e.set_num("#BEAT", beat);
                    e.set_num("#BPM", bpm);
                    index
                }
                Add::Group => push(chart, "#TIMESCALE_GROUP"),
                Add::Change(group) => {
                    let index = edit::add_key(chart, group, "first", "#TIMESCALE_CHANGE", beat);
                    chart.entities_mut()[index].set_num("#TIMESCALE", 1.0);
                    index
                }
                Add::Camera => {
                    let init = edit::first_of(chart, "Initialization").unwrap_or_else(|| push(chart, "Initialization"));
                    edit::add_key(chart, init, "firstCamera", "CameraChange", beat)
                }
                Add::Stage => {
                    let index = push(chart, "Stage");
                    let e = &mut chart.entities_mut()[index];
                    e.set_num("fromStart", 1.0);
                    e.set_num("untilEnd", 1.0);
                    index
                }
                Add::Mask(stage) => edit::add_key(chart, stage, "firstMaskChange", "StageMaskChange", beat),
                Add::Pivot(stage) => edit::add_key(chart, stage, "firstPivotChange", "StagePivotChange", beat),
                Add::Look(stage) => edit::add_key(chart, stage, "firstStyleChange", "StageStyleChange", beat),
            }
        });
        self.selection = HashSet::from([index]);
    }

    // The inspector.

    fn target(&self) -> Target {
        let count = self.doc.chart().entities().len();
        let mut live = self.selection.iter().copied().filter(|&i| i < count);
        match (live.next(), live.next()) {
            (None, _) => Target::Level,
            (Some(i), None) => Target::Entity(i),
            _ => Target::Many(self.selection.len()),
        }
    }

    /// Commits typed `text` to `field` of `target`.
    pub(super) fn commit_text(&mut self, target: Target, field: &str, text: &str, cx: &mut Context<'_, Self>) {
        if let Some(value) = super::inspector::parse(text) {
            self.set_field(target, field, value, cx);
        } else {
            self.say(format!("\u{201c}{text}\u{201d} is not a number"), cx);
            // Rebuilding the form restores the stored value.
            self.changed(cx);
        }
    }

    /// Sets `field` of `target` to `value`, or removes it so the default applies.
    pub(super) fn set_field(&mut self, target: Target, field: &str, value: Option<f64>, cx: &mut Context<'_, Self>) {
        match target {
            Target::Level => {
                let offset = value.unwrap_or(0.0);
                if (self.doc.chart().bgm_offset() - offset).abs() > f64::EPSILON {
                    self.apply(cx, |chart| chart.set_bgm_offset(offset));
                }
            }
            Target::Entity(index) => {
                let Some(entity) = self.doc.chart().entities().get(index) else {
                    return;
                };
                if entity.num(field) == value {
                    return;
                }
                self.apply(cx, |chart| {
                    let entity = &mut chart.entities_mut()[index];
                    match value {
                        Some(value) => entity.set_num(field, value),
                        None => entity.remove(field),
                    }
                });
            }
            Target::Many(_) => {}
        }
    }

    /// Points `field` of the note `index` at the entity `owner`.
    pub(super) fn link_field(&mut self, index: usize, field: &str, owner: usize, cx: &mut Context<'_, Self>) {
        self.apply(cx, |chart| {
            let name = edit::ensure_name(chart, owner);
            chart.entities_mut()[index].set_ref(field, Some(&name));
        });
    }

    // Files.

    /// Runs `then` once unsaved changes are saved or dismissed; does nothing when cancelled.
    pub(crate) fn settle(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<'_, Self>) + 'static,
    ) {
        if !self.doc.is_dirty() {
            then(self, window, cx);
            return;
        }
        let question = format!("Save changes to {}?", self.doc.title());
        let answer = window.prompt(PromptLevel::Info, &question, None, &["Save", "Don't save", "Cancel"], cx);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else { return };
            match choice {
                0 => {
                    let Ok((known, ask)) = this.update(cx, |this, cx| {
                        let known = this.doc.path().map(Path::to_owned);
                        let ask = known.is_none().then(|| this.ask_path(cx));
                        (known, ask)
                    }) else {
                        return;
                    };
                    let path = match (known, ask) {
                        (Some(path), _) => Some(path),
                        (None, Some(ask)) => ask.await,
                        (None, None) => None,
                    };
                    let Some(path) = path else { return };
                    this.update_in(cx, |this, window, cx| {
                        if this.write(&path, cx) {
                            then(this, window, cx);
                        }
                    })
                    .ok();
                }
                1 => {
                    this.update_in(cx, |this, window, cx| then(this, window, cx)).ok();
                }
                _ => {}
            }
        })
        .detach();
    }

    fn ask_path(&self, cx: &mut Context<'_, Self>) -> Pin<Box<dyn Future<Output = Option<PathBuf>>>> {
        let dir = self
            .doc
            .path()
            .and_then(Path::parent)
            .map(Path::to_owned)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        let name = match self.doc.path() {
            Some(_) => self.doc.title(),
            None => "level.json".to_owned(),
        };
        let chosen = cx.prompt_for_new_path(&dir, Some(&name));
        Box::pin(async move { chosen.await.ok().and_then(Result::ok).flatten() })
    }

    /// Saves to `path`; returns whether it was written.
    fn write(&mut self, path: &Path, cx: &mut Context<'_, Self>) -> bool {
        match self.doc.save_to(path) {
            Ok(()) => {
                // Saving regenerates derived entities, which renumbers the rest.
                self.selection.clear();
                self.status = format!("Saved {}", self.doc.title()).into();
                self.changed(cx);
                true
            }
            Err(error) => {
                self.say(format!("Cannot save {}: {error}", path.display()), cx);
                false
            }
        }
    }

    fn save(&mut self, choose: bool, window: &mut Window, cx: &mut Context<'_, Self>) {
        if !choose && let Some(path) = self.doc.path().map(Path::to_owned) {
            self.write(&path, cx);
            return;
        }
        let ask = self.ask_path(cx);
        cx.spawn_in(window, async move |this, cx| {
            let Some(path) = ask.await else { return };
            this.update(cx, |this, cx| this.write(&path, cx)).ok();
        })
        .detach();
    }

    fn new_level(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.settle(window, cx, |this, _, cx| {
            this.replace(Document::new(), "New level".into(), cx);
        });
    }

    /// Replaces the level with the one at `path`, or reports why it cannot.
    pub(crate) fn load(&mut self, path: &Path, cx: &mut Context<'_, Self>) {
        if !is_level(path) {
            self.say(format!("{} is not level data (.json, .gz or LevelData)", path.display()), cx);
            return;
        }
        match Document::open(path) {
            Ok(doc) => {
                let bgm = doc.bgm_path().map(Path::to_path_buf);
                let status = format!("Opened {}", doc.title()).into();
                self.replace(doc, status, cx);
                if let Some(bgm_path) = bgm
                    && self.engine().load_music(Some(&bgm_path)).is_some()
                {
                    self.music = Some(bgm_path);
                }
            }
            Err(message) => self.say(message, cx),
        }
    }

    fn replace(&mut self, doc: Document, status: SharedString, cx: &mut Context<'_, Self>) {
        self.stop(cx);
        self.doc = doc;
        self.selection.clear();
        self.cursor = 0.0;
        self.bottom = -0.5;
        self.status = status;
        self.changed(cx);
    }

    fn undo(&mut self, redo: bool, cx: &mut Context<'_, Self>) {
        let stepped = if redo { self.doc.redo() } else { self.doc.undo() };
        if stepped {
            let count = self.doc.chart().entities().len();
            self.selection.retain(|&i| i < count);
            self.changed(cx);
        }
    }

    // Playback.

    fn engine(&mut self) -> &mut Engine {
        self.engine.get_or_insert_with(|| Engine::open(Volumes { music: 0.8, tap: 0.6, metronome: 0.5 }))
    }

    /// Asks for the music playback and the preview play along.
    pub(crate) fn choose_music(window: &mut Window, cx: &mut Context<'_, Self>) {
        let options = PathPromptOptions { files: true, directories: false, multiple: false, prompt: None };
        let chosen = cx.prompt_for_paths(options);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            this.update(cx, |this, cx| {
                this.stop(cx);
                let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                if this.engine().load_music(Some(&path)).is_some() {
                    this.music = Some(path);
                    this.say(format!("Music: {name}"), cx);
                } else {
                    this.say(format!("Cannot play {name}"), cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn toggle_play(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        if self.play.is_some() {
            self.stop(cx);
            return;
        }
        let scene = Rc::clone(self.doc.scene());
        let from = scene.tempo.time(self.cursor.max(0.0));
        let mut taps: Vec<f64> =
            scene.notes.iter().filter(|n| !n.ty.fake && n.ty.is_visible() && n.time >= from).map(|n| n.time).collect();
        taps.sort_by(f64::total_cmp);
        let mut music = None;
        if self.music.is_some() {
            let position = from + scene.bgm_offset;
            let engine = self.engine();
            engine.prepare_music(position.max(0.0), 1.0);
            if position >= 0.0 {
                engine.play_music();
            } else {
                let delay = Duration::from_secs_f64(-position);
                music = Some(cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor().timer(delay).await;
                    this.update(cx, |this, _| {
                        if let Some(engine) = &this.engine {
                            engine.play_music();
                        }
                    })
                    .ok();
                }));
            }
        } else {
            self.engine();
        }
        let timer = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PLAYBACK_TIMER_INTERVAL).await;
                let keep_going = this.update(cx, Self::advance_timer).unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        });
        self.play = Some(Play {
            started: Instant::now(),
            from,
            frame_clock: FrameClock::new(0.0),
            last_vsync: None,
            time: from,
            taps,
            next: 0,
            _music: music,
            _timer: timer,
        });
        self.selection.clear();
        cx.notify();
    }

    /// Stops playback, if it runs.
    pub(crate) fn stop(&mut self, cx: &mut Context<'_, Self>) {
        if self.play.take().is_some() {
            if let Some(engine) = &mut self.engine {
                engine.stop_music();
            }
            cx.notify();
        }
    }

    fn advance_timer(&mut self, cx: &mut Context<'_, Self>) -> bool {
        let Some(play) = &mut self.play else { return false };
        let vsync_driving = play.last_vsync.is_some_and(|t| t.elapsed() < VSYNC_GRACE);
        let real = play.real_now();
        let mut crossed = false;
        while play.taps.get(play.next).is_some_and(|&t| t <= real) {
            play.next += 1;
            crossed = true;
        }
        if !vsync_driving {
            play.time = real.max(play.time);
        }
        let shown = play.time;
        if crossed && let Some(engine) = &self.engine {
            engine.tap();
        }
        let scene = self.doc.scene();
        if real > scene.end_time() + TAIL {
            self.stop(cx);
            return false;
        }
        if !vsync_driving {
            self.cursor = scene.tempo.beat(shown);
            let span = self.visible_beats();
            self.bottom = self.cursor - span * FOLLOW;
            cx.notify();
        }
        true
    }

    /// Advances playback to now: sounds crossed notes, moves the playhead, follows it.
    fn advance(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(play) = &mut self.play else { return };
        let now_instant = Instant::now();
        play.last_vsync = Some(now_instant);
        let elapsed = now_instant.duration_since(play.started).as_secs_f64();
        let real = play.from + elapsed;
        let shown = (play.from + play.frame_clock.tick(elapsed)).max(play.time);
        play.time = shown;
        let mut crossed = false;
        while play.taps.get(play.next).is_some_and(|&t| t <= real) {
            play.next += 1;
            crossed = true;
        }
        if crossed && let Some(engine) = &self.engine {
            engine.tap();
        }
        let scene = self.doc.scene();
        self.cursor = scene.tempo.beat(shown);
        if real > scene.end_time() + TAIL {
            self.stop(cx);
            return;
        }
        let span = self.visible_beats();
        self.bottom = self.cursor - span * FOLLOW;
        window.request_animation_frame();
    }

    /// Level time the preview shows.
    fn preview_time(&self) -> f64 {
        self.play.as_ref().map_or_else(|| self.doc.scene().tempo.time(self.cursor), |play| play.time)
    }

    // The timeline.

    /// The press position in timeline pixels and the timeline's grid.
    fn locate(&self, position: Point<Pixels>) -> Option<(f64, f64, Grid)> {
        let bounds = self.timeline_bounds.get()?;
        let x = f64::from(f32::from(position.x - bounds.origin.x));
        let y = f64::from(f32::from(position.y - bounds.origin.y));
        let grid = timeline::layout(
            f64::from(f32::from(bounds.size.width)),
            f64::from(f32::from(bounds.size.height)),
            self.bottom,
            self.beat_px,
        );
        Some((x, y, grid))
    }

    fn spot(&self, x: f64, y: f64, grid: &Grid) -> Spot {
        Spot { beat: snap_beat(grid.beat(y), self.division), lane: snap_lane(grid.lane(x), self.size), size: self.size }
    }

    fn on_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<'_, Self>) {
        window.focus(&self.focus, cx);
        self.stop(cx);
        let Some((x, y, grid)) = self.locate(event.position) else {
            return;
        };
        let scene = Rc::clone(self.doc.scene());
        let spot = self.spot(x, y, &grid);
        let shift = event.modifiers.shift;
        if let Some(hit) = timeline::hit(&scene, &grid, x, y) {
            if shift {
                if !self.selection.remove(&hit) {
                    self.selection.insert(hit);
                }
            } else {
                if !self.selection.contains(&hit) {
                    self.selection = HashSet::from([hit]);
                }
                // Moves are measured from the press, so notes keep their offsets from the grid.
                self.drag =
                    Some(Drag::Move { beat: grid.beat(y), lane: grid.lane(x), applied: (0.0, 0.0), started: false });
            }
            cx.notify();
            return;
        }
        match self.tool {
            Tool::Select => {
                if !shift {
                    self.selection.clear();
                }
                self.cursor = spot.beat;
                self.drag = Some(Drag::Scrub);
            }
            Tool::Slide => self.drag = Some(Drag::Slide { head: spot, tail: (spot.beat, spot.lane) }),
            Tool::Tick => {
                let Some(head) = timeline::connector_hit(&scene, &grid, x, y) else {
                    self.say("Ticks go on a slide: click on one", cx);
                    return;
                };
                let (lane, size) = timeline::connector_span(&scene, head, spot.beat).unwrap_or((spot.lane, spot.size));
                let Some(ty) = self.tool.note(self.critical, self.fake) else {
                    return;
                };
                let at = Spot { beat: spot.beat, lane, size };
                let tick = self.apply(cx, |chart| edit::insert_in_chain(chart, head, ty, at));
                self.selection = tick.into_iter().collect();
            }
            tool => {
                let Some(ty) = tool.note(self.critical, self.fake) else {
                    return;
                };
                let note = self.apply(cx, |chart| edit::add_note(chart, ty, spot));
                self.selection = HashSet::from([note]);
            }
        }
        cx.notify();
    }

    fn on_right_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<'_, Self>) {
        window.focus(&self.focus, cx);
        let Some((x, y, grid)) = self.locate(event.position) else {
            return;
        };
        if let Some(hit) = timeline::hit(self.doc.scene(), &grid, x, y) {
            self.apply(cx, |chart| edit::delete(chart, &[hit]));
            self.selection.clear();
        }
    }

    fn on_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        if self.drag.is_some() && event.pressed_button != Some(MouseButton::Left) {
            self.finish_drag(cx);
        }
        let Some((x, y, grid)) = self.locate(event.position) else {
            return;
        };
        let spot = self.spot(x, y, &grid);
        match self.drag {
            Some(Drag::Move { beat, lane, applied, started }) => {
                let step = 4.0 / f64::from(self.division);
                let offset =
                    (((grid.beat(y) - beat) / step).round() * step, ((grid.lane(x) - lane) * 2.0).round() / 2.0);
                if offset != applied {
                    let delta = (offset.0 - applied.0, offset.1 - applied.1);
                    let moved: Vec<usize> = self.selection.iter().copied().collect();
                    let shift = |chart: &mut Chart| edit::shift(chart, &moved, delta.0, delta.1);
                    if started {
                        self.doc.amend(shift);
                    } else {
                        self.doc.edit(shift);
                    }
                    self.drag = Some(Drag::Move { beat, lane, applied: offset, started: true });
                    self.changed(cx);
                }
            }
            Some(Drag::Slide { head, .. }) => {
                self.drag = Some(Drag::Slide { head, tail: (spot.beat, spot.lane) });
                self.ghost = self.tool.note(self.critical, self.fake).map(|ty| Ghost {
                    ty,
                    beat: head.beat,
                    lane: head.lane,
                    size: head.size,
                    tail: Some((spot.beat, spot.lane)),
                });
                cx.notify();
            }
            Some(Drag::Scrub) => {
                self.cursor = spot.beat;
                cx.notify();
            }
            None => {
                let over_note = timeline::hit(self.doc.scene(), &grid, x, y).is_some();
                let ghost = match self.tool.note(self.critical, self.fake) {
                    _ if over_note => None,
                    Some(ty) if self.tool == Tool::Tick => timeline::connector_hit(self.doc.scene(), &grid, x, y)
                        .and_then(|head| timeline::connector_span(self.doc.scene(), head, spot.beat))
                        .map(|(lane, size)| Ghost { ty, beat: spot.beat, lane, size, tail: None }),
                    Some(ty) => Some(Ghost { ty, beat: spot.beat, lane: spot.lane, size: spot.size, tail: None }),
                    None => None,
                };
                if ghost != self.ghost {
                    self.ghost = ghost;
                    cx.notify();
                }
            }
        }
    }

    fn on_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        self.finish_drag(cx);
    }

    pub(crate) fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    fn finish_drag(&mut self, cx: &mut Context<'_, Self>) {
        let Some(drag) = self.drag.take() else { return };
        if let Drag::Slide { head, tail } = drag {
            self.ghost = None;
            if (tail.0 - head.beat).abs() < 1e-9 {
                self.say("Drag up or down to give the slide a length", cx);
                return;
            }
            let end = Spot { beat: tail.0, lane: tail.1, size: head.size };
            let critical = self.critical;
            let (h, t) = self.apply(cx, |chart| edit::add_slide(chart, critical, head, end));
            self.selection = HashSet::from([h, t]);
        }
        cx.notify();
    }

    fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<'_, Self>) {
        let dy = match event.delta {
            ScrollDelta::Pixels(p) => f64::from(f32::from(p.y)),
            ScrollDelta::Lines(l) => f64::from(l.y) * 48.0,
        };
        if event.modifiers.control || event.modifiers.platform {
            let anchor = self.locate(event.position).map(|(_, y, grid)| (grid.beat(y), y));
            self.beat_px = (self.beat_px * (dy / 240.0).exp()).clamp(ZOOM.0, ZOOM.1);
            // Keep the beat under the pointer where it was.
            if let Some((beat, y)) = anchor {
                let height = self.timeline_bounds.get().map_or(0.0, |b| f64::from(f32::from(b.size.height)));
                self.bottom = beat - (height - y) / self.beat_px;
            }
        } else {
            self.bottom = (self.bottom + dy / self.beat_px).max(-2.0);
        }
        cx.notify();
    }

    // Keys and commands.

    fn delete_selection(&mut self, cx: &mut Context<'_, Self>) {
        if self.selection.is_empty() {
            return;
        }
        let doomed: Vec<usize> = self.selection.drain().collect();
        self.apply(cx, |chart| edit::delete(chart, &doomed));
        self.say(format!("Deleted {}", doomed.len()), cx);
    }

    fn nudge(&mut self, beats: f64, lanes: f64, cx: &mut Context<'_, Self>) {
        if self.selection.is_empty() {
            self.cursor = (self.cursor + beats).max(0.0);
            self.reveal(self.cursor);
            cx.notify();
            return;
        }
        let moved: Vec<usize> = self.selection.iter().copied().collect();
        self.apply(cx, |chart| edit::shift(chart, &moved, beats, lanes));
    }

    /// Flips critical (or fake) on the selected notes, or the placement mode without a selection.
    fn flip(&mut self, fake: bool, cx: &mut Context<'_, Self>) {
        let scene = Rc::clone(self.doc.scene());
        let notes: Vec<(usize, NoteType)> =
            self.selection.iter().filter_map(|&i| scene.note(i).map(|n| (i, n.ty))).collect();
        if notes.is_empty() {
            if fake {
                self.fake ^= true;
            } else {
                self.critical ^= true;
            }
            cx.notify();
            return;
        }
        self.apply(cx, |chart| {
            for (index, mut ty) in notes {
                if fake {
                    ty.fake ^= true;
                } else if ty.action != Action::Damage {
                    ty.critical ^= true;
                }
                edit::set_type(chart, index, ty);
            }
        });
    }

    /// Steps the snap division to the next finer (`up`) or coarser one.
    pub(crate) fn step_division(&mut self, up: bool, cx: &mut Context<'_, Self>) {
        let at = DIVISIONS.iter().position(|&d| d == self.division).unwrap_or(3);
        let next = if up { (at + 1).min(DIVISIONS.len() - 1) } else { at.saturating_sub(1) };
        self.division = DIVISIONS[next];
        cx.notify();
    }

    /// Steps the width of placed notes to the next wider (`up`) or narrower one.
    pub(crate) fn step_size(&mut self, up: bool, cx: &mut Context<'_, Self>) {
        let at = SIZES.iter().position(|&s| (s - self.size).abs() < 1e-9).unwrap_or(2);
        let next = if up { (at + 1).min(SIZES.len() - 1) } else { at.saturating_sub(1) };
        self.size = SIZES[next];
        cx.notify();
    }

    /// Steps the preview's note speed up or down.
    pub(crate) fn step_speed(&mut self, up: bool, cx: &mut Context<'_, Self>) {
        let step = if up { SPEED_STEP } else { -SPEED_STEP };
        self.set_speed(self.speed + step, cx);
    }

    /// Sets the snap division per measure of 4/4.
    pub(crate) fn set_division(&mut self, division: u32, cx: &mut Context<'_, Self>) {
        self.division = division.max(1);
        cx.notify();
    }

    /// Sets the half-width of placed notes.
    pub(crate) fn set_size(&mut self, size: f64, cx: &mut Context<'_, Self>) {
        self.size = size;
        cx.notify();
    }

    /// Sets the preview's note speed, to the nearest step in its range.
    pub(crate) fn set_speed(&mut self, speed: f64, cx: &mut Context<'_, Self>) {
        self.speed = ((speed / SPEED_STEP).round() * SPEED_STEP).clamp(SPEED_RANGE.0, SPEED_RANGE.1);
        cx.notify();
    }

    /// Zooms the timeline one step in or out, keeping the beat at its middle in place.
    fn zoom(&mut self, zoom_in: bool, cx: &mut Context<'_, Self>) {
        let middle = self.bottom + self.visible_beats() / 2.0;
        let factor = if zoom_in { ZOOM_STEP } else { ZOOM_STEP.recip() };
        self.beat_px = (self.beat_px * factor).clamp(ZOOM.0, ZOOM.1);
        self.bottom = middle - self.visible_beats() / 2.0;
        cx.notify();
    }

    /// Whether `command` can run now; the shell greys its menu entry and button otherwise.
    pub(crate) fn can(&self, command: Command) -> bool {
        match command {
            Command::Undo => self.doc.can_undo(),
            Command::Redo => self.doc.can_redo(),
            Command::Delete | Command::Unselect => !self.selection.is_empty(),
            Command::ZoomIn => self.beat_px < ZOOM.1,
            Command::ZoomOut => self.beat_px > ZOOM.0,
            Command::New
            | Command::Save
            | Command::SaveAs
            | Command::SelectAll
            | Command::Play
            | Command::Pen
            | Command::Select => true,
        }
    }

    /// Runs `command`.
    pub(crate) fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<'_, Self>) {
        match command {
            Command::New => self.new_level(window, cx),
            Command::Save => self.save(false, window, cx),
            Command::SaveAs => self.save(true, window, cx),
            Command::Undo => self.undo(false, cx),
            Command::Redo => self.undo(true, cx),
            Command::Delete => self.delete_selection(cx),
            Command::SelectAll => {
                self.selection = self.doc.scene().notes.iter().map(|n| n.entity).collect();
                cx.notify();
            }
            Command::Unselect => {
                self.selection.clear();
                cx.notify();
            }
            Command::Play => self.toggle_play(window, cx),
            Command::ZoomIn => self.zoom(true, cx),
            Command::ZoomOut => self.zoom(false, cx),
            Command::Pen => self.set_tool(self.pen, cx),
            Command::Select => self.set_tool(Tool::Select, cx),
        }
    }

    /// Acts on an unmodified key the shell's accelerators left; returns whether it did.
    ///
    /// Space plays, Delete removes the selection, Esc drops it, the arrows move it (or the
    /// playhead), C and F flip critical and fake, [ and ] step the division, - and = the width,
    /// and 1 to 6 pick the note type, as in the CHUNITHM editor.
    pub(crate) fn key(&mut self, keystroke: &Keystroke, window: &mut Window, cx: &mut Context<'_, Self>) -> bool {
        let held = keystroke.modifiers;
        if held.control || held.alt || held.platform {
            return false;
        }
        let step = 4.0 / f64::from(self.division);
        match keystroke.key.as_str() {
            "space" => self.toggle_play(window, cx),
            "delete" | "backspace" => self.delete_selection(cx),
            "escape" => {
                self.selection.clear();
                cx.notify();
            }
            "up" => self.nudge(step, 0.0, cx),
            "down" => self.nudge(-step, 0.0, cx),
            "left" => self.nudge(0.0, -0.5, cx),
            "right" => self.nudge(0.0, 0.5, cx),
            "c" => self.flip(false, cx),
            "f" => self.flip(true, cx),
            "[" => self.step_division(false, cx),
            "]" => self.step_division(true, cx),
            "-" => self.step_size(false, cx),
            "=" => self.step_size(true, cx),
            digit => {
                let Some(&tool) =
                    digit.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| Tool::NOTES.get(n))
                else {
                    return false;
                };
                self.set_note(tool, cx);
            }
        }
        true
    }

    // What the shell's toolbar rows and status bar show.

    /// The tool a press on the timeline uses.
    pub(crate) const fn tool(&self) -> Tool {
        self.tool
    }

    /// Makes `tool` the one a press on the timeline uses.
    pub(crate) fn set_tool(&mut self, tool: Tool, cx: &mut Context<'_, Self>) {
        self.tool = tool;
        if tool != Tool::Select {
            self.pen = tool;
        }
        self.ghost = None;
        cx.notify();
    }

    pub(crate) fn set_note(&mut self, tool: Tool, cx: &mut Context<'_, Self>) {
        if self.tool == Tool::Select {
            self.pen = tool;
            cx.notify();
        } else {
            self.set_tool(tool, cx);
        }
    }

    /// The note tool the Pen picks, and the note palette shows as chosen.
    pub(crate) const fn pen(&self) -> Tool {
        self.pen
    }

    /// Whether placed notes are critical.
    pub(crate) const fn critical(&self) -> bool {
        self.critical
    }

    /// Whether placed notes are fake.
    pub(crate) const fn fake(&self) -> bool {
        self.fake
    }

    /// Flips whether placed notes are fake (`fake`) or critical.
    pub(crate) fn toggle_mode(&mut self, fake: bool, cx: &mut Context<'_, Self>) {
        if fake {
            self.fake ^= true;
        } else {
            self.critical ^= true;
        }
        self.ghost = None;
        cx.notify();
    }

    /// The snap division per measure of 4/4.
    pub(crate) const fn division(&self) -> u32 {
        self.division
    }

    /// The half-width of placed notes.
    pub(crate) const fn size(&self) -> f64 {
        self.size
    }

    /// The preview's note speed.
    pub(crate) const fn speed(&self) -> f64 {
        self.speed
    }

    /// Whether playback runs.
    pub(crate) const fn is_playing(&self) -> bool {
        self.play.is_some()
    }

    /// Whether the level has changes that are not saved.
    pub(crate) fn is_dirty(&self) -> bool {
        self.doc.is_dirty()
    }

    /// The level's file name, for the window title.
    pub(crate) fn title(&self) -> String {
        self.doc.title()
    }

    /// The last message, for the left of the status bar.
    pub(crate) fn status(&self) -> SharedString {
        self.status.clone()
    }

    /// The readouts at the right of the status bar, as the CHUNITHM editor shows its own: the
    /// playhead's tempo, measure and beat, then the width of placed notes and the division.
    pub(crate) fn facts(&self) -> Vec<String> {
        let scene = self.doc.scene();
        let (measure, beat) = measure_at(&scene.bpms, self.cursor);
        vec![
            format!("BPM {:.2}", scene.tempo.bpm(self.cursor)),
            format!("Bar {measure} : {beat}"),
            format!("{} {}", i18n::ui("Width", "幅"), trim(self.size * 2.0)),
            format!("1/{}", self.division),
        ]
    }

    // The panes.

    /// Advances playback and rebuilds the inspector for a changed selection or level; the
    /// shell calls it before it draws the editor.
    pub(crate) fn prepare(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        self.advance(window, cx);
        if self.marks_cache.as_ref().is_none_or(|c| c.revision != self.revision) {
            let scene = self.doc.scene();
            let entities = self.doc.chart().entities();
            let many = scene.groups.len() > 1;
            let mut scales: Vec<ScaleMark> = scene
                .groups
                .iter()
                .enumerate()
                .flat_map(|(g, group)| group.changes.iter().map(move |&c| (g, c)))
                .filter_map(|(g, c)| {
                    let e = entities.get(c)?;
                    let scale = e.num_or("#TIMESCALE", 1.0);
                    let label = if many { format!("G{} {scale:.3}", g + 1) } else { format!("{scale:.3}") };
                    Some(ScaleMark { entity: c, beat: e.num_or("#BEAT", 0.0), label })
                })
                .collect();
            scales.sort_by(|a, b| a.beat.total_cmp(&b.beat));
            let cameras = scene
                .camera_entities
                .iter()
                .map(|&c| (c, entities.get(c).map_or(0.0, |e| e.num_or("#BEAT", 0.0))))
                .collect();
            let scores = Rc::new(ScoreTable::build(scene));
            self.marks_cache = Some(CachedMarks {
                revision: self.revision,
                scales: Rc::new(scales),
                cameras: Rc::new(cameras),
                scores,
            });
        }
        let target = self.target();
        if self.form.as_ref().is_none_or(|f| f.key() != (target, self.revision)) {
            let scene = Rc::clone(self.doc.scene());
            self.form = Some(Form::build(target, self.revision, self.doc.chart(), &scene, window, cx));
        }
    }

    /// The timeline, which takes the chart slot of the main window.
    pub(crate) fn timeline(&self, cx: &mut Context<'_, Self>) -> AnyElement {
        let scene = Rc::clone(self.doc.scene());
        let (scales, cameras) = self
            .marks_cache
            .as_ref()
            .map_or_else(|| (Rc::new(Vec::new()), Rc::new(Vec::new())), |c| (Rc::clone(&c.scales), Rc::clone(&c.cameras)));
        let (bottom, beat_px) = (self.bottom, self.beat_px);
        let parts = Marks {
            scene,
            scales,
            cameras,
            grid: timeline::layout(0.0, 0.0, bottom, beat_px),
            selection: self.selection.clone(),
            cursor: self.cursor,
            ghost: self.ghost,
        };
        let cell = Rc::clone(&self.timeline_bounds);
        let span = self.visible_beats().max(1.0);
        let last_beat = self
            .doc
            .scene()
            .notes
            .iter()
            .map(|n| n.beat)
            .fold(0.0_f64, f64::max)
            .max(self.cursor)
            .max(self.bottom);
        let max_bottom = ((last_beat / 16.0).ceil() * 16.0 + 16.0).max(span * 1.5).max(self.bottom);
        let weak = cx.entity().downgrade();
        let timeline_bar = crate::scroll_frame::TimelineScrollbar::new(
            "sekai-timeline-scrollbar",
            -2.0,
            max_bottom,
            span,
            self.bottom,
            move |target, _, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.bottom = target.max(-2.0);
                    cx.notify();
                });
            },
        )
        .marker(self.cursor);
        div()
            .id("sekai-timeline")
            .size_full()
            .flex()
            .flex_row()
            .track_focus(&self.focus)
            .on_scroll(cx.listener(Self::on_scroll))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .cursor_crosshair()
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, cx| {
                                cell.set(Some(bounds));
                                let grid = timeline::layout(
                                    f64::from(f32::from(bounds.size.width)),
                                    f64::from(f32::from(bounds.size.height)),
                                    bottom,
                                    beat_px,
                                );
                                timeline::paint(bounds, &Marks { grid, ..parts }, window, cx);
                            },
                        )
                        .size_full(),
                    )
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::on_down))
                    .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_down))
                    .on_mouse_move(cx.listener(Self::on_move))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_up)),
            )
            .child(timeline_bar)
            .into_any_element()
    }

    /// The Library pane: the tempo, timescale, camera and stage tracks.
    pub(crate) fn library(&self, cx: &mut Context<'_, Self>) -> AnyElement {
        library::render(self.doc.chart(), self.doc.scene(), &self.selection, cx)
    }

    /// The Inspector pane: the fields of the selected entity, or of the level.
    pub(crate) fn inspector(&self, cx: &mut Context<'_, Self>) -> AnyElement {
        self.form.as_ref().map_or_else(|| div().into_any_element(), |form| form.render(cx))
    }

    /// The Preview pane: the playfield in perspective at the playhead, filling the pane.
    pub(crate) fn preview(&self) -> AnyElement {
        let scene = Rc::clone(self.doc.scene());
        let scores = self
            .marks_cache
            .as_ref()
            .map_or_else(|| Rc::new(ScoreTable::build(&scene)), |c| Rc::clone(&c.scores));
        let jacket = self.doc.jacket_bytes();
        let (time, speed) = (self.preview_time(), self.speed);
        let backdrop: Hsla = gpui::rgb(0x07_070a).into();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                window.paint_quad(fill(bounds, backdrop));
                preview::paint(
                    umiguri::render::fit_16_9(bounds),
                    &scene,
                    &scores,
                    jacket.as_deref(),
                    time,
                    speed,
                    window,
                );
            },
        )
        .size_full()
        .into_any_element()
    }
}
