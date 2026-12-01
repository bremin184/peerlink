# ADR-019: Connection orchestration

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Multiple endpoints/transports may exist; features must not create independent connection logic. Static priority is simple but ignores changing reachability and user constraints; central policy enables diagnostics and symmetry.

## Decision

Recommend one engine orchestrator that evaluates security and existing-network/no-disruption as hard constraints, then compatibility/reachability/operation need and measured cost. Roles are per attempt; simultaneous dial converges deterministically. No silent network setup.

## Consequences and validation

Central behavior is consistent but requires finite attempt budgets and policy tests. Test simultaneous attempts, stale candidates, fallback, network change and refusal. Related: orchestration spec, ADR-012/020.
