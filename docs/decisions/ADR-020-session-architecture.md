# ADR-020: Session architecture

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Trust persists while sessions are transient. A raw connection cannot establish feature access; each operation needs negotiated compatibility and authorization. Per-feature connections duplicate state and power cost.

## Decision

Recommend authenticated session per trusted peer connection, with version/capability negotiation and per-feature grants. Initially converge to one active session per peer. Reconnection creates new authenticated session and reconciles durable work; trust remains independent.

## Consequences and validation

Shared multiplexed path simplifies features; session replacement and concurrency policy require tests. Validate revocation during session, stale capability and peer restart. Related: session spec, ADR-019/023.
