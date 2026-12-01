# Implementation roadmap

Order is provisional implementation guidance aligned to PL-PD-001 §§14 and 17. Each stage exits with evidence; no stage implies the architecture is already approved.

| Milestone | Objective/scope and components | Tests and acceptance / exit | Dependencies and risks |
|---|---|---|---|
| M0: approve baseline | Resolve approval items, threat review scope, platform floors, targets, pairing profile; finalize ADR status | Signed-off decisions; no critical contradictory/open blocker for foundation | Product/security review; cryptographic ceremony is critical |
| M1: workspace skeleton | Create workspace/contracts/tests only after approval; domain, platform ports, facade, CI | Headless engine starts/stops; dependency rules enforced; no app feature | Toolchain/platform choices |
| M2: identity and trust | OS key adapters, trust repo, pairing state machine and QR bootstrap | MITM/replay/expiry tests; explicit dual confirmation; revoke blocks reconnect | Key provider and approved AKE profile |
| M3: local connection vertical slice | Protocol schema/framing, mDNS/TCP/TLS, orchestrator and session | Windows↔Windows secure session without WAN; fuzz/limits/simultaneous dial | Firewall/mDNS issues; not product completion |
| PL-IMP-004: unauthenticated network foundation | Local DNS-SD candidate discovery and bounded TCP probe in the Rust harness; Android NsdManager proof | Unit/loopback tests, live Windows mDNS and TCP, Android-to-Windows runtime, validation matrix and remote CI | Partial until platform adapters/Android bridge and actual network tests are verified; PL-SEC-001 remains open |
| M4: Windows↔Android foundation | Android bridge/lifecycle, platform adapters, interop | Pair, authenticate, show state and reconnect on LAN; suspension recovery | Android API/bridge proof |
| M5: file transfer | Streaming, destination grants, history, integrity, resume | Bidirectional large-file, bounded memory, corruption/cancel/restart tests | SAF semantics, destination UX |
| M6: practical bundled features | Text/link sharing, controlled clipboard, device/transfer status | Permission and loop tests; links user-opened; privacy review | Platform restrictions/default decision |
| M7: reliability hardening | Network changes, fault injection, diagnostics, performance, compatibility | NFR targets approved and met on matrix; security review actions closed | Hardware/device variability |
| M8: later features | Remote browse, notifications, media, optional modules; one at a time | Feature contract, permission/platform checks, isolated failure | Scope and OS APIs |
| M9: external packages/cloud/transports | Separate approved architecture for sandbox/signing/catalogue/relay/QUIC/BLE/etc | Threat review and local-offline regression remain green | Major security and operational cost |

## Exit discipline

Milestones do not make all features prerequisites for each other. M3 is a diagnostic Windows-to-Windows slice; M4/M5 Windows-to-Android is required before claiming initial cross-platform product success. A failure to meet security or platform requirements pauses release claims and returns to ADR/spec review.

## Related

[Product interpretation](../foundation/product-technical-interpretation.md), [validation](architecture-validation-report.md).
