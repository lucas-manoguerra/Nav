use crate::terminal::{SessionState, TerminalError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalEvent {
    /// The terminal model changed and a fresh snapshot is available.
    OutputAvailable,
    StateChanged {
        state: SessionState,
    },
    Exited {
        code: Option<i32>,
    },
    Error(TerminalError),
}
