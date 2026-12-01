# Component architecture

| Component | Responsibility / non-responsibility | Inputs → outputs; dependencies/consumers | Data/lifecycle/failure/test boundary |
|---|---|---|---|
| App UI | Present state, request user decisions; no protocol/crypto policy | User actions ↔ app bridge; consumes engine events | Owns view state; platform lifecycle; UI tests |
| Application bridge | Stable command/event contract and platform mapping; no business authority | Commands ↔ typed replies/events; engine facade; consumed by UI | Correlation/subscription lifecycle; bridge contract tests |
| Engine facade | Initialize/shutdown and expose bounded API; no UI toolkit | Commands to services; events to bridge | Owns runtime/service lifecycle; API tests without UI |
| Identity & trust | Identity metadata, pairing policy, trust/revoke; no transport implementation | Verified handshake inputs ↔ trust decisions; OS key port | Owns identity/trust records; domain and security tests |
| Discovery | Observe candidate endpoints and expiry; does not authenticate | Interface changes ↔ discovery events; mDNS adapter | Ephemeral records; spoof/expiry/network tests |
| Orchestrator | Evaluate candidates, establish/replace connections; no silent network mutation | Candidate + policy ↔ connection; transport/session services | Owns attempts; timeout/fault tests |
| Protocol/session | Frame/parse, version negotiation, authenticate, authorize, multiplex | Bounded wire messages ↔ session events; transport, identity, auth | Owns connection/session state; fuzz/interoperability tests |
| Transfer service | Authorization, durable transfer state, streaming/integrity | User request + stream ↔ progress/result; session, storage, filesystem | Owns task state; interruption/disk-failure tests |
| Feature host/modules | Bundle capabilities and check grants; no independent transport | Commands/events ↔ feature results; shared engine services | Per-feature lifecycle/permissions; module contract tests |
| Persistence | Migrations and transactional metadata; no secrets | Repository operations ↔ records; SQLite | Engine-owned DB lifecycle; migration/corruption tests |
| Platform adapters | OS key, network, lifecycle, filesystem, notifications/clipboard | Typed port calls ↔ OS results | Own OS resources; platform contract tests |
| Diagnostics | Structured events/traces with redaction; no content collection | Typed operational context → safe records | Bounded retention; redaction and failure tests |

## Dependency matrix

`A` may depend on `B`; `—` means no direct dependency. Dependency on the interface/port is allowed where indicated.

| A \ B | Domain | Services | Protocol | Adapter ports | OS impl | UI |
|---|---:|---:|---:|---:|---:|---:|
| Domain | — | — | — | — | — | — |
| Services | yes | — | interface | interface | — | — |
| Protocol | domain values only | — | — | transport port | — | — |
| Adapter ports | domain values | — | — | — | — | — |
| OS implementation | — | — | — | implements | — | — |
| UI/bridge | — | facade contract | — | — | OS UI APIs only | — |

## Related

[Rust crate design](../engine/rust-workspace-and-crate-design.md) is authoritative for crate boundaries; this page describes logical ownership.
