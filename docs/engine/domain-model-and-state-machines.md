# Domain model and state machines

**Implementation status (PL-IMP-001):** The initial identity/candidate/connection/pairing state types are implemented in `engine/crates/peerlink-core`. They intentionally stop at unauthenticated transport and authentication-in-progress/rejection; there is no successful authenticated-session or trust transition in code. The broader model below remains the target contract, not a claim that persistence, grants, transfers or recovery are implemented. See [Phase 1 report](../audits/implementation-phase-1-report.md).

## Core entities and distinctions

| Entity | Meaning and invariant |
|---|---|
| `DeviceId` | Stable identifier derived from verified public identity; not secret and not endpoint. |
| `DeviceIdentity` | Local key reference plus public identity; private key remains inside OS-backed key provider. Peer identity is verified per handshake. |
| `TrustedDevice` | Persisted verified identity, label, trust timestamp, grants and revocation status. Trust does not imply online or permission for every feature. |
| `DiscoveryResult` | Expiring unauthenticated endpoint claim, source and observed time. Never a `TrustedDevice`. |
| `Endpoint` | Transport locator, address/port/interface and expiry. May be stale or spoofed. |
| `ConnectionCandidate` | Endpoint plus transport capabilities, network-impact class and ranking evidence. No authority. |
| `Connection` | Live byte channel with initiator/listener role for this attempt. May be unauthenticated. |
| `Session` | Authenticated connection, protocol version, peer DeviceId, negotiated capabilities, grants and lifecycle. |
| `Transport` | Byte-stream implementation and capabilities, independent of discovery. |
| `FeatureCapability` | Versioned feature identifier and operations offered; advertisement is not authorization. |
| `FeatureGrant` | Local policy record for a trusted peer, exact feature/operation scope, user-consent reference, optional constraints/expiry and revocation version. Never “all features” by consequence of trust. |
| `OperationId` / `IdempotencyKey` | Opaque random identifiers; operation IDs identify local work, idempotency keys prevent duplicate side effects in a bounded retention scope. |
| `PairingAttempt` | Short-lived state, nonce/expiry, peer proof and user decision; never contains long-term private key. |
| `Transfer` | Durable logical intent, source/destination metadata, content identity, state and policy. |
| `TransferTask` | Runtime worker for one transfer; owns cancellation and bounded stream resources. |

Identity answers “which key/device”; trust answers “which peer may authenticate here”; reachability answers “could an endpoint be contacted recently”; connection answers “is a channel open”; session answers “is peer authenticated and what is allowed now.” These are separate facts.

## State machines

```mermaid
stateDiagram-v2
 [*] --> Discovered
 Discovered --> Pairing: user initiates
 Pairing --> Trusted: proof valid + user approves
 Pairing --> Discovered: cancel/expire/failure
 Trusted --> Revoked: user revokes
 Trusted --> Offline: no fresh reachability
 Offline --> Trusted: peer observed
```

```mermaid
stateDiagram-v2
 [*] --> Candidate
 Candidate --> Connecting: policy selects
 Connecting --> Connected: transport established
 Connecting --> Failed: timeout/refusal/cancel
 Connected --> Authenticating: protocol handshake
 Authenticating --> Active: trusted identity + version valid
 Authenticating --> Rejected: auth/downgrade failure
 Active --> Recovering: transient loss
 Recovering --> Connecting: bounded retry
 Active --> Closing: disconnect/revoke
 Active --> Failed: fatal protocol/security error
 Closing --> Closed
 Failed --> Closed
 Rejected --> Closed
```

```mermaid
stateDiagram-v2
 [*] --> Queued
 Queued --> AwaitingApproval: remote receive required
 AwaitingApproval --> Transferring: authorized
 AwaitingApproval --> Cancelled: decline/cancel
 Transferring --> Paused: transient interruption
 Paused --> Transferring: reconciliation proves safe resume
 Transferring --> Verifying: all bytes acknowledged
 Verifying --> Completed: size + digest match, atomic finalize
 Verifying --> Failed: mismatch/storage failure
 Transferring --> Cancelled: cancel
 Paused --> Failed: retry limit/state expired
```

## Invalid transitions

Discovery cannot transition directly to trusted, connected or active. Pairing failure/cancel cannot persist trust. A connection cannot become an active session before authentication and version checks. A revoked identity cannot re-enter active state without a new explicit pairing ceremony. A transfer cannot complete before local digest/size verification and finalization. A feature capability cannot grant itself permission. Invalid commands return typed state errors and leave durable state unchanged.

## Feature grant lifecycle

```mermaid
stateDiagram-v2
 [*] --> Requested: feature requests scoped grant
 Requested --> Active: engine validates user consent + policy
 Requested --> Rejected: denied/unsupported scope
 Active --> Revoked: user or policy revokes
 Active --> Expired: expiry reached
 Revoked --> [*]
 Expired --> [*]
```

Each endpoint stores and enforces its own local grant for operations the peer may request. Sending a local operation also requires the local user's feature policy. Grant changes affect new and queued requests immediately; active operations requiring continuous consent are cancelled. Capability negotiation never creates or expands a grant. Scope and consent UX remain provisional; see [engine interface](engine-interface-specification.md).

## Related

[Pairing](../connectivity/identity-and-pairing.md), [sessions](../connectivity/session-management.md), [transfer](../connectivity/file-transfer.md).
