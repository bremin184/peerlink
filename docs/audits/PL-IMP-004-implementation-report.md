# PL-IMP-004 — Implementation report

**Phase status:** Implemented foundation with material verification gaps; not complete for cross-platform acceptance.
**Security status:** Unauthenticated only; PL-SEC-001 independent review remains incomplete and all findings remain open.
**Baseline:** `06034bbf065dd1a944429331f79cc2daa4980927`

**Authoritative evidence status (2026-12-08):** The later PL-IMP-004-DIAG-VERIFY results supersede earlier claims below that the current Rust suite or Android instrumentation compilation remained blocked. Rust tests (39), Clippy, formatting, documentation links and diff checks passed; Android instrumentation compiled; local Windows harness discovery/removal was observed. Android runtime and Windows–Android LAN tests have not occurred. PL-IMP-004 cross-platform readiness remains **NOT ACCEPTED**, and PL-SEC-001 remains open. The [validation matrix](../engineering/PL-IMP-004-validation-matrix.md) is the current evidence summary.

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

## Initial implementation validation record — historical

The following records the first implementation review only. Its “blocked/not yet passed” statements were true at that time and are superseded for the current diagnostic source by PL-IMP-004-DIAG-VERIFY below.

- `cargo check --workspace --all-features --offline`: passed on the current Windows host after resolving dependencies.
- `cargo fmt --all -- --check` and `python tools/check_doc_links.py`: passed.
- `cargo test --workspace --all-features --offline`: blocked before tests ran because vendored `protoc.exe` failed with Windows “Illegal System DLL Relocation” (OS error 623) while rebuilding `peerlink-protocol` after the schema update.
- `cargo clippy --workspace --all-targets --all-features --offline -- -D warnings`: blocked at the same vendored `protoc.exe` launch error, before Clippy reached crate diagnostics.
- Rust unit/integration tests have been added for a loopback exchange, rejection of non-probe messages, silent socket shutdown and invalid configuration. They are not yet recorded as passing.
- `:app:assembleDebug` and `:app:compileDebugAndroidTestKotlin` passed for the Android PoC. Runtime/network behavior is unverified; no Android device/emulator was tested and no production Rust bridge exists in this repository.
- Windows/Ubuntu remote CI and live two-device LAN discovery/transport evidence are pending.

See the [validation matrix](../engineering/PL-IMP-004-validation-matrix.md) for per-platform status and remaining checks.

## Remaining work and phase decision

This phase is not accepted for cross-platform readiness. Still required: Android runtime validation on API 29+ hardware or a suitable emulator; real Windows–Android same-LAN discovery and supported connectivity checks; cross-device fault and network-change evidence; and production platform adapters/Rust integration before any product-level connectivity claim. PL-SEC-001 remains an independent security gate. No PL-IMP-005 work is included in this report.

## Repository status

This report does not claim publication. Current branch, HEAD and working-tree state are recorded in the latest task completion/reconciliation report. No direct push to `main`, merge, force push, release, repository-setting change, authentication or pairing implementation was performed.

## PL-IMP-004-DIAG-VERIFY — authoritative verification result (2026-12-04)

The earlier diagnostic follow-up below is superseded where it says Rust tests or Android instrumentation compilation were blocked. Current uncommitted diagnostic changes passed `cargo test --workspace --all-features --locked --offline -j 1` (39 tests), Clippy with warnings denied, formatting, documentation links and `git diff --check`, when run outside the restricted sandbox. Inside the sandbox, local loopback tests returned Winsock 10013 and pinned `protoc.exe` returned loader error 623; both were resolved for validation by running outside that boundary, without changing compiler versions or network settings.

The rebuilt Windows harness announced its service. Three consecutive 10-second browse runs each produced one candidate and repeated duplicate resolutions without `Updated` events. A 20-second browse observed service withdrawal and `unavailable` after the host stopped. Android instrumentation compilation passed with Gradle 8.14.3 and daemon Java 21.0.9. No Android device/emulator was attached, so runtime and Windows–Android LAN tests remain open. See the [diagnostic verification evidence](PL-IMP-004-DIAG-investigation-report.md) and [validation matrix](../engineering/PL-IMP-004-validation-matrix.md).

**Diagnostic verification: ACCEPTED. PL-IMP-004 cross-platform release readiness: not accepted.** PL-SEC-001 remains open, and no security or application feature was added.

## PL-IMP-004-VERIFY — historical result, superseded where noted (2026-12-04)

