//! Draws the live screen into a frame. Text is shaped and rasterised in pure
//! Rust with a bundled font, so a frame comes out the same on every machine
//! and the operator's preview is exactly what OBS receives.

use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Wrap,
};
use mirror_core::fade::Progress;
use mirror_core::layout::{Layout, Size};
use mirror_core::live::{Background, Live, ReferenceLine, Rgb, Screen};
use std::sync::LazyLock;

use tiny_skia::{GradientStop, LinearGradient, Paint, Pixmap, Point, Rect, SpreadMode, Transform};

const FONT: &[u8] = include_bytes!("../../../assets/fonts/OpenSans-Semibold.ttf");
/// Where verses go: the layout the Python Bible Projector used on the church TVs.
const LAYOUT: Layout = Layout::STANDARD;

/// How far the text's shadow falls below it, in thousandths of the font size.
const SHADOW_OFFSET: u32 = 25;
/// How far the shadow spreads, in thousandths of the font size. A soft
/// shadow lifts the text off a busy background without doubling its edges.
const SHADOW_BLUR: u32 = 30;
/// The shadow's opacity, out of 255.
const SHADOW_ALPHA: u32 = 170;
/// The reference line's opacity, out of 255.
const REFERENCE_ALPHA: u8 = 220;

/// An opaque picture, in premultiplied RGBA (opaque, so also plain RGBA).
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pixmap: Pixmap,
}

impl Frame {
    #[must_use]
    pub fn size(&self) -> Size {
        Size {
            width: self.pixmap.width(),
            height: self.pixmap.height(),
        }
    }

    /// RGBA bytes, row by row.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        self.pixmap.data()
    }

    /// BGRA bytes, row by row, as NDI wants them.
    #[must_use]
    pub fn bgra(&self) -> Vec<u8> {
        let mut bytes = self.pixmap.data().to_vec();
        for pixel in bytes.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        bytes
    }

    /// This frame shrunk to fit `size`, averaging every source pixel so small
    /// text stays legible: the operator's preview of the full-size output.
    pub fn shrunk(&self, size: Size) -> Result<Self, BadSize> {
        let from = self.size();
        if size.width == 0
            || size.height == 0
            || size.width > from.width
            || size.height > from.height
        {
            return Err(BadSize(size));
        }
        let mut pixmap = Pixmap::new(size.width, size.height).ok_or(BadSize(size))?;
        let source = self.pixmap.data();
        let (from_width, from_height) = (from.width as usize, from.height as usize);
        let (to_width, to_height) = (size.width as usize, size.height as usize);
        // The source pixels that cover output pixel `index`, as a half-open range.
        let span = |index: usize, to: usize, from: usize| {
            (index * from / to, ((index + 1) * from).div_ceil(to))
        };
        for (row, line) in pixmap.data_mut().chunks_exact_mut(to_width * 4).enumerate() {
            let (top, bottom) = span(row, to_height, from_height);
            for (column, pixel) in line.chunks_exact_mut(4).enumerate() {
                let (left, right) = span(column, to_width, from_width);
                let mut sums = [0_usize; 4];
                for source_row in source
                    .chunks_exact(from_width * 4)
                    .skip(top)
                    .take(bottom - top)
                {
                    for source_pixel in source_row.chunks_exact(4).skip(left).take(right - left) {
                        for (sum, channel) in sums.iter_mut().zip(source_pixel) {
                            *sum += usize::from(*channel);
                        }
                    }
                }
                let count = ((bottom - top) * (right - left)).max(1);
                for (channel, sum) in pixel.iter_mut().zip(sums) {
                    *channel = u8::try_from(sum / count).unwrap_or(u8::MAX);
                }
            }
        }
        Ok(Self { pixmap })
    }

    /// This frame faded towards `to`. Frames of different sizes give `to`.
    #[must_use]
    pub fn blend(&self, to: &Self, progress: Progress) -> Self {
        if self.size() != to.size() || progress >= Progress::DONE {
            return to.clone();
        }
        let mut out = to.clone();
        let weight = u32::from(progress.0);
        for (out, from) in out.pixmap.data_mut().iter_mut().zip(self.pixmap.data()) {
            let mixed = (u32::from(*from) * (1000 - weight) + u32::from(*out) * weight) / 1000;
            *out = u8::try_from(mixed).unwrap_or(u8::MAX);
        }
        out
    }
}

