# Sena Worker adapter

The Web target uses the upstream PAL VM and its CPU scene rasterizer, with
one cooperative update per Manager tick. It uses the same Kira mixer as
host-audio builds, pulled as stereo at 48 kHz. Manager owns the clock, input,
presentation and save overlay. No threads, DOM, private audio context or
ungranted filesystem access are required.

The CoreKit query and session bridge are adapted from Project-Shinkirou/ethornell-rs
at 18c7f901e9f05a5719c04bfe1a48f3470d662d24 under MPL-2.0. The PAL VM is
from the rolling upstream at 5ea58b0a02bd591b0267c8b48b6969147c76ccd3.
The browser producer and Android packaging changes share 0.1.0-shinki-6.
CoreKit stage_web.py replaces the local runner version with release identity.

Run the build and bindings steps in .github/workflows/sena-web.yml, then run
the real-game smoke against an isolated copy of the package. The test grants
only the game's root PAC files and never writes to the game folder.

    python crates/shinki-emu-sena-web/smoke.py MANAGER PKG GAME OUTPUT --audio-device nullaudiodevice --archive STAGED_ZIP

The smoke counts Worker performance reports, verifies a CPU frame lease,
sends Enter and pause/resume, checks nonzero PCM against a clocked null
consumer, captures two frames and requests orderly shutdown. No audible
playback or full-route claim follows from these checks. Save overlay reads,
writes, deletion and range constraints are tested by node test.mjs. In-game
save/load, save timestamps, localized editions and movies remain unverified.
The browser path currently presents a finished frame at logical resolution.
It has no Manager scene submission, asset upscaling, internal resolution
override, captions or text replacement. Worker save writes use the Manager
persist message, which does not acknowledge durable storage to the VM.
