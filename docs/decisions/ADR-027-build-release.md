# ADR-027: Build and release strategy

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Rust, Kotlin/Android and Windows packaging require reproducible toolchains and signed distribution. Floating toolchains and manual builds weaken reproducibility; pinned versions create update maintenance.

## Decision

Recommend pinned stable Rust/Android/Windows toolchains, committed lockfile, schema compiler pin, multi-target CI, dependency/license checks, signed artifacts, checksums and provenance. Exact CI provider and target matrix remain open.

## Consequences and validation

Reproducible builds and auditable releases; toolchain update cadence required. Validate clean build, signing isolation and upgrade migrations. Related: build/CI strategy, ADR-003/010.
