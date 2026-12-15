use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
    time::{Duration, Instant},
};

use ryftcode_core::agent::{
    AgentAdapter, AgentCapabilities, AgentError, AgentEvent, AgentRequest, AgentSessionId,
    Capability, ConnectionState, EventQueue, PermissionDecision, PermissionId, PermissionRequest,
    RequestId, Requests, SessionState, ToolCallId, ToolState, TurnId, TurnState,
};
use serde_json::{Value, json};

use super::{
    AgentTransport,
    acp::{self, Message},
};

const FRAME_BYTES: usize = 1024 * 1024;
const READ_BYTES: usize = 16 * 1024;
const PROMPT_BYTES: usize = 64 * 1024;
const TURN_TIMEOUT: Duration = Duration::from_secs(180);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const TOOL_LIMIT: usize = 128;
const PERMISSION_LIMIT: usize = 32;
const PERMISSION_ID_LIMIT: usize = 1024;
const PERMISSION_ID_BYTES: usize = 256;

enum Pending {
    Init,
    Session,
    Prompt(TurnId),
}

struct Session {
    remote_id: String,
    turn: Option<Turn>,
}

struct Turn {
    id: TurnId,
    request: RequestId,
    cancel_deadline: Option<Instant>,
    tools: BTreeMap<String, ToolCallId>,
    permissions: BTreeMap<PermissionId, Approval>,
}

struct Approval {
    rpc_id: Value,
    reject: Option<String>,
    decided: bool,
    deadline: Instant,
}

/// ACP v1 session driver. Each instance owns one transport and one local
/// session. It does not launch a provider or create a process.
pub struct OpenCode<T: AgentTransport> {
    transport: T,
    decoder: acp::Decoder,
    connection: ConnectionState,
    session_id: AgentSessionId,
    session: Option<Session>,
    creating: bool,
    requests: Requests<Pending>,
    events: EventQueue,
    next_resource: u64,
    permission_ids: BTreeSet<String>,
}

impl<T: AgentTransport> OpenCode<T> {
    pub fn connect(
        transport: T,
        session_id: AgentSessionId,
        now: Instant,
    ) -> Result<Self, AgentError> {
        let mut client = Self {
            transport,
            decoder: acp::Decoder::new(FRAME_BYTES),
            connection: ConnectionState::Connecting,
            session_id,
            session: None,
            creating: false,
            requests: Requests::new(NonZeroUsize::new(8).unwrap()),
            events: EventQueue::new(NonZeroUsize::new(128).unwrap()),
            next_resource: 1,
            permission_ids: BTreeSet::new(),
        };
        client.request(Pending::Init, now, REQUEST_TIMEOUT, acp::initialize)?;
        Ok(client)
    }

    /// Advances at most one bounded input chunk. A host must also call this
    /// when no data arrives so a stalled peer cannot retain requests.
    pub fn poll(&mut self, now: Instant) -> Result<(), AgentError> {
        if self.connection == ConnectionState::Disconnected {
            return Err(AgentError::Disconnected);
        }
        let result = self.poll_inner(now);
        if result.is_err() {
            self.close();
        }
        result
    }

    fn poll_inner(&mut self, now: Instant) -> Result<(), AgentError> {
        if self.requests.expire(now).next().is_some() {
            return Err(AgentError::TimedOut);
        }
        let expired = self
            .session
            .as_ref()
            .and_then(|session| session.turn.as_ref())
            .is_some_and(|turn| {
                turn.cancel_deadline.is_some_and(|deadline| now >= deadline)
                    || turn
                        .permissions
                        .values()
                        .any(|approval| !approval.decided && now >= approval.deadline)
            });
        if expired {
            return Err(AgentError::TimedOut);
        }
        if let Some(chunk) = self.transport.receive()? {
            if chunk.len() > READ_BYTES {
                return Err(AgentError::MessageTooLarge);
            }
            let messages = self
                .decoder
                .push(&chunk)
                .map_err(|_| AgentError::InvalidResponse)?;
            for message in messages {
                self.handle(message, now)?;
            }
        }
        Ok(())
    }

    fn request(
        &mut self,
        pending: Pending,
        now: Instant,
        timeout: Duration,
        message: impl FnOnce(Value) -> Value,
    ) -> Result<RequestId, AgentError> {
        let id = self.requests.insert(pending, now, timeout)?;
        if let Err(error) = self.send(message(json!(id.get()))) {
            self.requests.cancel(id);
            return Err(error);
        }
        Ok(id)
    }

