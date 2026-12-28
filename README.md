# fs-format-png

`fs-format-png`: the PNG format of FreeSynergy. First head: the writing side. A raw picture (`fs-object-raster`) in, the bytes of a PNG out; deterministic (fixed compression and filter, same picture, same bytes) and with no text, time or colour chunk.

The reader (every standard PNG: palette, grey and interlace expand to rgb8/rgba8; 16-bit reduces to 8 with the loss word `depth-reduced`; caps before decoding), the kind and the directory entry (`image/png`, `.png`) follow; see CHECKLIST.md.

Written with AI assistance (Claude), reviewed by the maintainers.
