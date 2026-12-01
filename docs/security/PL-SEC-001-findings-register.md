# PL-SEC-001 — Findings Register

**Review type:** Internal adversarial assessment; independent review **NOT COMPLETED**.
All findings below are design gaps or evidence limitations at baseline `06034bbf065dd1a944429331f79cc2daa4980927`. No production authentication code is present; none is reported as a confirmed code exploit. Findings remain open pending remediation and independent reassessment.

## PLSEC-001 — Authentication transcript is not byte-exact

- **Severity:** High
- **Affected components:** Identity/pairing profile, `IdentityProof`, deterministic-CBOR encoder/parser, cross-platform verifier.
- **Description:** The profile names a domain string and lists transcript concepts, but does not define the exact CBOR map/array, field identifiers, types, lengths, absence markers, capability ordering/normalization, version encoding, digest preimage, digest algorithm application, or treatment of unknown fields. “Fixed deterministic-CBOR transcript” is not a complete interop or security specification on its own.
- **Attack scenario:** Two implementations normalize a negotiated capability/profile or absent field differently; one verifies a signature over a context different from the peer's displayed/authorized context. A buggy implementation omits a field or accepts alternate encodings and creates identity or negotiation misbinding.
- **Security impact:** Could undermine transcript integrity, role binding, freshness, downgrade resistance and SAS equality. This blocks the custom authentication design.
- **Evidence:** `identity-and-pairing.md` describes the fields but contains no byte schema or known-answer vectors; `peerlink-v1.proto` carries a signature but no canonical transcript definition; the connectivity security package itself requires fixed cross-language vectors.
- **Required remediation:** Specify a versioned byte-exact transcript profile, typed fields and lengths, ordering, role rules, empty-vs-absent semantics, exact domain-separated digest input, algorithm identifiers, parser reject rules, and fixed vectors before coding. Include pair and routine-session cases.
- **Verification criteria:** Independent Rust/Kotlin encoders and decoders produce identical byte vectors and digest; mutation of each field, order, length, role, version, capability, pairing ID or exporter makes verification fail; malformed/duplicate/non-canonical values reject.
- **Owner:** Security architecture owner; independent reviewer to reassess.
- **Status:** Open — blocking.

## PLSEC-002 — TLS mutual identity and resumption policy are incomplete

- **Severity:** High
- **Affected components:** TLS configuration, certificate verifier, session manager, exporter integration, trust/revocation service.
- **Description:** The proposal says TLS 1.3 proves key possession on both sides and a new connection rechecks the exact trusted identity, but it does not fully specify required client-certificate behavior for both roles, the certificate verifier's acceptance of an untrusted self-signed pairing identity, mandatory binding to the application DeviceId, or ticket/session-resumption and 0-RTT policy. TLS 1.3 PSK resumption flows do not carry certificate-based client authentication; 0-RTT data is replayable by design. A new TCP/TLS connection is not necessarily a full certificate-authenticated handshake.
- **Attack scenario:** A future adapter accepts a PSK-resumed connection without rechecking the current local pin/revocation record, or performs a side effect in early data that an attacker replays. A one-way TLS configuration is mistaken for mutual authentication.
- **Security impact:** Could admit a stale/revoked identity, weaken mutual authentication, or replay an operation.
- **Evidence:** ADR-014 and `identity-and-pairing.md` require TLS 1.3 and exact trusted identity but do not define resumption. RFC 8446 states certificate-based client authentication is unavailable in PSK handshake flows and that 0-RTT has no inherent replay protection. RFC 9266 specifies exporter inputs but does not authenticate application identities by itself.
- **Required remediation:** Specify server/client authentication for each transport role; pin/verifier behavior for pairing vs routine sessions; how a resumed PSK is bound to DeviceId, trust/revocation version, profile and ALPN; ticket invalidation/expiry; and 0-RTT policy. Recommended safe starting point: disable 0-RTT and either disable resumption or validate a documented identity-bound ticket policy on every resumed session.
- **Verification criteria:** Negative tests for missing/wrong client certificate, mismatched SPKI/DeviceId, untrusted and revoked peer, stale ticket after revoke/key rotation, changed profile, and replayed early data. Independent review of the exact Rustls configuration and exporter source.
- **Owner:** Security architecture owner; platform/TLS implementers; independent reviewer.
- **Status:** Open — blocking.

