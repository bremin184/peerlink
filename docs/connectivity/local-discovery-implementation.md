# PL-IMP-004 — Local discovery implementation

**Status:** Development-harness discovery implemented; production Windows integration and Android/Rust-engine integration remain incomplete.
**Security boundary:** DNS-SD records are attacker-controlled routing hints. They never establish identity, trust, pairing or authorization.

## Desktop Rust harness

The `peerlink-engine` crate's `mdns_discovery` module is compiled only with `dev-harness` on non-Android targets. It uses `mdns-sd` 0.22.0, a safe-Rust DNS-SD library that supports Windows and Linux/macOS and uses its own bounded-scope daemon thread. This gives developers a real mDNS advertisement and browser from the shared engine crate. It is a harness adapter; the accepted ADR-018 production decision remains Windows Win32 DNS-SD and Android `NsdManager` behind the discovery port. This phase does not silently replace the Windows native adapter decision.

The service type is `_peerlink._tcp.local.`. TXT metadata contains only `version=1`; SRV/A records carry the TCP port and locator. There is no DeviceId, device name beyond the user-supplied short service instance label, trust, capability or application data. The mDNS library resolves an advertisement's addresses; the initial CLI adapter consumes IPv4 candidates. IPv6 endpoint selection and interface policy need platform integration work.

The browser:

- Ignores records without the expected version, valid port, resolved address or bounded service name.
- Keeps at most 64 resolved service instances and at most eight candidate addresses per record.
- Merges repeated resolutions by full service name and emits discovered, updated, unavailable and expired lifecycle events.
- Expires observations after 120 seconds using `Instant`, not wall-clock time.
- Removes terminal/display control characters from service labels before printing.
- Stops its browse and daemon when closed; the host unregisters its advertisement and shuts down the daemon.

The harness chooses an IPv4 endpoint deterministically when a resolved service contains multiple addresses: usable non-loopback, non-link-local addresses are preferred, with octet ordering as the stable tie-breaker; loopback/link-local remain fallbacks. This avoids random candidate `Updated` events from `HashSet` iteration. It does not infer which interface is reachable by a remote peer, and remains IPv4-only. Browse counters expose search, found, resolved, filtered, duplicate, removal and expiry stages. Publisher output distinguishes a queued registration request from the daemon's later announcement event; socket/interface status is only a setup snapshot, not delivery proof.

These checks constrain PeerLink's candidate state. The DNS-SD dependency processes network packets before that state is built; review its parser/limits and exercise it on supported Windows versions before adopting it in the production app.

## Android adapter proof

`poc/android-keystore/app/src/main/java/com/peerlink/cryptopoc/LocalDiscoveryAdapter.kt` demonstrates native `NsdManager` registration, browse, resolve, update, loss and cleanup for Android API 29+. It limits resolved candidates to 64, active resolutions to 64, addresses to eight, checks service type/version/port/name, and reports platform failures by stage. A `WifiManager.MulticastLock` is held only for the explicit discovery window and released by `close()`; the manifest declares only `INTERNET` and `CHANGE_WIFI_MULTICAST_STATE` for this PoC.

The proof is not connected to a production Android application or Rust bridge, and no emulator or physical-device network test has been completed. The launcher remains a cryptography PoC. An Android instrumentation test starts two adapters to observe registration, browse/resolution, service loss and close cleanup. Its Kotlin test source compiled successfully with `:app:compileDebugAndroidTestKotlin` on 2026-12-04; it has not been run on an Android device or emulator. The app currently targets SDK 35. Android 17 / API 37 requires `ACCESS_LOCAL_NETWORK` for apps targeting API 37 or later; do not add/request that permission for the current API-35 target. Before raising target SDK, choose a system service picker or an explicit runtime permission flow. Multicast reception requirements vary by Android version and T extension; current NsdManager guidance says foreground reception is automatically managed starting at Android 13 T extension 7. See [Android local-network permission](https://developer.android.com/privacy-and-security/local-network-permission) and [NsdManager](https://developer.android.com/reference/android/net/nsd/NsdManager).

## Network changes and limits

DNS-SD is best-effort and may be blocked by guest Wi-Fi isolation, VPN policy, firewall rules, disabled multicast or interface changes. It does not need internet access. A missing advertisement means “not currently observed,” not proof that a device is offline. No hotspot, route, adapter, DNS or firewall setting is modified. Manual literal TCP endpoints remain available in the development harness when multicast is unavailable.

## Related

[ADR-018](../decisions/ADR-018-local-discovery.md), [unauthenticated transport](unauthenticated-transport.md), [resource limits](network-resource-limits.md), and the [PL-SEC-001 review branch package](https://github.com/bremin184/peerlink/blob/security/pl-sec-001-independent-review/docs/security/PL-SEC-001-independent-security-review.md).
