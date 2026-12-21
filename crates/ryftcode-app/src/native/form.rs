use std::{ops::Range, path::PathBuf};

use gpui::{
    Bounds, ClipboardItem, Context, EntityInputHandler, KeyDownEvent, Pixels, Point,
    UTF16Selection, Window,
};
use ryftcode_core::{Axis, SessionId};
use ryftcode_storage::{PersistentId, ProjectId};

use super::Workspace;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FormAction {
    Create(Option<Axis>),
    SessionName,
    ConversationDraft,
    AgentPrompt(ryftcode_core::agent::ConversationId),
    Rename(SessionId),
    RenameProject(ProjectId),
    SearchProjects,
    SearchSessions,
    SearchSettings,
    SearchArchive,
    ReviewFind(ryftcode_core::DocumentId),
    SidebarSettings,
    TerminalSettings,
    CreateProfile(usize),
    RenameProfile(PersistentId),
    Memory,
    CommandPalette,
}

pub(super) struct SessionForm {
    pub action: FormAction,
    pub fields: [String; 3],
    pub active: usize,
    pub select_all: bool,
    pub marked: String,
    pub choice: usize,
}

impl SessionForm {
    pub fn new(action: FormAction, title: String, cwd: Option<PathBuf>) -> Self {
        Self {
            action,
            fields: [
                title,
                cwd.map_or_else(String::new, |path| path.to_string_lossy().into_owned()),
                String::new(),
            ],
            active: 0,
            select_all: true,
            marked: String::new(),
            choice: 0,
        }
    }

    pub fn field_count(&self) -> usize {
        match self.action {
            FormAction::Create(_) | FormAction::TerminalSettings => 3,
            FormAction::Memory => 2,
            _ => 1,
        }
    }

    pub(super) fn insert(&mut self, text: &str) {
        self.choice = 0;
        let field = &mut self.fields[self.active];
        if self.select_all {
            field.clear();
            self.select_all = false;
        }
        let limit: usize = match self.action {
            FormAction::SessionName => 80,
            FormAction::Memory if self.active == 1 => 4096,
            _ => 2048,
        };
        let remaining = limit.saturating_sub(field.chars().count());
        let multiline = matches!(
            self.action,
            FormAction::AgentPrompt(_) | FormAction::ConversationDraft
        );
        field.extend(
            text.chars()
                .filter(|ch| !ch.is_control() || (multiline && *ch == '\n'))
                .take(remaining),
        );
    }
}

pub(super) static EMPTY_HOME_DRAFT: SessionForm = SessionForm {
    action: FormAction::ConversationDraft,
    fields: [const { String::new() }; 3],
    active: 0,
    select_all: true,
    marked: String::new(),
    choice: 0,
};

impl Workspace {
    pub(super) fn append_home_prompt_line(&mut self, cx: &mut Context<Self>) {
        let form = self.home_editor_mut();
        if form.marked.is_empty() {
            form.insert("\n");
            cx.notify();
        }
    }

    fn focused_editor(&self, window: &Window) -> &SessionForm {
        self.form.as_ref().unwrap_or_else(|| {
            if self.hub_search_is_focused(window) {
                &self.hub_search_editor
            } else {
                self.home_editor()
            }
        })
    }

    fn focused_editor_mut(&mut self, window: &Window) -> &mut SessionForm {
        let hub = self.hub_search_is_focused(window);
        match self.form {
            Some(ref mut form) => form,
            None if hub => &mut self.hub_search_editor,
            None => self.home_editor_mut(),
        }
    }

    pub(super) fn edit_hub_search(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let handled = Self::edit_field(&mut self.hub_search_editor, event, cx);
        if handled {
            cx.stop_propagation();
        }
        handled
    }

    pub(super) fn edit_session_name(
        &mut self,
        event: &KeyDownEvent,
        cx: &mut Context<Self>,
    ) -> bool {
        let handled = Self::edit_field(self.home_editor_mut(), event, cx);
        if handled {
            cx.stop_propagation();
        }
        handled
    }

