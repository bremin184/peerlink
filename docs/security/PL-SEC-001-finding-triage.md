# PL-SEC-001 — Finding triage

**Status:** Planning analysis; all nine findings remain OPEN. Owner policy decisions OD-001–OD-010 were approved 2026-12-08; approval does not close, downgrade or pass a finding. See [current owner decision register](PL-SEC-001-owner-decisions.md) and [PL-SEC-002 normative profile](PL-SEC-002-normative-security-profile.md).
**Authoritative review baseline:** `security/pl-sec-001-independent-review`, commit `026ee85d64758362f6114c8ab8c8b7e444af4acc` (2026-12-01), reviewing code/docs baseline `06034bbf065dd1a944429331f79cc2daa4980927`.
**Current work branch:** `feat/pl-imp-004-local-discovery-transport`. The review commit is on a separate branch and is not an ancestor of this branch. Source review package: [PL-SEC-001 review at the fixed commit](https://github.com/bremin184/peerlink/tree/026ee85d64758362f6114c8ab8c8b7e444af4acc/docs/security).
Both the local and `origin` review-branch refs point to the specified commit; no later security-package revisions were found.

The review is an internal adversarial self-assessment, not an independent audit. The findings describe design gaps and missing evidence, not confirmed production exploits. The current engine still has no production TLS, identity verifier, pairing handler, trust store, authorization enforcement or authenticated session. PL-IMP-004 candidates and TCP probes remain unauthenticated.

## Disposition summary

| Finding | Original severity | Security property | Remains valid? | Blocks |
|---|---|---|---|---|
| PLSEC-001 | High | Transcript integrity, role/context binding, freshness and downgrade resistance | Yes; no byte-exact profile or vectors were evidenced | Pairing authentication implementation |
| PLSEC-002 | High | Mutual peer authentication, trust/revocation checks, replay resistance | Yes; no production TLS identity policy or resumption rules | Trusted sessions and pairing authentication |
| PLSEC-003 | High | Crash-safe local trust state and bilateral completion semantics | Yes; local DB transactions do not create distributed atomicity | Trust activation and trusted reconnect |
| PLSEC-004 | High | Default-deny, operation-scoped authorization | Yes; current authorizer is a contract, not enforcement | All sensitive application operations |
| PLSEC-005 | Medium | SAS guessing resistance and user-consent quality | Yes; aggregate retry/cooldown behavior remains unspecified | Pairing launch and safe SAS UX |
| PLSEC-006 | Medium | Bounded parsing, time validity and endpoint safety | Yes; numeric QR/certificate/time/endpoint rules are missing | QR bootstrap implementation |
| PLSEC-007 | Medium | Cross-provider signature interpretation and identity proof | Yes; app-level encoding and verification policy are incomplete | Cross-platform identity proof |
| PLSEC-008 | Medium | Integrity and rollback safety of trust/grant state | Yes; threat boundary and rollback response are undecided | Trust/revocation store implementation |
| PLSEC-009 | Medium | Stable identity under key loss, cloning, restore and replacement | Yes; duplicate identity behavior and recovery are undefined | Identity recovery/rotation and trusted admission |

## Finding details

### PLSEC-001 — Authentication transcript is not byte-exact

- **Original severity / status:** High; Open — blocking.
- **Property affected and root cause:** Transcript integrity, role symmetry, freshness, negotiation binding and SAS equality. Existing prose lists fields but does not specify an exact typed encoding, ordering, normalization, absent-versus-empty rules, digest preimage or reject behavior. Protobuf serialization is not a canonical signature format.
- **Validity and implementation block:** Remains valid. The current code has no transcript encoder, verifier or pairing protocol. Blocks implementing any pairing authentication profile.
- **Remediation:** Approve a versioned, domain-separated, byte-exact profile. Define fixed field types/lengths and role order for both DeviceIds, fresh nonces, pairing ID, selected protocol/profile, normalized capabilities/limits and the exact TLS exporter. Define digest and signature-purpose binding; reject duplicate, missing, unknown-critical, non-canonical, overlong and invalid values. Use independent Rust/Kotlin known-answer vectors before integrating the profile.
- **Affected components / docs:** `peerlink-protocol` (only after owner approval of wire impact), shared transcript codec/profile, Rust engine verifier, Kotlin interop; identity/pairing spec, ADR-016/017, communication protocol and acceptance matrix.
- **Required evidence:** Cross-language byte/digest/SAS vectors; mutate each field, role, order, length, version, capability, pairing ID, purpose and exporter; malformed and duplicate encodings reject; independent reviewer checks the full profile.
- **Dependencies / owner decision:** Precedes PLSEC-002/007 and pairing. OD-001 reviewer gate remains outstanding; current profile is proposed and encoding still requires independent review.

### PLSEC-002 — TLS mutual identity and resumption policy are incomplete

- **Original severity / status:** High; Open — blocking.
- **Property affected and root cause:** Mutual authentication, current trust/revocation enforcement, channel binding and replay safety. The proposal lacks exact client-certificate verifier behavior for each connection role, pairing-vs-routine trust rules, application DeviceId binding, ticket handling and 0-RTT policy.
- **Validity and implementation block:** Remains valid. ADR-014/016 are design recommendations; no production TLS adapter or verifier exists. Blocks trusted session implementation and any claim that TLS alone authenticates a PeerLink identity.
- **Remediation:** Define mutual peer proof and verifier behavior for QR-pinned pairing and routine trusted sessions; bind SPKI-derived DeviceId to the correct local pin/trust record on both roles. Require TLS 1.3 and no plaintext downgrade. Recommend **disable 0-RTT** and initially **disable resumption**; only reconsider resumption with explicit identity/trust-version binding, current revocation checks, ticket lifetime/invalidation and tests. Define exporter use on the exact TLS connection and close the pairing channel after the one authentication protocol instance.
- **Affected components / docs:** Rustls transport adapter, TLS verifier, session manager, trust/revocation service, exporter interface; ADR-014/016, identity/pairing, security architecture and state model.
- **Required evidence:** Negative tests for missing/wrong client proof, SPKI/DeviceId mismatch, wrong pin, untrusted/revoked identity, wrong connection exporter, stale ticket after revoke/key rotation, profile change, downgrade and 0-RTT replay. Independent review of exact Rustls verifier/configuration.
- **Dependencies / owner decision:** Depends on PLSEC-001 and PLSEC-007. OD-003 is approved (TLS 1.3, no 0-RTT, initially no resumption); OD-001 independent-review gate remains outstanding. No session work before review.

### PLSEC-003 — Bilateral trust commit is not crash-safe as specified

- **Original severity / status:** High; Open — blocking.
- **Property affected and root cause:** Trust consistency, crash recovery and fail-closed authorization. “Both sides commit after both confirmations” does not define durable receipts, in-doubt states or recovery; separate SQLite transactions cannot atomically commit across two devices.
- **Validity and implementation block:** Remains valid. Current `PairingAttempt` has no trust-success transition and there is no trust repository. Blocks usable trust activation and trusted reconnect.
- **Remediation:** Specify a durable state machine such as `consented → commit-pending → active` with explicit `in-doubt`/discard recovery; bind idempotent authenticated commit receipts to the same identity, pairing ID and transcript. Pending/in-doubt records cannot authorize a session or operation. Define which receipt proves the remote durable state, behavior when the last acknowledgement is lost, and how an asymmetric local record is reconciled. Do not promise distributed atomicity under partition; never silently promote an uncertain record.
- **Affected components / docs:** Pairing/session domain, trust repository and SQLite migration, reconnect admission, cancellation/recovery UI; protocol state model, identity/pairing, storage architecture and ADR-021.
- **Required evidence:** Fault-inject crashes, disk errors, lost/reordered/duplicate messages and restarts at every send/write/ack boundary. Show idempotence, no sensitive access from pending state, safe reconciliation or explicit discard/re-pair, and no silent key replacement.
- **Dependencies / owner decision:** Depends on authenticated messages from PLSEC-001/002. OD-007 is approved; protocol messages, durable evidence and storage semantics still require independent review.

### PLSEC-004 — Authorization contract is incomplete

- **Original severity / status:** High; Open — blocking for sensitive features.
- **Property affected and root cause:** Least privilege and consent. Trust/capability are correctly described as insufficient, but there is no default grant, operation/scope identity, grant lifecycle, revocation race rule or single mandatory side-effect check.
- **Validity and implementation block:** Remains valid. `FeatureAuthorizer` is only a port; no trust/grant enforcement or sensitive operation implementation exists. Blocks all application operations that handle files, clipboard, notifications or other user data.
- **Remediation:** Define default-deny, stable feature/version/operation/scope IDs, peer binding, consent origin, grant creation/revocation/expiry, and behavior for queued/in-flight work. Require one policy check immediately before every side effect; capability offers and trust records are never authority. Revocation blocks new work and cancels ongoing work according to the operation contract.
- **Affected components / docs:** Core authorization model/port, engine request dispatcher, feature adapters/UI consent, grant storage and session revocation; security architecture, protocol semantics, storage model and feature specs.
- **Required evidence:** Table-driven tests per operation for absent, stale, expired, narrow, revoked and overbroad grants; prove trust/capability alone never permits work; revoke during queued/running operations and assert defined effects.
- **Dependencies / owner decision:** Define operation taxonomy before feature implementation; enforcement follows authenticated session/peer identity. OD-006 is approved: default deny, narrow separate grants and a final side-effect check.

### PLSEC-005 — SAS retry policy does not bound repeated attempts

- **Original severity / status:** Medium; Open.
- **Property affected and root cause:** Human peer confirmation, resistance to guessing and consent fatigue. A 20-bit code has a 1-in-2^20 blind-match probability per independent guess under the review's assumptions, but the proposed three mismatches/cooldown has no duration, aggregate scope, reset or persistence rules.
- **Validity and implementation block:** Remains valid. No SAS is implemented. Pairing UX must not launch with a per-attempt-only limit.
- **Remediation:** Define an aggregate attempt budget over new QR IDs, endpoint changes and process restarts; define cooldown, persistence, mismatch display, cancellation and identity display. Treat SAS only as a comparison value, never a key or authorization token. Evaluate longer comparison strings as an alternative, with user-friction trade-off.
- **Affected components / docs:** Attempt manager, pairing UI, QR lifecycle, local abuse/rate controls; identity/pairing, ADR-017, state model and threat model.
- **Required evidence:** Deterministic tests across restart/new IDs/spoofed endpoints/cooldown, plus usability review that both users compare the intended peer and the complete value.
- **Dependencies / owner decision:** OD-002 approves visible identity, transcript SAS, bilateral confirmation and aggregate limits/cooldown. Exact SAS derivation and numeric budget remain open technical parameters for independent review.

### PLSEC-006 — QR parser and time limits are not numeric

- **Original severity / status:** Medium; Open.
- **Property affected and root cause:** Parser resource safety, freshness and routing safety. “Bounded” QR/certificate/endpoint fields and a five-minute proposal have no maximum byte/count/depth values, allowed clock skew, future-time behavior or strict endpoint policy.
- **Validity and implementation block:** Remains valid. No pairing QR parser exists. Blocks bootstrap parser implementation; endpoint connection must remain explicitly user-started.
- **Remediation:** Specify total QR bytes, CBOR depth/map fields, cert bytes/profile/depth, endpoint count and address/port rules, integer ranges, issue/expiry/skew limits and monotonic presenter deadline. Reject malformed/future/stale/ambiguous values before opening a socket. Endpoint hints remain untrusted routing data; no background probing.
- **Affected components / docs:** Shared QR/CBOR and certificate parser, candidate/endpoint policy and pairing attempt manager; identity/pairing, protocol limits and ADR-017.
- **Required evidence:** Boundary tests at/over every cap, fuzzing, expired/future/skewed/reused/cancelled/restarted attempts, loopback/link-local/multicast/malformed destinations and proof no connection occurs absent explicit user action.
- **Dependencies / owner decision:** Depends on approved profile (PLSEC-001). OD-005 is approved: explicit user initiation, routing-only hints. QR bounds, expiry/skew and retry values remain technical parameters for independent review.

### PLSEC-007 — Signature encoding and verification policy are incomplete

- **Original severity / status:** Medium; Open.
- **Property affected and root cause:** Signature authenticity and cross-platform consistency. The protocol has opaque signature bytes and `proof_purpose`, but no app-signature encoding/length/range policy, high-S behavior, certificate key-use profile or purpose binding. Windows signer feasibility did not prove Android verification or a full handshake.
- **Validity and implementation block:** Remains valid. No application transcript signatures or production identity verifier exist. Blocks interoperable identity proof.
- **Remediation:** Specify algorithm/profile IDs; canonical ECDSA encoding (recommend fixed-width big-endian `r || s`, each 32 bytes, only after compatibility proof); exact scalar range and high-S normalization/rejection rule; certificate/SPKI/key-usage constraints; allowed proof-purpose values bound into the signed transcript or derived unambiguously. Normalize CNG/Keystore output at the provider boundary and do not let TLS signature encoding assumptions substitute for application-signature rules.
- **Affected components / docs:** Identity proof schema/profile, Rust verifier, CNG and Android Keystore adapters, Rustls signer; ADR-015/016/022, identity/pairing and protocol docs.
- **Required evidence:** Independent Rust/Kotlin/CNG/Android known-answer vectors; malformed, wrong-length, out-of-range, high-S, wrong-purpose, wrong-role and changed-context rejection; full TLS handshake tests on supported platforms and independent reviewer acceptance.
- **Dependencies / owner decision:** Coupled to PLSEC-001/002. OD-004 approves accurately labelled software-backed keys; signature encoding and certificate rules remain subject to independent review.

### PLSEC-008 — Local trust/grant tampering and rollback controls remain unimplemented

- **Original severity / status:** Medium; Open. OD-008 is now approved; engineering controls and evidence are outstanding.
- **Property affected and root cause:** Integrity of trust, grants and revocation across local modification, backup and restore. App-private SQLite transactions do not prevent same-user malware or rollback; encryption at rest alone does not detect modification or stale state.
- **Validity and implementation block:** Remains valid. No trust/grant persistence exists. Blocks selecting trust-store semantics and finalizing safe restore/revocation behavior.
- **Remediation:** Explicitly decide whether same-user malware and rollback are in the threat model. Recommended baseline: treat unauthorized trust/grant edits and rollback as in-scope; assume a fully compromised OS remains out of scope. Specify platform-protected integrity and generation/rollback evidence where available; if freshness cannot be established after restore, fail closed and require explicit re-pair/re-consent rather than silently restoring grants. Do not claim a MAC/encryption alone prevents rollback.
- **Affected components / docs:** Trust/grant repository, SQLite migration/backup restore, OS-protected integrity state, revocation/session admission; threat model, storage architecture, ADR-021/022.
- **Required evidence:** Modify, delete, reorder and roll back trust/grant data and backups; test corruption, stale migrations, restored revocation, recovery and no privilege increase on each supported platform.
- **Dependencies / owner decision:** OD-008 and OD-010 are approved. Requires reviewed PLSEC-003 pending/active semantics and platform capabilities.

### PLSEC-009 — Duplicate identity and key replacement behavior is under-specified

- **Original severity / status:** Medium; Open.
- **Property affected and root cause:** Identity uniqueness, continuity and user recovery. DeviceId is SPKI-derived, but copied provider/profile state, concurrent clones, key invalidation and duplicate active identities have no defined detection or user action.
- **Validity and implementation block:** Remains valid. Current code has no identity creation, persistence or trust. Blocks production identity recovery, rotation and duplicate handling.
- **Remediation:** Specify provider-specific clone/restore assumptions; surface an identity conflict only when there is meaningful evidence, without replacing labels/trust. Multiple IP addresses alone are normal and do not establish cloning. A copied key has the same SPKI/DeviceId and may be cryptographically indistinguishable from the original. Key change creates a new identity unless the approved old/new continuity ceremony succeeds; no silent remapping of existing grants. Define removal/revoke and re-pair recovery if continuity cannot be proven.
- **Affected components / docs:** Identity provider, DeviceId registry/trust store, restore/rotation/revocation flow and UI; ADR-015/022, identity/pairing and storage model.
- **Required evidence:** Same-key concurrent client/restore tests that state which clones are detectable and which are indistinguishable; do not treat multiple IPs as a clone. Add provider backup/restore and invalidation tests, changed-key rejection, explicit recovery and assurance reporting by Windows/Android provider class.
- **Dependencies / owner decision:** OD-004 approves clearly labelled software-backed assurance; OD-009 requires no silent replacement and continuity proof or new identity/re-pair. Depends on PLSEC-002/003/008 for admission and persistence policy.

## Non-finding boundaries

The original review reported zero established Critical findings. That is not a pass. Its findings concern proposed identity/pairing/trust/session design and missing evidence. PL-IMP-004's local DNS-SD and TCP probe remain intentionally unauthenticated and are not evidence of identity, trust, authentication, authorization or a secure session.

For remediation sequence and package gates, see the [remediation plan](PL-SEC-001-remediation-plan.md). For property-level acceptance evidence, see the [current planning acceptance matrix](PL-SEC-001-security-acceptance-matrix.md). The original findings register remains preserved at the review commit linked above.
