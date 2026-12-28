//! Rows of the reading side. The files are made with the foreign encoder, the way a camera or a tool would make them.

use fs_format_png::{PixelFormat, PngProblem, Raster, read, write};
use png::{BitDepth, ColorType, Encoder};

fn encode(
    width: u32,
    height: u32,
    color: ColorType,
    depth: BitDepth,
    palette: Option<&[u8]>,
    data: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    if let Some(palette) = palette {
        encoder.set_palette(palette.to_vec());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn what_we_write_we_read_back_unchanged() {
    for format in [PixelFormat::Rgb8, PixelFormat::Rgba8] {
        let bytes = (0..4 * 3 * format.channels())
            .map(|i| u8::try_from(i * 5).unwrap())
            .collect();
        let raster = Raster::new(4, 3, format, bytes).unwrap();
        let read = read(&write(&raster).unwrap()).unwrap();
        assert_eq!(read.raster, raster);
        assert!(!read.depth_reduced);
    }
}

#[test]
fn grey_expands_to_rgb() {
    let file = encode(
        2,
        1,
        ColorType::Grayscale,
        BitDepth::Eight,
        None,
        &[10, 200],
    );
    let read = read(&file).unwrap();
    assert_eq!(read.raster.format(), PixelFormat::Rgb8);
    assert_eq!(read.raster.bytes(), [10, 10, 10, 200, 200, 200]);
}

#[test]
fn grey_with_alpha_expands_to_rgba() {
    let file = encode(
        1,
        1,
        ColorType::GrayscaleAlpha,
        BitDepth::Eight,
        None,
        &[7, 128],
    );
    let read = read(&file).unwrap();
    assert_eq!(read.raster.format(), PixelFormat::Rgba8);
    assert_eq!(read.raster.bytes(), [7, 7, 7, 128]);
}

#[test]
fn a_palette_expands_to_rgb_without_loss() {
    let file = encode(
        2,
        1,
        ColorType::Indexed,
        BitDepth::Eight,
        Some(&[1, 2, 3, 40, 50, 60]),
        &[1, 0],
    );
    let read = read(&file).unwrap();
    assert_eq!(read.raster.format(), PixelFormat::Rgb8);
    assert_eq!(read.raster.bytes(), [40, 50, 60, 1, 2, 3]);
    assert!(!read.depth_reduced);
}

#[test]
fn sixteen_bits_reduce_to_eight_and_say_so() {
    let file = encode(
        1,
        1,
        ColorType::Rgb,
        BitDepth::Sixteen,
        None,
        &[0xAB, 0xCD, 0x12, 0x34, 0xFF, 0x00],
    );
    let read = read(&file).unwrap();
    assert_eq!(read.raster.format(), PixelFormat::Rgb8);
    assert_eq!(read.raster.bytes(), [0xAB, 0x12, 0xFF]);
    assert!(read.depth_reduced);
}

#[test]
fn bytes_that_are_no_png_are_refused() {
    assert_eq!(read(b""), Err(PngProblem::NotPng));
    assert_eq!(read(b"not a picture at all"), Err(PngProblem::NotPng));
}

#[test]
fn a_cut_off_file_is_refused() {
    let raster = Raster::new(8, 8, PixelFormat::Rgb8, vec![9; 8 * 8 * 3]).unwrap();
    let file = write(&raster).unwrap();
    assert_eq!(read(&file[..file.len() - 20]), Err(PngProblem::Corrupt));
}

#[test]
fn a_header_that_claims_a_huge_picture_is_refused_before_any_buffer() {
    let raster = Raster::new(1, 1, PixelFormat::Rgb8, vec![0; 3]).unwrap();
    let mut file = write(&raster).unwrap();
    // IHDR data starts at byte 16: width, height (big endian); the checksum is wrong now, so only the size check or the checksum refuses.
    file[16..20].copy_from_slice(&40_000u32.to_be_bytes());
    file[20..24].copy_from_slice(&40_000u32.to_be_bytes());
    let problem = read(&file).unwrap_err();
    assert!(matches!(problem, PngProblem::TooLarge | PngProblem::NotPng));
}

/// The checksum of the IHDR chunk (CRC-32 of its name and data), so a doctored header is still a valid chunk.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[test]
fn a_large_grey_file_is_refused_before_the_widened_buffer_exists() {
    // Grey 16384 x 16384 is 256 MiB decoded (inside the cap) but 768 MiB as rgb8: refused by the size of the OUTPUT.
    let mut file = encode(1, 1, ColorType::Grayscale, BitDepth::Eight, None, &[0]);
    file[16..20].copy_from_slice(&16_384u32.to_be_bytes());
    file[20..24].copy_from_slice(&16_384u32.to_be_bytes());
    let crc = crc32(&file[12..29]);
    file[29..33].copy_from_slice(&crc.to_be_bytes());
    assert_eq!(read(&file), Err(PngProblem::TooLarge));
}
