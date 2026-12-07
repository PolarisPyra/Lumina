//! Margrete's design system on gpui-kit: the tokens every view draws its chrome from, the kit
//! theme built from them, and the helpers every window and dialog opens through.
//!
//! # Tokens
//!
//! - **Spacing** is a 4/8px grid. The window's rem is 16px, so gpui's spacing utilities land on
//!   it: `_0p5` 2px (hairline internals only), `_1` 4, `_2` 8, `_3` 12, `_4` 16, `_6` 24 and
//!   `_8` 32. No other steps. Fixed component sizes are in [`size`].
//! - **Type** is Inter plus JetBrains Mono, on the scale of [`TypeScale`]: title, section, body,
//!   meta, caption and mono. Every number shown as data is tabular ([`TypeScale::tabular`]).
//! - **Colour** is [`ui`]: four surface tiers, hairline borders, three text tiers that pass
//!   WCAG AA on every surface, one accent and muted semantic colours. The kit theme is built from
//!   the same values ([`apply_theme`]), so `cx.theme()` and [`ui`] always agree. The colours of
//!   the chart itself (notes, grid, cursor) are domain colours and live in `crate::palette`.
//! - **Radius** is [`radius`]: 6px controls, 8px rows and cards, 12px sheets and overlays; toolbar banks
//!   and selectors are 8px wells holding 6px buttons.
//! - **Motion** is the kit's motion tokens, set to 150/200/300ms; entries ease out on the kit's expo curve.
//! - **Icons** are Lucide at 16px (`crate::icons`).

// Rust guideline compliant 2026-11-28

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use gpui::assets::IconName;
use gpui::component::button::Button;
use gpui::component::dialog::DialogEntrance;
use gpui::component::input::InputState;
use gpui::component::notification::Notification;
use gpui::component::theme::{Theme, ThemeMode};
use gpui::component::{Icon, Root, Sizable as _, WindowExt as _, h_flex, v_flex};
use gpui::{
    Anchor, AnyElement, AnyWindowHandle, App, AppContext as _, Entity, FocusHandle, Focusable, FontFeatures,
    FontWeight, Hsla, IntoElement, ParentElement as _, Render, RenderOnce, SharedString, Styled, Window, WindowOptions,
    div, prelude::FluentBuilder as _, px, rgb,
};

use crate::fonts::{MONO_FONT, UI_FONT};

/// The window's rem: gpui-kit's controls and gpui's spacing utilities are sized in it.
pub(crate) const REM: f32 = 16.0;

/// Fixed sizes of the chrome, in pixels, all on the 4px grid.
pub(crate) mod size {
    /// Height of the application menu bar.
    pub(crate) const MENU_BAR: f32 = 32.0;
    /// Height of the main toolbar.
    pub(crate) const TOOLBAR: f32 = 40.0;
    /// Height of the status bar.
    pub(crate) const STATUS_BAR: f32 = 24.0;
    /// Height of a pane's header.
    pub(crate) const PANE_HEADER: f32 = 32.0;
    /// Height of a list or table row.
    pub(crate) const ROW: f32 = 28.0;
    /// Height of a small control (the kit's `Size::Small`).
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
    /// Height of every dialog form field (text, number, dropdown: the kit's medium size), of a
    /// dialog action button and of a form row, so switches line up with the fields around them.
    pub(crate) const FIELD: f32 = 32.0;
    /// Narrowest a dialog action button gets, so OK, Cancel and their neighbours match.
    pub(crate) const ACTION_MIN_W: f32 = 88.0;
    /// Body height of a panel dialog (tabbed forms and previews); a shorter window shrinks it.
    pub(crate) const PANEL_H: f32 = 600.0;
    /// Room a panel dialog leaves around its body: the window margins, the title and padding.
    pub(crate) const PANEL_CHROME_H: f32 = 140.0;
    /// Width of a scrollbar's track; the thumb is a 4px pill inside it, 6px while dragged.
    pub(crate) const SCROLLBAR: f32 = 14.0;
    /// Room kept clear beside scrolling content for the scrollbar: the thumb sits at its far
    /// edge, leaving about 15px between it and the content.
    pub(crate) const SCROLL_GUTTER: f32 = 24.0;
    /// The kit dialog's own side padding, which a dialog's scrollbar sits in.
    pub(crate) const DIALOG_PADDING: f32 = 16.0;
}

