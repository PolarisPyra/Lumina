//! Tools > SurfRide (.srd) Previewer...: interactive browser and real-time GPU renderer for
//! every SEGA SurfRide `.srd` file under the configured CHUNITHM data directory (`surfboard/`).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Entity, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, MouseDownEvent, Pixels, SharedString, Subscription, Window, canvas, div, fill,
    point, prelude::*, px, rgb, size,
};
use chunithm_game_data::resolve_chunithm_roots;
use chunithm_surfride::{SurfRideCorpusPreviewer, SurfRideLayer, SurfRideProject, pick_default_animation_name};
use lumina_graphics::raster::{Framebuffer, HudTextCache};
use chunithm_interface::paint_surfride_text_slots;

use super::Shell;
use crate::button::Button;
use crate::design::{DialogSpecification, ScrollGutter as _, TypeScale as _, radius, ui};
use crate::i18n;
use crate::icons::IconName;
use crate::input::{Input, InputEvent, InputState};
use crate::scroll_frame::ScrollFrame;
use crate::toggle::Toggle;

const PREVIEW_FRAMEBUFFER_WIDTH: u32 = 960;
const PREVIEW_FRAMEBUFFER_HEIGHT: u32 = 540;
/// Width of the dialog in pixels.
const DIALOG_WIDTH: f32 = 1080.0;
/// Width of the list of files, and height of one of its rows, in pixels.
const FILE_LIST_WIDTH: f32 = 270.0;
const FILE_ROW_HEIGHT: f32 = 24.0;
/// Height of the bar that scrubs through the animation, in pixels.
const SCRUB_TRACK_HEIGHT: f32 = 14.0;
/// Width of the label of a strip of choices, and height of the strip, in pixels.
const SELECTOR_LABEL_WIDTH: f32 = 44.0;
const SELECTOR_HEIGHT: f32 = 28.0;
/// Animation frames per second.
const FRAMES_PER_SECOND: f32 = 60.0;
/// Most time one redraw advances the animation by, in seconds.
const LONGEST_STEP: f32 = 0.1;

/// The backdrop of the preview, whose colors do not follow the theme.
mod backdrop {
    /// Behind the canvas, which covers it when it paints.
    pub const FRAME: u32 = 0x0011_131a;
    /// Beside the 16:9 view.
    pub const MARGIN: u32 = 0x000b_0d12;
    /// The two colors of the checkerboard in the view, and the side of a square in pixels.
    pub const DARK_SQUARE: u32 = 0x0016_1923;
    pub const LIGHT_SQUARE: u32 = 0x001d_212e;
    pub const SQUARE_SIDE: f32 = 24.0_f32;
}

fn title() -> &'static str {
    i18n::ui("SurfRide (.srd) Previewer", "SurfRide (.srd) プレビューア")
}

struct RenderScratch {
    framebuffer: Framebuffer,
    text_cache: HudTextCache,
}

impl Default for RenderScratch {
    fn default() -> Self {
        Self {
            framebuffer: Framebuffer::new(PREVIEW_FRAMEBUFFER_WIDTH, PREVIEW_FRAMEBUFFER_HEIGHT),
            text_cache: HudTextCache::default(),
        }
    }
}

pub(super) struct SurfRidePreviewDialog {
    previewer: Option<Rc<RefCell<SurfRideCorpusPreviewer>>>,
    data_directory: String,
    search: Entity<InputState>,
    _search_sub: Subscription,
    query: String,
    filtered_files: Vec<usize>,
    selected_file: Option<usize>,
    selected_scene: usize,
    /// `None` renders all non-mask layers in the scene; `Some(i)` isolates layer `i`.
    selected_layer: Option<usize>,
    selected_animation: Option<String>,
    frame: f32,
    playing: bool,
    disable_masks: bool,
    chain_animations: bool,
    last_tick: Instant,
    scratch: Rc<RefCell<RenderScratch>>,
    scrub_bounds: Rc<RefCell<Option<Bounds<Pixels>>>>,
    focus: FocusHandle,
}

