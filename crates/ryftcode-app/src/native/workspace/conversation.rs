use super::*;
use ryftcode::agent::{OpenCode, OpenCodeStdio};
use ryftcode_core::{
    PaneContent,
    agent::{
        AgentAdapter, AgentEvent, AgentRequest, AgentSessionId, ConversationId, PermissionDecision,
        PermissionId, PermissionRequest, SessionState, ToolCallId, ToolState, TurnId, TurnState,
    },
};

use std::{path::PathBuf, thread};

const MAX_MESSAGES: usize = 128;
const MAX_REPLY_BYTES: usize = 64 * 1024;
const MAX_CONVERSATIONS: usize = 8;

#[derive(Default)]
pub(super) struct Conversation {
    pub(super) metadata: Option<ryftcode_storage::ConversationMetadata>,
    pub(super) initial_draft: Option<String>,
    requests: Option<async_channel::Sender<AgentRequest>>,
    messages: Vec<(bool, String)>,
    list: Option<gpui::ListState>,
    ready: bool,
    model: Option<String>,
    context_visible: bool,
    mode: Option<String>,
    active: Option<TurnId>,
    next_turn: u64,
    permissions: BTreeMap<PermissionId, PermissionRequest>,
    tools: BTreeMap<ToolCallId, (String, ToolState)>,
    feedback: Option<&'static str>,
}

impl Conversation {
    pub(super) fn restored(metadata: Option<ryftcode_storage::ConversationMetadata>) -> Self {
        Self {
            metadata,
            ..Self::default()
        }
    }
    fn event(&mut self, event: AgentEvent) {
        match event {
            AgentEvent::Session { state, .. } => {
                self.ready = state == SessionState::Ready;
                if state == SessionState::Closed {
                    self.feedback = Some("OpenCode declined session creation.");
                    self.requests.take();
                }
            }
            AgentEvent::Presentation { model, mode } => {
                self.model = model;
                self.mode = mode;
            }
            AgentEvent::TextDelta { turn, text, .. } if self.active == Some(turn) => {
                if let Some((false, reply)) = self.messages.last_mut() {
                    let room = MAX_REPLY_BYTES.saturating_sub(reply.len());
                    let mut end = text.len().min(room);
                    while !text.is_char_boundary(end) {
                        end -= 1;
                    }
                    reply.push_str(&text[..end]);
                    if let Some(list) = &self.list {
                        let end = self.messages.len();
                        list.splice(end - 1..end, 1);
                    }
                    if end != text.len() {
                        self.feedback = Some("Response display limit reached.");
                    }
                }
            }
            AgentEvent::Turn { id, state, .. } if self.active == Some(id) => match state {
                TurnState::Completed | TurnState::Cancelled | TurnState::Failed => {
                    self.active = None;
                    self.permissions.clear();
                    if state == TurnState::Cancelled {
                        self.feedback = Some("Turn cancelled.");
                    }
                    if state == TurnState::Failed {
                        self.feedback = Some("The provider could not complete this turn.");
                    }
                }
                TurnState::Cancelling => self.feedback = Some("Cancelling…"),
                _ => {}
            },
            AgentEvent::PermissionRequested(request) => {
                self.permissions.insert(request.id, request);
            }
            AgentEvent::PermissionResolved { id, .. } => {
                self.permissions.remove(&id);
            }
            AgentEvent::Tool {
                id, title, state, ..
            } => {
                let tool = self
                    .tools
                    .entry(id)
                    .or_insert_with(|| (String::new(), state));
                if !title.is_empty() {
                    tool.0 = title
                        .chars()
                        .filter(|ch| !ch.is_control())
                        .take(160)
                        .collect();
                }
                tool.1 = state;
            }
            _ => {}
        }
    }
}

impl Workspace {
    pub(super) fn conversation_program(&self) -> Option<&std::path::Path> {
        self.providers
            .iter()
            .flatten()
            .find(|provider| provider.name == "OpenCode" && !provider.invalid)
            .and_then(|provider| provider.executable.as_deref())
            .filter(|program| {
                program
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
            })
    }

