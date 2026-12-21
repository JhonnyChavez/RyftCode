//! Explicit local memory management from Settings.

use super::*;
use gpui::prelude::FluentBuilder;
use ryftcode_storage::{
    MemoryDraft, MemoryKind, MemoryOrigin, MemoryRecord, MemoryScope, StorageError,
};

pub(super) struct MemoryPanel {
    scope: MemoryScope,
    records: Vec<MemoryRecord>,
    search: String,
    editing: bool,
    picking_module: bool,
    target: Option<MemoryRecord>,
    kind: MemoryKind,
    request: Option<RequestKind>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RequestKind {
    Read,
    Write,
}

impl MemoryPanel {
    fn awaiting_write(&self) -> bool {
        self.request == Some(RequestKind::Write)
    }
}

impl Default for MemoryPanel {
    fn default() -> Self {
        Self {
            scope: MemoryScope::Personal,
            records: Vec::new(),
            search: String::new(),
            editing: false,
            picking_module: false,
            target: None,
            kind: MemoryKind::Preference,
            request: None,
        }
    }
}

enum Change {
    Save(MemoryDraft, Option<(PersistentId, u64)>),
    Toggle(PersistentId, u64, bool),
    Delete(PersistentId, u64),
}

impl Workspace {
    pub(super) fn memory_write_pending(&self) -> bool {
        self.memory_panel.awaiting_write()
    }

    pub(super) fn memory_is_open(&self) -> bool {
        self.form
            .as_ref()
            .is_some_and(|form| form.action == FormAction::Memory)
    }

    pub(in crate::native) fn memory_is_busy(&self) -> bool {
        self.memory_is_open() && self.memory_panel.request.is_some()
    }

    pub(in crate::native) fn memory_has_second_field(&self) -> bool {
        self.memory_panel.editing
            || self.memory_panel.picking_module
            || matches!(self.memory_panel.scope, MemoryScope::Module { .. })
    }

    pub(super) fn open_memory(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.storage.is_none() || self.memory_panel.request.is_some() {
            self.issue =
                Some("Memory storage is unavailable or a request is still finishing.".into());
            cx.notify();
            return;
        }
        self.memory_panel = MemoryPanel::default();
        self.open_form(FormAction::Memory, window, cx);
        self.refresh_memory(cx);
    }

    pub(super) fn close_memory(&mut self) {
        self.memory_panel = MemoryPanel {
            request: self.memory_panel.request,
            ..Default::default()
        };
    }

    fn memory_field_values(&mut self, editing: bool, target: Option<MemoryRecord>) {
        let Some(form) = &mut self.form else { return };
        self.issue = None;
        self.memory_panel.editing = editing;
        self.memory_panel.kind = target
            .as_ref()
            .map_or(MemoryKind::Preference, |record| record.kind);
        let mut next = SessionForm::new(FormAction::Memory, String::new(), None);
        if editing {
            if let Some(record) = &target {
                next.fields[0] = record.key.clone();
                next.fields[1] = record.text.clone();
            }
        } else {
            next.fields[0] = self.memory_panel.search.clone();
            if let MemoryScope::Module { module_key, .. } = &self.memory_panel.scope {
                next.fields[1] = module_key.clone();
            }
        }
        *form = next;
        self.memory_panel.target = target;
    }

    fn change_memory_scope(&mut self, scope: MemoryScope, cx: &mut Context<Self>) {
        if self.memory_panel.request.is_some() {
            return;
        }
        self.memory_panel.scope = scope;
        self.memory_panel.picking_module = false;
        self.memory_panel.records.clear();
        self.memory_panel.search.clear();
        self.memory_field_values(false, None);
        self.refresh_memory(cx);
    }

    pub(super) fn submit_memory(&mut self, cx: &mut Context<Self>) {
        if self.memory_panel.request.is_some() || self.closing.get() {
            return;
        }
        let Some(form) = &self.form else { return };
        if !form.marked.is_empty() {
            return;
        }
        if self.memory_panel.picking_module || (!self.memory_panel.editing && form.active == 1) {
            self.open_memory_module(cx);
            return;
        }
        if self.memory_panel.editing {
            let target = self.memory_panel.target.as_ref();
            let draft = MemoryDraft {
                scope: self.memory_panel.scope.clone(),
                key: form.fields[0].clone(),
                text: form.fields[1].clone(),
                kind: self.memory_panel.kind,
                origin: target.map_or(MemoryOrigin::User, |record| record.origin),
            };
            self.write_memory(
                Change::Save(draft, target.map(|record| (record.id, record.revision))),
                cx,
            );
        } else {
            self.memory_panel.search = form.fields[0].clone();
            self.refresh_memory(cx);
        }
    }

