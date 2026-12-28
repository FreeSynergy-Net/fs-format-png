# fs-format-png: checklist

- [ ] Reader cards: the png memory limit is the raster ceiling today, set it from our one Limits when the archive-guard Limits is shared; the loss word `depth-reduced` is a field of `Read` (a Words object later)
- [ ] Directory entry `image/png`, `.png`, magic `\x89PNG\r\n\x1a\n`; the Format trait
- [ ] Pin `fs-object-raster` to the registry version once it is indexed (CI patches a git rev meanwhile)
- [ ] The Screenshot object stores its picture through this package
- [ ] A3/A4 security rows on the reader before any tag
- [ ] The Format trait impl of this package (with the directory entry): record here when it comes (A1 K1)
- [ ] A fixed sRGB chunk instead of the doc line, if a viewer needs it (A1 K2)
- [ ] A row for the refused unknown pixel format once the raster has a second non-exhaustive step to test with
