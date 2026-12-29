//! Rows of the directory entry.

use fs_format_png::{MEDIA_TYPE, PixelFormat, Raster, SIGNATURE, entry, write};

#[test]
fn the_entry_can_be_carried() {
    assert_eq!(entry().faults(), Vec::new());
}

#[test]
fn the_entry_names_the_type_the_ending_and_both_directions() {
    let spec = entry();
    assert_eq!(spec.media_type.to_string(), MEDIA_TYPE);
    assert_eq!(spec.endings.len(), 1);
    assert!(spec.reads && spec.writes);
    assert_eq!(spec.families.len(), 1);
}

#[test]
fn the_magic_rule_is_the_eight_signature_bytes_at_the_start() {
    let spec = entry();
    assert_eq!(spec.magic.len(), 1);
    assert_eq!(spec.magic[0].offset(), 0);
    assert_eq!(spec.magic[0].pattern(), SIGNATURE);
    assert!(spec.magic[0].is_byte_exact());
}

#[test]
fn what_the_writer_produces_starts_with_the_declared_magic() {
    let raster = Raster::new(1, 1, PixelFormat::Rgb8, vec![1, 2, 3]).expect("good");
    let bytes = write(&raster).expect("written");
    let rule = &entry().magic[0];
    assert_eq!(
        &bytes[rule.offset()..rule.offset() + rule.pattern().len()],
        rule.pattern()
    );
}
