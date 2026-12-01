# ADR-006: Android application and Rust integration

**Status:** Accepted engineering recommendation for documentation; implementation proof required. **Date:** 2026-12-01.

## Context and problem

Android requires Kotlin/native APIs and lifecycle control, while Rust should share networking/security logic. Async callbacks and process recreation complicate FFI.

## Options and evaluation

UniFFI offers generated typed bindings and error mapping; raw JNI gives flexibility but more unsafe glue; a separate Rust service adds IPC/lifecycle and packaging complexity. Evaluate ABI stability, callbacks, async cancellation, build support, debugging, maintenance and app lifecycle.

## Decision and consequences

Use Kotlin host with generated UniFFI bindings for the narrow engine facade. Export synchronous command submission/cancellation and operation IDs; deliver bounded callback events on a documented thread. Do not expose Rust futures or Tokio types. Kotlin owns permissions and lifecycle; Rust owns core operation state. The exact binding version and generated ABI must be proven before integration code.

## Risks and validation

Callback/thread and process death bugs can leak work or crash app. Validate event backpressure, shutdown, ABI packaging, API 29 floor and Kotlin/Rust interop. Related: Android integration, ADR-007/008.
