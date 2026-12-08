# Decisions v0.1
Proposed, not approved. Native Windows Rust core; ONNX CPU candidate; shared face landmarks; iris horizontal assist; separate OpenTrack bridge; no proprietary model redistribution; no image uploads; one worker and latest-frame mailbox. 20 Hz tracking and 60 Hz output starting targets. Exact model artifact/runtime version, licensing and benchmark gates unresolved. Precision dual-eye model deferred. No implementation until v0.1 flow approved.

## 2026-12-08 — Licensing decision
GPL-3.0-only selected for RustEyeTrack original code. Rationale: preserve source availability for distributed derivative works; compatible with Apache-2.0 and MIT components, and potential GPLv3 Eyetrack integration if applicable conditions are met. Commercial use and sale remain permitted. Official builds intended free of charge. No change to architecture or runtime behavior. Third-party assets retain original terms. See LICENSE and THIRD_PARTY_NOTICES.md; full distribution audit pending.
