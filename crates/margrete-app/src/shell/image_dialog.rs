//! File > Convert Chart to Image: dialog 496, which previews the chart drawn by
//! `margrete-image` and saves it as PNG (`FUN_1400de520`, `FUN_1400237f0`).
//!
//! The dialog gets a copy of the chart when it opens and is modal. Its check boxes "Display
//! music info" and "Extended Field (48 lanes)" draw the image again; the preview below them
//! shows it at full size and scrolls, starting at its bottom. Save asks for a file name and
//! writes the PNG (`FUN_14002c150`), then reports the result in a message box. The layout,
//! the colors and the scrolling were measured on the original running under Wine
//! (`docs/chart-image.md`).

// Rust guideline compliant 2026-10-09

use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, CursorStyle, Div, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, PromptLevel, RenderImage, ResizeEdge, ScrollDelta, ScrollWheelEvent, Window, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowKind, WindowOptions, div, img, point, prelude::*, px, rgb, size,
};
use image::{Frame, RgbaImage};
use margrete_image::{ChartImage, NoteIcons, Options};
use margrete_model::Chart;

use super::bookmark_dialog::mnemonic;
use super::compat_dialog::{CHECK_COLORS, CHECK_MARK, CHECK_SIZE};
use super::menubar::{BAR, TEXT, runs};
use super::script_dialog::{SCROLL_BAR, SCROLL_BORDER, SCROLL_FILL, SCROLL_TRACK};
use super::snap_dialog::{BUTTON_SIZE, CAPTION, FIELD, FOCUS, THICK, dlu_x, dlu_y, render_caption};
use super::{LINES_PER_NOTCH, Shell};
use crate::{fonts, i18n, settings};

/// Title of the dialog (template 496).
fn title() -> &'static str {
    i18n::dialog(496, "Convert chart to image")
}
/// The messages after Save: failed and succeeded (string table).
const EXPORT_FAILED: u16 = 352;
const EXPORTED: u16 = 384;

/// Size of the client area in dialog units; the window adds the caption.
const CLIENT: (i32, i32) = (505, 292);
/// Left, top, width and height of Save in dialog units.
const SAVE_AT: [i32; 4] = [12, 6, 48, 14];
/// Top of Close in dialog units, and its distance from the right edge in pixels, as measured
/// (the template puts it 2 pixels further right).
const CLOSE_TOP: i32 = 6;
const CLOSE_RIGHT: f32 = 21.0;
/// Left and top of the two check box controls in dialog units, the box inside a control, and
/// the label's line box from the box.
const CHECKS_AT: [(i32, i32); 2] = [(72, 6), (72, 18)];
const CHECK_BOX: (f32, f32) = (2.0, 4.0);
const CHECK_LABEL: (f32, f32) = (19.0, -1.0);
/// Top of the preview in dialog units; it fills the client area below.
const PREVIEW_TOP: i32 = 42;
/// Pixels an arrow click or a wheel notch scrolls (a notch measured under Wine).
const SCROLL_STEP: i32 = 128;
/// Shortest scroll bar thumb, as Wine draws it (`SCROLL_MIN_THUMB`; not observed).
const MIN_THUMB: i32 = 8;
/// Width of the resize grips along the window's edges.
const GRIP: f32 = 4.0;
/// Widest piece of the image uploaded as one texture, so that long charts stay within what
/// a GPU texture can hold.
const TILE: u32 = 2048;
/// Pixels of the up and down arrows, from the arrow button's top left corner: column, row and
/// gray level. Wine's theme draws them anti-aliased, unlike the arrows of the Script SLIDE panel.
const ARROW_UP: [(u8, u8, u8); 23] = [
    (7, 6, 0xfd),
    (8, 6, 0x89),
    (6, 7, 0xf8),
    (7, 7, 0x5d),
    (8, 7, 0x44),
    (9, 7, 0x61),
    (10, 7, 0xf9),
    (5, 8, 0xed),
    (6, 8, 0x47),
    (7, 8, 0xa4),
    (9, 8, 0x9f),
    (10, 8, 0x49),
    (11, 8, 0xef),
    (4, 9, 0xe3),
    (5, 9, 0x40),
    (6, 9, 0xbf),
    (10, 9, 0xbb),
    (11, 9, 0x3c),
    (12, 9, 0xe1),
    (4, 10, 0xe6),
    (5, 10, 0xd7),
    (11, 10, 0xd2),
    (12, 10, 0xe1),
];
const ARROW_DOWN: [(u8, u8, u8); 24] = [
    (4, 6, 0xe2),
    (5, 6, 0xd2),
    (11, 6, 0xd7),
    (12, 6, 0xe6),
    (4, 7, 0xe4),
    (5, 7, 0x3d),
    (6, 7, 0xb5),
    (10, 7, 0xc5),
    (11, 7, 0x39),
    (12, 7, 0xda),
    (5, 8, 0xf2),
    (6, 8, 0x4d),
    (7, 8, 0x99),
    (9, 8, 0xab),
    (10, 8, 0x42),
    (11, 8, 0xea),
    (6, 9, 0xfa),
    (7, 9, 0x67),
    (8, 9, 0x48),
    (9, 9, 0x56),
    (10, 9, 0xf5),
    (7, 10, 0xfd),
    (8, 10, 0x86),
    (9, 10, 0xfd),
];

