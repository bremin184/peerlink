# PL-SEC-001 — Connectivity Security Review

**Review classification: INTERNAL ADVERSARIAL SELF-ASSESSMENT**
**Independent security review: NOT COMPLETED**
**Overall assessment: NOT READY FOR PRODUCTION PAIRING**
**Security gate: NOT PASSED**
**Baseline reviewed:** `06034bbf065dd1a944429331f79cc2daa4980927`
**Date:** 2026-12-01

## Reviewer and independence

This report was prepared by Codex (GPT-6) as the implementation assistant for this repository. No external security engineer or independent review service was obtained, and no professional qualifications are claimed. This agent contributed to the PL-IMP-003 work and therefore is not independent of the project work. The assessment below is useful adversarial preparation only. It is **not** a cryptographic audit, independent approval, or substitute for qualified human review.

## Scope and material reviewed

The review reconstructed the proposed path from discovery through authorization and examined the identity, QR bootstrap, TLS 1.3, RFC 9266 exporter, deterministic-CBOR transcript, signatures, SAS, trust persistence, revocation, feature grants, and stated platform key protections.

Material reviewed at the stated baseline:

- `docs/connectivity/identity-and-pairing.md`, `communication-protocol.md`, `peerlink-v1.proto`, `transport-architecture.md`, `session-management.md`, `device-discovery.md`, `connection-orchestration.md`, and `file-transfer.md`.
- `docs/security/connectivity-security-design-review.md`, `security-architecture.md`, `threat-model.md`, and `data-and-storage-architecture.md`.
- ADR-014, ADR-015, ADR-016, ADR-017 and ADR-022; `docs/engine/domain-model-and-state-machines.md`; `docs/foundation/requirements-traceability.md`.
- Rust domain, protocol and engine crates; the PL-IMP-003 provider contract and Windows/Android proof projects; the PL-IMP-003 report and CI workflow.

No production TLS transport, identity verifier, pairing handler, trust repository, authorization enforcement, Android Keystore runtime adapter, or trust-commit implementation was present. Rust ports specify boundaries; the identity verifier test double rejects every proof. The protocol crate tests framing and envelope metadata, not the proposed authentication messages. The Windows POC exercised Software KSP signing through the Rustls signing interface; Android app and instrumentation sources compiled, but were not run on a device. These limits prevent implementation-level claims about the proposed protocol.

## Method

1. Reconstruct the specified exchange in order and compare the schema and domain state machine to the prose.
2. Challenge each claimed security property with the listed attacker capabilities, including failure and restart cases.
3. Separate a documented control from one implemented and tested. Treat missing details as unresolved, not implicitly secure.
4. Classify design gaps by the impact they could have if implemented as currently described. Since trusted connectivity is not implemented, findings describe design blockers and evidence gaps, not observed production exploits.

## Reconstructed proposed protocol

1. Discovery yields an untrusted, expiring endpoint. A user scans a QR or enters a direct endpoint for a user-initiated pairing attempt.
2. The QR supplies a version, public self-signed certificate, SPKI-derived DeviceId, random 16-byte pairing ID, timestamps and optional untrusted routing hints. The presenter keeps a five-minute monotonic attempt deadline.
3. The peers establish TLS 1.3. For QR pairing, the scanner pins the presented identity to the QR. Both peers exchange 32-byte nonces and negotiate a profile; the responder echoes the pairing ID.
4. Both sides obtain `tls-exporter` using RFC 9266's prescribed label, empty context and 32-byte output. Each constructs a transcript with initiator/responder identities, nonces, pairing ID (or explicit empty value), selected profile/version, negotiated capabilities/limits and exporter bytes; both sign its digest with the identity key.
5. Both peers derive and display a transcript-based 20-bit, four-character SAS. Each user is expected to confirm the intended device and matching value. Each side then stores its own trust record after proof and both confirmations.
6. The pairing channel closes. A later TLS 1.3 connection checks a locally trusted exact identity. Authorization is separate and should check local feature/operation grants.

This reconstruction follows the documentation. It does not establish that either platform implements the flow or that the custom composition is secure. The review findings identify what must be nailed down before an implementation can be assessed.

## Findings summary

