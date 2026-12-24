//! Margrete typography, colours and window presentation.

// Rust guideline compliant 2026-11-28

use crate::overlay::Host;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use crate::icons::IconName;

use crate::input::InputState;

use gpui::{
    AnyElement, AnyWindowHandle, App, Entity, FocusHandle, Focusable, FontFeatures, FontWeight,
    Hsla, IntoElement, ParentElement as _, Render, RenderOnce, SharedString, Styled, Window,
    WindowOptions, div, px, rgb,
};

use crate::fonts::MONO_FONT;

/// Base size for GPUI spacing.
pub(crate) const REM: f32 = 16.0;

/// Fixed sizes of the chrome, in pixels, all on the 4px grid.
pub(crate) mod size {
    /// Height of the application menu bar.
    pub(crate) const MENU_BAR: f32 = 32.0;
    /// Height of the status bar.
    pub(crate) const STATUS_BAR: f32 = 32.0;
    /// Height of a pane's header.
    pub(crate) const PANE_HEADER: f32 = 40.0;
    /// Height of a list or table row.
    pub(crate) const ROW: f32 = 28.0;
    /// Height of a small control.
    pub(crate) const CONTROL: f32 = 24.0;
    /// Side of an icon.
    pub(crate) const ICON: f32 = 16.0;
    /// Side of a small icon, inside dense controls.
    pub(crate) const ICON_SM: f32 = 14.0;
    /// Width of a small dialog.
    pub(crate) const DIALOG_SM: f32 = 360.0;
    /// Width of a medium dialog.
    pub(crate) const DIALOG_MD: f32 = 480.0;
    /// Width of a large dialog.
    pub(crate) const DIALOG_LG: f32 = 640.0;
    /// Width of the two-pane Material 3 Expressive settings dialog.
    pub(crate) const DIALOG_SETTINGS: f32 = 860.0;
    /// Height of every dialog form field (text, number, dropdown), of a
    /// dialog action button and of a form row, so switches line up with the fields around them.
    pub(crate) const FIELD: f32 = 32.0;
    /// Narrowest a dialog action button gets, so OK, Cancel and their neighbours match.
    pub(crate) const ACTION_MIN_WIDTH: f32 = 88.0;
    /// Body height of a panel dialog (tabbed forms and previews); a shorter window shrinks it.
    pub(crate) const PANEL_HEIGHT: f32 = 600.0;
    /// Room a panel dialog leaves around its body: the window margins, the title and padding.
    pub(crate) const PANEL_CHROME_HEIGHT: f32 = 140.0;
    /// Width of a scrollbar's track; the thumb is a 4px pill inside it, 6px while dragged.
    pub(crate) const SCROLLBAR: f32 = 14.0;
    /// Room kept clear beside scrolling content for the scrollbar: the thumb sits at its far
    /// edge, leaving about 15px between it and the content.
    pub(crate) const SCROLL_GUTTER: f32 = 24.0;
    /// The dialog's own side padding, which a dialog's scrollbar sits in.
    pub(crate) const DIALOG_PADDING: f32 = 24.0;
}

/// Corner radii, in pixels: the Material 3 Expressive shape scale.
///
/// | Token     | Radius | MD3 shape         | Used by                                   |
/// |-----------|--------|-------------------|-------------------------------------------|
/// | `XS`      | 4      | extra-small       | inner corners of segmented lists, checkbox |
/// | `SMALL`   | 8      | small             | a pressed button's morphed corners, chips   |
/// | `CONTROL` | 12     | medium            | inputs, menu items, toolbar segments       |
/// | `CARD`    | 16     | large             | cards, lists, menus, banks                 |
/// | `OVERLAY` | 20     | large-increased   | the inset sheets (chart view, panes)       |
/// | `DIALOG`  | 28     | extra-large       | dialogs                                    |
///
/// Buttons, chips and switches are fully rounded (`rounded_full`).
pub(crate) mod radius {
    /// Inner corners of connected groups and segmented lists; checkboxes.
    pub(crate) const XS: f32 = 4.0;
    /// The corners a pill button morphs to while pressed, and small chips.
    pub(crate) const SMALL: f32 = 8.0;
    /// Inputs, menu items, toolbar segments.
    pub(crate) const CONTROL: f32 = 12.0;
    /// Rows, cards, lists, menus.
    pub(crate) const CARD: f32 = 16.0;
    /// The inset content sheets (chart view, panes) and popovers.
    pub(crate) const OVERLAY: f32 = 20.0;
    /// Dialogs.
    pub(crate) const DIALOG: f32 = 28.0;
}

