# Communication protocol

## Goals and wire neutrality

Protocol defines language-neutral behavior between independently built peers. The canonical v1 schema is [peerlink-v1.proto](peerlink-v1.proto); the Rust crate currently generates private Rust bindings from this file at build time. This document specifies intended behavior; most application messages remain unimplemented. Kotlin bindings must later use this same source and pinned compiler/plugins. CI hashes two clean generation outputs to check reproducibility. Field numbers are never reused; removed fields are reserved. The session is symmetric; transport initiator/listener roles do not establish permanent client/server authority. The protocol separates a small control plane from bounded streaming data.

## Framing and limits

Initial stream framing: unsigned fixed-width 32-bit network-byte-order length followed by exactly that many encoded bytes. Reject zero/oversized lengths before allocation; proposed control-frame ceiling 1 MiB requires validation. File bytes are carried as bounded chunk messages, proposed maximum chunk 256 KiB, with negotiated smaller limits; values are provisional pending memory/performance tests. Never deserialize unbounded nested/repeated fields. Parser applies depth/count/string limits and connection-level quotas. A later raw multiplexed data stream requires an explicit protocol version/capability.

## Schema organization and representative messages

Package namespace: `peerlink.protocol.v1`; files grouped by envelope, handshake, device, feature, transfer and error. Field numbers are never reused; deleted fields reserved. Presence/default semantics and enum unknown values are documented. Avoid transmitting secrets or OS paths unless operation needs a user-approved opaque handle.

```protobuf
message Envelope {
  uint32 protocol_major = 1;
  uint32 protocol_minor = 2;
  bytes message_id = 3;
  bytes correlation_id = 4;
  oneof body {
    ClientHello hello = 10;
    AuthProof auth_proof = 11;
    CapabilityOffer capabilities = 12;
    Request request = 13;
    Response response = 14;
    Event event = 15;
    TransferChunk transfer_chunk = 16;
    ProtocolError error = 17;
  }
}
message ClientHello { uint32 min_major = 1; uint32 max_major = 2; bytes nonce = 3; }
message TransferChunk { bytes transfer_id = 1; uint64 offset = 2; bytes data = 3; bytes chunk_digest = 4; }
message ProtocolError { string stable_code = 1; bytes correlation_id = 2; bool retryable = 3; }
```

This brief example illustrates envelope/framing only. Never use protobuf `Any` as an unchecked plugin execution mechanism. Authentication transcript bytes use the approved deterministic-CBOR transcript profile, not raw protobuf serialization: protobuf byte serialization is not canonical. Message decoders reject malformed input and enforce explicit size/version rules before business use.

## Handshake and compatibility

The Rust foundation currently accepts only Envelope version 1.0 and rejects a different major or future minor version. Full Hello range negotiation is specified but not implemented. Unknown optional protobuf fields are accepted; Prost 0.14.6 discards them when the message is re-encoded, so this endpoint must not be used as a transparent forwarding proxy. Unknown required capabilities fail explicitly. A major mismatch closes with an incompatibility reason. Minor additions must be backward-compatible and tested against fixtures. Downgrade cannot bypass security policy; authenticated transcript binds negotiated version and capabilities. Every new connection authenticates identity and freshness before trust-gated requests.

## Semantics and control/data plane

Requests have unique IDs and bounded deadlines; responses match correlation ID and identify accepted/rejected/completed semantics. Idempotency keys protect operations retried after uncertain delivery. Events have sequence numbers but are not durable; clients query authoritative device/transfer snapshots after reconnect. Errors use stable machine codes plus safe details. Transfer control carries metadata/authorization; chunks stream under negotiated limits and integrity checks. Backpressure must stop sender reads when receiver queues/disk cannot keep up.

## Normative message inventory (v1 contract)

Every post-TLS frame carries one `Envelope`. Only the handshake messages below are accepted before the handshake completes; feature messages are rejected until a trusted, authorized session is active. On each connection, “client” means transport initiator and “server” means listener only for handshake naming; those roles do not grant authority and may reverse next time. `message_id` is unique per sending process lifetime; `correlation_id` is required on responses and optional on unsolicited events. IDs use fixed 16-byte random values; this length is a proposed constraint and must be validated in the implementation profile. Unknown `oneof` body or unsupported required capability terminates with `UNSUPPORTED_MESSAGE`/`INCOMPATIBLE_VERSION`; unknown optional fields are ignored. For protobuf singular fields, use standard protobuf merge/last-value semantics; security-sensitive messages must additionally be parsed/validated against the approved canonical transcript profile rather than relying on duplicate-field handling for authentication.