/// A direction of the preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Horizontal,
    Vertical,
}

/// A scroll bar thumb being dragged, and where the pointer holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    axis: Axis,
    grab: f32,
}

/// The preview's scroll bars for an image of `image` pixels in a view of `view` pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    image: (i32, i32),
    /// Whether the horizontal and the vertical bar are shown.
    bars: (bool, bool),
    /// The part of the view the image shows in, without the bars.
    page: (i32, i32),
}

impl Layout {
    /// A bar is shown when the image does not fit; one bar can make the other necessary.
    fn new(image: (i32, i32), view: (i32, i32)) -> Self {
        let bar = SCROLL_BAR as i32;
        let mut vertical = image.1 > view.1;
        let horizontal = image.0 > view.0 - if vertical { bar } else { 0 };
        if horizontal && !vertical {
            vertical = image.1 > view.1 - bar;
        }
        let page = (view.0 - if vertical { bar } else { 0 }, view.1 - if horizontal { bar } else { 0 });
        Self { image, bars: (horizontal, vertical), page }
    }

    /// The image's length and the page along `axis`.
    fn along(&self, axis: Axis) -> (i32, i32) {
        match axis {
            Axis::Horizontal => (self.image.0, self.page.0),
            Axis::Vertical => (self.image.1, self.page.1),
        }
    }

    /// `scroll` kept within the image.
    fn clamp(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let max = |(total, page): (i32, i32)| (total - page).max(0);
        (x.clamp(0, max(self.along(Axis::Horizontal))), y.clamp(0, max(self.along(Axis::Vertical))))
    }
}

/// The start and the length in pixels of a bar's thumb, from the bar's start, for an image
/// `total` pixels long in a page `page` pixels long scrolled by `scroll`. `None` when the
/// thumb does not fit in the track.
fn thumb(total: i32, page: i32, scroll: i32) -> Option<(i32, i32)> {
    let bar = SCROLL_BAR as i32;
    let track = page - 2 * bar;
    if total <= page || track <= 0 {
        return None;
    }
    let length = (i64::from(track) * i64::from(page) / i64::from(total)) as i32;
    let length = length.max(MIN_THUMB);
    if length > track {
        return None;
    }
    let free = i64::from(track - length);
    Some((bar + (free * i64::from(scroll) / i64::from(total - page)) as i32, length))
}

/// The scroll position for a thumb dragged so that it starts `start` pixels from the bar's
/// start.
fn scroll_for_thumb(total: i32, page: i32, start: f32) -> i32 {
    let Some((_, length)) = thumb(total, page, 0) else { return 0 };
    let free = page - 2 * SCROLL_BAR as i32 - length;
    let offset = (start - SCROLL_BAR).round() as i64;
    let position = offset * i64::from(total - page) / i64::from(free.max(1));
    i32::try_from(position).unwrap_or(0).clamp(0, total - page)
}

