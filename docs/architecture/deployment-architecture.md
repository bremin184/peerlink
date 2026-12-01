# Deployment architecture

## Proposed process model

Initial deployment is one application process per device, with the Rust engine embedded as a library. Windows uses a Rust-compatible native application shell; Android uses an Android application with Kotlin lifecycle/UI and a Rust native library via an FFI boundary. The engine runs only while hosted by the app/authorized foreground service. No always-on daemon is assumed. Standalone Windows broker/Android service would require a later ADR if lifecycle requirements demand it.

```mermaid
flowchart LR
 subgraph Windows process
 WUI[UI] --> WBR[Bridge] --> WE[Engine + Tokio runtime]
 WE --> WOS[Windows adapters]
 end
 subgraph Android process
 AUI[Kotlin UI] --> ABr[UniFFI command / event facade] --> AE[Rust engine + runtime]
 AE --> AOS[Android adapters / OS APIs]
 end
 WE <-->|TCP + TLS protocol| AE
 WE --> WDB[(SQLite)]
 AE --> ADB[(SQLite)]
```

## Platform responsibilities

Engine owns protocol/service state and can be initialized/shut down deterministically. Windows adapters provide sockets, DPAPI/CNG-backed key operations, filesystem access, notifications and optional named-pipe IPC only if process separation is approved. Android adapters provide Keystore, network/mDNS access, Storage Access Framework, clipboard/notification permission surfaces, lifecycle and foreground service integration where policy allows. Android suspension may pause work; the engine must persist/reconcile rather than promise permanent background execution.

Network sockets are outbound/inbound under user-visible firewall rules; installation must not silently alter routing, hotspot or interface configuration. Metadata resides in app-private storage with migrations. Transfer files go only to user-approved destinations.

## Installation and updates

App and engine versions ship as a compatible unit initially. Update signing/integrity is delegated to platform distribution mechanisms; protocol compatibility remains independent of UI release. Database migrations must be transactional and rollback-safe where feasible. An app update must not silently revoke trust or expose secrets.

## Related

[Windows](../platform/windows-platform-integration.md), [Android](../platform/android-platform-integration.md), [app contracts](../platform/application-interface-contracts.md).
