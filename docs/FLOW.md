# Runtime flow v0.1
Start -> check model/camera -> open capture -> take latest frame -> locate or track ROI -> landmarks/confidence -> head pose -> if calibrated and eyes valid add horizontal gaze -> filter/fuse -> snapshot -> independent UDP output.
Missing camera/model: stop with clear error, allow retry. Face lost: hold briefly, fade to neutral if stale, reacquire and reset filters; no extrapolation after loss. Invalid eyes/blink: head only (short gaze hold then fade). Pause -> neutral; recenter -> reset reference; stop -> neutral then release device. Output has no acknowledgement; report local send status, not confirmed game connection.
Calibration: collect 9 targets with gentle head movement; reject low quality, keep prior valid calibration on cancellation; no gaze contribution until valid. Persist only settings and calibration coefficients.
Proposed; awaiting flow approval. See archify/v0.1/workflow.json.
