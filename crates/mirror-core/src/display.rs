//! Where the Display output shows live: a monitor the operator picks, filled
//! edge to edge. Never the operator's own monitor: Mirror never picks one
//! itself, and while the chosen monitor is missing, or Mirror's own window
//! is on it, the Display waits and comes back on its own.

use serde::{Deserialize, Serialize};

use crate::layout::Size;
use crate::machine::{Named, StateMachine, Transition, edge};
use crate::setup::Switch;

/// A monitor as the operator picked it. Remembered by name and position, so
/// the same one is found again after a restart, even with two identical
/// projectors.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MonitorId {
    /// What the system calls it, such as "HDMI-1".
    pub name: String,
    /// Its top-left corner on the desktop, in pixels.
    pub x: i32,
    pub y: i32,
}

/// A connected monitor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub id: MonitorId,
    /// Its resolution: the Display draws at exactly this size.
    pub size: Size,
}

/// What the shell sees: every connected monitor, and the one Mirror's own
/// window is on (if it can tell).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Monitors {
    pub all: Vec<Monitor>,
    pub operator: Option<MonitorId>,
}

impl Monitors {
    /// The connected monitor `chosen` names: the one with its name and
    /// position, or else the only one with its name (it was moved).
    #[must_use]
    pub fn find(&self, chosen: &MonitorId) -> Option<&Monitor> {
        let exact = self.all.iter().find(|monitor| monitor.id == *chosen);
        exact.or_else(|| {
            let mut named = self
                .all
                .iter()
                .filter(|monitor| monitor.id.name == chosen.name);
            match (named.next(), named.next()) {
                (Some(only), None) => Some(only),
                (Some(_), Some(_)) | (None, _) => None,
            }
        })
    }

    /// Whether `monitor` is the one Mirror's window is on.
    #[must_use]
    pub fn is_operators_monitor(&self, monitor: &MonitorId) -> bool {
        self.operator.as_ref() == Some(monitor)
    }
}

/// Why the Display isn't showing, though it's switched on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    /// The operator hasn't picked a monitor.
    NoMonitor,
    /// The monitor picked isn't connected.
    Disconnected,
    /// Mirror's own window is on the monitor picked.
    OperatorsMonitor,
    /// Mirror can't tell which monitor its own window is on, so it can't be
    /// sure the Display wouldn't cover it.
    Unsure,
}

/// What the Display is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Switched off by the operator.
    Off,
    /// Switched on, but nowhere safe to show.
    Waiting(Wait),
    /// Filling this monitor.
    Showing(Monitor),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Display {
    switch: Switch,
    chosen: Option<MonitorId>,
    monitors: Monitors,
    place: Place,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DisplayEvent {
    /// The operator switched the Display on or off.
    Switch(Switch),
    /// The operator picked a monitor.
    Choose(MonitorId),
    /// The shell saw the monitors change, or Mirror's window move.
    Monitors(Monitors),
}

impl Named for DisplayEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Switch(Switch::On) => "switch on",
            Self::Switch(Switch::Off) => "switch off",
            Self::Choose(_) => "choose",
            Self::Monitors(_) => "monitors",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum DisplayEffect {
    /// Fill this monitor, drawn at its resolution, moving off any other.
    Show(Monitor),
    /// Take the Display's window away.
    Hide,
}

impl Display {
    /// Starts with no monitors seen: it waits until the shell reports them.
    #[must_use]
    pub fn new(switch: Switch, chosen: Option<MonitorId>) -> Self {
        let monitors = Monitors::default();
        let place = place(switch, chosen.as_ref(), &monitors);
        Self {
            switch,
            chosen,
            monitors,
            place,
        }
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(mut self, event: DisplayEvent) -> (Self, Option<DisplayEffect>) {
        match event {
            DisplayEvent::Switch(switch) => self.switch = switch,
            DisplayEvent::Choose(chosen) => self.chosen = Some(chosen),
            DisplayEvent::Monitors(monitors) => self.monitors = monitors,
        }
        let next = place(self.switch, self.chosen.as_ref(), &self.monitors);
        let effect = match (&self.place, &next) {
            (Place::Showing(was), Place::Showing(now)) if was == now => None,
            (Place::Off | Place::Waiting(_) | Place::Showing(_), Place::Showing(now)) => {
                Some(DisplayEffect::Show(now.clone()))
            }
            (Place::Showing(_), Place::Off | Place::Waiting(_)) => Some(DisplayEffect::Hide),
            (Place::Off | Place::Waiting(_), Place::Off | Place::Waiting(_)) => None,
        };
        self.place = next;
        (self, effect)
    }

    #[must_use]
    pub fn place(&self) -> &Place {
        &self.place
    }

    /// The monitors the shell last saw.
    #[must_use]
    pub fn monitors(&self) -> &Monitors {
        &self.monitors
    }

    /// The monitor the operator picked, if any.
    #[must_use]
    pub fn chosen(&self) -> Option<&MonitorId> {
        self.chosen.as_ref()
    }
}

/// Where the Display belongs: on the chosen monitor if it's connected and
/// certainly not the operator's.
fn place(switch: Switch, chosen: Option<&MonitorId>, monitors: &Monitors) -> Place {
    if switch == Switch::Off {
        return Place::Off;
    }
    let Some(chosen) = chosen else {
        return Place::Waiting(Wait::NoMonitor);
    };
    let Some(monitor) = monitors.find(chosen) else {
        return Place::Waiting(Wait::Disconnected);
    };
    match &monitors.operator {
        None => Place::Waiting(Wait::Unsure),
        Some(operator) if *operator == monitor.id => Place::Waiting(Wait::OperatorsMonitor),
        Some(_) => Place::Showing(monitor.clone()),
    }
}

impl StateMachine for Display {
    const NAME: &'static str = "Display";
    const PURPOSE: &'static str = "Fills the monitor the operator picked, never their own: it waits while that monitor is missing or Mirror's window is on it.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("off", "switch on", "waiting"),
        edge("off", "switch on", "showing"),
        edge("off", "choose", "off"),
        edge("off", "monitors", "off"),
        edge("waiting", "switch off", "off"),
        edge("waiting", "choose", "waiting"),
        edge("waiting", "choose", "showing"),
        edge("waiting", "monitors", "waiting"),
        edge("waiting", "monitors", "showing"),
        edge("showing", "switch off", "off"),
        edge("showing", "choose", "showing"),
        edge("showing", "choose", "waiting"),
        edge("showing", "monitors", "showing"),
        edge("showing", "monitors", "waiting"),
    ];
    type Event = DisplayEvent;

    fn state_name(&self) -> &'static str {
        match self.place {
            Place::Off => "off",
            Place::Waiting(_) => "waiting",
            Place::Showing(_) => "showing",
        }
    }
}
