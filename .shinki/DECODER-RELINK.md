# Sena decoder source and relinking

The standalone Sena core statically links `wmv-decoder` (WMV/WMA, including
WMA Pro) and `na_mpeg2_decoder` (MPEG-1/2). They include code under
LGPL-2.1-or-later. See `WMV-WMA-NOTICE.md`, `MPEG-NOTICE.md` and
`LICENSE-LGPL-2.1` in this package.

Download the source from the same owner release as the binary. For an exact
commit download, use the `identity.adapter.commit` value in the ZIP's
`core.json` at `https://github.com/Project-Shinkirou/sena-rs/archive/<commit>.tar.gz`.
This is the complete corresponding source for the included Rust decoders and
for the Sena code that links them. `Cargo.lock` pins the dependency sources;
`rust-toolchain.toml` pins Rust 1.99.1. The original FFmpeg C files are provenance
references, not build inputs.

To rebuild and relink with decoder changes, edit `crates/na_wmv_player` or
`crates/na_mpeg2_decoder` in the extracted source. With Python 3.11 and the
platform build tools, run the same entry point used by release CI, on a host
matching the selected target:

```text
python .shinki/core-ci.py --target <triple> --mode standalone --out build-input
```

The release target triples are `x86_64-pc-windows-msvc`,
`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin` and `x86_64-apple-darwin`.
Use MSVC/Windows SDK and the Visual C++ x64 redistributables on Windows,
Linux C build tools plus `pkg-config`, `libasound2-dev`, `libxkbcommon-dev`
and `libwayland-dev` on Linux, or the Xcode command-line tools on macOS.
The script builds
and checks the locked `diagnostic-bridge` adapter. The `compiler-artifact`
entry for the adapter's `cdylib` in `build-input/cargo.jsonl` records the
relinked library path. No original game assets or user data are needed to build.

Recipients may modify and relink the core for their own use and reverse
engineer it to debug those modifications, as provided by LGPL 2.1 section 6.