/// A drawn image and its pieces as textures.
#[derive(Debug)]
struct Drawn {
    image: ChartImage,
    tiles: Vec<Arc<RenderImage>>,
}

impl Drawn {
    fn new(image: ChartImage) -> Self {
        let (width, height) = (image.width(), image.height());
        let rgba = image.to_rgba();
        let row = width as usize * 4;
        let tiles = (0..width.div_ceil(TILE))
            .filter_map(|index| {
                let left = index * TILE;
                let tile_width = TILE.min(width - left);
                let mut pixels = Vec::with_capacity(tile_width as usize * height as usize * 4);
                for y in 0..height as usize {
                    let start = y * row + left as usize * 4;
                    pixels.extend_from_slice(&rgba[start..start + tile_width as usize * 4]);
                }
                // GPUI expects BGRA.
                for pixel in pixels.as_chunks_mut::<4>().0 {
                    pixel.swap(0, 2);
                }
                let pixels = RgbaImage::from_raw(tile_width, height, pixels)?;
                Some(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
            })
            .collect();
        Self { image, tiles }
    }

    fn size(&self) -> (i32, i32) {
        (self.image.width() as i32, self.image.height() as i32)
    }
}

/// Dialog 496.
#[derive(Debug)]
pub(super) struct ImageDialog {
    chart: Rc<Chart>,
    icons: Result<NoteIcons, String>,
    options: Options,
    drawn: Result<Drawn, String>,
    /// Pixels scrolled right and down; the vertical one starts at the bottom.
    scroll: (i32, i32),
    drag: Option<Drag>,
    /// The folder Save starts in.
    directory: PathBuf,
    focus: FocusHandle,
}

impl ImageDialog {
    fn new(chart: Rc<Chart>, directory: PathBuf, cx: &mut Context<Self>) -> Self {
        let icons = NoteIcons::load(&settings::app_dir()).map_err(|e| e.to_string());
        let mut dialog = Self {
            chart,
            icons,
            options: Options::default(),
            drawn: Err(String::new()),
            scroll: (0, i32::MAX),
            drag: None,
            directory,
            focus: cx.focus_handle(),
        };
        dialog.drawn = dialog.draw();
        dialog
    }

