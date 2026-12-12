use std::collections::HashSet;

use nav_core::terminal::{
    CellAttributes, CellStyle, CellWidth, CursorPosition, CursorState, ScrollbackInfo, SessionId,
    SessionLifecycle, SessionState, TerminalCell, TerminalColor, TerminalError, TerminalErrorKind,
    TerminalEvent, TerminalInput, TerminalSize, TerminalSnapshot, TerminalSnapshotError,
};

#[test]
fn session_id_clone_preserves_identity_hash_and_new_ids_are_distinct() {
    let first = SessionId::new();
    let cloned = first.clone();
    let second = SessionId::new();
    let defaulted = SessionId::default();
    let mut ids = HashSet::new();
    ids.insert(first.clone());

    assert_eq!(first, cloned);
    assert_ne!(first, second);
    assert_ne!(first, defaulted);
    assert!(ids.contains(&cloned));
    assert!(!ids.contains(&second));
}

#[test]
fn session_lifecycle_accepts_start_running_and_exit_transitions() {
    let mut lifecycle = SessionLifecycle::new();

    assert_eq!(lifecycle.state(), SessionState::Starting);
    lifecycle.transition(SessionState::Running).unwrap();
    assert_eq!(lifecycle.state(), SessionState::Running);
    lifecycle
        .transition(SessionState::Exited { code: Some(0) })
        .unwrap();
    assert_eq!(lifecycle.state(), SessionState::Exited { code: Some(0) });
}

#[test]
fn session_lifecycle_can_fail_while_starting() {
    let mut lifecycle = SessionLifecycle::new();

    lifecycle.transition(SessionState::Failed).unwrap();

    assert_eq!(lifecycle.state(), SessionState::Failed);
}

#[test]
fn session_lifecycle_treats_duplicate_exit_notification_as_idempotent() {
    let mut lifecycle = SessionLifecycle::new();
    lifecycle.transition(SessionState::Running).unwrap();
    lifecycle
        .transition(SessionState::Exited { code: Some(7) })
        .unwrap();

    lifecycle
        .transition(SessionState::Exited { code: Some(7) })
        .unwrap();

    assert_eq!(lifecycle.state(), SessionState::Exited { code: Some(7) });
}

#[test]
fn session_lifecycle_rejects_conflicting_transition_after_exit() {
    let mut lifecycle = SessionLifecycle::new();
    lifecycle.transition(SessionState::Running).unwrap();
    lifecycle
        .transition(SessionState::Exited { code: Some(0) })
        .unwrap();

    let error = lifecycle.transition(SessionState::Failed).unwrap_err();

    assert_eq!(error.from(), SessionState::Exited { code: Some(0) });
    assert_eq!(error.to(), SessionState::Failed);
    assert_eq!(lifecycle.state(), SessionState::Exited { code: Some(0) });
}

#[test]
fn terminal_input_preserves_arbitrary_bytes() {
    let input = TerminalInput::new(vec![0x61, 0x00, 0xff]);

    assert_eq!(input.as_bytes(), &[0x61, 0x00, 0xff]);
    assert_eq!(input.len(), 3);
    assert!(!input.is_empty());
    assert_eq!(input.into_bytes(), vec![0x61, 0x00, 0xff]);
}

#[test]
fn terminal_event_carries_output_state_and_error_notifications() {
    let output_event = TerminalEvent::OutputAvailable;
    let state_event = TerminalEvent::StateChanged {
        state: SessionState::Running,
    };
    let error = TerminalError::new(TerminalErrorKind::Spawn, "shell could not be started");
    let error_event = TerminalEvent::Error(error.clone());

    assert_eq!(output_event, TerminalEvent::OutputAvailable);
    assert_eq!(
        state_event,
        TerminalEvent::StateChanged {
            state: SessionState::Running
        }
    );
    assert_eq!(error_event, TerminalEvent::Error(error.clone()));
    assert_eq!(error.kind(), TerminalErrorKind::Spawn);
    assert_eq!(error.message(), "shell could not be started");
}

