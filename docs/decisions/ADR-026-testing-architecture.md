# ADR-026: Testing architecture

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Critical behavior crosses Rust crates, wire protocol and two operating systems. Unit-only testing misses interop; manual-only testing is slow and non-repeatable.

## Decision

Recommend layered unit, crate integration, contract, golden protocol, security/fuzz, fault injection and real Windows↔Android E2E tests. Engine must run headlessly with fake ports. Real device tests gate release for lifecycle, mDNS, key storage and transfer.

## Consequences and validation

Higher CI/device lab cost but catches platform divergence. Establish baselines and test matrix. Related: quality strategy, ADR-027.
