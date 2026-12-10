//! How big the frames sent to OBS are.
//!
//! Text is sharpest when OBS shows each frame at 1:1, so the default follows
//! the primary screen: OBS sets its canvas to that screen's resolution
//! unless someone changes it. A size the operator picks always wins.

use serde::{Deserialize, Serialize};

use crate::layout::Size;
use crate::live::OutOfRange;
use crate::machine::{Named, StateMachine, Transition, edge};

/// A frame size Mirror can draw and NDI can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Size", into = "Size")]
pub struct FrameSize(Size);

impl FrameSize {
    pub const SMALLEST: Size = Size {
        width: 640,
        height: 360,
    };
    pub const LARGEST: Size = Size {
        width: 7680,
        height: 4320,
    };
    /// What Mirror sends before it knows the screen: full HD.
    pub const STANDARD: Self = Self(Size {
        width: 1920,
        height: 1080,
    });
    /// The sizes the window offers, smallest first.
    pub const PRESETS: [Self; 5] = [
        Self(Size {
            width: 1280,
            height: 720,
        }),
        Self(Size {
            width: 1366,
            height: 768,
        }),
        Self::STANDARD,
        Self(Size {
            width: 2560,
            height: 1440,
        }),
        Self(Size {
            width: 3840,
            height: 2160,
        }),
    ];

    /// Fails for a size smaller than 640×360 or larger than 7680×4320.
    pub fn new(size: Size) -> Result<Self, OutOfRange> {
        let fits =
            |length: u32, smallest: u32, largest: u32| (smallest..=largest).contains(&length);
        (fits(size.width, Self::SMALLEST.width, Self::LARGEST.width)
            && fits(size.height, Self::SMALLEST.height, Self::LARGEST.height))
        .then_some(Self(size))
        .ok_or(OutOfRange)
    }

    #[must_use]
    pub fn size(self) -> Size {
        self.0
    }
}

impl From<FrameSize> for Size {
    fn from(size: FrameSize) -> Self {
        size.0
    }
}

impl TryFrom<Size> for FrameSize {
    type Error = OutOfRange;

    fn try_from(size: Size) -> Result<Self, Self::Error> {
        Self::new(size)
    }
}

/// The size of the frames sent to OBS, and why it's that size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OutputSize {
    /// No screen seen yet: [`FrameSize::STANDARD`].
    #[default]
    Standard,
    /// Follows the primary screen, so OBS's default canvas shows frames 1:1.
    /// Saves from before the Display output called this `display`.
    #[serde(alias = "display")]
    Screen { size: FrameSize },
    /// Set by the operator. The screen never replaces it.
    Chosen { size: FrameSize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeEvent {
    /// The shell found the primary screen's resolution.
    ScreenFound(FrameSize),
    /// The operator picked a size.
    Choose(FrameSize),
    /// The operator went back to following the screen, which is this size.
    MatchScreen(FrameSize),
}

impl Named for SizeEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::ScreenFound(_) => "screen found",
            Self::Choose(_) => "choose",
            Self::MatchScreen(_) => "match screen",
        }
    }
}

impl OutputSize {
    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: SizeEvent) -> Self {
        match (self, event) {
            (Self::Chosen { .. }, SizeEvent::ScreenFound(_)) => self,
            (
                Self::Standard | Self::Screen { .. },
                SizeEvent::ScreenFound(size) | SizeEvent::MatchScreen(size),
            )
            | (Self::Chosen { .. }, SizeEvent::MatchScreen(size)) => Self::Screen { size },
            (
                Self::Standard | Self::Screen { .. } | Self::Chosen { .. },
                SizeEvent::Choose(size),
            ) => Self::Chosen { size },
        }
    }

    /// The size frames are drawn at.
    #[must_use]
    pub fn frame(self) -> FrameSize {
        match self {
            Self::Standard => FrameSize::STANDARD,
            Self::Screen { size } | Self::Chosen { size } => size,
        }
    }
}

impl StateMachine for OutputSize {
    const NAME: &'static str = "Output size";
    const PURPOSE: &'static str =
        "Follows the primary screen until the operator picks a size, which always wins.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("standard", "screen found", "screen"),
        edge("standard", "match screen", "screen"),
        edge("standard", "choose", "chosen"),
        edge("screen", "screen found", "screen"),
        edge("screen", "match screen", "screen"),
        edge("screen", "choose", "chosen"),
        edge("chosen", "choose", "chosen"),
        edge("chosen", "match screen", "screen"),
    ];
    type Event = SizeEvent;

    fn state_name(&self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Screen { .. } => "screen",
            Self::Chosen { .. } => "chosen",
        }
    }
}
