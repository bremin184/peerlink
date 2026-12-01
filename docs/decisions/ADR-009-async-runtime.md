# ADR-009: Async runtime and concurrency

**Status:** Accepted for the Phase 1 Rust foundation; runtime composition implemented. Cross-platform lifecycle proof remains open. **Date:** 2026-12-01.

## Context and options

Discovery, TCP, sessions and transfers require asynchronous IO. Tokio has a broad ecosystem and supports multi-platform async networking, but is a substantial runtime dependency. Alternatives include async-std, smol or host-owned runtimes; these reduce/alter ecosystem fit and increase integration uncertainty.

## Decision

Use Tokio owned once by the engine composition root, structured task ownership, bounded channels, cancellation, and no lock held across await. Runtime must not be created per command. Async runtime remains internal; public bridge exposes operation IDs/events rather than Tokio types. Phase 1 pins Tokio 1.53.3 through `Cargo.lock`; this is an implementation dependency choice, not an independent product requirement.

## Consequences, risks and validation

Broad ecosystem and test utilities; runtime policy can affect battery and scheduling. Phase 1 implements one runtime on a dedicated thread with bounded command/subscriber queues and shutdown. Android targets, platform lifecycle integration, task supervision under failure, and battery/resource behavior remain unproven. Related: lifecycle spec, ADR-007, `engine/` workspace crates.
