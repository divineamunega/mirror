//! How big the frames sent to OBS are.
//!
//! Text is sharpest when OBS shows each frame at 1:1, so the default follows
//! the primary display: OBS sets its canvas to that display's resolution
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
    /// What Mirror sends before it knows the display: full HD.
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
    /// No display seen yet: [`FrameSize::STANDARD`].
    #[default]
    Standard,
    /// Follows the primary display, so OBS's default canvas shows frames 1:1.
    Display { size: FrameSize },
    /// Set by the operator. The display never replaces it.
    Chosen { size: FrameSize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeEvent {
    /// The shell found the primary display's resolution.
    DisplayFound(FrameSize),
    /// The operator picked a size.
    Choose(FrameSize),
    /// The operator went back to following the display, which is this size.
    MatchDisplay(FrameSize),
}

impl Named for SizeEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::DisplayFound(_) => "display found",
            Self::Choose(_) => "choose",
            Self::MatchDisplay(_) => "match display",
        }
    }
}

impl OutputSize {
    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: SizeEvent) -> Self {
        match (self, event) {
            (Self::Chosen { .. }, SizeEvent::DisplayFound(_)) => self,
            (
                Self::Standard | Self::Display { .. },
                SizeEvent::DisplayFound(size) | SizeEvent::MatchDisplay(size),
            )
            | (Self::Chosen { .. }, SizeEvent::MatchDisplay(size)) => Self::Display { size },
            (
                Self::Standard | Self::Display { .. } | Self::Chosen { .. },
                SizeEvent::Choose(size),
            ) => Self::Chosen { size },
        }
    }

    /// The size frames are drawn at.
    #[must_use]
    pub fn frame(self) -> FrameSize {
        match self {
            Self::Standard => FrameSize::STANDARD,
            Self::Display { size } | Self::Chosen { size } => size,
        }
    }
}

impl StateMachine for OutputSize {
    const NAME: &'static str = "Output size";
    const PURPOSE: &'static str =
        "Follows the primary display until the operator picks a size, which always wins.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("standard", "display found", "display"),
        edge("standard", "match display", "display"),
        edge("standard", "choose", "chosen"),
        edge("display", "display found", "display"),
        edge("display", "match display", "display"),
        edge("display", "choose", "chosen"),
        edge("chosen", "choose", "chosen"),
        edge("chosen", "match display", "display"),
    ];
    type Event = SizeEvent;

    fn state_name(&self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Display { .. } => "display",
            Self::Chosen { .. } => "chosen",
        }
    }
}
