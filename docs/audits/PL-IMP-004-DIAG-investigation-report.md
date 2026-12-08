# PL-IMP-004-DIAG — Windows transport and discovery investigation

**Date:** 2026-12-04

**Preliminary recommendation at investigation close:** NOT ACCEPTED; superseded for the diagnostic task by the DIAG-VERIFY result below. PL-IMP-004 cross-platform readiness remains NOT ACCEPTED.

**Scope:** Windows sandbox-vs-host TCP and DNS-SD diagnostics, deterministic candidate selection, and an Android adapter instrumentation driver. No PL-IMP-005 work.

## Baseline

- Started on `feat/pl-imp-004-local-discovery-transport`, commit `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`; working tree clean.
- This revision descends from `d21c292` and includes the previously reviewed Phase 1/2 commits. No history was reset or rewritten. Current edits remain local and uncommitted because required compilation/tests did not complete. No push, merge, release or remote setting change was made.
- OS: Windows 11 Pro 25H2, build 26200.9974. The product's minimum Windows client is Windows 10 22H2 or Windows 11.
- Read the PL-IMP-004 report, validation matrix, device procedure, discovery and transport specifications, ADR-018, and the connectivity security review/threat model. PL-SEC-001 remains open.

## Findings

### Confirmed: earlier TCP failure came from the restricted agent sandbox

Reproduction used a plain .NET `TcpListener`/`TcpClient`, independent of PeerLink. In the restricted command sandbox, binding `127.0.0.1` succeeded but connecting to that listener failed with `SocketError.AccessDenied`, native Winsock code **10013**. This reproduces the generic failure observed by the old PeerLink binary without invoking its protocol, firewall, or DNS-SD.

The same local-only checks outside the sandbox passed for listeners bound to both `127.0.0.1` and `0.0.0.0`, with the client connecting to loopback. No network or security settings were changed. Therefore the observed TCP refusal was a process-boundary restriction of the diagnostic runner, not evidence of a Windows host, firewall, listener-runtime, or probe-framing defect.

The previous PeerLink error erased the operation, `ErrorKind`, and raw OS code. The engine now retains these in `NetworkError::IoFailure`; the CLI will report a failed `Connect` with its Windows code. Accept-loop failures are now emitted as bounded lifecycle events, rate-limited to one every five seconds.

### Confirmed: Windows client harness works outside the sandbox

Exact commands (run from a regular local terminal outside the restricted agent sandbox):

```powershell
.\target\debug\peerlink-dev.exe host PeerLink-DIAG-Win 45570 35
.\target\debug\peerlink-dev.exe discover 20
.\target\debug\peerlink-dev.exe connect <resolved-endpoint>:45570
```

The run used the existing pre-diagnostic harness binary. Discovery found the local service, resolved it, and the client completed probe/ack in **4.828 ms**. Host output recorded TCP accept, probe acknowledgement, and connection close. Logs contained private and virtual-interface addresses; they are intentionally redacted here. This is same-machine Windows client evidence, not an inter-device LAN test.

### Confirmed product defect: multihomed IPv4 candidate flapping

The outside-sandbox discovery log emitted a candidate and then repeated `Updated` events for the same service, cycling among private, loopback and virtual-interface addresses. `ResolvedService::get_addresses_v4()` returns an unordered set; the old browser selected its first element. The selected locator could therefore change between otherwise equivalent resolutions.

The candidate cache now chooses a deterministic address: exclude unspecified/multicast entries, then sort non-loopback before loopback, non-link-local before link-local, and finally by IPv4 octets; choose the first within the existing endpoint cap. Same-address repeats remain duplicates; a changed selection remains an explicit update. This removes hash-iteration flapping. It cannot determine which of several routed interfaces is reachable from a particular peer; production interface policy and real-LAN testing remain open.

### DNS-SD registration and browsing evidence

Inspection of pinned `mdns-sd` 0.22.0 source confirms `ServiceDaemon::register` only queues the registration request. The old host CLI printed “advertised” immediately after that call and did not read daemon monitor errors/announcement events. That wording overstated the evidence. The CLI now reports registration requested, a non-identifying socket/interface status snapshot, daemon errors, and a positive announcement event only when the library reports one for the service.

The browser now counts search-start/stop, service-found, service-resolved, removal, candidate/duplicate, invalid-record, unsupported-version, no-IPv4, capacity rejection, and expiry stages. The prior failed browse ran inside the restricted sandbox; a later outside-sandbox run found the service. TCP's sandbox denial is directly confirmed; whether that sandbox also blocked mDNS multicast on the earlier run was not independently instrumented, so that specific cause is **likely, not proven**. No Windows firewall or multicast setting was changed.

The harness uses `_peerlink._tcp.local.` for both publishing and browsing. It currently chooses an IPv4 locator; an IPv6-only resolved record is rejected and counted. The Rust listener binds IPv4 wildcard. IPv6 reachability is not claimed.

