# Architecture Decision Records

Statuses below distinguish accepted documentation recommendations from deferred choices and implementation/security proof gates. The owner delegated standard technical decision authority for PL-DOC-002. “Accepted engineering recommendation” records that technical choice for planning; it does not mean implementation exists, a security profile has passed review, or repository publication is authorized. Material changes must be recorded with date and synchronized across affected specs.

| ADR | Decision area | Recommendation / status |
|---|---|---|
| [001](ADR-001-language-platform-strategy.md) | Language/platform strategy | Shared Rust engine; Kotlin Android integration; Proposed |
| [002](ADR-002-architectural-style.md) | Architectural style | Layered modular monolith per app process; Proposed |
| [003](ADR-003-monorepo.md) | Repository strategy | Monorepo; Proposed |
| [004](ADR-004-rust-workspace.md) | Rust workspace | Minimal three crates (`core`, `protocol`, `engine`); accepted documentation recommendation |
| [005](ADR-005-windows-application.md) | Windows application | Rust-native host; UI framework selection deferred; Proposed |
| [006](ADR-006-android-bridge.md) | Android app and Rust integration | Kotlin app + UniFFI narrow operation/event facade; accepted recommendation, proof required |
| [007](ADR-007-engine-lifecycle.md) | Engine process/lifecycle | In-process engine per app; no initial daemon; Proposed |
| [008](ADR-008-bridge-boundaries.md) | IPC/FFI boundaries | In-process direct facade; Android FFI, Windows IPC deferred; Proposed |
| [009](ADR-009-async-runtime.md) | Async/concurrency | Tokio runtime composition implemented; platform/lifecycle proof remains |
| [010](ADR-010-wire-serialization.md) | Serialization | Protocol Buffers schema generation implemented; cross-language proof remains |
| [011](ADR-011-wire-framing.md) | Wire framing | Bounded 32-bit length-delimited frames; Proposed |
| [012](ADR-012-transport-abstraction.md) | Transport abstraction | Async ordered byte stream port, discovery separate; Proposed |
| [013](ADR-013-initial-tcp.md) | Initial transport | TCP on existing IP networks; Proposed |
| [014](ADR-014-tls.md) | TLS | TLS 1.3 via rustls/AWS-LC; identity pinning; accepted recommendation |
| [015](ADR-015-device-identity.md) | Device identity | P-256 ECDSA, SPKI-derived DeviceId; accepted recommendation, feasibility proof recorded, production platform proof required |
| [016](ADR-016-cryptographic-profile.md) | Cryptographic identity/transport | TLS 1.3, P-256, OS signing provider; recommended proposal, independent security/platform review gate |
| [017](ADR-017-pairing-ake.md) | Pairing and channel confirmation | QR + exporter-bound transcript + two-sided SAS; recommended proposal, independent security review gate |
| [018](ADR-018-local-discovery.md) | Discovery | Native Win32 DNS-SD and Android NsdManager; accepted recommendation |
| [019](ADR-019-connection-orchestration.md) | Connection orchestration | Central candidate policy with security/non-disruption hard constraints; Proposed |
| [020](ADR-020-session-architecture.md) | Session | Authenticated negotiated session separate from trust; Proposed |
| [021](ADR-021-persistence.md) | Persistence | SQLite for non-secret metadata; accepted recommendation |
| [022](ADR-022-secret-storage.md) | Secret storage | Prefer provider-backed non-exportable signing; no process-unwrapped key blob; feasibility proof recorded, production platform/security proof required |
| [023](ADR-023-feature-modules.md) | Feature architecture | Shared engine feature contracts; third-party execution deferred; Proposed |
| [024](ADR-024-error-handling.md) | Error handling | Typed categories, bounded retry, explicit recovery; Proposed |
| [025](ADR-025-observability.md) | Observability | Structured local diagnostics with strict redaction; Proposed |
| [026](ADR-026-testing-architecture.md) | Testing | Layered unit/contract/interoperability/security/platform tests; Proposed |
| [027](ADR-027-build-release.md) | Build/release | Pinned toolchains, lock, multi-platform CI and signed artifacts; Proposed |
| [028](ADR-028-cloud-boundary.md) | Optional cloud | Adapter boundary only, never core dependency; Proposed |
| [029](ADR-029-future-transports.md) | Future transports | Capability-described adapters; no implied interchangeability; Proposed |
| [030](ADR-030-pl-imp-004-network-dependencies.md) | PL-IMP-004 network dependencies | `mdns-sd` is optional desktop-harness only; Android uses native `NsdManager`; production Windows adapter stays Win32 DNS-SD |

## ADR status policy

ADR-016/017 specify standard components composed in a PeerLink-specific profile; independent security review remains mandatory before trusted pairing/session code. PL-IMP-002 recorded the proposal and open questions in the [connectivity architecture validation report](../audits/connectivity-architecture-validation-report.md); it did not implement cryptography. PL-IMP-003 supplies isolated CNG and Android Keystore feasibility evidence in the [platform cryptography POC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md); it does not accept the profile or implement production identity/trust. ADR-004/009/010 have Phase 1 implementation evidence; their remaining proof gates are recorded in each ADR and the [Phase 1 report](../audits/implementation-phase-1-report.md). ADR-006/015/018/021/022 are planning decisions that require ordinary platform/toolchain proofs before integration implementation. UI framework (ADR-005), supported Android toolchain/device matrix and any third-party extension isolation remain deferred. ADR-023 must not introduce third-party executable modules before a separate isolation decision.
