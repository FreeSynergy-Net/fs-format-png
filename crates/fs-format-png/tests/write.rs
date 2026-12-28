//! Rows of the writing side.

use fs_format_png::{PixelFormat, Raster, write};

fn picture(format: PixelFormat) -> Raster {
    let channels = format.channels();
    let bytes = (0..3 * 2 * channels)
        .map(|i| u8::try_from(i * 7).unwrap())
        .collect();
    Raster::new(3, 2, format, bytes).expect("good")
}

fn chunk_names(png: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    let mut at = 8;
    while at + 8 <= png.len() {
        let length = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        names.push(String::from_utf8(png[at + 4..at + 8].to_vec()).unwrap());
        at += 12 + length;
    }
    names
}

#[test]
fn the_output_starts_with_the_png_magic() {
    let png = write(&picture(PixelFormat::Rgb8)).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn the_same_picture_gives_the_same_bytes() {
    for format in [PixelFormat::Rgb8, PixelFormat::Rgba8] {
        assert_eq!(
            write(&picture(format)).unwrap(),
            write(&picture(format)).unwrap()
        );
    }
}

#[test]
fn only_the_header_data_and_end_chunks_are_written() {
    let png = write(&picture(PixelFormat::Rgba8)).unwrap();
    assert_eq!(chunk_names(&png), ["IHDR", "IDAT", "IEND"]);
}

#[test]
fn the_picture_reads_back_unchanged() {
    for format in [PixelFormat::Rgb8, PixelFormat::Rgba8] {
        let source = picture(format);
        let png = write(&source).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(png))
            .read_info()
            .unwrap();
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buffer).unwrap();
        assert_eq!((info.width, info.height), (3, 2));
        assert_eq!(&buffer[..info.buffer_size()], source.bytes());
    }
}