## Android instrumentation driver — status at preliminary investigation close

Added `LocalDiscoveryAdapterTest`, an Android instrumentation test which starts two adapters with different service names on the main looper. It waits for each registration and browse-start callback, observes cross-discovery/resolution and service loss, checks requested browse stop and multicast-lock release, captures platform failures, and checks for callbacks delivered after close. The adapter now reports these lifecycle events and ignores late asynchronous failures/candidate events after it closes. `start`/`close` are constrained to the main looper to keep its callback/cache state serialized.

Command:

```powershell
cd poc/android-keystore
.\gradlew.bat :app:connectedDebugAndroidTest
```

At this preliminary investigation close it was **not compiled or run**: the sandbox denied Gradle's wrapper lock-file write and the later daemon attempt could not reserve memory. This compile status was superseded by DIAG-VERIFY, which successfully compiled the instrumentation source. Runtime remains not run: ADB 36.0.2 listed no devices and no emulator was available.

The test does not start TCP listeners, exercise Android-to-Windows connectivity, force registration/resolve failures, or simulate Activity foreground/background transitions. The adapter remains a Kotlin PoC and is not connected to the Rust engine. The app currently targets SDK 35. Android's current guidance applies `ACCESS_LOCAL_NETWORK` to apps targeting API 37+; the present API-35 PoC has no permission-denial branch to test. Re-evaluate before any target-SDK increase. [Android local-network permission guidance](https://developer.android.com/privacy-and-security/local-network-permission), [NsdManager](https://developer.android.com/reference/android/net/nsd/NsdManager).

## Changes and tests added

- TCP error model preserves operation stage, `io::ErrorKind`, and raw OS code. The Windows `AccessDenied` regression checks Winsock 10013 mapping. The existing refusal/truncated-response assertions now check their precise error stages.
- Added a wildcard-bound listener-to-loopback probe/ack regression alongside existing loopback tests.
- DNS-SD candidate handling was split into deterministic cache logic. Tests cover stable multihomed address choice, deduplication, changed endpoint updates, removal, expiry, candidate capacity, wrong version, IPv6-only/no-IPv4, and diagnostic text sanitization.
- Added the Android instrumentation driver described above.
- Added registration monitor/status and browse-stage diagnostics to the development harness. No production transport, app interface, dependency, wire schema, identity or trust change was made.

## Preliminary validation record — superseded by DIAG-VERIFY below where indicated

| Check | Result |
|---|---|
| Windows .NET loopback bind/connect inside sandbox | Bind succeeded; connect denied, Winsock `AccessDenied` 10013. |
| Same Windows .NET loopback checks outside sandbox | Passed for `127.0.0.1` and `0.0.0.0` listeners. |
| Existing PeerLink host/discover/connect outside sandbox | Same-machine candidate resolved; probe/ack succeeded in 4.828 ms; host accept/ack/close observed. Repeated endpoint updates exposed address flapping. |
| Pinned `protoc.exe --version` outside sandbox | Passed: `libprotoc 36.2`; no compiler replacement or system modification. |
| `cargo fmt --all`; `cargo fmt --all -- --check` | Passed after source changes. |
| `python tools/check_doc_links.py`; `git diff --check` | Passed after documentation updates. |
| `cargo test --workspace --all-features --locked --offline -j 1` | Not completed. First run found/fixed a non-exhaustive `DaemonStatus` match; later run failed loading Tokio metadata with OS error 1455. |
| `cargo test -p peerlink-engine --lib --all-features --locked --offline -j 1` | Not completed; Tokio and `mdns-sd` artifacts failed to map with OS error 1455. |
| `cargo check -p peerlink-engine --all-features --locked --offline -j 1` | Not completed; Windows reported an allocation failure and Rust compiler stack-buffer-overrun while compiling Tokio. |
| `:app:compileDebugAndroidTestKotlin` | Not completed; Gradle daemon could not reserve its configured memory. |
| Android instrumentation runtime | Not run; no device or emulator available. |
| Windows–Android LAN, malformed cross-device frames, network changes, internet before/after | Not run. |

