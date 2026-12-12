//! Pure Nav-owned terminal contracts shared across application layers.

mod error;
mod event;
mod input;
mod session;
mod size;
mod snapshot;

pub use error::{TerminalError, TerminalErrorKind, TerminalSnapshotError};
pub use event::TerminalEvent;
pub use input::TerminalInput;
pub use session::{SessionId, SessionLifecycle, SessionState, SessionTransitionError};
pub use size::{TerminalSize, TerminalSizeError};
pub use snapshot::{
    CellAttributes, CellStyle, CellWidth, CursorPosition, CursorState, ScrollbackInfo,
    TerminalCell, TerminalColor, TerminalSnapshot,
};