| ID | Severity | Finding | Status |
|---|---|---|---|
| PLSEC-001 | High | Authentication transcript is not a byte-exact, testable profile | Open; blocks pairing implementation |
| PLSEC-002 | High | TLS client identity, resumption and 0-RTT policy are incomplete | Open; blocks trusted session implementation |
| PLSEC-003 | High | Bilateral trust commit has no crash-safe distributed completion/reconciliation protocol | Open; blocks trust persistence |
| PLSEC-004 | High | Feature authorization lacks a complete default-deny policy and operation contract | Open; blocks sensitive feature implementation |
| PLSEC-005 | Medium | SAS retry limits and cooldown do not bound attempts across pairing resets | Open; owner decision and design required |
| PLSEC-006 | Medium | QR parsing and time-validity limits are described but not numerically specified | Open; blocks bootstrap implementation |
| PLSEC-007 | Medium | Signature wire encoding and cross-provider acceptance policy are incomplete | Open; blocks cross-platform authentication |
| PLSEC-008 | Medium | Local trust/grant database modification and rollback threat is unresolved | Open; owner threat-model decision required |
| PLSEC-009 | Medium | Identity cloning and provider/key replacement behavior is not fully defined | Open; platform and owner decision required |

Detailed attack cases and required fixes are in the [findings register](PL-SEC-001-findings-register.md). Acceptance status by security property is in the [acceptance matrix](PL-SEC-001-security-acceptance-matrix.md). The proposed lifecycle, including failure and recovery states, is in the [protocol state model](PL-SEC-001-protocol-state-model.md). Owner choices are collected in the [decision register](PL-SEC-001-owner-decisions.md).

## Threat-model validation

| Threat | Attacker capability / precondition | Objective and affected property | Existing mitigation in design | Remaining weakness / required remediation and verification |
|---|---|---|---|---|
| Malicious device on same Wi-Fi | Can connect to a discovered/listening endpoint | Impersonate peer or invoke features; authentication, authorization | Discovery is untrusted; TLS identity and user confirmation proposed | Exact TLS verifier and grant enforcement are absent. Test unknown identity, wrong pin, revoked identity and every denied operation. |
| Rogue discovery responder | Can publish spoofed mDNS/service data | Redirect victim to attacker; identity | Candidate is not identity; endpoint freshness and live identity proof proposed | No discovery implementation/test. Verify spoofed records never cause implicit trust or silent pairing. |
| QR substitution | Can replace/relay printed or displayed QR | Make user trust attacker identity; identity/consent | Self-signed cert is not treated as trust; both users compare SAS | A complete substitution remains possible if user confirms wrong peer. Show stable peer identity alongside SAS and test substitution UX. |
| Transparent relay | Can forward traffic between distant devices | Defeat perceived proximity; user intent | Design expressly says physical proximity is not proven | No protocol can establish proximity from this exchange. Product must not claim it; verify UI does not imply proximity proof. |
| Replay of old pairing attempt | Captures and resends an expired/cancelled QR or messages | Complete stale attempt; freshness | Random pairing ID, active presenter state, expiry, nonces and exporter proposed | No runtime replay cache/state or tests. Test replay after cancel, expiry, success and process restart; same-ID parallel attempts. |
| Malicious endpoint hint | Supplies attacker-chosen IP/port in QR | Probe local services or cause unsafe route; input safety | Hints are untrusted routing only | No endpoint policy, connection timing or destination restriction specified. Require explicit user-started connection and test loopback, link-local, multicast and malformed endpoint values. |
| Impersonate an already trusted device | Knows DeviceId/certificate but not key, or controls cloned key material | Gain trusted admission; identity | Exact trusted DeviceId/key and signature possession are proposed | No verifier/trust store exists; cloning and rollback unresolved. Test wrong key under trusted ID, duplicate identity and restored state. |
| Stolen/compromised device | Has device or can invoke its local app/provider | Use existing trust/grants and read authorized data | Per-operation permissions, revocation and OS keystore proposed | A compromised app can ask provider to sign; hardware does not protect authorized data from the live endpoint. Test revoke/session close; disclose residual risk and minimize grants. |
| Local application-data modification | Can modify or roll back same-user DB/backup | Add trust/grants or undo revocation; trust/authorization | App-private SQLite, transactions and corruption handling proposed | App-private storage is not tamper-proof against same-user malware/rollback. Define the threat boundary and test modified/rolled-back trust and grant data. |
| Key loss/invalidation | Restore app data without OS key, lock/reset device, provider invalidates key | Silent replacement or unavailable identity; identity continuity | No private-key backup; key loss means new identity/re-pairing; no silent fallback | Recovery and key replacement are not implemented. Test locked/unavailable/invalidated key and confirm old trust is not silently remapped. |
| Repeated SAS guessing | Active MITM can induce pairing attempts and observe user decisions | Guess 20-bit SAS or fatigue user; peer authentication | Three mismatch attempts then cooldown proposed | Cooldown duration, resets, persistence and aggregate per-peer/device rate are unspecified. Specify budget and test restarts, new QR IDs and address changes. |
| Malformed protocol messages | Network peer sends malformed, duplicate, truncated or oversized data | Parser confusion, crash or policy bypass; robustness | Frame limits, protobuf checks and typed errors exist in foundation | Current parser does not implement authentication-message validation or CBOR. Add parser bounds, duplicate semantics and fuzz/regression tests before trust code. |
| Resource exhaustion | Sends many handshakes, large certs, QR inputs or repeated failed attempts | Exhaust memory/CPU/provider/queues; availability | Bounded frame, queue and concurrency goals; pre-auth rate limits proposed | Numeric cert/QR limits, handshake CPU limits and per-source/global quotas are not complete. Load-test the exact limits on floor devices. |
| Network interruption during trust | Disconnects/crashes between the two local durable writes | Leave only one active trust record; consistency | Prose says fail closed and restart requires new ceremony; DB transactions local | No bilateral prepare/commit/ack/reconcile messages. Fault-inject crash/lost acknowledgements at every transition and prove pending trust cannot authorize operations. |
| Malicious previously trusted device | Has valid key and active grant | Abuse authorized clipboard/file/notification features | Per-feature permissions and local revocation proposed | The peer is authenticated but may act maliciously within granted scope. Use least privilege, per-transfer consent, operation quotas, visible activity and live revocation tests. |

