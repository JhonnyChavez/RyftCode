//! Terminal snapshots and the Windows ConPTY session worker.

#[cfg(windows)]
pub mod input_trace;
#[cfg(windows)]
mod session;
#[cfg(windows)]
mod windows_path;
#[cfg(windows)]
pub use session::{
    Command, ProcessState, SearchDirection, SearchState, SendError, Session, SessionEvent,
    default_shell,
};
#[cfg(windows)]
pub use windows_path::display_path;

mod screen;
pub use screen::{Cell, Cursor, CursorShape, GridSize, Hit, Modes, Screen};