/// A frame size that is zero or too large to allocate.
#[derive(Debug, thiserror::Error)]
#[error("can't draw a {}x{} frame", .0.width, .0.height)]
pub struct BadSize(pub Size);

/// Draws snapshots. Keeps its font cache between frames.
#[derive(Debug)]
pub struct Renderer {
    fonts: FontSystem,
    glyphs: SwashCache,
    family: String,
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer {
    /// Uses only the bundled font, never the system's, so frames are identical everywhere.
    #[must_use]
    pub fn new() -> Self {
        let mut database = cosmic_text::fontdb::Database::new();
        database.load_font_data(FONT.to_vec());
        let family = database
            .faces()
            .next()
            .and_then(|face| face.families.first())
            .map_or_else(|| "Open Sans".to_owned(), |(name, _)| name.clone());
        Self {
            fonts: FontSystem::new_with_locale_and_db("en-US".to_owned(), database),
            glyphs: SwashCache::new(),
            family,
        }
    }

    /// Draws `live` into a frame of `size`.
    pub fn render(&mut self, live: &Live, size: Size) -> Result<Frame, BadSize> {
        let mut pixmap = Pixmap::new(size.width, size.height).ok_or(BadSize(size))?;
        let look = &live.look;
        match &live.screen {
            Screen::Black { .. } => pixmap.fill(tiny_skia::Color::BLACK),
            Screen::Clear => paint_background(&mut pixmap, look.background, look.darken.percent()),
            Screen::Showing { slide } => {
                paint_background(&mut pixmap, look.background, look.darken.percent());
                self.draw_verse(
                    &mut pixmap,
                    &LAYOUT,
                    look.scale.percent(),
                    look.text,
                    &slide.text,
                );
                match look.reference {
                    ReferenceLine::Shown => {
                        self.draw_reference(&mut pixmap, &LAYOUT, look.text, &slide.label);
                    }
                    ReferenceLine::Hidden => {}
                }
            }
        }
        Ok(Frame { pixmap })
    }

    fn draw_verse(
        &mut self,
        pixmap: &mut Pixmap,
        layout: &Layout,
        scale: u16,
        colour: Rgb,
        text: &str,
    ) {
        let frame = Size {
            width: pixmap.width(),
            height: pixmap.height(),
        };
        let target = layout.text_box(frame);
        let font_px = layout.fit(frame, scale, |px| {
            self.measure(text, px, layout, target.width)
        });
        let mut buffer = self.layout_text(text, font_px, layout, target.width);
        let height = text_height(&buffer);
        // Centred vertically in the box.
        let top = i64::from(target.y) + (i64::from(target.height) - i64::from(height)) / 2;
        let left = i64::from(target.x);
        let offset = i64::from(font_px * SHADOW_OFFSET / 1000).max(1);
        let blur = (font_px * SHADOW_BLUR / 1000).max(1);
        self.shadow(&mut buffer, pixmap, (left, top + offset), blur);
        self.blit(&mut buffer, pixmap, (left, top), colour, u8::MAX);
    }

    /// Darkens the frame under where the text's glyphs fall, blurred.
    fn shadow(&mut self, buffer: &mut Buffer, pixmap: &mut Pixmap, origin: (i64, i64), blur: u32) {
        let mut mask = Mask::new(pixmap.width(), pixmap.height());
        self.each_pixel(buffer, origin, mask.size, |index, coverage| {
            mask.cover(index, coverage);
        });
        mask.blur(blur);
        for (pixel, coverage) in pixmap.pixels_mut().iter_mut().zip(&mask.coverage) {
            let shade = u32::from(*coverage) * SHADOW_ALPHA / 255;
            if shade > 0 {
                *pixel = over(*pixel, Rgb::BLACK, shade);
            }
        }
    }

    fn draw_reference(&mut self, pixmap: &mut Pixmap, layout: &Layout, colour: Rgb, label: &str) {
        let frame = Size {
            width: pixmap.width(),
            height: pixmap.height(),
        };
        let font_px = layout.reference_font_px(frame);
        let mut buffer = self.layout_text(label, font_px, layout, frame.width);
        let height = text_height(&buffer);
        let top = i64::from(layout.reference_baseline(frame)) - i64::from(height);
        self.blit(&mut buffer, pixmap, (0, top), colour, REFERENCE_ALPHA);
    }

    fn layout_text(&mut self, text: &str, font_px: u32, layout: &Layout, width: u32) -> Buffer {
        let size = px(font_px);
        // Whole-pixel lines put every line's baseline on the pixel grid alike.
        let line = (size * f32::from(layout.line_height) / 1000.0).round();
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(size, line));
        buffer.set_wrap(Wrap::Word);
        buffer.set_size(Some(px(width)), None);
        let attrs = Attrs::new().family(Family::Name(&self.family));
        buffer.set_text(text, &attrs, Shaping::Advanced, Some(Align::Center));
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }

