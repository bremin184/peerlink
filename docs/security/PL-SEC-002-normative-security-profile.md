# PL-SEC-002 — Normative Security Profile

**Status:** Proposed implementation contract; submitted for genuinely independent review. Owner decisions OD-001–OD-010 are approved, but this profile and security acceptance are not. **Production pairing/authentication: NOT IMPLEMENTED and blocked by OD-001.**

This profile is prospective. MUST/MUST NOT statements below become implementation requirements only after independent review accepts the profile. They do not describe the current PL-IMP-004 code.

## 1. Scope and terms

The profile covers identity, TLS transport, application transcript, user pairing, local trust, authorization, revocation, recovery and resource limits. Discovery and the existing probe remain unauthenticated. A discovered endpoint, QR, TLS connection, authenticated identity, stored trust, or capability offer does not by itself authorize an operation.

“Independent review” means a written assessment by a qualified reviewer not responsible for this design or its implementation. Internal or AI review does not satisfy OD-001. “Proposed” numeric limits and encodings below require reviewer agreement and test vectors before implementation.

## 2. Requirements

### Identity and key lifecycle

- **SEC-REQ-001:** An identity MUST use a P-256 ECDSA signing public key with SHA-256. Its canonical public-key input MUST be DER-encoded SubjectPublicKeyInfo (SPKI), validated as exactly the supported algorithm and curve.
- **SEC-REQ-002:** DeviceId MUST be 32 bytes: `SHA-256(ASCII("PeerLink DeviceId v1") || DER(SPKI))`. The prefix is exact ASCII and has no trailing NUL. Claimed DeviceId MUST be recomputed and compared in constant time where applicable. Names, certificate subject labels, QR origin, and endpoints MUST NOT define identity.
- **SEC-REQ-003:** A self-signed X.509 leaf is only a key container. It MUST NOT be treated as a public CA chain or as evidence of user consent. Validation MUST enforce the reviewed certificate profile, SPKI, key usage, validity policy and key-possession proof. Exact certificate extensions and validity rules remain reviewer questions.
- **SEC-REQ-004:** Private signing keys MUST be generated and used through OS signing APIs with export disabled. Software-backed keys MAY be used and MUST be labelled as software-backed or assurance-unknown. Hardware protection MUST NOT be claimed without a platform signal that supports the claim. No silent export-to-process-memory fallback is allowed.
- **SEC-REQ-005:** Loss, invalidation, restore, or suspected duplication MUST NOT silently replace or remap an identity or grants. Rotation requires a reviewed old/new continuity proof and user confirmation; otherwise the new key is a new DeviceId requiring explicit re-pairing. A copied private key has the same SPKI-derived identity and may be indistinguishable; multiple IPs alone are not clone evidence.

### Transport and authentication

- **SEC-REQ-006:** Authenticated transport MUST use TLS 1.3 only, with mutual certificate authentication in both transport roles and application validation binding the presented SPKI to DeviceId and the expected QR pin or exact currently trusted identity.
- **SEC-REQ-007:** Empty/missing peer certificates, invalid certificates, SPKI/DeviceId mismatch, wrong pin, revoked identity, unsupported profile, failed proof, stale/inconsistent trust state, or unavailable required validation MUST fail closed. There MUST be no plaintext, older-TLS, or weaker-identity fallback.
- **SEC-REQ-008:** TLS 0-RTT MUST be disabled. Session resumption MUST initially be disabled. Any later proposal requires explicit ticket binding, fresh trust/revocation checks, expiry/invalidation rules, replay analysis and independent review.
- **SEC-REQ-009:** The application channel binding MUST be obtained from the exact live TLS connection using RFC 9266 label `EXPORTER-Channel-Binding`, empty context, and 32-byte output. It is binding data, not a secret key. A pairing authentication instance MUST use it only on that connection and MUST close the pairing connection after the pairing exchange.

### Transcript and proof

