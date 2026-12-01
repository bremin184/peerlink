# Connectivity security design review package

**Status:** PL-IMP-002 engineering proposal. **Independent security review: pending.** PL-SEC-001 has added an internal adversarial assessment; it does not satisfy independent review or change this gate.
**Implementation status:** Documentation only. No TLS, identity signing, pairing, trust persistence or production key storage is implemented.

## Decision summary

Use the existing P-256 ECDSA identity and TLS 1.3 proposal with an explicit pairing transcript and two-sided human comparison. Resolve the bootstrap conflict as follows: a QR carries public identity and one short-lived pairing identifier, optionally with untrusted direct endpoint hints; it carries no ephemeral key or bearer secret. TLS 1.3 performs fresh ephemeral key exchange. Resolve the key-storage conflict by preferring OS signing operations that keep private key bytes out of the PeerLink process. Hardware backing is reported separately from API-level non-exportability. Do not fall back silently to decrypting PKCS#8 into process memory.

This is a coherent design recommendation, not proof that the cryptographic composition is safe. The independent reviewer must examine the complete protocol, provider behavior and code before production pairing or authenticated session implementation.

See the [PL-SEC-001 internal review](PL-SEC-001-independent-security-review.md), [findings register](PL-SEC-001-findings-register.md), [state model](PL-SEC-001-protocol-state-model.md), [acceptance matrix](PL-SEC-001-security-acceptance-matrix.md), [owner decisions](PL-SEC-001-owner-decisions.md) and [completion report](PL-SEC-001-completion-report.md). Those records preserve this proposal and explicitly mark independent review incomplete.

## Bootstrap payload and pairing flow

QR payload uses [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.html) core deterministic CBOR with a closed map, duplicate-key rejection and definite lengths. Proposed fields:

| Field | Meaning |
|---|---|
| `profile_version` | Exact bootstrap profile identifier, initially `peerlink-pairing-v1`. Unknown profiles fail closed. |
| `device_id` | 32-byte stable ID derived from the presented P-256 SPKI. |
| `certificate_der` | Public self-signed X.509 leaf certificate; bounded by a small parser limit. |
| `pairing_id` | 16 random bytes; an opaque attempt handle, **not a secret or authorization token**. |
| `issued_at` / `expires_at` | UTC timestamps for user-visible validity and scanner-side stale checks. Existing proposal uses a five-minute validity window. |
| `endpoint_hints` | Optional bounded IP/port hints for direct connection. Hints are attacker-controlled and never proof of identity. |

No long-term private key, ephemeral private/public key, TLS traffic secret, exporter value, authentication token, user label, file path, rendezvous credential, or feature grant is encoded. Device names are mutable and omitted. The stable DeviceId/certificate can correlate the installation across scans, so QR display and diagnostics must treat it as sensitive personal/device metadata.

The presenter keeps the active pairing ID in memory and starts a monotonic five-minute deadline when it displays the QR. Wall-clock timestamps are not authoritative for the presenter's expiry. The ID is invalidated after success, local cancel, expiry, or identity change. A failed attempt does not let a network peer reset the deadline; retries and concurrent attempts are bounded. A replayed QR cannot complete after the active state is gone. There is no globally trusted clock or remote revocation service assumed.

The scanner validates payload shape/size/profile, derives DeviceId from the certificate SPKI and compares it to the payload, and checks the validity window. It then connects using a selected discovered endpoint or optional endpoint hint. The TLS peer must prove possession of the matching private key. The QR itself has no external signature authority: an attacker can replace the entire QR with another internally consistent certificate/ID pair. The user interface must show the peer identity and require both users to compare the same live SAS before approving. A QR is neither trust nor consent.

Endpoint hints are optional, direct routing hints only; no rendezvous service is required. If multicast discovery is unavailable and no hint is present, the user may enter a local endpoint through an explicit UI, or pairing is unavailable in that network condition. The system must not silently introduce a cloud rendezvous service. A relay may forward encrypted bytes or cause denial of service; it cannot alter the end-to-end TLS channel undetected. The protocol cannot prove physical proximity or stop a transparent relay from extending distance. Users must confirm the displayed peer is the intended nearby device. QR replacement that tricks a user into approving the wrong named peer remains a user-intent risk, not something an embedded self-signed certificate can cryptographically prevent.

