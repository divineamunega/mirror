//! Draws the live screen into a frame. Text is shaped and rasterised in pure
//! Rust with a bundled font, so a frame comes out the same on every machine
//! and the operator's preview is exactly what OBS receives.

use cosmic_text::{
    Align, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, SwashCache, Wrap,
};
use mirror_core::fade::Progress;
use mirror_core::layout::{Layout, Size};
use mirror_core::live::{Background, Live, ReferenceLine, Rgb, Screen};
use tiny_skia::{GradientStop, LinearGradient, Paint, Pixmap, Point, Rect, SpreadMode, Transform};

const FONT: &[u8] = include_bytes!("../../../assets/fonts/OpenSans-Semibold.ttf");
/// Where verses go: the layout the Python Bible Projector used on the church TVs.
const LAYOUT: Layout = Layout::STANDARD;

/// How far the text's shadow is offset, in thousandths of the font size.
const SHADOW_OFFSET: u32 = 40;
/// The shadow's opacity, out of 255.
const SHADOW_ALPHA: u8 = 150;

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
        let shadow = i64::from(font_px * SHADOW_OFFSET / 1000).max(1);
        self.blit(
            &mut buffer,
            pixmap,
            (left, top + shadow),
            Rgb::BLACK,
            SHADOW_ALPHA,
        );
        self.blit(&mut buffer, pixmap, (left, top), colour, u8::MAX);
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
        self.blit(&mut buffer, pixmap, (0, top), colour, 220);
    }

    fn layout_text(&mut self, text: &str, font_px: u32, layout: &Layout, width: u32) -> Buffer {
        let size = px(font_px);
        let line = size * f32::from(layout.line_height) / 1000.0;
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
        let width = i64::from(pixmap.width());
        let height = i64::from(pixmap.height());
        let pixels = pixmap.pixels_mut();
        let ink = Color::rgba(colour.0, colour.1, colour.2, alpha);
        buffer.draw(
            &mut self.fonts,
            &mut self.glyphs,
            ink,
            |x, y, w, h, color| {
                let coverage = u32::from(color.a()) * u32::from(alpha) / 255;
                if coverage == 0 {
                    return;
                }
                for dy in 0..i64::from(h) {
                    for dx in 0..i64::from(w) {
                        let (px, py) = (origin.0 + i64::from(x) + dx, origin.1 + i64::from(y) + dy);
                        if !(0..width).contains(&px) || !(0..height).contains(&py) {
                            continue;
                        }
                        let index = usize::try_from(py * width + px).unwrap_or(usize::MAX);
                        if let Some(pixel) = pixels.get_mut(index) {
                            *pixel = over(*pixel, colour, coverage);
                        }
                    }
                }
            },
        );
    }
}

/// `colour` at `coverage` (out of 255) over an opaque pixel.
fn over(
    under: tiny_skia::PremultipliedColorU8,
    colour: Rgb,
    coverage: u32,
) -> tiny_skia::PremultipliedColorU8 {
    let mix = |top: u8, bottom: u8| {
        let value = (u32::from(top) * coverage + u32::from(bottom) * (255 - coverage)) / 255;
        u8::try_from(value).unwrap_or(u8::MAX)
    };
    tiny_skia::PremultipliedColorU8::from_rgba(
        mix(colour.0, under.red()),
        mix(colour.1, under.green()),
        mix(colour.2, under.blue()),
        u8::MAX,
    )
    .unwrap_or(under)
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
