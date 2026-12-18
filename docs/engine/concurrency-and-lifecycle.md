# Concurrency and lifecycle

## Runtime ownership and startup

The engine composition root owns exactly one Tokio runtime per hosted engine unless the host explicitly supplies a documented runtime. Never create a runtime per command. Startup validates configuration, opens the transfer-specific store, applies/verifies its migration, reconciles interrupted transfers and runs startup cleanup before returning the handle. Identity, trust, authenticated transport and production transfer capabilities remain unavailable; transfer-store readiness does not imply secure readiness. Runtime policy and thread counts are measured; avoid fixed worker assumptions across platforms.

`EngineStorageConfig` carries the database file path and private receive-staging root selected by the host/platform adapter. It does not choose a public Downloads directory or invent a second storage root. The engine owns one `TransferManager` for its lifetime. Its supervised cleanup runs at startup through `TransferManager::open`, then at a configured interval no longer than 24 hours. Failures leave cleanup due, mark `transfer_maintenance_degraded`, emit a safe failure event and retry after the configured shorter delay. SQLite/filesystem calls run through `spawn_blocking`, serially, so maintenance does not overlap and does not block the Tokio executor.

On shutdown, the actor stops command admission, signals the maintenance supervisor and waits up to the configured shutdown timeout. A completed maintenance job releases the manager normally. If a blocking filesystem/database operation exceeds that deadline, the supervisor is aborted, shutdown reports `TransferMaintenanceShutdownTimedOut`, and the in-flight blocking closure may finish after the engine reports stopped; its `Arc` keeps the manager alive until then. Restart reconciliation remains responsible for interrupted work. Checkpoints remain durable, Completed destinations are not removed, and shutdown does not convert an interrupted task to Completed. No separate runtime or permanent maintenance thread is created.

## Tasks, cancellation and supervision

Every spawned task has an owner, name, cancellation signal and completion/join path. Parent cancellation cascades to children. Session tasks are children of session; transfer tasks are children of transfer service and session/operation policy. Shutdown stops new commands, cancels workers, allows bounded transfer-maintenance completion, closes sessions, flushes DB and joins tasks by deadline. Deadline expiry is reported; durable recovery handles process death.

Expected remote disconnects are task results, not panics. A supervisor restarts only classified recoverable service workers with bounded backoff; repeated failure marks capability degraded. Panics signal defects and must be captured at task boundaries for diagnostics without treating invalid state as safe to retry.

## Communication and state

Prefer ownership passing and message channels over shared mutable state. Use bounded `mpsc` for commands, `watch` for latest state, and broadcast only for events where lag is detectable and recoverable. Mutex/RwLock guards never cross `.await`; lock order must be documented if multiple locks are unavoidable. Persist state before emitting an event that promises durability.

## Backpressure and limits

All queues, frame lengths, simultaneous sessions, candidates, pending handshakes, transfer streams and buffers have configurable conservative limits. A slow consumer causes explicit backpressure, coalescing or rejection. Data plane uses bounded chunks and disk streaming. Timeouts exist for handshake phases, user approval, idle/liveness and IO; exact values are configurable and validated by NFR testing. Retry uses exponential backoff+jitter, finite attempt/time budget and cancellation.

## Android lifecycle

The host communicates foreground/background/suspend/resume signals. Core cannot promise a suspended Android process continues running. Before suspension where callback is available, checkpoint recoverable work; after resume, re-enumerate interfaces, reconcile sessions/transfers and refresh stale status. User-visible work requiring foreground service must follow current Android policy and permission rules.

## Related

[Error recovery](error-handling-and-recovery.md), [Android integration](../platform/android-platform-integration.md), [PL-IMP-008](../implementation/PL-IMP-008-engine-transfer-lifecycle-integration.md).
