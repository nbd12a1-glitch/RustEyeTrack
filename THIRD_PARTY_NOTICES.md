# Third-party notices and distribution policy
RustEyeTrack original code is GPL-3.0-only. Third-party material retains its own license; this document is a preliminary inventory, not a complete release audit.

| Component | License / status | Use |
|---|---|---|
| [Eyetrack](https://github.com/dimaland1/Eyetrack), aae0611ec3ebf755dfa099725b45b7d51c13fe73 | GPL-3.0 per upstream | Research reference only; no direct source port established |
| [OpenTrack](https://github.com/opentrack/opentrack), 0e756f8fdca15d0552cd552cd0a68e9991e576de | Per-file terms | Separate UDP receiver, not bundled |
| [MediaPipe Face Mesh ONNX](https://github.com/yakhyo/mediapipe-face-mesh-onnx), 3bdf1e0d100a4c709766c051a0c9e9cdab1fed62 | Apache-2.0 | Vision adapter references upstream tensor, anchor, NMS and ROI algorithms; Rust implementation is modified/reimplemented |
| [Google MediaPipe](https://github.com/google-ai-edge/mediapipe) | Apache-2.0 per upstream | Origin of BlazeFace / Face Landmarker topology and weights |
| [ort](https://github.com/pykeio/ort) 2.0.0-rc.15 | MIT OR Apache-2.0 | Model probe binding |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) 1.31.0 | MIT plus third-party notices | Separately installed CPU runtime |
| [image](https://github.com/image-rs/image) 0.25.10 | MIT OR Apache-2.0 | Test-only JPEG fixture decoding |

Attribution: yakhyo/mediapipe-face-mesh-onnx model source headers identify Copyright 2026 Yakhyokhuja Valikhujaev. Preserve applicable notices. Apache-2.0 text: [licenses/Apache-2.0.txt](licenses/Apache-2.0.txt).
The selected BlazeFace and Face Landmarker ONNX artifacts are local research downloads. Upstream describes BlazeFace as a conversion of MediaPipe 0.10.14 TFLite and the 478-point mesh as weights extracted from Google's face_landmarker.task. See docs/MODEL_VALIDATION.md for exact fingerprints. Before redistributing, confirm artifact-specific terms, preserve required attributions, and ship applicable license files.
MobileOne/MobileNetV2 gaze weights trained on Gaze360 are reported as non-commercial by Eyetrack; excluded from redistribution. Do not assume GPL-3.0 grants rights to any external models, datasets or images.
Before releasing binaries: inventory all actually linked/shipped dependencies and transitive components, preserve their license texts and notices (including ONNX Runtime ThirdPartyNotices.txt if bundled), verify model/fixture rights, provide complete corresponding source under GPL-3.0, and document reproducible build instructions. Do not bundle OpenTrack or upstream clone directories by default. No official release yet.
