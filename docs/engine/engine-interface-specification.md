# Engine interface specification

**Implementation status (PL-IMP-008):** The concrete synchronous Rust host facade implements startup, snapshot, bounded event subscription, unsubscribe and shutdown. Startup requires host-selected app-private transfer database and receive-staging paths, opens and recovers the transfer manager before readiness, and reports transfer-store availability separately from general persistence and security capabilities. Transfer commands, history-query facade methods, identity/trust persistence, pairing, production connect, authenticated transport, FFI and product commands are not implemented. The pseudocode and inventories below describe planned contracts and must not be read as available APIs. See [PL-IMP-008 report](../implementation/PL-IMP-008-engine-transfer-lifecycle-integration.md) and [Phase 1 report](../audits/implementation-phase-1-report.md) for historical baseline.

Internal service signatures below are conceptual Rust pseudocode, not source implementation. They do not define the FFI ABI. Authoritative wire types belong to the protocol schema; engine/domain types remain distinct.

## Platform-facing facade contract

The external API is a narrow command/operation/event facade that can be mapped to both Windows and Kotlin without exposing Rust futures, Tokio, trait objects or OS UI types:

```text
EngineFactory.create(config) -> Result<EngineHandle, StartError>
EngineHandle.start() -> Result<EngineSnapshot, StartError>
EngineHandle.execute(command) -> Result<CommandReply, EngineError>
EngineHandle.subscribe(after_sequence, filter, callback) -> SubscriptionId
EngineHandle.cancel(operation_id) -> Result<CancellationStatus, EngineError>
EngineHandle.unsubscribe(subscription_id)
EngineHandle.shutdown(deadline) -> Result<ShutdownStatus, ShutdownError>
```

Calls submit bounded owned values and return promptly. Long work returns operation IDs and reports progress/terminal events. Callbacks are delivered on a documented host dispatch queue with bounded backpressure; events after unsubscribe/shutdown are forbidden. Event lag requires re-querying a snapshot. Kotlin UI/lifecycle/permissions remain outside Rust. Exact UniFFI mapping, callback thread and error enums require the bridge proof before platform implementation.

## Host facade

```rust
// Internal Rust service model only; not exported directly through FFI.
trait EngineFactory: Send + Sync {
  async fn start(&self, config: EngineConfig) -> Result<EngineHandle, StartError>;
}
trait EngineHandle: Send + Sync {
  async fn execute(&self, command: EngineCommand) -> Result<CommandReply, EngineError>;
  fn subscribe(&self, after_sequence: Option<u64>, filter: EventFilter) -> SubscriptionStart;
  async fn shutdown(&self, deadline: Instant) -> Result<(), ShutdownError>;
}
```

The host facade is semantic pseudocode, not a frozen ABI. Rust stable async trait methods are not generally usable through trait objects. For internal dynamically dispatched ports, use a standard-library boxed-future alias; otherwise use static generic dispatch. Do not add an async-trait macro dependency solely to imitate pseudocode. The exported host facade may use generated UniFFI/JNI bindings and must not expose Rust futures, Tokio types, or trait objects across FFI.

```rust
type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
trait ExamplePort: Send + Sync {
  fn operation<'a>(&'a self, request: Request) -> BoxFuture<'a, Result<Reply, PortError>>;
}
```

`EngineCommand` is a versioned, typed enum as elaborated below. Sensitive commands carry an explicit user decision/grant reference, not a boolean invented by feature code. Long-running commands return operation IDs; events carry progress and terminal results. Repeating a command with an idempotency key must not duplicate a transfer or pairing attempt.

### Command, reply and event inventory

| Command | Minimum input and reply |
|---|---|
| `GetSnapshot` | Optional cursor/page; returns engine sequence, observed-at timestamp, device/trust states, active operations and transfer summaries. No secret material. |
| `StartPairing` | Candidate ID or parsed QR bootstrap, user-originated action ID, deadline; returns `PairingOperationId` and required local display/verification data. Does not create trust. |
| `ConfirmPairing` | Pairing operation ID and explicit approve/decline; approval includes an opaque consent handle bound to pairing ID, peer identity, comparison transcript and expiry. Returns terminal result. Only valid after cryptographic peer verification. |
| `CancelOperation` | Operation ID; returns cancellation outcome, idempotent. |
| `RevokeDeviceTrust` | DeviceId and confirmation action; returns revoked state and closes sessions. |
| `Connect` / `Disconnect` | Trusted DeviceId, policy/deadline or active session ID; returns operation/session state. Unknown device cannot use Connect to bypass pairing. |
| `SetFeatureGrant` / `RevokeFeatureGrant` | Peer, feature, operation scope, user-consent handle and optional expiry; returns grant ID/version. Engine validates platform and policy. |
| `StartTransfer` | Session/device, source file grant handle(s), safe name policy and idempotency key; returns transfer IDs. Raw paths are not accepted across Android bridge. |
| `AcceptTransfer` / `DeclineTransfer` | Transfer ID, explicit user decision, destination grant handle; returns operation state. |
| `CancelTransfer` / `RetryTransfer` | Transfer ID and idempotency key for retry; returns current/terminal state. |
| `GetDiagnostics` | Scope, time window and export consent handle; returns redacted local records or export job ID. |

