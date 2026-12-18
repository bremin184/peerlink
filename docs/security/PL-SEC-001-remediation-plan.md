# PL-SEC-001 — Remediation plan

- **Status:** Owner policy decisions OD-001–OD-010 approved on 2026-12-08 and recorded in [current owner decision register](PL-SEC-001-owner-decisions.md). Technical profile is proposed for independent review; no production implementation authorization is granted.
- **Baseline:** Internal adversarial review package on `security/pl-sec-001-independent-review`, commit `026ee85d64758362f6114c8ab8c8b7e444af4acc`; it reviewed code/docs baseline `06034bbf065dd1a944429331f79cc2daa4980927`.
- **Current branch inspected:** `feat/pl-imp-004-local-discovery-transport`, HEAD `07411fe4d7a3cbd2e08fdf10df1d0a3d5665a52d`. The review commit is not an ancestor of the current branch. The original review package was read directly from its commit and has not been edited.
- **Review-package currency check:** Both local `security/pl-sec-001-independent-review` and `origin/security/pl-sec-001-independent-review` point to `026ee85d64758362f6114c8ab8c8b7e444af4acc`; no later commits or changes to `docs/security` exist on that branch.
- **Security gate:** NOT PASSED. **Independent review:** NOT COMPLETED. **PL-IMP-005:** not authorized by this plan.

This document turns the nine original findings into a dependency-ordered work proposal. Owner policy choices are now resolved as recorded in the current register; technical details remain subject to independent review. All production pairing/session implementation remains blocked by OD-001 until a genuinely independent written assessment is completed.

The detailed proposed contract is [PL-SEC-002 normative profile](PL-SEC-002-normative-security-profile.md), with its [state machine](PL-SEC-002-protocol-state-machine.md), [interoperability contract](PL-SEC-002-cryptographic-interoperability.md), [verification plan](PL-SEC-002-security-verification-plan.md), and [review package](PL-SEC-002-independent-review-package.md). Proposed wire encodings and numeric limits are not accepted implementation facts until independent review resolves the documented open parameters.

## 1. Authoritative source and current boundary

