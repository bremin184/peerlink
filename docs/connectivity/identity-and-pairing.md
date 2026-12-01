# Identity and pairing

**Disposition:** PL-IMP-002 reconciles the bootstrap and key-storage descriptions as an engineering proposal. It is not security-validated and is not an implementation approval. Trusted pairing/session code remains blocked on independent review and platform proof. See the complete [connectivity security design review](../security/connectivity-security-design-review.md).

## Device identity

Each installation uses a P-256 ECDSA/SHA-256 signing identity. `DeviceId = SHA-256("PeerLink DeviceId v1" || DER(SubjectPublicKeyInfo))`. Validate the certificate and key profile, derive DeviceId from canonical DER SPKI, and compare it with the claimed value. Names and endpoints are not identity. Certificate renewal with the same public key does not change DeviceId; a new key does.

The certificate is a self-signed X.509 leaf used as a public-key container and TLS identity, not a CA trust chain. TLS key-possession proof, QR pin (when present), transcript proof and local trust checks have separate jobs. No part of the certificate or QR independently establishes user consent.

The selected key-storage direction is an OS signing operation with private-key export disabled. On Windows, use persisted CNG P-256 ECDSA keys and `NCryptSignHash`, preferring a verified TPM-backed provider if available. On Android, generate the P-256 signing key in Android Keystore and use its sign operation; StrongBox is preferred when supported, TEE/software provider level must be recorded separately. Do not describe DPAPI/Keystore-wrapped PKCS#8 that is unwrapped into process memory as non-exportable. There is no silent process-memory fallback. See [key-storage guarantees and limitations](../security/connectivity-security-design-review.md#platform-key-protection-decision), ADR-022.

## QR bootstrap

QR is RFC 8949 core deterministic CBOR with a closed, size-bounded map: profile version, 32-byte DeviceId, public DER certificate, random 16-byte pairing ID, issued/expiry times, and optional bounded direct endpoint hints. The existing five-minute validity proposal is retained. The presenter uses a monotonic active-attempt deadline; wall-clock times aid the scanner and display but do not keep an attempt active after presenter expiry. The ID is invalidated on success, cancellation, expiry or identity change and does not authorize any operation by itself.

QR contains no ephemeral key, private key, bearer secret, TLS exporter, rendezvous credential, identity seed, label or feature grant. TLS 1.3 creates ephemeral key shares during the live handshake. Optional IP/port hints are untrusted routing only; no cloud rendezvous service is needed. If multicast discovery and endpoint hints are unavailable, manual endpoint entry may be offered, otherwise pairing is unavailable for that network path.

The scanner checks the payload schema and bounds, recomputes DeviceId from the certificate SPKI, and checks the expiry window. The live peer proves possession of the private key in TLS and the signed transcript. Replacing the entire QR with a different self-consistent identity cannot be prevented by the self-signed certificate alone; both devices must display and compare the same SAS and users must confirm the displayed intended peer. A transparent relay may extend distance or deny service; the protocol does not prove physical proximity.

## Pairing authentication and confirmation

The recommended sequence is:

1. Exchange fresh 32-byte ClientHello/ServerHello nonces and select a supported protocol/security profile. Pairing ClientHello carries the active `pairing_id`; ServerHello must echo it. Routine sessions use an empty pairing ID.
2. Use TLS 1.3 only. The initiator pins the QR identity when scanned. In no-QR fallback the received identity remains untrusted until the full two-sided ceremony finishes. TLS proves possession of the presented certificate key but does not itself create trust.
3. Obtain the RFC 9266 `tls-exporter` channel binding with label `EXPORTER-Channel-Binding`, empty context and 32-byte output. It is public binding data, never an encryption key. It may be used by only one authentication mechanism instance on that TLS connection; close the pairing channel when the pairing protocol completes.
4. Build a fixed deterministic-CBOR transcript with explicit initiator/responder order, both DeviceIds, both hello nonces, pairing ID or explicit empty value, selected version/profile, negotiated capabilities/limits and exporter bytes. Each side signs the domain-separated transcript digest using the identity key. The peer checks certificate/SPKI/DeviceId, expected QR/trusted pin, signature, roles, version and pairing binding.
5. Both displays render the transcript-derived 20-bit check using RFC 6189's four-character `B32` alphabet. PeerLink borrows only the rendering; it is not ZRTP and does not claim RFC 6189 protocol conformance. The code is a human comparison check, not a key or authorization credential. Three mismatches trigger a cooldown, as previously proposed.
6. Each user confirms the intended peer and matching code. Each device commits its own trust only after the cryptographic proof and both confirmations are received and bound to the active pairing ID/transcript. Any mismatch, one-sided approval, expiry, cancel, invalid signature, unsupported profile/version or restart before completion fails closed and requires a new ceremony.
7. Close the pairing connection. Routine connection uses a new TLS 1.3 connection that checks the exact locally trusted DeviceId/key. Trust is separate from feature authorization; every operation still requires a local grant and policy decision.

RFC 8446 notes standard TLS exporters do not include the client's certificate in their exporter context. PeerLink therefore places both explicit DeviceIds in its signed application transcript and uses the TLS certificate proof separately. This is a custom composition requiring independent review, not an automatic guarantee from TLS or the exporter standard.

## Routine reconnect, trust change and recovery

Routine reconnect verifies the exact trusted DeviceId/key and fresh TLS handshake. No QR or SAS is shown again. A changed key is rejected; no automatic key replacement or downgrade is allowed. Rotation requires a reviewed continuity ceremony signed by old and new keys plus user confirmation. If the old key is unavailable, the peer becomes a new identity and must be paired again. Local revocation immediately closes sessions and blocks new admission; an offline peer receives the revocation only when it next receives an authenticated update or the user revokes it locally.

No private-key backup is proposed. If OS key material is deleted, becomes unavailable after restore, or the device is replaced, the user creates a new identity and re-pairs. Backing up a trust database cannot recreate the private signing capability.

## Required checks before implementation

Independent specialist review must examine QR substitution/relay limits, the complete deterministic transcript, TLS client-auth/exporter behavior, certificate profile, signature encoding across CNG/Android/Rustls, SAS comparison UX, retry/expiry/race state, crash-consistent trust persistence, and key/provider assurance claims. Required tests and remaining review questions are listed in the [security design package](../security/connectivity-security-design-review.md). No security review is claimed complete.

## Related

[Discovery](device-discovery.md), [protocol](communication-protocol.md), [security architecture](../security/security-architecture.md), [threat model](../security/threat-model.md), ADR-014–017/022, [security design review](../security/connectivity-security-design-review.md).