/// Corner radii, in pixels.
pub(crate) mod radius {
    /// Buttons, inputs, menu items.
    pub(crate) const CONTROL: f32 = 6.0;
    /// Rows, cards, lists, menus.
    pub(crate) const CARD: f32 = 8.0;
    /// The inset content sheets (chart view, panes), dialogs and popovers.
    pub(crate) const OVERLAY: f32 = 12.0;
}

/// The rounded corners and hairline of an inset sheet, drawn over its content.
///
/// gpui clips children to a rectangle, so a canvas painted edge to edge squares off its sheet's
/// corners. This puts a ring in the shell colour around the sheet. The ring's inner edge has the
/// sheet's radius and covers the square corners. It then redraws the hairline on top. Add it as
/// the last child of a `relative` sheet that has no border of its own.
pub(crate) fn sheet_corners() -> [AnyElement; 2] {
    let r = px(radius::OVERLAY);
    [
        div()
            .absolute()
            .top(-r)
            .left(-r)
            .right(-r)
            .bottom(-r)
            .border(r)
            .border_color(ui().base)
            .rounded(r * 2.0)
            .into_any_element(),
        div().absolute().inset_0().border_1().border_color(ui().border).rounded(r).into_any_element(),
    ]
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
    /// Tier 3: dialogs, menus, popovers, toasts.
    pub overlay: Hsla,
    /// A hovered control or row.
    pub hover: Hsla,
    /// A pressed control.
    pub pressed: Hsla,
    /// A selected row or the active segment of a group.
    pub selected: Hsla,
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
    /// The one accent: primary buttons, focus, the active tool.
    pub accent: Hsla,
    /// The accent under the pointer.
    pub accent_hover: Hsla,
    /// The accent pressed.
    pub accent_pressed: Hsla,
    /// A quiet tint of the accent, behind an active item.
    pub accent_subtle: Hsla,
    /// Text on the accent.
    pub on_accent: Hsla,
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
    Hsla { h: 0.0, s: 0.0, l: 1.0, a: alpha }
}

