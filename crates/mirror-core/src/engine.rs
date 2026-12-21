//! The operator's side of Mirror as one pure value: the navigator feeds the
//! live screen, and the setup decides where the Display goes. The shell
//! turns operator input, monitors and lookup replies into [`Input`]s and
//! carries out the [`Output`]s.

use crate::display::{Display, DisplayEffect, DisplayEvent, Monitors};
use crate::history::{History, HistoryEvent};
use crate::live::{Command, Live, LiveEffect, Look, Screen};
use crate::navigator::verse_label;
use crate::navigator::{
    Chapter, ChapterWanted, LookupError, NavEffect, NavEvent, Navigator, RequestId,
};
use crate::output_size::SizeEvent;
use crate::reference::Reference;
use crate::setup::{Setup, SetupEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Search(String),
    /// Looks up a history entry again, newest first from 0. A number with
    /// nothing behind it does nothing.
    Recall(usize),
    /// Empties history. Live stays as it is.
    ClearHistory,
    UseVersion(String),
    Next,
    Previous,
    Select(usize),
    Clear,
    ToggleBlack,
    Restyle(Look),
    Resize(SizeEvent),
    /// Switches an output on or off, or picks the Display's monitor. Live
    /// stays as it is.
    Setup(SetupEvent),
    /// The shell saw the monitors change, or Mirror's window move between
    /// them. Live stays as it is.
    Monitors(Monitors),
    Found {
        request: RequestId,
        result: Result<Chapter, LookupError>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum Output {
    /// Read a chapter and reply with [`Input::Found`].
    Lookup {
        request: RequestId,
        version: String,
        book: crate::book::Book,
        chapter: ChapterWanted,
    },
    /// Save this snapshot and send it to every output.
    Publish(Live),
    /// Save this setup and switch the outputs to match.
    Setup(Setup),
    /// Show the Display on a monitor, or take it away.
    Display(DisplayEffect),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engine {
    navigator: Navigator,
    live: Live,
    setup: Setup,
    display: Display,
    history: History,
}

impl Engine {
    /// Starts from a saved live snapshot, setup and history (or the
    /// defaults), so a restart comes back showing what was live, on the same
    /// outputs. The Display waits until the shell reports the monitors.
    #[must_use]
    pub fn new(live: Live, setup: Setup, history: History, version: String) -> Self {
        Self {
            navigator: Navigator::new(version),
            live,
            display: Display::new(setup.display, setup.monitor.clone()),
            setup,
            history,
        }
    }

    /// Whether a reference's verse is the one on screen now. Black and clear
    /// show no verse, so nothing is.
    #[must_use]
    pub fn is_live(&self, reference: Reference) -> bool {
        let Screen::Showing { slide } = &self.live.screen else {
            return false;
        };
        let verse = verse_label(reference.book(), reference.chapter(), reference.verse());
        slide
            .label
            .strip_prefix(&verse)
            .is_some_and(|version| version.starts_with(' '))
    }

    /// The shell saves it whenever it changes, alongside live.
    #[must_use]
    pub fn history(&self) -> &History {
        &self.history
    }

    #[must_use]
    pub fn display(&self) -> &Display {
        &self.display
    }

    #[must_use]
    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    #[must_use]
    pub fn live(&self) -> &Live {
        &self.live
    }

    #[must_use]
    pub fn navigator(&self) -> &Navigator {
        &self.navigator
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(mut self, input: Input) -> (Self, Vec<Output>) {
        let nav_event = match input {
            Input::Search(query) => NavEvent::Search(query),
            Input::Recall(index) => match self.history.entries().get(index) {
                Some(reference) => NavEvent::Recall(*reference),
                None => return (self, vec![]),
            },
            Input::ClearHistory => {
                self.history = self.history.step(HistoryEvent::Clear);
                return (self, vec![]);
            }
            Input::UseVersion(version) => NavEvent::UseVersion(version),
            Input::Next => NavEvent::Next,
            Input::Previous => NavEvent::Previous,
            Input::Select(index) => NavEvent::Select(index),
            Input::Found { request, result } => NavEvent::Found { request, result },
            Input::Setup(event) => return self.set_up(event),
            Input::Monitors(monitors) => {
                let effect = self.display_step(DisplayEvent::Monitors(monitors));
                return (self, effect.into_iter().collect());
            }
            Input::Clear => return self.command(Command::Clear),
            Input::ToggleBlack => return self.command(Command::ToggleBlack),
            Input::Restyle(look) => return self.command(Command::Restyle(look)),
            Input::Resize(event) => return self.command(Command::Resize(event)),
        };
        let (navigator, nav_effects) = self.navigator.step(nav_event);
        self.navigator = navigator;
        let mut outputs = Vec::new();
        for effect in nav_effects {
            match effect {
                NavEffect::Lookup {
                    request,
                    version,
                    book,
                    chapter,
                } => outputs.push(Output::Lookup {
                    request,
                    version,
                    book,
                    chapter,
                }),
                NavEffect::Present(slide) => {
                    let (engine, published) = self.command(Command::Show(slide));
                    self = engine;
                    outputs.extend(published);
                }
                NavEffect::LookedUp(reference) => {
                    self.history = self.history.step(HistoryEvent::Record(reference));
                }
            }
        }
        (self, outputs)
    }

    fn set_up(mut self, event: SetupEvent) -> (Self, Vec<Output>) {
        let display = match &event {
            SetupEvent::SwitchNdi(_) => None,
            SetupEvent::SwitchDisplay(switch) => Some(DisplayEvent::Switch(*switch)),
            SetupEvent::ChooseMonitor(monitor) => Some(DisplayEvent::Choose(monitor.clone())),
        };
        let next = self.setup.clone().step(event);
        let mut outputs = Vec::new();
        if next != self.setup {
            outputs.push(Output::Setup(next.clone()));
        }
        self.setup = next;
        if let Some(event) = display {
            outputs.extend(self.display_step(event));
        }
        (self, outputs)
    }

    fn display_step(&mut self, event: DisplayEvent) -> Option<Output> {
        let (display, effect) = self.display.clone().step(event);
        self.display = display;
        effect.map(Output::Display)
    }

    fn command(mut self, command: Command) -> (Self, Vec<Output>) {
        let (live, published) = self.live.step(command);
        self.live = live;
        let outputs = published
            .map(|LiveEffect::Publish(snapshot)| Output::Publish(snapshot))
            .into_iter()
            .collect();
        (self, outputs)
    }
}
