//! Where text goes on the screen, and how big it is, as proportions of the
//! frame so every output resolution looks the same.

use serde::{Deserialize, Serialize};

/// Proportions of the output frame, so every resolution looks the same.
/// Values are in thousandths of the frame's width or height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub margin_left: u16,
    pub margin_right: u16,
    pub margin_top: u16,
    /// Leaves room for the reference line.
    pub margin_bottom: u16,
    /// Line height, in thousandths of the font size.
    pub line_height: u16,
    /// The largest font size, in thousandths of the frame height.
    pub max_font: u16,
    /// The smallest font size in pixels: text below this is unreadable on a TV.
    pub min_font_px: u16,
    /// Reference line font size, in thousandths of the frame height.
    pub reference_font: u16,
    /// Distance of the reference line's baseline from the bottom edge.
    pub reference_bottom: u16,
}

impl Layout {
    /// The layout the Python Bible Projector used, which looked right on the church TVs.
    pub const STANDARD: Self = Self {
        margin_left: 50,
        margin_right: 50,
        margin_top: 50,
        margin_bottom: 130,
        line_height: 1300,
        max_font: 166,
        min_font_px: 10,
        reference_font: 42,
        reference_bottom: 40,
    };

    /// The box verse text must fit in, for a frame of this size.
    #[must_use]
    pub fn text_box(&self, frame: Size) -> TextBox {
        let left = thousandths(frame.width, self.margin_left);
        let right = thousandths(frame.width, self.margin_right);
        let top = thousandths(frame.height, self.margin_top);
        let bottom = thousandths(frame.height, self.margin_bottom);
        TextBox {
            x: left,
            y: top,
            width: frame.width.saturating_sub(left + right),
            height: frame.height.saturating_sub(top + bottom),
        }
    }

    #[must_use]
    pub fn max_font_px(&self, frame: Size) -> u32 {
        thousandths(frame.height, self.max_font).max(u32::from(self.min_font_px))
    }

    #[must_use]
    pub fn reference_font_px(&self, frame: Size) -> u32 {
        thousandths(frame.height, self.reference_font).max(1)
    }

    #[must_use]
    pub fn reference_baseline(&self, frame: Size) -> u32 {
        frame
            .height
            .saturating_sub(thousandths(frame.height, self.reference_bottom))
    }

    /// The largest font size whose text fits the box, scaled by the
    /// operator's text size. `measure` lays the text out at a font size and
    /// returns its width and height.
    pub fn fit(
        &self,
        frame: Size,
        scale_percent: u16,
        mut measure: impl FnMut(u32) -> Size,
    ) -> u32 {
        let target = self.text_box(frame);
        let min = u32::from(self.min_font_px);
        let (mut low, mut high, mut best) = (min, self.max_font_px(frame), min);
        while low <= high {
            let mid = low + (high - low) / 2;
            let size = measure(mid);
            if size.width <= target.width && size.height <= target.height {
                best = mid;
                low = mid + 1;
            } else {
                high = mid - 1;
            }
        }
        (best * u32::from(scale_percent) / 100).max(min)
    }
}

fn thousandths(length: u32, parts: u16) -> u32 {
    length * u32::from(parts) / 1000
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    /// The largest size with this one's shape that fits inside `bounds`,
    /// never larger than this one: how big a preview of it can be.
    #[must_use]
    pub fn fitted_into(self, bounds: Self) -> Self {
        let width = bounds.width.min(self.width);
        let height = bounds.height.min(self.height);
        if self.width == 0 || self.height == 0 {
            return Self { width, height };
        }
        // Widths compared through cross-multiplication, so no rounding.
        let (full_width, full_height) = (u64::from(self.width), u64::from(self.height));
        let scaled = |length: u32, by: u64, over: u64| {
            u32::try_from(u64::from(length) * by / over)
                .unwrap_or(u32::MAX)
                .max(1)
        };
        if u64::from(width) * full_height <= u64::from(height) * full_width {
            Self {
                width,
                height: scaled(width, full_height, full_width),
            }
        } else {
            Self {
                width: scaled(height, full_width, full_height),
                height,
            }
        }
    }
}

/// A rectangle in frame pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextBox {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}