    fn send(&mut self, message: Value) -> Result<(), AgentError> {
        let encoded =
            acp::encode(&message, FRAME_BYTES).map_err(|_| AgentError::MessageTooLarge)?;
        self.transport.send(encoded)
    }

    fn turn_event(&mut self, id: TurnId, state: TurnState) -> Result<(), AgentError> {
        self.events.push(AgentEvent::Turn {
            session: self.session_id,
            id,
            state,
        })
    }

    fn handle(&mut self, message: Message, now: Instant) -> Result<(), AgentError> {
        let (id, result) = match message {
            Message::Response { id, result } => (id, Some(result)),
            Message::Error { id, .. } => (id, None),
            Message::Notification { method, params } if method == "session/update" => {
                return self.update(params);
            }
            Message::Notification { .. } => return Ok(()),
            Message::Request { id, method, params } if method == "session/request_permission" => {
                return self.permission(id, params, now);
            }
            Message::Request { id, .. } => return self.send(acp::method_not_found(id)),
        };
        let id = id.as_u64().ok_or(AgentError::InvalidResponse)?;
        let pending = self.requests.finish(id, now)?;
        match pending {
            Pending::Init => {
                acp::validate_initialize(&result.ok_or(AgentError::InvalidResponse)?)
                    .map_err(|_| AgentError::InvalidResponse)?;
                self.connection = ConnectionState::Ready;
                self.events.push(AgentEvent::Connection(self.connection))
            }
            Pending::Session => {
                self.creating = false;
                let remote_id = result
                    .as_ref()
                    .and_then(|result| text_field(result, "sessionId"));
                let state = if let Some(remote_id) = remote_id {
                    self.session = Some(Session {
                        remote_id: remote_id.to_owned(),
                        turn: None,
                    });
                    SessionState::Ready
                } else {
                    SessionState::Closed
                };
                if let Some(result) = &result
                    && state == SessionState::Ready
                {
                    let model = advertised_name(
                        &result["models"],
                        "currentModelId",
                        "availableModels",
                        "modelId",
                    );
                    let mode =
                        advertised_name(&result["modes"], "currentModeId", "availableModes", "id");
                    if model.is_some() || mode.is_some() {
                        self.events.push(AgentEvent::Presentation { model, mode })?;
                    }
                }
                self.events.push(AgentEvent::Session {
                    id: self.session_id,
                    state,
                })
            }
            Pending::Prompt(turn_id) => {
                let turn = self
                    .session
                    .as_mut()
                    .and_then(|session| session.turn.take())
                    .filter(|turn| turn.id == turn_id && turn.request.get() == id)
                    .ok_or(AgentError::InvalidResponse)?;
                for (permission, approval) in turn.permissions {
                    if !approval.decided {
                        self.send(acp::permission_cancelled(approval.rpc_id))?;
                        self.events.push(AgentEvent::PermissionResolved {
                            id: permission,
                            decision: PermissionDecision::Cancel,
                        })?;
                    }
                }
                let state = match result
                    .as_ref()
                    .and_then(|value| text_field(value, "stopReason"))
                {
                    Some("cancelled") => TurnState::Cancelled,
                    Some("end_turn" | "max_tokens" | "max_turn_requests" | "refusal") => {
                        TurnState::Completed
                    }
                    _ => TurnState::Failed,
                };
                self.turn_event(turn_id, state)
            }
        }
    }

    fn update(&mut self, params: Value) -> Result<(), AgentError> {
        let update = acp::parse_update(&params).map_err(|_| AgentError::InvalidResponse)?;
        let Some(turn) = self
            .session
            .as_mut()
            .filter(|s| s.remote_id == update.session_id)
            .and_then(|s| s.turn.as_mut())
        else {
            return Ok(());
        };
        let payload = &update.payload;
        match update.kind.as_str() {
            "agent_message_chunk" => {
                let content = &payload["content"];
                if content["type"] == "text"
                    && let Some(text) = text_field(content, "text")
                {
                    self.events.push(AgentEvent::TextDelta {
                        session: self.session_id,
                        turn: turn.id,
                        text: text.to_owned(),
                    })?;
                }
            }
            "tool_call" | "tool_call_update" => {
                let remote_id =
                    text_field(payload, "toolCallId").ok_or(AgentError::InvalidResponse)?;
                let id = tool_id(turn, &mut self.next_resource, remote_id)?;
                let state = match text_field(payload, "status") {
                    Some("pending") => ToolState::Pending,
                    Some("in_progress") => ToolState::Running,
                    Some("completed") => ToolState::Completed,
                    Some("failed") => ToolState::Failed,
                    _ => return Ok(()),
                };
                self.events.push(AgentEvent::Tool {
                    session: self.session_id,
                    id,
                    title: text_field(payload, "title").unwrap_or_default().to_owned(),
                    state,
                })?;
            }
            _ => {}
        }
        Ok(())
    }

