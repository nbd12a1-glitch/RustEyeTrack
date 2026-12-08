# RustEyeTrack - reference inventory
Date: 2026-12-08
All repositories are shallow clones for research, not integrated dependencies.

| Repository | Commit | Review focus |
|---|---|---|
| opentrack/opentrack | 0e756f8fdca15d0552cd552cd0a68e9991e576de | tracker-udp, tracker-neuralnet, filters, freetrackclient |
| AIRLegend/aitrack | ed7d58c7decbe47c12c1008d44ea00fa9fb28c87 | AITracker, models, Client; MIT source, review third-party model licenses |
| dimaland1/Eyetrack | aae0611ec3ebf755dfa099725b45b7d51c13fe73 | capture.py, face.py, gaze_model.py, filters.py, calibration.py, geometry.py, output.py, profiles, research; GPL-3.0; reference only unless compatible licensing chosen |
| yakhyo/gaze-estimation | 417c5962e71c65074b5970f980a129f87440f040 | onnx_inference.py, preprocessing, logits decoding; MIT source, separate weight/data rights must be verified |
| l1npengtul/nokhwa | 0ceddb5a8526055642a246b2d9be3cc0a564ddf4 | Windows Media Foundation backend, frame capture |
| pykeio/ort | 2092bf40d07032e2eec459e0942a953e97153a88 | CPU session, thread limit, memory reuse, profiling |

## Initial source findings
- OpenTrack tracker-udp/ftnoir_tracker_udp.cpp receives six doubles, rejects NaN/infinity, drains pending datagrams and retains the last valid pose. Confirm axis order, units, endian and default port with protocol docs and headers before implementation.
- OpenTrack tracker-neuralnet/models contains head-localizer.onnx (279403 bytes) and small head-pose ONNX models (~12.9 MB). Weight licensing and measured performance pending.
- Eyetrack is a direct functional reference, not a requirement to copy its GPL code. Review notices and per-model terms separately.
- MobileGaze onnx_inference.py uses RGB normalized NCHW input and yaw/pitch logits decoded to radians; confirm actual model input/output and benchmark. Weight files not independently downloaded or verified.
- May1: i5-4690, 8 GB RAM, HD 4600, no Rust toolchain or webcam detected. CPU-only single-worker prototype is proposed; game FPS impact not measured.
- No app source, dependency installation, or release build performed. Architecture/workflow approval is pending.
