//! A service, end to end: the operator finds verses in real Bible files, the
//! output sends them over the real NDI runtime, and a receiver (standing in
//! for OBS) gets the frames. Switching NDI off takes the source away from
//! OBS, and back on brings it back. Restarting Mirror brings back what was
//! live, on the outputs that were on, with the Display's monitor.
//!
//! The NDI test needs the runtime: CI sets `MIRROR_REQUIRE_NDI=1` where it's
//! installed, so a missing runtime there fails instead of skipping.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::path::Path;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use mirror::output::{Config, Health, Output, Report};
use mirror::shell::{Outgoing, Shell};
use mirror::store::Store;
use mirror_bible::Library;
use mirror_core::display::MonitorId;
use mirror_core::engine::Input;
use mirror_core::layout::Size;
use mirror_core::live::{Live, Resume, Screen, Slide};
use mirror_core::output_size::{FrameSize, OutputSize, SizeEvent};
use mirror_core::setup::{Setup, SetupEvent, Switch};
use mirror_ndi::{Ndi, Receiver};
use mirror_render::Renderer;

const SIZE: Size = Size {
    width: 640,
    height: 360,
};
/// An uneven size, as half a 1366×768 laptop, picked mid-service. NDI (and
/// OBS) only carry even sizes, so OBS gets it rounded down: [`RESIZED`].
const UNEVEN: Size = Size {
    width: 683,
    height: 384,
};
const RESIZED: Size = Size {
    width: 682,
    height: 384,
};

fn bibles(folder: &Path) -> Library {
    let connection = rusqlite::Connection::open(folder.join("KJV.sqlite")).unwrap();
    connection
        .execute_batch(include_str!(
            "../../mirror-bible/tests/fixtures/openlp-schema.sql"
        ))
        .unwrap();
    connection
        .execute_batch(include_str!(
            "../../mirror-bible/tests/fixtures/kjv-sample.sql"
        ))
        .unwrap();
    Library::open(folder).unwrap().0
}

fn showing(label: &str, text: &str) -> Screen {
    Screen::Showing {
        slide: Slide {
            text: text.to_owned(),
            label: label.to_owned(),
        },
    }
}

