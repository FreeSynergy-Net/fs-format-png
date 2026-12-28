//! The writing side of the PNG format.
//!
//! Pattern: Adapter (the `png` encoder behind one function, [`write`]: a [`Raster`] in, the bytes of a PNG out) with Guard (the raster
//! already passed its checked constructor, so every size and ceiling holds before the encoder runs). The output is deterministic: the same
//! raster gives the same bytes, with fixed compression and filter, and no text, time or colour chunk of any kind. Bytes in, bytes out: no
//! file, process or clock. Not here: the reader, the kind and the directory entry (see CHECKLIST.md).

mod problem;
mod write;

pub use fs_object_raster::{PixelFormat, Raster};
pub use problem::PngProblem;
pub use write::write;
