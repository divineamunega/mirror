//! Deterministic simulation of a service: random operator input, lookups
//! that finish late, out of order or never, and crashes that restart from
//! the saved snapshot. Each seed replays exactly, so a failure prints the
//! seed to rerun with `MIRROR_SIM_SEED=<seed>`.
//!
//! Invariants, checked after every step:
//! - every published snapshot has a higher revision than the last, across restarts
//! - a restart comes back showing exactly the last published snapshot
//! - black is only lifted by toggling black
//! - a lookup reply for anything but the latest request changes nothing
//! - a verse on screen is a real verse from the Bible
//! - changing the output size never changes what's on screen or how it looks
//! - a size the operator chose is never replaced by the monitor's
//! - every frame size is even, as NDI and OBS need
//! - switching an output on or off never changes or publishes what's live
//! - a restart comes back with the outputs switched as they were
//! - the Display is never on the operator's monitor, or one that isn't connected
//! - the Display shows whenever it's on and its monitor is connected and free,
//!   including when that monitor comes back
//! - monitors coming and going never change or publish what's live
//! - history holds at most nine references, none twice
//! - only a reference the operator typed, once found, changes history, and
//!   it goes to the top; arrows, version changes and failed lookups never do
//! - a restart comes back with the same history
//! - recalling a history entry does exactly what typing it again would, and
//!   a number with nothing behind it does nothing
//! - clearing history empties it, and never changes what's live or publishes

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

mod support;

use mirror_core::book::Book;
use mirror_core::display::{DisplayEffect, Monitor, MonitorId, Monitors};
use mirror_core::engine::{Engine, Input, Output};
use mirror_core::history::{History, KEPT};
use mirror_core::layout::Size;
use mirror_core::live::{Background, Live, Look, ReferenceLine, Rgb, Screen};
use mirror_core::navigator::{ChapterWanted, LookupError, NavView, RequestId};
use mirror_core::output_size::{FrameSize, OutputSize, SizeEvent};
use mirror_core::reference::Reference;
use mirror_core::setup::{Setup, SetupEvent, Switch};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

const QUERIES: &[&str] = &[
    "jn 3 1", "jn 3 4", "gen 1", "gen 2 2", "ex 1 2", "rev 22 2", "jn 9", "nope",
];
const STEPS_PER_SEED: usize = 400;
/// Every monitor a church might plug in, by name; two share a name, as two
/// identical projectors do, and are told apart by position.
const MONITORS: &[(&str, i32)] = &[
    ("eDP-1", 0),
    ("HDMI-1", 1920),
    ("HDMI-1", -1920),
    ("DP-2", 3840),
];

fn monitor_id(index: usize) -> MonitorId {
    let (name, x) = MONITORS[index];
    MonitorId {
        name: name.to_owned(),
        x,
        y: 0,
    }
}

struct Lookup {
    request: RequestId,
    version: String,
    book: Book,
    chapter: ChapterWanted,
}

struct Service {
    engine: Engine,
    pending: Vec<Lookup>,
    /// What the shell saved: the last published snapshot, as JSON.
    saved: Option<String>,
    /// The last setup the shell was given, as JSON.
    saved_setup: Option<String>,
    /// History as the shell saves it after every step, as JSON.
    saved_history: Option<String>,
    latest_request: RequestId,
    /// The lookup for the reference the operator last typed, while it's the
    /// latest: re-asked in another version if they switch mid-lookup.
    typed: Option<(RequestId, Reference)>,
    /// What the shell sees: the monitors, and the one Mirror's window is on.
    monitors: Monitors,
    /// The monitor the Display's window fills, as the shell was told.
    shown: Option<Monitor>,
}

impl Service {
    fn start(
        saved: Option<String>,
        saved_setup: Option<String>,
        saved_history: Option<String>,
    ) -> Self {
        let live = saved
            .as_deref()
            .map_or_else(Live::default, |json| serde_json::from_str(json).unwrap());
        let setup = saved_setup
            .as_deref()
            .map_or_else(Setup::default, |json| serde_json::from_str(json).unwrap());
        let history = saved_history
            .as_deref()
            .map_or_else(History::default, |json| serde_json::from_str(json).unwrap());
        Self {
            engine: Engine::new(live, setup, history, "KJV".to_owned()),
            pending: Vec::new(),
            saved,
            saved_setup,
            saved_history,
            latest_request: RequestId(0),
            typed: None,
            monitors: Monitors::default(),
            shown: None,
        }
    }

