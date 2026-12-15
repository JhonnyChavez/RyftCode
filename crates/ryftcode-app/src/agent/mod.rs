//! Provider adapters and their transport boundary.

pub mod acp;
mod opencode;
pub use opencode::OpenCode;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_stdio;
#[cfg(windows)]
pub use windows_stdio::{OpenCodeStdio, StderrDiagnostics, StderrState};

/// A bounded, nonblocking byte stream. The owner is responsible for
/// process supervision, EOF detection and closing both ends.
pub trait AgentTransport {
    fn send(&mut self, frame: Vec<u8>) -> Result<(), ryftcode_core::agent::AgentError>;
    fn receive(&mut self) -> Result<Option<Vec<u8>>, ryftcode_core::agent::AgentError>;
    fn close(&mut self);
}