/// The rounded corners of an inset sheet, drawn over its content.
///
/// gpui clips children to a rectangle, so a canvas painted edge to edge squares off its sheet's
/// corners. This puts a ring in the shell colour around the sheet. The ring's inner edge has the
/// sheet's radius and covers the square corners. The sheet has no outline: its tone apart from the
/// shell sets it off, as Material 3's surface containers do. Add it as the last child of a
/// `relative` sheet that has no border of its own.
pub(crate) fn sheet_corners() -> AnyElement {
    let r = px(radius::OVERLAY);
    div()
        .absolute()
        .top(-r)
        .left(-r)
        .right(-r)
        .bottom(-r)
        .border(r)
        .border_color(ui().base)
        .rounded(r * 2.0)
        .into_any_element()
}

/// The colour roles of the chrome.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ui {
    /// Tier 0: the shell: the window and the bars on it (menu bar, toolbar, status bar).
    pub base: Hsla,
    /// Tier 1: the inset sheets the content sits on (panes, wells inside dialogs).
    pub raised: Hsla,
    /// Tier 2: controls and lists inside a raised surface.
    pub interactive: Hsla,
    /// The header bar of a pane or of the chart view: a step off the sheet it heads, so it reads
    /// as a handle apart from the content.
    pub header: Hsla,
    /// Tier 3: dialogs, menus, popovers, toasts.
    pub overlay: Hsla,
    /// A hovered control or row.
    pub hover: Hsla,
    /// A pressed control.
    pub pressed: Hsla,
    /// A selected row or the active segment of a group.
    pub selected: Hsla,
    /// An opaque field surface a step off `interactive`, behind the control with the focus.
    pub focus: Hsla,
    /// The 1px hairline between surfaces.
    pub border: Hsla,
    /// A hairline that has to read on interactive surfaces (inputs, trays).
    pub border_strong: Hsla,
    /// Primary text.
    pub text: Hsla,
    /// Secondary text: labels, meta.
    pub text_secondary: Hsla,
    /// Muted text: captions, placeholders, disabled.
    pub text_muted: Hsla,
    /// The one accent: primary buttons, switches that are on, playback progress.
    pub accent: Hsla,
    /// The accent under the pointer.
    pub accent_hover: Hsla,
    /// The accent pressed.
    pub accent_pressed: Hsla,
    /// Text on the accent.
    pub on_accent: Hsla,
    /// MD3 secondary container: a neutral tonal fill a step above the controls, behind selected
    /// and toggled controls (a picked tool, an active nav item, the current menu choice). Kept
    /// neutral so selected labels stay plain, high-contrast text; the accent marks state only.
    pub accent_container: Hsla,
    /// Text and icons on [`Ui::accent_container`], and the accent used as text on surfaces.
    pub on_accent_container: Hsla,
    /// Tooltips and snackbars: a raised neutral surface a step off the overlays.
    pub inverse: Hsla,
    /// Text on [`Ui::inverse`].
    pub on_inverse: Hsla,
    /// Muted semantic colours.
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    /// The scrim behind modal overlays.
    pub scrim: Hsla,
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

fn white(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: alpha,
    }
}

fn black(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: alpha,
    }
}

/// The two themes of the port: Margrete's window follows the Windows app theme, and the port's
/// own design has a dark and a light variant of the same tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Mode {
    #[default]
    Dark,
    Light,
}

impl Mode {
    pub(crate) fn from_setting(value: i32) -> Self {
        if value == 1 { Self::Light } else { Self::Dark }
    }