fn black(alpha: f32) -> Hsla {
    Hsla { h: 0.0, s: 0.0, l: 0.0, a: alpha }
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

/// The theme in effect. [`ui`] and [`apply_theme`] both read it, so they never disagree.
static MODE: AtomicUsize = AtomicUsize::new(0);

/// Switches the tokens to `mode`; the caller then applies the theme to the kit with
/// [`apply_theme`].
pub(crate) fn set_mode(mode: Mode) {
    MODE.store(mode.index(), Ordering::Relaxed);
}

/// The mode in effect.
pub(crate) fn mode() -> Mode {
    if MODE.load(Ordering::Relaxed) == 1 { Mode::Light } else { Mode::Dark }
}

/// The colour tokens, after Antigravity's dark theme: the chrome sits on a light shell and the
/// content on darker inset sheets. Text tiers measured against the shell (the lightest surface
/// under text): primary 18.0:1, secondary 9.9:1, muted 5.3:1.
static DARK: LazyLock<Ui> = LazyLock::new(|| Ui {
    base: hex(0x18_181b),
    raised: hex(0x10_1011),
    interactive: hex(0x1c_1c20),
    overlay: hex(0x1b_1b1f),
    hover: white(0.075),
    pressed: white(0.12),
    selected: white(0.09),
    border: white(0.06),
    border_strong: white(0.085),
    text: hex(0xff_ffff),
    text_secondary: hex(0xbc_bdc6),
    text_muted: hex(0x87_888f),
    accent: hex(0x2f_71e3),
    accent_hover: hex(0x45_83ec),
    accent_pressed: hex(0x28_63c9),
    accent_subtle: Hsla { a: 0.18, ..hex(0x2f_71e3) },
    on_accent: hex(0xff_ffff),
    success: hex(0x7a_ae66),
    warning: hex(0xca_b43e),
    danger: hex(0xde_5555),
    scrim: Hsla { a: 0.5, ..hex(0x00_0000) },
});

/// The same tokens in light, after Windows 11's light theme: white inset sheets on a pale
/// shell. Text tiers measured against the shell: primary 14.5:1, secondary 8.4:1, muted 5.1:1.
static LIGHT: LazyLock<Ui> = LazyLock::new(|| Ui {
    base: hex(0xf3_f3f3),
    raised: hex(0xff_ffff),
    interactive: hex(0xff_ffff),
    overlay: hex(0xfa_fafa),
    hover: black(0.05),
    pressed: black(0.09),
    selected: black(0.07),
    border: black(0.09),
    border_strong: black(0.16),
    text: hex(0x1b_1b1f),
    text_secondary: hex(0x45_464d),
    text_muted: hex(0x63_646b),
    accent: hex(0x2f_71e3),
    accent_hover: hex(0x45_83ec),
    accent_pressed: hex(0x28_63c9),
    accent_subtle: Hsla { a: 0.14, ..hex(0x2f_71e3) },
    on_accent: hex(0xff_ffff),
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

/// The type scale. Sizes and line heights are in pixels.
///
/// | Role     | Size/line | Weight   | Colour    |
/// |----------|-----------|----------|-----------|
/// | Title    | 16/24     | Medium   | primary   |
/// | Section  | 14/20     | Medium   | primary   |
/// | Body     | 14/20     | Regular  | primary   |
/// | Meta     | 12/16     | Regular  | secondary |
/// | Caption  | 11/16     | Medium   | muted     |
/// | Mono     | 13/20     | Regular  | primary   |
pub(crate) trait TypeScale: Styled + Sized {
    /// Dialog and page titles.
    fn type_title(self) -> Self {
        self.text_size(px(16.0)).line_height(px(24.0)).font_weight(FontWeight::MEDIUM).text_color(ui().text)
    }

    /// Headers of panes, groups and sections.
    fn type_section(self) -> Self {
        self.text_size(px(14.0)).line_height(px(20.0)).font_weight(FontWeight::MEDIUM).text_color(ui().text)
    }

    /// Running text, labels of controls and rows.
    fn type_body(self) -> Self {
        self.text_size(px(14.0)).line_height(px(20.0)).font_weight(FontWeight::NORMAL).text_color(ui().text)
    }

    /// Secondary information: field labels, descriptions, status text.
    fn type_meta(self) -> Self {
        self.text_size(px(12.0)).line_height(px(16.0)).font_weight(FontWeight::NORMAL).text_color(ui().text_secondary)
    }

    /// The smallest text: hints, units, keyboard shortcuts.
    fn type_caption(self) -> Self {
        self.text_size(px(11.0)).line_height(px(16.0)).font_weight(FontWeight::MEDIUM).text_color(ui().text_muted)
    }

    /// Values: ticks, BPM, measures, timing; tabular.
    fn type_mono(self) -> Self {
        self.font_family(MONO_FONT).text_size(px(13.0)).line_height(px(20.0)).text_color(ui().text).tabular()
    }

    /// Equal-width digits, for every number that is data.
    fn tabular(mut self) -> Self {
        self.text_style().font_features = Some(tabular_features());
        self
    }
}

impl<T: Styled> TypeScale for T {}

/// Builds the kit's global theme from [`ui`]. Call after `gpui::init`.
#[expect(
    clippy::too_many_lines,
    reason = "one assignment per kit colour role, kept together so the mapping reads as a table"
)]
pub(crate) fn apply_theme(cx: &mut App) {
    // A mode change reloads the kit's own palette, so it goes first and the tokens over it in a
    // second update, which also carries them into the kit's derived tokens.
    let mode = match mode() {
        Mode::Dark => ThemeMode::Dark,
        Mode::Light => ThemeMode::Light,
    };
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        let ui = ui();
        theme.font_family = UI_FONT.into();
        theme.font_size = px(REM);
        theme.mono_font_family = MONO_FONT.into();
        theme.mono_font_size = px(13.0);
        theme.radius = px(radius::CONTROL);
        theme.radius_lg = px(radius::OVERLAY);
        theme.shadow = true;
        theme.focus_ring = true;
        theme.notification.placement = Anchor::BottomRight;
        theme.motion.duration_fast = Duration::from_millis(150);
        theme.motion.duration_normal = Duration::from_millis(200);
        theme.motion.duration_slow = Duration::from_millis(300);

        let c = &mut theme.colors;
        c.background = ui.overlay;
        c.foreground = ui.text;
        c.border = ui.border_strong;
        c.input = ui.border_strong;
        c.ring = ui.accent;
        c.caret = ui.text;
        c.selection = ui.accent_subtle;
        c.window_border = ui.border;
        c.muted = ui.interactive;
        c.muted_foreground = ui.text_muted;
        c.accent = ui.hover;
        c.accent_foreground = ui.text;
        c.popover = ui.overlay;
        c.popover_foreground = ui.text;
        c.description_list_label = ui.base;
        c.description_list_label_foreground = ui.text_secondary;
        c.group_box = ui.base;
        c.group_box_foreground = ui.text;
        c.accordion = ui.base;
        c.skeleton = ui.interactive;
        c.link = ui.accent_hover;
        c.link_hover = ui.on_accent;
        c.link_active = ui.accent;

        c.primary = ui.accent;
        c.primary_hover = ui.accent_hover;
        c.primary_active = ui.accent_pressed;
        c.primary_foreground = ui.on_accent;
        c.secondary = ui.interactive;
        c.secondary_hover = ui.hover;
        c.secondary_active = ui.pressed;
        c.secondary_foreground = ui.text;

        c.button = ui.interactive;
        c.button_hover = ui.hover;
        c.button_active = ui.pressed;
        c.button_foreground = ui.text;
        c.button_primary = ui.accent;
        c.button_primary_hover = ui.accent_hover;
        c.button_primary_active = ui.accent_pressed;
        c.button_primary_foreground = ui.on_accent;
        c.button_secondary = ui.interactive;
        c.button_secondary_hover = ui.hover;
        c.button_secondary_active = ui.pressed;
        c.button_secondary_foreground = ui.text;
        c.button_danger = ui.danger;
        c.button_danger_hover = ui.danger;
        c.button_danger_active = ui.danger;
        c.button_danger_foreground = ui.on_accent;

        c.success = ui.success;
        c.success_hover = ui.success;
        c.success_active = ui.success;
        c.danger = ui.danger;
        c.danger_hover = ui.danger;
        c.danger_active = ui.danger;
        c.warning = ui.warning;
        c.warning_hover = ui.warning;
        c.warning_active = ui.warning;
        c.info = ui.accent;

        c.list = ui.interactive;
        c.list_hover = ui.hover;
        c.list_active = ui.selected;
        c.list_active_border = ui.border_strong;
        c.list_even = ui.interactive;
        c.list_head = ui.base;
        c.title_bar = ui.base;
        c.title_bar_border = ui.border;
        c.status_bar = ui.base;
        c.status_bar_border = ui.border;
        c.tab_bar = ui.base;
        c.tab_bar_segmented = ui.raised;
        c.tab = ui.base;
        c.tab_active = ui.interactive;
        c.tab_foreground = ui.text_secondary;
        c.tab_active_foreground = ui.text;
        c.sidebar = ui.base;
        c.sidebar_border = ui.border;
        c.sidebar_foreground = ui.text;
        c.sidebar_accent = ui.hover;
        c.sidebar_accent_foreground = ui.text;
        c.sidebar_primary = ui.accent;
        c.sidebar_primary_foreground = ui.on_accent;
        c.switch = ui.border_strong;
        c.switch_thumb = ui.text;
        c.slider_bar = ui.accent;
        c.slider_thumb = ui.text;
        c.progress_bar = ui.accent;
        c.overlay = ui.scrim;
        c.drag_border = ui.accent;
        c.drop_target = ui.accent_subtle;
        c.table = ui.interactive;
        c.table_even = ui.interactive;
        c.table_hover = ui.hover;
        c.table_active = ui.selected;
        c.table_active_border = ui.border_strong;
        c.table_head = ui.base;
        c.table_head_foreground = ui.text_secondary;
        c.table_row_border = ui.border;
        c.scrollbar = gpui::transparent_black();
        c.scrollbar_thumb = ui.border_strong;
        c.scrollbar_thumb_hover = ui.text_muted;
    });
    slim_scrollbars(cx);
}