## PLSEC-003 — Bilateral trust commit is not crash-safe as specified

- **Severity:** High
- **Affected components:** Pairing state machine, `PairingDecision`, trust repository, reconnect/session admission.
- **Description:** The text requires both confirmations and says each side commits its own trust after receiving them. This does not define a distributed commit protocol, durable acknowledgements, in-doubt state, or recovery after one peer commits and the other crashes or loses the network. Local SQLite transactions cannot make two devices' databases atomic.
- **Attack scenario:** Both users confirm. Peer A persists active trust. Peer B crashes before its local transaction or before A learns B's durable result. A now has an active record while B has none/pending, or one side reports failure although the other admits future sessions.
- **Security impact:** Violates the requested bilateral trust invariant and can create confusing or unintended trust state. A message timeout alone cannot undo a durable write on the other device.
- **Evidence:** `identity-and-pairing.md` says both devices commit after both confirmations and restart before completion fails closed; `PairingDecision` has a boolean local confirmation and transcript digest but no prepared/commit receipt/reconciliation semantics. `data-and-storage-architecture.md` specifies local transactions only.
- **Required remediation:** Define durable local states such as consented, commit-prepared, active and in-doubt; define authenticated idempotent commit receipts and recovery/reconciliation. A peer with unresolved state must not admit feature operations. State clearly that distributed atomicity across partitions cannot be promised; specify how local trust/authorization behaves during uncertainty and after crash. Obtain owner approval for any pending/retry UX trade-off.
- **Verification criteria:** Fault injection at every message and local write boundary, including duplicate/reordered messages, each peer crash, storage failure, lost commit/ack, restart and reconnection. Assert no sensitive operation is admitted from unresolved state and that recovery converges without silent key replacement.
- **Owner:** Security architecture and persistence owners; product owner for recovery UX.
- **Status:** Open — blocking.

## PLSEC-004 — Authorization contract is not complete enough to enforce least privilege

- **Severity:** High
- **Affected components:** Feature grants, request dispatch, clipboard/file/notification features, trust/session lifecycle, permission UI.
- **Description:** Documents correctly say trust and capability advertisement do not grant permission, and propose grants scoped by peer, feature and operation. They do not define default grant state, stable operation/scope identifiers, approval binding, grant lifetime/version, replay-safe revocation, or exact enforcement points for requests already queued or running. The protobuf request supplies feature and operation data but there is no grant contract or implementation.
- **Attack scenario:** An implementation treats a trusted device or negotiated feature capability as blanket permission, or dispatches a queued request after grant revocation. A feature can request a wider scope than the user approved.
- **Security impact:** Could allow unauthorized file, clipboard or notification operations despite successful device authentication.
- **Evidence:** `security-architecture.md`, `session-management.md` and storage schema state principles only. `FeatureAuthorizer` in `ports.rs` is an interface with no implementation; engine reports capabilities unavailable.
- **Required remediation:** Define default-deny grants, per-operation scopes, consent origin, peer/feature/version binding, expiry/revocation policy, queued/in-flight behavior, and the single mandatory check before side effects. Make capability negotiation non-authoritative and fail closed on missing/stale grant state.
- **Verification criteria:** Table-driven tests for every operation with absent, expired, narrow, revoked, stale-version and over-broad grants; trust/capability alone never permits an operation; revoke during queued and active operations prevents the defined side effects.
- **Owner:** Product owner for consent/defaults; security/feature owners for enforcement.
- **Status:** Open — blocking for sensitive features.

## PLSEC-005 — SAS retry policy does not bound repeated attempts