    pub(crate) const fn setting(self) -> i32 {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The theme in effect.
static MODE: AtomicUsize = AtomicUsize::new(0);

/// Sets the palette used for the next frame.
pub(crate) fn set_mode(mode: Mode) {
    MODE.store(mode.index(), Ordering::Relaxed);
}

/// The mode in effect.
pub(crate) fn mode() -> Mode {
    if MODE.load(Ordering::Relaxed) == 1 {
        Mode::Light
    } else {
        Mode::Dark
    }
}

/// The colour tokens, after Antigravity's dark theme: the chrome sits on a light shell and the
/// content on darker inset sheets. Text tiers measured against the shell (the lightest surface
/// under text): primary 18.0:1, secondary 9.9:1, muted 5.3:1.
static DARK: LazyLock<Ui> = LazyLock::new(|| Ui {
    base: hex(0x18_181b),
    raised: hex(0x10_1011),
    interactive: hex(0x1c_1c20),
    header: hex(0x1d_1d21),
    overlay: hex(0x1b_1b1f),
    hover: white(0.075),
    pressed: white(0.12),
    selected: white(0.09),
    focus: hex(0x27_272c),
    border: white(0.06),
    border_strong: white(0.085),
    text: hex(0xff_ffff),
    text_secondary: hex(0xbc_bdc6),
    text_muted: hex(0x87_888f),
    accent: hex(0x2f_71e3),
    accent_hover: hex(0x45_83ec),
    accent_pressed: hex(0x28_63c9),
    on_accent: hex(0xff_ffff),
    accent_container: hex(0x38_383e),
    on_accent_container: hex(0xff_ffff),
    inverse: hex(0x2c_2c31),
    on_inverse: hex(0xff_ffff),
    success: hex(0x7a_ae66),
    warning: hex(0xca_b43e),
    danger: hex(0xde_5555),
    scrim: Hsla {
        a: 0.5,
        ..hex(0x00_0000)
    },
});

/// The same tokens in light, after Windows 11's light theme: white inset sheets on a pale
/// shell. Text tiers measured against the shell: primary 14.5:1, secondary 8.4:1, muted 5.1:1.
static LIGHT: LazyLock<Ui> = LazyLock::new(|| Ui {
    base: hex(0xf3_f3f3),
    raised: hex(0xff_ffff),
    interactive: hex(0xff_ffff),
    header: hex(0xf8_f8f9),
    overlay: hex(0xfa_fafa),
    hover: black(0.05),
    pressed: black(0.09),
    selected: black(0.07),
    focus: hex(0xee_eef0),
    border: black(0.09),
    border_strong: black(0.16),
    text: hex(0x1b_1b1f),
    text_secondary: hex(0x45_464d),
    text_muted: hex(0x63_646b),
    accent: hex(0x2f_71e3),
    accent_hover: hex(0x45_83ec),
    accent_pressed: hex(0x28_63c9),
    on_accent: hex(0xff_ffff),
    accent_container: hex(0xe2_e2e6),
    on_accent_container: hex(0x1b_1b1f),
    inverse: hex(0x2f_3036),
    on_inverse: hex(0xf3_f3f3),
    success: hex(0x2e_7d32),
    warning: hex(0x8a_6d00),
    danger: hex(0xc6_2828),
    scrim: black(0.35),
});

/// The colour tokens of the chrome.
pub(crate) fn ui() -> &'static Ui {
    match mode() {
        Mode::Dark => &DARK,

        Mode::Light => &LIGHT,
    }
}

/// OpenType features that make digits equal width.
fn tabular_features() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".into(), 1)]))
}

/// Sizes and line heights of [`TypeScale`], in pixels.
mod type_scale {
    pub(super) const TITLE_SIZE: f32 = 20.0;
    pub(super) const TITLE_LINE_HEIGHT: f32 = 28.0;
    pub(super) const SECTION_SIZE: f32 = 14.0;
    pub(super) const SECTION_LINE_HEIGHT: f32 = 20.0;
    pub(super) const BODY_SIZE: f32 = 14.0;
    pub(super) const BODY_LINE_HEIGHT: f32 = 20.0;
    pub(super) const METADATA_SIZE: f32 = 12.0;
    pub(super) const METADATA_LINE_HEIGHT: f32 = 16.0;
    pub(super) const CAPTION_SIZE: f32 = 11.0;
    pub(super) const CAPTION_LINE_HEIGHT: f32 = 16.0;
    pub(super) const MONO_SIZE: f32 = 13.0;
    pub(super) const MONO_LINE_HEIGHT: f32 = 20.0;
}

