# ADR-007: Engine process and lifecycle

**Status:** Proposed. **Date:** 2026-12-01.

## Context and problem

Engine must support independent tests and background work but cannot assume Android remains alive. A daemon/service adds permissions, deployment and IPC burden.

## Options and evaluation

One in-process engine per app is simple and naturally follows host permissions, but process death interrupts work. Separate service improves continuity but complicates security and OS policy. Use in-process now with durable checkpoint/reconcile; add service only when validated requirements justify it.

## Decision and consequences

Recommend one engine instance/runtime per hosted process. Android suspension pauses work; Windows close shuts down unless a separately approved host lifecycle exists. Transfers checkpoint and reconcile after restart.

## Risks and validation

Lifecycle may fail expected user experience; validate Android foreground service rules and transfer restart behavior. Related: deployment, lifecycle specification, ADR-008.
