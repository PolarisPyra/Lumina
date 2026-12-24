//! GPUI native input services use UTF-16 offsets, including relative IME selections.

// Rust guideline compliant 2026-12-18

use super::{Edit, InputState, control::height};
use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window, point, px};
use std::ops::Range;
/// Steps Ctrl+Z can go back in one field; the oldest is dropped for a new one.
const MAX_UNDO_STEPS: usize = 100;

fn bytes(text: &str, range: Range<usize>) -> Range<usize> {
    let offset = |n| {
        let mut units = 0;
        for (i, c) in text.char_indices() {
            units += c.len_utf16();
            if units > n {
                return i;
            }
        }
        text.len()
    };
    offset(range.start)..offset(range.end.max(range.start))
}

impl InputState {
    fn units(&self, range: Range<usize>) -> Range<usize> {
        let at = |i| self.edit.text[..i].encode_utf16().count();
        at(range.start)..at(range.end)
    }
    fn replace(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        marked: bool,
        selection: Option<Range<usize>>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        if self.readonly {
            return;
        }
        let range = range
            .map(|r| bytes(&self.edit.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.edit.selection());
        let input = text.replace("\r\n", "\n").replace('\r', "\n");
        let input = if self.multiline {
            input
        } else {
            input.replace('\n', " ")
        };
        let start = range.start;
        let end = start + input.len();
        let mut next = self.edit.text.to_string();
        next.replace_range(range, &input);
        if !(self.validate)(&next) {
            return;
        }
        if self.marked.is_none() {
            if self.history.len() == MAX_UNDO_STEPS {
                self.history.remove(0);
            }
            self.history.push(self.edit.clone());
            self.redo.clear();
        }
        self.marked = (marked && !input.is_empty()).then_some(start..end);
        let selection = selection.map_or(end..end, |s| {
            let local = bytes(&input, s);
            start + local.start..start + local.end
        });
        self.edit = Edit {
            text: next.into(),
            anchor: selection.start,
            cursor: selection.end,
        };
        self.changed(window, context);
    }
}

impl EntityInputHandler for InputState {
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.readonly
    }
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = bytes(&self.edit.text, range);
        *actual = Some(self.units(r.clone()));
        Some(self.edit.text[r].to_owned())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.units(self.edit.selection()),
            reversed: self.edit.cursor < self.edit.anchor,
        })
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        let range = bytes(&self.edit.text, range);
        self.edit.anchor = range.start;
        self.move_to(range.end, true, window, context);
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.edit.text.encode_utf16().count())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|r| self.units(r))
    }
    fn unmark_text(&mut self, window: &mut Window, context: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        context.notify();
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.replace(range, text, false, None, window, context);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        context: &mut Context<Self>,
    ) {
        self.replace(range, text, true, selected, window, context);
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = bytes(&self.edit.text, range);
        let a = self.position(range.start)?;
        let b = self.position(range.end)?;
        Some(Bounds::from_corners(
            a,
            point(b.x.max(a.x + px(1.)), b.y + height()),
        ))
    }
    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.edit.text[..self.index(position)].encode_utf16().count())
    }
}

#[cfg(test)]
mod tests {
    use super::bytes;
    #[test]
    fn ranges_clamp_to_scalar_boundaries() {
        let text = "曲𠮷野";
        assert_eq!(bytes(text, 1..3), 3..7);
        assert_eq!(bytes(text, 2..20), 3..10);
    }
}
