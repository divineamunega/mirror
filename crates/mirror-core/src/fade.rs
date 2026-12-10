//! Crossfading between live snapshots, and how often to send frames.
//!
//! A verse is a still picture, so frames only need to be sent quickly while a
//! crossfade runs. The rest of the time the last frame is repeated slowly,
//! which tells OBS the source is alive while costing almost nothing.

use crate::machine::{Millis, Named, StateMachine, Transition, edge};

pub const FADE_MS: u64 = 400;
/// Frame interval while fading (about 30 fps).
pub const FADING_FRAME_MS: u64 = 33;
/// Frame interval while nothing changes.
pub const STEADY_FRAME_MS: u64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fade {
    /// Showing one picture.
    Steady { next_frame: Millis },
    /// Blending from the previous picture to the new one.
    Fading { started: Millis, next_frame: Millis },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadeEvent {
    /// A new snapshot arrived. The shell keeps the picture on screen at this
    /// moment as the fade's starting point, so a fade can be interrupted.
    Changed(Millis),
    Tick(Millis),
}

impl Named for FadeEvent {
    fn name(&self) -> &'static str {
        match self {
            Self::Changed(_) => "changed",
            Self::Tick(_) => "tick",
        }
    }
}

/// How far through the fade a frame is, in thousandths (1000 is the new picture).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Progress(pub u16);

impl Progress {
    pub const DONE: Self = Self(1000);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum FadeEffect {
    /// Send a frame blended this far.
    SendFrame(Progress),
}

impl Fade {
    pub fn new(now: Millis) -> (Self, FadeEffect) {
        (
            Self::Steady {
                next_frame: now.plus(STEADY_FRAME_MS),
            },
            FadeEffect::SendFrame(Progress::DONE),
        )
    }

    #[must_use = "the next state replaces this one"]
    pub fn step(self, event: FadeEvent) -> (Self, Option<FadeEffect>) {
        match (self, event) {
            (Self::Steady { .. } | Self::Fading { .. }, FadeEvent::Changed(now)) => (
                Self::Fading {
                    started: now,
                    next_frame: now.plus(FADING_FRAME_MS),
                },
                Some(FadeEffect::SendFrame(Progress(0))),
            ),
            (
                Self::Fading {
                    started,
                    next_frame,
                },
                FadeEvent::Tick(now),
            ) if now >= next_frame => {
                let elapsed = now.since(started);
                if elapsed >= FADE_MS {
                    let steady = Self::Steady {
                        next_frame: now.plus(STEADY_FRAME_MS),
                    };
                    (steady, Some(FadeEffect::SendFrame(Progress::DONE)))
                } else {
                    let progress = u16::try_from(elapsed * 1000 / FADE_MS).unwrap_or(1000);
                    let fading = Self::Fading {
                        started,
                        next_frame: now.plus(FADING_FRAME_MS),
                    };
                    (fading, Some(FadeEffect::SendFrame(Progress(progress))))
                }
            }
            (Self::Steady { next_frame }, FadeEvent::Tick(now)) if now >= next_frame => (
                Self::Steady {
                    next_frame: now.plus(STEADY_FRAME_MS),
                },
                Some(FadeEffect::SendFrame(Progress::DONE)),
            ),
            (state @ (Self::Steady { .. } | Self::Fading { .. }), FadeEvent::Tick(_)) => {
                (state, None)
            }
        }
    }

    /// When the next frame is due.
    #[must_use]
    pub fn wake_at(&self) -> Millis {
        match self {
            Self::Steady { next_frame } | Self::Fading { next_frame, .. } => *next_frame,
        }
    }
}

impl StateMachine for Fade {
    const NAME: &'static str = "Frame pacing";
    const PURPOSE: &'static str =
        "Crossfades between snapshots at about 30 fps, then repeats the frame twice a second.";
    const TRANSITIONS: &'static [Transition] = &[
        edge("steady", "changed", "fading"),
        edge("steady", "tick", "steady"),
        edge("fading", "changed", "fading"),
        edge("fading", "tick", "fading"),
        edge("fading", "tick", "steady"),
    ];
    type Event = FadeEvent;

    fn state_name(&self) -> &'static str {
        match self {
            Self::Steady { .. } => "steady",
            Self::Fading { .. } => "fading",
        }
    }
}