- **SEC-REQ-010:** PeerLink MUST NOT sign arbitrary Protocol Buffer serialization. The proposed transcript is a closed RFC 8949 core deterministic CBOR map with integer keys in ascending order; definite lengths only; shortest integer encodings; no duplicate, unknown, indefinite, floating-point, or non-canonical encodings. The exact map for profile `peerlink-auth-v1` is: `1` domain text `PeerLink Authentication Transcript v1`; `2` profile text; `3` protocol major unsigned; `4` protocol minor unsigned; `5` mode unsigned (`1` pairing, `2` routine); `6` initiator DeviceId bstr32; `7` responder DeviceId bstr32; `8` initiator nonce bstr32; `9` responder nonce bstr32; `10` pairing ID bstr16 for pairing or CBOR null for routine; `11` exporter bstr32; `12` negotiated control-frame limit unsigned; `13` negotiated transfer-chunk limit unsigned; `14` selected capabilities array.
- **SEC-REQ-011:** Capability entries MUST be closed maps `{1: feature_id text, 2: version unsigned}` sorted by feature_id UTF-8 byte order then version; duplicate entries are invalid. The allowed identifier grammar, list, and numeric limits must be frozen in a reviewed profile registry before implementation. No peer-controlled value may be omitted from the transcript if it affects authentication or security behavior.
- **SEC-REQ-012:** Transcript digest MUST be `SHA-256(ASCII("PeerLink Authentication Transcript v1") || 0x00 || canonical_cbor_bytes)`. The application proof input MUST be `ASCII("PeerLink Identity Proof v1") || 0x00 || role_byte || transcript_digest`, where role byte is `0x01` initiator or `0x02` responder. Sign using ECDSA P-256/SHA-256. Role, identity order, mode, nonces, version, pairing ID and exporter are therefore bound.
- **SEC-REQ-013:** Proposed application signature wire encoding is exactly 64-byte P1363 `r || s`, each scalar 32-byte unsigned big-endian, `1 <= r,s < n`; signing normalizes to low-S and verification rejects high-S. This is separate from TLS’s signature encoding. CNG and Android provider conversion and independent cross-platform vectors remain mandatory review evidence; do not implement until accepted.
- **SEC-REQ-014:** Implementations MUST reject replayed or reflected proofs, changed transcript fields, role swaps, downgrade, wrong purpose, wrong-connection exporter, malformed keys/signatures and non-canonical encodings. Both peers independently construct and verify the same transcript bytes and digest.

### Pairing and human confirmation

- **SEC-REQ-015:** Pairing MUST begin only after explicit user action. Discovery, QR scanning and manual endpoint entry are untrusted routing/input events and MUST NOT cause unsolicited connection attempts. Endpoint values do not authenticate a peer.
- **SEC-REQ-016:** Proposed QR format is a closed deterministic CBOR map containing profile/version, DeviceId bstr32, bounded DER certificate, random pairing ID bstr16, issue/expiry times and at most four endpoint hints. QR MUST contain no private key, bearer secret, grant, or TLS exporter. Proposed total encoded-size cap is 1536 bytes and certificate cap 1024 bytes; both are provisional pending scanner/provider compatibility review. Endpoint hints are never authority; reject unspecified, multicast and broadcast destinations. IPv6 link-local hints require explicit interface selection or rejection.
- **SEC-REQ-017:** Presenter pairing lifetime MUST be five minutes measured by a monotonic clock; wall-clock timestamps are advisory and scanner skew policy remains an open parameter. Expiry, cancellation, success, identity change or restart invalidates the pairing ID. The live peer must prove possession and match the expected identity.
- **SEC-REQ-018:** Both devices MUST show the intended peer identity and the same transcript-derived SAS, and each user MUST explicitly confirm locally. SAS is a comparison aid only, never a key or authorization token. Proposed rendering is the existing 20-bit/four-character RFC 6189 B32 rendering convention, without claiming ZRTP conformance; exact derivation/vector is a review blocker.
- **SEC-REQ-019:** Mismatches MUST be rate-limited in an aggregate persistent budget not reset by new QR IDs, restarts, addresses or process launches. OD-002 approves aggregate limits and cooldown, but exact count/window/cooldown are unresolved profile parameters and MUST NOT be guessed in implementation. Exhaustion fails closed and gives a bounded retry time.
- **SEC-REQ-020:** Cancel, timeout, one-sided confirmation, restart, changed transcript, mismatch or lost connection MUST leave no active trust. User must restart pairing; errors shown/logged MUST not reveal secrets.

