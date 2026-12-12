use crate::terminal::{TerminalSize, TerminalSnapshotError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TerminalColor {
    #[default]
    Default,
    Indexed(u8),
    Rgb {
        red: u8,
        green: u8,
        blue: u8,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellAttributes {
    bold: bool,
    italic: bool,
    underline: bool,
    inverse: bool,
}

impl CellAttributes {
    pub const fn new(bold: bool, italic: bool, underline: bool, inverse: bool) -> Self {
        Self {
            bold,
            italic,
            underline,
            inverse,
        }
    }

    pub const fn is_bold(self) -> bool {
        self.bold
    }

    pub const fn is_italic(self) -> bool {
        self.italic
    }

    pub const fn is_underlined(self) -> bool {
        self.underline
    }

    pub const fn is_inverse(self) -> bool {
        self.inverse
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellStyle {
    foreground: TerminalColor,
    background: TerminalColor,
    attributes: CellAttributes,
}

impl CellStyle {
    pub const fn new(
        foreground: TerminalColor,
        background: TerminalColor,
        attributes: CellAttributes,
    ) -> Self {
        Self {
            foreground,
            background,
            attributes,
        }
    }

    pub const fn foreground(self) -> TerminalColor {
        self.foreground
    }

    pub const fn background(self) -> TerminalColor {
        self.background
    }

    pub const fn attributes(self) -> CellAttributes {
        self.attributes
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellWidth {
    #[default]
    Single,
    Wide,
    Continuation,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerminalCell {
    text: String,
    style: CellStyle,
    width: CellWidth,
}

impl TerminalCell {
    pub fn new(text: impl Into<String>, style: CellStyle, width: CellWidth) -> Self {
        Self {
            text: text.into(),
            style,
            width,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub const fn style(&self) -> CellStyle {
        self.style
    }

    pub const fn width(&self) -> CellWidth {
        self.width
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CursorPosition {
    column: u16,
    row: u16,
}

impl CursorPosition {
    pub const fn new(column: u16, row: u16) -> Self {
        Self { column, row }
    }

    pub const fn column(self) -> u16 {
        self.column
    }

    pub const fn row(self) -> u16 {
        self.row
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CursorState {
    position: CursorPosition,
    visible: bool,
}

impl CursorState {
    pub const fn new(position: CursorPosition, visible: bool) -> Self {
        Self { position, visible }
    }

    pub const fn position(self) -> CursorPosition {
        self.position
    }

    pub const fn is_visible(self) -> bool {
        self.visible
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ScrollbackInfo {
    total_lines: usize,
    offset: usize,
}

impl ScrollbackInfo {
    pub const fn new(total_lines: usize, offset: usize) -> Self {
        Self {
            total_lines,
            offset,
        }
    }

    pub const fn total_lines(self) -> usize {
        self.total_lines
    }

    pub const fn offset(self) -> usize {
        self.offset
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalSnapshot {
    size: TerminalSize,
    rows: Vec<Vec<TerminalCell>>,
    cursor: CursorState,
    scrollback: ScrollbackInfo,
}

impl TerminalSnapshot {
    pub fn new(
        size: TerminalSize,
        rows: Vec<Vec<TerminalCell>>,
        cursor: CursorState,
        scrollback: ScrollbackInfo,
    ) -> Result<Self, TerminalSnapshotError> {
        if rows.len() != usize::from(size.rows()) {
            return Err(TerminalSnapshotError::RowCountMismatch {
                expected: size.rows(),
                actual: rows.len(),
            });
        }

        for (row_index, row) in rows.iter().enumerate() {
            if row.len() != usize::from(size.columns()) {
                return Err(TerminalSnapshotError::ColumnCountMismatch {
                    row: row_index,
                    expected: size.columns(),
                    actual: row.len(),
                });
            }

            for (column, cell) in row.iter().enumerate() {
                let is_valid = match cell.width() {
                    CellWidth::Single => true,
                    CellWidth::Wide => {
                        !cell.text().is_empty()
                            && row
                                .get(column + 1)
                                .is_some_and(|next| next.width() == CellWidth::Continuation)
                    }
                    CellWidth::Continuation => {
                        cell.text().is_empty()
                            && column > 0
                            && row[column - 1].width() == CellWidth::Wide
                    }
                };

                if !is_valid {
                    return Err(TerminalSnapshotError::InvalidCellWidth {
                        row: row_index,
                        column,
                    });
                }
            }
        }

        let position = cursor.position();
        if position.column() >= size.columns() || position.row() >= size.rows() {
            return Err(TerminalSnapshotError::CursorOutOfBounds {
                column: position.column(),
                row: position.row(),
            });
        }

        if scrollback.offset() > scrollback.total_lines() {
            return Err(TerminalSnapshotError::ScrollbackOffsetOutOfBounds {
                offset: scrollback.offset(),
                total_lines: scrollback.total_lines(),
            });
        }

        Ok(Self {
            size,
            rows,
            cursor,
            scrollback,
        })
    }

    pub const fn size(&self) -> TerminalSize {
        self.size
    }

    pub fn rows(&self) -> &[Vec<TerminalCell>] {
        &self.rows
    }

    pub const fn cursor(&self) -> CursorState {
        self.cursor
    }

    pub const fn scrollback(&self) -> ScrollbackInfo {
        self.scrollback
    }
}
