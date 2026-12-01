# ADR-013: Initial transport is TCP

**Status:** Proposed. **Date:** 2026-12-01.

## Context and options

Ordinary local connectivity should work without user network reconfiguration. TCP is widely supported and streams large files; QUIC adds multiplexing but ecosystem/integration evaluation; BLE has low throughput; Wi-Fi Direct/USB add setup/platform disruption.

## Decision

Recommend TCP over existing eligible IP interfaces as initial data transport. It is not a guarantee across isolated LANs, NAT or firewall denial. Future transports must be separately approved and cannot silently change routes or disconnect Wi-Fi.

## Consequences and validation

Easy broad-platform streaming and TLS integration; requires listener/firewall UX and reachability fallback. Test IPv4/IPv6, interface changes, client isolation and firewall behavior. Related: connection orchestration, ADR-012/018.
