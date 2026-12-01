# ADR-003: Monorepo versus multiple repositories

**Status:** Proposed — approval required. **Date:** 2026-12-01.

## Context and problem

Windows, Android, Rust crates, shared protocol schemas and acceptance tests change together. Initial engineering group and release governance are not yet specified.

## Options and evaluation

Separate repositories enable independent access/release but complicate synchronized schema changes, local builds and reproducible cross-platform tests. A monorepo supports atomic changes, shared CI/docs and easier AI-assisted context, at cost of repository size and access coupling. Criteria are coordinated contract changes, build practicality and ownership.

## Decision and consequences

Recommend a monorepo with clear directory and CODEOWNERS boundaries. Shared protocol source is versioned once and consumed by both clients. Optional external feature SDKs may later be separate repositories without moving core contracts.

## Risks and validation

Build times and access needs may grow; evaluate CI caching and ownership at scale. Related: [workspace proposal](../engine/rust-workspace-and-crate-design.md), ADR-004, ADR-027.
