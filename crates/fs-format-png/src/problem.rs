//! Why a picture cannot be written.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why [`crate::write`] refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PngProblem {
    /// The encoder refused the picture.
    Encode,
    /// The pixel format of the picture is one this writer does not know.
    UnsupportedFormat,
    /// The bytes are no PNG (no signature or no readable header).
    NotPng,
    /// The picture is above the ceiling of the raster.
    TooLarge,
    /// An animated PNG: only a still picture is read.
    Animated,
    /// The data is damaged or ends early.
    Corrupt,
}

impl PngProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Encode => "png-encode",
            Self::UnsupportedFormat => "png-unsupported-format",
            Self::NotPng => "png-not-png",
            Self::TooLarge => "png-too-large",
            Self::Animated => "png-animated",
            Self::Corrupt => "png-corrupt",
        }
    }
}

impl fmt::Display for PngProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for PngProblem {}
