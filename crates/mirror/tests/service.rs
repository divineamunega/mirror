//! A service, end to end: the operator finds verses in real Bible files, the
//! output sends them over the real NDI runtime, and a receiver (standing in
//! for OBS) gets the frames. Restarting Mirror brings back what was live.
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
use mirror::shell::Shell;
use mirror::store::Store;
use mirror_bible::Library;
use mirror_core::engine::Input;
use mirror_core::layout::Size;
use mirror_core::live::{Live, Resume, Screen, Slide};
use mirror_core::output_size::{FrameSize, OutputSize, SizeEvent};
use mirror_ndi::{Ndi, Receiver};
use mirror_render::Renderer;

const SIZE: Size = Size {
    width: 640,
    height: 360,
};
/// An uneven size, as on a 1366×768 laptop, picked mid-service.
const RESIZED: Size = Size {
    width: 683,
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
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("state").join("live.json");
    let published = Arc::new(Mutex::new(Vec::<Live>::new()));
    let record = {
        let published = published.clone();
        Box::new(move |live: &Live| published.lock().unwrap().push(live.clone()))
    };

    let mut shell = Shell::new(bibles(folder.path()), Store::new(state.clone()), record);
    shell.handle(Input::Search("jn 3 16".to_owned()));
    shell.handle(Input::Next);
    shell.handle(Input::ToggleBlack);
    let before = shell.engine().live().clone();
    drop(shell);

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
    let restarted = Shell::new(reopened, Store::new(state), Box::new(|_: &Live| {}));
    assert_eq!(restarted.engine().live(), &before);
    assert_eq!(restarted.engine().navigator().version(), "KJV");
}

/// A `live.json` from before "follows the screen" was renamed from `display`.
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
fn an_upgrade_keeps_the_size_that_followed_the_screen() {
    let folder = tempfile::tempdir().unwrap();
    let state = folder.path().join("live.json");
    std::fs::write(&state, SAVED_AS_DISPLAY).unwrap();

    let shell = Shell::new(
        bibles(folder.path()),
        Store::new(state),
        Box::new(|_: &Live| {}),
    );

    assert_eq!(
        shell.engine().live().size,
        OutputSize::Screen {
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
            size: mirror_core::output_size::OutputSize::Chosen {
                size: FrameSize::new(SIZE).unwrap(),
            },
            ..Live::default()
        },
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
        Box::new(move |live: &Live| feed.show(live.clone())),
    );
    let mut obs = Receiver::connect(ndi, &name, 10_000).expect("OBS finds the source");

    shell.handle(Input::Resize(SizeEvent::Choose(
        FrameSize::new(SIZE).unwrap(),
    )));
    shell.handle(Input::Search("ps 23".to_owned()));
    let expected = Renderer::new()
        .render(shell.engine().live(), SIZE)
        .unwrap()
        .bgra();
    receives(&mut obs, &expected, SIZE, "Psalm 23:1");

    let deadline = Instant::now() + Duration::from_secs(10);
    let watched = std::iter::from_fn(|| {
        reported
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .ok()
    })
    .any(|health| matches!(health, Health::Sending { receivers, size } if receivers >= 1 && size == SIZE));
    assert!(watched, "the window is told OBS is receiving");

    shell.handle(Input::ToggleBlack);
    let black = Renderer::new()
        .render(shell.engine().live(), SIZE)
        .unwrap()
        .bgra();
    receives(&mut obs, &black, SIZE, "black");

    // Picking a new size mid-service: the same source, still black, at the new size.
    shell.handle(Input::Resize(SizeEvent::Choose(
        FrameSize::new(RESIZED).unwrap(),
    )));
    assert!(matches!(shell.engine().live().screen, Screen::Black { .. }));
    let resized = Renderer::new()
        .render(shell.engine().live(), RESIZED)
        .unwrap()
        .bgra();
    receives(&mut obs, &resized, RESIZED, "black at the new size");
    shell.handle(Input::ToggleBlack);
    let lifted = Renderer::new()
        .render(shell.engine().live(), RESIZED)
        .unwrap()
        .bgra();
    receives(&mut obs, &lifted, RESIZED, "Psalm 23:1 at the new size");
    drop(output);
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
