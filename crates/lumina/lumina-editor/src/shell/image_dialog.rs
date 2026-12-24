//! File > Convert Chart to Image: dialog 496, which previews the chart drawn by
//! `lumina-chart-image` and saves it as PNG (`FUN_1400de520`, `FUN_1400237f0`).
//!
//! The dialog gets a copy of the chart when it opens and is modal; it is a centred panel
//! dialog with a fixed body height, which the preview fills. Its check boxes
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

use crate::button::Button;
use crate::icons::IconName;
use crate::toggle::Toggle;
use gpui::{
    AnyElement, App, FocusHandle, Focusable, KeyDownEvent, RenderImage, ScrollHandle, SharedString,
    Window, div, img, point, prelude::*, px,
};
use image::{Frame, RgbaImage};
use lumina_chart_image::{ChartImage, NoteIcons, Options};
use chunithm_charting::model::Chart;

use super::Shell;
use crate::design::{DialogSpecification, Section, Tone, TypeScale as _, radius, size, ui};
use crate::fonts;
use crate::i18n::{self, dialog_id};

/// Title of the dialog (template 496).
fn title() -> &'static str {
    i18n::dialog(dialog_id::CHART_IMAGE, "Convert chart to image")
}
/// The messages after Save: failed and succeeded (string table).
const EXPORT_FAILED: u16 = 352;
const EXPORTED: u16 = 384;