- **Severity:** Medium
- **Affected components:** Pairing UX, SAS comparison, QR attempt manager, abuse/rate limiting.
- **Description:** A 20-bit check has a 1-in-2^20 blind-match chance for one independent guess under the usual uniformity assumption. The proposal says three mismatches trigger a cooldown, but leaves cooldown duration, reset behavior, persistence, per-peer/global scope and repeated QR/ID treatment undefined. A per-attempt limit alone allows an attacker to induce new attempts.
- **Attack scenario:** An active attacker repeatedly induces or relays pairing attempts and guesses the SAS, or causes repeated prompts until a user accepts without comparing carefully.
- **Security impact:** Guessing probability accumulates across attempts and consent fatigue can defeat the ceremony's human check.
- **Evidence:** Pairing spec proposes 20 bits and three failures followed by an unspecified cooldown; the security review lists longer SAS/retry constraints as open.
- **Required remediation:** Treat SAS only as a comparison check, specify a finite aggregate attempt budget, cooldown duration/reset, persistence across restart and identity/QR changes, visible mismatch behavior, and user cancellation. Define whether a longer comparison is acceptable from a product-friction perspective.
- **Verification criteria:** Deterministic tests for repeated attempts across new IDs, process restart, spoofed endpoints and cooldown; usability review demonstrates both users compare the full peer identity and every character.
- **Owner:** Product owner for friction/security trade-off; security owner for retry requirements.
- **Status:** Open.

## PLSEC-006 — QR parser and time-validation limits are not numerically specified

- **Severity:** Medium
- **Affected components:** QR encoder/parser, certificate parser, endpoint selector, pairing expiry.
- **Description:** The design calls the CBOR map closed, bounded and deterministic and calls the certificate/endpoint fields bounded, but does not provide maximum QR bytes, certificate bytes/chain depth, endpoint count/length, integer ranges, future-issue tolerance, allowed clock skew, or stale/future timestamp handling. These values are security-relevant inputs to memory/CPU and pairing freshness.
- **Attack scenario:** A crafted QR uses oversized nesting/certificate material to consume resources, ambiguous timestamps to extend a pairing window, or unusual endpoint hints to trigger unsafe local connections.
- **Security impact:** Parser/resource denial of service or inconsistent acceptance windows; not evidence of a current exploit because no scanner exists.
- **Evidence:** `identity-and-pairing.md` specifies closed/size-bounded fields and five-minute lifetime, but not concrete limits or skew; the protocol review checklist asks for oversized and future timestamp tests.
- **Required remediation:** Publish numeric per-field and total limits, permitted CBOR types, cert parsing profile/depth, endpoint-count/address constraints, timestamp skew/future policy, monotonic presenter timeout rules and explicit user-initiated connection behavior.
- **Verification criteria:** Boundary tests at and beyond every limit; fuzz all QR and certificate parsing; future, expired, skewed, reused, cancelled and restarted pairing attempts fail according to the published rules.
- **Owner:** Security/platform implementers; owner approval for UX around inaccurate device clocks and manual endpoints.
- **Status:** Open.

## PLSEC-007 — Signature representation and verification policy are incomplete

- **Severity:** Medium
- **Affected components:** `IdentityProof`, CNG and Android signing providers, Rustls adapter, certificate parser, cross-language vectors.
- **Description:** The protocol identifies P-256 ECDSA/SHA-256 in its proposal but does not define the app-level `transcript_signature` byte encoding, strict DER/P1363 acceptance policy, high-S/low-S treatment, certificate extensions/key usage profile, or whether proof purpose is derived from the transcript vs trusted from the protobuf field. PL-IMP-003 does not test cross-platform IdentityProof verification or an end-to-end TLS handshake.
- **Attack scenario:** Platform outputs or parsers disagree on signature encoding; alternate signatures are handled inconsistently or `proof_purpose`/certificate usage is interpreted differently across peers.
- **Security impact:** Cross-platform auth failures and possible verifier-policy divergence; signature malleability is not asserted to grant identity by itself.
- **Evidence:** `peerlink-v1.proto` contains opaque signature bytes and string `proof_purpose`; the POC tests a Windows Rustls signer and Kotlin Keystore compile/runtime code is unexecuted.
- **Required remediation:** Specify exact algorithm identifiers, wire encoding, signature length/range validation, high-S policy (or explicitly accept both as equivalent), certificate profile/key usages and allowed purpose values. Bind all semantically authoritative purpose data in the signed transcript or derive it unambiguously.
- **Verification criteria:** Fixed cross-language certificate/SPKI/signature vectors for Windows and Android; malformed/noncanonical/out-of-range signatures reject; modified purpose, role and proof context reject; real TLS handshake test on supported platforms.
- **Owner:** Security architecture/platform owners; independent reviewer.
- **Status:** Open.