    /// Options of the dialog's window, centered on `parent`.
    fn window_options(parent: Bounds<Pixels>) -> WindowOptions {
        let size = size(px(dlu_x(CLIENT.0)), px(CAPTION.0 + dlu_y(CLIENT.1)));
        let origin = parent.center() - point(size.width / 2.0, size.height / 2.0);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds { origin, size })),
            titlebar: Some(gpui::TitlebarOptions { title: Some(title().into()), ..Default::default() }),
            kind: WindowKind::Floating,
            is_resizable: true,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Opaque,
            window_decorations: Some(WindowDecorations::Client),
            app_id: Some("margrete".into()),
            ..Default::default()
        }
    }

    /// Draws the chart with the current options.
    fn draw(&self) -> Result<Drawn, String> {
        let icons = self.icons.as_ref().map_err(Clone::clone)?;
        let image = margrete_image::render(&self.chart, self.options, icons, fonts::REGULAR).map_err(|e| e.to_string())?;
        Ok(Drawn::new(image))
    }

    /// Ticks or clears a check box and draws the image again, keeping the scroll position.
    fn toggle(&mut self, extended_field: bool, window: &mut Window, cx: &mut Context<Self>) {
        if extended_field {
            self.options.extended_field = !self.options.extended_field;
        } else {
            self.options.music_info = !self.options.music_info;
        }
        let drawn = self.draw();
        if let Ok(old) = std::mem::replace(&mut self.drawn, drawn) {
            for tile in old.tiles {
                window.drop_image(tile).ok();
            }
        }
        cx.notify();
    }

    /// Asks for a file name and saves the image there as PNG; `.png` is added to a name
    /// without an extension, as the file dialog's filter does.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_new_path(&self.directory, None);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else { return };
            this.update_in(cx, |this, window, cx| {
                let path = with_png_extension(path);
                let saved = this
                    .drawn
                    .as_ref()
                    .ok()
                    .and_then(|drawn| drawn.image.to_png().ok())
                    .is_some_and(|png| fs::write(&path, png).is_ok());
                let (level, text) = if saved {
                    (PromptLevel::Info, i18n::string(EXPORTED))
                } else {
                    (PromptLevel::Critical, i18n::string(EXPORT_FAILED))
                };
                // The answer changes nothing.
                drop(window.prompt(level, text, None, &["OK"], cx));
            })
            .ok();
        })
        .detach();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog without edit fields takes a mnemonic with or without Alt.
        match event.keystroke.key.as_str() {
            "escape" | "enter" => window.remove_window(),
            "s" => self.save(window, cx),
            "i" => self.toggle(false, window, cx),
            "x" => self.toggle(true, window, cx),
            _ => {}
        }
    }

    /// The scroll bars of the preview, for the window's current size.
    fn layout(&self, window: &Window) -> Option<Layout> {
        let drawn = self.drawn.as_ref().ok()?;
        let viewport = window.viewport_size();
        let view = (f32::from(viewport.width) as i32, f32::from(viewport.height) as i32 - preview_top() as i32);
        Some(Layout::new(drawn.size(), view))
    }

    fn scroll_by(&mut self, layout: &Layout, (x, y): (i32, i32)) {
        self.scroll = layout.clamp((self.scroll.0.saturating_add(x), self.scroll.1.saturating_add(y)));
    }

    fn on_scroll_wheel(&mut self, event: &ScrollWheelEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(layout) = self.layout(window) else { return };
        let (x, y) = match event.delta {
            ScrollDelta::Lines(lines) => {
                let step = SCROLL_STEP as f32 / LINES_PER_NOTCH;
                ((lines.x * step) as i32, (lines.y * step) as i32)
            }
            ScrollDelta::Pixels(pixels) => (f32::from(pixels.x) as i32, f32::from(pixels.y) as i32),
        };
        self.scroll_by(&layout, (-x, -y));
        cx.notify();
    }

    /// A press on a scroll bar: an arrow moves a step, the track a page, and the thumb starts a
    /// drag.
    fn press_scroll_bar(&mut self, axis: Axis, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(layout) = self.layout(window) else { return };
        let (total, page) = layout.along(axis);
        let (at, scroll) = match axis {
            Axis::Horizontal => (f32::from(event.position.x), self.scroll.0),
            Axis::Vertical => (f32::from(event.position.y) - preview_top(), self.scroll.1),
        };
        let step = |amount: i32| match axis {
            Axis::Horizontal => (amount, 0),
            Axis::Vertical => (0, amount),
        };
        let thumb = thumb(total, page, scroll);
        if at < SCROLL_BAR {
            self.scroll_by(&layout, step(-SCROLL_STEP));
        } else if at >= page as f32 - SCROLL_BAR {
            self.scroll_by(&layout, step(SCROLL_STEP));
        } else if let Some((start, length)) = thumb {
            if at < start as f32 {
                self.scroll_by(&layout, step(-page));
            } else if at >= (start + length) as f32 {
                self.scroll_by(&layout, step(page));
            } else {
                self.drag = Some(Drag { axis, grab: at - start as f32 });
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else { return };
        if !event.dragging() {
            self.drag = None;
            return;
        }
        let Some(layout) = self.layout(window) else { return };
        let (total, page) = layout.along(drag.axis);
        match drag.axis {
            Axis::Horizontal => self.scroll.0 = scroll_for_thumb(total, page, f32::from(event.position.x) - drag.grab),
            Axis::Vertical => {
                self.scroll.1 = scroll_for_thumb(total, page, f32::from(event.position.y) - preview_top() - drag.grab);
            }
        }
        cx.notify();
    }

    /// A push button with left, top, width and height `at` in window coordinates; the default
    /// button gets the thick frame.
    fn render_button(
        at: [f32; 4],
        label: &'static str,
        default: bool,
        click: fn(&mut Self, &mut Window, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let [left, top, width, height] = at;
        let button = div()
            .id(label)
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .h(px(height))
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(FIELD))
            .child(mnemonic(label))
            .on_click(cx.listener(move |this, _, window, cx| click(this, window, cx)));
        if default { button.border(px(THICK)).border_color(rgb(FOCUS.0)) } else { button }
    }

    /// Check box `index` and its label; a click on either ticks or clears it.
    fn render_check(&self, index: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let (label, checked) = match index {
            0 => (i18n::dialog(496, "Display music &info"), self.options.music_info),
            _ => (i18n::dialog(496, "E&xtended Field (48 lanes)"), self.options.extended_field),
        };
        let (left, top) = CHECKS_AT[index];
        let at = (dlu_x(left) + CHECK_BOX.0, CAPTION.0 + dlu_y(top) + CHECK_BOX.1);
        let mark = checked.then(|| runs(&CHECK_MARK, rgb(CHECK_COLORS.1)));
        div()
            .id(("image-check", index))
            .absolute()
            .left(px(at.0))
            .top(px(at.1))
            .child(div().absolute().left_0().top_0().size(px(CHECK_SIZE)).border_1().border_color(rgb(CHECK_COLORS.0)))
            .children(mark.into_iter().flatten())
            // The label is in the flow, so that the control has its size and takes clicks.
            .pl(px(CHECK_LABEL.0))
            .child(div().relative().top(px(CHECK_LABEL.1)).whitespace_nowrap().child(mnemonic(label)))
            .on_click(cx.listener(move |this, _, window, cx| this.toggle(index == 1, window, cx)))
    }

    /// The preview: the image at full size, or why it could not be drawn, and its scroll bars.
    fn render_preview(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let preview = div()
            .id("image-preview")
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .top(px(preview_top()))
            .overflow_hidden()
            .bg(rgb(FIELD))
            .on_scroll_wheel(cx.listener(Self::on_scroll_wheel));
        let layout = self.layout(window);
        let (Ok(drawn), Some(layout)) = (&self.drawn, layout) else {
            let message = self.drawn.as_ref().err().cloned().unwrap_or_default();
            return preview.child(message).into_any_element();
        };
        self.scroll = layout.clamp(self.scroll);
        let (sx, sy) = self.scroll;
        let height = drawn.size().1;
        let tiles = drawn.tiles.iter().enumerate().filter_map(|(index, tile)| {
            let left = index as i32 * TILE as i32 - sx;
            let width = tile.size(0).width.0;
            (left < layout.page.0 && left + width > 0).then(|| {
                img(Arc::clone(tile))
                    .absolute()
                    .left(px(left as f32))
                    .top(px(-sy as f32))
                    .w(px(width as f32))
                    .h(px(height as f32))
            })
        });
        let page = div().absolute().left_0().top_0().w(px(layout.page.0 as f32)).h(px(layout.page.1 as f32)).overflow_hidden();
        let mut preview = preview.child(page.children(tiles));
        if layout.bars.0 {
            preview = preview.child(self.render_scroll_bar(Axis::Horizontal, &layout, cx));
        }
        if layout.bars.1 {
            preview = preview.child(self.render_scroll_bar(Axis::Vertical, &layout, cx));
        }
        if layout.bars.0 && layout.bars.1 {
            preview = preview.child(
                div()
                    .absolute()
                    .left(px(layout.page.0 as f32))
                    .top(px(layout.page.1 as f32))
                    .size(px(SCROLL_BAR))
                    .bg(rgb(SCROLL_TRACK)),
            );
        }
        preview.into_any_element()
    }

    /// A scroll bar along `axis`, drawn as Wine's light theme draws it.
    fn render_scroll_bar(&self, axis: Axis, layout: &Layout, cx: &mut Context<Self>) -> AnyElement {
        let (total, page) = layout.along(axis);
        let scroll = match axis {
            Axis::Horizontal => self.scroll.0,
            Axis::Vertical => self.scroll.1,
        };
        // A raised part of the bar, `length` pixels long from `start`.
        let raised = |start: f32, length: f32| {
            let part = div().absolute().rounded(px(2.0)).border_1().border_color(rgb(SCROLL_BORDER)).bg(rgb(SCROLL_FILL));
            match axis {
                Axis::Horizontal => part.top_0().left(px(start)).w(px(length)).h(px(SCROLL_BAR)),
                Axis::Vertical => part.left_0().top(px(start)).w(px(SCROLL_BAR)).h(px(length)),
            }
        };
        let transposed = axis == Axis::Horizontal;
        let length = page as f32;
        let bar = div().id(("image-scroll-bar", axis as usize)).absolute().bg(rgb(SCROLL_TRACK));
        let bar = match axis {
            Axis::Horizontal => bar.left_0().top(px(layout.page.1 as f32)).w(px(length)).h(px(SCROLL_BAR)),
            Axis::Vertical => bar.top_0().left(px(layout.page.0 as f32)).w(px(SCROLL_BAR)).h(px(length)),
        };
        bar.child(raised(0.0, SCROLL_BAR).children(arrow(&ARROW_UP, transposed)))
            .children(thumb(total, page, scroll).map(|(start, length)| raised(start as f32, length as f32)))
            .child(raised(length - SCROLL_BAR, SCROLL_BAR).children(arrow(&ARROW_DOWN, transposed)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| this.press_scroll_bar(axis, event, window, cx)),
            )
            .into_any_element()
    }
}

/// The pixels of an arrow, inside its button's 1-pixel frame. The horizontal bar's arrows are
/// the vertical ones `transposed` (not observed: the reference charts fit the view's width).
fn arrow(pixels: &'static [(u8, u8, u8)], transposed: bool) -> impl Iterator<Item = Div> {
    pixels.iter().map(move |&(x, y, gray)| {
        let (x, y) = if transposed { (y, x) } else { (x, y) };
        let color = u32::from(gray) * 0x01_0101;
        div().absolute().left(px(f32::from(x) - 1.0)).top(px(f32::from(y) - 1.0)).size(px(1.0)).bg(rgb(color))
    })
}

/// Top of the preview in window coordinates.
fn preview_top() -> f32 {
    CAPTION.0 + dlu_y(PREVIEW_TOP)
}

/// `path` with `.png` added when it has no extension.
fn with_png_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() { path } else { path.with_extension("png") }
}

