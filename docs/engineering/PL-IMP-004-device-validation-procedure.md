# PL-IMP-004 — Device and LAN Validation Procedure

**Status:** Prepared; not yet completed on physical devices. Record every run in [the validation matrix](PL-IMP-004-validation-matrix.md). This procedure does not imply a pass.

## Scope and prerequisites

This validates unauthenticated DNS-SD discovery and one bounded TCP connectivity probe only. Candidates remain untrusted. Do not pair devices, enable TLS/trust, or send application data. Do not change firewall, router, VPN, adapter, DNS or route settings during a run. Stop if the network owner does not permit local multicast/probes.

Use a Windows 10 22H2 or Windows 11 client and a physical Android device running API 29+, both on the same permitted Wi-Fi/LAN without guest isolation. Record exact OS/build, Android model/version/API, network type, VPN state and whether multicast is allowed. Keep internet access available and record whether ordinary browsing works before and after.

The current repository can run the Windows `peerlink-dev` harness, but the 2026-12-04 attempt failed local discovery and direct loopback probing (see matrix). Resolve those failures before treating a later run as a pass. The Android Kotlin `LocalDiscoveryAdapter` is not called by the PoC launcher; an instrumentation/debug driver that invokes this adapter and reports callbacks is a prerequisite for Android runtime checks. Do not count APK compilation as runtime validation.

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

Build the Android PoC using its pinned Gradle wrapper and record the APK/build variant. Install the debug driver on the selected device. During a user-visible discovery window, exercise registration and browsing; record callback outcomes for registration, discovery, resolution, duplicate/update, service loss, permission denial, multicast lock acquisition/release, close, and foreground/background lifecycle. Verify the lock is released and callbacks stop after close. Repeat with permission allowed and denied where the OS provides a relevant runtime permission. Record all permission prompts and the user's choice.

The current PoC has no such driver, and Android API 29+ releases differ in permission behavior. Implement a narrowly scoped test driver/instrumentation case before attempting this section. Do not add this test hook to the production product surface without a separate design decision. No device result is claimed until the callbacks and cleanup are observed on device/emulator. Emulator observations are Android runtime evidence only, never Windows–Android LAN evidence.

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
