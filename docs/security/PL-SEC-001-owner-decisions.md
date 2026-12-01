# PL-SEC-001 — Owner Decision Register

**Status:** All entries are open. These are product, privacy or security-guarantee choices and are not decided by this internal assessment. Recommendations are defaults for owner review, not accepted requirements.

| ID | Decision requiring owner approval | Recommended default and trade-off | Status |
|---|---|---|---|
| OD-001 | Require a qualified independent security reviewer and keep production pairing blocked until written reassessment? | Yes. This adds time/cost but is required for confidence in a custom identity/transcript composition. AI or implementation-agent self-review is not a substitute. | Open — gate |
| OD-002 | What manual SAS size and comparison ceremony is acceptable? | Keep 20-bit only if both devices show stable peer identity + code and aggregate attempts/cooldown are strictly bounded; consider a longer value if UX supports it. Longer values improve guessing resistance but increase comparison friction. | Open |
| OD-003 | Which TLS resumption behavior is acceptable for routine sessions? | Disable 0-RTT. Initially disable session resumption, or enable only after defining ticket binding to identity/trust version, revocation checks and regression tests. This may add handshake latency. | Open |
| OD-004 | Are software-backed signing keys acceptable on supported platforms, or is hardware-backed signing required? | Permit software-backed keys only as explicitly labeled software assurance with no silent fallback; require independent platform proof before claiming hardware. A hardware-only rule would exclude some supported devices and could alter the product floor. | Open |
| OD-005 | Is no-QR/manual-endpoint pairing acceptable, and what action must start a connection to a QR hint? | Require an explicit user-started attempt and make endpoint hints routing-only; avoid background probing of arbitrary QR destinations. This adds a user step but limits unsolicited network activity. | Open |
| OD-006 | What is the default permission after pairing for clipboard, files, notifications and future remote interaction? | Default deny each capability and require separate, scoped grants. This is safer but adds setup steps. No feature should be implicitly enabled by pairing. | Open |
| OD-007 | What should users see after a crash/network loss during trust commit? | Keep trust pending/in-doubt and block sensitive actions until reconciliation or explicit discard/re-pair; this prioritizes safety but may require a recovery prompt. | Open |
| OD-008 | Is same-user malware or rollback of local app data in scope for the threat model? | Treat app-private storage as insufficient against same-user malware; explicitly decide whether to add OS-protected integrity/rollback defenses or accept and document that residual risk. Such defenses add platform complexity and may not resist a fully compromised OS. | Open |
| OD-009 | What is the user recovery behavior for lost, invalidated, restored or duplicated device identity? | Never silently replace a key; require new identity and re-pair if continuity cannot be proven. Provide a clear old-device removal/revocation path. This may lose continuity but avoids silent identity takeover. | Open |
| OD-010 | How should users understand remote revocation while a peer is offline? | State that local admission closes immediately and remote notice is delayed until communication resumes; do not imply a global instant-revocation service. | Open |

## Approval record

No owner decision was made or inferred by PL-SEC-001. Record any approval, rejection or modification here with date, owner identity, rationale and linked ADR/update. Security-sensitive decisions also require review by the qualified independent security reviewer before production implementation.
