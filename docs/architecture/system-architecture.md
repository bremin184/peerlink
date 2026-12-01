# System architecture

## Purpose and style

PeerLink is a local-first, layered peer-to-peer system. Each installation is symmetric: it may initiate or accept a particular operation. A modular monolith per application process is proposed initially; engine internals have explicit ports and adapters. No mandatory server, feature-owned network stack or permanent client/server role exists.

```mermaid
flowchart TB
 UI[Windows UI / Android UI] --> APP[Application bridge and presentation services]
 APP --> API[Engine facade: commands, replies, events]
 API --> SVC[Application services: pairing, devices, transfers, features]
 SVC --> DOM[Domain: identity, trust, sessions, transfer policy]
 SVC --> CONN[Connectivity: discovery, orchestration, session, protocol]
 CONN --> TRANS[Transport ports: TCP initially]
 SVC --> STORE[Persistence ports]
 SVC --> SEC[Crypto and key-store ports]
 SVC --> FEAT[Bundled feature modules]
 TRANS --> OS[Platform adapters: sockets, lifecycle, keys, files]
 STORE --> DB[(SQLite metadata)]
 SEC --> KEY[OS-protected keys]
 CONN <-->|control plane + streaming data plane| PEER[Remote PeerLink engine]
 CLOUD[Future optional cloud adapter] -. optional .-> SVC
```

## Planes, ownership and dependency direction

Control plane manages identity, handshake, authorization, capability negotiation, requests, errors and transfer metadata. Data plane streams bounded content after authorization and integrity setup. The engine facade translates application commands into services and emits typed events; UI is not a domain dependency. Domain policy depends on abstractions, never OS, UI, database or transport implementations. Infrastructure implements ports. Feature modules call shared authorization/session/transfer services; they cannot bypass them.

The engine owns the lifecycle of sessions/tasks it creates. Platform adapters own OS handles and expose cancellation-safe operations. SQLite owns ordinary metadata only; private keys never enter its tables. Cloud integration is an optional adapter and cannot be a prerequisite in core services.

## Failure boundaries

Feature operation errors are scoped to that feature/session. A malformed or abusive peer is rejected at protocol boundaries. Adapter/database failure is surfaced as typed operational failure. Engine supervision prevents a noncritical task/optional feature panic from silently taking down unrelated tasks where process safety permits; Rust panics are defects, not retryable network errors. A process crash is handled by durable-state reconciliation on restart.

## Related

[Components](component-architecture.md), [data flows](data-flow-architecture.md), [governance](architecture-governance.md).