#[test]
fn terminal_snapshot_preserves_grid_style_cursor_and_scrollback() {
    let size = TerminalSize::new(2, 1).unwrap();
    let style = CellStyle::new(
        TerminalColor::Indexed(2),
        TerminalColor::Default,
        CellAttributes::new(true, false, false, false),
    );
    let rows = vec![vec![
        TerminalCell::new("N", style, CellWidth::Single),
        TerminalCell::new("a", CellStyle::default(), CellWidth::Single),
    ]];
    let cursor = CursorState::new(CursorPosition::new(1, 0), true);
    let scrollback = ScrollbackInfo::new(100, 3);
    let snapshot = TerminalSnapshot::new(size, rows.clone(), cursor, scrollback).unwrap();

    assert_eq!(snapshot.size(), size);
    assert_eq!(snapshot.rows(), rows.as_slice());
    assert_eq!(snapshot.cursor(), cursor);
    assert_eq!(snapshot.scrollback(), scrollback);
    assert_eq!(
        snapshot.rows()[0][0].style().foreground(),
        TerminalColor::Indexed(2)
    );
    assert!(snapshot.rows()[0][0].style().attributes().is_bold());
}

#[test]
fn terminal_snapshot_preserves_wide_and_continuation_cell_widths() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![
        TerminalCell::new("界", CellStyle::default(), CellWidth::Wide),
        TerminalCell::new("", CellStyle::default(), CellWidth::Continuation),
    ]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let snapshot = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default()).unwrap();

    assert_eq!(snapshot.rows()[0][0].text(), "界");
    assert_eq!(snapshot.rows()[0][0].width(), CellWidth::Wide);
    assert_eq!(snapshot.rows()[0][1].width(), CellWidth::Continuation);
}

#[test]
fn terminal_snapshot_rejects_a_row_count_that_disagrees_with_dimensions() {
    let size = TerminalSize::new(2, 1).unwrap();
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, Vec::new(), cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::RowCountMismatch {
            expected: 1,
            actual: 0
        })
    );
}

#[test]
fn terminal_snapshot_rejects_a_row_with_the_wrong_column_count() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![TerminalCell::new(
        "x",
        CellStyle::default(),
        CellWidth::Single,
    )]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::ColumnCountMismatch {
            row: 0,
            expected: 2,
            actual: 1
        })
    );
}

#[test]
fn terminal_snapshot_rejects_a_cursor_outside_the_grid() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![
        TerminalCell::new("a", CellStyle::default(), CellWidth::Single),
        TerminalCell::new("b", CellStyle::default(), CellWidth::Single),
    ]];
    let cursor = CursorState::new(CursorPosition::new(2, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::CursorOutOfBounds { column: 2, row: 0 })
    );
}

#[test]
fn terminal_snapshot_rejects_scrollback_offset_beyond_available_history() {
    let size = TerminalSize::new(1, 1).unwrap();
    let rows = vec![vec![TerminalCell::new(
        "x",
        CellStyle::default(),
        CellWidth::Single,
    )]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::new(5, 6));

    assert_eq!(
        result,
        Err(TerminalSnapshotError::ScrollbackOffsetOutOfBounds {
            offset: 6,
            total_lines: 5
        })
    );
}

#[test]
fn terminal_event_reports_process_exit_code() {
    let event = TerminalEvent::Exited { code: Some(17) };

    assert_eq!(event, TerminalEvent::Exited { code: Some(17) });
}

#[test]
fn terminal_snapshot_rejects_wide_cell_without_continuation_cell() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![
        TerminalCell::new("界", CellStyle::default(), CellWidth::Wide),
        TerminalCell::new("x", CellStyle::default(), CellWidth::Single),
    ]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::InvalidCellWidth { row: 0, column: 0 })
    );
}

#[test]
fn terminal_snapshot_rejects_orphan_continuation_cell() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![
        TerminalCell::new("x", CellStyle::default(), CellWidth::Single),
        TerminalCell::new("", CellStyle::default(), CellWidth::Continuation),
    ]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::InvalidCellWidth { row: 0, column: 1 })
    );
}

#[test]
fn terminal_snapshot_rejects_wide_cell_without_text() {
    let size = TerminalSize::new(2, 1).unwrap();
    let rows = vec![vec![
        TerminalCell::new("", CellStyle::default(), CellWidth::Wide),
        TerminalCell::new("", CellStyle::default(), CellWidth::Continuation),
    ]];
    let cursor = CursorState::new(CursorPosition::new(0, 0), true);

    let result = TerminalSnapshot::new(size, rows, cursor, ScrollbackInfo::default());

    assert_eq!(
        result,
        Err(TerminalSnapshotError::InvalidCellWidth { row: 0, column: 0 })
    );
}