    pub(super) fn offer_conversation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.projects.selected() else {
            self.issue = Some("Choose a project before starting a conversation.".into());
            cx.notify();
            return;
        };
        let Some(program) = self
            .conversation_program()
            .map(std::path::Path::to_path_buf)
        else {
            self.issue = Some("A discovered OpenCode executable is required.".into());
            cx.notify();
            return;
        };
        let directory = project.display_path.clone();
        let project_id = project.id;
        let initial_draft = self
            .home_conversation
            .then(|| self.home_editor().fields[0].clone())
            .filter(|draft| !draft.trim().is_empty());
        let details = format!(
            "Executable: {}\nProject: {}\nOpenCode runs with your account and can connect to your configured provider. Review the project and prompt before sending.",
            presentation_path(&program),
            presentation_path(&directory)
        );
        let confirm = window.prompt(
            PromptLevel::Warning,
            "Start OpenCode ACP?",
            Some(&details),
            &["Start", "Cancel"],
            cx,
        );
        let entity = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if confirm.await == Ok(0) {
                    let _ = cx.update(|window, app| {
                        let _ = entity.update(app, |view, cx| {
                            view.open_conversation(
                                program,
                                directory,
                                project_id,
                                initial_draft,
                                window,
                                cx,
                            )
                        });
                    });
                }
            })
            .detach();
    }

    fn open_conversation(
        &mut self,
        program: PathBuf,
        directory: PathBuf,
        project_id: ProjectId,
        initial_draft: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.closing.get() || self.storage_opening.is_some() {
            return;
        }
        let visible: BTreeSet<_> = self
            .layout
            .tabs()
            .iter()
            .flat_map(|tab| tab.panes())
            .filter_map(|pane| match pane.content {
                PaneContent::Conversation(id) => Some(id),
                _ => None,
            })
            .collect();
        self.conversations
            .retain(|id, item| item.requests.is_some() || visible.contains(id));
        if self
            .conversations
            .values()
            .filter(|conversation| conversation.requests.is_some())
            .count()
            >= MAX_CONVERSATIONS
            || !self.layout.can_attach(None)
        {
            self.issue = Some("Conversation or tab limit reached.".into());
            cx.notify();
            return;
        }
        let largest = self
            .layout
            .tabs()
            .iter()
            .flat_map(|tab| tab.panes())
            .filter_map(|pane| match pane.content {
                PaneContent::Conversation(id) => Some(id.0),
                _ => None,
            })
            .chain(self.conversations.keys().map(|id| id.0))
            .max()
            .unwrap_or(0);
        let Some(id) = largest.checked_add(1).map(ConversationId) else {
            self.issue = Some("Conversation identifier limit reached.".into());
            cx.notify();
            return;
        };
        let Some(pane) = self
            .layout
            .attach_content(PaneContent::Conversation(id), None)
        else {
            return;
        };
        let (requests, incoming) = async_channel::bounded(8);
        let (outgoing, events) = async_channel::bounded(128);
        let worker = thread::Builder::new()
            .name("ryftcode-acp".into())
            .spawn(move || {
                run(id, program, directory, incoming, &outgoing);
            });
        if worker.is_err() {
            self.layout.detach(pane.id);
            self.issue = Some("Could not start the conversation worker.".into());
            cx.notify();
            return;
        }
        self.conversations.insert(
            id,
            Conversation {
                initial_draft,
                metadata: Some(ryftcode_storage::ConversationMetadata {
                    project: Some(project_id),
                    provider: ryftcode_storage::ConversationProvider::OpenCode,
                    title: "OpenCode conversation".into(),
                    created_at: super::persistence::utc_seconds(),
                }),
                requests: Some(requests),
                next_turn: 1,
                list: Some(gpui::ListState::new(
                    0,
                    gpui::ListAlignment::Bottom,
                    px(500.),
                )),
                ..Conversation::default()
            },
        );
        self.home_selection.picker = None;
        self.show_home = false;
        self.issue = None;
        self.focus_active(window, cx);
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            while let Ok(event) = events.recv().await {
                if workspace
                    .update(cx, |view, cx| {
                        if let Some(conversation) = view.conversations.get_mut(&id) {
                            match event {
                                Ok(event) => conversation.event(event),
                                Err(message) => conversation.feedback = Some(message),
                            }
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = workspace.update(cx, |view, cx| {
                if let Some(conversation) = view.conversations.get_mut(&id) {
                    conversation.ready = false;
                    conversation.active = None;
                    conversation.permissions.clear();
                    conversation.requests = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn submit_conversation_prompt(
        &mut self,
        id: ConversationId,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(conversation) = self
            .conversations
            .get_mut(&id)
            .filter(|entry| entry.ready && entry.active.is_none())
        else {
            return;
        };
        let Some(requests) = &conversation.requests else {
            return;
        };
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        if text.starts_with('/') {
            self.issue = Some("Provider commands are unavailable in this composer.".into());
            cx.notify();
            return;
        }
        let turn = TurnId(conversation.next_turn);
        if requests
            .try_send(AgentRequest::Prompt {
                session: AgentSessionId(id.0),
                turn,
                text: text.to_owned(),
            })
            .is_err()
        {
            self.issue = Some("The conversation worker is busy or disconnected.".into());
            cx.notify();
            return;
        }
        conversation.next_turn += 1;
        conversation.active = Some(turn);
        conversation.feedback = None;
        conversation.tools.clear();
        if conversation.messages.len() >= MAX_MESSAGES {
            conversation.messages.drain(..2);
            if let Some(list) = &conversation.list {
                list.splice(0..2, 0);
            }
        }
        let end = conversation.messages.len();
        conversation.messages.push((true, text.to_owned()));
        conversation.messages.push((false, String::new()));
        if let Some(list) = &conversation.list {
            list.splice(end..end, 2);
        }
        self.close_form(window, cx);
    }

    pub(super) fn conversation_request(
        &mut self,
        id: ConversationId,
        action: AgentRequest,
        cx: &mut Context<Self>,
    ) {
        if let Some(conversation) = self.conversations.get_mut(&id)
            && conversation
                .requests
                .as_ref()
                .is_some_and(|requests| requests.try_send(action).is_err())
        {
            conversation.feedback = Some("The conversation worker is busy or disconnected.");
            cx.notify();
        }
    }

    pub(super) fn conversation_pane(&self, id: ConversationId, cx: &Context<Self>) -> AnyElement {
        let conversation = self.conversations.get(&id);
        let active = conversation.and_then(|conversation| conversation.active);
        let ready = conversation.is_some_and(|conversation| conversation.ready);
        let workspace = cx.entity();
        let terminal_font = self.terminal_font;
        let messages = conversation
            .and_then(|entry| entry.list.clone())
            .map(|state| {
                gpui::list(state, move |index, _, app| {
                    workspace
                        .read(app)
                        .conversations
                        .get(&id)
                        .and_then(|entry| entry.messages.get(index))
                        .map_or_else(
                            || div().into_any_element(),
                            |(user, text)| {
                                let copy = text.clone();
                                div()
                                    .id(("message-row", index))
                                    .my_2()
                                    .p_3()
                                    .rounded_md()
                                    .bg(rgb(if *user { RAISED } else { SURFACE }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(div().text_color(rgb(MUTED)).child(if *user {
                                                "You"
                                            } else {
                                                "OpenCode"
                                            }))
                                            .child(
                                                view::control(("copy-message", index), "Copy")
                                                    .on_click(move |_, _, app| {
                                                        app.write_to_clipboard(
                                                            gpui::ClipboardItem::new_string(
                                                                copy.clone(),
                                                            ),
                                                        );
                                                    }),
                                            ),
                                    )
                                    .child(if *user {
                                        div()
                                            .whitespace_normal()
                                            .child(text.clone())
                                            .into_any_element()
                                    } else {
                                        super::conversation_markdown::render(text, terminal_font)
                                    })
                                    .into_any_element()
                            },
                        )
                })
                .flex_1()
                .min_h_0()
                .into_any_element()
            })
            .unwrap_or_else(|| div().flex_1().into_any_element());
        div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .rounded(px(8.))
            .bg(rgb(COMPOSER))
            .p_3()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_color(rgb(TEXT))
                            .child(
                                conversation
                                    .and_then(|entry| entry.metadata.as_ref())
                                    .map_or("OpenCode conversation", |metadata| {
                                        metadata.title.as_str()
                                    })
                                    .to_owned(),
                            ),
                    )
                    .children(conversation.is_some().then(|| {
                        view::control(("conversation-context", id.0), "Context")
                            .tooltip(tooltip("Show or hide session context"))
                            .on_click(cx.listener(move |view, _, _, cx| {
                                if let Some(entry) = view.conversations.get_mut(&id) {
                                    entry.context_visible = !entry.context_visible;
                                    cx.notify();
                                }
                            }))
                    })),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(MUTED))
                    .child(if ready {
                        "Connected"
                    } else if conversation.is_some_and(|view| view.requests.is_some()) {
                        "Connecting…"
                    } else {
                        "Disconnected"
                    }),
            )
            .children(
                conversation
                    .filter(|entry| entry.context_visible)
                    .map(|entry| {
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(RAISED))
                            .text_size(px(12.))
                            .text_color(rgb(TEXT))
                            .child("Agent: OpenCode ACP")
                            .child(format!(
                                "Model: {}",
                                entry.model.as_deref().unwrap_or("N/A")
                            ))
                            .child(format!("Mode: {}", entry.mode.as_deref().unwrap_or("N/A")))
                            .child("Context usage: N/A")
                    }),
            )
            .child(messages)
            .children(
                conversation
                    .and_then(|entry| entry.feedback)
                    .map(|message| div().text_color(rgb(MUTED)).child(message)),
            )
            .children(
                conversation
                    .and_then(|entry| entry.permissions.values().next())
                    .map(|permission| {
                        let permission_id = permission.id;
                        div()
                            .flex()
                            .flex_col()
                            .p_2()
                            .bg(rgb(RAISED))
                            .gap_2()
                            .child(div().child(permission.title.clone()))
                            .children(
                                permission
                                    .kind
                                    .as_ref()
                                    .map(|kind| div().child(format!("Operation · {kind}"))),
                            )
                            .child(div().child("Scope unverified · approval unavailable"))
                            .children(
                                permission
                                    .locations
                                    .is_empty()
                                    .then(|| div().child("Provider reported no file locations")),
                            )
                            .children((!permission.locations.is_empty()).then(|| {
                                div()
                                    .id(("permission-locations", id.0))
                                    .max_h(px(180.))
                                    .overflow_y_scroll()
                                    .whitespace_normal()
                                    .child(div().child("Locations reported by provider"))
                                    .children(
                                        permission
                                            .locations
                                            .iter()
                                            .cloned()
                                            .map(|path| div().child(path)),
                                    )
                            }))
                            .children(permission.reject_once.then(|| {
                                view::control(("deny-agent", id.0), "Deny").on_click(cx.listener(
                                    move |view, _, _, cx| {
                                        view.conversation_request(
                                            id,
                                            AgentRequest::DecidePermission {
                                                id: permission_id,
                                                decision: PermissionDecision::Deny,
                                            },
                                            cx,
                                        )
                                    },
                                ))
                            }))
                            .child(
                                view::control(("cancel-agent-permission", id.0), "Cancel request")
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        view.conversation_request(
                                            id,
                                            AgentRequest::DecidePermission {
                                                id: permission_id,
                                                decision: PermissionDecision::Cancel,
                                            },
                                            cx,
                                        )
                                    })),
                            )
                    }),
            )
            .children(
                conversation
                    .and_then(|entry| entry.tools.last_key_value())
                    .map(|(_, (title, state))| {
                        let status = match state {
                            ToolState::Pending => "Pending",
                            ToolState::Running => "Running",
                            ToolState::Completed => "Completed",
                            ToolState::Failed => "Failed",
                        };
                        div()
                            .text_color(rgb(MUTED))
                            .truncate()
                            .child(format!("{status} · {title}"))
                    }),
            )
            .children((ready && active.is_none()).then(|| self.conversation_composer(id, cx)))
            .children(
                (conversation.is_none_or(|entry| entry.requests.is_none())
                    && self.conversation_program().is_some()
                    && self.projects.selected().is_some())
                .then(|| {
                    view::control(("new-agent-session", id.0), "Start a new conversation").on_click(
                        cx.listener(|view, _, window, cx| view.offer_conversation(window, cx)),
                    )
                }),
            )
            .children(active.map(|turn| {
                view::control(("agent-cancel", id.0), "Stop turn").on_click(cx.listener(
                    move |view, _, _, cx| {
                        view.conversation_request(
                            id,
                            AgentRequest::CancelTurn {
                                session: AgentSessionId(id.0),
                                turn,
                            },
                            cx,
                        )
                    },
                ))
            }))
            .children(
                conversation
                    .filter(|entry| entry.requests.is_some())
                    .map(|_| {
                        view::control(("agent-disconnect", id.0), "Disconnect").on_click(
                            cx.listener(move |view, _, _, cx| {
                                if let Some(conversation) = view.conversations.get_mut(&id) {
                                    conversation.requests.take();
                                    conversation.ready = false;
                                    cx.notify();
                                }
                            }),
                        )
                    }),
            )
            .into_any_element()
    }

    fn conversation_composer(&self, id: ConversationId, cx: &Context<Self>) -> AnyElement {
        let Some(form) = self
            .form
            .as_ref()
            .filter(|form| form.action == FormAction::AgentPrompt(id))
        else {
            return view::control(("agent-prompt", id.0), "Write prompt")
                .on_click(cx.listener(move |view, _, window, cx| {
                    view.open_form(FormAction::AgentPrompt(id), window, cx);
                }))
                .into_any_element();
        };
        let focus = self.form_focus.clone();
        let entity = cx.entity();
        let mut text = form.fields[0].clone();
        if !form.marked.is_empty() {
            if form.select_all {
                text.clear();
            }
            text.push_str(&form.marked);
        }
        let enabled = !form.fields[0].trim().is_empty() && form.marked.is_empty();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .border_1()
            .border_color(rgb(BORDER))
            .bg(rgb(RAISED))
            .child(
                div()
                    .id(("inline-prompt", id.0))
                    .relative()
                    .track_focus(&self.form_focus)
                    .min_h(px(56.))
                    .max_h(px(136.))
                    .overflow_y_scroll()
                    .whitespace_normal()
                    .child(if text.is_empty() {
                        "Message OpenCode".to_owned()
                    } else {
                        text
                    })
                    .on_click(cx.listener(|view, _, window, _| view.form_focus.focus(window)))
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, (), window, app| {
                                if focus.is_focused(window) {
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
            .children(
                self.issue
                    .as_ref()
                    .map(|issue| div().text_color(rgb(MUTED)).child(issue.clone())),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        view::control(("cancel-draft", id.0), "Discard draft").on_click(
                            cx.listener(|view, _, window, cx| view.close_form(window, cx)),
                        ),
                    )
                    .children(enabled.then(|| {
                        view::control(("send-agent-prompt", id.0), "Send").on_click(
                            cx.listener(|view, _, window, cx| view.submit_form(window, cx)),
                        )
                    })),
            )
            .into_any_element()
    }
}

fn run(
    id: ConversationId,
    program: PathBuf,
    cwd: PathBuf,
    requests: async_channel::Receiver<AgentRequest>,
    output: &async_channel::Sender<Result<AgentEvent, &'static str>>,
) {
    let diagnostics =
        std::env::var_os("RYFTCODE_ACP_DIAGNOSTICS").is_some_and(|value| value == "1");
    let transport = if diagnostics {
        OpenCodeStdio::start_with_stderr_diagnostics(&program, &cwd)
    } else {
        OpenCodeStdio::start(&program, &cwd)
    };
    let Ok(transport) = transport else {
        let _ = output.try_send(Err("Could not start the OpenCode process."));
        return;
    };
    let Ok(mut adapter) = OpenCode::connect(transport, AgentSessionId(id.0), Instant::now()) else {
        let _ = output.try_send(Err("Could not initialize ACP."));
        return;
    };
    let mut reported = false;
    while !requests.is_closed() && !output.is_closed() {
        let now = Instant::now();
        if adapter.poll(now).is_err() {
            break;
        }
        while let Ok(Some(event)) = adapter.next_event() {
            if !reported
                && matches!(
                    event,
                    AgentEvent::Connection(ryftcode_core::agent::ConnectionState::Ready)
                )
            {
                reported = true;
                if adapter
                    .submit(
                        AgentRequest::OpenSession {
                            conversation: id,
                            cwd: cwd.clone(),
                        },
                        now,
                    )
                    .is_err()
                {
                    let _ = output.try_send(Err("Could not open the ACP session."));
                    return;
                }
            }
            if output.try_send(Ok(event)).is_err() {
                return;
            }
        }
        if let Ok(request) = requests.try_recv() {
            let can_be_stale = matches!(
                request,
                AgentRequest::CancelTurn { .. } | AgentRequest::DecidePermission { .. }
            );
            match adapter.submit(request, now) {
                Ok(()) => {}
                Err(ryftcode_core::agent::AgentError::UnknownRequest) if can_be_stale => {}
                Err(_) => {
                    let _ = output.try_send(Err(
                        "OpenCode could not accept the request. Reopen the connection to retry.",
                    ));
                    return;
                }
            }
        }
        thread::sleep(Duration::from_millis(8));
    }
    if !requests.is_closed() {
        let _ = output.try_send(Err("OpenCode disconnected or timed out."));
    }
    if let Some(stats) = adapter.stderr_diagnostics() {
        eprintln!("OpenCode ACP stderr counters: {stats:?}");
    }
}