### Trust, authorization, revocation and resources

- **SEC-REQ-021:** Persist explicit local trust states `ConsentPending`, `Prepared`, `CommitPending`, `Active`, `InDoubt`, `Revoked`. Only local `Active`, with fresh authenticated peer identity and reconciled bilateral active status, may admit a routine trusted session. Pending/InDoubt MUST NOT authorize any sensitive operation.
- **SEC-REQ-022:** Bilateral commit messages and receipts MUST be authenticated, idempotent and bound to both identities, pairing ID and transcript digest. A lost final acknowledgment MUST NOT be interpreted as success. Recovery must reconcile durable evidence or explicitly discard/re-pair; distributed atomicity across a partition MUST NOT be claimed. Current protobuf schema has no complete commit/reconciliation message set; a reviewed schema amendment is required.
- **SEC-REQ-023:** Trust and grants MUST be stored transactionally with durable state transitions. Crash recovery MUST resume as pending/in-doubt or fail closed, never infer Active from partial writes. Backups MUST NOT silently reactivate stale grants or keys.
- **SEC-REQ-024:** Unauthorized trust/grant modification and rollback are in scope. Encryption at rest alone is not integrity or rollback protection. If integrity or freshness cannot be established, deny admission and sensitive operations and require explicit recovery/re-pair. Full OS compromise remains a documented residual risk.
- **SEC-REQ-025:** Sensitive authorization MUST default deny. A grant MUST identify peer DeviceId, stable feature and operation IDs, narrow resource/scope, version, consent, lifetime and revocation status. Capability offers are negotiation only. Recheck authorization immediately before each side effect; missing, stale, corrupt, expired or unavailable state denies. Revocation cancels queued work and stops eligible in-flight work at safe boundaries.
- **SEC-REQ-026:** Local revoke MUST immediately prevent new local admission and invalidate/close relevant local sessions. Offline peer notification may wait until the next secure exchange. No global instantaneous revocation is promised.
- **SEC-REQ-027:** All parsing and work MUST be bounded before allocation or expensive cryptographic work: input, certificate, endpoint count, map entries, signature, handshake time, connections, queues, retry state and persisted records. Exact authenticated-profile numeric ceilings and SAS budgets are OPEN parameters; use no implicit/unbounded defaults. Rejections MUST be side-effect free and fail closed.

## 3. Proposed versus settled

Owner-approved policy: OD-001–010 (see [owner decisions](PL-SEC-001-owner-decisions.md)). Proposed technical choices needing review: deterministic CBOR field contract, proof input, P1363/low-S, SAS derivation, QR size ceilings, certificate profile, endpoint grammar, scanner skew, retry values, and trust commit wire messages. Independent review must accept or amend each before codec/profile implementation. The existing [identity and pairing document](../connectivity/identity-and-pairing.md) is prior engineering proposal, not proof of implementation or approval.

## 4. Related material

[State machine](PL-SEC-002-protocol-state-machine.md), [crypto interoperability](PL-SEC-002-cryptographic-interoperability.md), [verification plan](PL-SEC-002-security-verification-plan.md), [independent-review package](PL-SEC-002-independent-review-package.md), [PL-SEC-001 remediation](PL-SEC-001-remediation-plan.md), [threat model](threat-model.md), [storage architecture](data-and-storage-architecture.md), [identity and pairing](../connectivity/identity-and-pairing.md), [protocol schema](../connectivity/peerlink-v1.proto).