    fn measure(&mut self, text: &str, font_px: u32, layout: &Layout, width: u32) -> Size {
        let buffer = self.layout_text(text, font_px, layout, width);
        let widest = buffer
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0_f32, f32::max);
        Size {
            width: whole(widest),
            height: text_height(&buffer),
        }
    }

    /// Draws laid-out text onto the frame at `origin`, blending each glyph's coverage.
    fn blit(
        &mut self,
        buffer: &mut Buffer,
        pixmap: &mut Pixmap,
        origin: (i64, i64),
        colour: Rgb,
        alpha: u8,
    ) {
        let size = Size {
            width: pixmap.width(),
            height: pixmap.height(),
        };
        let pixels = pixmap.pixels_mut();
        self.each_pixel_with(buffer, origin, size, alpha, |index, coverage| {
            if let Some(pixel) = pixels.get_mut(index) {
                *pixel = over(*pixel, colour, coverage);
            }
        });
    }

    /// Calls `cover` with the index and coverage (out of 255) of every frame
    /// pixel the text at `origin` touches.
    fn each_pixel(
        &mut self,
        buffer: &mut Buffer,
        origin: (i64, i64),
        frame: Size,
        cover: impl FnMut(usize, u32),
    ) {
        self.each_pixel_with(buffer, origin, frame, u8::MAX, cover);
    }

    fn each_pixel_with(
        &mut self,
        buffer: &mut Buffer,
        origin: (i64, i64),
        frame: Size,
        alpha: u8,
        mut cover: impl FnMut(usize, u32),
    ) {
        let width = i64::from(frame.width);
        let height = i64::from(frame.height);
        // cosmic-text multiplies the ink's alpha into each glyph pixel's
        // coverage, so `color.a()` is already the final opacity.
        let ink = Color::rgba(0, 0, 0, alpha);
        buffer.draw(
            &mut self.fonts,
            &mut self.glyphs,
            ink,
            |x, y, w, h, color| {
                let coverage = u32::from(color.a());
                if coverage == 0 {
                    return;
                }
                for dy in 0..i64::from(h) {
                    for dx in 0..i64::from(w) {
                        let (px, py) = (origin.0 + i64::from(x) + dx, origin.1 + i64::from(y) + dy);
                        if !(0..width).contains(&px) || !(0..height).contains(&py) {
                            continue;
                        }
                        if let Ok(index) = usize::try_from(py * width + px) {
                            cover(index, coverage);
                        }
                    }
                }
            },
        );
    }
}

/// Glyph coverage for a whole frame, out of 255, to blur into a shadow.
struct Mask {
    size: Size,
    coverage: Vec<u8>,
    /// The rows and columns any glyph touched, so blurring skips the rest.
    touched: Option<(Size, Size)>,
}

