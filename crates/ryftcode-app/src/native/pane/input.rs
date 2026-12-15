use std::ops::Range;

use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, KeyDownEvent, Pixels, Point, PromptLevel,
    UTF16Selection, Window, point, size,
};
use ryftcode_terminal::{Command, SearchDirection};

use super::Pane;

fn commit_composition(marked: &mut String, text: &str) -> Option<Command> {
    marked.clear();
    // Windows may send an empty replacement to cancel the composition.
    (!text.is_empty()).then(|| Command::Input(text.as_bytes().to_vec()))
}

impl Pane {
    pub(super) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        let modifiers = key.modifiers;
        let focused = self.focus.is_focused(window);
        if let Some(session) = &self.session {
            let stage = if modifiers.control && !modifiers.alt && !modifiers.shift && key.key == "c"
            {
                "gpui-ctrl-c"
            } else {
                "gpui-key-down"
            };
            session.trace_input(stage, focused, self.search.is_some(), 0);
        }
        if !focused || modifiers.platform {
            return;
        }
        if modifiers.control && modifiers.shift && !modifiers.alt && key.key == "f" {
            self.begin_search(cx);
            cx.stop_propagation();
            return;
        }
        if self.search.is_some() {
            match key.key.as_str() {
                "escape" => self.close_search(cx),
                "enter" => self.search_next(
                    if modifiers.shift {
                        SearchDirection::Previous
                    } else {
                        SearchDirection::Next
                    },
                    cx,
                ),
                "backspace" => self.remove_search_character(cx),
                _ => return, // Text and IME composition arrive through EntityInputHandler.
            }
            cx.stop_propagation();
            return;
        }
        if modifiers.control && modifiers.shift && !modifiers.alt {
            match key.key.as_str() {
                "c" => {
                    self.clipboard_action(false, window, cx);
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    self.clipboard_action(true, window, cx);
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }
        if modifiers.control
            && !modifiers.alt
            && let [byte @ b'a'..=b'z'] = key.key.as_bytes()
        {
            self.send(Command::Input(vec![*byte - b'a' + 1]), cx);
            cx.stop_propagation();
            return;
        }
        let sequence = match key.key.as_str() {
            "enter" => "\r",
            "backspace" => "\x7f",
            "tab" if modifiers.shift => "\x1b[Z",
            "tab" => "\t",
            "escape" => "\x1b",
            "up" if self.screen.modes.application_cursor => "\x1bOA",
            "down" if self.screen.modes.application_cursor => "\x1bOB",
            "right" if self.screen.modes.application_cursor => "\x1bOC",
            "left" if self.screen.modes.application_cursor => "\x1bOD",
            "up" => "\x1b[A",
            "down" => "\x1b[B",
            "right" => "\x1b[C",
            "left" => "\x1b[D",
            "home" => "\x1b[H",
            "end" => "\x1b[F",
            "insert" => "\x1b[2~",
            "delete" => "\x1b[3~",
            "pageup" => "\x1b[5~",
            "pagedown" => "\x1b[6~",
            "f1" => "\x1bOP",
            "f2" => "\x1bOQ",
            "f3" => "\x1bOR",
            "f4" => "\x1bOS",
            "f5" => "\x1b[15~",
            "f6" => "\x1b[17~",
            "f7" => "\x1b[18~",
            "f8" => "\x1b[19~",
            "f9" => "\x1b[20~",
            "f10" => "\x1b[21~",
            "f11" => "\x1b[23~",
            "f12" => "\x1b[24~",
            _ => return, // WM_CHAR and the IME handler receive text.
        };
        self.send(Command::Input(sequence.as_bytes().to_vec()), cx);
        cx.stop_propagation();
    }

    pub(in crate::native) fn clipboard_available(&self) -> bool {
        !self.recovered && self.search.is_none() && self.session.is_some()
    }

    pub(in crate::native) fn clipboard_action(
        &mut self,
        paste: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.clipboard_available() {
            return;
        }
        if paste {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                self.paste(text, window, cx);
            }
        } else if let Some(text) = self
            .session
            .as_ref()
            .and_then(|session| session.selection())
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn paste(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if !text.contains(['\n', '\r']) {
            self.send(Command::Paste(text), cx);
            return;
        }
        let choice = window.prompt(
            PromptLevel::Warning,
            "Paste multiple lines?",
            Some("The shell may execute pasted commands."),
            &["Paste", "Cancel"],
            cx,
        );
        let pane = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if choice.await == Ok(0) {
                    let _ = cx.update(|window, app| {
                        let _ = pane.update(app, |pane, cx| {
                            if pane.focus.is_focused(window) {
                                pane.send(Command::Paste(text), cx);
                            }
                        });
                    });
                }
            })
            .detach();
    }
}

impl EntityInputHandler for Pane {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let displayed = self
            .search
            .as_ref()
            .map_or(&self.marked, |search| &search.query);
        let marked: Vec<u16> = displayed.encode_utf16().collect();
        let text = String::from_utf16(marked.get(range.clone())?).ok()?;
        *adjusted = Some(range);
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let end = self.search.as_ref().map_or_else(
            || self.marked.encode_utf16().count(),
            |search| search.query.encode_utf16().count(),
        );
        Some(UTF16Selection {
            range: end..end,
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        (!self.marked.is_empty()).then(|| 0..self.marked.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked.clear();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focused = self.focus.is_focused(window);
        if let Some(session) = &self.session {
            session.trace_input(
                "gpui-text-commit",
                focused,
                self.search.is_some(),
                text.len(),
            );
        }
        if !focused {
            self.marked.clear();
            return;
        }
        if self.search.is_some() {
            self.append_search_text(text, cx);
            return;
        }
        if let Some(command) = commit_composition(&mut self.marked, text) {
            self.send(command, cx);
        }
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked.clear();
        if !self.focus.is_focused(window) {
            return;
        }
        self.marked
            .extend(text.chars().filter(|ch| !ch.is_control()).take(256));
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let cursor = self.screen.cursor?;
        let offset = point(
            self.cell_width * cursor.column as f32,
            self.cell_height * cursor.row as f32,
        );
        Some(Bounds::new(
            bounds.origin + offset,
            size(self.cell_width, self.cell_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ime_commit_sends_only_committed_utf8_and_cancellation_sends_nothing() {
        let mut marked = String::from("にほんご");
        let Some(Command::Input(bytes)) = commit_composition(&mut marked, "日本語😀") else {
            panic!("commit must produce terminal input");
        };
        assert_eq!(bytes, "日本語😀".as_bytes());
        assert!(marked.is_empty());
        marked.push_str("未確定");
        assert!(commit_composition(&mut marked, "").is_none());
        assert!(marked.is_empty());
    }
}
