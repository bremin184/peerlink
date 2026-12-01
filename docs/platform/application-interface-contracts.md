# Application interface contracts

## Common semantic contract

Both applications call the same engine facade semantics: initialize, submit typed command, receive immediate reply/operation ID, subscribe to typed events, cancel, query snapshots, shutdown. Commands are versioned and idempotency-keyed where retried. Event delivery is bounded and can lag; clients refresh authoritative snapshots. UI never makes cryptographic, trust or transport decisions.

The complete command/reply/event inventory and snapshot sequencing contract is owned by [engine-interface-specification.md](../engine/engine-interface-specification.md); this document only defines host-specific mapping and lifecycle.

Command families: device list/status; start/approve/cancel pairing; revoke trust; connect/disconnect; feature grant/revoke; start/cancel/retry transfer; query transfer; diagnostics export request. Sensitive commands must carry explicit user-originated authorization context. Engine independently validates policy and grants. Long operations emit started/progress/paused/recovered/completed/failed events with operation and correlation IDs.

## Windows

Proposed in-process Rust facade call; UI framework remains under ADR. If later process separation is accepted, a named-pipe contract must authenticate local caller, restrict ACL, validate message bounds/version, propagate cancellation and avoid exposing engine authority to arbitrary local processes.

## Android

Kotlin bridge uses UniFFI or selected generated JNI surface. Bridge declares callback thread, object lifetime, error mapping, event backpressure, async cancellation and native teardown. Activity recreation must not duplicate operations; engine operation IDs provide reconciliation. Android permission prompts remain in Kotlin and return constrained grants to engine.

## Version and error compatibility

App/engine versions ship together initially; bridge has explicit ABI/API version check. Stable error codes map to platform-specific UX without losing correlation IDs. Unsupported command/version fails clearly. Bridge tests exercise queue saturation, cancellation races, callback after shutdown, process recreation and hostile/malformed bridge inputs.

## Related

[Engine interface](../engine/engine-interface-specification.md), [platform docs](windows-platform-integration.md), [Android](android-platform-integration.md).
