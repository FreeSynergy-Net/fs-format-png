//! `write`: the bytes of a PNG from a raw picture.
//!
//! Pattern: Adapter - one fixed setting of the foreign encoder; nothing here is a choice of the caller, so the bytes are a function of
//! the picture alone.

use fs_object_raster::{PixelFormat, Raster};
use png::{BitDepth, ColorType, Compression, Encoder, Filter};

use crate::PngProblem;

/// The PNG bytes of a picture: 8 bits per channel, no interlace, high compression, adaptive filter, and only the header, data and end
/// chunks.
///
/// # Errors
/// [`PngProblem::Encode`] when the encoder refuses (it cannot, for a checked raster, short of running out of memory).
pub fn write(raster: &Raster) -> Result<Vec<u8>, PngProblem> {
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, raster.width(), raster.height());
    encoder.set_color(match raster.format() {
        PixelFormat::Rgb8 => ColorType::Rgb,
        _ => ColorType::Rgba,
    });
    encoder.set_depth(BitDepth::Eight);
    encoder.set_compression(Compression::High);
    encoder.set_filter(Filter::Adaptive);
    let mut writer = encoder.write_header().map_err(|_| PngProblem::Encode)?;
    writer
        .write_image_data(raster.bytes())
        .map_err(|_| PngProblem::Encode)?;
    writer.finish().map_err(|_| PngProblem::Encode)?;
    Ok(out)
}