Prior Actions run [47319181703](https://github.com/bremin184/peerlink/actions/runs/47319181703) passed Windows/Ubuntu Rust validation, audit and Android PoC compile for pre-diagnostic commit `07411fe`. It does not validate the present local changes. The current new regression suite still needs a successful compile and run. No root cause was invented for the Rust/Gradle memory/resource failures.

## PL-IMP-004-DIAG-VERIFY — verification and evidence closure (2026-12-04)

This section supersedes the earlier “not completed” Rust/Gradle rows and open-item text above. The base commit remains `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`; verification source changes are still local and uncommitted. The worktree was already dirty at this verification task's start, so the commit condition was not met. No push, merge, release or repository-setting change occurred.

### Commands and outcomes

| Command / check | Outcome |
|---|---|
| `cargo fmt --all -- --check` | Passed. |
| `cargo test --workspace --all-features --locked --offline -j 1` | Passed outside the restricted sandbox: 39 tests passed across core (6), crypto provider (1), engine (22), protocol (7) and interop fixtures (3); no failures. |
| `cargo clippy --workspace --all-targets --all-features --locked --offline -j 1 -- -D warnings` | Passed outside the restricted sandbox, with warnings denied. |
| `python tools/check_doc_links.py` | Passed: all local Markdown and protocol-schema links resolve. |
| `git diff --check` | Passed. |
| `cargo build -p peerlink-engine --bin peerlink-dev --features dev-harness --locked --offline -j 1` | Passed outside the sandbox using pinned `protoc-bin-vendored` 3.3.0. The first build command omitted the required feature and correctly returned a feature-selection error; the corrected command passed. |
| Windows DNS-SD harness, 3 × 10-second browse runs against one local host | Each run showed one candidate event and 3–5 duplicate resolutions, with zero `Updated` events. Publisher emitted a positive daemon announcement. Addresses were redacted; no network settings changed. |
| Windows DNS-SD removal run | The host withdrew after 8 seconds while a 20-second browse continued. The browser reported `unavailable` and `service_removals=1`; one candidate and four duplicate resolutions were observed. |
| `java -version`; `gradlew.bat --version` | OpenJDK 11.0.19 was on `PATH`; Gradle wrapper launched Gradle 8.14.3 with daemon JVM Eclipse Temurin 21.0.9, Kotlin 2.0.21, Windows 11 amd64. |
| `gradlew.bat :app:compileDebugAndroidTestKotlin` | Passed: `BUILD SUCCESSFUL`, 28 actionable tasks (3 executed, 25 up-to-date). This confirms compilation only, not Android runtime behavior. |
| `adb devices -l` outside the sandbox | ADB 36.0.2 listed no attached devices. `emulator` was unavailable on `PATH`; Android instrumentation runtime was not run. |

On the restricted sandbox, the Rust suite compiled but loopback-dependent tests failed with Winsock 10013 (`PermissionDenied`), matching the previously established sandbox socket restriction. The pinned `protoc.exe` also failed there with loader error 623. Running the same workspace suite, Clippy and harness build outside that sandbox succeeded. This is evidence about the execution boundary; no Windows firewall, adapter, router, VPN, DNS or routing setting was changed.

At the resource snapshot during Android compilation, Windows reported 8,190,240 KiB visible memory, 2,063,836 KiB free physical memory, 16,573,624 KiB total virtual memory and 1,886,920 KiB free virtual memory. `C:\pagefile.sys` was allocated 8,186 MiB, with 937 MiB current and 2,348 MiB peak use. Gradle instrumentation compilation completed. Earlier OS error 1455 is consistent with paging-file pressure, but its original occurrence was not captured with a contemporaneous resource snapshot; its precise cause is therefore not established and it did not recur during this verification.

### Regression review and scope

- The Windows 10013 mapping test verifies `PermissionDenied` and raw OS code retention. The wildcard-listener-to-loopback probe, refusal, timeout, cancellation, interrupted response, malformed/oversized frames, inbound capacity and shutdown tests all passed in the workspace run.
- DNS-SD tests passed for deterministic multihomed address ordering, duplicate suppression, changed endpoint updates, removal, expiry, capacity, wrong protocol version, IPv6-only/no-IPv4 rejection, and bounded control-free diagnostic text. The candidate model exposes one `SocketAddr`, so it cannot select more than the configured per-service endpoint limit; filtering and selection are covered by the multihomed test.
- Runtime repeated browses showed no endpoint updates during equivalent repeated resolutions. A separate live stop test observed service removal. These are same-machine Windows harness observations only, not peer-to-peer LAN proof.
- The Android instrumentation test source compiled. No Android device or emulator ran it. No Windows–Android LAN interoperability, malformed cross-device frames, network-change cleanup or internet non-disruption test was performed. Existing hosted CI results remain evidence for their original commits only; no post-diagnostic CI run was started in this verification.
- No pairing, TLS, identity verification, persistent trust, authenticated sessions, file transfer, clipboard sync or application-level operation was introduced. PL-SEC-001 remains open.

**Recommendation for PL-IMP-004-DIAG-VERIFY: ACCEPTED.** The diagnostic source compiles, Rust tests and Clippy pass, Android instrumentation compiles, and current Windows DNS-SD stage behavior is reproducible. This accepts the diagnostic verification task only. **PL-IMP-004 is not accepted for cross-platform release readiness:** Android runtime and actual Windows–Android LAN evidence remain outstanding. See the [validation matrix](../engineering/PL-IMP-004-validation-matrix.md) and [device procedure](../engineering/PL-IMP-004-device-validation-procedure.md).
