//! The backgrounds the operator can pick from.

use mirror_core::live::{Background, Rgb};

/// A named background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub name: &'static str,
    pub background: Background,
}

const fn gradient(name: &'static str, top: Rgb, bottom: Rgb) -> Preset {
    Preset {
        name,
        background: Background::Gradient { top, bottom },
    }
}

/// Dark enough that white text reads on all of them.
pub const BACKGROUNDS: [Preset; 6] = [
    Preset {
        name: "Black",
        background: Background::Solid { colour: Rgb::BLACK },
    },
    gradient("Night", Rgb(22, 30, 48), Rgb(4, 6, 12)),
    gradient("Deep blue", Rgb(20, 44, 92), Rgb(5, 12, 34)),
    gradient("Plum", Rgb(60, 22, 64), Rgb(16, 6, 22)),
    gradient("Forest", Rgb(18, 52, 38), Rgb(4, 16, 12)),
    gradient("Ember", Rgb(84, 30, 14), Rgb(22, 8, 4)),
];

/// The preset with this background, if any.
#[must_use]
pub fn position(background: Background) -> Option<usize> {
    BACKGROUNDS
        .iter()
        .position(|preset| preset.background == background)
}
