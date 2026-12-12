use std::error::Error;
use std::fmt;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(NonZeroU64);

impl SessionId {
    pub fn new() -> Self {
        let value = NEXT_SESSION_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current.checked_add(1)
            })
            .expect("the process exhausted its terminal session identifiers");

        Self(NonZeroU64::new(value).expect("session identifiers start at one"))
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Starting,
    Running,
    Exited { code: Option<i32> },
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionLifecycle {
    state: SessionState,
}

impl SessionLifecycle {
    pub const fn new() -> Self {
        Self {
            state: SessionState::Starting,
        }
    }

    pub const fn state(&self) -> SessionState {
        self.state
    }

    pub fn transition(&mut self, next: SessionState) -> Result<(), SessionTransitionError> {
        if self.state == next {
            return Ok(());
        }

        let is_valid = matches!(
            (self.state, next),
            (SessionState::Starting, SessionState::Running)
                | (SessionState::Starting, SessionState::Failed)
                | (SessionState::Running, SessionState::Exited { .. })
                | (SessionState::Running, SessionState::Failed)
        );

        if !is_valid {
            return Err(SessionTransitionError {
                from: self.state,
                to: next,
            });
        }

        self.state = next;
        Ok(())
    }
}

impl Default for SessionLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SessionTransitionError {
    from: SessionState,
    to: SessionState,
}

impl SessionTransitionError {
    pub const fn from(self) -> SessionState {
        self.from
    }

    pub const fn to(self) -> SessionState {
        self.to
    }
}

impl fmt::Display for SessionTransitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid terminal session transition from {:?} to {:?}",
            self.from, self.to
        )
    }
}

impl Error for SessionTransitionError {}
