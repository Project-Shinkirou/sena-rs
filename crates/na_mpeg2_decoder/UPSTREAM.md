# Upstream

Imported from https://github.com/xmoezzz/siglus_rs at commit
`5f358ef1360b0439e92aed2b749e8f25d8721954`, `crates/na_mpeg2_decoder`.

This import contains the video, demux, conversion and video-pipeline
sources. The standalone players and the separate audio pipelines are omitted.
The manifest and lib.rs expose that subset without desktop or audio dependencies.
Six upstream let chains were rewritten as equivalent Option filters/equality
checks to retain this workspace's Rust 2021 / Rust 1.87 compatibility.

## MPEG-1/2 redistribution notice

Sena statically links this decoder. It contains project code under MPL-2.0
and Rust adaptations of FFmpeg under LGPL-2.1-or-later. See `LICENSE-MPL-2.0`
and `LICENSE-LGPL-2.1`.

The adaptations include the Simple IDCT (`src/video/idct.rs`), MPEG-1/2 tables
and VLC code (`src/video/tables.rs`, `src/video/vlctables.rs`, `src/video/vlc.rs`),
and edge emulation (`src/video/videodsp.rs`). Corresponding notices from
[FFmpeg n7.1.1 `libavcodec`](https://github.com/FFmpeg/FFmpeg/tree/db69d06eeeab4f46da15030a80d539efb4503ca8/libavcodec):

- `simple_idct_template.c`: Copyright (c) 2001 Michael Niedermayer <michaelni@gmx.at>.
  Based upon some commented-out C code from mpeg2dec (`idct_mmx.c`, written by
  Aaron Holtzman <aholtzma@ess.engr.uvic.edu>).
- `mpeg12.c`, `mpeg12data.c` and `mpeg12dec.c`: Copyright (c) 2000, 2001
  Fabrice Bellard; Copyright (c) 2002–2004 and 2002–2013 Michael Niedermayer
  <michaelni@gmx.at>.
- `vlc.c`: Copyright (c) 2000, 2001 Fabrice Bellard; Copyright (c) 2002–2004
  Michael Niedermayer <michaelni@gmx.at>; Copyright (c) 2010 Loren Merritt.
- `videodsp_template.c`: Copyright (c) 2002–2012 Michael Niedermayer;
  Copyright (c) 2012 Ronald S. Bultje.
