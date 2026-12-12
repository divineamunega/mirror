//! Which outputs the operator has switched on. Setup isn't part of live: it's
//! chosen before a service, saved on its own, and never changes what's on
//! screen.

use serde::{Deserialize, Serialize};

use crate::machine::{Named, StateMachine, Transition, edge};

/// Whether an output is in use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Switch {
    #[default]
    On,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// The NDI source OBS reads. On unless the operator switches it off.
    #[serde(default)]
    pub ndi: Switch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupEvent {
    SwitchNdi(Switch),
}

impl Named for SetupEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::SwitchNdi(_) => "switch ndi",
        }
    }
}

impl Setup {
    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: SetupEvent) -> Self {
        match event {
            SetupEvent::SwitchNdi(ndi) => Self { ndi },
        }
    }
}

impl StateMachine for Setup {
    const NAME: &'static str = "Setup";
    const PURPOSE: &'static str =
        "Which outputs are on. Saved apart from live, and never changes what's on screen.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("ndi on", "switch ndi", "ndi off"),
        edge("ndi off", "switch ndi", "ndi on"),
    ];
    type Event = SetupEvent;

    fn state_name(&self) -> &'static str {
        match self.ndi {
            Switch::On => "ndi on",
            Switch::Off => "ndi off",
        }
    }
}
