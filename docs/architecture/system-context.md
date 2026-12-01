# System context

## Purpose and boundary

PeerLink includes Windows and Android applications, a shared Rust engine in each app, platform adapters, bundled features and local persistent state. Optional future catalogue/cloud/relay services are outside the initial system boundary. PeerLink cannot control LAN multicast, firewalls, OS scheduling, user-selected directories or remote OS permissions.

```mermaid
flowchart LR
 U[User] --> W[PeerLink Windows app + Rust engine]
 U --> A[PeerLink Android app + Rust engine]
 W <-->|authenticated protocol over existing network| A
 W --> OSW[Windows APIs: keys, network, files, notifications]
 A --> OSA[Android APIs: Keystore, network, SAF, lifecycle]
 W <-->|optional future service; not required locally| C[(Catalogue / cloud / relay)]
 A <-->|optional future service; not required locally| C
 N[LAN / Wi-Fi / Ethernet / firewall] --- W
 N --- A
```

## Actors, dependencies and trust boundaries

The user approves pairing, feature permissions, file destination and sensitive operations. A discovered peer and LAN are untrusted. The authenticated secure session forms a boundary but does not imply permission to every feature. OS APIs are authorities for protected resources. Optional package sources and cloud services are untrusted inputs. The OS and cryptographic libraries are trusted computing base dependencies; compromised endpoints remain residual risks.

Windows and Android communicate directly when routing permits. mDNS is best-effort locator assistance, not proof of identity. QR/manual bootstrap can carry short-lived pairing data but does not itself establish trust. A future relay must preserve end-to-end authentication and local independence.

## Related

[System architecture](system-architecture.md), [threat model](../security/threat-model.md), [discovery](../connectivity/device-discovery.md).
