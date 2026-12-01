# ADR-001: Language and platform strategy

**Status:** Proposed — approval required. **Date:** 2026-12-01.

## Context and problem

Windows and Android need shared security/network semantics while integrating deeply with distinct operating systems. PL-PD-001 explicitly directs Rust for shared engine, Kotlin where Android APIs/lifecycle need it, and preferably Rust Windows logic.

## Options and evaluation

1. Rust engine + native Kotlin/Windows host: preserves shared core and OS integrations; requires FFI expertise.
2. Separate full implementations: simpler native UI but risks divergent trust/protocol behavior and duplicated networking.
3. One cross-platform UI/runtime stack: reduces UI duplication but may weaken native lifecycle/permission integration and add runtime weight.

Criteria: security consistency, platform access, offline operation, testability, maintainability and dependency cost. Option 1 best satisfies explicit constraints; FFI and UI framework remain costs.

## Decision and consequences

Recommend shared Rust engine with Kotlin Android application integration and Rust-compatible Windows app. Engine remains UI-independent. Do not treat the Windows UI technology or bridge generator as decided. Shared core reduces drift but requires stable API and lifecycle contracts.

## Risks and validation

Validate target support, Android ABI/lifecycle, Windows UI choices, build/release pipeline and FFI reliability with prototypes. Related: product §§15,18; [engine](../engine/rust-engine-architecture.md); ADR-005–008.
