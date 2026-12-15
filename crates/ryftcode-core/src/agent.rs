//! Provider-neutral contracts for structured sessions.
//!
//! The transport owns I/O and process supervision. Its host owns the clock and
//! drives expiry independently of renderer activity.

use std::{
    collections::{BTreeMap, VecDeque},
    fmt,
    num::NonZeroUsize,
    path::PathBuf,
    time::{Duration, Instant},
};

identifier!(
    AgentSessionId,
    ConversationId,
    TurnId,
    ToolCallId,
    PermissionId
);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RequestId(u64);

impl RequestId {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    TextPrompt,
    CancelTurn,
    ResumeSession,
    Models,
    Modes,
}

/// All optional behavior starts disabled until a provider verifies support.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AgentCapabilities {
    pub text_prompt: bool,
    pub cancel_turn: bool,
    pub resume_session: bool,
    pub models: bool,
    pub modes: bool,
}

impl AgentCapabilities {
    pub fn require(self, capability: Capability) -> Result<(), AgentError> {
        let supported = match capability {
            Capability::TextPrompt => self.text_prompt,
            Capability::CancelTurn => self.cancel_turn,
            Capability::ResumeSession => self.resume_session,
            Capability::Models => self.models,
            Capability::Modes => self.modes,
        };
        supported
            .then_some(())
            .ok_or(AgentError::Unsupported(capability))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionState {
    Connecting,
    Ready,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionState {
    Creating,
    Ready,
    Closed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TurnState {
    Running,
    Cancelling,
    Completed,
    Cancelled,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolState {
    Pending,
    Running,
    Completed,
    Failed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PermissionRequest {
    pub id: PermissionId,
    pub session: AgentSessionId,
    pub tool: ToolCallId,
    pub title: String,
    pub kind: Option<String>,
    /// Paths declared by the provider. They do not establish effective scope.
    pub locations: Vec<String>,
    pub reject_once: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PermissionDecision {
    AllowOnce,
    Deny,
    Cancel,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentEvent {
    Connection(ConnectionState),
    Presentation {
        model: Option<String>,
        mode: Option<String>,
    },
    Session {
        id: AgentSessionId,
        state: SessionState,
    },
    Turn {
        session: AgentSessionId,
        id: TurnId,
        state: TurnState,
    },
    TextDelta {
        session: AgentSessionId,
        turn: TurnId,
        text: String,
    },
    Tool {
        session: AgentSessionId,
        id: ToolCallId,
        title: String,
        state: ToolState,
    },
    PermissionRequested(PermissionRequest),
    PermissionResolved {
        id: PermissionId,
        decision: PermissionDecision,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentRequest {
    OpenSession {
        conversation: ConversationId,
        cwd: PathBuf,
    },
    Prompt {
        session: AgentSessionId,
        turn: TurnId,
        text: String,
    },
    CancelTurn {
        session: AgentSessionId,
        turn: TurnId,
    },
    DecidePermission {
        id: PermissionId,
        decision: PermissionDecision,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentError {
    Unsupported(Capability),
    MessageTooLarge,
    Busy,
    TimedOut,
    UnknownRequest,
    Disconnected,
    InvalidInput,
    InvalidResponse,
}

impl fmt::Display for AgentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unsupported(capability) => {
                return write!(formatter, "Unsupported capability {capability:?}");
            }
            Self::MessageTooLarge => "Message exceeds the configured limit",
            Self::Busy => "Agent queue is full",
            Self::TimedOut => "Agent request timed out",
            Self::UnknownRequest => "Agent response has no live request",
            Self::Disconnected => "Agent transport disconnected",
            Self::InvalidInput => "Invalid agent request parameters",
            Self::InvalidResponse => "Invalid agent response",
        })
    }
}

impl std::error::Error for AgentError {}

/// Nonblocking boundary. The adapter reports backpressure through `Busy`.
pub trait AgentAdapter {
    fn capabilities(&self) -> AgentCapabilities;
    fn submit(&mut self, request: AgentRequest, now: Instant) -> Result<(), AgentError>;
    fn next_event(&mut self) -> Result<Option<AgentEvent>, AgentError>;
    fn close(&mut self);
}

/// Bounded in-flight requests. IDs never wrap or recycle within a connection.
pub struct Requests<T> {
    limit: NonZeroUsize,
    next: u64,
    pending: BTreeMap<RequestId, (Instant, T)>,
}

impl<T> Requests<T> {
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            limit,
            next: 1,
            pending: BTreeMap::new(),
        }
    }

    pub fn insert(
        &mut self,
        value: T,
        now: Instant,
        timeout: Duration,
    ) -> Result<RequestId, AgentError> {
        if self.pending.len() == self.limit.get() {
            return Err(AgentError::Busy);
        }
        let deadline = now.checked_add(timeout).ok_or(AgentError::InvalidInput)?;
        let id = RequestId(self.next);
        self.next = self.next.checked_add(1).ok_or(AgentError::Disconnected)?;
        self.pending.insert(id, (deadline, value));
        Ok(id)
    }

    pub fn finish(&mut self, id: u64, now: Instant) -> Result<T, AgentError> {
        let (deadline, value) = self
            .pending
            .remove(&RequestId(id))
            .ok_or(AgentError::UnknownRequest)?;
        if now >= deadline {
            return Err(AgentError::TimedOut);
        }
        Ok(value)
    }

    pub fn cancel(&mut self, id: RequestId) -> Option<T> {
        self.pending.remove(&id).map(|(_, value)| value)
    }

    pub fn expire(&mut self, now: Instant) -> impl Iterator<Item = (RequestId, T)> {
        let expired: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(&id, (deadline, _))| (now >= *deadline).then_some(id))
            .collect();
        expired
            .into_iter()
            .filter_map(|id| self.cancel(id).map(|value| (id, value)))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// A host can use this queue for events that await consumption by the UI.
pub struct EventQueue {
    limit: NonZeroUsize,
    items: VecDeque<AgentEvent>,
}

impl EventQueue {
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            limit,
            items: VecDeque::new(),
        }
    }

    pub fn push(&mut self, event: AgentEvent) -> Result<(), AgentError> {
        if self.is_full() {
            return Err(AgentError::Busy);
        }
        self.items.push_back(event);
        Ok(())
    }

    pub fn pop(&mut self) -> Option<AgentEvent> {
        self.items.pop_front()
    }

    pub fn is_full(&self) -> bool {
        self.items.len() >= self.limit.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_correlate_out_of_order_and_reject_late_or_duplicate_results() {
        let mut requests = Requests::new(NonZeroUsize::new(2).unwrap());
        let now = Instant::now();
        let timeout = Duration::from_secs(1);
        let first = requests.insert("first", now, timeout).unwrap();
        let second = requests.insert("second", now, timeout).unwrap();
        assert_eq!(
            requests.insert("extra", now, timeout),
            Err(AgentError::Busy)
        );
        assert_eq!(requests.finish(second.get(), now), Ok("second"));
        assert_eq!(
            requests.finish(second.get(), now),
            Err(AgentError::UnknownRequest)
        );
        assert_eq!(
            requests.finish(first.get(), now + timeout),
            Err(AgentError::TimedOut)
        );
    }

    #[test]
    fn expiration_and_cancellation_remove_only_matching_requests() {
        let mut requests = Requests::new(NonZeroUsize::new(3).unwrap());
        let now = Instant::now();
        let delay = Duration::from_secs(1);
        let cancelled = requests.insert(1, now, delay).unwrap();
        let expired = requests.insert(2, now, delay).unwrap();
        let live = requests.insert(3, now, delay * 2).unwrap();
        assert_eq!(requests.cancel(cancelled), Some(1));
        assert_eq!(
            requests.expire(now + delay).collect::<Vec<_>>(),
            vec![(expired, 2)]
        );
        assert_eq!(requests.finish(live.get(), now + delay), Ok(3));
    }

    #[test]
    fn unnegotiated_features_are_explicitly_unsupported() {
        assert_eq!(
            AgentCapabilities::default().require(Capability::Models),
            Err(AgentError::Unsupported(Capability::Models))
        );
    }
}
