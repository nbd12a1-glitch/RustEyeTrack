# Model validation v0.1 — artifact acquisition, not runtime validation
2026-12-08. Candidate source: https://github.com/yakhyo/mediapipe-face-mesh-onnx at 3bdf1e0d100a4c709766c051a0c9e9cdab1fed62. Clone and LICENSE inspected on May1.
Official original model card: https://storage.googleapis.com/mediapipe-assets/Model%20Card%20MediaPipe%20Face%20Mesh%20V2.pdf (p.1: Apache-2.0, 256x256 crop, 478 points, relative depth and face flag). Source port declares Apache-2.0; retain notices and verify BlazeFace model terms and exact converted artifact provenance before distribution.
Both release files downloaded locally, excluded by gitignore:
| Artifact | Bytes | Locally measured SHA-256 |
|---|---:|---|
| face_detection_short_range.onnx | 470549 | 2f2689b040becf555706d2cb978d2f0e3296ea82413734fba9a856c66c5f2b17 |
| face_landmarker_Nx3x256x256.onnx | 4864717 | 111795f8703cdeb6d0c68a9f3cc966a0f23f8786bb00f4577a11f461fc4276ac |
Base URL https://github.com/yakhyo/mediapipe-face-mesh-onnx/releases/download/weights/
Hashes are fingerprints of downloaded bytes, not comparison with an independently published checksum. Combined size 5,335,266 bytes. Upstream declares input NCHW 128x128 and 256x256 respectively. Face mesh output uses relative depth, not a directly metric six-axis pose. Use camera calibration and canonical 3D geometry/PnP; validate axes and scale. Decode detector anchors, NMS, rotated ROI mapping and presence logit correctly; verify tensor metadata, opset and FP32 outputs with the chosen runtime.
No ONNX or ONNX Runtime Python package, numpy, cv2, mediapipe or Rust compiler detected on May1. No runtime, numerical parity, latency or live gaze test yet. No webcam detected. Do not claim model approved for release.
Acceptance after flow approval: load with pinned ORT CPU, inspect input/output metadata; verify finite 478 points and confidence on authorized fixtures; compare against upstream known outputs; measure p50/p95 latency across 1 and 2 threads and track ROI recovery. Verify head pose with known rotations and translations, calibration on held-out targets, and real camera/game frame times.
