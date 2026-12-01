# Rust engine architecture

## Purpose and boundary

The engine is a UI-independent Rust library that owns shared policy and operation lifecycle. It must initialize under a host, expose commands/events, and run integration tests headlessly. It does not own view rendering, native permission prompts, OS lifecycle policy, or a mandatory daemon.

## Layers and dependency direction

1. **Domain:** identity references, trust policy, state machines, invariants and typed errors; synchronous and OS-neutral.
2. **Application services:** use cases (pair, revoke, connect, transfer, feature operation), authorization decisions, persistence transactions and orchestration.
3. **Protocol/connectivity:** independent wire messages, framing, negotiation, session, candidate evaluation and transport contracts.
4. **Infrastructure:** SQLite repositories, TCP/rustls, mDNS, protocol codec, diagnostics.
5. **Platform ports/adapters:** key protection, filesystem grants, lifecycle, network enumeration, UI bridge. Concrete OS adapters are host supplied.

Dependencies point inward: application services use domain and port traits; infrastructure implements ports. Protocol schema types do not become domain types. A feature consumes application service interfaces and cannot call raw sockets or key stores.

## Facade and initialization

Host builds a validated `EngineConfig` containing paths, platform adapters, limits and diagnostic policy. `Engine::start(config)` validates config, opens/migrates metadata, obtains or creates identity through key port, starts supervised runtime tasks and returns a handle only after required services are ready. Optional discovery failure is reported as a degraded capability, not necessarily startup failure. Identity/key-store failure prevents secure operations and is fatal to engine start. Shutdown stops admission, signals cancellation, drains boundedly, checkpoints metadata, closes sockets/storage and emits final status. Force termination is reconciled at next startup.

The engine exposes an async command facade and typed event stream. Long-running work returns an operation ID quickly; progress/result events are correlated. API callers never hold engine locks or OS handles.

## Ownership and failures

Services own tasks they spawn and cancellation tokens for child work. Repository owns database connection pool and migrations. Session owns transport stream and child request tasks. Transfer owns transfer ID, partial destination lease and checkpoints. Platform adapter owns native handles. Failures are typed and scoped; a feature failure must not poison unrelated features. See [interface spec](engine-interface-specification.md), [lifecycle](concurrency-and-lifecycle.md).

## Initial feature scope

Initial engine services: identity/trust, QR bootstrap, local discovery, connection orchestration, secure session, diagnostics, file transfer foundation. Text/link and clipboard services follow. Remote browsing, notification sync, media, remote interaction and extension catalogue remain later modules behind shared contracts.

## Related

[Workspace](rust-workspace-and-crate-design.md), [error handling](error-handling-and-recovery.md), [architecture](../architecture/system-architecture.md).
