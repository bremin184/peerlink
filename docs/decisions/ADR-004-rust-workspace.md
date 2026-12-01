# ADR-004: Rust workspace organization

**Status:** Accepted and implemented in PL-IMP-001. **Date:** 2026-12-01.

## Context and problem

Engine boundaries must remain enforceable without creating arbitrary tiny crates. Testing and platform restrictions differ across domains, protocol, storage and host adapters.

## Options and evaluation

A single crate is simple initially but makes dependency violations hard to detect. One crate per conceptual owner adds API boundaries and independent tests, but too many crates slow iteration. A minimal three-crate workspace with core, protocol and engine composition balances these. Adapter and feature boundaries begin as modules.

## Decision and consequences

Adopt the proposed crate set in `rust-workspace-and-crate-design.md`: `peerlink-core`, `peerlink-protocol`, `peerlink-engine`. Domain has no IO/runtime; concrete infrastructure implements ports; features cannot depend on concrete transports. Crate count may change with documented merge/split rationale.

## Risks and validation

Premature splitting can overdesign; validate each crate boundary by ownership, platform/build need or contract tests. Related: ADR-002, engine specification.
