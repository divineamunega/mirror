//! Frame pacing for any output: draws each live snapshot, crossfades to it,
//! and repeats the last frame slowly in between. It doesn't know where frames
//! go or what time it is: an output passes the time in, sends the frame
//! [`Pace::shown`] whenever a call returns [`Paced`], and calls
//! [`Pace::tick`] again at [`Pace::wake_at`].

use mirror_core::fade::{Fade, FadeEffect, FadeEvent, Progress};
use mirror_core::layout::Size;
use mirror_core::live::Live;
use mirror_core::machine::Millis;
use mirror_render::{Frame, Renderer};

/// A frame to send now, which is [`Pace::shown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "the output must send the frame"]
pub enum Paced {
    /// A frame that differs from the last one: a fade step, or the first.
    New,
    /// The steady frame again, to show the output is alive. Anything that
    /// only watches for changes (the window's preview) can skip it.
    Repeat,
}

#[derive(Debug)]
pub struct Pace {
    renderer: Renderer,
    fade: Fade,
    /// The fade goes from `from` to `to`; `shown` is the frame last paced.
    from: Frame,
    to: Frame,
    shown: Frame,
    last_progress: Option<Progress>,
}

impl Pace {
    /// Draws `live` at `size`, keeping `fallback` if it can't. Nothing is
    /// paced until [`Pace::start`].
    #[must_use]
    pub fn new(live: &Live, size: Size, fallback: &Frame) -> Self {
        let mut renderer = Renderer::new();
        let frame = draw(&mut renderer, live, size, fallback);
        let (fade, _first) = Fade::new(Millis(0));
        Self {
            renderer,
            fade,
            from: frame.clone(),
            to: frame.clone(),
            shown: frame,
            last_progress: None,
        }
    }

    /// Starts pacing from `now`, with the drawn picture as the first frame.
    pub fn start(&mut self, now: Millis) -> Paced {
        let (fade, FadeEffect::SendFrame(progress)) = Fade::new(now);
        self.fade = fade;
        self.blend(progress)
    }

    /// Crossfades from what's shown to `live` drawn at `size`. A new size
    /// can't be blended, so it cuts straight to it.
    pub fn show(&mut self, live: &Live, size: Size, now: Millis) -> Option<Paced> {
        self.from = self.shown.clone();
        self.to = draw(&mut self.renderer, live, size, &self.to);
        self.step(FadeEvent::Changed(now))
    }

    /// The next frame, if one is due by `now`.
    pub fn tick(&mut self, now: Millis) -> Option<Paced> {
        self.step(FadeEvent::Tick(now))
    }

    /// When the next frame is due.
    #[must_use]
    pub fn wake_at(&self) -> Millis {
        self.fade.wake_at()
    }

    /// The frame last paced.
    #[must_use]
    pub fn shown(&self) -> &Frame {
        &self.shown
    }

    /// The size of the picture being shown, or faded to.
    #[must_use]
    pub fn size(&self) -> Size {
        self.to.size()
    }

    fn step(&mut self, event: FadeEvent) -> Option<Paced> {
        let (fade, effect) = self.fade.step(event);
        self.fade = fade;
        effect.map(|FadeEffect::SendFrame(progress)| self.blend(progress))
    }

    fn blend(&mut self, progress: Progress) -> Paced {
        self.shown = self.from.blend(&self.to, progress);
        let paced = if progress == Progress::DONE && self.last_progress == Some(Progress::DONE) {
            Paced::Repeat
        } else {
            Paced::New
        };
        self.last_progress = Some(progress);
        paced
    }
}

/// Draws `live` at `size`, keeping `previous` if it somehow can't (say, too
/// little memory for a large frame).
fn draw(renderer: &mut Renderer, live: &Live, size: Size, previous: &Frame) -> Frame {
    renderer.render(live, size).unwrap_or_else(|error| {
        tracing::error!(%error, "can't draw the snapshot; keeping the last frame");
        previous.clone()
    })
}