`CommandReply` is a tagged union of `Snapshot`, `OperationAccepted`, `PairingStatus`, `DeviceStatus`, `GrantStatus`, `TransferStatus`, `CancellationStatus`, `DiagnosticsResult`, or `Rejected`. A rejection carries stable `EngineErrorCode` and correlation ID. Long operations return `OperationAccepted` immediately, then emit events. Repeating the same idempotency key and equivalent request returns the same operation/result; key reuse with different payload is rejected.

`EngineEvent` payloads: `EngineReady/Degraded`, `DiscoveryChanged`, `PairingProgress/Completed/Failed`, `DeviceStateChanged`, `SessionStateChanged`, `FeatureGrantChanged`, `TransferProgress/Paused/Resumed/Completed/Failed/Cancelled`, `OperationCompleted/Failed`, `ShutdownStarted/Complete`, and `SubscriberLagged`. Events include `engine_instance_id`, monotonic `sequence` within that instance, event ID, timestamp and correlation/operation/device/transfer IDs where applicable. Sequence may restart after process restart; a changed instance ID invalidates prior cursors.

### Configuration and lifecycle contract

The implemented `EngineConfig` contains queue/deadline settings, required `EngineStorageConfig` (database file and receive-staging root selected by the host/platform adapter), and a bounded transfer-maintenance schedule. It contains no private key bytes, credentials or user-derived text. Configuration validation runs before startup; database open, migration, interrupted-transfer reconciliation and startup cleanup complete before a handle is returned. `EngineSnapshot.capabilities.transfer_store` reports that transfer-specific store initialization succeeded; `persistent_store` remains false because identity/trust and other general persistence repositories do not exist. Maintenance errors set `transfer_maintenance_degraded` and emit safe lifecycle events. The broader configuration model below remains conceptual.

`start` has ordered phases: validate config → initialize adapter capabilities → open/migrate store → load/create identity → construct services → start supervised workers → publish `Ready` or `Degraded`. Identity/key-store or mandatory storage failure prevents secure-ready state; optional discovery failure produces a degraded feature state. If start fails, all already-started tasks/resources are rolled back. Repeated start on the same host instance is rejected. Shutdown is idempotent: stop command admission → signal cancellation → checkpoint resumable work → close sessions/sockets → commit storage → join workers → release adapters. Deadline overrun reports incomplete shutdown; restart performs reconciliation.

### Snapshot and event subscription consistency

`subscribe(after_sequence)` atomically registers the subscriber and returns `SubscriptionStart { snapshot, stream }`, with a bounded stream and initial snapshot carrying `engine_instance_id` and `snapshot_sequence`; events after that snapshot have greater sequence in the same instance. If the next sequence is missing, `SubscriberLagged` occurs, or instance ID changes, caller discards incremental assumptions and calls `GetSnapshot`. Events never promise durable delivery. Engine state changes that promise durability are committed before the corresponding event is emitted. Coalesced device state may skip intermediate discovery changes; terminal operation/transfer state remains queryable in snapshot/history.

## Core ports

```rust
type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

trait IdentityKeyStore: Send + Sync {
  fn load_or_create(&self) -> BoxFuture<'_, Result<PublicIdentity, KeyStoreError>>;
  fn sign(&self, message: Vec<u8>) -> BoxFuture<'_, Result<Signature, KeyStoreError>>;
  fn delete_identity(&self) -> BoxFuture<'_, Result<(), KeyStoreError>>;
}
trait TrustRepository: Send + Sync {
  fn get(&self, id: DeviceId) -> BoxFuture<'_, Result<Option<TrustedDevice>, StoreError>>;
  fn upsert(&self, device: TrustedDevice) -> BoxFuture<'_, Result<(), StoreError>>;
  fn revoke(&self, id: DeviceId, at: SystemTime) -> BoxFuture<'_, Result<(), StoreError>>;
}
trait DiscoveryPort: Send + Sync {
  fn start(&self, cancel: CancellationToken) -> BoxFuture<'_, Result<(), DiscoveryError>>;
  fn events(&self) -> EventStream<DiscoveryEvent>;
}
trait TransportConnector: Send + Sync {
  fn connect(&self, candidate: ConnectionCandidate, deadline: Instant,
             cancel: CancellationToken) -> BoxFuture<'_, Result<Box<dyn SecureByteStream>, ConnectError>>;
}
trait FileAccess: Send + Sync {
  fn create_partial(&self, grant: DestinationGrant, name: SafeFileName)
       -> BoxFuture<'_, Result<PartialFile, FileError>>;
}
```