    /// The shell tells a new engine about the monitors as soon as it starts.
    fn see(&mut self, monitors: Monitors) -> Vec<Output> {
        self.monitors = monitors.clone();
        self.apply(Input::Monitors(monitors))
    }

    fn apply(&mut self, input: Input) -> Vec<Output> {
        // The reference a lookup this input asks for would be for, if typed.
        let typed = match &input {
            Input::Search(query) => Reference::parse(query).ok(),
            Input::Recall(index) => self.engine.history().entries().get(*index).copied(),
            Input::UseVersion(_)
                if matches!(self.engine.navigator().view(), NavView::Searching) =>
            {
                self.typed.map(|(_, reference)| reference)
            }
            Input::UseVersion(_)
            | Input::Next
            | Input::Previous
            | Input::Select(_)
            | Input::ClearHistory
            | Input::Clear
            | Input::ToggleBlack
            | Input::Restyle(_)
            | Input::Resize(_)
            | Input::Setup(_)
            | Input::Monitors(_)
            | Input::Found { .. } => None,
        };
        let engine = std::mem::replace(
            &mut self.engine,
            Engine::new(
                Live::default(),
                Setup::default(),
                History::default(),
                String::new(),
            ),
        );
        let (engine, outputs) = engine.step(input);
        self.engine = engine;
        for output in &outputs {
            match output {
                Output::Lookup {
                    request,
                    version,
                    book,
                    chapter,
                } => {
                    self.latest_request = *request;
                    self.typed = typed.map(|reference| (*request, reference));
                    self.pending.push(Lookup {
                        request: *request,
                        version: version.clone(),
                        book: *book,
                        chapter: *chapter,
                    });
                }
                Output::Publish(live) => self.saved = Some(serde_json::to_string(live).unwrap()),
                Output::Setup(setup) => {
                    self.saved_setup = Some(serde_json::to_string(setup).unwrap());
                }
                Output::Display(DisplayEffect::Show(monitor)) => self.shown = Some(monitor.clone()),
                Output::Display(DisplayEffect::Hide) => self.shown = None,
            }
        }
        self.saved_history = Some(serde_json::to_string(self.engine.history()).unwrap());
        outputs
    }
}

/// Monitors plugged in and pulled out, rearranged, and Mirror's own window
/// dragged between them (or on one Mirror can't name).
fn arrangement(rng: &mut ChaCha8Rng) -> Monitors {
    let mut all = Vec::new();
    for index in 0..MONITORS.len() {
        if rng.random_bool(0.4) {
            continue;
        }
        let (width, height) = if rng.random_bool(0.8) {
            (1920, 1080)
        } else {
            (1024, 768)
        };
        all.push(Monitor {
            id: monitor_id(index),
            size: Size { width, height },
        });
    }
    let operator = if all.is_empty() || rng.random_bool(0.1) {
        None
    } else {
        Some(all[rng.random_range(0..all.len())].id.clone())
    };
    Monitors { all, operator }
}

fn operator_input(rng: &mut ChaCha8Rng) -> Input {
    match rng.random_range(0..15) {
        0 | 1 => Input::Search(QUERIES[rng.random_range(0..QUERIES.len())].to_owned()),
        13 => Input::Recall(rng.random_range(0..KEPT)),
        14 => Input::ClearHistory,
        2 | 3 => Input::Next,
        4 => Input::Previous,
        5 => Input::Select(rng.random_range(0..5)),
        6 => Input::Clear,
        7 => Input::ToggleBlack,
        8 => {
            let size = if rng.random_bool(0.5) {
                FrameSize::PRESETS[rng.random_range(0..FrameSize::PRESETS.len())]
            } else {
                // Any size at all, as typed or as an odd monitor reports it.
                FrameSize::new(Size {
                    width: rng.random_range(640..=7680),
                    height: rng.random_range(360..=4320),
                })
                .unwrap()
            };
            Input::Resize(match rng.random_range(0..3) {
                0 => SizeEvent::MonitorFound(size),
                1 => SizeEvent::Choose(size),
                _ => SizeEvent::MatchMonitor(size),
            })
        }
        9 => Input::Setup(SetupEvent::SwitchNdi(if rng.random_bool(0.5) {
            Switch::On
        } else {
            Switch::Off
        })),
        10 => Input::Setup(SetupEvent::SwitchDisplay(if rng.random_bool(0.5) {
            Switch::On
        } else {
            Switch::Off
        })),
        11 => Input::Setup(SetupEvent::ChooseMonitor(monitor_id(
            rng.random_range(0..MONITORS.len()),
        ))),
        _ => {
            if rng.random_bool(0.5) {
                Input::UseVersion(["KJV", "WEB"][rng.random_range(0..2)].to_owned())
            } else {
                Input::Restyle(Look {
                    reference: ReferenceLine::Hidden,
                    background: Background::Solid {
                        colour: Rgb(rng.random(), 0, 0),
                    },
                    ..Look::default()
                })
            }
        }
    }
}

