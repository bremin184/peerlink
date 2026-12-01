# Glossary

| Term | Definition |
|---|---|
| Device identity | Cryptographic identifier and public-key material representing a PeerLink installation; not proof of user trust. |
| Device ID | Stable, non-secret identifier derived from a canonical public identity representation. Exact derivation is security-review pending. |
| Discovery result | Unauthenticated, time-limited claim that an endpoint may represent a PeerLink device. |
| Pairing | User-mediated initial protocol that verifies peer identity and establishes a persistent trust record. |
| Pairing credential | Short-lived, single-use bootstrap material used only during pairing; distinct from long-term private identity keys. |
| Trust | Local authorization record that a verified device may attempt authenticated sessions and specific capabilities. |
| Reachability | Recent ability to contact a candidate endpoint; can change without changing trust. |
| Endpoint | Network locator and transport parameters for contacting a peer; not an identity. |
| Transport | Mechanism carrying bytes between peers (initially TCP); discovery may use a different mechanism. |
| Connection | Live transport channel between endpoints before/while protocol authentication completes. |
| Session | Authenticated, negotiated logical relationship over a connection, with capabilities and authorized feature operations. |
| Initiator / listener | Per-attempt roles for opening/accepting a transport; neither is a permanent client/server identity. |
| Capability | Named, versioned operation set advertised by a peer; advertisement alone does not grant permission. |
| Feature module | Bundled or optional user-facing capability consuming shared engine services and permissions. |
| Control plane | Bounded protocol messages for handshake, authorization, requests, events and transfer control. |
| Data plane | Bounded streaming payload path for file/content bytes. |
| Pairing proof | User-verifiable values bound to the authenticated key exchange; exact ceremony pending review. |
| Revocation | Local removal/disablement of trust, immediately preventing future local authorization and closing active sessions. |
| Transfer task | Durable user-level request to send/receive content, with progress, cancellation and recovery state. |
| Transfer chunk | Bounded sequence of bytes with offset and integrity context; not necessarily a protocol message per disk block. |
| Platform adapter | OS-specific implementation of engine ports for keys, networking, storage, lifecycle, UI bridge or notifications. |
| Engine | UI-independent shared Rust services, domain model and infrastructure orchestration. |
| Extension | Separately packaged optional capability; package separation alone does not imply execution isolation. |
| Cloud extension | Optional future remote service; never required for local core flows. |

Use these meanings consistently. See [identity and pairing](../connectivity/identity-and-pairing.md), [domain model](../engine/domain-model-and-state-machines.md).