## PLSEC-008 — Local trust and grant tampering/rollback assumptions are unresolved

- **Severity:** Medium
- **Affected components:** SQLite trust/grant records, migration/backup/restore, revocation and session admission.
- **Description:** App-private SQLite and transactional updates are proposed, but the threat model includes local application-data modification and the storage document explicitly says backups are not tamper-proof. There is no defined integrity/rollback detection for trust or grant state. App-private filesystem permissions are not protection against malware running as the same user or a restored older database.
- **Attack scenario:** Same-user malware edits a trusted key/grant or restores a pre-revocation database, changing who can authenticate or what operations are authorized.
- **Security impact:** Trust/revocation/authorization state may be altered outside the intended consent flow if the attacker has local write access.
- **Evidence:** `threat-model.md` lists local application-data modification; `data-and-storage-architecture.md` defines trusted-device and feature-grant tables but says backup is not tamper-proof and defers encryption.
- **Required remediation:** Decide whether same-user malware and rollback are in scope. If in scope, design authenticated integrity and rollback detection tied to OS-protected state, with recovery that never silently restores grants/trust. If out of scope, state the assumption and explain local OS-account boundary and user recovery behavior. Encryption at rest alone is not an integrity/rollback solution.
- **Verification criteria:** Modify, delete, reorder and roll back trust/grant records and backups; verify detection, safe startup/repair and no privilege increase. Test revocation remains effective across supported restore paths.
- **Owner:** Product/security owner for threat boundary; storage owner for controls.
- **Status:** Open — owner decision required.

## PLSEC-009 — Duplicate device identity and key replacement behavior is under-specified

- **Severity:** Medium
- **Affected components:** DeviceId, local identity creation, provider storage, OS/app restore, clone detection, rotation/revocation.
- **Description:** DeviceId is deterministically tied to SPKI. The design handles key loss as a new identity and proposes continuity-based rotation, but does not specify behavior when application/profile state or a software-backed provider key is copied, when two live installations present the same DeviceId, or how duplicates are surfaced/revoked. The POC establishes Windows Software KSP behavior only on one host; Android runtime/hardware behavior was not tested.
- **Attack scenario:** A copied profile or compromised provider produces two devices with the same key/DeviceId; an attacker uses the clone to impersonate the trusted device or create inconsistent sessions.
- **Security impact:** A stable identity may cease to identify one physical installation; user trust/revocation can affect the wrong or multiple endpoints.
- **Evidence:** Threat model lists stolen/compromised devices; identity and storage docs describe software/hardware differences and key-loss recovery but no clone protocol/test. Android API 29–30 cannot distinguish TEE from StrongBox in `KeyInfo`.
- **Required remediation:** State the cloning threat assumption per provider; define duplicate simultaneous identity behavior and user-visible recovery; specify how key rotation/revocation invalidates the old identity without silent remapping. Verify backup/device transfer semantics on supported provider classes.
- **Verification criteria:** Provider-specific restore/clone tests where feasible; same-identity concurrent endpoint tests; ensure duplicate identity never auto-replaces labels, grants or trust; changed keys fail until explicit recovery.
- **Owner:** Product owner for device replacement/re-pairing UX; platform/security owners for provider guarantees.
- **Status:** Open.

## Evidence references

The core evidence is in `docs/connectivity/identity-and-pairing.md`, `docs/connectivity/peerlink-v1.proto`, `docs/connectivity/communication-protocol.md`, `docs/security/connectivity-security-design-review.md`, `docs/security/threat-model.md`, `docs/security/data-and-storage-architecture.md`, `docs/engine/domain-model-and-state-machines.md`, `engine/crates/peerlink-core/src/ports.rs`, `engine/crates/peerlink-protocol/src/lib.rs`, and `docs/audits/PL-IMP-003-platform-cryptography-poc-report.md`.
