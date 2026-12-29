# Changelog

## Unreleased

- The reading side (`read`): PNG bytes in, a raster out; palette, grey and interlace expand without loss, 16 bits reduce to 8 with `depth_reduced`, the size is checked against the raster ceiling before any pixel buffer, an animated PNG is refused.

- The directory entry (`entry`): `image/png`, ending `png`, read and write, the eight signature bytes as the magic rule, family `picture`, kind `pictures`.

## 0.1.0

- First version: the writing side of the PNG format (`write`: a raster in, deterministic PNG bytes out, header, data and end chunks only).
