//! The PNG format: [`write`] (a raster in, PNG bytes out) and [`read`] (PNG bytes in, a raster out).
//!
//! Pattern: Adapter (the `png` encoder behind one function, [`write`]: a [`Raster`] in, the bytes of a PNG out) with Guard (the raster
//! already passed its checked constructor, so every size and ceiling holds before the encoder runs). The output is deterministic: the same
//! raster gives the same bytes, with fixed compression and filter, and no text, time or colour chunk of any kind. Bytes in, bytes out: no
//! file, process or clock. The directory entry is [`entry`]; the `Format` trait impl waits for the trait of the new line (see CHECKLIST.md).

mod entry;
mod problem;
mod read;
mod write;

pub use entry::{MEDIA_TYPE, SIGNATURE, entry};
pub use fs_object_raster::{PixelFormat, Raster};
pub use problem::PngProblem;
pub use read::{Read, read};
pub use write::write;