## Residual risks and assumptions

- A fully compromised OS or application can invoke its identity signing key and access data the app can already read, including for hardware-backed keys.
- QR substitution and transparent relay cannot be cryptographically eliminated by the self-signed certificate and 20-bit SAS. The user ceremony and honest local UI are central assumptions.
- Offline peers do not learn remote revocation until communication resumes; local revocation must immediately stop local admission and sessions.
- A 20-bit SAS is a manual comparison value, not an authenticator or authorization token. Repeated online pairing attempts increase blind-match probability and can harass users.
- Software KSP/Keystore assurance, API 29–30 reporting, copied profiles, device restore and provider invalidation remain platform-dependent and unverified.
- Protocol framing tests, a clean CI run, and standards-based cryptographic primitives do not validate PeerLink's application-level composition.

## Overall assessment and approval

The documented architecture contains sound separation principles: discovery is not identity, TLS is not trust, trust is not authorization, QR data is not a bearer credential, and software-backed keys are not described as hardware-backed. Those principles are not enough to approve implementation. The proposed transcript, TLS lifecycle, trust commit and authorization contracts still have material gaps. There is no production code against which to test the composition.

**PL-SEC-001 internal adversarial assessment: PREPARED.**
**Independent review: NOT COMPLETED.**
**Security gate: NOT PASSED.**
**PL-IMP-005 production pairing: NOT AUTHORIZED by this review.**

No production pairing/trust/TLS implementation was added. The original design documents were not silently changed. See the [PL-SEC-001 completion report](PL-SEC-001-completion-report.md).

## Normative references

- [RFC 8446 — TLS 1.3](https://www.rfc-editor.org/rfc/rfc8446.html), especially client authentication, exporters, resumption and 0-RTT replay considerations.
- [RFC 9266 — TLS exporter channel binding](https://www.rfc-editor.org/rfc/rfc9266.html).
- [RFC 8949 — CBOR deterministic encoding and duplicate-key handling](https://www.rfc-editor.org/rfc/rfc8949.html).
- [RFC 6189 — ZRTP SAS rendering](https://www.rfc-editor.org/rfc/rfc6189.html); PeerLink's proposed reuse of a rendering does not make its custom protocol ZRTP.
- [Android `KeyInfo`](https://developer.android.com/reference/android/security/keystore/KeyInfo) and [Microsoft CNG key storage properties](https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-property-identifiers).