/// The grips along the window's edges and at its corners, which resize it.
fn render_grips() -> impl Iterator<Item = AnyElement> {
    [
        (ResizeEdge::Top, CursorStyle::ResizeUpDown),
        (ResizeEdge::Bottom, CursorStyle::ResizeUpDown),
        (ResizeEdge::Left, CursorStyle::ResizeLeftRight),
        (ResizeEdge::Right, CursorStyle::ResizeLeftRight),
        (ResizeEdge::TopLeft, CursorStyle::ResizeUpLeftDownRight),
        (ResizeEdge::BottomRight, CursorStyle::ResizeUpLeftDownRight),
        (ResizeEdge::TopRight, CursorStyle::ResizeUpRightDownLeft),
        (ResizeEdge::BottomLeft, CursorStyle::ResizeUpRightDownLeft),
    ]
    .into_iter()
    .map(|(edge, cursor)| {
        let grip = div().absolute().cursor(cursor).on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.start_window_resize(edge);
            cx.stop_propagation();
        });
        let grip = match edge {
            ResizeEdge::Top => grip.top_0().left(px(GRIP)).right(px(GRIP)).h(px(GRIP)),
            ResizeEdge::Bottom => grip.bottom_0().left(px(GRIP)).right(px(GRIP)).h(px(GRIP)),
            ResizeEdge::Left => grip.left_0().top(px(GRIP)).bottom(px(GRIP)).w(px(GRIP)),
            ResizeEdge::Right => grip.right_0().top(px(GRIP)).bottom(px(GRIP)).w(px(GRIP)),
            ResizeEdge::TopLeft => grip.top_0().left_0().size(px(GRIP)),
            ResizeEdge::TopRight => grip.top_0().right_0().size(px(GRIP)),
            ResizeEdge::BottomLeft => grip.bottom_0().left_0().size(px(GRIP)),
            ResizeEdge::BottomRight => grip.bottom_0().right_0().size(px(GRIP)),
        };
        grip.into_any_element()
    })
}

