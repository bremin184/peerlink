# PL-IMP-004 — Implementation report

**Phase status:** Implemented foundation with material verification gaps; not complete for cross-platform acceptance.
**Security status:** Unauthenticated only; PL-SEC-001 independent review remains incomplete and all findings remain open.
**Baseline:** `06034bbf065dd1a944429331f79cc2daa4980927`

## Summary

Added a bounded, one-message TCP connectivity check to the shared Rust engine crate and a desktop CLI host/discover/connect flow. Added DNS-SD resolution and candidate lifecycle handling to the development harness, a native Android `NsdManager` adapter proof, versioned connectivity-only Protobuf messages, test coverage, limits documentation and validation matrix. No pairing, TLS, identity verification, trust, persistent records or application operations were added.

The security objective is preserved: discovery and reachability remain untrusted. The existing engine capability projection continues to report production discovery, identity provider, authenticated transport and persistence as unavailable because these adapters are not integrated into a production Windows or Android app.

## Architecture and dependency choices

- Reused Tokio and the existing Protobuf envelope/framing, with a lower 4 KiB ceiling on the connectivity-only path.
- Added `getrandom` 0.3.4 for the protocol-required random 16-byte probe/message identifiers.
- Added `mdns-sd` 0.22.0 only as an optional non-Android `dev-harness` dependency. Its upstream documentation describes safe Rust DNS-SD, Windows/Linux/macOS support and an internal daemon thread. Android keeps the already accepted native `NsdManager` adapter direction. This dependency does not silently replace the accepted Windows Win32 DNS-SD production decision in ADR-018.
- Enabled Tokio networking, I/O and macro features needed for bounded TCP operations and async tests.

## Implemented scope

- `peerlink_engine::local_network`: bounded listener/client, one probe and matching ack, typed safe failures, listener lifecycle notifications, connection/resource deadlines, semaphore limits, malformed message rejection, cancellation and cleanup.
- Desktop `peerlink-dev host`, `discover` and `connect`: temporary service registration, candidate lifecycle output, literal-endpoint probe and explicit unauthenticated status.
- Android PoC `LocalDiscoveryAdapter`: native service registration/discovery/resolve/loss and cleanup; short foreground multicast lock; minimal manifest permissions; no identity data.
- `ConnectivityProbe` and `ConnectivityAck` fields in the canonical schema and a golden Rust wire fixture.

## Validation evidence

- `cargo check --workspace --all-features --offline`: passed on the current Windows host after resolving dependencies.
- `cargo fmt --all -- --check` and `python tools/check_doc_links.py`: passed.
- `cargo test --workspace --all-features --offline`: blocked before tests ran because vendored `protoc.exe` failed with Windows “Illegal System DLL Relocation” (OS error 623) while rebuilding `peerlink-protocol` after the schema update.
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: blocked at the same vendored `protoc.exe` launch error, before Clippy reached crate diagnostics.
- Rust unit/integration tests have been added for a loopback exchange, rejection of non-probe messages, silent socket shutdown and invalid configuration. They are not yet recorded as passing.
- `:app:assembleDebug` and `:app:compileDebugAndroidTestKotlin` passed for the Android PoC. Runtime/network behavior is unverified; no Android device/emulator was tested and no production Rust bridge exists in this repository.
- Windows/Ubuntu remote CI and live two-device LAN discovery/transport evidence are pending.

See the [validation matrix](../engineering/PL-IMP-004-validation-matrix.md) for per-platform status and remaining checks.

## Remaining work and recommendation

This phase is not fully complete. First restore local/CI schema generation and run all checks. Then exercise two Windows harness processes on a real LAN, Android-to-Windows discovery and probe on API 29+ hardware/emulator, and update the validation matrix. Production platform adapters, interface-change lifecycle and Android Rust-engine integration are still needed before claiming Windows/Android connectivity. PL-IMP-005 pairing remains blocked by PL-SEC-001 and explicit owner approval.

## Repository status

Branch and final commit are recorded in the task completion response after publication. No direct push to `main`, merge, force push, release, repository-setting change, authentication or pairing implementation was performed.
