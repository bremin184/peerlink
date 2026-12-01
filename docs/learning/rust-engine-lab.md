# Rust Engine Lab: Rust foundation and connectivity boundaries

This guide follows the Rust code delivered in PL-IMP-001/002 and the signing-provider boundary introduced in PL-IMP-003. It explains the foundation and testable boundaries, not a promise that production connectivity or identity security is implemented. Work through one stage at a time and use the checkpoints to check your understanding. The architecture/security proposals and their independent-review gates are in the [PL-IMP-002 report](../audits/connectivity-architecture-validation-report.md) and [PL-IMP-003 POC report](../audits/PL-IMP-003-platform-cryptography-poc-report.md).

## Before starting

Install the repository-pinned toolchain from `rust-toolchain.toml`. From the repository root, confirm `rustc --version` and `cargo --version`, then run:

```powershell
cargo test --workspace --all-features
cargo run -p peerlink-engine --features dev-harness --bin peerlink-dev -- inspect
```

The development CLI is explicitly a harness. Its output is not evidence of network discovery, pairing, authenticated transport, or persistence.

## Stage 1: workspace and crate boundaries

Read the root `Cargo.toml`, then the three manifests under `engine/crates/`.

- `peerlink-core` contains portable domain types and state rules.
- `peerlink-protocol` validates framing/version inputs and generates private Rust bindings from `docs/connectivity/peerlink-v1.proto`.
- `peerlink-engine` owns the runtime lifecycle and host facade.

Follow dependency arrows from engine/protocol into core concepts. Core should not acquire a dependency on Tokio, sockets, generated protocol types, or a UI framework.

**Checkpoint:** Explain why three crates are enough for this initial proof and why an adapter crate is premature before an adapter exists.

## Stage 2: model untrusted discovery

In `engine/crates/peerlink-core/src/lib.rs`, inspect `DiscoveredCandidate` and `DeviceSnapshot::from_candidate`. A candidate has a local candidate ID, endpoint and expiry. It has no verified device identity. The snapshot keeps discovery, trust, reachability, connection, session and recovery as separate dimensions.

**Exercise:** Add a test for a candidate whose expiry equals its observation time. The constructor should reject it. Run `cargo test -p peerlink-core`.

**Checkpoint:** Explain why finding an endpoint cannot create a trusted-device record.

## Stage 3: follow connection state transitions

Read `ConnectionAttemptState` and `ConnectionAttempt`. Legal progress is pending → connecting → transport connected → authenticating. Authentication rejection ends in a failure. There is intentionally no method that marks authentication successful.

**Exercise:** Add a test that `begin_authentication` fails while the attempt is still pending. Then try to call `reject_authentication` before authentication begins and verify the transition is rejected.

**Checkpoint:** Explain the difference between an open byte transport and an authenticated session.

## Stage 4: inspect protocol boundaries

Read `engine/crates/peerlink-protocol/src/lib.rs` and `build.rs`, then compare them with `docs/connectivity/peerlink-v1.proto`. The build script compiles the canonical schema into Cargo's build output. Frame parsing rejects zero/oversized payload lengths and incomplete frames. Protobuf supplies serialization; it does not encrypt, authenticate, or define frame boundaries by itself.

**Exercise:** Add boundary tests for a frame at the configured maximum and one byte over it. Do not change the canonical schema as part of this exercise.

**Checkpoint:** Explain what the four-byte length prefix contributes and what it does not prove about the sender.

## Stage 5: follow engine startup and shutdown

Inspect `EngineConfig`, `PeerLinkEngine::start`, `EngineHandle` and the worker/actor code in `engine/crates/peerlink-engine/src/lib.rs`. The facade uses bounded synchronous host queues. The engine owns one Tokio runtime on a dedicated worker thread. Startup reports a degraded snapshot with discovery, identity, authenticated transport and persistence unavailable. Subscription queues have explicit limits and expose a lag signal. Shutdown asks the actor to stop and joins its worker.

**Exercise:** Subscribe with capacity one, cause enough events to fill the queue, and observe the lag flag. Keep the test deterministic and do not raise hard limits just to make it pass.

**Checkpoint:** Explain why the snapshot says “degraded” and why this is safer than reporting secure-ready with missing providers.

## Stage 6: run the development harness

Run `inspect`, `watch`, `domain-demo`, and `validate-config 64` using the documented Cargo command. `domain-demo` is labeled simulation and must not claim a successful pairing, trusted peer or secure session. `validate-config 0` should fail with a validation error.

