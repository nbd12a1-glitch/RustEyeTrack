# Stage 03 — offline real-image vision pipeline
2026-12-08. May1 Intel i5-4690, Rust/ORT as stage 02. Implemented in tools/model-probe/src/vision.rs, experimental adapter rather than production camera integration.
RGB8 frame validation, letterbox, BlazeFace 896-anchor decoding, weighted NMS top face, rotated square ROI, bilinear RGB NCHW normalization, preallocated input buffers, mesh 478x3 and presence logit validation, full-image coordinate mapping, horizontal iris ratio from both eyes, reuse ROI and clear on low confidence/size change. Model input/output contracts and algorithms referenced from Apache-2.0 yakhyo/mediapipe-face-mesh-onnx commit 3bdf1e0d100a4c709766c051a0c9e9cdab1fed62; local fixture files from assets/inputs, not redistributed. image crate JPEG feature is dev-only for fixture decode.
TDD RED exit 101 missing Vision API. GREEN cargo test --offline exit 0: 2 integration tests pass, including both models and two real images, repeated ROI, blank/loss, reacquisition, invalid dimensions. No skipped tests. Source fixture is static, not a human eye accuracy/pose test. No claims about identity or medical attributes.
Release example vision_bench exit 0: 15 warm-up + 100 timed frames per configuration. Same static fixture, preserving source aspect ratio. Timings include preprocessing, model inference and postprocess/iris geometry, exclude JPEG decode/resize, camera capture, calibration, pose solving, output and game.
| Threads | RGB dimensions | Mode | P50 ms | P95 ms | Detector runs/100 |
|---:|---|---|---:|---:|---:|
|1|320x480|detect+mesh|14.888|15.249|100|
|1|320x480|tracked ROI|12.179|12.839|0|
|1|480x720|detect+mesh|14.983|15.259|100|
|1|480x720|tracked ROI|12.231|12.552|0|
|2|320x480|detect+mesh|11.915|13.836|100|
|2|320x480|tracked ROI|9.416|9.665|0|
|2|480x720|detect+mesh|11.970|12.800|100|
|2|480x720|tracked ROI|9.496|9.745|0|
Reproduce: use stage 02 environment, set FIXTURE_DIR to references/mediapipe-face-mesh-onnx/assets/inputs, cd tools/model-probe; cargo test --offline; cargo run --release --offline --example vision_bench. Need cargo fetch on fresh machine.
Limits: only static fixture; no numerical parity vs upstream Python, continuous head motion, blink/occlusion/gaze accuracy, camera frames, 6DoF PnP metric pose, nine-point calibration, scheduler, actual CPU/RAM percentage or ETS2 FPS benchmark. ROI reacquisition may need motion-video tuning. Iris ratio is uncalibrated, not gaze angle. Core and vision adapter not yet connected. At 20 FPS, one-thread tracked ROI takes approximately 244 ms of wall time per second on the measured static image; if entirely one busy core that is approximately 6.1% of 4 logical CPUs, not a utilization measurement. Evaluate Eco 10–15 FPS and 20 FPS under actual game load rather than claim the 3% target.
