//! The Display output's frames: a thread that draws live at the monitor's
//! own resolution and crossfades just as NDI does, handing each new frame to
//! the Display's window. Only the window's thread can open windows, so it
//! says when the Display opens (and at what size) and when it closes.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use mirror_core::layout::Size;
use mirror_core::live::Live;
use mirror_core::machine::Millis;
use mirror_render::{Frame, Renderer};

use crate::pace::{Pace, Paced};

/// Gets every new frame, on the Display's thread.
pub type Frames = Box<dyn FnMut(Frame) + Send>;

#[derive(Debug)]
enum Message {
    Show(Live),
    /// The Display's window is open on a monitor of this resolution.
    Open(Size),
    Close,
    Stop,
}

/// The running Display thread. Dropping it stops the thread.
#[derive(Debug)]
pub struct DisplayOutput {
    inbox: mpsc::Sender<Message>,
    thread: Option<JoinHandle<()>>,
}

impl DisplayOutput {
    /// Starts with `live`, drawing nothing until [`DisplayOutput::open`].
    pub fn spawn(live: Live, frames: Frames) -> std::io::Result<Self> {
        let (inbox, messages) = mpsc::channel();
        let thread = std::thread::Builder::new()
            .name("display output".to_owned())
            .spawn(move || serve(live, &messages, frames))?;
        Ok(Self {
            inbox,
            thread: Some(thread),
        })
    }

    /// Crossfades to a newly published snapshot.
    pub fn show(&self, live: &Live) {
        self.tell(Message::Show(live.clone()));
    }

    /// Draws for a window just opened on a monitor of this resolution.
    pub fn open(&self, size: Size) {
        self.tell(Message::Open(size));
    }

    /// Stops drawing: the window has gone.
    pub fn close(&self) {
        self.tell(Message::Close);
    }

    fn tell(&self, message: Message) {
        if self.inbox.send(message).is_err() {
            tracing::error!("the display thread has gone");
        }
    }
}

impl Drop for DisplayOutput {
    fn drop(&mut self) {
        self.tell(Message::Stop);
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the display thread panicked while stopping");
        }
    }
}

fn serve(mut live: Live, messages: &mpsc::Receiver<Message>, mut frames: Frames) {
    let clock = Instant::now();
    let now = || Millis(u64::try_from(clock.elapsed().as_millis()).unwrap_or(u64::MAX));
    // Only while the window is open.
    let mut pace: Option<Pace> = None;
    loop {
        let message = match &pace {
            Some(pace) => messages.recv_timeout(Duration::from_millis(pace.wake_at().since(now()))),
            None => messages
                .recv()
                .map_err(|mpsc::RecvError| RecvTimeoutError::Disconnected),
        };
        let paced = match message {
            Ok(Message::Show(next)) => {
                if next.revision <= live.revision {
                    continue;
                }
                live = next;
                pace.as_mut().and_then(|pace| {
                    let size = pace.size();
                    pace.show(&live, size, now())
                })
            }
            Ok(Message::Open(size)) => match Renderer::new().render(&live, size) {
                Ok(first) => {
                    let opened = pace.insert(Pace::new(&live, size, &first));
                    Some(opened.start(now()))
                }
                Err(error) => {
                    tracing::error!(%error, "can't draw for the display");
                    pace = None;
                    None
                }
            },
            Ok(Message::Close) => {
                pace = None;
                None
            }
            Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => pace.as_mut().and_then(|pace| pace.tick(now())),
        };
        // A window keeps showing its last frame, so a repeat isn't sent.
        if let (Some(Paced::New), Some(pace)) = (paced, &pace) {
            frames(pace.shown().clone());
        }
    }
}