/// What must hold after any operator input.
fn check_operator_step(
    context: &str,
    before: &Live,
    input: &Input,
    after: &Live,
    outputs: &[Output],
) {
    if let Input::Setup(_) | Input::Monitors(_) | Input::ClearHistory = input {
        assert_eq!(after, before, "{context}: {input:?} changed live");
        assert!(
            !outputs
                .iter()
                .any(|output| matches!(output, Output::Publish(_))),
            "{context}: {input:?} published live"
        );
    }
    if matches!(before.screen, Screen::Black { .. }) && *input != Input::ToggleBlack {
        assert!(
            matches!(after.screen, Screen::Black { .. }),
            "{context}: black was lifted without toggling it"
        );
    }
    let frame = after.size.frame().size();
    assert!(
        frame.width.is_multiple_of(2) && frame.height.is_multiple_of(2),
        "{context}: an uneven frame size {frame:?}"
    );
    if let Input::Resize(event) = input {
        assert_eq!(
            (&after.screen, &after.look),
            (&before.screen, &before.look),
            "{context}: resizing changed the screen"
        );
        if let (OutputSize::Chosen { .. }, SizeEvent::MonitorFound(_)) = (before.size, event) {
            assert_eq!(
                after.size, before.size,
                "{context}: the monitor replaced a chosen size"
            );
        }
    }
}

/// Where the Display must be, worked out from what the operator chose and
/// what the shell sees: the chosen monitor, found by name and position (or
/// by name alone, if it moved and no other has that name), unless it's the
/// one Mirror's own window is on.
fn display_place(setup: &Setup, monitors: &Monitors) -> Option<Monitor> {
    if setup.display == Switch::Off {
        return None;
    }
    let chosen = setup.monitor.as_ref()?;
    let same_name: Vec<&Monitor> = monitors
        .all
        .iter()
        .filter(|monitor| monitor.id.name == chosen.name)
        .collect();
    let found = monitors
        .all
        .iter()
        .find(|monitor| monitor.id == *chosen)
        .or(match same_name.as_slice() {
            [only] => Some(*only),
            _ => None,
        })?;
    let operator = monitors.operator.as_ref()?;
    (*operator != found.id).then(|| found.clone())
}

fn check_display(context: &str, service: &Service) {
    if let Some(shown) = &service.shown {
        assert!(
            service.monitors.all.contains(shown),
            "{context}: the Display is on a monitor that isn't connected: {shown:?}"
        );
        assert_ne!(
            service.monitors.operator.as_ref(),
            Some(&shown.id),
            "{context}: the Display is on the operator's monitor"
        );
        assert!(
            service.monitors.operator.is_some(),
            "{context}: the Display showed without knowing the operator's monitor"
        );
    }
    assert_eq!(
        service.shown,
        display_place(service.engine.setup(), &service.monitors),
        "{context}: the Display isn't where it should be"
    );
}

fn check_history(context: &str, history: &History) {
    let entries = history.entries();
    assert!(entries.len() <= KEPT, "{context}: history holds too many");
    assert!(
        entries
            .iter()
            .enumerate()
            .all(|(index, entry)| !entries[..index].contains(entry)),
        "{context}: history holds a reference twice"
    );
}

/// Only a lookup the operator typed adds to history, and only clearing
/// empties it: nothing else the operator does touches it.
fn check_operator_history(context: &str, input: &Input, after: &History, before: &History) {
    if *input == Input::ClearHistory {
        assert!(
            after.entries().is_empty(),
            "{context}: clearing left history behind"
        );
    } else {
        assert_eq!(after, before, "{context}: {input:?} changed history");
    }
}

/// A recall is the same as typing the entry again: the same engine and the
/// same outputs.
fn check_recall(context: &str, engine: &Engine, index: usize) {
    let recalled = engine.clone().step(Input::Recall(index));
    match engine.history().entries().get(index) {
        Some(reference) => assert_eq!(
            recalled,
            engine.clone().step(Input::Search(reference.to_string())),
            "{context}: recalling {reference} isn't the same as typing it"
        ),
        None => assert_eq!(
            recalled,
            (engine.clone(), vec![]),
            "{context}: recalling an empty number did something"
        ),
    }
}

