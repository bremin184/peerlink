# Concurrency and lifecycle

## Runtime ownership and startup

The engine composition root owns exactly one Tokio runtime per hosted engine unless the host explicitly supplies a documented runtime. Never create a runtime per command. Startup validates adapters/config, opens storage, loads identity, constructs services, starts supervised discovery/session workers and emits ready/degraded capability state. Runtime policy and thread counts are measured; avoid fixed worker assumptions across platforms.

## Tasks, cancellation and supervision

Every spawned task has an owner, name, cancellation token and completion/join path. Parent cancellation cascades to children. Session tasks are children of session; transfer tasks are children of transfer service and session/operation policy. Shutdown stops new commands, cancels discovery and retry loops, allows bounded transfer checkpointing, closes sessions, flushes DB and joins tasks by deadline. Deadline expiry is reported; durable recovery handles process death.

Expected remote disconnects are task results, not panics. A supervisor restarts only classified recoverable service workers with bounded backoff; repeated failure marks capability degraded. Panics signal defects and must be captured at task boundaries for diagnostics without treating invalid state as safe to retry.

## Communication and state

Prefer ownership passing and message channels over shared mutable state. Use bounded `mpsc` for commands, `watch` for latest state, and broadcast only for events where lag is detectable and recoverable. Mutex/RwLock guards never cross `.await`; lock order must be documented if multiple locks are unavoidable. Persist state before emitting an event that promises durability.

## Backpressure and limits

All queues, frame lengths, simultaneous sessions, candidates, pending handshakes, transfer streams and buffers have configurable conservative limits. A slow consumer causes explicit backpressure, coalescing or rejection. Data plane uses bounded chunks and disk streaming. Timeouts exist for handshake phases, user approval, idle/liveness and IO; exact values are configurable and validated by NFR testing. Retry uses exponential backoff+jitter, finite attempt/time budget and cancellation.

## Android lifecycle

The host communicates foreground/background/suspend/resume signals. Core cannot promise a suspended Android process continues running. Before suspension where callback is available, checkpoint recoverable work; after resume, re-enumerate interfaces, reconcile sessions/transfers and refresh stale status. User-visible work requiring foreground service must follow current Android policy and permission rules.

## Related

[Error recovery](error-handling-and-recovery.md), [Android integration](../platform/android-platform-integration.md).