/// Space between two rows of a section's card, in pixels.
const SECTION_ROW_GAP: f32 = 2.0;

/// Measures of a [`field_error`], in pixels.
mod field_error_size {
    pub(super) const TEXT: f32 = 12.0;
    pub(super) const LINE_HEIGHT: f32 = 16.0;
    /// Moves the icon down to the middle of the first line.
    pub(super) const ICON_TOP_MARGIN: f32 = 1.0;
}

/// Measures of an [`empty_state`], in pixels.
mod empty_state_size {
    pub(super) const ICON: f32 = 20.0;
    pub(super) const MAX_DESCRIPTION_WIDTH: f32 = 280.0;
}

/// The type scale, after MD3 Expressive's emphasized styles. Sizes and line heights are in pixels.
///
/// | Role     | Size/line | Weight   | Colour    |
/// |----------|-----------|----------|-----------|
/// | Title    | 20/28     | SemiBold | primary   |
/// | Section  | 14/20     | SemiBold | primary   |
/// | Body     | 14/20     | Regular  | primary   |
/// | Meta     | 12/16     | Regular  | secondary |
/// | Caption  | 11/16     | Medium   | muted     |
/// | Mono     | 13/20     | Regular  | primary   |
pub(crate) trait TypeScale: Styled + Sized {
    /// Dialog and page titles.
    fn type_title(self) -> Self {
        self.text_size(px(type_scale::TITLE_SIZE))
            .line_height(px(type_scale::TITLE_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ui().text)
    }

    /// Headers of panes, groups and sections.
    fn type_section(self) -> Self {
        self.text_size(px(type_scale::SECTION_SIZE))
            .line_height(px(type_scale::SECTION_LINE_HEIGHT))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(ui().text)
    }

    /// Running text, labels of controls and rows.
    fn type_body(self) -> Self {
        self.text_size(px(type_scale::BODY_SIZE))
            .line_height(px(type_scale::BODY_LINE_HEIGHT))
            .font_weight(FontWeight::NORMAL)
            .text_color(ui().text)
    }

    /// Secondary information: field labels, descriptions, status text.
    fn type_metadata(self) -> Self {
        self.text_size(px(type_scale::METADATA_SIZE))
            .line_height(px(type_scale::METADATA_LINE_HEIGHT))
            .font_weight(FontWeight::NORMAL)
            .text_color(ui().text_secondary)
    }

    /// The smallest text: hints, units, keyboard shortcuts.
    fn type_caption(self) -> Self {
        self.text_size(px(type_scale::CAPTION_SIZE))
            .line_height(px(type_scale::CAPTION_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ui().text_muted)
    }

    /// Values: ticks, BPM, measures, timing; tabular.
    fn type_mono(self) -> Self {
        self.font_family(MONO_FONT)
            .text_size(px(type_scale::MONO_SIZE))
            .line_height(px(type_scale::MONO_LINE_HEIGHT))
            .text_color(ui().text)
            .tabular()
    }

    /// Equal-width digits, for every number that is data.
    fn tabular(mut self) -> Self {
        self.text_style().font_features = Some(tabular_features());
        self
    }
}

impl<T: Styled> TypeScale for T {}

/// Opens a window and registers its overlay host.
pub(crate) fn open_window<V: Render + Focusable>(
    options: WindowOptions,
    context: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Option<(AnyWindowHandle, Entity<V>)> {
    let mut view = None;
    let handle = context
        .open_window(options, |window, context| {
            let content = build(window, context);
            window.focus(&content.focus_handle(context), context);
            view = Some(content.clone());
            window.set_rem_size(px(REM));
            Host::attach(content.into(), window, context)
        })
        .ok()?;
    Some((handle.into(), view?))
}

/// Where a dialog shows in the main window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Presentation {
    /// A centred modal this many pixels wide: [`size::DIALOG_SM`], [`size::DIALOG_MD`] or
    /// [`size::DIALOG_LG`], as tall as its content.
    Modal(f32),
    /// A centred modal this many pixels wide whose body is [`size::PANEL_H`] tall, for tabbed
    /// forms and previews that fill their height and scroll inside it.
    Panel(f32),
}

/// How a dialog is presented in the main window.
#[derive(Debug, Clone)]
pub(crate) struct DialogSpecification {
    /// Title in the dialog's header.
    pub title: SharedString,
    /// Modal or panel, and its width.
    pub presentation: Presentation,
}

impl DialogSpecification {
    /// A modal titled `title`, `width` pixels wide.
    pub(crate) fn modal(title: impl Into<SharedString>, width: f32) -> Self {
        Self {
            title: title.into(),
            presentation: Presentation::Modal(width),
        }
    }

    /// A panel titled `title`, `width` pixels wide and [`size::PANEL_H`] tall.
    pub(crate) fn panel(title: impl Into<SharedString>, width: f32) -> Self {
        Self {
            title: title.into(),
            presentation: Presentation::Panel(width),
        }
    }
}

/// A scrolling area whose content keeps clear of its scrollbar.
pub(crate) trait ScrollGutter {
    /// Pads the content's trailing edge by [`size::SCROLL_GUTTER`], so the overlaid scrollbar
    /// sits beside the content instead of over it.
    #[must_use]
    fn scroll_gutter(self) -> Self;
}

impl<E: Styled> ScrollGutter for E {
    fn scroll_gutter(self) -> Self {
        self.pr(px(size::SCROLL_GUTTER))
    }
}

/// Wraps a dialog's scrolling body so it reaches across the dialog's right padding
/// ([`size::DIALOG_PADDING`]): the scrollbar sits out in that padding, clear of the content. Pad
/// the body's right edge by the same [`size::DIALOG_PADDING`], so its content ends where the
/// tab bar and the footer end.
pub(crate) fn dialog_scroll(body: impl IntoElement) -> gpui::Div {
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .mr(-px(size::DIALOG_PADDING))
        .child(body)
}

/// Inset of a [`Section`] row from the edges of its card.
const SECTION_ROW_INSET: f32 = 16.0;
/// Space above and below a [`Section`] row's content, so a field-tall row is 56px, seven steps
/// of the 8px grid.
const SECTION_ROW_PAD: f32 = 12.0;

/// A group of settings in a dialog: a header over an MD3 Expressive segmented list, each row its
/// own tile 2px from the next, the group's outer corners large and its inner corners small.
///
/// Every row is inset [`SECTION_ROW_INSET`] from the card's edges, so the labels of all rows
/// share one left edge and their controls one right edge. A section without rows (a folded group)
/// shows its header alone.
#[derive(IntoElement)]
pub(crate) struct Section {
    header: AnyElement,
    rows: Vec<AnyElement>,
}

impl Section {
    /// An empty section under `header`.
    pub(crate) fn new(header: impl IntoElement) -> Self {
        Self {
            header: header.into_any_element(),
            rows: Vec::new(),
        }
    }

    /// Adds `row` at the bottom of the card.
    #[must_use]
    pub(crate) fn child(mut self, row: impl IntoElement) -> Self {
        self.rows.push(row.into_any_element());
        self
    }

    /// Adds each of `rows` at the bottom of the card, in order.
    #[must_use]
    pub(crate) fn children(mut self, rows: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.rows
            .extend(rows.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let count = self.rows.len();
        let card = (count > 0).then(|| {
            let (outer, inner) = (px(radius::CARD), px(radius::XS));
            let rows = self.rows.into_iter().enumerate().map(move |(index, row)| {
                let (first, last) = (index == 0, index + 1 == count);
                div()
                    .px(px(SECTION_ROW_INSET))
                    .py(px(SECTION_ROW_PAD))
                    .bg(ui().raised)
                    .rounded_t(if first { outer } else { inner })
                    .rounded_b(if last { outer } else { inner })
                    .child(row)
            });
            div().flex().flex_col().gap(px(SECTION_ROW_GAP)).children(rows)
        });
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.header)
            .children(card)
    }
}

/// The overlay host owns each dialog until its view calls [`close_dialog`].
pub(crate) fn open_dialog<V: Render>(
    window: &mut Window,
    context: &mut App,
    specification: DialogSpecification,
    view: &Entity<V>,
    initial_focus: &FocusHandle,
) {
    Host::show(window, context, specification, view.clone().into(), initial_focus);
}

/// Closes the topmost dialog of `window`.
pub(crate) fn close_dialog(window: &mut Window, context: &mut App) {
    Host::close(window, context);
}

/// Selects all of `field`'s text once it has been laid out. Selecting from a constructor, before
/// the first layout, leaves the input scrolled so its text is not drawn.
pub(crate) fn select_all_on_open(field: &Entity<InputState>, window: &mut Window) {
    let field = field.clone();
    window.on_next_frame(move |window, context| {
        field.update(context, |field, context| field.select_all(window, context));
    });
}

/// A calm inline error under a field: a small alert icon and the message in the danger colour.
pub(crate) fn field_error(message: impl Into<SharedString>) -> impl IntoElement {
    crate::chrome::row()
        .gap_1()
        .items_start()
        .text_size(px(field_error_size::TEXT))
        .line_height(px(field_error_size::LINE_HEIGHT))
        .text_color(ui().danger)
        .child(
            gpui::svg()
                .path(IconName::CircleAlert.path())
                .text_color(ui().danger)
                .size(px(size::ICON_SM))
                .flex_shrink_0()
                .mt(px(field_error_size::ICON_TOP_MARGIN)),
        )
        .child(div().child(message.into()))
}

/// An empty state: an icon, a one-line title, why it is empty and, optionally, the primary
/// action that fills it.
pub(crate) fn empty_state(
    icon: IconName,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    action: Option<AnyElement>,
) -> impl IntoElement {
    crate::chrome::column()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_2()
        .p_6()
        .text_center()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_12()
                .rounded_full()
                .bg(ui().accent_container)
                .child(
                    gpui::svg()
                        .path(icon.path())
                        .text_color(ui().on_accent_container)
                        .size(px(empty_state_size::ICON)),
                ),
        )
        .child(div().type_section().child(title.into()))
        .child(div().max_w(px(empty_state_size::MAX_DESCRIPTION_WIDTH)).type_metadata().child(description.into()))
        .children(action.map(|action| div().pt_2().child(action)))
}

/// The tone of a [`toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    /// Neutral information.
    Info,
    /// Something finished as asked.
    Success,
    /// Something needs attention but nothing was lost.
    Warning,
    /// Something failed.
    Error,
}

