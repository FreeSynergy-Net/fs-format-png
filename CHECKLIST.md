# fs-format-png: checklist

- [ ] The reader: caps from our one Limits before decoding, the png memory limit set from it; palette, grey, interlace expand to rgb8/rgba8; 16-bit reduces with the loss word `depth-reduced`
- [ ] Directory entry `image/png`, `.png`, magic `\x89PNG\r\n\x1a\n`; the Format trait
- [ ] Pin `fs-object-raster` to the registry version once it is indexed (CI patches a git rev meanwhile)
- [ ] The Screenshot object stores its picture through this package
- [ ] A3/A4 security rows on the reader before any tag