    fn permission(&mut self, rpc_id: Value, params: Value, now: Instant) -> Result<(), AgentError> {
        // A repeated id can no longer be correlated safely, even across turns.
        let rpc_key = rpc_id.to_string();
        if rpc_key.len() > PERMISSION_ID_BYTES
            || self.permission_ids.len() >= PERMISSION_ID_LIMIT
            || !self.permission_ids.insert(rpc_key)
        {
            return Err(AgentError::InvalidResponse);
        }
        let permission = acp::parse_permission(&params).map_err(|_| AgentError::InvalidResponse)?;
        let Some(turn) = self
            .session
            .as_mut()
            .filter(|s| s.remote_id == permission.session_id)
            .and_then(|s| s.turn.as_mut())
            .filter(|turn| turn.cancel_deadline.is_none())
        else {
            return self.send(acp::permission_cancelled(rpc_id));
        };
        if turn.permissions.len() >= PERMISSION_LIMIT {
            return Err(AgentError::InvalidResponse);
        }
        let remote_tool =
            text_field(&permission.tool_call, "toolCallId").ok_or(AgentError::InvalidResponse)?;
        let tool = tool_id(turn, &mut self.next_resource, remote_tool)?;
        let id = PermissionId(next_id(&mut self.next_resource)?);
        let option = |kind| {
            permission
                .options
                .iter()
                .find(|option| option.kind == kind)
                .map(|option| option.id.clone())
        };
        // Only one-shot choices are exposed. Closing or expiry grants nothing.
        let reject = option("reject_once");
        let reject_once = reject.is_some();
        let locations: Vec<_> = permission.tool_call["locations"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|location| text_field(location, "path"))
            .map(Self::permission_label)
            .collect();
        let kind = text_field(&permission.tool_call, "kind");
        // A tool call can include secrets in its arguments and output. Keep
        // only declared metadata, which cannot establish the effective scope.
        turn.permissions.insert(
            id,
            Approval {
                rpc_id,
                reject,
                decided: false,
                deadline: now + REQUEST_TIMEOUT,
            },
        );
        self.events
            .push(AgentEvent::PermissionRequested(PermissionRequest {
                id,
                session: self.session_id,
                tool,
                title: Self::permission_label(
                    text_field(&permission.tool_call, "title").unwrap_or("Permission requested"),
                ),
                kind: kind.map(Self::permission_label),
                locations,
                reject_once,
            }))
    }

    fn permission_label(value: &str) -> String {
        let mut text = String::new();
        for ch in value.chars() {
            if ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                text.extend(ch.escape_default());
            } else {
                text.push(ch);
            }
        }
        text
    }

    fn decide(
        &mut self,
        id: PermissionId,
        decision: PermissionDecision,
        now: Instant,
    ) -> Result<(), AgentError> {
        let approval = self
            .session
            .as_mut()
            .and_then(|s| s.turn.as_mut())
            .filter(|turn| turn.cancel_deadline.is_none())
            .and_then(|turn| turn.permissions.get_mut(&id))
            .filter(|approval| !approval.decided)
            .ok_or(AgentError::UnknownRequest)?;
        if now >= approval.deadline {
            return Err(AgentError::TimedOut);
        }
        if decision == PermissionDecision::AllowOnce
            || (decision == PermissionDecision::Deny && approval.reject.is_none())
        {
            return Err(AgentError::InvalidInput);
        }
        let option = match decision {
            PermissionDecision::AllowOnce => return Err(AgentError::InvalidInput),
            PermissionDecision::Deny => approval.reject.as_ref(),
            PermissionDecision::Cancel => None,
        };
        let message = option.map_or_else(
            || acp::permission_cancelled(approval.rpc_id.clone()),
            |option| json!({"jsonrpc":"2.0","id":approval.rpc_id,"result":{"outcome":{"outcome":"selected","optionId":option}}}),
        );
        let frame = acp::encode(&message, FRAME_BYTES).map_err(|_| AgentError::MessageTooLarge)?;
        self.transport.send(frame)?;
        approval.decided = true;
        self.events
            .push(AgentEvent::PermissionResolved { id, decision })
    }
}

