//! Keeping an output (NDI) running through failures.
//!
//! During a service an output must never stay down for good: a transient
//! failure is retried with a capped backoff, forever. Only a missing runtime
//! (NDI not installed) waits for the operator, and only the operator
//! switches it off.

use serde::Serialize;

use crate::machine::{Millis, Named, StateMachine, Transition, edge};
use crate::setup::Switch;

/// The first retry waits this long; each further failure doubles it.
pub const FIRST_RETRY_MS: u64 = 250;
/// No retry waits longer than this.
pub const MAX_RETRY_MS: u64 = 8_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Link {
    /// The shell is starting the output.
    Starting {
        attempt: u32,
    },
    Running,
    /// Waiting before the next attempt.
    Backoff {
        attempt: u32,
        until: Millis,
        reason: String,
    },
    /// The output can't run on this machine until the operator acts.
    Unavailable {
        reason: String,
    },
    /// Switched off by the operator: nothing is sent, and nothing retries.
    Off,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkEvent {
    Started,
    Failed {
        reason: String,
        now: Millis,
    },
    /// The runtime the output needs isn't installed.
    Missing {
        reason: String,
    },
    Tick(Millis),
    /// The operator asks to try again.
    Retry,
    SwitchOn,
    SwitchOff,
}

impl Named for LinkEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Failed { .. } => "failed",
            Self::Missing { .. } => "missing",
            Self::Tick(_) => "tick",
            Self::Retry => "retry",
            Self::SwitchOn => "switch on",
            Self::SwitchOff => "switch off",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum LinkEffect {
    /// Start (or restart) the output.
    Start,
    /// Stop the output, so receivers no longer see it.
    Stop,
}

impl Default for Link {
    fn default() -> Self {
        Self::Starting { attempt: 0 }
    }
}

impl Link {
    /// The state to begin in, along with the effect that starts the output
    /// if it's switched on.
    #[must_use = "the effect must be carried out"]
    pub fn begin(switch: Switch) -> (Self, Option<LinkEffect>) {
        match switch {
            Switch::On => (Self::default(), Some(LinkEffect::Start)),
            Switch::Off => (Self::Off, None),
        }
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: LinkEvent) -> (Self, Option<LinkEffect>) {
        match (self, event) {
            (Self::Starting { .. }, LinkEvent::Started) => (Self::Running, None),
            (Self::Starting { attempt }, LinkEvent::Failed { reason, now }) => {
                (backoff(attempt.saturating_add(1), now, reason), None)
            }
            (Self::Running, LinkEvent::Failed { reason, now }) => (backoff(1, now, reason), None),
            (Self::Backoff { attempt, until, .. }, LinkEvent::Tick(now)) if now >= until => {
                (Self::Starting { attempt }, Some(LinkEffect::Start))
            }
            (
                Self::Starting { .. }
                | Self::Running
                | Self::Backoff { .. }
                | Self::Unavailable { .. },
                LinkEvent::Missing { reason },
            ) => (Self::Unavailable { reason }, None),
            (Self::Unavailable { .. }, LinkEvent::Retry) | (Self::Off, LinkEvent::SwitchOn) => {
                (Self::default(), Some(LinkEffect::Start))
            }
            (
                Self::Starting { .. }
                | Self::Running
                | Self::Backoff { .. }
                | Self::Unavailable { .. },
                LinkEvent::SwitchOff,
            ) => (Self::Off, Some(LinkEffect::Stop)),
            // Nothing to do: already running, already starting, still waiting,
            // waiting for the operator, or switched off.
            (
                state @ (Self::Starting { .. }
                | Self::Running
                | Self::Backoff { .. }
                | Self::Unavailable { .. }),
                LinkEvent::Started | LinkEvent::Tick(_) | LinkEvent::Retry | LinkEvent::SwitchOn,
            )
            | (
                state @ (Self::Backoff { .. } | Self::Unavailable { .. }),
                LinkEvent::Failed { .. },
            )
            | (
                state @ Self::Off,
                LinkEvent::Started
                | LinkEvent::Failed { .. }
                | LinkEvent::Missing { .. }
                | LinkEvent::Tick(_)
                | LinkEvent::Retry
                | LinkEvent::SwitchOff,
            ) => (state, None),
        }
    }

    /// When the shell should next send a tick, if anything is waiting.
    #[must_use]
    pub fn wake_at(&self) -> Option<Millis> {
        match self {
            Self::Backoff { until, .. } => Some(*until),
            Self::Starting { .. } | Self::Running | Self::Unavailable { .. } | Self::Off => None,
        }
    }
}

/// The wait before attempt `attempt`: 250 ms, 500 ms, 1 s, … capped at 8 s.
#[must_use]
pub fn retry_delay(attempt: u32) -> u64 {
    let doublings = attempt.saturating_sub(1).min(16);
    FIRST_RETRY_MS
        .saturating_mul(1 << doublings)
        .min(MAX_RETRY_MS)
}

fn backoff(attempt: u32, now: Millis, reason: String) -> Link {
    Link::Backoff {
        attempt,
        until: now.plus(retry_delay(attempt)),
        reason,
    }
}

impl StateMachine for Link {
    const NAME: &'static str = "Output link";
    const PURPOSE: &'static str = "Keeps an output running: failures retry forever with a capped backoff, until the operator switches it off.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("starting", "started", "running"),
        edge("starting", "failed", "backoff"),
        edge("starting", "missing", "unavailable"),
        edge("running", "failed", "backoff"),
        edge("running", "missing", "unavailable"),
        edge("backoff", "tick", "starting"),
        edge("backoff", "missing", "unavailable"),
        edge("unavailable", "missing", "unavailable"),
        edge("unavailable", "retry", "starting"),
        edge("starting", "switch off", "off"),
        edge("running", "switch off", "off"),
        edge("backoff", "switch off", "off"),
        edge("unavailable", "switch off", "off"),
        edge("off", "switch on", "starting"),
    ];
    type Event = LinkEvent;

    fn state_name(&self) -> &'static str {
        match self {
            Self::Starting { .. } => "starting",
            Self::Running => "running",
            Self::Backoff { .. } => "backoff",
            Self::Unavailable { .. } => "unavailable",
            Self::Off => "off",
        }
    }
}
