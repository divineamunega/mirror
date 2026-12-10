//! The NDI output: a thread that draws every snapshot and keeps sending
//! frames to OBS. A failure is retried forever, and a crash in the thread
//! restarts it, so the output only stays down when NDI isn't installed.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mirror_core::fade::{Fade, FadeEffect, FadeEvent, Progress};
use mirror_core::layout::Size;
use mirror_core::link::{Link, LinkEffect, LinkEvent, retry_delay};
use mirror_core::live::Live;
use mirror_core::machine::Millis;
use mirror_ndi::{Ndi, Sender};
use mirror_render::{BadSize, Frame, Renderer};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// The source name OBS lists. It never changes, so OBS never loses the source.
    pub name: String,
    /// The pixels the window has for the preview, until it says otherwise.
    /// Frames are drawn at the size each snapshot asks for.
    pub preview: Size,
}

/// How the output is doing, as the operator sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Health {
    Starting,
    /// Sending frames of `size`; `receivers` is how many receivers (OBS) are watching.
    Sending {
        receivers: u32,
        size: Size,
    },
    /// Failed, and trying again shortly.
    Retrying {
        attempt: u32,
        reason: String,
    },
    /// Can't run until the operator does something.
    Unavailable {
        reason: String,
    },
}

#[derive(Debug)]
pub enum Report {
    Health(Health),
    /// The frame OBS just received, shrunk to fit the preview's pixels.
    Preview(Frame),
}

/// Gets every report, on the output's thread.
pub type Reports = Box<dyn FnMut(Report) + Send>;

#[derive(Debug)]
enum Message {
    Show(Live),
    /// The window's preview now has this many pixels.
    Preview(Size),
    Retry,
    Stop,
}

#[derive(Debug, thiserror::Error)]
pub enum SpawnError {
    #[error(transparent)]
    Size(#[from] BadSize),
    #[error("can't start the output thread: {0}")]
    Thread(#[from] std::io::Error),
}

/// Sends snapshots to a running output.
#[derive(Clone, Debug)]
pub struct Feed(mpsc::Sender<Message>);

impl Feed {
    pub fn show(&self, live: Live) {
        if self.0.send(Message::Show(live)).is_err() {
            tracing::error!("the output thread has gone");
        }
    }
}

/// The running output. Dropping it stops the thread.
#[derive(Debug)]
pub struct Output {
    inbox: mpsc::Sender<Message>,
    thread: Option<JoinHandle<()>>,
}

impl Output {
    /// Starts sending `live`. Fails only for a frame size that can't be drawn.
    pub fn spawn(config: Config, live: Live, reports: Reports) -> Result<Self, SpawnError> {
        let first = Renderer::new().render(&live, live.size.frame().size())?;
        let (inbox, messages) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("ndi output".to_owned())
            .spawn(move || supervise(&config, live, &first, &messages, reports))?;
        Ok(Self {
            inbox,
            thread: Some(thread),
        })
    }

    pub fn show(&self, live: Live) {
        self.tell(Message::Show(live));
    }

    /// A handle that sends snapshots to this output from anywhere.
    #[must_use]
    pub fn feed(&self) -> Feed {
        Feed(self.inbox.clone())
    }

    /// Shrinks the preview to fit this many pixels from now on.
    pub fn preview(&self, pixels: Size) {
        self.tell(Message::Preview(pixels));
    }

    /// Tries again after the operator has fixed what made the output unavailable.
    pub fn retry(&self) {
        self.tell(Message::Retry);
    }

    fn tell(&self, message: Message) {
        if self.inbox.send(message).is_err() {
            tracing::error!("the output thread has gone");
        }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        self.tell(Message::Stop);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the output thread panicked while stopping");
        }
    }
}

/// Reruns the output whenever it panics, after the same backoff as a failure.
fn supervise(
    config: &Config,
    mut live: Live,
    first: &Frame,
    messages: &mpsc::Receiver<Message>,
    mut reports: Reports,
) {
    let mut ndi = None;
    let mut crashes = 0_u32;
    loop {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            Run::new(config, &live, first, &mut reports).serve(
                &mut live,
                messages,
                &mut ndi,
                &mut reports,
            );
        }));
        let Err(panic) = outcome else {
            return;
        };
        crashes = crashes.saturating_add(1);
        let reason = panic
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown panic".to_owned());
        tracing::error!(crashes, %reason, "the output crashed; restarting it");
        reports(Report::Health(Health::Retrying {
            attempt: crashes,
            reason: format!("the output crashed: {reason}"),
        }));
        std::thread::sleep(Duration::from_millis(retry_delay(crashes)));
    }
}

