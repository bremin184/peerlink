# ADR-005: Windows application architecture

**Status:** Proposed; UI framework deferred. **Date:** 2026-12-01.

## Context and problem

Product prefers Rust Windows application logic, yet UI framework, accessibility, packaging and developer capability are unspecified.

## Options and evaluation

Rust-native UI frameworks reduce language boundary but vary in maturity/accessibility. WebView/desktop wrappers can accelerate UI but introduce another runtime and bridge. C#/WinUI provides strong native Windows integration but departs from preferred language and increases interop. Choose by accessibility, maintenance, UX, packaging, FFI and security surface.

## Decision and consequences

Keep engine and app logic Rust-compatible; defer specific UI framework until comparative prototype. Require engine independent of presentation and bridge contract stable. No framework selection is implied by this ADR.

## Risks and validation

Framework support changes over time; current evaluation required before implementation. Validate keyboard/screen-reader behavior, signing/update, firewall prompts and startup. Related: Windows integration, ADR-001, ADR-008.
