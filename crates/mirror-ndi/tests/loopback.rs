//! Sends a rendered verse through the real NDI runtime and receives it back,
//! as OBS would. Needs the NDI runtime: CI sets `MIRROR_REQUIRE_NDI=1` where
//! it's installed, so a missing runtime there fails instead of skipping.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stderr,
    reason = "a test fails by panicking"
)]

use std::time::{Duration, Instant};

use mirror_core::layout::Size;
use mirror_core::live::{Live, Screen, Slide};
use mirror_ndi::{Ndi, Receiver, Sender};
use mirror_render::Renderer;

#[test]
fn obs_receives_the_frame_mirror_sends() {
    let ndi = match Ndi::load() {
        Ok(ndi) => ndi,
        Err(error) if std::env::var_os("MIRROR_REQUIRE_NDI").is_none() => {
            eprintln!("skipped: {error}");
            return;
        }
        Err(error) => panic!("MIRROR_REQUIRE_NDI is set but {error}"),
    };
    let size = Size {
        width: 320,
        height: 180,
    };
    let live = Live {
        screen: Screen::Showing {
            slide: Slide {
                text: "The LORD is my shepherd; I shall not want.".to_owned(),
                label: "Psalms 23:1 KJV".to_owned(),
            },
        },
        ..Live::default()
    };
    let frame = Renderer::new().render(&live, size).unwrap().bgra();

    let name = format!("Mirror loopback {}", std::process::id());
    let mut sender = Sender::new(ndi.clone(), &name).unwrap();
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let sending = std::thread::spawn({
        let frame = frame.clone();
        move || {
            let deadline = Instant::now() + Duration::from_secs(15);
            while Instant::now() < deadline && stopped.try_recv().is_err() {
                sender.send(&frame, size).unwrap();
                std::thread::sleep(Duration::from_millis(33));
            }
        }
    });

    let mut receiver =
        Receiver::connect(ndi, &name, 10_000).expect("the source appears on the network");
    let arrived = (0..300)
        .find_map(|_| receiver.next_frame(100))
        .expect("a frame arrives");
    assert_eq!(arrived.size, size);
    // NDI compresses frames, so compare on average rather than exactly.
    let total: u64 = arrived
        .bgra
        .iter()
        .zip(&frame)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean = total / u64::try_from(frame.len()).unwrap();
    assert!(mean <= 6, "received frame differs by {mean} on average");
    stop.send(()).unwrap();
    drop(receiver);
    sending.join().unwrap();
}