/// Narrows every scrollbar to [`size::SCROLLBAR`] with a pill thumb.
///
/// The scrollbar paints from the kit's base theme, which [`Theme::update`] rebuilds from the kit
/// theme with a 16px track, so this runs after it and edits the rebuilt copy.
fn slim_scrollbars(cx: &mut App) {
    let track = px(size::SCROLLBAR);
    let base = gpui::base::Theme::global_mut(cx);
    let styles = base
        .scrollbar
        .styles()
        .clone()
        .track(|style| style.width(track))
        .track_hover(|style| style.width(track))
        .track_active(|style| style.width(track))
        .thumb(|style| style.width(px(4.0)).inset(px(5.0)).radius(px(2.0)))
        .thumb_hover(|style| style.width(px(4.0)).inset(px(5.0)).radius(px(2.0)))
        .thumb_active(|style| style.width(px(6.0)).inset(px(4.0)).radius(px(3.0)));
    base.scrollbar = base.scrollbar.clone().with_styles(styles);
}

/// Opens a window whose root is the kit's [`Root`] around the view `build` makes, focuses that
/// view and returns it with the window. The kit's menus, selects, tooltips and dialogs only show
/// in a window rooted this way.
pub(crate) fn open_window<V: Render + Focusable>(
    options: WindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Option<(AnyWindowHandle, Entity<V>)> {
    let mut view = None;
    let handle = cx
        .open_window(options, |window, cx| {
            let content = build(window, cx);
            window.focus(&content.focus_handle(cx), cx);
            view = Some(content.clone());
            cx.new(|cx| Root::new(content, window, cx))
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
pub(crate) struct DialogSpec {
    /// Title in the dialog's header.
    pub title: SharedString,
    /// Modal or panel, and its width.
    pub presentation: Presentation,
}

impl DialogSpec {
    /// A modal titled `title`, `width` pixels wide.
    pub(crate) fn modal(title: impl Into<SharedString>, width: f32) -> Self {
        Self { title: title.into(), presentation: Presentation::Modal(width) }
    }

    /// A panel titled `title`, `width` pixels wide and [`size::PANEL_H`] tall.
    pub(crate) fn panel(title: impl Into<SharedString>, width: f32) -> Self {
        Self { title: title.into(), presentation: Presentation::Panel(width) }
    }
}

/// The one size of a labelled dialog button.
pub(crate) trait ActionButton {
    /// Sizes the button as a dialog action: the kit's large size (32px tall, base-size text),
    /// 16px of padding either side and at least [`size::ACTION_MIN_W`] wide.
    #[must_use]
    fn action(self) -> Self;
}

impl ActionButton for Button {
    fn action(self) -> Self {
        self.large().h(px(size::FIELD)).px_4().min_w(px(size::ACTION_MIN_W))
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
    div().flex_1().min_h_0().flex().flex_col().mr(-px(size::DIALOG_PADDING)).child(body)
}

/// Inset of a [`Section`] row from the edges of its card.
const SECTION_ROW_INSET: f32 = 16.0;
/// Space above and below a [`Section`] row's content, so a field-tall row is 56px, seven steps
/// of the 8px grid.
const SECTION_ROW_PAD: f32 = 12.0;

/// A group of settings in a dialog: a header over a flat card whose rows are split by hairlines.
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
        Self { header: header.into_any_element(), rows: Vec::new() }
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
        self.rows.extend(rows.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let card = (!self.rows.is_empty()).then(|| {
            let rows = self.rows.into_iter().enumerate().map(|(index, row)| {
                div()
                    .px(px(SECTION_ROW_INSET))
                    .py(px(SECTION_ROW_PAD))
                    .when(index > 0, |row| row.border_t_1().border_color(ui().border))
                    .child(row)
            });
            div()
                .flex()
                .flex_col()
                .rounded(px(radius::CARD))
                .border_1()
                .border_color(ui().border)
                .bg(ui().raised)
                .children(rows)
        });
        div().flex().flex_col().gap_2().child(self.header).children(card)
    }
}

/// Opens `view` in `window` as a centred kit dialog, sized as `spec` describes.
///
/// The view keeps its own keyboard handling, including Escape (its cancel), so the kit's own
/// Escape and backdrop dismissal are off; the view closes itself with [`close_dialog`].
/// `initial_focus` gets the focus once, when the dialog first renders. The kit holds the view
/// only while the dialog is open, so it is released when the dialog closes.
pub(crate) fn open_dialog<V: Render>(
    window: &mut Window,
    cx: &mut App,
    spec: DialogSpec,
    view: &Entity<V>,
    initial_focus: FocusHandle,
) {
    let view = view.clone();
    let focus = Cell::new(Some(initial_focus));
    let title = spec.title;
    let (width, panel) = match spec.presentation {
        Presentation::Modal(width) => (width, false),
        Presentation::Panel(width) => (width, true),
    };
    window.open_dialog(cx, move |dialog, window, cx| {
        if let Some(focus) = focus.take() {
            window.focus(&focus, cx);
        }
        let dialog = dialog
            .title(title.clone())
            .w(px(width))
            .centered()
            .entrance(DialogEntrance::FadeSlide)
            .keyboard(false)
            .overlay_closable(false)
            .close_button(false);
        if panel {
            // A fixed body height, so views that fill their height (tab bodies, previews) have
            // one to fill; the kit scrolls nothing itself.
            let room = f32::from(window.viewport_size().height) - size::PANEL_CHROME_H;
            let height = size::PANEL_H.min(room).max(size::PANEL_CHROME_H);
            dialog.child(div().h(px(height)).flex().flex_col().child(view.clone()))
        } else {
            dialog.child(view.clone())
        }
    });
}

/// Closes the topmost dialog of `window`.
pub(crate) fn close_dialog(window: &mut Window, cx: &mut App) {
    window.close_dialog(cx);
}

/// Selects all of `field`'s text once it has been laid out. Selecting from a constructor, before
/// the first layout, leaves the kit input scrolled so its text is not drawn.
pub(crate) fn select_all_on_open(field: &Entity<InputState>, window: &mut Window) {
    let field = field.clone();
    window.on_next_frame(move |window, cx| field.update(cx, |field, cx| field.select_all(window, cx)));
}

/// A calm inline error under a field: a small alert icon and the message in the danger colour.
pub(crate) fn field_error(message: impl Into<SharedString>) -> impl IntoElement {
    h_flex()
        .gap_1()
        .items_start()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(ui().danger)
        .child(Icon::new(IconName::CircleAlert).size(px(size::ICON_SM)).flex_shrink_0().mt(px(1.0)))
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
    v_flex()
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
                .size_8()
                .rounded(px(radius::CARD))
                .bg(ui().interactive)
                .text_color(ui().text_secondary)
                .child(Icon::new(icon).size(px(size::ICON))),
        )
        .child(div().type_section().child(title.into()))
        .child(div().max_w(px(280.0)).type_meta().child(description.into()))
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
    cx: &mut App,
    tone: Tone,
    title: impl Into<SharedString>,
    detail: Option<SharedString>,
) {
    let title = title.into();
    let note = match (tone, detail) {
        (Tone::Info, Some(detail)) => Notification::info(detail).title(title),
        (Tone::Success, Some(detail)) => Notification::success(detail).title(title),
        (Tone::Warning, Some(detail)) => Notification::warning(detail).title(title),
        (Tone::Error, Some(detail)) => Notification::error(detail).title(title),
        (Tone::Info, None) => Notification::info(title),
        (Tone::Success, None) => Notification::success(title),
        (Tone::Warning, None) => Notification::warning(title),
        (Tone::Error, None) => Notification::error(title),
    };
    window.push_notification(note, cx);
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