This is the earlier readiness check, before the corrected outside-sandbox Windows run and DIAG-VERIFY. Its test, host identification and Windows failure statements below are historical observations, not the current validation status. The recorded hosted CI results remain tied to their listed commits.

**Recommendation: NOT ACCEPTED for closure.** The evidence below does not satisfy the cross-platform and runtime acceptance criteria.

- Current local revision at review start: `d21c2927fb43b47cc1d6db2300326ad0c18453b3` on `feat/pl-imp-004-local-discovery-transport`; working tree was clean.
- Local OS registry metadata: Windows 10 Pro, display version 25H2, build 26200. This is not Windows 10 22H2 or a separately verified Windows 11 device, so no requested Windows release is claimed.
- `cargo fmt --all -- --check` and `python tools/check_doc_links.py` passed locally.
- Local `cargo check --workspace --all-features --offline` passed using cached artifacts and did not rerun the protocol build script. A forced `cargo test --workspace --all-features --offline` and Clippy invocation both failed before crate tests/lints because the pinned `protoc-bin-vendored` Windows executable could not start: Windows loader error 623, “Illegal System DLL Relocation.” The file is `protoc-bin-vendored-win32` 3.3.0 selected by the lockfile. This establishes an executable/host loader failure; it does not establish why this Windows installation reports a relocation conflict.
- Hosted Actions run [46672039818](https://github.com/bremin184/peerlink/actions/runs/46672039818) for the original implementation commit ran on Windows Server 2025 build 26100 and Ubuntu. Formatting passed on both; Clippy failed on both with two source lints corrected in the verification follow-up. Workspace tests, docs and the Linux codegen reproducibility step were skipped after Clippy failed. The dependency audit, Android PoC compile and Windows CNG PoC test passed in that run.
- Hosted Actions run [47313669677](https://github.com/bremin184/peerlink/actions/runs/47313669677) for verification commit `387eb02` passed formatting, Clippy, workspace tests and docs on both Ubuntu and hosted Windows. The 14-test `peerlink-engine` suite and 7-test protocol fixture suite passed on each OS. Rust golden protocol fixtures, including the connectivity probe fixture, passed. The Linux clean-build codegen reproducibility check passed with generated Rust SHA-256 `946f40416e94637cf4bbd26aa8f5155aa283e489da8fc8772e18deff65b0aaa3`. Android PoC compilation passed too. Hosted Windows is Windows Server 2025, not Windows 10 22H2 or Windows 11 client.
- Seven additional transport tests were added for refusal, timeout, cancellation/permit reuse, interrupted response, malformed and oversized frame rejection, inbound concurrency, and drop cleanup. They passed as part of the remote Windows and Ubuntu workspace tests. They remain **unexecuted locally** because of the protoc launch error.
- Android SDK platform tools are installed, but the local ADB daemon failed to start and reported no usable device list. No Android device/emulator tests were run. Windows 10 22H2, Windows 11, two-harness discovery, and Windows–Android LAN interoperability were not run. No CI evidence can establish multicast behavior, normal internet non-disruption or runtime resource cleanup.
- Latest Actions run [47315768830](https://github.com/bremin184/peerlink/actions/runs/47315768830) passed formatting, Clippy, workspace tests, docs and protocol codegen reproducibility on Ubuntu; formatting, Clippy, workspace tests and docs on hosted Windows; the dependency audit; Windows CNG POC tests; and Android PoC compilation. The 14-test engine suite and 7-test protocol fixture suite passed on both operating systems. Android PoC compilation passed here after a transient Maven Central HTTP 429 in run `47315004634`. Run `47315004634` also passed the Rust and audit checks but its Android job stopped before compilation due to HTTP 429. Locally, `cargo audit` could not acquire its advisory DB lock under the read-only Cargo home.

The local protoc issue is narrowed to this host: the pinned compiler was invoked successfully in hosted Windows Server 2025 and Ubuntu jobs, while the current Windows host rejects it before launch. Keep the pinned vendored compiler strategy; do not substitute an unpinned machine installation. Remote CI verifies generated Rust and reproducibility on Ubuntu; local recovery still requires an environment change or a reviewed toolchain change.

PL-SEC-001 findings remain unchanged and open. No pairing, authentication, TLS, trusted session, or application data operation was added.

## PL-IMP-004-DIAG — preliminary result, superseded by DIAG-VERIFY (2026-12-04)

The preliminary investigation correctly identified sandbox Winsock 10013 and the unordered-address selection defect, but its Rust 1455 and Gradle memory blocks were later resolved for verification outside the restricted sandbox. Those failures remain historical; see the authoritative DIAG-VERIFY section and the [full evidence report](PL-IMP-004-DIAG-investigation-report.md). No device runtime or cross-device result was obtained. PL-SEC-001 remains open; the unauthenticated-only security boundary is unchanged.

## PL-IMP-004-DEVICE-VALIDATION — historical device attempt; superseded for local Windows findings (2026-12-04)

This earlier device attempt predates the successful current-harness diagnostic runs. Its failed local probe/discovery statements are not current local Windows evidence; its Android-runtime and cross-device “not run” conclusions remain current.

**Recommendation: NOT ACCEPTED.** Required live client, Android runtime and Windows–Android LAN criteria are not demonstrated; one local Windows probe also failed.

- Repository state: branch `feat/pl-imp-004-local-discovery-transport`, HEAD `9fc7311a583d496a4c1dc9f91ba5e8aa73134a04`, matching its configured origin branch when inspected. The expected `d21c292` revision is an ancestor; subsequent commits were inspected and retained. Working tree was clean before these documentation updates. No remote changes were made.
- Corrected host identification: Windows 11 Pro 25H2, build 26200.9974. Earlier text in this report relied on a stale registry `ProductName` (`Windows 10 Pro`) and was incorrect. Windows 11 client OS validation is possible on this host; no second Windows client was available.
- Local Windows harness: current `peerlink-dev.exe` exposed the expected `host`, `discover`, and `connect` commands. Two independent local processes ran on this Windows 11 machine: host bound `0.0.0.0:45550` for 25 seconds and discovery ran for 20 seconds. Discovery printed its start message but no candidate. On a separate run, a host bound `0.0.0.0:45551` and `connect 127.0.0.1:45551` returned `peerlink-dev: network operation failed`; the host output contained no accepted-connection event. This did not pass either discovery or TCP probe/ack. Graceful shutdown, service disappearance, network-change handling and internet non-disruption were not established. No network configuration was changed. PowerShell network-profile inspection was blocked because the session could not access the CIM resource.
- Android: ADB 36.0.2 was started with elevation and listed no attached devices. No AVD was configured. The installed Android 36.1 image is not runtime evidence; emulator acceleration reported required Hyper-V and Windows Hypervisor Platform features unavailable. No physical Android device or emulator test ran. The launcher does not call the Kotlin `LocalDiscoveryAdapter`, so Android compilation is not an adapter runtime test. Device model, Android version and API level are unavailable.
- Protobuf compiler diagnosis: the extracted `protoc-bin-vendored-win32` 3.3.0 executable SHA-256 is `AB254642D458B8F307F5A2AEFD87F9F7EC426C5C1E551E68A845DC14113C0E` and it matches the executable in the pinned crate archive. PE inspection shows 32-bit PE32 with no ASLR flag. This is consistent with a possible fixed-address relocation conflict, but does not prove the root cause of Windows loader error 623 (“Illegal System DLL Relocation”). One workspace build succeeded; later direct invocation and clean schema regeneration failed, so local repeatability remains unreliable. Windows event-log access was denied and `sfc /verifyonly` required an administrator token; no protected system file was changed. Do not replace the pinned compiler with an unpinned system compiler.
- CI evidence remains as recorded above: hosted Windows Server 2025 and Ubuntu jobs passed the Rust validation; Ubuntu passed clean protocol codegen reproducibility; Android PoC compilation passed in run [47315768830](https://github.com/bremin184/peerlink/actions/runs/47315768830). Hosted Server is not a client OS, and compile/test evidence does not prove multicast or inter-device behavior.
- No physical Android device was available and no emulator was set up. No Windows–Android test was run. Thus service registration, cross-device discovery/resolution, probe/ack, malformed/unsupported messages across devices, timeouts/disconnection, network-change cleanup and normal internet operation remain unverified. The Kotlin adapter remains a proof of concept; no Rust-engine integration is claimed. PL-SEC-001 remains open. No pairing, TLS, identity verification, persistent trust, authenticated session, file transfer or clipboard work was added.

The current Windows discovery and direct loopback failures should be investigated before repeating the device matrix. After that, run the Android adapter on API 29+ hardware or a suitable emulator, then perform the full Windows–Android same-LAN procedure. The detailed [device validation procedure](../engineering/PL-IMP-004-device-validation-procedure.md) lists prerequisites, evidence to capture and test-only capabilities still missing. Keep those results separate from hosted CI and loopback tests. Do not begin pairing/authentication until the security review and its owner approval are complete.
