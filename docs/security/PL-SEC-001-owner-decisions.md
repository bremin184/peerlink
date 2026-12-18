# PL-SEC-001 — Current Owner Decision Register

**Record date:** 2026-12-08  
**Authority:** Project owner, explicit authorization in the PL-SEC-002 project conversation and pasted owner-approved profile.  
**Status:** OD-001–OD-010 **APPROVED BY PROJECT OWNER**. Policy decisions are approved; implementation remains **NOT IMPLEMENTED** unless independently evidenced. This working register does not alter the historical register in the review branch.

| ID | Approved position | Rationale and consequence | Implementation |
|---|---|---|---|
| OD-001 | Genuinely independent written security review is mandatory before production pairing/auth is implemented or accepted. Internal AI review does not count. | Keeps high-impact custom protocol composition behind external scrutiny. No production pairing/auth until written review and required changes. | NOT IMPLEMENTED; review outstanding |
| OD-002 | Transcript-derived SAS, visible peer identity, explicit comparison and confirmation on both devices; aggregate attempt limits/cooldowns; do not weaken identity checks for convenience. | Protects against unnoticed substitution while requiring a deliberate ceremony. Numeric budgets still need profile/reviewer agreement. | NOT IMPLEMENTED |
| OD-003 | TLS 1.3 only; disable 0-RTT and initially disable session resumption. | Keeps replay and fresh revocation reasoning simple; adds handshake cost. Reconsideration requires documented review. | NOT IMPLEMENTED |
| OD-004 | Software-backed keys are permitted when clearly labelled; no silent fallback or unsupported hardware claims. | Preserves broader platform support while making assurance honest. | NOT IMPLEMENTED |
| OD-005 | Pairing requires explicit user initiation; QR/manual endpoints are routing hints only. | Prevents discovery/input from granting identity or starting implicit trust. | NOT IMPLEMENTED |
| OD-006 | Sensitive operations default deny; separate narrow grants; enforce immediately before side effect. | Trust and capability negotiation cannot grant broad access. | NOT IMPLEMENTED |
| OD-007 | Pending and in-doubt trust never authorize sensitive operations; reconcile or explicitly discard/re-pair. | Lost messages/crashes cannot become implicit trust. | NOT IMPLEMENTED |
| OD-008 | Trust/grant tampering and rollback are in scope; fail closed when freshness is unknown; full OS compromise is residual risk. | Encryption alone is not anti-rollback. Unverifiable restore blocks admission. | NOT IMPLEMENTED |
| OD-009 | Never silently replace lost, invalidated, restored or duplicated identity; continuity proof or new identity plus explicit re-pair. | Prevents changed keys from inheriting peer trust/grants. Exact provider evidence and clone limits remain. | NOT IMPLEMENTED |
| OD-010 | Local revocation is immediate; offline peer notification may wait until next secure communication. | Honest distributed limitation; local admission must stop at once. | NOT IMPLEMENTED |

## Source and historical record

The approved positions are transcribed from the owner-provided PL-SEC-002 assignment dated 2026-12-08. The historical PL-SEC-001 owner register remains at [review commit `026ee85d64758362f6114c8ab8c8b7e444af4acc`](https://github.com/bremin184/peerlink/blob/026ee85d64758362f6114c8ab8c8b7e444af4acc/docs/security/PL-SEC-001-owner-decisions.md) and is not modified by this current-branch record. Its former OPEN statuses are historical; this register is authoritative for the owner’s current decisions.

Approval does not close the nine PL-SEC-001 findings, pass the acceptance matrix, or complete OD-001 review. See [remediation plan](PL-SEC-001-remediation-plan.md), [finding triage](PL-SEC-001-finding-triage.md), and [acceptance matrix](PL-SEC-001-security-acceptance-matrix.md).