impl SurfRidePreviewDialog {
    fn new(data_directory: String, window: &mut Window, context: &mut Context<Self>) -> Self {
        let previewer = if data_directory.trim().is_empty() {
            None
        } else {
            resolve_chunithm_roots(Path::new(&data_directory)).map(|roots| {
                let p = SurfRideCorpusPreviewer::scan_data_directory(&roots.data_directory);
                Rc::new(RefCell::new(p))
            })
        };

        let search = context.new(|context| {
            InputState::new(window, context).placeholder(i18n::ui(
                "Filter .srd files (e.g. Playing, Avatar, Result)...",
                ".srd ファイルを絞り込み...",
            ))
        });
        let search_sub = context.subscribe(&search, |this, state, event, context| {
            if matches!(event, InputEvent::Change) {
                this.query = state.read(context).value().to_string();
                this.rebuild_filter();
                context.notify();
            }
        });

        let mut dialog = Self {
            previewer,
            data_directory,
            search,
            _search_sub: search_sub,
            query: String::new(),
            filtered_files: Vec::new(),
            selected_file: None,
            selected_scene: 0,
            selected_layer: None,
            selected_animation: None,
            frame: 0.0,
            playing: true,
            disable_masks: false,
            chain_animations: true,
            last_tick: Instant::now(),
            scratch: Rc::new(RefCell::new(RenderScratch::default())),
            scrub_bounds: Rc::new(RefCell::new(None)),
            focus: context.focus_handle(),
        };
        dialog.rebuild_filter();
        if let Some(&first) = dialog.filtered_files.first() {
            dialog.select_file(first);
        }
        dialog
    }

    fn rebuild_filter(&mut self) {
        self.filtered_files.clear();
        let Some(p) = &self.previewer else { return };
        let q = self.query.trim().to_ascii_lowercase();
        let p_reference = p.borrow();
        for (i, entry) in p_reference.files.iter().enumerate() {
            if q.is_empty() || entry.relative_path.to_ascii_lowercase().contains(&q) {
                self.filtered_files.push(i);
            }
        }
    }

    fn select_file(&mut self, file_index: usize) {
        self.selected_file = Some(file_index);
        self.selected_scene = 0;
        self.selected_layer = None;
        self.selected_animation = None;
        self.frame = 0.0;
        self.last_tick = Instant::now();
        if let Some(p) = &self.previewer {
            let mut p_mut = p.borrow_mut();
            let _ = p_mut.load_file(file_index);
        }
    }

    fn select_scene(&mut self, scene_index: usize) {
        self.selected_scene = scene_index;
        self.selected_layer = None;
        self.selected_animation = None;
        self.frame = 0.0;
        self.last_tick = Instant::now();
    }

    fn select_layer(&mut self, layer_index: Option<usize>) {
        self.selected_layer = layer_index;
        self.selected_animation = None;
        self.frame = 0.0;
        self.last_tick = Instant::now();
        if let (Some(p), Some(fi), Some(li)) = (&self.previewer, self.selected_file, layer_index) {
            let p_reference = p.borrow();
            if let Some(project) = p_reference.project_at(fi)
                && let Some(layer) = project
                    .scenes
                    .get(self.selected_scene)
                    .and_then(|s| s.layers.get(li))
            {
                self.selected_animation = pick_default_animation(layer);
            }
        }
    }

    fn select_animation(&mut self, animation: Option<String>) {
        self.selected_animation = animation;
        self.frame = 0.0;
        self.last_tick = Instant::now();
    }

    fn current_max_frame(&self) -> f32 {
        let Some(p) = &self.previewer else { return 0.0 };
        let Some(fi) = self.selected_file else {
            return 0.0;
        };
        let p_reference = p.borrow();
        let Some(project) = p_reference.project_at(fi) else {
            return 0.0;
        };
        let Some(scene) = project.scenes.get(self.selected_scene) else {
            return 0.0;
        };
        if let Some(li) = self.selected_layer {
            let Some(layer) = scene.layers.get(li) else {
                return 0.0;
            };
            if let Some(aname) = &self.selected_animation {
                layer
                    .animation_index_by_name
                    .get(aname)
                    .and_then(|&ai| layer.animations.get(ai))
                    .map_or(0.0, chunithm_surfride::SurfRideAnimation::max_frame)
            } else {
                0.0
            }
        } else {
            scene
                .layers
                .iter()
                .filter(|l| !l.is_mask())
                .filter_map(|l| {
                    let name = pick_default_animation_name(l)?;
                    l.animation_index_by_name
                        .get(name)
                        .and_then(|&ai| l.animations.get(ai))
                })
                .map(chunithm_surfride::SurfRideAnimation::max_frame)
                .fold(0.0_f32, f32::max)
        }
    }