## Authentication and transcript binding

1. Discovery supplies only an expiring candidate. It is not identity or trust.
2. Establish TLS 1.3 only. The TLS certificate contains the P-256 ECDSA public identity. For a QR attempt, the scanner pins the expected DeviceId/SPKI from the QR. During unpaired fallback, a certificate may be parsed as a candidate identity but is not marked trusted. In both modes, reject certificate/key/profile mismatch and require TLS CertificateVerify proof of private-key possession.
3. Inside TLS, exchange ClientHello/ServerHello with fresh 32-byte nonces, version/profile ranges and bounded resource ceilings. For pairing, ClientHello carries the 16-byte pairing ID and ServerHello must echo it; routine sessions carry an empty ID. The fields were added to schema tags 8 in PL-IMP-002. IdentityProof field 3 is reserved because the duplicate nonce was unnecessary; freshness is already in both hello messages.
4. Both sides derive the [RFC 9266](https://www.rfc-editor.org/rfc/rfc9266.html) `tls-exporter` channel binding using label `EXPORTER-Channel-Binding`, empty context and 32-byte output. It is public channel-binding data, not an encryption key. Only one authentication protocol instance may use this binding on a TLS connection; close that pairing connection when the pairing protocol completes.
5. Construct a deterministic CBOR transcript with a fixed schema and domain string `PeerLink-Auth-Transcript-v1`. Include initiator/responder role order, both DeviceIds, both ClientHello/ServerHello nonces, pairing ID (or an explicit empty value for routine authentication), selected protocol version/profile, negotiated limits/capabilities in sorted order, and the 32-byte TLS exporter. Reject duplicate, missing, oversized or unknown critical transcript fields. Do not sign raw protobuf serialization: Protocol Buffers does not promise canonical field order.
6. Each endpoint signs the same transcript digest with its long-term P-256 ECDSA key via `IdentityProof`. The peer verifies the signature using the certificate key, recomputes SPKI-derived DeviceId, checks QR pin/existing trusted key as applicable, verifies transcript role symmetry and pairing/profile/version binding, then compares the two-sided SAS.
7. Derive a 32-bit `sasvalue` as the most significant 32 bits of SHA-256 over domain-separated transcript digest input. Display the leftmost 20 bits using [RFC 6189](https://www.rfc-editor.org/rfc/rfc6189.html)'s four-character `B32` rendering alphabet. This borrows the SAS rendering only; PeerLink does **not** implement ZRTP or claim RFC 6189 protocol conformance. The displayed comparison is a 20-bit human check, not a key, signature, identity, or authorization credential.
8. Both users must confirm the same displayed value and intended device identity. `PairingDecision` is bound to the pairing ID and transcript digest. Each side records local trust only after it has verified both signatures, both local and remote confirmations, the active pairing ID and the matching transcript. If either side declines, times out, mismatches or loses state, it stores no trust and closes the channel. Crash/retry recovery starts a new pairing; it never resumes approval from partially persisted state.
9. Close the pairing TLS connection. Routine operation begins on a new TLS 1.3 connection, verifies the peer against the locally stored exact DeviceId/key, then creates an authenticated session. Trust does not grant feature permissions; every operation passes local authorization.

[RFC 8446](https://www.rfc-editor.org/rfc/rfc8446.html) notes that the standard exporter context does not include the client's certificate; a future exporter definition may be needed when an application needs that property. Here the PeerLink signed transcript explicitly includes both ordered DeviceIds and the per-connection exporter, and TLS itself verifies the presented certificate keys. This composition is a custom protocol profile and is a mandatory focus for independent cryptographic review; it must not be treated as automatically validated by using standards-based pieces.

## Identity, trust, revocation and recovery

Keep `DeviceId = SHA-256("PeerLink DeviceId v1" || DER(SubjectPublicKeyInfo))`. Validate P-256 curve, ECDSA/SHA-256 certificate key agreement and bounded certificate parsing. Certificate subject text and endpoint do not define the device. A changed key produces a new DeviceId unless an explicit, reviewed rotation ceremony proves continuity.

Trust is a local record created only after completed pairing. Mutual TLS authentication proves key possession and identity; trust lookup decides whether routine session admission is allowed; an independent authorization policy gates each feature/operation. Do not infer permissions from trust or negotiated capability advertisements. Revocation immediately stops local admission and closes local sessions. Remote revocation is propagated when a channel exists but cannot take effect on an offline peer until it receives the update; this limitation is disclosed.

If an old key is available, a proposed rotation record must bind old/new DeviceIds, purpose, freshness and profile, be signed by both old and new keys, and still require user-visible confirmation at both endpoints. If the old key is lost, the new key is a new device identity and must be paired again; do not silently replace the old trusted key. There is no default private-key backup. Loss, application restore without the OS key, account reset or device replacement can require re-pairing. Trust-record backup/recovery does not restore the ability to authenticate without the private key.

## Platform key protection decision

| Protection class | Meaning | PeerLink recommendation / limitation |
|---|---|---|
| Non-exportable key | Key provider does not permit exporting private-key bytes to the app. Provider operations can still be invoked by a compromised app. | Preferred API-level contract. Do not call an encrypted blob “non-exportable” if the app unwraps it. |
| Encrypted key blob | Encrypted at rest, but decrypted/imported into app memory to sign. | Weaker rejected default. DPAPI/Keystore wrapping of PKCS#8 has this property. It exposes key bytes to process-memory compromise and must never be reported as non-exportable. Do not silently downgrade to this path. |
| Hardware-backed key | Private key operation occurs in TPM/TEE/secure element/StrongBox, with hardware-specific isolation guarantees. | Prefer when available and verified; hardware backing is a separate assurance field and must be reported from provider evidence. Performance, availability and API support vary. |
| Software-backed protected key | Provider keeps the key outside ordinary app-managed storage/API, but the provider is software-based and shares the host OS security boundary. | Acceptable baseline only if the provider enforces no private-key export; it does not resist a compromised OS/provider. Record as software-backed, never hardware-backed. |

**Windows proposal:** Generate a persisted P-256 ECDSA key in a CNG Key Storage Provider under the current user. Set no export/archiving policy flags and verify the provider refuses export. Use `NCryptSignHash` for signing. The [Microsoft Software KSP](https://learn.microsoft.com/en-us/windows/win32/seccertenroll/cng-key-storage-providers) is software-backed; the Microsoft Platform Crypto Provider may use TPM hardware when available. Query/record provider implementation and actual hardware capability. Never export PKCS#8 or unwrap a DPAPI blob in the Rust process as a silent fallback. If the selected CNG provider cannot create/use the required key, fail identity initialization and report the provider limitation.

**Android proposal:** Generate an EC P-256 signing key directly in [Android Keystore](https://developer.android.com/privacy-and-security/keystore) with signing-only purposes and SHA-256. Pass an opaque alias/reference to the Rust service; route signing to the Keystore API and never export key bytes. Prefer [StrongBox](https://developer.android.com/reference/android/security/keystore/KeyGenParameterSpec.Builder) when the device supports the algorithm, but treat StrongBox as optional because it may be missing or reject the requested profile. TEE-backed keys are hardware-backed but are a different class than StrongBox. Android Keystore software-backed keys keep material out of the app-facing key API but do not have the same protection against OS compromise as secure hardware. API 31+ exposes a security level; API 29–30 requires the older hardware-backed query. Record unknown assurance as unknown, not hardware.

Rustls supports a custom [`SigningKey`/`Signer`](https://docs.rs/rustls/latest/rustls/crypto/signer/trait.SigningKey.html) extension for an external provider, but its signing interface is synchronous. The CNG and Android adapters must normalize the provider signature into rustls/TLS-required encoding, bound signing latency, avoid holding engine locks, and move blocking operations off async executor threads if needed. Android JNI/UniFFI callbacks, cancellation and lifecycle are not proved. CNG/Keystore signatures, DER/SPKI identity vectors and key deletion/restore behavior require platform tests before accepting ADR-016/022 as implemented.

## Security assumptions and limits

- TLS 1.3 implementations, OS CNG/Android Keystore, CSPRNGs, P-256 ECDSA, SHA-256, CBOR and Protobuf implementations behave according to their published specifications.
- The local OS is not fully compromised. A compromised endpoint can invoke its signing key and access authorized data even when the key is hardware-backed.
- Users inspect the intended peer and compare the SAS on both displays. The protocol does not prove physical co-location.
- mDNS, endpoint hints, certificate names, labels and QR origin are not authenticated until the live proof and pin checks finish.
- DeviceId is stable and linkable; it is not a secret or a privacy-preserving pseudonym.
- No cloud recovery, global revocation service or central identity provider is assumed.

## Rejected or deferred alternatives

- QR containing ephemeral private material or a bearer pairing secret: rejected because leaked images become credentials and TLS already provides ephemeral key exchange.
- Treat QR/certificate self-signature as user approval: rejected because the key is self-asserted on first contact and a whole QR can be substituted.
- Trust-on-first-use without SAS/two-sided consent: rejected because a first-contact active intermediary could be pinned.
- QR-only endpoint or remote rendezvous credential: rejected as an authority-bearing bootstrap. Optional IP/port hints remain routing-only; no cloud relay is introduced.
- Exporting identity keys for app-level TLS: rejected as default because it unnecessarily places key material in process memory.
- Claiming all Android Keystore keys are hardware-backed: rejected; provider level varies and must be checked.
- Trusting TLS public-CA hostname validation for local devices: rejected as a device identity model.
- Using raw Protocol Buffer serialization as a signature transcript: rejected because serialization order is not canonical.
- Treating four Base32 characters as 20 bits of a cryptographic key: rejected; this is only a comparison check with one-in-2^20 blind-match probability per attempt under the stated assumptions.

## Attack surface and test requirements

Test the deterministic CBOR parser with duplicate/non-canonical/indefinite/oversized fields; expired/future timestamps, skew, replayed pairing IDs, cancelled IDs and same-ID parallel attempts; QR substitution, malicious endpoint hints, spoofed mDNS, endpoint change and transparent relay; QR key/SPKI mismatch, malformed certificate, weak/wrong curve, signature-format malleability, altered role order/nonces/version/profile/limits/exporter, wrong TLS peer, unknown profile and missing/mismatched exporter; SAS comparison, both approval directions, unilateral approval, race, crash and timeout; existing trust/revoked/changed identity; authorization denial despite trusted identity; CNG/Keystore export refusal, hardware level, provider failure, locked/unavailable state, backup/restore, deletion and rotation; and TLS 1.3 downgrade rejection.

Protocol tests must include fixed cross-language transcript/CBOR/SAS vectors, Rust/Kotlin certificate and signature vectors, malformed protobuf/framing/fuzz cases, replay, unsupported versions, unknown-field handling and policy-separation tests. Platform device tests must verify actual key-provider behavior; API-level mocks cannot establish hardware properties. Independent specialist review and these implementation tests are both required.

## Open review questions

1. Is the two-sided visual SAS UI clear enough to avoid accepting the wrong device after complete QR substitution?
2. Is a 20-bit SAS with bounded retries and cooldown sufficient for the actual usability/threat model, or should the comparison be longer?
3. Is the exact deterministic transcript map complete and symmetric, especially with TLS 1.3 client-certificate transcript behavior and custom exporter binding?
4. Should there be any explicit policy difference between Android software-backed and hardware-backed keys? Product/security owners must decide before app UX is designed.
5. What exact CNG provider requirements and Android API 29–30 assurance reporting are acceptable for the supported-device floor?
6. Which ECDSA signature encoding and high-S handling are required across CNG, Android Keystore, Rustls and future Kotlin fixtures?
7. What two-phase local trust persistence/ack behavior is needed to handle a crash after one peer commits?
8. What revocation UX informs peers that are offline and have not received revocation?

## Related

[Identity and pairing](../connectivity/identity-and-pairing.md), [discovery](../connectivity/device-discovery.md), [protocol](../connectivity/communication-protocol.md), [threat model](threat-model.md), [security architecture](security-architecture.md), [storage](data-and-storage-architecture.md), ADR-014–017/022, and the [Phase 2 report](../audits/connectivity-architecture-validation-report.md).
