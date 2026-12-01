# sena-rs

<img src="./assets/icon.png" alt="icon" align="left" width="100" style="margin-right: 10px;" />

Rust cross-platform implementation of the SoftPAL engine.
Specifically, targeted for the game "Koikake".

<br clear="left"/>

## Shinki upstream integration

`shinki-latest` merges upstream `main` at `7f633dbb89408297827d6c1857eb8e97dc363dff`; the only upstream release tag is a prerelease. Published Shinki history and adapter integration remain intact.

The merge combines upstream movie audio and raster bindings with embedded pause/resume and offscreen rendering. Save restoration keeps the load-generation notification, the loaded checkpoint and upstream click-wait, tips, BGV and dynamic-string state. The pinned Shinki Kira dependency retains its teardown fixes and the upstream codec feature selection. The adapter uses Rust 1.99 and edition 2024.
The standalone desktop request dispatcher also handles the adapter's explicit cursor visibility request. Cursor-hide duration remains stored native state with an unsupported-operation warning, matching the adapter; no timer units are invented.


## ShinkiEMU core CI

CI runs the fork's locked `shinki-emu-sena-rs` adapter tests with `diagnostic-bridge` and reports builds for Windows, Linux, both macOS architectures, and the three iOS device/simulator targets. For iOS, tests run on the macOS host and CI links the iOS framework input without signing it.

The original [MS PGothic fallback](.shinki/MS-PGothic.txt) stays embedded. This workflow does not stage or upload binaries. Redistribution requires separate authorization for the complete embedded font.

Private Framework staging uses [`.shinki/release-attribution.json`](.shinki/release-attribution.json), which records the existing upstream pin and sequence from the Manager inventory. It does not reserve a Git tag or authorize redistribution.

## Example screenshots

* sena-rs on macOS
![On Mac](./assets/screenshot-mac.png)

* sena-rs on iOS
![On iOS](./assets/screenshot-ios.png)

| Platform | Targets |
|---|---|
| Linux | x86_64, aarch64 |
| Windows | x86_64, ARM64 |
| macOS | DMG app bundle |
| iOS | arm64 device, arm64 simulator, x86_64 simulator |
| Android | arm64-v8a, x86_64 |
| WebAssembly | wasm32-unknown-unknown |
| Nintendo Switch | Homebrew NRO, experimental; package build verified |
| PlayStation Vita | Homebrew VPK, experimental; package build verified |

See [platform build instructions](platform/README.md) for SDK requirements,
controls, artifacts, and validation limits. Console hardware has not been tested.

## Run

```bash
cargo run -p pal-vm --release --bin sena -- /path/to/game --nls sjis
```

## Library presentation and lifetime

`Engine` owns PAL execution, movies, native Kira audio, game menus and portable saves.
`renderer::WgpuBackend::new_offscreen` uses the same GPU compositor as the windowed
application; `read_rgba` copies its final image into reusable caller-owned storage.
It creates no window or event loop. Input coordinates must use that raster's size.

`AudioSystem::suspend` / `unsuspend` preserve script-paused channels. A caller that
pauses engine scheduling must also suspend audio and discard paused wall time.
On native targets `AudioSystem::shutdown` joins Kira's CPAL stream-management
worker; its owner-thread destructor provides the same cleanup on early errors.
Kira remains version 0.12.1, pinned to the narrowly patched native-owner fork.
Sena uses synchronously decoded `StaticSoundData`, not Kira streaming decoders.
`ScriptRuntime::load_generation` identifies successful native save restores.
Successful portable and original-save loads re-arm saving from the loaded
checkpoint, including loads made from a fresh title session. Subsequent saves
do not require an earlier in-session savepoint or retain an outgoing scene.
Platform owners drain `system_state_mut().take_window_requests()` and confirm actual
geometry with `confirm_window_geometry`; this never changes the renderer size.

## Shinki Embedded

`crates/shinki-emu-sena-rs` is a C ABI adapter for Sena's native VM. Directory
recognition does not expand the coverage verified by upstream.

The descriptor identifies the engine as `family_id = "softpal"` (shown as `SoftPAL`) and
this emulator as `plugin_id = "sena-rs"`, the upstream repository name (shown as `Sena`). These are independent identities: another
SoftPAL emulator may coexist under its own plugin ID. This does not expand Sena's
supported-title range or change its native save identity.