| Message | Direction and required semantics |
|---|---|
| `ClientHello` | Both directions; advertises protocol major range, minor, nonce, supported crypto profile identifiers and resource ceiling. No device trust implied. |
| `ServerHello` | Both directions; selects one mutually supported major/minor and profile; echoes/binds both nonces. Reject no-common-version/profile. |
| `IdentityProof` | Both sides; binds long-term identity proof and transcript exactly as specified in [identity and pairing](identity-and-pairing.md); peer certificate SPKI must hash to DeviceId. |
| `HandshakeResult` | Success only after profile verification and trust lookup or pairing-mode continuation; includes authenticated DeviceId and negotiated limits. Failure uses protocol error and closes. |
| `CapabilityOffer` / `CapabilityResult` | Each side advertises versioned feature IDs and required/optional status. Negotiation returns intersection; advertisement never grants authorization. |
| `Request` / `Response` | Bounded request/response with request ID, idempotency key where side effecting, deadline, feature ID/version, typed body and status. Response states: accepted, rejected, completed; long-running accepted operation later emits events. |
| `Event` | Progress/status/notification scoped to session and feature; monotonically sequenced per session. Best effort; stateful client re-queries snapshots after gaps/reconnect. |
| `TransferOffer` | Transfer ID, safe display name, size, digest algorithm/value, content hint and receive-approval requirement. Contains no destination path. |
| `TransferDecision` | Receiver accepts/declines/requests a safe restart, with opaque local destination grant ID never interpreted by peer. Approval is bound to transfer and peer session. |
| `TransferChunk` | Transfer ID, offset, bounded bytes and integrity context. Offsets must be contiguous or explicitly negotiated; duplicate acknowledged chunks are idempotent; conflicting overlaps fail. |
| `TransferCheckpoint` | Durable receiver offset and state token; token is opaque, session-bound for reconciliation, and does not authorize another transfer. |
| `TransferFinish` / `TransferResult` | Sender signals stream end; receiver verifies exact size/digest, finalizes atomically and returns completed or failure. Sender cannot declare receiver completion. |
| `CancelOperation` / `CancelResult` | Cancels a correlated operation; cancellation is idempotent; result distinguishes cancelled, already terminal and unknown ID. |
| `SnapshotRequest` / `SnapshotResponse` | Requests authoritative per-session device/transfer/operation state after event loss; bounded pagination and explicit freshness timestamp. |
| `ProtocolError` | Stable enum code, correlation ID, retryability and safe bounded detail code; never echo raw attacker text or stack traces. |

### Request classes and duplicate semantics

Requests have classes: `READ_ONLY`, `IDEMPOTENT_MUTATION`, `NON_IDEMPOTENT`. Side-effecting operations require an idempotency key scoped to authenticated peer, feature and operation. Receiver caches the terminal result for a bounded configured period; retry returns the same result and does not repeat the side effect. Expired/unknown idempotency key does not imply the action did not happen: caller must query snapshot before retry. Operation IDs are random and not reused within the retention window.

### Required semantic validation

Reject a message in the wrong handshake/session state, mismatched correlation, unsupported required capability, unsupported control enum value, invalid UTF-8 where text is expected, unbounded count/size, impossible transfer offset, or peer-provided destination path. Close on authentication/transcript failure and severe framing abuse. Recoverable feature-level errors return typed response and keep unrelated features usable. A protocol error frame is best effort; connection closes on fatal parse/auth failure without waiting for peer acknowledgement.

### Control and data sequencing

One ordered stream is the initial TCP contract. Handshake and control frames precede feature operations. Transfer chunks are bounded frames interleaved only if peer advertises multiplexing capability; v1 proposal otherwise serializes transfer payload per session to avoid ambiguous stream ownership. Implementations must advertise whether concurrent transfers are supported. This is a proposal requiring performance/interop validation, not a guarantee of simultaneous streaming.

## Interoperability contract tests

The cross-language fixture format is UTF-8 TSV at `engine/crates/peerlink-protocol/tests/fixtures/v1/messages.tsv`: fixture name, decoded message type and complete four-byte-length-prefixed frame as lowercase hex. The golden frames are generated by the pinned Rust Prost build. Kotlin must parse fixture bytes and compare semantic fields; Protocol Buffers does not guarantee identical serialization ordering across encoders. Rust tests cover golden encode/decode, unknown optional fields, version accept/reject, malformed protobuf, max-frame and chunk boundaries. A reproducibility script rebuilds bindings twice from clean state and hashes the generated Rust file. Kotlin, full negotiation, authentication and transfer semantics remain unverified.

## Security and evolution

TLS protects the transport; authenticated identity proof binds peer key, handshake transcript, nonces and negotiated version. Application authorization is separate. Require fresh unpredictable nonces and replay rejection. Pairing/session profile is specified in identity-and-pairing.md, subject to independent security review before implementation. Validate all peer input and rate-limit pre-authentication frames. Schema change requires compatibility tests on both platforms, fixture update and traceability.

## Related

[Transport](transport-architecture.md), [sessions](session-management.md), [identity](identity-and-pairing.md), [ADR-10–14](../decisions/README.md).

## PL-IMP-004 connectivity-only messages

The canonical schema adds `ConnectivityProbe` and `ConnectivityAck` for local-network validation. A probe ID is exactly 16 random bytes, matches the request envelope message ID and is echoed in the acknowledgement body and correlation ID. The harness accepts no other message type on this path and closes after one exchange. These messages carry no application content and do not authenticate the sender or establish a session. See [unauthenticated transport](unauthenticated-transport.md) and the [PL-IMP-004 validation matrix](../engineering/PL-IMP-004-validation-matrix.md).