/// Widest piece of the image uploaded as one texture, so that long charts stay within what
/// a GPU texture can hold.
const TILE: u32 = 2048;
/// Bytes of a pixel, in RGBA and in BGRA order.
const BYTES_PER_PIXEL: usize = 4;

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
        let row = width as usize * BYTES_PER_PIXEL;
        let tiles = (0..width.div_ceil(TILE))
            .filter_map(|index| {
                let left = index * TILE;
                let tile_width = TILE.min(width - left);
                let mut pixels = Vec::with_capacity(tile_width as usize * height as usize * BYTES_PER_PIXEL);
                for y in 0..height as usize {
                    let start = y * row + left as usize * BYTES_PER_PIXEL;
                    pixels.extend_from_slice(&rgba[start..start + tile_width as usize * BYTES_PER_PIXEL]);
                }
                // GPUI expects BGRA.
                for pixel in pixels.as_chunks_mut::<BYTES_PER_PIXEL>().0 {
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
    fn new(chart: Rc<Chart>, directory: PathBuf, context: &mut Context<Self>) -> Self {
        let icons = NoteIcons::built_in().map_err(|e| e.to_string());
        let mut dialog = Self {
            chart,
            icons,
            options: Options::default(),
            drawn: Err(String::new()),
            scroll: ScrollHandle::new(),
            to_bottom: true,
            exporting: false,
            directory,
            focus: context.focus_handle(),
        };
        dialog.drawn = dialog.draw();
        dialog
    }

    /// Draws the chart with the current options.
    fn draw(&self) -> Result<Drawn, String> {
        let icons = self.icons.as_ref().map_err(Clone::clone)?;
        let image = lumina_chart_image::render(&self.chart, self.options, icons, &fonts::chart_font())
            .map_err(|e| e.to_string())?;
        Ok(Drawn::new(image))
    }

    /// Ticks or clears a check box and draws the image again, keeping the scroll position.
    fn toggle(&mut self, extended_field: bool, window: &mut Window, context: &mut Context<Self>) {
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
        context.notify();
    }

    /// Asks for a file name and saves the image there as PNG; `.png` is added to a name
    /// without an extension, as the file dialog's filter does. The PNG is encoded and written
    /// in the background; a toast reports the result, and a saved image closes the dialog.
    fn save(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        let chosen = context.prompt_for_new_path(&self.directory, None);
        context.spawn_in(window, async move |this, context| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let path = with_png_extension(path);
            let Ok(image) = this.update(context, |this, context| {
                let image = this
                    .drawn
                    .as_ref()
                    .map(|drawn| drawn.image.clone())
                    .map_err(Clone::clone);
                this.exporting = image.is_ok();
                context.notify();
                image
            }) else {
                return;
            };
            let written = match image {
                Ok(image) => {
                    let target = path.clone();
                    context.background_executor()
                        .spawn(async move {
                            let png = image.to_png().map_err(|e| e.to_string())?;
                            fs::write(&target, png).map_err(|e| e.to_string())
                        })
                        .await
                }
                Err(reason) => Err(reason),
            };
            this.update_in(context, |this, window, context| {
                this.exporting = false;
                context.notify();
                match written {
                    Ok(()) => {
                        let detail = SharedString::from(path.display().to_string());
                        crate::design::toast(
                            window,
                            context,
                            Tone::Success,
                            i18n::string(EXPORTED),
                            Some(detail),
                        );
                        crate::design::close_dialog(window, context);
                    }
                    // The dialog stays open: Save again retries.
                    Err(reason) => {
                        let retry =
                            i18n::ui("Save again to retry.", "もう一度保存すると再試行できます。");
                        let detail = if reason.is_empty() {
                            retry.to_owned()
                        } else {
                            format!("{reason}\n{retry}")
                        };
                        let detail = Some(SharedString::from(detail));
                        crate::design::toast(
                            window,
                            context,
                            Tone::Error,
                            i18n::string(EXPORT_FAILED),
                            detail,
                        );
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// Escape closes the dialog, before any control sees it.
    fn on_capture_key_down(
        _: &mut Self,
        event: &KeyDownEvent,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if event.keystroke.key == "escape" {
            context.stop_propagation();
            crate::design::close_dialog(window, context);
        }
    }

    /// Enter closes the dialog; a dialog without edit fields takes a mnemonic with or without
    /// Alt.
    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "enter" => crate::design::close_dialog(window, context),
            "s" => self.save(window, context),
            "i" => self.toggle(false, window, context),
            "x" => self.toggle(true, window, context),
            _ => return,
        }
        context.stop_propagation();
    }

    /// Scrolls the preview to its bottom once it has been laid out, where it starts.
    fn start_at_bottom(&mut self, window: &mut Window, context: &mut Context<Self>) {
        if !self.to_bottom {
            return;
        }
        if self.scroll.bounds().size.height > px(0.0) {
            self.to_bottom = false;
            self.scroll
                .set_offset(point(self.scroll.offset().x, -self.scroll.max_offset().y));
        } else {
            let entity = context.entity_id();
            window.on_next_frame(move |_, context| context.notify(entity));
        }
    }

    /// The two export options as a Material 3 Expressive switch section.
    fn render_options(&self, context: &mut Context<Self>) -> impl IntoElement {
        let option = |id: &'static str,
                      label: &'static str,
                      checked: bool,
                      extended_field: bool,
                      context: &mut Context<Self>| {
            let text = without_mnemonic(label);
            crate::chrome::row()
                .w_full()
                .min_h(px(size::FIELD))
                .justify_between()
                .gap_4()
                .child(div().type_body().child(text.clone()))
                .child(
                    Toggle::switch(id)
                        .accessibility_label(text.into())
                        .checked(checked)
                        .on_click(context.listener(move |this, _: &bool, window, context| {
                            this.toggle(extended_field, window, context);
                        })),
                )
        };
        Section::new(div())
            .child(option(
                "image-music-info",
                i18n::dialog(dialog_id::CHART_IMAGE, "Display music &info"),
                self.options.music_info,
                false,
                context,
            ))
            .child(option(
                "image-extended-field",
                i18n::dialog(dialog_id::CHART_IMAGE, "E&xtended Field (48 lanes)"),
                self.options.extended_field,
                true,
                context,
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
                    .child(crate::design::empty_state(
                        IconName::TriangleAlert,
                        title(),
                        reason.clone(),
                        None,
                    ))
                    .into_any_element();
            }
        };
        let height = drawn.image.height() as f32;
        let tiles = drawn.tiles.iter().map(|tile| {
            let width = tile.size(0).width.0 as f32;
            img(Arc::clone(tile))
                .flex_shrink_0()
                .w(px(width))
                .h(px(height))
        });
        let content = crate::scroll_frame::ScrollFrame::new(
            "image-preview-scroll",
            div().id("image-preview").size_full().child(
                crate::chrome::row()
                    .flex_shrink_0()
                    .items_start()
                    .children(tiles),
            ),
        )
        .track(&self.scroll)
        .both();
        well.child(content).into_any_element()
    }
}

/// `label` without the `&` that marks its mnemonic.
fn without_mnemonic(label: &str) -> String {
    label.replace('&', "")
}

/// `path` with `.png` added when it has no extension.
fn with_png_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() {
        path
    } else {
        path.with_extension("png")
    }
}

impl Focusable for ImageDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ImageDialog {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        self.start_at_bottom(window, context);
        let footer = crate::chrome::footer()
            .child(
                Button::new("image-close")
                    .action()
                    .label(i18n::dialog(dialog_id::CHART_IMAGE, "Close"))
                    .on_click(|_, window, context| crate::design::close_dialog(window, context)),
            )
            .child(
                Button::new("image-save")
                    .primary()
                    .action()
                    .label(if self.exporting {
                        i18n::ui("Saving...", "保存中...").to_owned()
                    } else {
                        without_mnemonic(i18n::dialog(dialog_id::CHART_IMAGE, "&Save"))
                    })
                    .disabled(self.exporting || self.drawn.is_err())
                    .on_click(context.listener(|this, _, window, context| this.save(window, context))),
            );
        crate::chrome::column()
            .id("image-dialog")
            .h_full()
            .gap_4()
            .pb_4()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(context.listener(Self::on_capture_key_down))
            .on_key_down(context.listener(Self::on_key_down))
            .child(self.render_options(context))
            .child(self.render_preview())
            .child(footer)
    }
}

impl Shell {
    /// File > Convert Chart to Image: opens dialog 496 on a copy of the chart as a panel dialog of
    /// `window`, which then waits on it.
    pub(super) fn open_image_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let chart = Rc::clone(&self.chart);
        let (directory, _) = self.save_suggestion();
        self.open_dialog(
            DialogSpecification::panel(title(), size::DIALOG_LG),
            window,
            context,
            |_, context| context.new(|context| ImageDialog::new(chart, directory, context)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_without_extension_gets_png() {
        assert_eq!(
            with_png_extension(PathBuf::from("chart")),
            PathBuf::from("chart.png")
        );
        assert_eq!(
            with_png_extension(PathBuf::from("chart.jpg")),
            PathBuf::from("chart.jpg")
        );
    }

    #[test]
    fn labels_lose_their_mnemonic_mark() {
        assert_eq!(without_mnemonic("&Save"), "Save");
        assert_eq!(
            without_mnemonic("E&xtended Field (48 lanes)"),
            "Extended Field (48 lanes)"
        );
    }
}
