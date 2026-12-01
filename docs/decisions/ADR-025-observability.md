# ADR-025: Observability and diagnostics

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Local-first product needs troubleshooting but handles highly private content. Remote telemetry would add cloud/privacy dependencies; unstructured logs cannot correlate failures; structured local traces improve diagnosis.

## Decision

Recommend structured, correlated local diagnostics with bounded retention, redaction by construction and user-triggered export. No telemetry upload assumed. Never collect content, keys, pairing proofs or clipboard text.

## Consequences and validation

Useful troubleshooting without mandatory server; device IDs/endpoints still require minimization. Validate export consent, redaction and storage limits. Related: observability spec, ADR-028.
