use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TerminalErrorKind {
    Spawn,
    Io,
    Backend,
    Protocol,
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalError {
    kind: TerminalErrorKind,
    message: String,
}

impl TerminalError {
    pub fn new(kind: TerminalErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub const fn kind(&self) -> TerminalErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for TerminalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for TerminalError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSnapshotError {
    RowCountMismatch {
        expected: u16,
        actual: usize,
    },
    ColumnCountMismatch {
        row: usize,
        expected: u16,
        actual: usize,
    },
    CursorOutOfBounds {
        column: u16,
        row: u16,
    },
    ScrollbackOffsetOutOfBounds {
        offset: usize,
        total_lines: usize,
    },
    InvalidCellWidth {
        row: usize,
        column: usize,
    },
}

impl fmt::Display for TerminalSnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RowCountMismatch { expected, actual } => {
                write!(formatter, "snapshot has {actual} rows; expected {expected}")
            }
            Self::ColumnCountMismatch {
                row,
                expected,
                actual,
            } => write!(
                formatter,
                "snapshot row {row} has {actual} columns; expected {expected}"
            ),
            Self::CursorOutOfBounds { column, row } => {
                write!(
                    formatter,
                    "cursor position ({column}, {row}) is outside the terminal grid"
                )
            }
            Self::ScrollbackOffsetOutOfBounds {
                offset,
                total_lines,
            } => write!(
                formatter,
                "scrollback offset {offset} exceeds available history of {total_lines} lines"
            ),
            Self::InvalidCellWidth { row, column } => {
                write!(
                    formatter,
                    "terminal cell width metadata is inconsistent at ({column}, {row})"
                )
            }
        }
    }
}

impl Error for TerminalSnapshotError {}
