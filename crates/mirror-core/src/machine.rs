//! What every state machine in Mirror declares about itself.
//!
//! Each machine lists its transitions as data. A test drives the real `step`
//! function through every listed transition and fails on any transition that
//! is missing from the table, so the table (and the diagram generated from it
//! by `cargo xtask diagrams`) can't drift from the code.

use serde::{Deserialize, Serialize};

/// One edge of a state machine: in state `from`, event `on` leads to `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Transition {
    pub from: &'static str,
    pub on: &'static str,
    pub to: &'static str,
}

/// Shorthand for building transition tables.
#[must_use]
pub const fn edge(from: &'static str, on: &'static str, to: &'static str) -> Transition {
    Transition { from, on, to }
}

/// A machine's documented shape.
pub trait StateMachine {
    /// Shown as the diagram's title.
    const NAME: &'static str;
    /// One sentence on what the machine decides.
    const PURPOSE: &'static str;
    /// Every transition the machine can make.
    const TRANSITIONS: &'static [Transition];
    type Event: Named;

    /// The name of the current state, as used in `TRANSITIONS`.
    fn state_name(&self) -> &'static str;
}

/// Events (and states) name themselves for transition tables and logs.
pub trait Named {
    fn name(&self) -> &'static str;
}

/// Milliseconds on a monotonic clock. Machines never read the clock: the
/// shell passes the time in, which keeps every machine deterministic.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Millis(pub u64);

impl Millis {
    #[must_use]
    pub fn plus(self, millis: u64) -> Self {
        Self(self.0.saturating_add(millis))
    }

    #[must_use]
    pub fn since(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}
