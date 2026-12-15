#![forbid(unsafe_code)]

//! Foundation identifiers, process contracts and in-memory workspace layout.

macro_rules! identifier {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(pub u64);
    )+};
}

identifier!(ProjectId, WorkspaceId, SessionId, TerminalId, TabId, PaneId);

pub mod agent;
pub mod intelligence;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProcessStatus {
    Starting,
    Running(u32),
    Exited(Option<i32>),
    Stopped,
    Killed,
    Failed {
        stage: &'static str,
        kind: std::io::ErrorKind,
    },
}

impl ProcessStatus {
    pub fn active(&self) -> bool {
        matches!(self, Self::Starting | Self::Running(_))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskStatus {
    #[default]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    ProcessChanged(ProcessStatus),
    OutputChanged(u64),
}

mod layout;
pub use layout::{Axis, DocumentId, Layout, Pane, PaneContent, Tab, WorkspaceManager};