impl Mask {
    fn new(width: u32, height: u32) -> Self {
        let size = Size { width, height };
        Self {
            size,
            coverage: vec![0; width as usize * height as usize],
            touched: None,
        }
    }

    fn cover(&mut self, index: usize, coverage: u32) {
        let Some(cell) = self.coverage.get_mut(index) else {
            return;
        };
        *cell = (*cell).max(u8::try_from(coverage).unwrap_or(u8::MAX));
        let width = self.size.width as usize;
        let (x, y) = (
            u32::try_from(index % width).unwrap_or(0),
            u32::try_from(index / width).unwrap_or(0),
        );
        // `touched` is (smallest x and y, largest x and y).
        self.touched = Some(match self.touched {
            None => (
                Size {
                    width: x,
                    height: y,
                },
                Size {
                    width: x,
                    height: y,
                },
            ),
            Some((low, high)) => (
                Size {
                    width: low.width.min(x),
                    height: low.height.min(y),
                },
                Size {
                    width: high.width.max(x),
                    height: high.height.max(y),
                },
            ),
        });
    }

    /// Three box blurs of `radius` each way: close to a Gaussian.
    fn blur(&mut self, radius: u32) {
        let Some((low, high)) = self.touched else {
            return;
        };
        let reach = radius * 3 + 1;
        let left = low.width.saturating_sub(reach) as usize;
        let top = low.height.saturating_sub(reach) as usize;
        let right = (high.width + reach).min(self.size.width.saturating_sub(1)) as usize;
        let bottom = (high.height + reach).min(self.size.height.saturating_sub(1)) as usize;
        let width = self.size.width as usize;
        let radius = radius as usize;
        let mut line = Vec::new();
        for _ in 0..3 {
            for row in top..=bottom {
                line.clear();
                line.extend((left..=right).map(|column| self.at(row * width + column)));
                for (offset, value) in box_blur(&line, radius).into_iter().enumerate() {
                    self.set(row * width + left + offset, value);
                }
            }
            for column in left..=right {
                line.clear();
                line.extend((top..=bottom).map(|row| self.at(row * width + column)));
                for (offset, value) in box_blur(&line, radius).into_iter().enumerate() {
                    self.set((top + offset) * width + column, value);
                }
            }
        }
    }

    fn at(&self, index: usize) -> u8 {
        self.coverage.get(index).copied().unwrap_or(0)
    }

    fn set(&mut self, index: usize, value: u8) {
        if let Some(cell) = self.coverage.get_mut(index) {
            *cell = value;
        }
    }
}

/// Each value replaced by the mean of those within `radius` (zero beyond the ends).
fn box_blur(values: &[u8], radius: usize) -> Vec<u8> {
    let window = 2 * radius + 1;
    let mut sums = Vec::with_capacity(values.len() + 1);
    sums.push(0_u32);
    let mut total = 0_u32;
    for value in values {
        total += u32::from(*value);
        sums.push(total);
    }
    let sum_to = |end: usize| sums.get(end.min(values.len())).copied().unwrap_or(total);
    (0..values.len())
        .map(|index| {
            let sum = sum_to(index + radius + 1) - sum_to(index.saturating_sub(radius));
            u8::try_from(sum / u32::try_from(window).unwrap_or(1)).unwrap_or(u8::MAX)
        })
        .collect()
}

/// `colour` at `coverage` (out of 255) over an opaque pixel, mixed in
/// linear light so antialiased edges keep their weight: light text on a
/// dark background blended in sRGB looks thin and fuzzy.
fn over(
    under: tiny_skia::PremultipliedColorU8,
    colour: Rgb,
    coverage: u32,
) -> tiny_skia::PremultipliedColorU8 {
    let amount = f32::from(u8::try_from(coverage).unwrap_or(u8::MAX)) / 255.0;
    let mix = |top: u8, bottom: u8| {
        let linear = |value: u8| LINEAR.get(usize::from(value)).copied().unwrap_or(1.0);
        to_srgb(linear(top) * amount + linear(bottom) * (1.0 - amount))
    };
    tiny_skia::PremultipliedColorU8::from_rgba(
        mix(colour.0, under.red()),
        mix(colour.1, under.green()),
        mix(colour.2, under.blue()),
        u8::MAX,
    )
    .unwrap_or(under)
}

