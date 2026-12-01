# Requirements traceability

Source is PL-PD-001. Requirement IDs map to [functional requirements](functional-requirements.md); NFR IDs to [nonfunctional requirements](non-functional-requirements.md). Acceptance is specified in the linked owner document; this index assigns ownership and test location.

| Product source | Technical requirement | Primary owner | Specification | Validation |
|---|---|---|---|---|
| §§4,10; local/offline operation | FR-001, FR-020 | Engine orchestration + platform network adapters | `connectivity/connection-orchestration.md`, platform docs | LAN without WAN; network config audit |
| §§7.1; discovery/QR | FR-002, FR-003 | Discovery and identity services | `connectivity/device-discovery.md`, `identity-and-pairing.md` | Discovery expiry/spoof tests; QR expiry/replay tests |
| §§7.2,11; trust/revoke | FR-004, FR-006, FR-009 | Identity/trust service + OS key adapter | `connectivity/identity-and-pairing.md`, `security/security-architecture.md` | Mutual proof, untrusted/revoked peer rejection |
| §§7.3,9; sessions/recovery | FR-005, FR-007, FR-008 | Connection orchestrator/session manager | `connectivity/connection-orchestration.md`, `session-management.md` | Role symmetry, interruption/network-change tests |
| §§7.4,7.9; transfers | FR-010–013 | Transfer feature + storage adapter | `connectivity/file-transfer.md`, storage architecture | Large-file bounded-memory, integrity, restart/resume, conflict tests |
| §§7.5; content | FR-014 | Sharing feature | `feature-module-architecture.md`, protocol spec | Cross-platform roundtrip; link not auto-opened |
| §§6.2,7.6; clipboard | FR-015 | Clipboard feature/platform adapter | Platform docs, feature architecture | Disabled/privacy/loop/platform denial tests |
| §§7.8,8; device status | FR-005, FR-016 | Status projection + applications | `component-architecture.md` | Unknown/stale/offline distinction |
| §§6,7.10–7.13; optional features | FR-017–019 | Feature host + platform adapters | `platform/feature-module-architecture.md` | Permission denial, incompatibility, isolation review |
| §§12–13; persistence/lifecycle/retention | FR-011, FR-012, FR-021, FR-023 | Storage and engine lifecycle | `data-and-storage-architecture.md`, `concurrency-and-lifecycle.md`, `governance/data-lifecycle-and-privacy.md` | Restart, process death, cleanup, deletion, export redaction |
| §§11,13; security/diagnostics | FR-022–023; NFR-01–03,13 | Security owner + diagnostics | `security/`, `engineering/observability-and-diagnostics.md`, `governance/data-lifecycle-and-privacy.md` | Threat tests, redaction scan, review, retention verification |
| §§14,17; staged outcomes | FR-001–016 | Product/architecture owners | `engineering/implementation-roadmap.md` | Milestone exit criteria and Windows↔Android E2E |
| §§5–6; modularity/extensions | FR-019; NFR-11 | Engine feature host | `platform/feature-module-architecture.md`, ADRs | Dependency rules and package review |

## Coverage notes

All product capability groups in §§4–17 have an FR owner. PL-DOC-002 confirms platform floors, first-release Windows↔Android priority, feature scope, retention and pairing UX; these are recorded in PL-PD-001 §21 and requirements above. Optional advanced items are explicitly deferred, not omitted. Provisional latency/throughput targets are in NFR-15/16 and await benchmarks. Architecture governance requires adding a row for each new product-level requirement and test before implementation.
