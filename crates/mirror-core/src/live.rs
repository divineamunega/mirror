//! What is live on every output: the screen and how it looks.
//!
//! The shell sends every snapshot this machine emits to the NDI output and
//! saves it, so a restart comes back showing the same thing.

use serde::{Deserialize, Serialize};

use crate::machine::{Named, StateMachine, Transition, edge};
use crate::output_size::{OutputSize, SizeEvent};

/// One verse as it appears on screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slide {
    pub text: String,
    /// The reference line, e.g. "John 3:16 KJV".
    pub label: String,
}

/// What the screen shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Screen {
    /// The background, no text.
    Clear,
    Showing {
        slide: Slide,
    },
    /// Pure black, with what comes back when black is lifted. Choosing verses
    /// while black changes what comes back but never lifts black by accident.
    Black {
        resume: Resume,
    },
}

/// What a black screen returns to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Resume {
    Clear,
    Showing { slide: Slide },
}

impl From<Resume> for Screen {
    fn from(resume: Resume) -> Self {
        match resume {
            Resume::Clear => Self::Clear,
            Resume::Showing { slide } => Self::Showing { slide },
        }
    }
}

/// Whether the reference line is drawn under the verse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceLine {
    Shown,
    Hidden,
}

/// An sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Self = Self(0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Background {
    Solid {
        colour: Rgb,
    },
    /// Top to bottom.
    Gradient {
        top: Rgb,
        bottom: Rgb,
    },
}

/// Text size relative to the largest size that fits, 50% to 200%.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct TextScale(u16);

impl TextScale {
    pub const FULL: Self = Self(100);

    /// Clamps to the allowed range.
    #[must_use]
    pub fn clamped(percent: u16) -> Self {
        Self(percent.clamp(50, 200))
    }

    #[must_use]
    pub fn percent(self) -> u16 {
        self.0
    }
}

impl From<TextScale> for u16 {
    fn from(scale: TextScale) -> Self {
        scale.0
    }
}

impl TryFrom<u16> for TextScale {
    type Error = OutOfRange;

    fn try_from(percent: u16) -> Result<Self, Self::Error> {
        (50..=200)
            .contains(&percent)
            .then_some(Self(percent))
            .ok_or(OutOfRange)
    }
}

/// How much a background is darkened under the text, 0% to 90%.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Darken(u8);

impl Darken {
    pub const NONE: Self = Self(0);

    #[must_use]
    pub fn clamped(percent: u8) -> Self {
        Self(percent.min(90))
    }

    #[must_use]
    pub fn percent(self) -> u8 {
        self.0
    }
}

impl From<Darken> for u8 {
    fn from(darken: Darken) -> Self {
        darken.0
    }
}

impl TryFrom<u8> for Darken {
    type Error = OutOfRange;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        (percent <= 90).then_some(Self(percent)).ok_or(OutOfRange)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("value out of range")]
pub struct OutOfRange;

/// How the live screen looks, whatever it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    pub scale: TextScale,
    pub reference: ReferenceLine,
    pub background: Background,
    pub darken: Darken,
    pub text: Rgb,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            scale: TextScale::FULL,
            reference: ReferenceLine::Shown,
            background: Background::Solid { colour: Rgb::BLACK },
            darken: Darken::NONE,
            text: Rgb::WHITE,
        }
    }
}

/// Counts published changes. It only ever grows, across restarts too, so an
/// output can always tell a newer snapshot from an older one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Revision(pub u64);

/// Everything every output needs to draw the live screen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    pub revision: Revision,
    pub screen: Screen,
    pub look: Look,
    /// Saves from before the size could be chosen have none: the default.
    #[serde(default)]
    pub size: OutputSize,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            revision: Revision::default(),
            screen: Screen::Clear,
            look: Look::default(),
            size: OutputSize::default(),
        }
    }
}

/// What the operator does to the live screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Show(Slide),
    Clear,
    ToggleBlack,
    Restyle(Look),
    /// Changes the frame size. What's on screen stays on screen.
    Resize(SizeEvent),
}

impl Named for Command {
    fn name(&self) -> &'static str {
        match self {
            Self::Show(_) => "show",
            Self::Clear => "clear",
            Self::ToggleBlack => "toggle black",
            Self::Restyle(_) => "restyle",
            Self::Resize(_) => "resize",
        }
    }
}

/// The shell sends a published snapshot to every output and saves it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub enum LiveEffect {
    Publish(Live),
}

impl Live {
    /// Applies a command. A command that changes nothing publishes nothing.
    #[must_use = "the next state replaces this one"]
    pub fn step(self, command: Command) -> (Self, Option<LiveEffect>) {
        let mut next = self.clone();
        match command {
            Command::Show(slide) => {
                next.screen = match &self.screen {
                    Screen::Clear | Screen::Showing { .. } => Screen::Showing { slide },
                    Screen::Black { .. } => Screen::Black {
                        resume: Resume::Showing { slide },
                    },
                };
            }
            Command::Clear => {
                next.screen = match &self.screen {
                    Screen::Clear | Screen::Showing { .. } => Screen::Clear,
                    Screen::Black { .. } => Screen::Black {
                        resume: Resume::Clear,
                    },
                };
            }
            Command::ToggleBlack => {
                next.screen = match &self.screen {
                    Screen::Black { resume } => resume.clone().into(),
                    Screen::Clear => Screen::Black {
                        resume: Resume::Clear,
                    },
                    Screen::Showing { slide } => Screen::Black {
                        resume: Resume::Showing {
                            slide: slide.clone(),
                        },
                    },
                };
            }
            Command::Restyle(look) => next.look = look,
            Command::Resize(event) => next.size = self.size.step(event),
        }
        if next == self {
            return (self, None);
        }
        next.revision = Revision(self.revision.0.saturating_add(1));
        (next.clone(), Some(LiveEffect::Publish(next)))
    }
}

impl StateMachine for Live {
    const NAME: &'static str = "Live screen";
    const PURPOSE: &'static str =
        "What every output shows. Black is only ever lifted by toggling it.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("clear", "show", "showing"),
        edge("clear", "toggle black", "black"),
        edge("clear", "restyle", "clear"),
        edge("clear", "resize", "clear"),
        edge("showing", "show", "showing"),
        edge("showing", "clear", "clear"),
        edge("showing", "toggle black", "black"),
        edge("showing", "restyle", "showing"),
        edge("showing", "resize", "showing"),
        edge("black", "show", "black"),
        edge("black", "clear", "black"),
        edge("black", "toggle black", "clear"),
        edge("black", "toggle black", "showing"),
        edge("black", "restyle", "black"),
        edge("black", "resize", "black"),
    ];
    type Event = Command;

    fn state_name(&self) -> &'static str {
        match self.screen {
            Screen::Clear => "clear",
            Screen::Showing { .. } => "showing",
            Screen::Black { .. } => "black",
        }
    }
}