/// The process dies: lookups in flight are lost, and the Display's window
/// goes with it. The new one starts from what was saved, and sees the same
/// monitors.
fn restart(context: &str, crashed: &Service) -> Service {
    let mut service = Service::start(
        crashed.saved.clone(),
        crashed.saved_setup.clone(),
        crashed.saved_history.clone(),
    );
    let expected = service
        .saved
        .as_deref()
        .map_or_else(Live::default, |json| serde_json::from_str(json).unwrap());
    assert_eq!(
        service.engine.live(),
        &expected,
        "{context}: restart lost the screen"
    );
    assert_eq!(
        service.engine.setup(),
        crashed.engine.setup(),
        "{context}: restart lost the setup"
    );
    assert_eq!(
        service.engine.history(),
        crashed.engine.history(),
        "{context}: restart lost the history"
    );
    let outputs = service.see(crashed.monitors.clone());
    assert!(
        !outputs
            .iter()
            .any(|output| matches!(output, Output::Publish(_))),
        "{context}: seeing the monitors published live"
    );
    check_display(context, &service);
    service
}

fn run(seed: u64) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut service = Service::start(None, None, None);
    let mut last_revision = service.engine.live().revision;

    for step in 0..STEPS_PER_SEED {
        let context = format!("seed {seed}, step {step}");
        let before = service.engine.live().clone();
        let history_before = service.engine.history().clone();
        let typed = service.typed;
        let roll = rng.random_range(0..100);

        let outputs = if roll < 3 {
            service = restart(&context, &service);
            continue;
        } else if roll < 45 && !service.pending.is_empty() {
            // A lookup finishes, in any order; a few fail or vanish.
            let Lookup {
                request,
                version,
                book,
                chapter,
            } = service
                .pending
                .remove(rng.random_range(0..service.pending.len()));
            if rng.random_bool(0.1) {
                continue;
            }
            let result = if rng.random_bool(0.1) {
                Err(LookupError::Unreadable("disk".to_owned()))
            } else {
                support::lookup(&version, book, chapter)
            };
            let stale = request != service.latest_request;
            let found = result.is_ok();
            let outputs = service.apply(Input::Found { request, result });
            if service.engine.history() != &history_before {
                let recorded = typed.filter(|(typed, _)| found && *typed == request);
                let Some((_, reference)) = recorded else {
                    panic!("{context}: history changed without a typed reference being found");
                };
                assert_eq!(
                    service.engine.history().entries().first(),
                    Some(&reference),
                    "{context}: the reference found isn't at the top of history"
                );
            }
            if stale {
                assert!(
                    outputs.is_empty(),
                    "{context}: a stale reply changed something"
                );
            }
            outputs
        } else if roll < 52 {
            // Monitors come and go, and the operator moves Mirror's window.
            let monitors = arrangement(&mut rng);
            let input = Input::Monitors(monitors.clone());
            service.monitors = monitors;
            let outputs = service.apply(input.clone());
            check_operator_step(&context, &before, &input, service.engine.live(), &outputs);
            outputs
        } else {
            let input = operator_input(&mut rng);
            if let Input::Recall(index) = input {
                check_recall(&context, &service.engine, index);
            }
            let outputs = service.apply(input.clone());
            check_operator_step(&context, &before, &input, service.engine.live(), &outputs);
            check_operator_history(&context, &input, service.engine.history(), &history_before);
            outputs
        };

        for output in outputs {
            if let Output::Publish(live) = output {
                assert!(
                    live.revision > last_revision,
                    "{context}: revision went backwards"
                );
                last_revision = live.revision;
                assert_eq!(
                    &live,
                    service.engine.live(),
                    "{context}: published something else"
                );
            }
        }
        check_display(&context, &service);
        check_history(&context, service.engine.history());
        if let Screen::Showing { slide } = &service.engine.live().screen {
            let version = slide.text.split(' ').next().unwrap_or_default();
            assert!(
                ["KJV", "WEB"].contains(&version),
                "{context}: not a verse: {}",
                slide.text
            );
            assert!(
                slide.label.ends_with(version),
                "{context}: label and text disagree"
            );
        }
    }
}

#[test]
fn services_survive_anything() {
    if let Ok(seed) = std::env::var("MIRROR_SIM_SEED") {
        run(seed.parse().expect("MIRROR_SIM_SEED is a number"));
        return;
    }
    let seeds = std::env::var("MIRROR_SIM_SEEDS")
        .map_or(200, |n| n.parse().expect("MIRROR_SIM_SEEDS is a number"));
    for seed in 0..seeds {
        run(seed);
    }
}
