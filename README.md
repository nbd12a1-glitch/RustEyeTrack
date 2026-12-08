# RustEyeTrack

Free, performance-first native Rust head and eye tracking for Euro Truck Simulator 2 and American Truck Simulator (in development).

## Status
Architecture v0.1 approved. Stage 01 dependency-free core passes 12 tests and optimized library build on May1. Not yet a working webcam tracker or game-ready executable.

## Build and test
With Rust installed: `cargo test --offline` and `cargo build --release --offline`.
On May1 use RUSTUP_HOME=D:/AI_Workspace/tools/rust/rustup and CARGO_HOME=D:/AI_Workspace/tools/rust/cargo, and add CARGO_HOME/bin to the shell PATH.

## Documentation
- [Approved architecture](docs/ARCHITECTURE.md) / [workflow](docs/FLOW.md) / [approval](docs/APPROVAL.md)
- [Stage 01 results](docs/STAGE_01.md)
- [Model validation](docs/MODEL_VALIDATION.md)
- [Reference inventory](references/RESEARCH.md) / [deep research](references/DEEP_RESEARCH.md)

## Planned MVP
CPU-only native webcam tracking, optional horizontal iris gaze assist, 9-point calibration, independent 60 Hz UDP output to OpenTrack, latest-frame processing, no background preview. Model inference and FPS impact not yet measured.

## Licensing
Project license not yet selected. Upstream reference repositories and model weights are not redistributed.
