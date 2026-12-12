//! The NDI output: a thread that sends the frames [`crate::pace`] makes to
//! OBS. A failure is retried forever, and a crash in the thread
//! restarts it, so the output only stays down when NDI isn't installed or
//! the operator switches it off. Switched off, it keeps pacing frames for the
//! window's preview, but OBS no longer lists the source.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mirror_core::layout::Size;
use mirror_core::link::{Link, LinkEffect, LinkEvent, retry_delay};
use mirror_core::live::Live;
use mirror_core::machine::Millis;
use mirror_core::setup::Switch;
use mirror_ndi::{Ndi, Sender};
use mirror_render::{BadSize, Frame, Renderer};

use crate::pace::{Pace, Paced};
use crate::shell::Outgoing;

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
    /// Switched off by the operator.
    Off,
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
    Switch(Switch),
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

/// Sends what the shell hands out to a running output.
#[derive(Clone, Debug)]
pub struct Feed(mpsc::Sender<Message>);

impl Feed {
    pub fn send(&self, sent: Outgoing<'_>) {
        let message = match sent {
            Outgoing::Live(live) => Message::Show(live.clone()),
            Outgoing::Setup(setup) => Message::Switch(setup.ndi),
            Outgoing::Display(_) => return,
        };
        if self.0.send(message).is_err() {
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
    /// Starts sending `live`, or only previewing it while `switch` is off.
    /// Fails only for a frame size that can't be drawn.
    pub fn spawn(
        config: Config,
        live: Live,
        switch: Switch,
        reports: Reports,
    ) -> Result<Self, SpawnError> {
        let first = Renderer::new().render(&live, frame_size(&live))?;
        let (inbox, messages) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("ndi output".to_owned())
            .spawn(move || supervise(&config, live, switch, &first, &messages, reports))?;
        Ok(Self {
            inbox,
            thread: Some(thread),
        })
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
    mut switch: Switch,
    first: &Frame,
    messages: &mpsc::Receiver<Message>,
    mut reports: Reports,
) {
    let mut ndi = None;
    let mut crashes = 0_u32;
    loop {
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            Run::new(config, &live, first).serve(
                &mut live,
                &mut switch,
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
    pace: Pace,
    link: Link,
    sender: Option<Sender>,
    health: Option<Health>,
}

impl<'a> Run<'a> {
    fn new(config: &'a Config, live: &Live, fallback: &Frame) -> Self {
        Self {
            config,
            preview: config.preview,
            clock: Instant::now(),
            pace: Pace::new(live, frame_size(live), fallback),
            link: Link::default(),
            sender: None,
            health: None,
        }
    }

    fn now(&self) -> Millis {
        Millis(u64::try_from(self.clock.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    fn serve(
        mut self,
        live: &mut Live,
        switch: &mut Switch,
        messages: &mpsc::Receiver<Message>,
        ndi: &mut Option<Arc<Ndi>>,
        reports: &mut Reports,
    ) {
        let (link, effect) = Link::begin(*switch);
        self.link = link;
        // Loading NDI can take a moment: say it's starting first.
        self.report_health(reports);
        self.perform(effect, ndi);
        let first = self.pace.start(self.now());
        self.send(first, reports);
        loop {
            let wake = self
                .link
                .wake_at()
                .map_or(self.pace.wake_at(), |link| link.min(self.pace.wake_at()));
            let wait = Duration::from_millis(wake.since(self.now()));
            match messages.recv_timeout(wait) {
                Ok(Message::Show(next)) => {
                    if next.revision <= live.revision {
                        continue;
                    }
                    *live = next;
                    let now = self.now();
                    if let Some(paced) = self.pace.show(live, frame_size(live), now) {
                        self.send(paced, reports);
                    }
                }
                Ok(Message::Preview(pixels)) => {
                    if pixels != self.preview {
                        self.preview = pixels;
                        self.report_preview(reports);
                    }
                }
                Ok(Message::Switch(next)) => {
                    *switch = next;
                    let event = match next {
                        Switch::On => LinkEvent::SwitchOn,
                        Switch::Off => LinkEvent::SwitchOff,
                    };
                    self.link_step(event, ndi);
                }
                Ok(Message::Retry) => self.link_step(LinkEvent::Retry, ndi),
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Err(RecvTimeoutError::Timeout) => {
                    let now = self.now();
                    self.link_step(LinkEvent::Tick(now), ndi);
                    if let Some(paced) = self.pace.tick(now) {
                        self.send(paced, reports);
                    }
                }
            }
            self.report_health(reports);
        }
    }

    fn link_step(&mut self, event: LinkEvent, ndi: &mut Option<Arc<Ndi>>) {
        let (link, effect) = self.link.clone().step(event);
        self.link = link;
        self.perform(effect, ndi);
    }

    fn perform(&mut self, effect: Option<LinkEffect>, ndi: &mut Option<Arc<Ndi>>) {
        match effect {
            Some(LinkEffect::Start) => self.start(ndi),
            Some(LinkEffect::Stop) => {
                // Dropping the sender takes the source away from OBS.
                self.sender = None;
                tracing::info!(name = %self.config.name, "NDI switched off");
            }
            None => {}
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

    /// Sends the frame the pace just made.
    fn send(&mut self, paced: Paced, reports: &mut Reports) {
        let frame = self.pace.shown();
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
        // A repeat is the same frame again; the window already has it.
        if paced == Paced::New {
            self.report_preview(reports);
        }
    }

    /// Shrinks the frame last sent once, straight to the preview's pixels, so
    /// the window draws it 1:1.
    fn report_preview(&self, reports: &mut Reports) {
        let frame = self.pace.shown();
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
                size: self.pace.size(),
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
            Link::Off => Health::Off,
        };
        if self.health.as_ref() != Some(&health) {
            reports(Report::Health(health.clone()));
            self.health = Some(health);
        }
    }
}

/// NDI frames are the output size, whatever the screen.
fn frame_size(live: &Live) -> Size {
    live.size.frame().size()
}
