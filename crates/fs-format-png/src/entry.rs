//! The directory entry of the PNG format: what this package declares about itself.
//!
//! Pattern: Value Object (the declaration is plain data, built once and carried unchanged by the catalog). The `Format` trait is NOT
//! implemented here: the trait of the new format line is a card at `fs-core-format`; this package keeps `read` and `write` as plain
//! functions until it exists.

use fs_core_format::{Ending, FamilyKey, FormatSpec, KindKey, MagicRule, Openness};
use fs_core_value::{CheckedName as _, MediaType};

/// The media type of the format.
pub const MEDIA_TYPE: &str = "image/png";

/// The eight bytes every PNG starts with.
pub const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1A, b'\n'];

/// The kind an import of a picture fills (the kind of the picture module); the raster stays the value in memory.
const KIND: &str = "pictures";

/// The family of the format graph this format hangs under.
const FAMILY: &str = "picture";

/// The declaration of this package: PNG, read and written, found by its ending and by its eight signature bytes.
///
/// What it loses is said before an import: a 16-bit picture is read as 8-bit, and the ancillary and text chunks are dropped. A palette and
/// an interlaced picture are converted, not lost.
///
/// # Panics
/// Never: the words are fixed, valid ones and a row reads them.
#[must_use]
pub fn entry() -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::parse(MEDIA_TYPE).expect("a media type"))
        .under(FamilyKey::new(FAMILY).expect("a family key"))
        .with_magic(MagicRule::exact(0, &SIGNATURE));
    spec.endings = vec![Ending::new("png").expect("an ending")];
    spec.reads = true;
    spec.writes = true;
    spec.shapes = vec![KindKey::parse(KIND).expect("a kind key")];
    "PNG (ISO/IEC 15948, W3C Recommendation)".clone_into(&mut spec.standard);
    spec.open = Openness::Specification;
    "a free specification, published as an ISO standard and a W3C Recommendation"
        .clone_into(&mut spec.open_reason);
    spec.loses = [
        "the colour depth above 8 bits (a 16-bit picture is read as 8-bit)",
        "the text and the other ancillary chunks (named, never copied through)",
    ]
    .map(str::to_owned)
    .to_vec();
    spec
}