**Exercise:** Trace one line of CLI output back to the Rust type or state transition that produced it. Identify simulated output explicitly.

## Stage 7: Rust traits and test-only doubles

Read `engine/crates/peerlink-core/src/ports.rs`. Traits describe what an adapter must provide without making the domain depend on sockets, platform APIs, or generated protobuf structs. Discovery returns candidates only. A transport connector returns an untrusted channel. Identity proof verification, trust lookup and feature authorization are separate interfaces, so an implementation must pass each boundary explicitly.

The `#[cfg(test)]` module uses `TestOnlyDiscovery`, `TestOnlyTransport` and `RejectAllTestIdentityProofs`. Names make their scope obvious, and the verifier always rejects. The test checks that opening the test channel does not set a DeviceId, trusted state or session. It is a test double, not a mock production authenticator.

**Checkpoint:** Explain which interface would need to succeed before an authenticated identity could be trusted and why each success still does not grant feature access.

## Stage 8: protobuf fixtures and framing

The canonical schema is `docs/connectivity/peerlink-v1.proto`; `peerlink-protocol/build.rs` generates Rust types into Cargo's build directory. Never hand-edit generated output. The TSV at `engine/crates/peerlink-protocol/tests/fixtures/v1/messages.tsv` stores a fixture name, message type and complete length-prefixed frame as lowercase hex. `interop_fixtures.rs` compares Rust encoding/decoding with those pinned bytes, accepts and tests an unknown optional field, checks malformed protobuf, and checks frame size boundaries. Prost drops unknown fields on re-encoding, so this implementation must not be used as a transparent proxy.

The generation check cleans and builds the protocol crate twice, then compares generated-file hashes. The fixture bytes are Rust golden output; future Kotlin checks should consume the same file and compare message meaning because protobuf encoders need not use identical field ordering.

**Checkpoint:** Explain what fixtures catch that a Rust encode-then-decode round trip could miss, and why the schema file remains authoritative.

## Stage 9: quality checks and safe next work

From the repository root run:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

The protocol build uses vendored `protoc`; in restricted Windows environments the executable may require Cargo to run outside the restricted sandbox. Use the approved workspace build route rather than copying generated files into source.

Before adding discovery, key storage, pairing completion or a secure session, read the PL-IMP-002 report, security design review and security/pairing ADRs. The QR and key-storage conflicts now have documented recommendations, but those recommendations remain unimplemented and the custom protocol awaits independent review.

## Stage 10: platform signing provider feasibility

`peerlink-crypto-provider` defines only a portable contract: public SPKI, signing algorithm, reported assurance, exportability evidence and typed failures. The Windows CNG and Android Keystore samples live under `poc/`, outside the production engine. The Windows sample uses Microsoft Software KSP and Rustls' signer interface; the Android sample is Kotlin because Android Keystore owns the platform private-key handle. Neither is a production adapter.

Follow the validation evidence and limits in the [PL-IMP-003 report](../audits/PL-IMP-003-platform-cryptography-poc-report.md). Android instrumentation source compiles, but API 29/30 devices and a live emulator were unavailable on the local host. No TLS handshake, pairing or security review was completed.

**Checkpoint:** Explain why the shared Rust trait returns signatures and SPKI but never private bytes, and why Software KSP is not hardware-backed.

## Stage 11: local network without trust

Use `peerlink-dev host`, `peerlink-dev discover`, and `peerlink-dev connect <ip:port>` to inspect the PL-IMP-004 harness. The host sends one small versioned probe acknowledgement and exits after its selected duration. Discovery outputs only untrusted endpoints. Observe the separate `Accepted`, `ProbeCompleted`, `Failed`, `LimitReached` and `Closed` transport events. A successful probe is a reachability result, never a device identity or authenticated session. The Android `NsdManager` source is a platform proof and is not yet attached to this Rust harness.

## Common mistakes

- Treating a discovery candidate or endpoint as identity or trust.
- Calling an open transport a session.
- Treating protobuf serialization or frame length checks as security.
- Letting a test transport or rejecting test verifier be mistaken for production authentication.
- Adding unbounded queues, starting a runtime for each command, or holding locks across asynchronous waits.
- Updating a generated file instead of its canonical schema or generator input.
- Extending the harness in a way that makes simulated success look like a real security result.
