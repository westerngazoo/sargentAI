# 0003 — The Estudio's drawing runs on the device

- **Date:** 2026-12-02
- **Status:** accepted
- **Deciders:** Gustavo Delgadillo (owner), Claude
- **Touches:** `project-specifics.md` (domain notes), R-0069 (OQ-3), SPEC-0069

## Context

`project-specifics.md` keeps the intelligence on the server: the app is thin,
so the model improves without app releases and behaves the same on every
phone. ADR 0002 made one exception, pose estimation from video.

R-0069 (the Estudio) asks for a 3D figure the lifter turns with a finger,
drawn by a Rust crate on motoreel, with Flutter only hosting the canvas
(owner, 2026-12-01). A drag needs a new frame in a few milliseconds. The
fitAI spike (2026-11-22/23) measured motoreel at 19 ms a frame (faceted) and
48 ms (x-ray) in WebAssembly; motoreel R-0022 then made its depth order 4–9×
faster (2.5 ms a frame natively on an Apple M5). Nothing has been measured on
a mid-range Android phone. A round trip to the server per frame cannot keep
up with a drag on the target market's networks.

## Decision

The `estudio` crate runs on the device: WebAssembly in the web build first,
a native library on Android and iOS after a measurement on a mid-range
Android phone. It **draws only**. It computes no posture or moment a number
depends on: every number it shows comes from the server's exercise library
(R-0066), exactly as served, and the figure's lengths come from the server
too. It may place what carries no number (a hanging arm, the camera).
Physics, validation and the model stay on the server.

## Alternatives considered

- **Draw on the server.** Keeps the client thin. Rejected: every turn of the
  camera is a request, and a range of frames as images is a large answer.
- **A 3D engine on the client (glTF).** Rejected: a second drawing of the
  figure, which breaks "the reel and the app are the same image" (R-0069
  AC22), and a second export from motoreel's assets.
- **Run the physics on the device too.** One fewer round trip per body
  change. Rejected: it moves the model into app releases, the thing the
  thin-client rule exists to avoid.

## Consequences

- **Better:** the figure turns at the device's frame rate, offline once the
  range is loaded; the reels are the crate's own frames.
- **Worse:** the drawing improves only with an app release; a drawing bug
  ships to devices. The crate's output is deterministic and tested byte for
  byte (R-0069 AC3), which bounds this.
- **Worse:** the web build carries a WebAssembly module (its size is
  measured in SPEC-0069's slice 69-j), and the native build will need an FFI
  bridge, a new dependency named in its own slice.
- **Worse:** slow phones may not draw fast enough. The native slice
  measures a floor; what the app does below it (the Estudio unavailable with
  a clear message, or a reduced drawing) is the owner's product decision.
- **Worse:** the range JSON becomes a contract with deployed clients. The web
  build ships with each API release, so they move together; installed native
  apps do not, so the native slice versions the contract first.
- **Worse:** the WebAssembly module carries the figure's assets (MakeHuman,
  CC0) and the embedded fonts (SIL OFL 1.1); its measured size counts them.
