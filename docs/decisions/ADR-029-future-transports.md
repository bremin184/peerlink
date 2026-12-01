# ADR-029: Future transport extensibility

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Potential QUIC, BLE, Wi-Fi Direct and USB differ in reachability, throughput, duplex support, battery and network impact. A generic interchangeable interface could conceal those differences; feature-specific networking prevents consistent policy.

## Decision

Recommend transport capability descriptors and a central orchestrator, while each transport declares constraints and security properties. No transport is implemented or considered equivalent by this ADR. BLE may be discovery/bootstrap only; Wi-Fi Direct/USB setup requires explicit approval if disruptive.

## Consequences and validation

Extensible boundary without false promise; new transports need adapter contract, threat review, platform tests and no-disruption evidence. Related: transport architecture, ADR-012/013/019.
