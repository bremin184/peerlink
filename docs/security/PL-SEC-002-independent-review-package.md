# PL-SEC-002 — Independent Security Review Package

**Review status:** NOT REQUESTED / NOT COMPLETED. This package is prepared for a qualified reviewer independent of the design and implementation. Internal or AI review is not a substitute for OD-001.

## Purpose and scope

Assess whether PeerLink’s proposed authenticated pairing and routine-session design is sound before production implementation. Review the design independently, including attack paths the authors did not identify. Scope includes identity/key lifecycle, TLS mutual authentication/exporter composition, canonical transcript and signatures, QR and endpoint bootstrap, SAS and consent, trust commit/recovery, rollback/tampering, authorization/revocation, platform adapters, resource limits and residual risk.

Out of scope for this task: changing PL-IMP-004 transport/discovery, claiming device interoperability, or implementing pairing, TLS identity, trust or grants. Current PL-IMP-004 is unauthenticated.

## Materials

- [Owner decisions OD-001–010](PL-SEC-001-owner-decisions.md)
- [Normative profile](PL-SEC-002-normative-security-profile.md)
- [Protocol state machine](PL-SEC-002-protocol-state-machine.md)
- [Cryptographic interoperability contract](PL-SEC-002-cryptographic-interoperability.md)
- [Verification plan](PL-SEC-002-security-verification-plan.md)
- [Threat model](threat-model.md)
- [Storage architecture](data-and-storage-architecture.md)
- [Existing identity/pairing proposal](../connectivity/identity-and-pairing.md)
- [Existing protocol schema](../connectivity/peerlink-v1.proto)
- Original PL-SEC-001 package pinned at commit `026ee85d64758362f6114c8ab8c8b7e444af4acc` (internal adversarial assessment, not independent review).

## Approved owner constraints

Owner approved: independent written review before production pairing/auth; visible identity plus transcript SAS and bilateral confirmation with aggregate throttling; TLS 1.3 only/no 0-RTT/initially no resumption; software-backed keys allowed if honestly labelled; explicit user initiation; default-deny narrow grants enforced at side effects; pending/in-doubt non-authorizing; trust/grant tamper and rollback in scope with fail-closed freshness; no silent identity replacement; local revocation immediate and offline notice delayed. Full OS compromise is residual risk.

## Questions for reviewer

1. Is the threat model and scope sufficient? Which omitted attacks alter the design?
2. Is the DeviceId/certificate/key-profile composition correct and implementable on Windows CNG and Android Keystore?
3. Does mutual TLS plus exporter-bound, role-ordered application transcript prevent substitution, reflection, downgrade, cross-connection confusion and replay? Are exporter usage and TLS configuration correct?
4. Are deterministic CBOR profile, field set, domain separation, proof purpose and P1363/low-S encoding unambiguous and interoperable? Which exact test vectors are needed?
5. Is QR/manual bootstrap safe under substitution, relay, expiry, endpoint abuse and scanner constraints? Are proposed byte limits viable?
6. Does the SAS provide appropriate comparison strength and usability? Are retry aggregation, budget persistence and cooldown sufficient without easy denial of service?
7. Can the bilateral trust lifecycle recover safely from every crash/message loss/restore ordering? Are there paths from pending or in-doubt to privilege?
8. Do the rollback and clone assumptions match Windows/Android platform capabilities? What can and cannot be detected?
9. Does authorization enforce least privilege at every actual side effect, including queued and in-flight operations and revocation races?
10. Are numeric limits, parser choices, error behavior and diagnostics adequate?
11. What changes and evidence are required before implementation, and what residual risks remain?

## Open parameters that block implementation

Exact certificate profile/clock rules; SAS derivation/vector; retry counts/windows/cooldown; QR/certificate size confirmation; timestamp skew; capability ID registry and numeric ceilings; trust commit wire messages; provider signature conversion and Android assurance; freshness mechanism for rollback detection. Proposed values must be accepted or amended by the reviewer. These are not owner-policy decisions and must not be filled in silently by implementers.

## Required reviewer output

Written report with reviewer identity/qualifications and independence statement; exact reviewed document revisions/commit; scope and methods; threat-model challenge; finding severity and reproduction/impact; required remediations; residual risks and explicit “acceptable for implementation” or “not acceptable” conclusion. Responses must be tracked without editing the historical PL-SEC-001 review. A later independent reassessment is required on material design changes.

## Residual risks already acknowledged

Full OS compromise can subvert local UI, storage, provider calls and authorization. A copied private key may be indistinguishable as the same cryptographic identity. Offline peers cannot learn local revocation immediately. QR/endpoints can be relayed and do not prove physical proximity. Hardware assurance varies by platform/API. These statements are not reviewer acceptance.

## Gate

Until a written independent review is received, OD-001 remains outstanding and production pairing, mutual identity authentication, trust persistence, session establishment and production authorization remain blocked. A codec-only phase is assessed in the completion report; this package itself does not authorize it.
