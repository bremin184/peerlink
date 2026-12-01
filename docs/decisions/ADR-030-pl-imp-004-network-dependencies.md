# ADR-030: PL-IMP-004 networking dependencies and implementation boundary

**Status:** Accepted for the development harness; production platform integrations remain deferred. **Date:** 2026-12-01.

## Context

PL-IMP-004 needs actual local discovery and TCP connectivity evidence. Existing ADR-018 selected native Windows DNS-SD and Android `NsdManager` behind one discovery port. The repository currently has a headless Rust engine and no production Windows/Android app or Rust bridge. The shared Rust workspace forbids unsafe code.

## Decision

- Reuse Tokio and the existing framed Protobuf implementation for a one-probe/one-ack unauthenticated TCP path.
- Use `getrandom` 0.3.4 for 16-byte random protocol message/probe identifiers.
- Use `mdns-sd` 0.22.0 only as an optional, non-Android `dev-harness` dependency. It is documented upstream as a safe-Rust mDNS/DNS-SD library supporting Windows and Linux/macOS, using a dedicated daemon thread. PeerLink applies candidate and metadata limits and treats its results as untrusted.
- Keep Android discovery on native `NsdManager`; the Kotlin source is an adapter proof in the existing Android PoC, not a production bridge.
- Preserve ADR-018's native Win32 DNS-SD decision for the eventual Windows application. Do not treat the desktop harness adapter as production integration.
- Do not add TLS, pairing, identity, trust persistence, authorization or application commands in this phase.

## Trade-offs and validation

The harness can exercise DNS-SD without unsafe bindings and has few direct dependencies, but the library's own packet parser/daemon is an additional attack surface and has not been fuzz-audited by PeerLink. Its internal event behavior is not covered by PeerLink's candidate cap. The current browser selects IPv4 and requires explicit live network validation. Android's system API has OS-specific multicast-lock and local-network permission behavior, and compilation alone does not prove operation.

Check dependency licensing/advisories through normal CI, verify Windows and Ubuntu builds, run two-instance LAN tests, run Android API 29+ device tests, and perform dependency/parser review before production use. See the [PL-IMP-004 report](../audits/PL-IMP-004-implementation-report.md) and [validation matrix](../engineering/PL-IMP-004-validation-matrix.md).