impl Focusable for ImageDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ImageDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [left, top, width, height] = SAVE_AT;
        let save_at = [dlu_x(left), CAPTION.0 + dlu_y(top), dlu_x(width), dlu_y(height)];
        let (width, height) = (dlu_x(BUTTON_SIZE.0), dlu_y(BUTTON_SIZE.1));
        let close_left = f32::from(window.viewport_size().width) - CLOSE_RIGHT - width;
        let close_at = [close_left, CAPTION.0 + dlu_y(CLOSE_TOP), width, height];
        div()
            .id("image-dialog")
            .relative()
            .size_full()
            .bg(rgb(BAR))
            .text_color(rgb(TEXT.0))
            .text_size(px(12.0))
            .font_family(fonts::UI_FONT)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.drag = None))
            .child(render_caption(title(), |_: &mut Self, window, _| window.remove_window(), cx))
            .child(Self::render_button(save_at, i18n::dialog(496, "&Save"), false, Self::save, cx))
            .child(self.render_check(0, cx))
            .child(self.render_check(1, cx))
            .child(Self::render_button(close_at, i18n::dialog(496, "Close"), true, |_, window, _| window.remove_window(), cx))
            .child(self.render_preview(window, cx))
            .children(render_grips())
    }
}

impl Shell {
    /// File > Convert Chart to Image: opens dialog 496 on a copy of the chart, centered on
    /// `window`, which then waits on it.
    pub(super) fn open_image_dialog(&mut self, window: &Window, cx: &mut Context<Self>) {
        let chart = Rc::clone(&self.chart);
        let (directory, _) = self.save_suggestion();
        let opened = cx.open_window(ImageDialog::window_options(window.bounds()), |window, cx| {
            let dialog = cx.new(|cx| ImageDialog::new(chart, directory, cx));
            window.focus(&dialog.focus_handle(cx));
            dialog
        });
        let Ok(handle) = opened else { return };
        if let Ok(dialog) = handle.entity(cx) {
            cx.observe_release(&dialog, |this, _, cx| {
                this.dialog = None;
                cx.notify();
            })
            .detach();
        }
        self.dialog = Some(super::DialogWindow(handle.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_matches_the_original() {
        // Measured under Wine: an image 1048 pixels high in a 437-pixel page.
        assert_eq!(thumb(1048, 437, 611), Some((252, 168)));
        assert_eq!(thumb(1048, 437, 355), Some((153, 168)));
        assert_eq!(thumb(1048, 437, 0), Some((17, 168)));
        assert_eq!(thumb(437, 437, 0), None);
    }

    #[test]
    fn dragging_the_thumb_inverts_it() {
        for scroll in [0, 100, 355, 611] {
            let (start, _) = thumb(1048, 437, scroll).unwrap();
            let back = scroll_for_thumb(1048, 437, start as f32);
            assert!((back - scroll).abs() <= 3, "{scroll} came back as {back}");
        }
        assert_eq!(scroll_for_thumb(1048, 437, 0.0), 0);
        assert_eq!(scroll_for_thumb(1048, 437, 1000.0), 611);
    }

    #[test]
    fn one_bar_can_need_the_other() {
        // The dialog as it opens: only the vertical bar.
        assert_eq!(Layout::new((256, 1048), (884, 437)), Layout { image: (256, 1048), bars: (false, true), page: (867, 437) });
        // Wide but low enough until the horizontal bar takes its height.
        let layout = Layout::new((2000, 430), (884, 437));
        assert_eq!((layout.bars, layout.page), ((true, true), (867, 420)));
        assert_eq!(layout.clamp((5000, -3)), (1133, 0));
    }

    #[test]
    fn a_name_without_extension_gets_png() {
        assert_eq!(with_png_extension(PathBuf::from("chart")), PathBuf::from("chart.png"));
        assert_eq!(with_png_extension(PathBuf::from("chart.jpg")), PathBuf::from("chart.jpg"));
    }
}
