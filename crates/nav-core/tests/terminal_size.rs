use nav_core::terminal::{TerminalSize, TerminalSizeError};

#[test]
fn terminal_size_accepts_non_zero_dimensions() {
    let size = TerminalSize::new(80, 24).unwrap();

    assert_eq!(size.columns(), 80);
    assert_eq!(size.rows(), 24);
}

#[test]
fn terminal_size_rejects_zero_columns() {
    assert_eq!(
        TerminalSize::new(0, 24),
        Err(TerminalSizeError::ZeroColumns)
    );
}

#[test]
fn terminal_size_rejects_zero_rows() {
    assert_eq!(TerminalSize::new(80, 0), Err(TerminalSizeError::ZeroRows));
}

#[test]
fn terminal_size_accepts_maximum_dimensions() {
    let size = TerminalSize::new(u16::MAX, u16::MAX).unwrap();

    assert_eq!(size.columns(), u16::MAX);
    assert_eq!(size.rows(), u16::MAX);
}