/// Shows a toast in the bottom-right corner of `window`: a short title and, optionally, a
/// detail line. Toasts replace message boxes for anything that only needs acknowledging.
pub(crate) fn toast(
    window: &mut Window,
    context: &mut App,
    tone: Tone,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
) {
    Host::toast(window, context, tone, title.into(), detail);
}

#[cfg(test)]
mod tests {
    use super::{Mode, mode, set_mode};

    #[test]
    fn each_theme_mode_round_trips_through_the_setting() {
        for expected in [Mode::Dark, Mode::Light] {
            assert_eq!(Mode::from_setting(expected.setting()), expected);
        }
        // A setting out of range reads as the dark scheme, as the profile does for any value.
        assert_eq!(Mode::from_setting(7), Mode::Dark);
        assert_eq!(Mode::from_setting(-1), Mode::Dark);
    }

    #[test]
    fn switching_the_mode_switches_the_tokens() {
        set_mode(Mode::Light);
        assert_eq!(mode(), Mode::Light);
        // The light sheet is the lighter of the two surfaces the chrome is drawn on.
        assert!(super::ui().raised.l > super::ui().base.l);
        set_mode(Mode::Dark);
        assert_eq!(mode(), Mode::Dark);
        assert!(super::ui().raised.l < super::ui().base.l);
    }
}
