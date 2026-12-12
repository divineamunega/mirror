//! The operator's side of Mirror as one pure value: the navigator feeds the
//! live screen. The shell turns operator input and lookup replies into
//! [`Input`]s and carries out the [`Output`]s.

use crate::live::{Command, Live, LiveEffect, Look};
use crate::navigator::{
    Chapter, ChapterWanted, LookupError, NavEffect, NavEvent, Navigator, RequestId,
};
use crate::output_size::SizeEvent;
use crate::setup::{Setup, SetupEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Search(String),
    UseVersion(String),
    Next,
    Previous,
    Select(usize),
    Clear,
    ToggleBlack,
    Restyle(Look),
    Resize(SizeEvent),
    /// Switches an output on or off. Live stays as it is.
    Setup(SetupEvent),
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engine {
    navigator: Navigator,
    live: Live,
    setup: Setup,
}

impl Engine {
    /// Starts from a saved live snapshot and setup (or the defaults), so a
    /// restart comes back showing what was live, on the same outputs.
    #[must_use]
    pub fn new(live: Live, setup: Setup, version: String) -> Self {
        Self {
            navigator: Navigator::new(version),
            live,
            setup,
        }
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
    pub fn step(self, input: Input) -> (Self, Vec<Output>) {
        let Self {
            navigator,
            live,
            setup,
        } = self;
        let mut outputs = Vec::new();
        let nav_event = match input {
            Input::Search(query) => NavEvent::Search(query),
            Input::UseVersion(version) => NavEvent::UseVersion(version),
            Input::Next => NavEvent::Next,
            Input::Previous => NavEvent::Previous,
            Input::Select(index) => NavEvent::Select(index),
            Input::Found { request, result } => NavEvent::Found { request, result },
            Input::Setup(event) => {
                let next = setup.step(event);
                let outputs = (next != setup).then_some(Output::Setup(next));
                return (
                    Self {
                        navigator,
                        live,
                        setup: next,
                    },
                    outputs.into_iter().collect(),
                );
            }
            Input::Clear => return Self::command(navigator, live, setup, Command::Clear),
            Input::ToggleBlack => {
                return Self::command(navigator, live, setup, Command::ToggleBlack);
            }
            Input::Restyle(look) => {
                return Self::command(navigator, live, setup, Command::Restyle(look));
            }
            Input::Resize(event) => {
                return Self::command(navigator, live, setup, Command::Resize(event));
            }
        };
        let (navigator, nav_effects) = navigator.step(nav_event);
        let mut live = live;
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
                    let (next, published) = live.step(Command::Show(slide));
                    live = next;
                    outputs.extend(
                        published.map(|LiveEffect::Publish(snapshot)| Output::Publish(snapshot)),
                    );
                }
            }
        }
        (
            Self {
                navigator,
                live,
                setup,
            },
            outputs,
        )
    }

    fn command(
        navigator: Navigator,
        live: Live,
        setup: Setup,
        command: Command,
    ) -> (Self, Vec<Output>) {
        let (live, published) = live.step(command);
        let outputs = published
            .map(|LiveEffect::Publish(snapshot)| Output::Publish(snapshot))
            .into_iter()
            .collect();
        (
            Self {
                navigator,
                live,
                setup,
            },
            outputs,
        )
    }
}