/// How many steps [`SRGB`] divides linear light into: enough that every
/// 8-bit sRGB value has its own.
const SRGB_STEPS: usize = 4096;

/// Each 8-bit sRGB value in linear light, 0 to 1.
static LINEAR: LazyLock<[f32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|value| {
        let value = f32::from(u8::try_from(value).unwrap_or(u8::MAX)) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    })
});

/// Linear light, in [`SRGB_STEPS`] steps, back to 8-bit sRGB.
static SRGB: LazyLock<Vec<u8>> = LazyLock::new(|| {
    (0..SRGB_STEPS)
        .map(|step| {
            let linear = f32::from(u16::try_from(step).unwrap_or(u16::MAX)) / 4095.0;
            let value = if linear <= 0.003_130_8 {
                linear * 12.92
            } else {
                1.055 * linear.powf(1.0 / 2.4) - 0.055
            };
            channel(value)
        })
        .collect()
});

fn to_srgb(linear: f32) -> u8 {
    let step = channel_index(linear);
    SRGB.get(step).copied().unwrap_or(u8::MAX)
}

/// A 0–1 value as an 8-bit channel.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=255 first"
)]
fn channel(value: f32) -> u8 {
    (value * 255.0).round().clamp(0.0, 255.0) as u8
}

/// A 0–1 linear value as an index into [`SRGB`].
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "clamped to the table's range first; the table is small"
)]
fn channel_index(linear: f32) -> usize {
    (linear * (SRGB_STEPS - 1) as f32)
        .round()
        .clamp(0.0, (SRGB_STEPS - 1) as f32) as usize
}

fn paint_background(pixmap: &mut Pixmap, background: Background, darken_percent: u8) {
    match background {
        Background::Solid { colour } => pixmap.fill(skia_colour(colour, u8::MAX)),
        Background::Gradient { top, bottom } => {
            let height = px(pixmap.height());
            let stops = vec![
                GradientStop::new(0.0, skia_colour(top, u8::MAX)),
                GradientStop::new(1.0, skia_colour(bottom, u8::MAX)),
            ];
            let shader = LinearGradient::new(
                Point::from_xy(0.0, 0.0),
                Point::from_xy(0.0, height),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            );
            match shader {
                Some(shader) => fill_all(pixmap, shader),
                None => pixmap.fill(skia_colour(top, u8::MAX)),
            }
        }
    }
    if darken_percent > 0 {
        let alpha = u8::try_from(u32::from(darken_percent) * 255 / 100).unwrap_or(u8::MAX);
        fill_all(
            pixmap,
            tiny_skia::Shader::SolidColor(skia_colour(Rgb::BLACK, alpha)),
        );
    }
}

fn fill_all(pixmap: &mut Pixmap, shader: tiny_skia::Shader<'_>) {
    let Some(rect) = Rect::from_xywh(0.0, 0.0, px(pixmap.width()), px(pixmap.height())) else {
        return;
    };
    let paint = Paint {
        shader,
        ..Paint::default()
    };
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

fn skia_colour(colour: Rgb, alpha: u8) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(colour.0, colour.1, colour.2, alpha)
}

fn text_height(buffer: &Buffer) -> u32 {
    let bottom = buffer
        .layout_runs()
        .map(|run| run.line_top + run.line_height)
        .fold(0.0_f32, f32::max);
    whole(bottom)
}

/// Pixel counts in frames are far below f32's exact-integer limit.
#[expect(clippy::cast_precision_loss, reason = "frame sizes are small integers")]
fn px(value: u32) -> f32 {
    value as f32
}

/// Rounds a layout length up to whole pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 0..=u32::MAX first"
)]
fn whole(value: f32) -> u32 {
    value.ceil().clamp(0.0, 4_294_967_000.0) as u32
}
