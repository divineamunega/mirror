//! What the operator sees and OBS receives.
//!
//! Golden frames catch any change to how verses look. When a change is
//! intended, rerun with `MIRROR_BLESS=1` and review the new PNGs in the diff.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test fails by panicking"
)]

use std::path::PathBuf;

use mirror_core::fade::Progress;
use mirror_core::layout::{Layout, Size};
use mirror_core::live::{
    Background, Darken, Live, Look, ReferenceLine, Resume, Rgb, Screen, Slide, TextScale,
};
use mirror_render::{Frame, Renderer};

const SIZE: Size = Size {
    width: 640,
    height: 360,
};

fn showing(text: &str, look: Look) -> Live {
    Live {
        screen: Screen::Showing {
            slide: Slide {
                text: text.to_owned(),
                label: "John 3:16 KJV".to_owned(),
            },
        },
        look,
        ..Live::default()
    }
}

fn png(frame: &Frame) -> Vec<u8> {
    let mut bytes = Vec::new();
    let size = frame.size();
    let mut encoder = png::Encoder::new(&mut bytes, size.width, size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(frame.rgba()).unwrap();
    writer.finish().unwrap();
    bytes
}

fn decode(bytes: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    pixels
}

/// Compares against `tests/golden/<name>.png`, allowing tiny rounding differences.
fn assert_golden(name: &str, frame: &Frame) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/golden/{name}.png"));
    if std::env::var_os("MIRROR_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, png(frame)).unwrap();
        return;
    }
    let expected = std::fs::read(&path)
        .unwrap_or_else(|_| panic!("{} is missing: run with MIRROR_BLESS=1", path.display()));
    let expected = decode(&expected);
    assert_eq!(expected.len(), frame.rgba().len(), "{name}: size changed");
    let differing = expected
        .chunks_exact(4)
        .zip(frame.rgba().chunks_exact(4))
        .filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 2))
        .count();
    let allowed = expected.len() / 4 / 1000;
    assert!(
        differing <= allowed,
        "{name}: {differing} pixels changed. If intended, rerun with MIRROR_BLESS=1"
    );
}

#[test]
fn golden_frames() {
    let mut renderer = Renderer::new();
    let long = "For God so loved the world, that he gave his only begotten Son, that whosoever \
                believeth in him should not perish, but have everlasting life. For God sent not his \
                Son into the world to condemn the world; but that the world through him might be saved.";
    let warm = Look {
        background: Background::Gradient {
            top: Rgb(120, 60, 20),
            bottom: Rgb(20, 10, 40),
        },
        darken: Darken::clamped(30),
        reference: ReferenceLine::Hidden,
        scale: TextScale::clamped(80),
        ..Look::default()
    };
    let black = Live {
        screen: Screen::Black {
            resume: Resume::Clear,
        },
        look: warm,
        ..Live::default()
    };
    let cases = [
        ("long-verse", showing(long, Look::default())),
        ("short-verse-warm", showing("Jesus wept.", warm)),
        ("black", black),
    ];
    for (name, live) in cases {
        assert_golden(name, &renderer.render(&live, SIZE).unwrap());
    }
}

/// The preview is shrunk once, straight to the pixels its box has, so the
/// window draws it 1:1. It keeps the frame's shape and is never enlarged.
#[test]
fn the_preview_fits_its_box_exactly() {
    let mut renderer = Renderer::new();
    let frame = renderer
        .render(&showing("Jesus wept.", Look::default()), SIZE)
        .unwrap();
    let odd_box = Size {
        width: 301,
        height: 200,
    };
    let fitted = SIZE.fitted_into(odd_box);
    assert_eq!(
        fitted,
        Size {
            width: 301,
            height: 169
        }
    );
    assert_golden("preview", &frame.shrunk(fitted).unwrap());
    let tall_box = Size {
        width: 400,
        height: 100,
    };
    assert_eq!(
        SIZE.fitted_into(tall_box),
        Size {
            width: 177,
            height: 100
        }
    );
    let huge_box = Size {
        width: 4000,
        height: 4000,
    };
    assert_eq!(SIZE.fitted_into(huge_box), SIZE);
}

#[test]
fn crossfades_from_one_frame_to_the_next() {
    let mut renderer = Renderer::new();
    let from = renderer.render(&Live::default(), SIZE).unwrap();
    let to = renderer
        .render(&showing("Jesus wept.", Look::default()), SIZE)
        .unwrap();
    assert_eq!(from.blend(&to, Progress(0)), from);
    assert_eq!(from.blend(&to, Progress::DONE), to);
    let halfway = from.blend(&to, Progress(500));
    assert_ne!(halfway, from);
    assert_ne!(halfway, to);
}

mod fitting {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(12))]

        /// Whatever the verse and text size, text stays inside its box (plus its shadow).
        #[test]
        fn text_stays_inside_its_box(words in 1usize..120, scale in 50u16..=100) {
            let text = "Selah ".repeat(words);
            let look = Look {
                reference: ReferenceLine::Hidden,
                scale: TextScale::clamped(scale),
                ..Look::default()
            };
            let live = showing(text.trim(), look);
            let frame = Renderer::new().render(&live, SIZE).unwrap();
            let text_box = Layout::STANDARD.text_box(SIZE);
            let slack = 8;
            for (index, pixel) in frame.rgba().chunks_exact(4).enumerate() {
                if pixel[..3] == [0, 0, 0] {
                    continue;
                }
                let index = u32::try_from(index).unwrap();
                let (x, y) = (index % SIZE.width, index / SIZE.width);
                prop_assert!(
                    x + slack >= text_box.x && x <= text_box.x + text_box.width + slack
                        && y + slack >= text_box.y && y <= text_box.y + text_box.height + slack,
                    "ink at ({x}, {y}) outside {text_box:?}"
                );
            }
        }
    }
}
