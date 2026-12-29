# fs-format-png: checklist

- [ ] Reader cards: the png memory limit is the raster ceiling today, set it from our one Limits when the archive-guard Limits is shared; the loss word `depth-reduced` is a field of `Read` (a Words object later)
- [x] Directory entry `image/png`, `.png`, magic `\x89PNG\r\n\x1a\n`: `entry()` returns the declaration (rows in tests/entry.rs)
- [ ] Check that the family `picture` exists in the format directory (the entry hangs under it; refused at attach otherwise)
- [ ] The kind `pictures` is taken from the picture module sheet; confirm it still is when that sheet changes
- [ ] Pin `fs-core-format` and `fs-core-value` to registry versions once indexed (CI patches a git rev for `fs-core-format` meanwhile)
- [ ] Pin `fs-object-raster` to the registry version once it is indexed (CI patches a git rev meanwhile)
- [ ] The Screenshot object stores its picture through this package
- [ ] A3/A4 security rows on the reader before any tag
- [ ] The Format trait impl of this package: waits for the trait of the new format line (a card at fs-core-format, never a trait here); then `read` and `write` move behind it
- [ ] A fixed sRGB chunk instead of the doc line, if a viewer needs it (A1 K2)
- [ ] A row for the refused unknown pixel format once the raster has a second non-exhaustive step to test with
