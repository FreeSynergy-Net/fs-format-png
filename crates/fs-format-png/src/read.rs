//! `read`: a raw picture from the bytes of a PNG.
//!
//! Pattern: Guard in front of an Adapter - the header is read first and the size of the picture is checked against the one ceiling of
//! the raster (`MAX_SIDE`, `MAX_BYTES`) BEFORE a pixel buffer exists; the foreign decoder gets the same ceiling as its own memory limit.
//! The file is HOSTILE input: nothing is written to disk, an animated PNG is refused, and nothing outlives the call.

use std::io::Cursor;

use fs_object_raster::{MAX_BYTES, MAX_SIDE, PixelFormat, Raster};
use png::{BitDepth, ColorType, Decoder, Limits, Transformations};

use crate::PngProblem;

/// A picture read from a PNG, and what the reading had to give up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    /// The picture, always 8 bits per channel.
    pub raster: Raster,
    /// True when the file had 16 bits per channel and they were reduced to 8 (the loss word `depth-reduced`).
    pub depth_reduced: bool,
}

/// The picture of the bytes of a PNG.
///
/// Palette, grey and interlaced files expand to `rgb8` or `rgba8` without loss; 16 bits per channel reduce to 8 and say so in
/// [`Read::depth_reduced`].
///
/// # Errors
/// [`PngProblem::NotPng`] for bytes that are no PNG, [`PngProblem::TooLarge`] when the picture is above the ceiling of the raster,
/// [`PngProblem::Animated`] for an animated PNG, [`PngProblem::Corrupt`] when the data is damaged or ends early.
pub fn read(bytes: &[u8]) -> Result<Read, PngProblem> {
    let mut decoder = Decoder::new_with_limits(Cursor::new(bytes), Limits { bytes: MAX_BYTES });
    decoder.set_transformations(Transformations::EXPAND | Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|_| PngProblem::NotPng)?;
    let info = reader.info();
    if info.is_animated() {
        return Err(PngProblem::Animated);
    }
    let (width, height) = (info.width, info.height);
    let depth_reduced = info.bit_depth == BitDepth::Sixteen;
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(PngProblem::TooLarge);
    }
    let (color, _) = reader.output_color_type();
    let (channels, output) = match color {
        ColorType::Grayscale => (1, PixelFormat::Rgb8),
        ColorType::GrayscaleAlpha => (2, PixelFormat::Rgba8),
        ColorType::Rgb => (3, PixelFormat::Rgb8),
        ColorType::Rgba => (4, PixelFormat::Rgba8),
        ColorType::Indexed => return Err(PngProblem::Corrupt),
    };
    // Both sizes count: the decoded buffer and the raster it is widened into (grey x3, grey-alpha x2 more).
    let wanted = usize::try_from(width)
        .ok()
        .and_then(|w| w.checked_mul(usize::try_from(height).ok()?))
        .and_then(|pixels| pixels.checked_mul(channels))
        .filter(|size| *size <= MAX_BYTES)
        .ok_or(PngProblem::TooLarge)?;
    Raster::byte_count(width, height, output)
        .filter(|size| *size <= MAX_BYTES)
        .ok_or(PngProblem::TooLarge)?;
    let mut buffer = vec![0; wanted];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|_| PngProblem::Corrupt)?;
    buffer.truncate(frame.buffer_size());
    let (format, pixels) = widen(color, buffer);
    let raster = Raster::new(width, height, format, pixels).map_err(|_| PngProblem::Corrupt)?;
    Ok(Read {
        raster,
        depth_reduced,
    })
}

/// Grey becomes red = green = blue; the rest is already rgb or rgba.
fn widen(color: ColorType, bytes: Vec<u8>) -> (PixelFormat, Vec<u8>) {
    match color {
        ColorType::Grayscale => (
            PixelFormat::Rgb8,
            bytes.iter().flat_map(|&g| [g, g, g]).collect(),
        ),
        ColorType::GrayscaleAlpha => (
            PixelFormat::Rgba8,
            bytes
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|[grey, alpha]| [*grey, *grey, *grey, *alpha])
                .collect(),
        ),
        ColorType::Rgba => (PixelFormat::Rgba8, bytes),
        _ => (PixelFormat::Rgb8, bytes),
    }
}
