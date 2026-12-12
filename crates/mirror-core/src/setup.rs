//! Which outputs the operator has switched on, and the monitor the Display
//! fills. Setup isn't part of live: it's chosen before a service, saved on
//! its own, and never changes what's on screen.

use serde::{Deserialize, Serialize};

use crate::display::MonitorId;
use crate::machine::{Named, StateMachine, Transition, edge};

/// Whether an output is in use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Switch {
    #[default]
    On,
    Off,
}

impl Switch {
    /// For outputs that start switched off.
    #[must_use]
    pub const fn off() -> Self {
        Self::Off
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    /// The NDI source OBS reads. On unless the operator switches it off.
    #[serde(default)]
    pub ndi: Switch,
    /// A monitor Mirror fills itself. Off until the operator switches it on.
    #[serde(default = "Switch::off")]
    pub display: Switch,
    /// The monitor the Display fills. Mirror never picks one itself.
    #[serde(default)]
    pub monitor: Option<MonitorId>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            ndi: Switch::On,
            display: Switch::Off,
            monitor: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetupEvent {
    SwitchNdi(Switch),
    SwitchDisplay(Switch),
    ChooseMonitor(MonitorId),
}

impl Named for SetupEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::SwitchNdi(_) => "switch ndi",
            Self::SwitchDisplay(_) => "switch display",
            Self::ChooseMonitor(_) => "choose monitor",
        }
    }
}

impl Setup {
    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: SetupEvent) -> Self {
        match event {
            SetupEvent::SwitchNdi(ndi) => Self { ndi, ..self },
            SetupEvent::SwitchDisplay(display) => Self { display, ..self },
            SetupEvent::ChooseMonitor(monitor) => Self {
                monitor: Some(monitor),
                ..self
            },
        }
    }
}

impl StateMachine for Setup {
    const NAME: &'static str = "Setup";
    const PURPOSE: &'static str = "Which outputs are on, and the Display's monitor. Saved apart from live, and never changes what's on screen.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("ndi only", "switch ndi", "neither"),
        edge("neither", "switch ndi", "ndi only"),
        edge("display only", "switch ndi", "both"),
        edge("both", "switch ndi", "display only"),
        edge("ndi only", "switch display", "both"),
        edge("both", "switch display", "ndi only"),
        edge("neither", "switch display", "display only"),
        edge("display only", "switch display", "neither"),
        edge("ndi only", "choose monitor", "ndi only"),
        edge("display only", "choose monitor", "display only"),
        edge("both", "choose monitor", "both"),
        edge("neither", "choose monitor", "neither"),
    ];
    type Event = SetupEvent;

    fn state_name(&self) -> &'static str {
        match (self.ndi, self.display) {
            (Switch::On, Switch::Off) => "ndi only",
            (Switch::Off, Switch::On) => "display only",
            (Switch::On, Switch::On) => "both",
            (Switch::Off, Switch::Off) => "neither",
        }
    }
}
