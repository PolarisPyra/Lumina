//! File > Convert Chart to Image: dialog 496, which previews the chart drawn by
//! `margrete-image` and saves it as PNG (`FUN_1400de520`, `FUN_1400237f0`).
//!
//! The dialog gets a copy of the chart when it opens and is modal; it is a kit sheet along the
//! main window's right edge, since the preview wants all the height it can get. Its check boxes
//! "Display music info" and "Extended Field (48 lanes)" draw the image again; the preview below
//! them shows it at full size and scrolls, starting at its bottom. Save asks for a file name and
//! writes the PNG (`FUN_14002c150`) off the main thread, with a spinner in Save meanwhile; the
//! result is a toast instead of a message box. A saved image closes the dialog, a failed save
//! leaves it open so Save can be tried again.

// Rust guideline compliant 2026-11-28

use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::assets::IconName;
use gpui::component::button::{Button, ButtonVariants as _};
use gpui::component::checkbox::Checkbox;
use gpui::component::dialog::DialogFooter;
use gpui::component::scroll::{ScrollableElement as _, ScrollbarAxis};
use gpui::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui::{
    AnyElement, App, FocusHandle, Focusable, KeyDownEvent, RenderImage, ScrollHandle, SharedString, Window, div, img,
    point, prelude::*, px,
};
use image::{Frame, RgbaImage};
use margrete_image::{ChartImage, NoteIcons, Options};
use margrete_model::Chart;

use super::Shell;
use crate::kit::{DialogSpec, Tone, TypeScale as _, radius, size, ui};
use crate::{fonts, i18n, settings};

/// Title of the dialog (template 496).
fn title() -> &'static str {
    i18n::dialog(496, "Convert chart to image")
}
/// The messages after Save: failed and succeeded (string table).
const EXPORT_FAILED: u16 = 352;
const EXPORTED: u16 = 384;

/// Widest piece of the image uploaded as one texture, so that long charts stay within what
/// a GPU texture can hold.
const TILE: u32 = 2048;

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
}

