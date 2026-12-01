# ADR-008: IPC and FFI boundaries

**Status:** Proposed. **Date:** 2026-12-01.

## Context and problem

Apps need stable commands/events; UI and engine may share a process initially. Cross-process isolation may later be valuable, particularly for plugins.

## Options and evaluation

Direct in-process API minimizes attack surface/latency but process crashes are coupled. Windows named pipes add authentication/ACL/versioning overhead. Android FFI is required to reach Kotlin and must carefully map callbacks. A single cross-platform RPC contract would still need platform adapters.

## Decision and consequences

Recommend semantic EngineCommand/EngineEvent contract; Windows direct facade initially, Android generated FFI. Do not create standalone Windows IPC daemon. If future process separation occurs, use authenticated local IPC with bounded messages and explicit ACLs.

## Risks and validation

FFI callback lifetime and bridge queues need tests. Validate bridge contract, shutdown and cancellation races. Related: application interface contracts, ADR-005–007.