### Authorization contract

The domain concept `FeatureGrant` contains: random `GrantId`; `peer_device_id`; `feature_id` and feature version range; explicit operation identifiers; local grantor/user-consent reference; created/optional expiry time; revocation version/state; and optional constraints (for example approved directory grant ID or per-operation confirmation). It contains no broad “trusted peer may do anything” bit. Local user approval is represented by an opaque platform-issued consent handle bound to the operation, peer, feature, and expiry; a feature cannot construct it.

For an outbound operation, the local engine verifies that the user enabled the feature and this peer is an allowed destination. On receipt, the receiving engine independently verifies peer trust/session, remote operation request, local grant and any required current user approval. Both sides enforce their own policy. Capability advertisement is not a grant. Revocation increments state, rejects queued/new work, cancels affected active operations and propagates a revocation event when connected; local enforcement does not wait for peer acknowledgement. Audit events record safe grant ID/scope/status, never user content.

This is a recommended domain model, not an approved product permission UX. Scope granularity, duration/defaults and confirmation timing require owner/security review before sensitive feature implementation.

The same boxed-future rule applies to `SecureByteStream` async reads/writes and repository ports. `SecureByteStream` exposes bounded async read/write, close and transport metadata; TLS peer validation is delegated to the approved session identity policy, never “accept any certificate.” Repository methods are transactional. The concrete APIs may use associated error types internally but bridge-facing errors use stable error codes. `sign` consumes owned message bytes so no UI or temporary buffer borrow survives suspension; implementations must apply approved message-size limits and erase temporary sensitive data as feasible.

### Transfer persistence port

`TransferRepository` is the sole durable transfer-state authority: `create(TransferRecord, idempotency_key)`, `get(TransferId)`, `list(filter, cursor, limit)`, `transition(TransferId, expected_state, new_state, timestamp)`, `checkpoint(TransferId, expected_offset, durable_offset, staging_ref, checkpoint_context)`, `record_terminal(TransferId, result)`, and `expire_history(policy_cutoff)`. State transition/checkpoint methods are transactional and compare expected prior state/offset to reject stale concurrent workers. File bytes and arbitrary peer paths are never repository payloads. A checkpoint is committed only after the adapter confirms corresponding bytes are durably staged. Exact backend schema lives in the storage spec.

## Ownership, async and cancellation

Public async calls own their request values; no borrowed UI buffers survive the call. All shared service/port objects are `Send + Sync` where cross-task access is required. No blocking OS/DB work on Tokio executor threads. Every long-running operation has an operation ID and cancellation token; cancellation is idempotent and acknowledged only after resources are released or state is durably marked recoverable. Event streams are bounded; slow subscribers receive coalesced state snapshots or explicit lag notification, never unbounded queues.

## Events and errors

Event envelope: event ID, monotonic local sequence, timestamp, optional correlation/operation/device IDs, typed payload. Events are best-effort live notifications; durable transfer state is queried after reconnect/restart. Errors contain stable category/code, retryability, safe user message key and correlation ID; no secret or peer-controlled text is interpolated unsanitized.

Error categories at API boundary: `INVALID_STATE`, `NOT_FOUND`, `USER_DENIED`, `PERMISSION_REQUIRED`, `INCOMPATIBLE_VERSION`, `AUTHENTICATION_FAILED`, `SECURITY_POLICY_REJECTED`, `NETWORK_UNAVAILABLE`, `TIMEOUT`, `CANCELLED`, `RESOURCE_LIMIT`, `STORAGE_FAILURE`, `PLATFORM_UNAVAILABLE`, `PROTOCOL_VIOLATION`, `INTERNAL_DEFECT`. Stable codes do not expose library error strings. Retry hints are advisory; caller must follow the owning service's retry/idempotency rules.

## Platform bridge mapping

Windows in-process host can call facade directly; named-pipe RPC is only for a future isolated broker. Android bridge maps Kotlin commands/events through UniFFI or selected JNI mechanism; no Kotlin object crosses wire protocol. Both bridges specify version negotiation, cancellation, callback thread, backpressure and shutdown.

## Related

[Domain model](domain-model-and-state-machines.md), [application contracts](../platform/application-interface-contracts.md), [protocol](../connectivity/communication-protocol.md).
