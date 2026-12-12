//! How big the frames sent to OBS are.
//!
//! Text is sharpest when OBS shows each frame at 1:1, so the default follows
//! the primary monitor: OBS sets its canvas to that monitor's resolution
//! unless someone changes it. A size the operator picks always wins.

use serde::{Deserialize, Serialize};

use crate::layout::Size;
use crate::live::OutOfRange;
use crate::machine::{Named, StateMachine, Transition, edge};

/// A frame size Mirror can draw and NDI can carry: always even, since NDI
/// drops an odd column or row (and OBS only takes even canvas sizes).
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
    /// What Mirror sends before it knows the monitor: full HD.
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

    /// Rounds an odd width or height down to even. Fails for a size smaller
    /// than 640×360 or larger than 7680×4320.
    pub fn new(size: Size) -> Result<Self, OutOfRange> {
        let fits =
            |length: u32, smallest: u32, largest: u32| (smallest..=largest).contains(&length);
        let even = Size {
            width: size.width & !1,
            height: size.height & !1,
        };
        (fits(size.width, Self::SMALLEST.width, Self::LARGEST.width)
            && fits(size.height, Self::SMALLEST.height, Self::LARGEST.height))
        .then_some(Self(even))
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
    /// No monitor seen yet: [`FrameSize::STANDARD`].
    #[default]
    Standard,
    /// Follows the primary monitor, so OBS's default canvas shows frames 1:1.
    /// Saves from before the Display output called this `display`.
    #[serde(alias = "display")]
    Monitor { size: FrameSize },
    /// Set by the operator. The monitor never replaces it.
    Chosen { size: FrameSize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeEvent {
    /// The shell found the primary monitor's resolution.
    MonitorFound(FrameSize),
    /// The operator picked a size.
    Choose(FrameSize),
    /// The operator went back to following the monitor, which is this size.
    MatchMonitor(FrameSize),
}

impl Named for SizeEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::MonitorFound(_) => "monitor found",
            Self::Choose(_) => "choose",
            Self::MatchMonitor(_) => "match monitor",
        }
    }
}

impl OutputSize {
    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: SizeEvent) -> Self {
        match (self, event) {
            (Self::Chosen { .. }, SizeEvent::MonitorFound(_)) => self,
            (
                Self::Standard | Self::Monitor { .. },
                SizeEvent::MonitorFound(size) | SizeEvent::MatchMonitor(size),
            )
            | (Self::Chosen { .. }, SizeEvent::MatchMonitor(size)) => Self::Monitor { size },
            (
                Self::Standard | Self::Monitor { .. } | Self::Chosen { .. },
                SizeEvent::Choose(size),
            ) => Self::Chosen { size },
        }
    }

    /// The size frames are drawn at.
    #[must_use]
    pub fn frame(self) -> FrameSize {
        match self {
            Self::Standard => FrameSize::STANDARD,
            Self::Monitor { size } | Self::Chosen { size } => size,
        }
    }
}

impl StateMachine for OutputSize {
    const NAME: &'static str = "Output size";
    const PURPOSE: &'static str =
        "Follows the primary monitor until the operator picks a size, which always wins.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("standard", "monitor found", "monitor"),
        edge("standard", "match monitor", "monitor"),
        edge("standard", "choose", "chosen"),
        edge("monitor", "monitor found", "monitor"),
        edge("monitor", "match monitor", "monitor"),
        edge("monitor", "choose", "chosen"),
        edge("chosen", "choose", "chosen"),
        edge("chosen", "match monitor", "monitor"),
    ];
    type Event = SizeEvent;

    fn state_name(&self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Monitor { .. } => "monitor",
            Self::Chosen { .. } => "chosen",
        }
    }
}
