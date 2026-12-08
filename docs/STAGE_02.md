# Stage 02 — native ONNX model smoke test and CPU profiling
2026-12-08, May1, Intel i5-4690 / Windows 10 x64. Rust 1.100.1 GNU, ort=2.0.0-rc.15, API 31, dynamic CPU library, ONNX Runtime 1.31.0. ORT official archive SHA-256 3958d8a44984160692c1b4ffd0de3cb48f8c39f9d34bb31e433db06e30b82195 matched GitHub release digest. Local LLVM-MinGW 20261202 UCRT archive digest 89853ceeae5863c9e69b13576d0da910b586aff5b250a3a4c2951cd71b497158 matched; needed llvm dlltool; keep bundled Rust GNU linker to avoid missing libgcc. No global PATH changes.
Separate tools/model-probe crate; core remains zero-dependency. RED (missing probe API) exit 101, GREEN cargo test --offline exit 0, 1 integration test passed (both models execute). Native release benchmark exit 0.
15 warm-up + 100 timed inference runs each; constant synthetic NCHW f32 tensor 0.5, CPU, sequential default, inter-op 1, both spinning disabled; no camera or game. Timings measure Session::run only, not tensor construction or postprocessing.
| Model | Threads | P50 ms | P95 ms | Output element counts |
|---|---:|---:|---:|---|
| BlazeFace | 1 | 1.829 | 1.949 | 14336,896 |
| BlazeFace | 2 | 1.364 | 1.508 | 14336,896 |
| Face Landmarker | 1 | 9.527 | 9.799 | 1434,1 |
| Face Landmarker | 2 | 6.706 | 7.029 | 1434,1 |
Finite values across all outputs/runs. Expected counts confirm detector 896x16 + 896 logits, mesh 478x3 + presence logit. This is not evidence of detection quality, pose precision, CPU percent, RAM, latency of live camera, or FPS impact. Default remains 1 inference thread; compare 2 in real workloads. Inference at 20 FPS on one thread would occupy roughly 190 ms/s of wall time in mesh alone (approx 4.8% of four logical CPUs if fully CPU-bound on one thread; not measured process utilization). Need tune to actual game.
Reproduce: set RUSTUP_HOME and CARGO_HOME as stage 01; prepend LLVM-MinGW bin then cargo bin to PATH; set CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER to Rust toolchain self-contained x86_64-w64-mingw32-gcc.exe; ORT_DLL to official local onnxruntime.dll; MODEL_DIR to local models/research. cd tools/model-probe; cargo test --offline; cargo run --release --offline. First-time builds require cargo fetch. No model weights or runtime DLLs committed.
Next: detector decoding/ROI, real-image parity, head pose geometry and calibration, native capture + independent UDP worker, real webcam and game benchmark.