impl<T: AgentTransport> AgentAdapter for OpenCode<T> {
    fn capabilities(&self) -> AgentCapabilities {
        let ready = self.connection == ConnectionState::Ready;
        AgentCapabilities {
            text_prompt: ready,
            cancel_turn: ready,
            ..AgentCapabilities::default()
        }
    }

    fn submit(&mut self, request: AgentRequest, now: Instant) -> Result<(), AgentError> {
        match self.connection {
            ConnectionState::Ready => {}
            ConnectionState::Connecting => return Err(AgentError::Busy),
            ConnectionState::Disconnected => return Err(AgentError::Disconnected),
        }
        if self.events.is_full() {
            return Err(AgentError::Busy);
        }
        match request {
            AgentRequest::OpenSession { cwd, .. } => {
                if self.creating || self.session.is_some() {
                    return Err(AgentError::Busy);
                }
                let cwd = cwd
                    .to_str()
                    .filter(|_| cwd.is_absolute())
                    .ok_or(AgentError::InvalidInput)?;
                self.request(Pending::Session, now, REQUEST_TIMEOUT, |id| {
                    acp::session_new(id, cwd)
                })?;
                self.creating = true;
                self.events.push(AgentEvent::Session {
                    id: self.session_id,
                    state: SessionState::Creating,
                })
            }
            AgentRequest::Prompt {
                session,
                turn,
                text,
            } => {
                self.capabilities().require(Capability::TextPrompt)?;
                if text.len() > PROMPT_BYTES {
                    return Err(AgentError::MessageTooLarge);
                }
                if session != self.session_id || text.trim().is_empty() {
                    return Err(AgentError::InvalidInput);
                }
                let active = self.session.as_ref().ok_or(AgentError::UnknownRequest)?;
                if active.turn.is_some() {
                    return Err(AgentError::Busy);
                }
                let remote_id = active.remote_id.clone();
                let request = self.request(Pending::Prompt(turn), now, TURN_TIMEOUT, |id| {
                    acp::prompt(id, &remote_id, &text)
                })?;
                if let Some(session) = &mut self.session {
                    session.turn = Some(Turn {
                        id: turn,
                        request,
                        cancel_deadline: None,
                        tools: BTreeMap::new(),
                        permissions: BTreeMap::new(),
                    });
                }
                self.turn_event(turn, TurnState::Running)
            }
            AgentRequest::CancelTurn { session, turn } => {
                self.capabilities().require(Capability::CancelTurn)?;
                let active = self
                    .session
                    .as_mut()
                    .filter(|_| session == self.session_id)
                    .ok_or(AgentError::UnknownRequest)?;
                let active_turn = active
                    .turn
                    .as_mut()
                    .filter(|active| active.id == turn)
                    .ok_or(AgentError::UnknownRequest)?;
                if active_turn.cancel_deadline.is_some() {
                    return Ok(());
                }
                let frame = acp::encode(&acp::cancel(&active.remote_id), FRAME_BYTES)
                    .map_err(|_| AgentError::MessageTooLarge)?;
                self.transport.send(frame)?;
                active_turn.cancel_deadline = Some(now + REQUEST_TIMEOUT);
                self.turn_event(turn, TurnState::Cancelling)
            }
            AgentRequest::DecidePermission { id, decision } => self.decide(id, decision, now),
        }
    }

    fn next_event(&mut self) -> Result<Option<AgentEvent>, AgentError> {
        Ok(self.events.pop())
    }

    fn close(&mut self) {
        if self.connection != ConnectionState::Disconnected {
            self.transport.close();
            self.connection = ConnectionState::Disconnected;
            let _ = self.events.push(AgentEvent::Connection(self.connection));
        }
    }
}