    fn edit_field(form: &mut SessionForm, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let key = &event.keystroke;
        match key.key.as_str() {
            "backspace" | "delete" if form.marked.is_empty() => {
                form.choice = 0;
                if form.select_all {
                    form.fields[form.active].clear();
                    form.select_all = false;
                } else {
                    form.fields[form.active].pop();
                }
                cx.notify();
            }
            "a" if key.modifiers.control => {
                form.select_all = true;
                cx.notify();
            }
            "v" if key.modifiers.control => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    form.insert(&text);
                    cx.notify();
                }
            }
            "c" if key.modifiers.control && form.select_all => {
                cx.write_to_clipboard(ClipboardItem::new_string(form.fields[form.active].clone()));
            }
            _ => return false,
        }
        true
    }

    pub(super) fn form_key(
        &mut self,
        event: &KeyDownEvent,
        win: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.memory_is_busy() && event.keystroke.key != "escape" {
            cx.stop_propagation();
            return;
        }
        let memory_has_second_field = self.memory_has_second_field();
        let Some(form) = &mut self.form else { return };
        let key = &event.keystroke;
        match key.key.as_str() {
            "escape" => self.close_form(win, cx),
            "enter"
                if key.modifiers.shift
                    && matches!(form.action, FormAction::AgentPrompt(_))
                    && form.marked.is_empty() =>
            {
                form.insert("\n");
                cx.notify();
            }
            "enter" if form.marked.is_empty() => self.submit_form(win, cx),
            "tab" => {
                let count = if form.action == FormAction::Memory && !memory_has_second_field {
                    1
                } else {
                    form.field_count()
                };
                let change = if key.modifiers.shift { count - 1 } else { 1 };
                form.active = (form.active + change) % count;
                form.select_all = true;
                form.marked.clear();
                cx.notify();
            }
            "up" | "down" if form.action == FormAction::CommandPalette => {
                let count = super::workspace::palette_matches(&form.fields[0]).count();
                if count > 0 {
                    let step = if key.key == "up" { count - 1 } else { 1 };
                    form.choice = (form.choice + step) % count;
                }
                cx.notify();
            }
            _ if Self::edit_field(form, event, cx) => {}
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl EntityInputHandler for Workspace {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let form = self.focused_editor(window);
        let utf16: Vec<_> = form.fields[form.active].encode_utf16().collect();
        let text = String::from_utf16(utf16.get(range.clone())?).ok()?;
        *adjusted = Some(range);
        Some(text)
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let form = self.focused_editor(window);
        let len = form.fields[form.active].encode_utf16().count();
        let start = if form.select_all { 0 } else { len };
        Some(UTF16Selection {
            range: start..len,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        window: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let form = self.focused_editor(window);
        let begin = if form.select_all {
            0
        } else {
            form.fields[form.active].encode_utf16().count()
        };
        (!form.marked.is_empty()).then(|| begin..begin + form.marked.encode_utf16().count())
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.focused_editor_mut(window);
        form.marked.clear();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let form = self.focused_editor_mut(window);
        form.marked.clear();
        if !text.is_empty() {
            form.insert(text);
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
        let form = self.focused_editor_mut(window);
        form.marked = text.chars().take(256).collect();
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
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
    fn inline_name_is_bounded_and_keeps_unicode_when_replacing_a_selection() {
        let mut draft = SessionForm::new(FormAction::SessionName, "Old".into(), None);
        draft.insert("Árbol\n東京");
        assert_eq!(draft.fields[0], "Árbol東京");
        draft.insert(&"🦀".repeat(100));
        assert_eq!(draft.fields[0].chars().count(), 80);
        assert!(draft.fields[1].is_empty() && draft.fields[2].is_empty());
    }

    #[test]
    fn local_conversation_draft_retains_newlines_without_accepting_control_codes() {
        let mut draft = SessionForm::new(FormAction::ConversationDraft, String::new(), None);
        draft.insert("Primera línea\n第二行\u{001b}");
        assert_eq!(draft.fields[0], "Primera línea\n第二行");
        assert_eq!(draft.field_count(), 1);
        assert!(draft.marked.is_empty());
    }
}
