# ADR-012: Transport abstraction

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Product plans TCP first and possible QUIC/BLE/Wi-Fi Direct/USB. An abstraction that hides meaningful reliability/security differences could create false portability; direct TCP calls in features block extension.

## Decision

Recommend a narrow async bidirectional stream port with explicit transport capabilities, deadlines, cancellation and network-impact classification. Discovery remains a separate port. Features use session services and never transport APIs.

## Consequences and validation

Initial implementation remains TCP-specific; extensions must meet declared contract and expose constraints. Contract-test short IO, cancellation and resource limits. Related: transport architecture, ADR-013/029.
