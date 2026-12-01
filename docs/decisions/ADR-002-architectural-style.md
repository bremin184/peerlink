# ADR-002: Overall architectural style

**Status:** Proposed — approval required. **Date:** 2026-12-01.

## Context and problem

The product has strong cross-cutting shared services and two platform hosts, but is greenfield and should remain independently testable and incrementally buildable.

## Options and evaluation

Distributed microservices add deployment/network dependencies and contradict local-first simplicity. A single undifferentiated application encourages feature coupling. A layered modular monolith per device process provides local composition, module boundaries and test seams without service operations overhead.

## Decision and consequences

Recommend layered modular monolith in each app process, with domain/application/infrastructure/platform boundaries and explicit ports. Features and protocol remain modules/crates, not independent network services. Future process isolation is introduced only for a justified security/lifecycle boundary.

## Risks and validation

Module boundaries can decay without dependency checks; a process crash affects engine services. Validate layering in crate graph and headless tests. Related: [system architecture](../architecture/system-architecture.md), ADR-004, ADR-007.
