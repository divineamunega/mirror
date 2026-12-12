//! The Display's window, part of the app (not the library): opened full
//! screen straight onto the monitor the engine says, closed when it says,
//! with the thread that draws its frames. Also how Mirror sees the monitors.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mirror::display::{DisplayOutput, Frames};
use mirror_core::display::{DisplayEffect, Monitor, MonitorId, Monitors};
use mirror_core::layout::Size;
use mirror_core::live::Live;
use mirror_render::Frame;
use slint::ComponentHandle as _;
use slint::winit_030::winit::monitor::MonitorHandle;

use crate::image;
use crate::ui::{AppWindow, DisplayWindow};

thread_local! {
    /// The monitor the next window goes on. Set only while the Display's
    /// window is being made, so it opens straight onto that monitor and never
    /// appears anywhere else, not even for a moment.
    static NEXT_DISPLAY: RefCell<Option<MonitorHandle>> = const { RefCell::new(None) };
}

/// Uses winit, with a hook that puts the Display's window on its monitor as
/// it's made.
pub(crate) fn select_backend() -> Result<(), String> {
    use slint::winit_030::winit::window::Fullscreen;
    slint::BackendSelector::new()
        .backend_name("winit".to_owned())
        .with_winit_window_attributes_hook(|attributes| {
            match NEXT_DISPLAY.with_borrow_mut(Option::take) {
                Some(monitor) => attributes
                    .with_position(monitor.position())
                    .with_decorations(false)
                    .with_active(false)
                    .with_fullscreen(Some(Fullscreen::Borderless(Some(monitor)))),
                None => attributes,
            }
        })
        .select()
        .map_err(|error| format!("can't open windows: {error}"))
}

/// Where the Display thread's frames go: the open window, and the size it's
/// drawn at (a frame of another size is from a window that has gone).
type Target = Arc<Mutex<Option<(slint::Weak<DisplayWindow>, Size)>>>;

/// The Display's window: opened on the monitor the engine says, closed when
/// it says, with the thread that draws its frames.
pub(crate) struct DisplayScreen {
    output: DisplayOutput,
    /// Always a new window per monitor, never one hidden and shown again:
    /// winit would remake a re-shown window without the hook's placement.
    window: Option<DisplayWindow>,
    target: Target,
    /// Every connected monitor as winit knows it, to open the window on.
    handles: Vec<(MonitorId, MonitorHandle)>,
}

impl DisplayScreen {
    pub(crate) fn spawn(live: Live) -> Result<Self, String> {
        let target = Arc::default();
        let output = DisplayOutput::spawn(live, display_frames(&target))
            .map_err(|error| format!("can't start the display thread: {error}"))?;
        Ok(Self {
            output,
            window: None,
            target,
            handles: Vec::new(),
        })
    }

    pub(crate) fn carry_out(&mut self, effect: &DisplayEffect) {
        match effect {
            DisplayEffect::Show(monitor) => self.show(monitor),
            DisplayEffect::Hide => self.hide(),
        }
    }

    /// Opens a new window on `monitor`, replacing any other: one made on its
    /// monitor never has to be moved there.
    fn show(&mut self, monitor: &Monitor) {
        self.hide();
        let Some((_, handle)) = self.handles.iter().find(|(id, _)| *id == monitor.id) else {
            tracing::warn!(monitor = %monitor.id.name, "the display's monitor has gone");
            return;
        };
        NEXT_DISPLAY.set(Some(handle.clone()));
        let opened = DisplayWindow::new().and_then(|window| window.show().map(|()| window));
        NEXT_DISPLAY.set(None);
        match opened {
            Ok(window) => {
                *lock(&self.target) = Some((window.as_weak(), monitor.size));
                self.output.open(monitor.size);
                tracing::info!(
                    monitor = %monitor.id.name,
                    width = monitor.size.width,
                    height = monitor.size.height,
                    "showing on the display"
                );
                self.window = Some(window);
            }
            Err(error) => tracing::error!(%error, "can't open the display's window"),
        }
    }

    /// Crossfades to a newly published snapshot, if the window is open.
    pub(crate) fn show_live(&self, live: &Live) {
        self.output.show(live);
    }

    /// Looks at the monitors through Mirror's window, keeping each one's
    /// handle to open the Display on.
    pub(crate) fn see(&mut self, window: &AppWindow) -> Option<Monitors> {
        let (monitors, handles) = see_monitors(window)?;
        self.handles = handles;
        Some(monitors)
    }

    fn hide(&mut self) {
        *lock(&self.target) = None;
        if let Some(window) = self.window.take() {
            self.output.close();
            if let Err(error) = window.hide() {
                tracing::warn!(%error, "can't close the display's window");
            }
            tracing::info!("the display's window is closed");
        }
    }
}

/// Puts the Display thread's frames in its window. Only the newest frame
/// matters: one the window hasn't drawn yet is replaced, not queued.
fn display_frames(target: &Target) -> Frames {
    let slot: Arc<Mutex<Option<Frame>>> = Arc::default();
    let target = target.clone();
    Box::new(move |frame: Frame| {
        if lock(&slot).replace(frame).is_some() {
            return;
        }
        let slot = slot.clone();
        let target = target.clone();
        let posted = slint::invoke_from_event_loop(move || {
            let frame = lock(&slot).take();
            let window = lock(&target)
                .as_ref()
                .and_then(|(window, size)| Some((window.upgrade()?, *size)));
            if let (Some(frame), Some((window, size))) = (frame, window)
                && frame.size() == size
            {
                window.set_frame(image(&frame));
            }
        });
        if posted.is_err() {
            tracing::debug!("the window has closed");
        }
    })
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Every connected monitor, left to right, and the one Mirror's window is on.
fn see_monitors(window: &AppWindow) -> Option<(Monitors, Vec<(MonitorId, MonitorHandle)>)> {
    use slint::winit_030::{WinitWindowAccessor as _, winit};
    let id = |monitor: &MonitorHandle| {
        let position = monitor.position();
        MonitorId {
            name: monitor
                .name()
                .unwrap_or_else(|| format!("Monitor at {}, {}", position.x, position.y)),
            x: position.x,
            y: position.y,
        }
    };
    window
        .window()
        .with_winit_window(|window: &winit::window::Window| {
            let mut handles: Vec<(MonitorId, MonitorHandle)> = window
                .available_monitors()
                .map(|monitor| (id(&monitor), monitor))
                .collect();
            handles.sort_by_key(|(id, _)| (id.x, id.y));
            // Wayland can list one monitor twice: same name, same place.
            handles.dedup_by(|(next, _), (kept, _)| next == kept);
            let all = handles
                .iter()
                .map(|(id, monitor)| Monitor {
                    id: id.clone(),
                    size: Size {
                        width: monitor.size().width,
                        height: monitor.size().height,
                    },
                })
                .collect();
            let operator = window.current_monitor().map(|monitor| id(&monitor));
            (Monitors { all, operator }, handles)
        })
}