#[test]
fn a_restart_comes_back_showing_what_was_live() {
    let projector = MonitorId {
        name: "HDMI-1".to_owned(),
        x: 1920,
        y: 0,
    };
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("state").join("live.json");
    let published = Arc::new(Mutex::new(Vec::<Live>::new()));
    let setups = Arc::new(Mutex::new(Vec::<Setup>::new()));
    let record = {
        let published = published.clone();
        let setups = setups.clone();
        Box::new(move |sent: Outgoing<'_>| match sent {
            Outgoing::Live(live) => published.lock().unwrap().push(live.clone()),
            Outgoing::Setup(setup) => setups.lock().unwrap().push(setup.clone()),
            Outgoing::Display(_) => {}
        })
    };

    let mut shell = Shell::new(bibles(folder.path()), Store::new(state.clone()), record);
    shell.handle(Input::Search("jn 3 16".to_owned()));
    shell.handle(Input::Next);
    shell.handle(Input::ToggleBlack);
    shell.handle(Input::Setup(SetupEvent::SwitchNdi(Switch::Off)));
    shell.handle(Input::Setup(SetupEvent::SwitchDisplay(Switch::On)));
    shell.handle(Input::Setup(SetupEvent::ChooseMonitor(projector.clone())));
    let before = shell.engine().live().clone();
    drop(shell);

    let only_display = Setup {
        ndi: Switch::Off,
        display: Switch::On,
        monitor: None,
    };
    assert_eq!(
        *setups.lock().unwrap(),
        [
            Setup {
                display: Switch::Off,
                ..only_display.clone()
            },
            only_display.clone(),
            Setup {
                monitor: Some(projector.clone()),
                ..only_display
            },
        ]
    );

    let screens: Vec<Screen> = published
        .lock()
        .unwrap()
        .iter()
        .map(|live| live.screen.clone())
        .collect();
    let john_3_17 = "For God sent not his Son into the world to condemn the world; but that the world through him might be saved.";
    assert_eq!(
        screens,
        [
            showing(
                "John 3:16 KJV",
                "For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life."
            ),
            showing("John 3:17 KJV", john_3_17),
            Screen::Black {
                resume: Resume::Showing {
                    slide: Slide {
                        text: john_3_17.to_owned(),
                        label: "John 3:17 KJV".to_owned(),
                    }
                }
            },
        ]
    );

    let reopened = Library::open(folder.path()).unwrap().0;
    let restarted = Shell::new(reopened, Store::new(state), Box::new(|_: Outgoing<'_>| {}));
    assert_eq!(restarted.engine().live(), &before);
    assert_eq!(restarted.engine().setup().ndi, Switch::Off);
    assert_eq!(restarted.engine().setup().display, Switch::On);
    assert_eq!(restarted.engine().display().chosen(), Some(&projector));
    assert_eq!(restarted.engine().navigator().version(), "KJV");
}

#[test]
fn history_keeps_the_references_looked_up_across_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("live.json");
    let mut shell = Shell::new(
        bibles(folder.path()),
        Store::new(state.clone()),
        Box::new(|_: Outgoing<'_>| {}),
    );
    shell.handle(Input::Search("jn 3 16".to_owned()));
    shell.handle(Input::Next);
    shell.handle(Input::Search("ps 23".to_owned()));
    shell.handle(Input::Search("xyz 1".to_owned()));
    shell.handle(Input::Search("jn 3 99".to_owned()));
    shell.handle(Input::Search("jn 3 16".to_owned()));
    let looked_up = |shell: &Shell| -> Vec<String> {
        shell
            .engine()
            .history()
            .entries()
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    // Newest first; arrows and lookups that find nothing add nothing, and a
    // repeat moves to the top.
    assert_eq!(looked_up(&shell), ["John 3:16", "Psalms 23"]);
    drop(shell);

    let reopened = Library::open(folder.path()).unwrap().0;
    let restarted = Shell::new(reopened, Store::new(state), Box::new(|_: Outgoing<'_>| {}));
    assert_eq!(looked_up(&restarted), ["John 3:16", "Psalms 23"]);
}

#[test]
fn recalling_history_is_the_same_as_looking_it_up_again() {
    let folder = tempfile::tempdir().unwrap();
    let mut shell = Shell::new(
        bibles(folder.path()),
        Store::new(folder.path().join("live.json")),
        Box::new(|_: Outgoing<'_>| {}),
    );
    shell.handle(Input::Search("jn 3 16".to_owned()));
    shell.handle(Input::Search("ps 23".to_owned()));

    // Alt 2: the second newest goes live and moves to the top.
    shell.handle(Input::Recall(1));
    let john_3_16 = "For God so loved the world, that he gave his only begotten Son, that whosoever believeth in him should not perish, but have everlasting life.";
    assert_eq!(
        shell.engine().live().screen,
        showing("John 3:16 KJV", john_3_16)
    );
    let entries = shell.engine().history().entries();
    assert_eq!(entries[0].to_string(), "John 3:16");
    assert!(shell.engine().is_live(entries[0]));
    assert!(!shell.engine().is_live(entries[1]));

    // A typo leaves the verse live, and its entry still says so.
    shell.handle(Input::Search("jn 3 3 3".to_owned()));
    assert!(
        shell
            .engine()
            .is_live(shell.engine().history().entries()[0])
    );

    // While black, recalling changes what comes back, and stays black.
    shell.handle(Input::ToggleBlack);
    shell.handle(Input::Recall(1));
    assert_eq!(
        shell.engine().live().screen,
        Screen::Black {
            resume: Resume::Showing {
                slide: Slide {
                    text: "A Psalm of David. The LORD is my shepherd; I shall not want.".to_owned(),
                    label: "Psalms 23:1 KJV".to_owned(),
                }
            }
        }
    );

    // Black shows no verse, so no entry is live.
    assert!(
        shell
            .engine()
            .history()
            .entries()
            .iter()
            .all(|entry| !shell.engine().is_live(*entry))
    );

    // A number with nothing behind it does nothing.
    let before = shell.engine().clone();
    shell.handle(Input::Recall(8));
    assert_eq!(shell.engine(), &before);
}

#[test]
fn clearing_history_empties_it_for_good_and_leaves_live_alone() {
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("live.json");
    let mut shell = Shell::new(
        bibles(folder.path()),
        Store::new(state.clone()),
        Box::new(|_: Outgoing<'_>| {}),
    );
    shell.handle(Input::Search("jn 3 16".to_owned()));
    shell.handle(Input::Search("ps 23".to_owned()));
    let live = shell.engine().live().clone();
    assert_eq!(shell.engine().history().entries().len(), 2);

    shell.handle(Input::ClearHistory);
    assert!(shell.engine().history().entries().is_empty());
    assert_eq!(shell.engine().live(), &live);
    drop(shell);

    // The empty history is what was saved: a restart doesn't bring it back.
    let reopened = Library::open(folder.path()).unwrap().0;
    let restarted = Shell::new(reopened, Store::new(state), Box::new(|_: Outgoing<'_>| {}));
    assert!(restarted.engine().history().entries().is_empty());
    assert_eq!(restarted.engine().live(), &live);
}

/// A `live.json` from before "follows the monitor" was renamed from `display`.
const SAVED_AS_DISPLAY: &str = r#"{
  "live": {
    "revision": 7,
    "screen": { "kind": "clear" },
    "look": {
      "scale": 100,
      "reference": "shown",
      "background": { "kind": "solid", "colour": [0, 0, 0] },
      "darken": 0,
      "text": [255, 255, 255]
    },
    "size": { "kind": "display", "size": { "width": 1366, "height": 768 } }
  },
  "version": "KJV"
}"#;

#[test]
fn an_upgrade_keeps_the_size_that_followed_the_monitor() {
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("live.json");
    std::fs::write(&state, SAVED_AS_DISPLAY).unwrap();

    let shell = Shell::new(
        bibles(folder.path()),
        Store::new(state),
        Box::new(|_: Outgoing<'_>| {}),
    );

    // Saves from before history start with none.
    assert!(shell.engine().history().entries().is_empty());
    // Saves from before the Display have it switched off, with no monitor.
    assert_eq!(shell.engine().setup(), &Setup::default());
    assert_eq!(shell.engine().setup().display, Switch::Off);
    assert_eq!(
        shell.engine().live().size,
        OutputSize::Monitor {
            size: FrameSize::new(Size {
                width: 1366,
                height: 768
            })
            .unwrap()
        }
    );
}

#[test]
fn obs_receives_the_verse_the_operator_finds() {
    let ndi = match Ndi::load() {
        Ok(ndi) => ndi,
        Err(error) if std::env::var_os("MIRROR_REQUIRE_NDI").is_none() => {
            eprintln!("skipped: {error}");
            return;
        }
        Err(error) => panic!("MIRROR_REQUIRE_NDI is set but {error}"),
    };
    let folder = tempfile::tempdir().unwrap();
    let name = format!("Mirror service {}", std::process::id());
    let (reports, reported) = mpsc::channel();
    let output = Output::spawn(
        Config {
            name: name.clone(),
            preview: Size {
                width: 320,
                height: 180,
            },
        },
        Live {
            size: OutputSize::Chosen {
                size: FrameSize::new(SIZE).unwrap(),
            },
            ..Live::default()
        },
        Switch::On,
        Box::new(move |report| {
            if let Report::Health(health) = report {
                drop(reports.send(health));
            }
        }),
    )
    .unwrap();
    let feed = output.feed();
    let mut shell = Shell::new(
        bibles(folder.path()),
        Store::new(folder.path().join("live.json")),
        Box::new(move |sent: Outgoing<'_>| feed.send(sent)),
    );
    let mut obs = Receiver::connect(ndi.clone(), &name, 10_000).expect("OBS finds the source");

    shell.handle(Input::Resize(SizeEvent::Choose(
        FrameSize::new(SIZE).unwrap(),
    )));
    shell.handle(Input::Search("ps 23".to_owned()));
    let expected = drawn(&shell, SIZE);
    receives(&mut obs, &expected, SIZE, "Psalm 23:1");

    assert!(
        reports_within(
            &reported,
            |health| matches!(health, Health::Sending { receivers, size } if *receivers >= 1 && *size == SIZE)
        ),
        "the window is told OBS is receiving"
    );

    shell.handle(Input::ToggleBlack);
    let black = drawn(&shell, SIZE);
    receives(&mut obs, &black, SIZE, "black");

    // Picking a new size mid-service: the same source, still black, at the new size.
    shell.handle(Input::Resize(SizeEvent::Choose(
        FrameSize::new(UNEVEN).unwrap(),
    )));
    assert!(matches!(shell.engine().live().screen, Screen::Black { .. }));
    let resized = drawn(&shell, RESIZED);
    receives(&mut obs, &resized, RESIZED, "black at the new size");
    shell.handle(Input::ToggleBlack);
    let lifted = drawn(&shell, RESIZED);
    receives(&mut obs, &lifted, RESIZED, "Psalm 23:1 at the new size");

    // Switched off, OBS gets nothing, though verses still go live.
    shell.handle(Input::Setup(SetupEvent::SwitchNdi(Switch::Off)));
    assert!(
        reports_within(&reported, |health| *health == Health::Off),
        "the window is told NDI is off"
    );
    drain(&mut obs);
    shell.handle(Input::Next);
    assert!(
        obs.next_frame(1_000).is_none(),
        "OBS still receives frames with NDI off"
    );
    drop(obs);

    // Back on: the same source, showing what went live while it was off.
    shell.handle(Input::Setup(SetupEvent::SwitchNdi(Switch::On)));
    let mut obs = Receiver::connect(ndi, &name, 10_000).expect("OBS finds the source again");
    let psalm_23_2 = drawn(&shell, RESIZED);
    receives(
        &mut obs,
        &psalm_23_2,
        RESIZED,
        "Psalm 23:2 after NDI came back",
    );
    drop(output);
}

/// What OBS should receive for what's live, at `size`.
fn drawn(shell: &Shell, size: Size) -> Vec<u8> {
    Renderer::new()
        .render(shell.engine().live(), size)
        .unwrap()
        .bgra()
}

/// Whether the output reports a health matching `wanted` within 10 seconds.
fn reports_within(reported: &mpsc::Receiver<Health>, wanted: impl Fn(&Health) -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    std::iter::from_fn(|| {
        reported
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .ok()
    })
    .any(|health| wanted(&health))
}

/// Takes the frames still in flight, until none arrives for half a second
/// (giving up after 10 seconds, when the assertion after it fails).
fn drain(obs: &mut Receiver) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline && obs.next_frame(500).is_some() {}
}

/// Waits for `obs` to receive a frame close to `expected` (NDI compresses
/// frames, and the output crossfades, so frames arrive close, then exact).
fn receives(obs: &mut Receiver, expected: &[u8], size: Size, what: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut closest = u64::MAX;
    while Instant::now() < deadline {
        let Some(frame) = obs.next_frame(200) else {
            continue;
        };
        if frame.size != size {
            continue; // Frames of the old size still in flight.
        }
        let total: u64 = frame
            .bgra
            .iter()
            .zip(expected)
            .map(|(a, b)| u64::from(a.abs_diff(*b)))
            .sum();
        closest = closest.min(total / u64::try_from(expected.len()).unwrap());
        if closest <= 4 {
            return;
        }
    }
    panic!("OBS never received {what}: the closest frame differed by {closest} on average");
}
