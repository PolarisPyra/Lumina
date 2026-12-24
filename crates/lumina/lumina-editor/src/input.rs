//! Form text editing. All internal positions are UTF-8 byte boundaries.

// Rust guideline compliant 2026-12-18

mod control;
mod native;

pub(crate) use control::Input;
use gpui::{
    App, ClipboardItem, EntityInputHandler, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    Pixels, Point, ShapedLine, SharedString, Window, prelude::*,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation as _;

pub(crate) enum InputEvent {
    Change,
    Focus,
    Blur,
    PressEnter,
}
pub(crate) enum Step {
    Up,
    Down,
}

#[derive(Default, Clone)]
struct Edit {
    text: SharedString,
    anchor: usize,
    cursor: usize,
}

impl Edit {
    fn selection(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    fn adjacent(&self, left: bool) -> usize {
        let at = self.cursor;
        if left {
            self.text[..at]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        } else {
            at + self.text[at..].graphemes(true).next().map_or(0, str::len)
        }
    }
    fn line(&self) -> Range<usize> {
        let at = self.cursor;
        let start = self.text[..at].rfind('\n').map_or(0, |i| i + 1);
        let end = self.text[at..]
            .find('\n')
            .map_or(self.text.len(), |i| at + i);
        start..end
    }
}

struct Line {
    offset: usize,
    origin: Point<Pixels>,
    shaped: ShapedLine,
}

pub(crate) struct InputState {
    focus: FocusHandle,
    edit: Edit,
    marked: Option<Range<usize>>,
    history: Vec<Edit>,
    redo: Vec<Edit>,
    lines: Vec<Line>,
    scroll: Point<Pixels>,
    placeholder: SharedString,
    multiline: bool,
    readonly: bool,
    validate: fn(&str) -> bool,
    dragging: bool,
}

impl EventEmitter<InputEvent> for InputState {}
impl EventEmitter<Step> for InputState {}
impl Focusable for InputState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl InputState {
    pub(crate) fn new(window: &mut Window, context: &mut Context<Self>) -> Self {
        let focus = context.focus_handle().tab_stop(true);
        context.on_focus(&focus, window, |_, _, context| {
            context.emit(InputEvent::Focus);
            context.notify();
        })
        .detach();
        context.on_blur(&focus, window, |this: &mut Self, _, context| {
            this.dragging = false;
            this.marked = None;
            context.emit(InputEvent::Blur);
            context.notify();
        })
        .detach();
        Self {
            focus,
            edit: Edit::default(),
            history: Vec::new(),
            redo: Vec::new(),
            lines: Vec::new(),
            scroll: Point::default(),
            placeholder: SharedString::default(),
            marked: None,
            multiline: false,
            dragging: false,
            readonly: false,
            validate: |_| true,
        }
    }
    pub(crate) fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub(crate) fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }
    pub(crate) fn validate(mut self, accept: fn(&str) -> bool) -> Self {
        self.validate = accept;
        self
    }
    pub(crate) fn value(&self) -> SharedString {
        self.edit.text.clone()
    }
    pub(crate) fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let text = value.into();
        if text == self.edit.text {
            return;
        }
        self.edit = Edit {
            cursor: text.len(),
            anchor: text.len(),
            text,
        };
        self.history.clear();
        self.redo.clear();
        self.marked = None;
        self.lines.clear();
        window.notify_text_input_changed(&self.focus);
        context.notify();
    }
    pub(crate) fn focus(&self, window: &mut Window, context: &mut Context<Self>) {
        window.focus(&self.focus, context);
    }
    pub(crate) fn select_all(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.edit.anchor = 0;
        self.move_to(self.edit.text.len(), true, window, context);
    }
    fn move_to(&mut self, at: usize, extend: bool, window: &mut Window, context: &mut Context<Self>) {
        if !extend {
            self.edit.anchor = at;
        }
        self.edit.cursor = at;
        window.notify_text_selection_changed(&self.focus);
        context.notify();
    }
    fn changed(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.lines.clear();
        window.notify_text_input_changed(&self.focus);
        context.emit(InputEvent::Change);
        context.notify();
    }
    fn restore(&mut self, forward: bool, window: &mut Window, context: &mut Context<Self>) {
        let (from, to) = if forward {
            (&mut self.redo, &mut self.history)
        } else {
            (&mut self.history, &mut self.redo)
        };
        if !self.readonly
            && let Some(edit) = from.pop()
        {
            to.push(std::mem::replace(&mut self.edit, edit));
            self.marked = None;
            self.changed(window, context);
        }
    }
    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, context: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        let command = modifiers.control || modifiers.platform;
        let selection = self.edit.selection();
        let left = matches!(key, "left" | "backspace");
        match key {
            "a" if command => self.select_all(window, context),
            "c" | "x" if command => {
                if !selection.is_empty() {
                    context.write_to_clipboard(ClipboardItem::new_string(
                        self.edit.text[selection].to_owned(),
                    ));
                    if key == "x" {
                        self.replace_text_in_range(None, "", window, context);
                    }
                }
            }
            "v" if command => {
                if let Some(item) = context.read_from_clipboard() {
                    self.paste(item, window, context);
                }
            }
            "z" | "y" if command => self.restore(key == "y" || modifiers.shift, window, context),
            "left" | "right" => {
                let to = if modifiers.shift || selection.is_empty() {
                    self.edit.adjacent(left)
                } else if left {
                    selection.start
                } else {
                    selection.end
                };
                self.move_to(to, modifiers.shift, window, context);
            }
            "home" | "end" => {
                let range = if command {
                    0..self.edit.text.len()
                } else {
                    self.edit.line()
                };
                self.move_to(
                    if key == "home" {
                        range.start
                    } else {
                        range.end
                    },
                    modifiers.shift,
                    window,
                    context,
                );
            }
            "backspace" | "delete" if !self.readonly => {
                if selection.is_empty() {
                    self.edit.anchor = self.edit.adjacent(left);
                }
                self.replace_text_in_range(None, "", window, context);
            }
            "enter" if self.multiline => self.replace_text_in_range(None, "\n", window, context),
            "enter" => {
                context.emit(InputEvent::PressEnter);
                return;
            }
            "up" | "down" if self.multiline => {
                if let Some(mut position) = self.position(self.edit.cursor) {
                    position.y += if key == "up" {
                        -control::height()
                    } else {
                        control::height()
                    };
                    self.move_to(self.index(position), modifiers.shift, window, context);
                }
            }
            _ => return,
        }
        context.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::Edit;

    #[test]
    fn movement_keeps_combining_marks_with_their_base() {
        let mut edit = Edit {
            text: "aか\u{3099}\n曲".into(),
            cursor: 1,
            anchor: 0,
        };
        edit.cursor = edit.adjacent(false);
        assert_eq!(edit.line(), 0..7);
        assert_eq!(edit.adjacent(true), 1);
        assert_eq!(edit.selection(), 0..7);
    }
}