The authoritative review package is pinned to the exact review commit above. It contains the original independent-review report, findings register, owner decision register, protocol state model and security acceptance matrix. The package classifies itself as an internal adversarial self-assessment: no external qualified reviewer was obtained. Its four High and five Medium findings are design gaps/evidence limits, not confirmed production exploits. See the [original review package at its fixed commit](https://github.com/bremin184/peerlink/tree/026ee85d64758362f6114c8ab8c8b7e444af4acc/docs/security) and this branch's [finding-by-finding triage](PL-SEC-001-finding-triage.md).

Current PL-IMP-004 code remains deliberately unauthenticated. It advertises and resolves untrusted DNS-SD candidates and runs one bounded TCP connectivity probe/ack. It creates no DeviceId, verified identity, trust record, authentication result, authorization grant or secure session. Core ports for identity verification, trust lookup and feature authorization are contracts only; the test identity verifier rejects all proofs. Do not treat discovery, endpoint reachability, TLS encryption, key possession or a capability offer as interchangeable security properties.

| Term | Meaning in this plan | What it does not establish |
|---|---|---|
| Discovery | A service locator was observed | Identity, consent or trust |
| Reachability | A network endpoint completed a transport/probe exchange | Identity or a secure channel |
| Identity | A presented public key maps to a stable DeviceId | That the local user trusts it |
| Authentication | A live peer proved possession of the expected key and bound it to a fresh session | User consent to pair or permission to use a feature |
| Trust | A local policy record admits an authenticated identity | Permission for any operation |
| Authorization | Current local policy allows one specified operation for this peer | Session encryption or a trustworthy peer by itself |
| Session | A fresh authenticated channel with explicit lifecycle | Authorization beyond each checked operation |

### Product constraints preserved

- Local pairing and routine operation must not require a cloud account or service. Cloud/relay remains optional and outside the core trust decision.
- Keep offline-first/local-first operation and support both Windows and Android; distinguish shared protocol guarantees from platform-specific provider evidence.
- Require an explicit two-sided ceremony for initial trust. A discovered or reachable device is never trusted automatically.
- After successful trust, routine reconnection should not repeat pairing or SAS unless identity/trust changes or recovery is required. Keep ordinary use low-friction while preserving per-operation permission checks and visible revocation/recovery prompts.
- Core identity, pairing, trust and authorization must not depend on optional plugins or third-party executable packages.

## 2. Target architecture and security invariants

The plan keeps the existing architecture boundaries: `peerlink-core` owns domain values and ports; `peerlink-protocol` owns wire types and framing; the engine coordinates policy and lifecycle; platform adapters invoke Windows CNG and Android Keystore signing operations; platform UIs own user consent. The actual crate/bridge placement and wire changes must be confirmed in the approved ADR/spec updates before implementation.

1. **Bootstrap:** Discovery is only a candidate. QR/manual endpoint input is bounded, untrusted and starts no connection until the user explicitly initiates pairing. No cloud account or cloud rendezvous is required.
2. **Identity:** Preserve the documented DeviceId formula based on domain-separated SHA-256 of canonical DER SPKI. Validate the public-key/certificate profile. Names, IP addresses and QR origin never define identity.
3. **Authentication profile:** Use TLS 1.3 only, with explicit mutual identity verification and a single reviewed application transcript bound to both role-ordered identities, fresh nonces, pairing ID/profile and the exact TLS exporter. No plaintext fallback. A TLS library choice alone does not approve the PeerLink profile.
4. **Canonical transcript:** Recommend a versioned, domain-separated, deterministic-CBOR profile with exact field IDs/types/order, size rules, presence semantics, capability normalization, digest preimage and reject rules. Do not sign raw Protocol Buffers. Require fixed Rust/Kotlin byte and digest vectors before wiring the profile into a connection.
5. **TLS resumption:** Recommend disabling 0-RTT and initially disabling session resumption. Reconsider resumption only with explicit ticket binding to identity/trust version/profile, fresh revocation checks, expiry/invalidation and replay tests. OD-003 remains an owner decision.
6. **Signature profile:** Specify application transcript signature encoding separately from TLS signature encoding. A candidate recommendation for review is fixed-width 32-byte big-endian `r || s`, with strict scalar validation and a clearly specified low-S policy. Verify CNG/Android normalization and independent vectors before adopting it; it is not approved by this plan.
7. **Human pairing:** Display the intended peer identity and identical transcript-derived SAS on both endpoints; require explicit local confirmation on both sides. SAS is a comparison check only. Define aggregate retry/cooldown behavior across new QR IDs, process restarts and endpoint changes; do not silently reset the attempt budget.
8. **Trust persistence:** Use local durable state with explicit consent, pending, active and in-doubt semantics. Bind messages and receipts to identity, pairing ID and transcript. Pending/in-doubt state cannot admit trusted sessions or sensitive operations. Do not promise instantaneous distributed atomicity under partition; specify asymmetry and recovery UX.
9. **Authorization:** Default deny every sensitive feature and operation. Bind each grant to peer DeviceId, stable feature/operation/scope identifiers, version, consent, lifetime and revocation state. Check authorization at the final side-effect boundary. Trust/capability alone never authorizes.
10. **Revocation/recovery:** Local revocation immediately blocks local admission and closes eligible sessions. Explain that remote offline devices learn revocation only on a later authenticated exchange; no global instant revocation exists. Changed/lost/duplicated keys never silently replace an identity or inherit grants.
11. **Local data:** Decide whether same-user malware/rollback is in scope. Encryption-at-rest alone is not integrity or rollback defense. If state freshness cannot be established after restore, fail closed and require explicit recovery/re-pair rather than re-enable stale grants.
12. **Resource safety:** Set numeric input, certificate, endpoint, handshake, signature and retry limits before parsing/persisting. Reject malformed/oversized input before expensive work or side effects; bound queues, concurrency, signing wait and timeouts.
13. **Platform assurance:** Keep software-backed and hardware-backed key assurances separate. Never fall back silently to exporting PKCS#8 into app memory. Report assurance as unknown when the OS cannot prove it. Keep offline/local-first operation and core security independent of optional plugins.

An installation cloned with the same private key and SPKI is cryptographically the same identity under this DeviceId formula; the protocol alone cannot prove it is a different physical device. Multiple IP addresses for one host are normal and are not clone evidence. Recovery policy must avoid silent key replacement and clearly state which provider/OS signals can identify a conflict and which clone cases remain indistinguishable.

The [updated planning acceptance matrix](PL-SEC-001-security-acceptance-matrix.md) defines observable exit evidence. These are recommendations, not current behavior.

## 3. Alternatives and trade-offs that need review

| Question | Alternatives | Recommended starting point | Trade-off / required approval |
|---|---|---|---|
| Transcript encoding | Raw protobuf; deterministic CBOR; fixed custom binary | Deterministic CBOR with closed typed schema and vectors | CBOR supports typed structured fields but still needs exact constraints. Raw protobuf is rejected as a signature encoding because canonical byte serialization is not guaranteed. Security owner/reviewer must approve the profile. |
| Routine TLS resumption | Disable; enable ticket-bound resumption; allow 0-RTT | Disable resumption initially and prohibit 0-RTT | Simpler revocation/fresh-auth reasoning with extra handshake latency. OD-003 owner decision. |
| Bilateral trust completion | Best-effort local writes; pending/commit receipts and in-doubt recovery; central coordinator | Local pending/in-doubt state with authenticated idempotent receipts and no operation access until locally complete | No cloud coordinator and no claim of distributed atomicity. More recovery prompts. OD-007 owner decision. |
| SAS ceremony | Retain four-character 20-bit check; use longer comparison; replace with another reviewed protocol | Keep only if peer identity is visible and aggregate retries are strictly bounded; assess a longer value in usability review | More comparison work vs lower cumulative guess/consent-fatigue risk. OD-002 owner decision. |
| Signature encoding | ASN.1 DER; fixed-width `r || s` | Evaluate fixed-width encoding and strict low-S rule as a cross-provider profile | Fixed width simplifies exact parsing, but CNG/Keystore conversion and compatibility must be proven. This plan does not settle the final encoding. |
| Provider floor | Require hardware backing; accept explicitly labeled software-backed signing | Permit software-backed keys only with accurate assurance and no silent fallback; keep hardware claims evidence-based | Hardware-only may exclude devices/change platform floor. OD-004 owner decision. |
| Local rollback threat | Treat same-user modification/rollback as in-scope; document it out-of-scope; rely on encryption alone | Treat trust/grant alteration as in-scope and fail closed where rollback freshness cannot be proven | Platform integrity and monotonic-state capabilities vary. OD-008 owner decision; encryption alone is not sufficient. |
| Key replacement | Auto-adopt new key; continuity proof; new identity/re-pair | Never silently replace; prove continuity with old/new keys and user confirmation or create a new identity and re-pair | Re-pairing can lose continuity but prevents silent identity takeover. OD-009 owner decision. |

## 4. Implementation work packages

All packages below are conditional proposals. Each needs a separately authorized task with scope, source changes, tests and review. No implementation is performed here.

### RP-00 — Owner decisions and reviewer engagement

- **Scope:** Resolve OD-001–OD-010; appoint an independent qualified protocol/applied-cryptography reviewer; define supported platform floors and threat boundary; inventory affected requirements/ADRs.
- **Prerequisites:** Owner review of this plan and triage.
- **Deliverables:** Dated decision record with rationale and accountable owner; reviewer scope and engagement; approved security objectives; updated ADRs/spec change list.
- **Components:** Documentation and governance only.
- **Tests/evidence:** Decision consistency check; no code tests. Reviewer confirms scope covers transcript, TLS, trust, authorization and platform keys.
- **Acceptance / gate:** All blocking decisions have explicit dispositions, no conflicting product requirements remain, and review is booked. Owner approval required. This package does not authorize code.

### RP-01 — Security profile specification

- **Scope:** Freeze byte-level transcript/QR/signature profile, TLS roles and verifier behavior, SAS/retry rules, numeric limits, session freshness and version/downgrade policy.
- **Prerequisites:** RP-00; PLSEC-001/002/005/006/007 owner/security dispositions.
- **Deliverables:** Versioned normative profile, threat-to-control mapping, field/length/range tables, exact domain/digest/signature rules, negative vectors and wire-change proposal if needed; amended ADR-014–017.
- **Components:** `docs/connectivity/identity-and-pairing.md`, `communication-protocol.md`, `peerlink-v1.proto` only through a reviewed schema change, ADRs and security package.
- **Tests/evidence:** Independently authored Rust/Kotlin known-answer vectors and mutation cases at spec stage; check exact consistency across prose/schema/ADRs.
- **Acceptance / gate:** Security architecture owner accepts the normative profile and independent reviewer provides written design assessment before production authentication code.

### RP-02 — Canonical transcript and parser foundation

- **Scope:** Implement pure encode/decode/validation functions for the approved transcript and QR profile; no live pairing enablement.
- **Prerequisites:** RP-01 approved; wire/schema authorization where applicable.
- **Deliverables:** Bounded parser/encoder, versioned test vectors, explicit reject errors and fuzz targets.
- **Components:** Protocol/profile module (placement confirmed at RP-01), `peerlink-protocol`, Rust core interfaces and matching Kotlin codec/test fixture consumer.
- **Tests/evidence:** Cross-language exact bytes/digests, all field mutation/order/length/role/absence/unknown-field tests, QR boundaries, fuzz/property tests, unsupported profile/version and no-side-effect tests.
- **Acceptance / gate:** Same vectors pass Rust and Kotlin; malformed/noncanonical data rejects before network or persistence; review of test corpus. No trust/session is created.

### RP-03 — Identity keys, signatures and TLS peer authentication

- **Scope:** Implement provider-backed identity proof, TLS 1.3 verifier for both roles and exact binding between certificate SPKI, DeviceId, QR pin/current trust and approved transcript. 0-RTT prohibited; resumption disabled for first implementation.
- **Prerequisites:** RP-01 reviewer approval, RP-02 codec vectors, OD-003/OD-004 dispositions.
- **Deliverables:** Rustls verifier/session adapter, CNG and Android Keystore signer adapters, explicit assurance reporting, failure-closed certificate and signature validation.
- **Components:** Core identity/verifier ports, Rust engine/security adapter, Windows CNG proof-to-product adapter, Android Keystore adapter/bridge; ADR-014/015/016/022.
- **Tests/evidence:** In-memory Rustls peer tests for missing/wrong client auth, identity mismatch, pin mismatch, stale/revoked key, downgrade, replay/context mismatch and no 0-RTT; cross-provider vectors; signing timeout/cancel behavior.
- **Acceptance / gate:** Mutual proof verified on both initiator/responder roles; no trust or feature permission implicitly created; independent reviewer checks exact configuration before live pairing.

### RP-04 — Crash-safe trust and recovery

- **Scope:** Define and implement durable local consent/prepare/commit/in-doubt/recovery semantics and trust repository. Never treat uncertain state as active permission.
- **Prerequisites:** RP-00 OD-007/OD-010 decisions; RP-01 authenticated message semantics; RP-03 verified identity.
- **Deliverables:** State transitions, idempotent authenticated receipts, schema/migrations, recovery UX and revocation behavior.
- **Components:** Core pairing/trust domain, storage repository, engine admission/session close; data/storage architecture and ADR-021/022.
- **Tests/evidence:** Fault injection at every write/message/ack, crash/restart, duplicate/out-of-order messages, DB full/corruption, network partition and restore; no sensitive access in pending/in-doubt states.
- **Acceptance / gate:** State either converges through authenticated reconciliation or remains non-authorizing until explicit discard/re-pair; local revoke blocks admission immediately. Owner accepts residual asymmetric/in-doubt UX.

### RP-05 — Default-deny operation authorization

- **Scope:** Define stable feature/operation/scope descriptors, consent UX and grant lifecycle; enforce policy immediately before side effects.
- **Prerequisites:** RP-00 OD-006; authenticated peer/session from RP-03; trust semantics from RP-04. Policy schema can be designed in parallel, but no sensitive feature work starts early.
- **Deliverables:** Default-deny grants, central `FeatureAuthorizer` implementation, grant persistence/versioning, queued/running revoke rules and audit-safe events.
- **Components:** Core authorizer port, engine request dispatcher, feature adapters/UI and grant repository.
- **Tests/evidence:** Table-driven all-operation allow/deny; absent/expired/narrow/revoked/stale/overbroad grant; trusted peer/capability alone denied; revoke races cancel queued and scoped continuous-consent operations.
- **Acceptance / gate:** Every sensitive side effect has one mandatory authorization check; no bypass through direct feature adapter invocation; security owner reviews operation inventory.

### RP-06 — Abuse limits, key lifecycle and platform behavior

- **Scope:** Implement approved aggregate SAS retry/cooldown, numeric parser/handshake quotas, key loss/invalidation/clone/replacement and trust DB integrity/restore policy.
- **Prerequisites:** RP-00 OD-002/004/005/008/009; relevant RP-01 input/profile rules and RP-03/RP-04 interfaces.
- **Deliverables:** Bounded rate state, provider-specific recovery, restore/rollback handling and documented assurance classes.
- **Components:** Pairing attempt manager, QR/cert parser, CNG/Android Keystore adapters, storage and platform UX.
- **Tests/evidence:** Attempts across new IDs, process restart and spoofed endpoint; provider locked/invalidated/deleted/restored; duplicate DeviceId concurrent use; modified/rolled-back DB; all numeric caps and resource ceilings.
- **Acceptance / gate:** Every fallback and reset is explicit; no silent trust or key replacement; platform evidence supports stated assurance. Owner accepts threat-boundary and recovery UX.

### RP-07 — Cross-platform security validation and independent reassessment

- **Scope:** Combine reviewed profile and implemented work on supported Windows/Android, close findings only against evidence, then obtain independent re-review.
- **Prerequisites:** RP-02 through RP-06 as applicable; qualified reviewer independent of implementation authors.
- **Deliverables:** Release-gate evidence bundle, updated original-finding dispositions with reviewer identity/date, residual risks and final acceptance decision.
- **Components:** Supported Windows client, Android API/device matrix, Rust/Kotlin protocol, TLS, providers, trust store and authorizer.
- **Tests/evidence:** Cross-language vectors; Windows/Android TLS and identity; QR substitution/replay/downgrade; persistence crash recovery; trust/revoke/authz; Android Keystore level, lifecycle/permission; fuzz/resource; logs/privacy; LAN E2E.
- **Acceptance / gate:** Every required property in the matrix has test evidence; independent reviewer explicitly closes or leaves each finding open; owner accepts residual risks. Only then may a separate task request production pairing authorization.

## 5. Dependency order

```mermaid
flowchart TD
    R0[RP-00: owner decisions + independent reviewer]
    R1[RP-01: approved security profile]
    R2[RP-02: transcript and parser foundation]
    R3[RP-03: keys, signatures, TLS identity]
    R4[RP-04: durable trust and recovery]
    R5[RP-05: default-deny authorization]
    R6[RP-06: abuse limits and platform lifecycle]
    R7[RP-07: cross-platform validation + independent reassessment]
    R0 --> R1 --> R2 --> R3 --> R4 --> R5 --> R7
    R1 --> R6
    R2 --> R6
    R3 --> R6
    R4 --> R6
    R5 --> R7
    R6 --> R7
```

RP-05's operation inventory and test scaffolding may be designed in parallel with RP-02/03, but enforcement is not useful without authenticated peer identity and defined trust. RP-04 persistence recovery can be specified alongside RP-02; it must consume authenticated messages only after RP-03. RP-06 limits can be selected during RP-01 and implemented after the required owner choices. Integration, UI and feature data operations wait for their gates.

## 6. Validation without Android runtime, and later device requirements

Android emulator installation/runtime is **not** a prerequisite for this planning task. Before device availability, the following are useful but have defined limits:

- **Rust unit/property tests:** transcript/QR codecs, limits, signature validation, state transitions, default-deny policy, nonce/replay rules, cancellation and fault injection with deterministic fake provider/storage ports.
- **Protocol fixtures:** exact Rust/Kotlin bytes, digest, signatures, version negotiation and malformed/duplicate/oversized cases. Fixtures prove codec agreement, not Android Keystore behavior.
- **Desktop integration:** Rustls client/server tests with generated test identities, peer-verifier and exporter binding, resumption disabled, restart/fault-injected repositories, network/parser abuse. Windows can exercise actual CNG; desktop tests cannot prove Android security level or lifecycle behavior.
- **Static and build checks:** Rust formatting/Clippy/tests, Kotlin compilation/lint where configured, dependency/advisory checks, source review for no plaintext fallback, no 0-RTT, no secret logging and bounded parsing. Passing static analysis is not a protocol audit.

Eventually required Android device tests include API 29+ provider creation/signing/export refusal, API-specific assurance classification (including API 29–30 behavior), lock/unavailable/invalidation/deletion/restore, signature vector agreement with CNG/Rust, app process death/lifecycle, local-network permissions for the selected target SDK, NsdManager behavior, and recovery UX. Device evidence must name model/API/security level and must not be inferred from compilation or mocks. Cross-device Windows–Android authentication and trust tests require actual device/LAN runs after implementation; no such evidence exists now.

## 7. Owner decisions — historical proposal, superseded

The following table preserves the original choices offered for owner review. Its former “choice needed” and “recommended” framing is superseded by the [current owner decision register](PL-SEC-001-owner-decisions.md): all ten policy positions were approved on 2026-12-08. The historical register at the fixed review commit remains unchanged. Technical parameters within the profile remain open for independent review.

| Decision | Choice needed | Recommended default for owner review | Consequence if selected |
|---|---|---|---|
| OD-001 | Qualified independent reviewer and gate | Require written independent reassessment before production pairing | Adds review time/cost; needed because the internal review is not independent |
| OD-002 | SAS length and comparison ceremony | Keep 20-bit only with visible peer identity and aggregate bounded attempts; evaluate longer value | Longer value adds comparison friction; current retry rule is insufficient |
| OD-003 | TLS tickets/resumption/early data | No 0-RTT; disable resumption initially | More handshake latency; reduces early-data replay and stale-ticket ambiguity |
| OD-004 | Provider floor/assurance | Allow clearly labeled software-backed signing, with no silent fallback; hardware claims require proof | Hardware-only may raise minimum device requirements |
| OD-005 | QR/manual endpoint pairing | Require explicit user start; endpoint hints are routing-only; permit manual endpoint only through visible UI | Adds a user step and avoids background probing |
| OD-006 | Post-pair feature permissions | Default deny each feature and operation; require scoped separate grants | More setup steps, stronger least privilege |
| OD-007 | Crash/loss during trust commit | Pending/in-doubt state; block sensitive work; reconcile or explicit discard/re-pair | Recovery prompt possible; do not claim distributed atomicity |
| OD-008 | Same-user malware/rollback scope | Treat trust/grant tampering as in scope; define fail-closed restore behavior; keep full OS compromise as residual | More platform storage complexity; rollback guarantees may differ |
| OD-009 | Lost, invalidated, restored or duplicate identity | Never silently replace; continuity proof or new identity/re-pair and explicit old-device removal | Possible loss of continuity and re-pairing |
| OD-010 | Remote revocation while peer offline | Local close is immediate; remote notice is delayed until later authenticated contact | No claim of instant global revocation |

## 8. Recommended next milestone

**Next milestone: obtain and complete the independent review of the PL-SEC-002 package.** PL-SEC-003 transcript/QR codec is not yet safe: transcript signature wire form, SAS derivation, QR/certificate limits, retry budget, certificate profile, and trust-commit wire semantics still require reviewer agreement. Reassess a pure codec only after those parameters are frozen and independent review explicitly permits that scope. Production pairing remains gated by OD-001 and later verification evidence.

## Related documents

[Finding triage](PL-SEC-001-finding-triage.md), [planning acceptance matrix](PL-SEC-001-security-acceptance-matrix.md), [remediation readiness report](PL-SEC-001-remediation-readiness-report.md), [identity and pairing](../connectivity/identity-and-pairing.md), [security architecture](security-architecture.md), [threat model](threat-model.md), [data/storage architecture](data-and-storage-architecture.md), [implementation roadmap](../engineering/implementation-roadmap.md), [testing strategy](../engineering/testing-and-quality-strategy.md), ADR-014–017/022 and the [PL-IMP-004 matrix](../engineering/PL-IMP-004-validation-matrix.md).