Build from this standalone fork with Rust 1.98 or newer and MSVC build tools for
the Windows target. The ABI and host-side build helper use
`Project-Shinkirou/ShinkiEMU@9cd899babbb54cbc84c3e9fbddfe192c2f9200c8`
(C ABI 3), with no adjacent host checkout required. Kira 0.12.1 is pinned to
`523790dbb7ddea5ca432f375a9f3180923f2ea1e` with explicit native CPAL worker shutdown:

```bash
cargo build --locked --release --target x86_64-pc-windows-msvc -p shinki-emu-sena-rs --features diagnostic-bridge
cargo test --locked -p shinki-emu-sena-rs --lib
```

`build.rs` records the actual target/profile and license inputs in
`OUT_DIR/core-build.json`; Cargo produces `shinki_emu_sena_rs.dll`.
The embedded adapter accepts Windows x64 MSVC, Linux x64 GNU, both macOS
architectures and iOS device/simulator targets. ShinkiEMU uses a `cdylib` with
`diagnostic-bridge` on the desktop and in its signed iOS Manager Framework.
Game archives and release-specific fonts come from the user's game tree; the upstream
`pal-vm/src/default.ttf` fallback is embedded into the library, not a separate
core Resource. Its SFNT metadata identifies Microsoft-supplied MS PGothic
(Ricoh/RYOBI) with restricted-use terms. Redistribution of the binary and that
font in corresponding source requires permission or a licensed replacement;
the MPL text alone does not close this asset's distribution rights.

Dynamic loading exports `shinki_emu_query` and installs the shared diagnostics bridge.
Static linking uses `shinki_emu_sena_rs::QUERY` without `diagnostic-bridge`, reusing the
host logger. The Manager owns the sole window/event loop and Present. A dedicated
native worker retains Sena's 16ms PAL cadence, original VM, game UI, Kira audio,
movie decoders and native save menus. It renders the complete native wgpu scene
offscreen and exports at most three independently owned immutable RGBA8 leases.
Leases remain releasable after close; close cancels platform services and joins
the worker before returning, permitting a new session in the same process.

The descriptor declares `CAP_RENDER_EXTENT` (320×320–3840×3840, default 1280×720,
aspect not preserved); the host-requested `render_extent` is startup-only and 0×0
selects 1280×720. `text_language` selects the native `jp` / `cn` / `tc` archive/text field.
The descriptor reports actual logical L and raster R; Manager resize affects O
without changing R. Pointer input is in displayed R pixels and goes through
Sena's existing coordinate conversion once. Save restoration invalidates queued
input and frame identity. Pause stops PAL time and suspends playing Kira channels.
No text/resource Hook or host audio mixer is used.

`pal_vm::runtime::visit_multilingual_text_data` exposes read-only data inspection
through the same UTF-16 record decoder, `TextLang` field selector and boot font
picker used by the runtime. It visits complete records and returns the selected
font path without creating a Runtime, running bytecode, initializing devices or
writing files. Archive-name NLS remains separate from the text language.

Prerequisites are a real native GPU and Kira audio device, a window-capable host,
and complete game resources/fonts. The read-only probe follows the native
initial archive profile to `Script.src`; it checks the `Sv20` header and an
aligned in-range entry point. The probe reads only within the selected root and
bounds its input; an executable or Steam app ID alone is not a match. A
successful probe does not establish runtime compatibility.
Native cursor-null is forwarded; upstream cursor-autohide remains only stored
state because upstream has no timer or documented units. Native aspect-mode sprite
transforms are retained, not translated into a host resize constraint.

These commands are verification entry points, not a completed playthrough claim.
Acceptance requires real final-frame comparison with the `sena` command above,
game-menu save/load, pause/audio, resize/pointer mapping, close/reopen with a held
CPU lease, and at least one real ending.

## License
Sena project code is under [MPL-2.0](./LICENSE-MPL-2.0). The linked
[WMV/WMA](./crates/na_wmv_player/UPSTREAM.md) and
[MPEG-1/2](./crates/na_mpeg2_decoder/UPSTREAM.md) decoders include
LGPL-2.1-or-later code. See the [corresponding source and relinking instructions](./.shinki/DECODER-RELINK.md)
and the separate [MS PGothic notice](./.shinki/MS-PGothic.txt).
