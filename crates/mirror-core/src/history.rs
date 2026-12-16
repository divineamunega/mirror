//! The references the operator looked up, newest first, so a verse the
//! preacher comes back to is a keystroke away. Arrowing through verses adds
//! nothing: only a reference the operator typed, and that was found.

use serde::{Deserialize, Serialize};

use crate::machine::{Named, StateMachine, Transition, edge};
use crate::reference::Reference;

/// How many references history keeps: few enough to recall each by a
/// single number key.
pub const KEPT: usize = 9;

/// At most [`KEPT`] references, newest first, none twice. A save that breaks
/// either rule is put right as it loads.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<Reference>", into = "Vec<Reference>")]
pub struct History {
    entries: Vec<Reference>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryEvent {
    /// A reference the operator typed was found.
    Record(Reference),
}

impl Named for HistoryEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Record(_) => "record",
        }
    }
}

impl History {
    /// Newest first.
    #[must_use]
    pub fn entries(&self) -> &[Reference] {
        &self.entries
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(mut self, event: HistoryEvent) -> Self {
        match event {
            HistoryEvent::Record(reference) => {
                self.entries.retain(|entry| *entry != reference);
                self.entries.insert(0, reference);
                self.entries.truncate(KEPT);
            }
        }
        self
    }
}

impl From<Vec<Reference>> for History {
    fn from(saved: Vec<Reference>) -> Self {
        saved
            .into_iter()
            .rev()
            .fold(Self::default(), |history, reference| {
                history.step(HistoryEvent::Record(reference))
            })
    }
}

impl From<History> for Vec<Reference> {
    fn from(history: History) -> Self {
        history.entries
    }
}

impl StateMachine for History {
    const NAME: &'static str = "History";
    const PURPOSE: &'static str = "The references the operator looked up, newest first. Only a reference the operator typed, and that was found, is recorded; the oldest drops off past nine.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("empty", "record", "some"),
        edge("some", "record", "some"),
        edge("some", "record", "full"),
        edge("full", "record", "full"),
    ];
    type Event = HistoryEvent;

    fn state_name(&self) -> &'static str {
        match self.entries.len() {
            0 => "empty",
            KEPT.. => "full",
            _ => "some",
        }
    }
}
