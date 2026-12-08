# PL-IMP-004 — Device and LAN Validation Procedure

**Status:** Prepared; no physical Android or cross-device LAN run has been completed. A Windows same-machine harness follow-up and Android instrumentation compilation completed on 2026-12-04; details are in the [validation matrix](PL-IMP-004-validation-matrix.md). This procedure does not imply a device or LAN pass.

## Scope and prerequisites

This validates unauthenticated DNS-SD discovery and one bounded TCP connectivity probe only. Candidates remain untrusted. Do not pair devices, enable TLS/trust, or send application data. Do not change firewall, router, VPN, adapter, DNS or route settings during a run. Stop if the network owner does not permit local multicast/probes.

Use a Windows 10 22H2 or Windows 11 client and a physical Android device running API 29+, both on the same permitted Wi-Fi/LAN without guest isolation. Record exact OS/build, Android model/version/API, network type, VPN state and whether multicast is allowed. Keep internet access available and record whether ordinary browsing works before and after.

Run Windows socket/mDNS checks in an ordinary local terminal with local-network access. The Codex restricted command sandbox denies client connects (see matrix); its result must not be treated as a Windows host failure. The rebuilt current harness has now announced its service; three repeated browses each observed one candidate, repeated duplicate resolutions and no endpoint updates, and a separate run observed service removal after host shutdown. This remains same-machine Windows evidence only. The Android instrumentation driver now invokes two `LocalDiscoveryAdapter` instances in one process and compiled successfully on 2026-12-04. Its source is `poc/android-keystore/app/src/androidTest/java/com/peerlink/cryptopoc/LocalDiscoveryAdapterTest.kt`; compilation alone is not device runtime validation.

## Windows client local checks

Build the pinned workspace from a clean checkout using the repository's documented toolchain. Preserve the pinned `protoc-bin-vendored` version. Record build output and `peerlink-dev help`.

In separate terminals on one Windows client, start:

```powershell
.\target\debug\peerlink-dev.exe host PeerLink-Validation-Win 45550 180
```

```powershell
.\target\debug\peerlink-dev.exe discover 120
```

Expected evidence: discovery reports the named candidate with a resolved endpoint; host reports an accepted connection and successful probe acknowledgement after connecting to that exact endpoint:

```powershell
.\target\debug\peerlink-dev.exe connect <discovered-ip>:45550
```

Stop the host normally and keep discovery running long enough to record `unavailable` or expiry. Capture timestamps and redacted stdout/stderr from both processes. A same-machine run checks Windows client behavior only; it is not LAN or cross-device evidence. Repeat with two separate Windows client machines for Windows-to-Windows LAN evidence.

## Android adapter checks

Build the Android PoC and instrumentation sources using its pinned Gradle wrapper; record the APK/build variant. Instrumentation source compilation passed on 2026-12-04 with Gradle 8.14.3 and daemon Java 21.0.9 via `:app:compileDebugAndroidTestKotlin`. No Android device was connected, so runtime remains unverified. With an API 29+ device or emulator attached, run from `poc/android-keystore`:

```powershell
.\gradlew.bat :app:connectedDebugAndroidTest
```

The focused `LocalDiscoveryAdapterTest` starts two distinct services and browsers in one process, waits for both registration and browse callbacks, resolves each peer's service, closes one adapter and checks service loss at the other. It records whether the callback was an initial candidate or an update, both multicast-lock transitions, failure callbacks, stop requests, and any callbacks after close. The two advertised ports are test labels only; the test does not start TCP listeners and proves no TCP reachability. A single-device test does not establish Windows–Android LAN interoperability.

The driver does not yet force registration/resolution failures or simulate foreground/background Activity transitions. Those remain untested. The adapter's `start` and `close` methods require the main looper; its current owner does not integrate Android lifecycle transitions. A callback failure during tests is a failure, not a pass. No device result is claimed until this test has actually run on device/emulator. Emulator observations are Android runtime evidence only, never Windows–Android LAN evidence.

Permission expectations must follow the app's configured `targetSdkVersion` (currently 35), not only the device API. Android 17/API 37 enforces `ACCESS_LOCAL_NETWORK` for apps targeting API 37 or later; legacy targets below 37 retain implicit access for now. Do not request that permission in this API-35 PoC or claim a denial path is covered. Revisit this before increasing target SDK, choosing between a user-selected system service picker and an explicit local-network permission flow. See [Android local-network permission guidance](https://developer.android.com/privacy-and-security/local-network-permission) and the [NsdManager reference](https://developer.android.com/reference/android/net/nsd/NsdManager). Multicast-lock behavior also differs: Android's NsdManager guide says manual lock acquisition is needed through Android 12 and Android 13 before T extension 7; foreground multicast reception is automatically managed starting at that extension. The test verifies the adapter releases any lock it acquired, not that every OS version requires one.

## Windows–Android same-LAN checks

After the individual platform prerequisites pass, place both devices on the same non-isolated local network. Record network name privately in local notes if needed; redact SSIDs, public IPs, MACs, device names and usernames from committed logs. Keep internet connectivity available and do not alter network configuration.

1. Start host and discovery on Windows; register and browse from Android. Then reverse host/discovery roles if the Android test driver supports a TCP probe server.
2. Record each advertisement, resolved endpoint and endpoint family. Resolve both directions. A candidate or endpoint alone is not a success.
3. Probe the resolved address in each supported direction. Record matching host accept/probe-ack and client success/close evidence. The Android PoC currently implements discovery only; Android-originated TCP probe hosting/client capability is not present, so that direction requires an approved driver or implementation before it can be claimed.
4. Exercise malformed and unsupported protocol frames against the probe listener with a dedicated test client; verify the listener closes without an application response. The current CLI has no malformed-frame sender, so add/use a reviewed test-only client. Do not handcraft undocumented wire bytes or count the unit tests as live LAN evidence.
5. Exercise refusal, connection timeout, interruption, host shutdown and service loss. Change Wi-Fi/AP or interface only when permitted and record stale-candidate removal time. Do not induce disruptive changes on a shared network.
6. Check ordinary internet access before and after; record any change. Inspect network configuration before/after and confirm PeerLink did not modify it.
7. Close both applications normally. Confirm the service disappears, discovery stops and Android multicast lock is released. Keep sensitive identifiers out of shared logs.

For every test, record date/time and timezone, exact commands/builds, device and OS details, pass/fail/not-run, observed output, elapsed time, and redacted logs. Classify evidence separately as CI, local Windows, Android runtime, Windows–Android LAN, or security review. A failed, blocked or unrun check stays open; do not convert it to a pass based on inference.

## Related documents

[Implementation report](../audits/PL-IMP-004-implementation-report.md), [validation matrix](PL-IMP-004-validation-matrix.md), [local discovery design](../connectivity/local-discovery-implementation.md), [unauthenticated transport](../connectivity/unauthenticated-transport.md), and [ADR-018](../decisions/ADR-018-local-discovery.md). PL-SEC-001 remains open.
