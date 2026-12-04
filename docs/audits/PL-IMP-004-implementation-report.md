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

## PL-IMP-004-VERIFY — verification follow-up (2026-12-04)

**Recommendation: NOT ACCEPTED for closure.** The evidence below does not satisfy the cross-platform and runtime acceptance criteria.

- Current local revision at review start: `d21c2927fb43b47cc1d6db2300326ad0c18453b3` on `feat/pl-imp-004-local-discovery-transport`; working tree was clean.
- Local OS registry metadata: Windows 10 Pro, display version 25H2, build 26200. This is not Windows 10 22H2 or a separately verified Windows 11 device, so no requested Windows release is claimed.
- `cargo fmt --all -- --check` and `python tools/check_doc_links.py` passed locally.
- Local `cargo check --workspace --all-features --offline` passed using cached artifacts and did not rerun the protocol build script. A forced `cargo test --workspace --all-features --offline` and Clippy invocation both failed before crate tests/lints because the pinned `protoc-bin-vendored` Windows executable could not start: Windows loader error 623, “Illegal System DLL Relocation.” The file is `protoc-bin-vendored-win32` 3.3.0 selected by the lockfile. This establishes an executable/host loader failure; it does not establish why this Windows installation reports a relocation conflict.
- Hosted Actions run [46672039818](https://github.com/bremin184/peerlink/actions/runs/46672039818) for the original implementation commit ran on Windows Server 2025 build 26100 and Ubuntu. Formatting passed on both; Clippy failed on both with two source lints corrected in the verification follow-up. Workspace tests, docs and the Linux codegen reproducibility step were skipped after Clippy failed. The dependency audit, Android PoC compile and Windows CNG PoC test passed in that run.
- Hosted Actions run [47313669677](https://github.com/bremin184/peerlink/actions/runs/47313669677) for verification commit `387eb02` passed formatting, Clippy, workspace tests and docs on both Ubuntu and hosted Windows. The 14-test `peerlink-engine` suite and 7-test protocol fixture suite passed on each OS. Rust golden protocol fixtures, including the connectivity probe fixture, passed. The Linux clean-build codegen reproducibility check passed with generated Rust SHA-256 `946f40416e94637cf4bbd26aa8f5155aa283e489da8fc8772e18deff65b0aaa3`. Android PoC compilation passed too. Hosted Windows is Windows Server 2025, not Windows 10 22H2 or Windows 11 client.
- Seven additional transport tests were added for refusal, timeout, cancellation/permit reuse, interrupted response, malformed and oversized frame rejection, inbound concurrency, and drop cleanup. They passed as part of the remote Windows and Ubuntu workspace tests. They remain **unexecuted locally** because of the protoc launch error.
- Android SDK platform tools are installed, but the local ADB daemon failed to start and reported no usable device list. No Android device/emulator tests were run. Windows 10 22H2, Windows 11, two-harness discovery, and Windows–Android LAN interoperability were not run. No CI evidence can establish multicast behavior, normal internet non-disruption or runtime resource cleanup.
- Latest Actions run [47315004634](https://github.com/bremin184/peerlink/actions/runs/47315004634) passed the dependency audit using `pin-project-lite 0.2.19`, and passed Rust formatting, Clippy, workspace tests, docs on hosted Windows and Ubuntu, and Ubuntu code-generation reproducibility. The Windows CNG POC job passed. The Android compile job failed while downloading dependencies because Maven Central returned HTTP 429 for many artifacts; the Gradle task did not reach Kotlin compilation. An earlier Actions run `47313669677` did compile the Android PoC successfully. The GitHub integration denied a single-job rerun with 403, so Android CI remains blocked by rate limiting pending a fresh workflow run. Locally, `cargo audit` could not acquire its advisory DB lock under the read-only Cargo home. Kotlin has no generated PeerLink binding or fixture-consuming test in this repository; Rust golden tests and the Android PoC compile do not verify Kotlin parsing.

The local protoc issue is narrowed to this host: the pinned compiler was invoked successfully in hosted Windows Server 2025 and Ubuntu jobs, while the current Windows host rejects it before launch. Keep the pinned vendored compiler strategy; do not substitute an unpinned machine installation. Remote CI verifies generated Rust and reproducibility on Ubuntu; local recovery still requires an environment change or a reviewed toolchain change.

PL-SEC-001 findings remain unchanged and open. No pairing, authentication, TLS, trusted session, or application data operation was added.
