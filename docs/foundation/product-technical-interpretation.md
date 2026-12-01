# Product technical interpretation

**Source:** [PeerLink Product Definition](../PEERLINK_PRODUCT_DEFINITION.md), PL-PD-001 v1.0 (Proposed product baseline). **Status:** architecture proposal.

## Purpose and scope

This document translates product intent into engineering boundaries. PL-PD-001 remains authoritative for product behavior; this document may clarify implementation but cannot silently change that behavior.

## Objectives and scenarios

PeerLink is a local-first, offline-capable, bidirectional system for Windows and Android. Its essential user outcomes are discovering peers, deliberately establishing trust, authenticated reconnection, visibility into device state, and exchanging files and content. Bundled capabilities include clipboard and notification integrations, subject to platform rules and user settings. Optional capabilities include remote file access, media control, screen sharing, remote interaction, automation and later extensions.

Representative scenarios: pair over a local network or QR-assisted bootstrap; inspect a discovered peer without trusting it; approve and persist trust; reconnect after sleep/network change without pairing again; transfer a large file with progress/cancel/recovery; revoke a device; disable a privacy-sensitive feature; run core engine tests without a GUI or internet.

## System responsibilities and boundaries

The shared Rust engine owns identity policy, trust metadata access, discovery coordination, connection/session policy, protocol handling, authorization enforcement, transfer orchestration, persistence contracts and diagnostics. OS adapters supply protected key operations, network and filesystem capabilities, lifecycle signals and user-consent-mediated actions. Windows and Android applications render state and request operations; they do not create alternate security or networking stacks. Features use versioned engine contracts and declared permissions. Discovery gives no authority. Trust is durable and independent of reachability, connections and sessions. Cloud is outside the initial dependency graph.

## Constraints and assumptions

Explicit constraints are in PL-PD-001 §§4, 10–16: Rust shared engine, Kotlin Android integration, preferably Rust Windows app, local operation without account/server, platform-aware behavior, no silent network reconfiguration, no custom cryptography, no implicit feature permission. Provisional assumptions: TCP/TLS on existing IP networks is the first data path; one engine instance per app process; no arbitrary third-party native code execution in the initial release. These assumptions are subject to ADR review.

## Initial delivery and deferrals

Foundation: independently testable engine, identity/trust, QR-assisted pairing, discovery, authenticated bidirectional sessions, diagnostics. First user vertical slice: Windows↔Windows secure local connection and file transfer, then Windows↔Android, text/links, controlled clipboard, recovery/history. The product definition prioritizes a Windows-to-Android first experience; Windows-to-Windows is an engineering validation slice and must not replace cross-platform acceptance. Installable third-party features, public catalogue, cloud/relay, advanced transports and remote-control features are later stages.

## Clarifications and traceability

Requirements are indexed in [functional requirements](functional-requirements.md) and [traceability](requirements-traceability.md). Product-specific open questions are whether clipboard sync is enabled by default, which Android API floor and Windows versions are supported, destination defaults, file-size targets, the exact pairing user-verification ceremony, and whether third-party executable extensions are in scope for a release. See [constraints and assumptions](constraints-and-assumptions.md).

## Related documents

All technical decisions are proposals until approved. See [ADR index](../decisions/README.md), [architecture validation](../engineering/architecture-validation-report.md).