/// One life of the output thread, from start until it's stopped (or panics).
struct Run<'a> {
    config: &'a Config,
    /// The pixels the window has for the preview.
    preview: Size,
    clock: Instant,
    renderer: Renderer,
    link: Link,
    fade: Fade,
    sender: Option<Sender>,
    /// The fade goes from `from` to `to`; `shown` is the frame last sent.
    from: Frame,
    to: Frame,
    shown: Frame,
    last_progress: Option<Progress>,
    health: Option<Health>,
}

impl<'a> Run<'a> {
    fn new(config: &'a Config, live: &Live, fallback: &Frame, reports: &mut Reports) -> Self {
        let mut renderer = Renderer::new();
        let frame = draw(&mut renderer, live, fallback);
        let clock = Instant::now();
        let (fade, _first) = Fade::new(Millis(0));
        let mut run = Self {
            config,
            preview: config.preview,
            clock,
            renderer,
            link: Link::default(),
            fade,
            sender: None,
            from: frame.clone(),
            to: frame.clone(),
            shown: frame,
            last_progress: None,
            health: None,
        };
        run.report_health(reports);
        run
    }

    fn now(&self) -> Millis {
        Millis(u64::try_from(self.clock.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn serve(
        mut self,
        live: &mut Live,
        messages: &mpsc::Receiver<Message>,
        ndi: &mut Option<Arc<Ndi>>,
        reports: &mut Reports,
    ) {
        let (link, LinkEffect::Start) = Link::begin();
        self.link = link;
        self.start(ndi);
        let (fade, FadeEffect::SendFrame(progress)) = Fade::new(self.now());
        self.fade = fade;
        self.send(progress, reports);
        loop {
            let wake = self
                .link
                .wake_at()
                .map_or(self.fade.wake_at(), |link| link.min(self.fade.wake_at()));
            let wait = Duration::from_millis(wake.since(self.now()));
            match messages.recv_timeout(wait) {
                Ok(Message::Show(next)) => {
                    if next.revision <= live.revision {
                        continue;
                    }
                    *live = next;
                    self.from = self.shown.clone();
                    // A new size takes effect with this frame: the fade
                    // can't blend sizes, so it cuts straight to it.
                    self.to = draw(&mut self.renderer, live, &self.to);
                    let (fade, effect) = self.fade.step(FadeEvent::Changed(self.now()));
                    self.fade = fade;
                    if let Some(FadeEffect::SendFrame(progress)) = effect {
                        self.send(progress, reports);
                    }
                }
                Ok(Message::Preview(pixels)) => {
                    if pixels != self.preview {
                        self.preview = pixels;
                        self.report_preview(&self.shown, reports);
                    }
                }
                Ok(Message::Retry) => self.link_step(LinkEvent::Retry, ndi),
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {
                    let now = self.now();
                    self.link_step(LinkEvent::Tick(now), ndi);
                    let (fade, effect) = self.fade.step(FadeEvent::Tick(now));
                    self.fade = fade;
                    if let Some(FadeEffect::SendFrame(progress)) = effect {
                        self.send(progress, reports);
                    }
                }
            }
            self.report_health(reports);
        }
    }

    fn link_step(&mut self, event: LinkEvent, ndi: &mut Option<Arc<Ndi>>) {
        let (link, effect) = self.link.clone().step(event);
        self.link = link;
        if let Some(LinkEffect::Start) = effect {
            self.start(ndi);
        }
    }

    /// Performs [`LinkEffect::Start`], reporting how it went to the link.
    fn start(&mut self, ndi: &mut Option<Arc<Ndi>>) {
        self.sender = None;
        let runtime = match ndi.clone() {
            Some(runtime) => runtime,
            None => match Ndi::load() {
                Ok(runtime) => ndi.insert(runtime).clone(),
                Err(error) => {
                    self.link_step(
                        LinkEvent::Missing {
                            reason: error.to_string(),
                        },
                        ndi,
                    );
                    return;
                }
            },
        };
        match Sender::new(runtime, &self.config.name) {
            Ok(sender) => {
                tracing::info!(name = %self.config.name, "sending to NDI");
                self.sender = Some(sender);
                self.link_step(LinkEvent::Started, ndi);
            }
            Err(error) => {
                let now = self.now();
                self.link_step(
                    LinkEvent::Failed {
                        reason: error.to_string(),
                        now,
                    },
                    ndi,
                );
            }
        }
    }

    /// Performs [`FadeEffect::SendFrame`].
    fn send(&mut self, progress: Progress, reports: &mut Reports) {
        let frame = self.from.blend(&self.to, progress);
        if let Some(sender) = self.sender.as_mut()
            && let Err(error) = sender.send(&frame.bgra(), frame.size())
        {
            tracing::warn!(%error, "an NDI frame failed");
            self.sender = None;
            let now = self.now();
            let (link, _never) = self.link.clone().step(LinkEvent::Failed {
                reason: error.to_string(),
                now,
            });
            self.link = link;
        }
        // A steady repeat is the same frame again; the window already has it.
        let repeat = progress == Progress::DONE && self.last_progress == Some(Progress::DONE);
        if !repeat {
            self.report_preview(&frame, reports);
        }
        self.last_progress = Some(progress);
        self.shown = frame;
    }

    /// Shrinks `frame` once, straight to the preview's pixels, so the window
    /// draws it 1:1.
    fn report_preview(&self, frame: &Frame, reports: &mut Reports) {
        let fitted = frame.size().fitted_into(self.preview);
        if fitted.width == 0 || fitted.height == 0 {
            return; // The window hasn't laid the preview out yet.
        }
        let preview = if fitted == frame.size() {
            Ok(frame.clone())
        } else {
            frame.shrunk(fitted)
        };
        match preview {
            Ok(preview) => reports(Report::Preview(preview)),
            Err(error) => tracing::warn!(%error, "can't shrink the preview"),
        }
    }

    fn report_health(&mut self, reports: &mut Reports) {
        let health = match &self.link {
            Link::Starting { .. } => Health::Starting,
            Link::Running => Health::Sending {
                receivers: self.sender.as_ref().map_or(0, Sender::connections),
                size: self.to.size(),
            },
            Link::Backoff {
                attempt, reason, ..
            } => Health::Retrying {
                attempt: *attempt,
                reason: reason.clone(),
            },
            Link::Unavailable { reason } => Health::Unavailable {
                reason: reason.clone(),
            },
        };
        if self.health.as_ref() != Some(&health) {
            reports(Report::Health(health.clone()));
            self.health = Some(health);
        }
    }
}

/// Draws `live` at its size, keeping `previous` if it somehow can't (say, too
/// little memory for a large frame).
fn draw(renderer: &mut Renderer, live: &Live, previous: &Frame) -> Frame {
    renderer
        .render(live, live.size.frame().size())
        .unwrap_or_else(|error| {
            tracing::error!(%error, "can't draw the snapshot; keeping the last frame");
            previous.clone()
        })
}
