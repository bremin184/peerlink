# ADR-028: Optional cloud boundaries

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Future relay, remote discovery or configuration sync may add value, but cloud cannot be required for local core. Embedding service assumptions into core would compromise offline operation.

## Decision

Recommend optional cloud adapter outside domain/mandatory session dependencies. Local trust, identity, pairing and LAN transfers remain functional with service absent. Any relay must preserve end-to-end peer identity and disclose metadata exposure; account and privacy model require separate product/security approval.

## Consequences and validation

Future remote extension remains possible; remote-network reachability is not promised initially. Test core with cloud endpoints unavailable. Related: system architecture, product §§10, ADR-025.
