# Android platform integration

## Support and process/lifecycle assumptions

Android 10 / API 29 is the minimum. Windows-to-Android is the primary first-release integration and must be validated directly; Windows-to-Windows is supplemental. Kotlin owns UI, permissions, Android lifecycle and native API integration; shared Rust engine is a native library. UniFFI is recommended for a narrow generated typed bridge; the initial facade uses operation IDs, synchronous start/execute/cancel and callback events rather than exposing async Rust futures. The app cannot promise permanent background execution. Long-running user-visible operations may require a compliant foreground service and notification, subject to OS policy/permissions.

## Platform APIs

- Keys: Android Keystore-backed non-exportable key operations; validate algorithm support, hardware backing variability, backup/reset and biometric/device-lock policy.
- Network: use Android network callbacks and per-network sockets; use `NsdManager` for DNS-SD. Android 12 and earlier generally require a scoped `MulticastLock` for multicast receive; newer releases manage multicast differently. Recheck API-specific behavior, acquire only while actively discovering in foreground, and release on stop/suspend. Android 17/API 37 requires local-network access permission for broad LAN access when targeting that platform; show a useful denied state and evaluate a system-mediated picker only if it supports the required peer workflow.
- Files: use Storage Access Framework URIs/permission grants; never assume broad filesystem paths. Engine accepts opaque adapter grants, not raw arbitrary peer paths.
- Clipboard/notifications: obey current OS access and consent limits; show unavailable vs denied; never work around OS restrictions.
- Background: checkpoint when possible, use permitted foreground execution for user-visible active transfer if approved; otherwise pause and reconcile on resume. Respect battery optimization and process death.

## Rust bridge requirements

Bridge owns native library lifetime, maps commands/events/errors, dispatches callbacks on declared thread, bounds event queues, propagates cancellation and prevents callbacks after teardown. No Android UI or Java object crosses wire protocol. Kotlin process recreation restarts engine and queries durable state. UniFFI/JNI selection and supported async patterns remain Proposed until a small interoperability proof validates ABI, errors, callbacks and release packaging; no code is part of this phase.

## Packaging and validation

Package native ABI libraries for supported architectures, sign release bundles and test upgrades/migrations. Instrumented tests cover API floors, OEM lifecycle variance, mDNS permission, Keystore, SAF revocation, app suspension, foreground service policy and low-memory termination.

## Related

[Deployment](../architecture/deployment-architecture.md), [application contract](application-interface-contracts.md), ADR-06/07/17.

## Minimum-version caveats

Android 10 provides TLS 1.3 and scoped storage, but OEM security-update support varies; the minimum API is compatibility floor, not a promise that each device receives current patches. Background execution and clipboard access are constrained by Android. A transfer may pause when the app is suspended and resume after process restart only after state and SAF URI grants are revalidated. Targeting Android 17/API 37 introduces local-network access permission requirements; document the permission rationale and denied behavior for that target.

References: [Android 10 features](https://developer.android.com/about/versions/10/highlights), [Android NSD guide](https://developer.android.com/develop/connectivity/wifi/use-nsd), [local-network permission](https://developer.android.com/privacy-and-security/local-network-permission), [Android Keystore](https://developer.android.com/privacy-and-security/keystore).
# PL-IMP-004 discovery proof status

The Android PoC now contains `LocalDiscoveryAdapter.kt`, a native `NsdManager` register/browse/resolve/loss adapter with bounded candidate tracking and explicit cleanup. It holds a Wi-Fi multicast lock only while its discovery window is active. The PoC manifest declares `INTERNET` and `CHANGE_WIFI_MULTICAST_STATE`.

This source is not wired to a production Android app or Rust bridge, and no Android runtime LAN test has passed. Android 17 targeting requires a local-network permission or the system-mediated NSD picker path; revisit before raising target SDK. See [local discovery implementation](../connectivity/local-discovery-implementation.md) and the [validation matrix](../engineering/PL-IMP-004-validation-matrix.md).