    fn step_clock(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let now = Instant::now();
        let delta_time = now
            .duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.0, LONGEST_STEP);
        self.last_tick = now;
        if self.playing {
            let max_f = self.current_max_frame();
            if max_f > 0.5 {
                self.frame = (self.frame + delta_time * FRAMES_PER_SECOND).rem_euclid(max_f.max(1.0));
            }
            let entity = context.entity_id();
            window.on_next_frame(move |_, context| context.notify(entity));
        }
    }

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

    fn on_key_down(&mut self, event: &KeyDownEvent, _: &mut Window, context: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "space" => {
                self.playing = !self.playing;
                self.last_tick = Instant::now();
            }
            "left" => {
                self.playing = false;
                let max_f = self.current_max_frame().max(1.0);
                self.frame = (self.frame - 1.0).rem_euclid(max_f);
            }
            "right" => {
                self.playing = false;
                let max_f = self.current_max_frame().max(1.0);
                self.frame = (self.frame + 1.0).rem_euclid(max_f);
            }
            "r" => {
                self.frame = 0.0;
                self.last_tick = Instant::now();
            }
            _ => return,
        }
        context.stop_propagation();
        context.notify();
    }

    fn render_file_sidebar(&self, context: &mut Context<Self>) -> AnyElement {
        let total_files = self
            .previewer
            .as_ref()
            .map_or(0, |p| p.borrow().files.len());
        let shown_files = self.filtered_files.len();
        let mut rows = Vec::with_capacity(shown_files);
        if let Some(p) = &self.previewer {
            let p_reference = p.borrow();
            for &fi in &self.filtered_files {
                let entry = &p_reference.files[fi];
                let selected = self.selected_file == Some(fi);
                let label = SharedString::from(entry.relative_path.clone());
                rows.push(
                    div()
                        .id(("srd-file", fi))
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .h(px(FILE_ROW_HEIGHT))
                        .px_2()
                        .rounded(px(radius::CONTROL))
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .text_xs()
                        .bg(if selected {
                            ui().accent
                        } else {
                            gpui::transparent_black()
                        })
                        .text_color(if selected { ui().on_accent } else { ui().text })
                        .hover(|s| if selected { s } else { s.bg(ui().hover) })
                        .on_mouse_down(
                            MouseButton::Left,
                            context.listener(move |this, _, _, context| {
                                this.select_file(fi);
                                context.notify();
                            }),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(label)),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .w(px(FILE_LIST_WIDTH))
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            .gap_2()
            .child(Input::new(&self.search))
            .child(
                div()
                    .text_xs()
                    .text_color(ui().text_muted)
                    .child(format!("{shown_files} / {total_files} .srd files")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .rounded(px(radius::CARD))
                    .border_1()
                    .border_color(ui().border)
                    .bg(ui().raised)
                    .overflow_hidden()
                    .child(ScrollFrame::new(
                        "srd-file-list-scroll",
                        crate::chrome::column()
                            .id("srd-file-list")
                            .size_full()
                            .p_1()
                            .gap_0p5()
                            .scroll_gutter()
                            .children(rows),
                    )),
            )
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "builds scene, layer, and animation pill strips"
    )]
    fn render_scene_layer_animation_selectors(&self, context: &mut Context<Self>) -> AnyElement {
        let Some(p) = &self.previewer else {
            return div().into_any_element();
        };
        let Some(fi) = self.selected_file else {
            return div().into_any_element();
        };
        let p_reference = p.borrow();
        let Some(project) = p_reference.project_at(fi) else {
            return div().into_any_element();
        };

        let scene_pills: Vec<AnyElement> = project
            .scenes
            .iter()
            .enumerate()
            .map(|(si, scene)| {
                let active = si == self.selected_scene;
                pill_button(
                    ("srd-scene", si),
                    format!("{} ({:.0}x{:.0})", scene.name, scene.width, scene.height),
                    active,
                    context.listener(move |this, _, _, context| {
                        this.select_scene(si);
                        context.notify();
                    }),
                )
            })
            .collect();

        let mut layer_pills: Vec<AnyElement> = Vec::new();
        let mut animation_pills: Vec<AnyElement> = Vec::new();
        let mut info_summary = String::new();

        if let Some(scene) = project.scenes.get(self.selected_scene) {
            layer_pills.push(pill_button(
                ("srd-layer-all", 0usize),
                format!(
                    "All Layers ({})",
                    scene.layers.iter().filter(|l| !l.is_mask()).count()
                ),
                self.selected_layer.is_none(),
                context.listener(|this, _, _, context| {
                    this.select_layer(None);
                    context.notify();
                }),
            ));
            for (li, layer) in scene.layers.iter().enumerate() {
                let active = self.selected_layer == Some(li);
                let tag = if layer.is_mask() {
                    " [MASK]"
                } else if layer.is_3d() {
                    " [3D]"
                } else {
                    ""
                };
                layer_pills.push(pill_button(
                    ("srd-layer", li),
                    format!("{}{tag}", layer.name),
                    active,
                    context.listener(move |this, _, _, context| {
                        this.select_layer(Some(li));
                        context.notify();
                    }),
                ));
            }

            if let Some(li) = self.selected_layer
                && let Some(layer) = scene.layers.get(li)
            {
                animation_pills.push(pill_button(
                    ("srd-anim-none", 0usize),
                    "Pose (Rest)".to_owned(),
                    self.selected_animation.is_none(),
                    context.listener(|this, _, _, context| {
                        this.select_animation(None);
                        context.notify();
                    }),
                ));
                for (ai, animation) in layer.animations.iter().enumerate() {
                    let active = self.selected_animation.as_deref() == Some(animation.name.as_str());
                    let next_tag = animation
                        .next_animation
                        .as_deref()
                        .map_or_else(String::new, |n| format!(" -> {n}"));
                    let aname = animation.name.clone();
                    animation_pills.push(pill_button(
                        ("srd-anim", ai),
                        format!("{} ({:.0}f){next_tag}", animation.name, animation.max_frame()),
                        active,
                        context.listener(move |this, _, _, context| {
                            this.select_animation(Some(aname.clone()));
                            context.notify();
                        }),
                    ));
                }
                info_summary = describe_layer(project, scene, li, layer);
            } else {
                info_summary = format!(
                    "Scene {} ({:.0}x{:.0}) | {} layers | {} cameras | {} textures",
                    scene.name,
                    scene.width,
                    scene.height,
                    scene.layers.len(),
                    scene.cameras.len(),
                    project.textures.len()
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .child(selector_strip("Scene", "srd-scenes-scroll", scene_pills))
            .child(selector_strip("Layer", "srd-layers-scroll", layer_pills))
            .child(selector_strip("Anim", "srd-anims-scroll", animation_pills))
            .child(
                div()
                    .text_xs()
                    .text_color(ui().text_muted)
                    .truncate()
                    .child(info_summary),
            )
            .into_any_element()
    }

    fn render_viewport(&self) -> AnyElement {
        let previewer = self.previewer.clone();
        let file_index = self.selected_file;
        let scene_index = self.selected_scene;
        let layer_index = self.selected_layer;
        let animation_name = self.selected_animation.clone();
        let frame = self.frame;
        let disable_masks = self.disable_masks;
        let chain_animations = self.chain_animations;
        let scratch = Rc::clone(&self.scratch);

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded(px(radius::CARD))
            .border_1()
            .border_color(ui().border)
            .bg(rgb(backdrop::FRAME))
            .overflow_hidden()
            .child(
                canvas(
                    move |_bounds, _window, _context| (),
                    move |bounds, (), window, context| {
                        // Fit a 16:9 SurfRide virtual viewport inside `bounds`.
                        let bw = f32::from(bounds.size.width).max(1.0);
                        let bh = f32::from(bounds.size.height).max(1.0);
                        let aspect = 16.0_f32 / 9.0_f32;
                        let (view_width, view_height) = if bw / bh > aspect {
                            (bh * aspect, bh)
                        } else {
                            (bw, bw / aspect)
                        };
                        let vx = f32::from(bounds.origin.x) + (bw - view_width) * 0.5;
                        let vy = f32::from(bounds.origin.y) + (bh - view_height) * 0.5;
                        let fit_bounds = Bounds::new(point(px(vx), px(vy)), size(px(view_width), px(view_height)));

                        // Dark backdrop + subtle checkerboard inside the 16:9 SurfRide canvas.
                        window.paint_quad(fill(bounds, rgb(backdrop::MARGIN)));
                        window.paint_quad(fill(fit_bounds, rgb(backdrop::DARK_SQUARE)));
                        let cell = backdrop::SQUARE_SIDE;
                        let columns = (view_width / cell).ceil() as usize;
                        let rows = (view_height / cell).ceil() as usize;
                        window.with_content_mask(
                            Some(ContentMask { bounds: fit_bounds }),
                            |window| {
                                for r in 0..rows {
                                    for c in 0..columns {
                                        if (r + c) % 2 == 0 {
                                            let cell_bounds = Bounds::new(
                                                point(
                                                    px(vx + c as f32 * cell),
                                                    px(vy + r as f32 * cell),
                                                ),
                                                size(px(cell), px(cell)),
                                            );
                                            window.paint_quad(fill(cell_bounds, rgb(backdrop::LIGHT_SQUARE)));
                                        }
                                    }
                                }
                            },
                        );

                        let (Some(p), Some(fi)) = (&previewer, file_index) else {
                            return;
                        };
                        let mut scratch_mut = scratch.borrow_mut();
                        let framebuffer = &mut scratch_mut.framebuffer;
                        framebuffer.resize(PREVIEW_FRAMEBUFFER_WIDTH, PREVIEW_FRAMEBUFFER_HEIGHT);
                        framebuffer.begin_frame();
                        let slots = p.borrow().render_preview(
                            framebuffer,
                            fi,
                            scene_index,
                            layer_index,
                            animation_name.as_deref(),
                            frame,
                            [0.0, 0.0, PREVIEW_FRAMEBUFFER_WIDTH as f32, PREVIEW_FRAMEBUFFER_HEIGHT as f32],
                            disable_masks,
                            chain_animations,
                        );
                        let meshes = framebuffer.finish_layers();
                        let text_cache = &mut scratch_mut.text_cache;
                        window.with_content_mask(
                            Some(ContentMask { bounds: fit_bounds }),
                            |window| {
                                for mesh in meshes {
                                    window.paint_mesh(fit_bounds, mesh);
                                }
                                if !slots.is_empty() {
                                    paint_surfride_text_slots(
                                        fit_bounds,
                                        PREVIEW_FRAMEBUFFER_WIDTH,
                                        PREVIEW_FRAMEBUFFER_HEIGHT,
                                        &slots,
                                        frame / FRAMES_PER_SECOND,
                                        text_cache,
                                        window,
                                        context,
                                    );
                                }
                            },
                        );
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "scrubber bar, playback buttons, and mask/chain toggles"
    )]
    fn render_transport(&self, context: &mut Context<Self>) -> AnyElement {
        let max_f = self.current_max_frame();
        let fraction = if max_f > 0.5 {
            (self.frame / max_f).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let scrub_bounds = Rc::clone(&self.scrub_bounds);

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("srd-scrub-track")
                    .relative()
                    .h(px(SCRUB_TRACK_HEIGHT))
                    .w_full()
                    .rounded(px(radius::CONTROL))
                    .bg(ui().raised)
                    .border_1()
                    .border_color(ui().border)
                    .cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        context.listener(|this, ev: &MouseDownEvent, _, context| {
                            let max_f = this.current_max_frame();
                            if max_f > 0.5
                                && let Some(b) = *this.scrub_bounds.borrow()
                            {
                                let w = f32::from(b.size.width).max(1.0);
                                let relative = ((f32::from(ev.position.x) - f32::from(b.origin.x)) / w)
                                    .clamp(0.0, 1.0);
                                this.frame = relative * max_f;
                                this.playing = false;
                                context.notify();
                            }
                        }),
                    )
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(fraction))
                            .rounded(px(radius::CONTROL))
                            .bg(ui().accent),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                *scrub_bounds.borrow_mut() = Some(bounds);
                            },
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
            .child(
                crate::chrome::row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        crate::chrome::row()
                            .items_center()
                            .gap_1p5()
                            .child(
                                Button::new("srd-play")
                                    .action()
                                    .label(if self.playing { "Pause" } else { "Play" })
                                    .on_click(context.listener(|this, _, _, context| {
                                        this.playing = !this.playing;
                                        this.last_tick = Instant::now();
                                        context.notify();
                                    })),
                            )
                            .child(Button::new("srd-step-back").action().label("-1f").on_click(
                                context.listener(|this, _, _, context| {
                                    this.playing = false;
                                    let m = this.current_max_frame().max(1.0);
                                    this.frame = (this.frame - 1.0).rem_euclid(m);
                                    context.notify();
                                }),
                            ))
                            .child(Button::new("srd-step-fwd").action().label("+1f").on_click(
                                context.listener(|this, _, _, context| {
                                    this.playing = false;
                                    let m = this.current_max_frame().max(1.0);
                                    this.frame = (this.frame + 1.0).rem_euclid(m);
                                    context.notify();
                                }),
                            ))
                            .child(Button::new("srd-reset").action().label("0f").on_click(
                                context.listener(|this, _, _, context| {
                                    this.frame = 0.0;
                                    this.last_tick = Instant::now();
                                    context.notify();
                                }),
                            ))
                            .child(
                                div()
                                    .pl_2()
                                    .text_xs()
                                    .text_color(ui().text_muted)
                                    .child(format!(
                                        "Frame {:.1} / {:.0} (60 fps)",
                                        self.frame, max_f
                                    )),
                            ),
                    )
                    .child(
                        crate::chrome::row()
                            .items_center()
                            .gap_3()
                            .child(
                                Toggle::checkbox("srd-masks")
                                    .label("Masks")
                                    .checked(!self.disable_masks)
                                    .on_click(context.listener(|this, _, _, context| {
                                        this.disable_masks = !this.disable_masks;
                                        context.notify();
                                    })),
                            )
                            .child(
                                Toggle::checkbox("srd-chain")
                                    .label("Chain nextAnim")
                                    .checked(self.chain_animations)
                                    .on_click(context.listener(|this, _, _, context| {
                                        this.chain_animations = !this.chain_animations;
                                        context.notify();
                                    })),
                            ),
                    ),
            )
            .into_any_element()
    }
}

fn pick_default_animation(layer: &SurfRideLayer) -> Option<String> {
    pick_default_animation_name(layer).map(str::to_owned)
}

fn describe_layer(
    project: &SurfRideProject,
    scene: &chunithm_surfride::SurfRideScene,
    li: usize,
    layer: &SurfRideLayer,
) -> String {
    let mode = if layer.is_mask() {
        "Mask"
    } else if layer.is_3d() {
        "3D"
    } else {
        "2D"
    };
    let mask_count = scene.mask_layers_for(li).len();
    let extension_count = layer.casts.iter().filter(|c| c.extended_parameter.is_some()).count();
    let font_count = layer
        .casts
        .iter()
        .filter(|c| c.font_parameter.is_some())
        .count();
    let camera = scene.active_camera();
    let camera_info = if layer.is_3d() {
        format!(
            " | Cam eye=({:.0},{:.0},{:.0}) fov={:.1}°",
            camera.eye[0], camera.eye[1], camera.eye[2], camera.fov_degrees
        )
    } else {
        String::new()
    };
    format!(
        "{} [{mode}] | {} casts ({} ext, {} font) | {} anims | {} scene masks | {} tex{camera_info}",
        layer.name,
        layer.casts.len(),
        extension_count,
        font_count,
        layer.animations.len(),
        mask_count,
        project.textures.len()
    )
}

fn pill_button(
    id: (&'static str, usize),
    label: String,
    active: bool,
    on_click: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .px_2()
        .py_0p5()
        .rounded(px(radius::CONTROL))
        .border_1()
        .border_color(if active { ui().accent } else { ui().border })
        .bg(if active { ui().accent } else { ui().raised })
        .text_color(if active { ui().on_accent } else { ui().text })
        .text_xs()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(|s| if active { s } else { s.bg(ui().hover) })
        .on_mouse_down(MouseButton::Left, on_click)
        .child(SharedString::from(label))
        .into_any_element()
}

fn selector_strip(label: &'static str, id: &'static str, items: Vec<AnyElement>) -> AnyElement {
    crate::chrome::row()
        .items_center()
        .gap_2()
        .child(
            div()
                .w(px(SELECTOR_LABEL_WIDTH))
                .flex_shrink_0()
                .text_xs()
                .text_color(ui().text_muted)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(SELECTOR_HEIGHT))
                .overflow_hidden()
                .child(
                    ScrollFrame::new(
                        id,
                        crate::chrome::row()
                            .id((id, 1usize))
                            .size_full()
                            .items_center()
                            .gap_1()
                            .children(items),
                    )
                    .both(),
                ),
        )
        .into_any_element()
}

impl Focusable for SurfRidePreviewDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SurfRidePreviewDialog {
    fn render(&mut self, window: &mut Window, context: &mut Context<Self>) -> impl IntoElement {
        self.step_clock(window, context);

        let body: AnyElement = if self
            .previewer
            .as_ref()
            .is_none_or(|p| p.borrow().files.is_empty())
        {
            let detail = if self.data_directory.trim().is_empty() {
                "Configure a CHUNITHM game data folder in Preferences > Chunithm first.".to_owned()
            } else {
                format!("No .srd files found under {}/surfboard", self.data_directory)
            };
            div()
                .flex_1()
                .min_h_0()
                .child(crate::design::empty_state(
                    IconName::TriangleAlert,
                    title(),
                    detail,
                    None,
                ))
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_row()
                .items_stretch()
                .flex_1()
                .min_h_0()
                .w_full()
                .gap_3()
                .child(self.render_file_sidebar(context))
                .child(
                    crate::chrome::column()
                        .flex_1()
                        .h_full()
                        .min_w_0()
                        .min_h_0()
                        .gap_2()
                        .child(self.render_scene_layer_animation_selectors(context))
                        .child(self.render_viewport())
                        .child(self.render_transport(context)),
                )
                .into_any_element()
        };

        let footer = crate::chrome::footer().child(
            Button::new("srd-close")
                .action()
                .label(i18n::ui("Close", "閉じる"))
                .on_click(|_, window, context| crate::design::close_dialog(window, context)),
        );

        crate::chrome::column()
            .id("srd-preview-dialog")
            .h_full()
            .gap_3()
            .pb_4()
            .type_body()
            .track_focus(&self.focus)
            .capture_key_down(context.listener(Self::on_capture_key_down))
            .on_key_down(context.listener(Self::on_key_down))
            .child(body)
            .child(footer)
    }
}

impl Shell {
    /// Tools > SurfRide (.srd) Previewer...: opens the interactive corpus previewer for all
    /// `.srd` files in the configured CHUNITHM folder.
    pub(super) fn open_surfride_preview_dialog(&mut self, window: &mut Window, context: &mut Context<Self>) {
        let data_directory = self.settings.umiguri.chunithm_data_directory.clone();
        self.open_dialog(
            DialogSpecification::panel(title(), DIALOG_WIDTH),
            window,
            context,
            |window, context| context.new(|context| SurfRidePreviewDialog::new(data_directory, window, context)),
        );
    }
}