/// Dialog 496.
#[derive(Debug)]
pub(super) struct ImageDialog {
    chart: Rc<Chart>,
    icons: Result<NoteIcons, String>,
    options: Options,
    drawn: Result<Drawn, String>,
    /// The preview's scroll position.
    scroll: ScrollHandle,
    /// Whether the preview still has to be scrolled to its bottom, where it starts.
    to_bottom: bool,
    /// Whether a save is writing the PNG.
    exporting: bool,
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
            scroll: ScrollHandle::new(),
            to_bottom: true,
            exporting: false,
            directory,
            focus: cx.focus_handle(),
        };
        dialog.drawn = dialog.draw();
        dialog
    }

    /// Draws the chart with the current options.
    fn draw(&self) -> Result<Drawn, String> {
        let icons = self.icons.as_ref().map_err(Clone::clone)?;
        let image =
            margrete_image::render(&self.chart, self.options, icons, fonts::REGULAR).map_err(|e| e.to_string())?;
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
    /// without an extension, as the file dialog's filter does. The PNG is encoded and written
    /// in the background; a toast reports the result, and a saved image closes the dialog.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        let chosen = cx.prompt_for_new_path(&self.directory, None);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let path = with_png_extension(path);
            let Ok(image) = this.update(cx, |this, cx| {
                let image = this.drawn.as_ref().map(|drawn| drawn.image.clone()).map_err(Clone::clone);
                this.exporting = image.is_ok();
                cx.notify();
                image
            }) else {
                return;
            };
            let written = match image {
                Ok(image) => {
                    let target = path.clone();
                    cx.background_executor()
                        .spawn(async move {
                            let png = image.to_png().map_err(|e| e.to_string())?;
                            fs::write(&target, png).map_err(|e| e.to_string())
                        })
                        .await
                }
                Err(reason) => Err(reason),
            };
            this.update_in(cx, |this, window, cx| {
                this.exporting = false;
                cx.notify();
                match written {
                    Ok(()) => {
                        let detail = SharedString::from(path.display().to_string());
                        crate::kit::toast(window, cx, Tone::Success, i18n::string(EXPORTED), Some(detail));
                        crate::kit::close_dialog(window, cx);
                    }
                    // The dialog stays open: Save again retries.
                    Err(reason) => {
                        let retry = i18n::ui("Save again to retry.", "もう一度保存すると再試行できます。");
                        let detail = if reason.is_empty() { retry.to_owned() } else { format!("{reason}\n{retry}") };
                        let detail = Some(SharedString::from(detail));
                        crate::kit::toast(window, cx, Tone::Error, i18n::string(EXPORT_FAILED), detail);
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Escape closes the dialog, before any control sees it.
    fn on_capture_key_down(_: &mut Self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key == "escape" {
            cx.stop_propagation();
            crate::kit::close_dialog(window, cx);
        }
    }

    /// Enter closes the dialog; a dialog without edit fields takes a mnemonic with or without
    /// Alt.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => crate::kit::close_dialog(window, cx),
            "s" => self.save(window, cx),
            "i" => self.toggle(false, window, cx),
            "x" => self.toggle(true, window, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    /// Scrolls the preview to its bottom once it has been laid out, where it starts.
    fn start_at_bottom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.to_bottom {
            return;
        }
        if self.scroll.bounds().size.height > px(0.0) {
            self.to_bottom = false;
            self.scroll.set_offset(point(self.scroll.offset().x, -self.scroll.max_offset().y));
        } else {
            let entity = cx.entity_id();
            window.on_next_frame(move |_, cx| cx.notify(entity));
        }
    }

    /// The two check boxes.
    fn render_options(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let check =
            |id: &'static str, label: &'static str, checked: bool, extended_field: bool, cx: &mut Context<Self>| {
                Checkbox::new(id)
                    .small()
                    .label(without_mnemonic(label))
                    .checked(checked)
                    .on_click(cx.listener(move |this, _: &bool, window, cx| this.toggle(extended_field, window, cx)))
            };
        v_flex()
            .gap_2()
            .child(check(
                "image-music-info",
                i18n::dialog(496, "Display music &info"),
                self.options.music_info,
                false,
                cx,
            ))
            .child(check(
                "image-extended-field",
                i18n::dialog(496, "E&xtended Field (48 lanes)"),
                self.options.extended_field,
                true,
                cx,
            ))
    }

    /// The preview: the image at full size in a scrolling well, or why it could not be drawn.
    fn render_preview(&self) -> AnyElement {
        let well = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .border_1()
            .border_color(ui().border)
            .bg(ui().raised);
        let drawn = match &self.drawn {
            Ok(drawn) => drawn,
            Err(reason) => {
                return well
                    .child(crate::kit::empty_state(IconName::TriangleAlert, title(), reason.clone(), None))
                    .into_any_element();
            }
        };
        let height = drawn.image.height() as f32;
        let tiles = drawn.tiles.iter().map(|tile| {
            let width = tile.size(0).width.0 as f32;
            img(Arc::clone(tile)).flex_shrink_0().w(px(width)).h(px(height))
        });
        let content = div()
            .id("image-preview")
            .size_full()
            .overflow_scroll()
            .track_scroll(&self.scroll)
            .child(h_flex().flex_shrink_0().items_start().children(tiles))
            .scrollbar(&self.scroll, ScrollbarAxis::Both);
        well.child(content).into_any_element()
    }
}

/// `label` without the `&` that marks its mnemonic.
fn without_mnemonic(label: &str) -> String {
    label.replace('&', "")
}

/// `path` with `.png` added when it has no extension.
fn with_png_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() { path } else { path.with_extension("png") }
}

impl Focusable for ImageDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ImageDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.start_at_bottom(window, cx);
        let footer = DialogFooter::new()
            .child(
                Button::new("image-close")
                    .small()
                    .label(i18n::dialog(496, "Close"))
                    .on_click(|_, window, cx| crate::kit::close_dialog(window, cx)),
            )
            .child(
                Button::new("image-save")
                    .primary()
                    .small()
                    .label(without_mnemonic(i18n::dialog(496, "&Save")))
                    .loading(self.exporting)
                    .disabled(self.drawn.is_err())
                    .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
            );
        v_flex()
            .id("image-dialog")
            .h_full()
            .gap_4()
            .pb_4()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(cx.listener(Self::on_capture_key_down))
            .on_key_down(cx.listener(Self::on_key_down))
            .child(self.render_options(cx))
            .child(self.render_preview())
            .child(footer)
    }
}

impl Shell {
    /// File > Convert Chart to Image: opens dialog 496 on a copy of the chart as a sheet of
    /// `window`, which then waits on it.
    pub(super) fn open_image_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chart = Rc::clone(&self.chart);
        let (directory, _) = self.save_suggestion();
        self.open_dialog(DialogSpec::sheet(title(), size::DIALOG_LG), window, cx, |_, cx| {
            cx.new(|cx| ImageDialog::new(chart, directory, cx))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_without_extension_gets_png() {
        assert_eq!(with_png_extension(PathBuf::from("chart")), PathBuf::from("chart.png"));
        assert_eq!(with_png_extension(PathBuf::from("chart.jpg")), PathBuf::from("chart.jpg"));
    }

    #[test]
    fn labels_lose_their_mnemonic_mark() {
        assert_eq!(without_mnemonic("&Save"), "Save");
        assert_eq!(without_mnemonic("E&xtended Field (48 lanes)"), "Extended Field (48 lanes)");
    }
}
