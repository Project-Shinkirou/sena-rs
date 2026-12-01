# Decoder provenance

Library source synchronized from [xmoezzz/siglus_rs](https://github.com/xmoezzz/siglus_rs/tree/5f358ef1360b0439e92aed2b749e8f25d8721954/crates/na_wmv_player), commit `5f358ef1360b0439e92aed2b749e8f25d8721954` (2026-10-23 import). Desktop player binaries and optional desktop dependency changes were not imported.

The ASF API retains every pending payload across `next_frame` returns for both video and audio. This is the upstream equivalent of sena_rs's multiple-payload regression fix.

The imported decoder supports WMV3 Simple/Main and progressive WVC1 paths, plus WMA Professional. Advanced interlaced pictures, range mapping, and slice start codes remain explicit errors; they must not be advertised as supported. Existing WMV2 and WMA synthetic fixtures are exercised by `pal-vm/tests/movie_timing.rs`.

## WMV/WMA redistribution notice

Sena statically links this decoder. It contains project code under MPL-2.0
and Rust adaptations of FFmpeg under LGPL-2.1-or-later, including the WMA Pro
decoder and tables (`src/wma/pro.rs` and `src/wma/pro_tables.rs`) and portions of
the ASF, WMV2/MSMPEG4, VC-1 and WMA v1/v2 implementations. See `LICENSE-MPL-2.0`
and `LICENSE-LGPL-2.1`.

Corresponding upstream notices, with paths relative to the reviewed
[FFmpeg n7.1.1 reference](https://github.com/FFmpeg/FFmpeg/tree/db69d06eeeab4f46da15030a80d539efb4503ca8):

- `libavformat/asfdec_f.c`: Copyright (c) 2000, 2001 Fabrice Bellard.
- `libavcodec/simple_idct.c` and `simple_idct_template.c`: Copyright (c) 2001
  Michael Niedermayer <michaelni@gmx.at>. Based upon some commented-out C code
  from mpeg2dec (`idct_mmx.c`, written by Aaron Holtzman <aholtzma@ess.engr.uvic.edu>).
- `libavcodec/msmpeg4dec.c`, `msmpeg4data.c` and `msmpeg4_vc1_data.c`:
  Copyright (c) 2001 Fabrice Bellard; Copyright (c) 2002–2013 and 2002–2004
  Michael Niedermayer <michaelni@gmx.at>.
- `libavcodec/mpegvideo.c`: Copyright (c) 2000, 2001 Fabrice Bellard;
  Copyright (c) 2002–2004 Michael Niedermayer <michaelni@gmx.at>.
- `libavcodec/wmv2dsp.c`: `src/na_wmv2dsp.rs` adapts its LGPL-2.1-or-later
  WMV2 inverse transform.
- `libavcodec/wmv2.h`, `wmv2dec.c`, `wmadata.h` and `wmadec.c`:
  Copyright (c) 2002 The FFmpeg Project.
- `libavcodec/wma.c`: Copyright (c) 2002–2007 The FFmpeg Project.
- `libavcodec/vc1.c`, `vc1_mc.c`, `vc1_loopfilter.c`, `vc1dsp.c`, `vc1data.c`,
  `vc1data.h` and `vc1_vlc_data.h`: Copyright (c) 2011 Mashiat Sarker Shakkhar;
  Copyright (c) 2006 and 2006–2007 Konstantin Shishkov.
- `libavcodec/wmaprodec.c`: Copyright (c) 2007 Baptiste Coudurier, Benjamin
  Larsson, Ulion; Copyright (c) 2008–2011 Sascha Sommer, Benjamin Larsson.
- `libavcodec/wmaprodata.h`: Copyright (c) 2007 Baptiste Coudurier, Benjamin
  Larsson, Ulion; Copyright (c) 2008–2009 Sascha Sommer.
- `libavcodec/get_bits.h`: Copyright (c) 2004 Michael Niedermayer <michaelni@gmx.at>.
- `libavcodec/vlc.c`: Copyright (c) 2000, 2001 Fabrice Bellard; Copyright (c)
  2002–2004 Michael Niedermayer <michaelni@gmx.at>; Copyright (c) 2010 Loren Merritt.
- `libavcodec/sinewin.h` and `sinewin_tablegen.h`: Copyright (c) 2008 Robert Swain;
  Copyright (c) 2009 Reimar Döffinger <Reimar.Doeffinger@gmx.de>.
- `libavutil/tx_template.c`: Copyright (c) Lynne; Copyright (c) 2008 Loren Merritt;
  Copyright (c) 2002 Fabrice Bellard.