impl<T: AgentTransport> Drop for OpenCode<T> {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(windows)]
impl OpenCode<super::OpenCodeStdio> {
    pub fn stderr_diagnostics(&self) -> Option<super::StderrDiagnostics> {
        self.transport.stderr_diagnostics()
    }
}

fn text_field<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

fn display_text(text: &str) -> String {
    text.chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(*ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(240)
        .collect()
}

fn advertised_name(catalog: &Value, current: &str, available: &str, id: &str) -> Option<String> {
    let selected = text_field(catalog, current)?;
    catalog[available]
        .as_array()?
        .iter()
        .find(|entry| text_field(entry, id) == Some(selected))
        .and_then(|entry| text_field(entry, "name"))
        .map(display_text)
}

fn next_id(next: &mut u64) -> Result<u64, AgentError> {
    let id = *next;
    *next = next.checked_add(1).ok_or(AgentError::Disconnected)?;
    Ok(id)
}

fn tool_id(turn: &mut Turn, next: &mut u64, remote_id: &str) -> Result<ToolCallId, AgentError> {
    if let Some(&id) = turn.tools.get(remote_id) {
        return Ok(id);
    }
    if turn.tools.len() >= TOOL_LIMIT {
        return Err(AgentError::Busy);
    }
    let id = ToolCallId(next_id(next)?);
    turn.tools.insert(remote_id.to_owned(), id);
    Ok(id)
}

#[cfg(test)]
mod tests {
    use std::{collections::VecDeque, path::PathBuf};

    use ryftcode_core::agent::ConversationId;

    use super::*;

    #[derive(Default)]
    struct Fixture {
        replies: VecDeque<Vec<u8>>,
        sent: Vec<Value>,
        closed: bool,
        disconnected: bool,
    }

    impl AgentTransport for Fixture {
        fn send(&mut self, frame: Vec<u8>) -> Result<(), AgentError> {
            self.sent.push(serde_json::from_slice(&frame).unwrap());
            Ok(())
        }

        fn receive(&mut self) -> Result<Option<Vec<u8>>, AgentError> {
            if self.disconnected {
                return Err(AgentError::Disconnected);
            }
            Ok(self.replies.pop_front())
        }

        fn close(&mut self) {
            self.closed = true;
        }
    }

    fn feed(agent: &mut OpenCode<Fixture>, message: Value, now: Instant) -> Result<(), AgentError> {
        agent
            .transport
            .replies
            .push_back(acp::encode(&message, FRAME_BYTES).unwrap());
        agent.poll(now)
    }

    fn update(payload: Value) -> Value {
        json!({"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"remote","update":payload}})
    }

    fn start(now: Instant) -> OpenCode<Fixture> {
        let mut agent = OpenCode::connect(Fixture::default(), AgentSessionId(9), now).unwrap();
        assert_eq!(agent.transport.sent[0]["method"], "initialize");
        feed(
            &mut agent,
            json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1}}),
            now,
        )
        .unwrap();
        let cwd: PathBuf = if cfg!(windows) {
            r"C:\fixture project"
        } else {
            "/fixture project"
        }
        .into();
        agent
            .submit(
                AgentRequest::OpenSession {
                    conversation: ConversationId(1),
                    cwd,
                },
                now,
            )
            .unwrap();
        feed(
            &mut agent,
            json!({"jsonrpc":"2.0","id":2,"result":{"sessionId":"remote"}}),
            now,
        )
        .unwrap();
        agent
            .submit(
                AgentRequest::Prompt {
                    session: AgentSessionId(9),
                    turn: TurnId(4),
                    text: "fixture".into(),
                },
                now,
            )
            .unwrap();
        while agent.next_event().unwrap().is_some() {}
        agent
    }

    #[test]
    fn fixture_streams_text_and_confirms_cancellation_through_the_response() {
        let now = Instant::now();
        let mut agent = start(now);
        feed(&mut agent, update(json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"hola"}})),now).unwrap();
        assert_eq!(
            agent.next_event().unwrap(),
            Some(AgentEvent::TextDelta {
                session: AgentSessionId(9),
                turn: TurnId(4),
                text: "hola".into()
            })
        );
        agent
            .submit(
                AgentRequest::CancelTurn {
                    session: AgentSessionId(9),
                    turn: TurnId(4),
                },
                now,
            )
            .unwrap();
        assert_eq!(
            agent.transport.sent.last().unwrap()["method"],
            "session/cancel"
        );
        assert_eq!(
            agent.next_event().unwrap(),
            Some(AgentEvent::Turn {
                session: AgentSessionId(9),
                id: TurnId(4),
                state: TurnState::Cancelling
            })
        );
        feed(
            &mut agent,
            json!({"jsonrpc":"2.0","id":3,"result":{"stopReason":"cancelled"}}),
            now,
        )
        .unwrap();
        assert_eq!(
            agent.next_event().unwrap(),
            Some(AgentEvent::Turn {
                session: AgentSessionId(9),
                id: TurnId(4),
                state: TurnState::Cancelled
            })
        );
    }

    #[test]
    fn transport_disconnect_prevents_permission_decision_without_reply() {
        let now = Instant::now();
        let mut agent = start(now);
        feed(&mut agent, approval_message(), now).unwrap();
        let Some(AgentEvent::PermissionRequested(request)) = agent.next_event().unwrap() else {
            panic!("expected permission request");
        };
        let sent = agent.transport.sent.len();
        agent.transport.disconnected = true;
        assert_eq!(agent.poll(now), Err(AgentError::Disconnected));
        assert!(agent.transport.closed);
        assert_eq!(
            agent.submit(
                AgentRequest::DecidePermission {
                    id: request.id,
                    decision: PermissionDecision::Cancel
                },
                now,
            ),
            Err(AgentError::Disconnected)
        );
        assert_eq!(agent.transport.sent.len(), sent);
    }

    #[test]
    fn unread_stream_backpressure_closes_instead_of_silently_dropping_events() {
        let now = Instant::now();
        let mut agent = start(now);
        let chunk = update(
            json!({"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"日ñ"}}),
        );
        while !agent.events.is_full() {
            feed(&mut agent, chunk.clone(), now).unwrap();
        }
        assert_eq!(feed(&mut agent, chunk, now), Err(AgentError::Busy));
        assert!(agent.transport.closed);
    }

    #[test]
    fn cancel_timeout_closes_unresponsive_transport() {
        let now = Instant::now();
        let mut agent = start(now);
        agent
            .submit(
                AgentRequest::CancelTurn {
                    session: AgentSessionId(9),
                    turn: TurnId(4),
                },
                now,
            )
            .unwrap();
        assert_eq!(
            agent.transport.sent.last().unwrap()["method"],
            "session/cancel"
        );
        assert_eq!(agent.poll(now + REQUEST_TIMEOUT), Err(AgentError::TimedOut));
        assert!(agent.transport.closed);
    }

    fn approval_message() -> Value {
        json!({"jsonrpc":"2.0","id":"p","method":"session/request_permission","params":{
            "sessionId":"remote",
            "toolCall":{"toolCallId":"tool","title":"Fixture","kind":"read","locations":[{"path":"fixture.txt"}]},
            "options":[{"optionId":"once","name":"Allow once","kind":"allow_once"},
                       {"optionId":"all","name":"Always","kind":"allow_always"}]
        }})
    }

    #[test]
    fn unverified_read_cannot_be_approved_and_cancel_is_single_use() {
        let now = Instant::now();
        let mut agent = start(now);
        let sent = agent.transport.sent.len();
        feed(&mut agent, approval_message(), now).unwrap();
        assert_eq!(agent.transport.sent.len(), sent);
        let Some(AgentEvent::PermissionRequested(request)) = agent.next_event().unwrap() else {
            panic!("approval event expected")
        };
        let decision = AgentRequest::DecidePermission {
            id: request.id,
            decision: PermissionDecision::AllowOnce,
        };
        assert_eq!(agent.submit(decision, now), Err(AgentError::InvalidInput));
        assert_eq!(agent.transport.sent.len(), sent);
        let decision = AgentRequest::DecidePermission {
            id: request.id,
            decision: PermissionDecision::Cancel,
        };
        agent.submit(decision.clone(), now).unwrap();
        assert_eq!(
            agent.transport.sent[sent]["result"]["outcome"]["outcome"],
            "cancelled"
        );
        assert_eq!(agent.submit(decision, now), Err(AgentError::UnknownRequest));
        assert_eq!(agent.transport.sent.len(), sent + 1);
    }

    #[test]
    fn permission_lists_declared_paths_without_exposing_raw_data() {
        let now = Instant::now();
        let mut agent = start(now);
        let mut message = approval_message();
        let paths: Vec<_> = (0..12)
            .map(|n| json!({"path": format!("{n}-{}", "x".repeat(300))}))
            .collect();
        message["params"]["toolCall"]["locations"] = json!(paths);
        message["params"]["toolCall"]["rawInput"] =
            json!({"command":"input-sentinel", "directory":"/work"});
        message["params"]["toolCall"]["rawOutput"] = json!({"output":"output-sentinel"});
        feed(&mut agent, message.clone(), now).unwrap();
        let Some(AgentEvent::PermissionRequested(request)) = agent.next_event().unwrap() else {
            panic!("expected permission request");
        };
        assert_eq!(request.locations.len(), 12);
        assert_eq!(request.locations[11], format!("11-{}", "x".repeat(300)));
        let presentation = format!("{request:?}");
        assert!(!presentation.contains("input-sentinel"));
        assert!(!presentation.contains("output-sentinel"));
        let sent = agent.transport.sent.len();
        message["params"]["sessionId"] = json!("other");
        assert_eq!(
            feed(&mut agent, message, now),
            Err(AgentError::InvalidResponse)
        );
        assert!(agent.transport.closed);
        assert_eq!(agent.transport.sent.len(), sent);
    }

    #[test]
    fn timeout_closes_transport_without_granting_pending_permission() {
        let now = Instant::now();
        let mut agent = start(now);
        feed(&mut agent, approval_message(), now).unwrap();
        let sent = agent.transport.sent.len();
        assert_eq!(agent.poll(now + REQUEST_TIMEOUT), Err(AgentError::TimedOut));
        assert!(agent.transport.closed);
        assert_eq!(agent.transport.sent.len(), sent);
    }

    #[test]
    fn reject_only_scope_cannot_be_approved() {
        let now = Instant::now();
        let mut agent = start(now);
        let mut message = approval_message();
        message["params"]["toolCall"]["kind"] = json!("execute");
        message["params"]["options"]
            .as_array_mut()
            .unwrap()
            .push(json!({"optionId":"reject","name":"Reject","kind":"reject_once"}));
        feed(&mut agent, message, now).unwrap();
        let Some(AgentEvent::PermissionRequested(request)) = agent.next_event().unwrap() else {
            panic!("expected permission request");
        };
        let count = agent.transport.sent.len();
        assert_eq!(
            agent.submit(
                AgentRequest::DecidePermission {
                    id: request.id,
                    decision: PermissionDecision::AllowOnce,
                },
                now
            ),
            Err(AgentError::InvalidInput)
        );
        assert_eq!(agent.transport.sent.len(), count);
        agent
            .submit(
                AgentRequest::DecidePermission {
                    id: request.id,
                    decision: PermissionDecision::Deny,
                },
                now,
            )
            .unwrap();
        assert_eq!(
            agent.transport.sent.last().unwrap()["result"]["outcome"]["optionId"],
            "reject"
        );
    }

    #[test]
    fn incompatible_protocol_and_duplicate_responses_close_the_transport() {
        let now = Instant::now();
        let mut agent = OpenCode::connect(Fixture::default(), AgentSessionId(9), now).unwrap();
        assert!(!agent.capabilities().text_prompt);
        assert_eq!(
            feed(
                &mut agent,
                json!({"jsonrpc":"2.0","id":1,"result":{"protocolVersion":99}}),
                now
            ),
            Err(AgentError::InvalidResponse)
        );
        assert!(agent.transport.closed);
        let mut agent = start(now);
        assert_eq!(
            feed(
                &mut agent,
                json!({"jsonrpc":"2.0","id":2,"result":{"sessionId":"duplicate"}}),
                now
            ),
            Err(AgentError::UnknownRequest)
        );
        assert!(agent.transport.closed);
    }

    #[test]
    fn ignores_unknown_updates_and_closes_on_oversized_input_chunks() {
        let now = Instant::now();
        let mut agent = start(now);
        feed(
            &mut agent,
            update(json!({"sessionUpdate":"future_extension","value":7})),
            now,
        )
        .unwrap();
        assert_eq!(agent.next_event().unwrap(), None);
        agent
            .transport
            .replies
            .push_back(vec![b' '; READ_BYTES + 1]);
        assert_eq!(agent.poll(now), Err(AgentError::MessageTooLarge));
        assert!(agent.transport.closed);
    }
}
