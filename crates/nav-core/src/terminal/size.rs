use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    columns: u16,
    rows: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalSizeError {
    ZeroColumns,
    ZeroRows,
}

impl TerminalSize {
    pub fn new(columns: u16, rows: u16) -> Result<Self, TerminalSizeError> {
        if columns == 0 {
            return Err(TerminalSizeError::ZeroColumns);
        }

        if rows == 0 {
            return Err(TerminalSizeError::ZeroRows);
        }

        Ok(Self { columns, rows })
    }

    pub const fn columns(self) -> u16 {
        self.columns
    }

    pub const fn rows(self) -> u16 {
        self.rows
    }
}

impl fmt::Display for TerminalSizeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroColumns => formatter.write_str("terminal columns must be greater than zero"),
            Self::ZeroRows => formatter.write_str("terminal rows must be greater than zero"),
        }
    }
}

impl Error for TerminalSizeError {}
