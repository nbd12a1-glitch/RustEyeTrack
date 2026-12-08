# RustEyeTrack

Free, performance-first native Rust head and eye tracking for Euro Truck Simulator 2 and American Truck Simulator (in development).

## Status
Architecture v0.1 approved. Stage 01 dependency-free core passes 12 tests and optimized library build. Stage 02 native ONNX CPU model smoke test passed. Stage 03 offline real-image vision adapter passed on two reference images, including ROI reuse and reacquisition. These are not yet an integrated webcam tracker or game-ready executable.

## Build and test
Core: `cargo test --offline` and `cargo build --release --offline` (Rust installed).
On May1 use RUSTUP_HOME=D:/AI_Workspace/tools/rust/rustup and CARGO_HOME=D:/AI_Workspace/tools/rust/cargo, and add CARGO_HOME/bin to the shell PATH.
Model/vision probe: see [Stage 02](docs/STAGE_02.md) and [Stage 03](docs/STAGE_03.md) for required local DLLs, toolchain and model/fixture paths.

## Documentation
- [Approved architecture](docs/ARCHITECTURE.md) / [workflow](docs/FLOW.md) / [approval](docs/APPROVAL.md)
- [Stage 01: core](docs/STAGE_01.md) / [Stage 02: ONNX](docs/STAGE_02.md) / [Stage 03: vision](docs/STAGE_03.md)
- [Model validation](docs/MODEL_VALIDATION.md)
- [Reference inventory](references/RESEARCH.md) / [deep research](references/DEEP_RESEARCH.md)

## Planned MVP
CPU-only native webcam tracking, optional horizontal iris gaze assist, 9-point calibration, independent 60 Hz UDP output to OpenTrack, latest-frame processing, no background preview. Camera capture, head pose solver, calibration, continuous output and live FPS impact remain unverified/unimplemented.

## Licensing
RustEyeTrack is licensed under [GPL-3.0-only](LICENSE). Official builds are intended to remain free of charge. Commercial use and redistribution remain permitted under GPL terms. See [third-party notices](THIRD_PARTY_NOTICES.md). Upstream reference repositories, model weights, runtime DLLs and fixture images are not redistributed.