    fn open_memory_module(&mut self, cx: &mut Context<Self>) {
        let (Some(project), Some(form)) = (self.projects.selected(), &self.form) else {
            return;
        };
        let module_key = form.fields[1].trim().to_owned();
        if module_key.is_empty() {
            self.issue = Some("Enter a module path.".into());
            cx.notify();
            return;
        }
        self.change_memory_scope(
            MemoryScope::Module {
                project_id: project.id,
                module_key,
            },
            cx,
        );
    }

    fn refresh_memory(&mut self, cx: &mut Context<Self>) {
        let Some(storage) = self.storage.as_ref() else {
            return;
        };
        if self.memory_panel.request.is_some() || self.closing.get() {
            return;
        }
        let (repo, scope, search) = (
            storage.memory(),
            self.memory_panel.scope.clone(),
            self.memory_panel.search.clone(),
        );
        self.memory_panel.request = Some(RequestKind::Read);
        cx.spawn(async move |workspace, cx| {
            let result = repo.list(scope, search).await;
            let _ = workspace.update(cx, |view, cx| {
                view.memory_panel.request = None;
                if view.memory_is_open() {
                    match result {
                        Ok(records) => {
                            view.memory_panel.records = records;
                            view.issue = None;
                        }
                        Err(error) => {
                            view.memory_panel.records.clear();
                            view.issue = Some(memory_error(&error).into());
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn write_memory(&mut self, change: Change, cx: &mut Context<Self>) {
        let Some(storage) = self.storage.as_ref() else {
            return;
        };
        if self.memory_panel.request.is_some() || self.closing.get() {
            return;
        }
        let (repo, scope) = (storage.memory(), self.memory_panel.scope.clone());
        self.memory_panel.request = Some(RequestKind::Write);
        cx.spawn(async move |workspace, cx| {
            let result = match change {
                Change::Save(draft, None) => repo.create(draft).await.map(|_| ()),
                Change::Save(draft, Some((id, revision))) => {
                    repo.update(scope, id, revision, draft).await.map(|_| ())
                }
                Change::Toggle(id, revision, active) => repo
                    .set_active(scope, id, revision, active)
                    .await
                    .map(|_| ()),
                Change::Delete(id, revision) => repo.delete(scope, id, revision).await,
            };
            let _ = workspace.update(cx, |view, cx| {
                view.memory_panel.request = None;
                if view.memory_is_open() {
                    match result {
                        Ok(()) => {
                            view.memory_field_values(false, None);
                            view.refresh_memory(cx);
                        }
                        Err(error) => view.issue = Some(memory_error(&error).into()),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn confirm_memory_delete(
        &mut self,
        record: &MemoryRecord,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            PromptLevel::Warning,
            "Delete this memory?",
            Some("This removes the local record. Existing backups may still contain a copy."),
            &["Delete memory", "Cancel"],
            cx,
        );
        let (id, revision, scope) = (record.id, record.revision, record.scope.clone());
        cx.spawn(async move |workspace, cx| {
            if answer.await == Ok(0) {
                let _ = workspace.update(cx, |view, cx| {
                    if view.memory_is_open() && view.memory_panel.scope == scope {
                        view.write_memory(Change::Delete(id, revision), cx);
                    }
                });
            }
        })
        .detach();
    }

    pub(super) fn memory_page(&self, cx: &Context<Self>) -> AnyElement {
        let Some(form) = &self.form else {
            return div().into_any_element();
        };
        let panel = &self.memory_panel;
        let accepts_input = panel.request.is_none();
        let project = self.projects.selected().map(|project| project.id);
        let editing = panel.editing;
        let focus = self.form_focus.clone();
        let entity = cx.entity();
        let scope_label = if panel.picking_module {
            "Module".to_owned()
        } else {
            match &panel.scope {
                MemoryScope::Personal => "Personal".to_owned(),
                MemoryScope::Project(_) => "Project".to_owned(),
                MemoryScope::Module { module_key, .. } => format!("Module · {module_key}"),
            }
        };
        let mut card = div()
            .relative()
            .w_full()
            .max_w(px(940.))
            .p(px(28.))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child("Memory"),
            )
            .child(div().truncate().text_color(rgb(MUTED)).child(scope_label))
            .child(
                div()
                    .text_color(rgb(MUTED))
                    .child("Local notes stay in this workspace until you explicitly share them."),
            );
        for (index, label) in if editing {
            ["Key", "Text"]
        } else {
            ["Search", "Module path"]
        }
        .into_iter()
        .enumerate()
        .filter(|(index, _)| *index == 0 || self.memory_has_second_field())
        {
            let active = form.active == index;
            let mut value = form.fields[index].clone();
            if active && !form.marked.is_empty() {
                if form.select_all {
                    value.clear();
                }
                value.push_str(&form.marked);
            }
            card = card.child(
                div()
                    .child(
                        div()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child(label),
                    )
                    .child(
                        div()
                            .id(("memory-input", index))
                            .w_full()
                            .h(px(32.))
                            .px_2()
                            .flex()
                            .items_center()
                            .rounded_sm()
                            .border_1()
                            .border_color(rgb(if active { ACCENT } else { BORDER }))
                            .bg(rgb(SHELL_CONTROL))
                            .child(div().min_w_0().truncate().child(value))
                            .on_click(cx.listener(move |view, _, w, cx| {
                                if view.memory_panel.request.is_none()
                                    && let Some(form) = &mut view.form
                                {
                                    form.active = index;
                                    form.select_all = true;
                                    form.marked.clear();
                                }
                                view.form_focus.focus(w);
                                cx.notify();
                            })),
                    ),
            );
        }
        if let Some(request) = panel.request {
            card = card.child(div().text_color(rgb(MUTED)).child(match request {
                RequestKind::Read => "Loading memories…",
                RequestKind::Write => "Waiting for storage to confirm the change…",
            }));
        } else if editing {
            card = card
                .children((!form.fields[1].is_empty()).then(|| {
                    div()
                        .id("memory-preview")
                        .max_h(px(90.))
                        .overflow_y_scroll()
                        .p_2()
                        .bg(rgb(SURFACE))
                        .child(form.fields[1].clone())
                }))
                .child(
                    div().text_color(rgb(MUTED)).child(
                        "Store only explicit local notes. Exclude secrets and conversations.",
                    ),
                )
                .child(
                    div().flex().gap_1().flex_wrap().children(
                        [
                            (MemoryKind::Preference, "Preference"),
                            (MemoryKind::Decision, "Decision"),
                            (MemoryKind::Experience, "Experience"),
                            (MemoryKind::Workflow, "Workflow"),
                        ]
                        .into_iter()
                        .map(|(kind, label)| {
                            view::control(label, label)
                                .bg(rgb(if panel.kind == kind {
                                    SHELL_SELECTED
                                } else {
                                    SHELL_CONTROL
                                }))
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.memory_panel.kind = kind;
                                    cx.notify();
                                }))
                        }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            view::control("memory-save", "Save")
                                .on_click(cx.listener(|view, _, _, cx| view.submit_memory(cx))),
                        )
                        .child(view::control("memory-back", "Back").on_click(cx.listener(
                            |view, _, _, cx| {
                                view.memory_field_values(false, None);
                                cx.notify();
                            },
                        ))),
                );
        } else {
            card = card
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .flex_wrap()
                        .child(
                            view::control("memory-personal", "Personal").on_click(cx.listener(
                                |view, _, _, cx| {
                                    view.change_memory_scope(MemoryScope::Personal, cx)
                                },
                            )),
                        )
                        .when_some(project, |row, project| {
                            row.child(view::control("memory-project", "Project").on_click(
                                cx.listener(move |view, _, _, cx| {
                                    view.change_memory_scope(MemoryScope::Project(project), cx)
                                }),
                            ))
                            .child(
                                view::control("memory-module", "Module").on_click(cx.listener(
                                    |view, _, _, cx| {
                                        view.memory_panel.picking_module = true;
                                        view.memory_field_values(false, None);
                                        if let Some(form) = &mut view.form {
                                            form.active = 1;
                                        }
                                        cx.notify();
                                    },
                                )),
                            )
                            .children(
                                self.memory_has_second_field().then(|| {
                                    view::control("memory-use-module", "Open module").on_click(
                                        cx.listener(|view, _, _, cx| view.open_memory_module(cx)),
                                    )
                                }),
                            )
                        })
                        .children((!panel.picking_module).then(|| {
                            view::control("memory-filter", "Find")
                                .on_click(cx.listener(|view, _, _, cx| view.submit_memory(cx)))
                        }))
                        .children((!panel.picking_module).then(|| {
                            view::control("memory-new", "New memory").on_click(cx.listener(
                                |view, _, _, cx| {
                                    view.memory_field_values(true, None);
                                    cx.notify();
                                },
                            ))
                        })),
                )
                .children((!panel.picking_module).then(|| {
                    div()
                        .id("memory-results")
                        .flex()
                        .flex_col()
                        .gap_2()
                        .children(panel.records.is_empty().then(|| {
                            div()
                                .text_color(rgb(MUTED))
                                .child("No saved memories in this selection.")
                        }))
                        .children(
                            panel
                                .records
                                .iter()
                                .enumerate()
                                .map(|(index, record)| self.memory_row(index, record, cx)),
                        )
                }));
        }
        div()
            .id("memory-page")
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .overflow_y_scroll()
            .track_focus(&self.form_focus)
            .bg(rgb(BACKGROUND))
            .child(
                card.children(
                    self.issue
                        .clone()
                        .map(|issue| div().text_color(rgb(ERROR)).child(issue)),
                )
                .children((!panel.awaiting_write()).then(|| {
                    view::control("memory-close", "Done")
                        .on_click(cx.listener(|view, _, w, cx| view.close_form(w, cx)))
                }))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, app| {
                            if accepts_input && focus.is_focused(window) {
                                window.handle_input(
                                    &focus,
                                    ElementInputHandler::new(bounds, entity),
                                    app,
                                );
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                ),
            )
            .into_any_element()
    }

    fn memory_row(
        &self,
        index: usize,
        record: &MemoryRecord,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let (id, revision, active) = (record.id, record.revision, record.active);
        let for_edit = record.clone();
        let for_delete = record.clone();
        div()
            .flex()
            .flex_wrap()
            .min_w_0()
            .items_center()
            .gap_2()
            .p_2()
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(record.key.clone()))
                    .child(
                        div()
                            .truncate()
                            .text_color(rgb(MUTED))
                            .child(record.text.clone()),
                    )
                    .child(
                        div()
                            .text_size(AUXILIARY_SIZE)
                            .text_color(rgb(MUTED))
                            .child(format!("Manual · Revision {}", record.revision)),
                    ),
            )
            .child(
                div()
                    .text_size(AUXILIARY_SIZE)
                    .text_color(rgb(MUTED))
                    .child(if active { "Active" } else { "Disabled" }),
            )
            .child(
                view::control(("memory-edit", index), "Edit").on_click(cx.listener(
                    move |view, _, w, cx| {
                        view.memory_field_values(true, Some(for_edit.clone()));
                        view.form_focus.focus(w);
                        cx.notify();
                    },
                )),
            )
            .child(
                view::control(
                    ("memory-toggle", index),
                    if active { "Disable" } else { "Enable" },
                )
                .on_click(cx.listener(move |view, _, _, cx| {
                    view.write_memory(Change::Toggle(id, revision, !active), cx)
                })),
            )
            .child(view::control(("memory-delete", index), "Delete").on_click(
                cx.listener(move |view, _, w, cx| view.confirm_memory_delete(&for_delete, w, cx)),
            ))
    }
}

fn memory_error(error: &StorageError) -> &'static str {
    match error {
        StorageError::StaleMemory => {
            "Memory changed elsewhere. Return to the list and refresh before editing again."
        }
        StorageError::DuplicateMemory => "An active memory already uses that key in this scope.",
        StorageError::SensitiveMemory => "The text contains a detected credential or secret.",
        StorageError::InvalidPersistentState(_) => "Check the scope, key and text limits.",
        StorageError::QueueFull => "Storage is busy. Try again when the pending request finishes.",
        _ => "The local memory operation failed.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pending_memory_writes_require_acknowledgement_before_closing() {
        let panel = |request| MemoryPanel {
            request,
            ..Default::default()
        };
        assert!(!panel(None).awaiting_write());
        assert!(!panel(Some(RequestKind::Read)).awaiting_write());
        assert!(panel(Some(RequestKind::Write)).awaiting_write());
    }
}
