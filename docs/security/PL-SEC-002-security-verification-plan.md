# PL-SEC-002 — Security Verification Plan

**Status:** Proposed test plan. No pairing/authentication tests are claimed executed. Rows require an accepted independent-review profile before acceptance testing.

| Requirements | Positive evidence | Negative / fault-injection evidence | Execution tier | Acceptance |
|---|---|---|---|---|
| SEC-REQ-001–005 identity/lifecycle | Rust and platform key creation, SPKI and DeviceId vectors; assurance label | Wrong curve, malformed SPKI, mismatch, export attempt, invalidation, restore, identity replacement, same-key clone limitations | CI + Windows client + Android runtime | All identical vectors; no silent replacement/fallback; platform claims evidenced |
| SEC-REQ-006–009 TLS | Mutual TLS 1.3 with exact expected key and exporter | TLS 1.2, missing cert, wrong key, revoked/stale trust, wrong exporter connection, 0-RTT/resumption attempt, plaintext fallback | CI + Windows + Android runtime | TLS 1.3 only; every invalid case closes and denies |
| SEC-REQ-010–014 transcript/proof | Golden CBOR, digest and role proof vectors shared across Rust/CNG/Android | Every field changed, role reflection, replay, downgrade, unknown/duplicate key, indefinite form, non-shortest encoding, high-S, invalid scalar, wrong purpose | CI property/fuzz + Windows + Android runtime | Byte-identical outputs; all malformed/modified inputs rejected before state change |
| SEC-REQ-015–020 pairing/SAS | User-initiated two-device pairing with same identity/SAS and both confirmations | No user action, QR substitution/expiry, endpoint abuse, wrong SAS, repeated attempts across QR/restart/address, one-sided consent, cancellation, timeout, lost link | CI state model + Windows/Android UI + two devices | No unsolicited pairing; retry budget persists; only bilateral exact-context consent progresses |
| SEC-REQ-021–024 trust/recovery | Durable prepare/commit/reconcile on both peers | Crash after each write/message, lost final ACK, duplicate/out-of-order receipts, partial DB write, tamper, rollback, backup restore, unavailable freshness | CI fault injection + real storage on Windows/Android | Pending/InDoubt never authorizes; only reconciled active state admits; corruption/unknown freshness fails closed |
| SEC-REQ-025–026 authorization/revoke | Narrow grant allows only specified operation; local revoke blocks | Missing/stale/expired/overbroad grant, capability-only request, queue race, revocation during operation, offline peer | CI + platform integration | Default deny and last-moment check; local revoke immediate; offline delay accurately represented |
| SEC-REQ-027 resource/failure limits | At-limit inputs and normal cancellation | Over-limit QR/cert/map/frame, malformed CBOR, queue/concurrency exhaustion, slow peer, memory pressure, storage full | CI fuzz/load + platform integration | Bounded resource use; side-effect-free rejection; no process crash or weaker fallback |

## CI versus device evidence

CI can run deterministic Rust vectors, parser/property/fuzz tests, state-machine tests, persistence fault injection, TLS configuration checks, and generated protocol reproducibility. Hosted Windows/Ubuntu CI is not proof of Windows client UX or CNG assurance. Android compilation is not runtime proof. Android runtime requires a named API 29+ emulator/device with actual keystore/network/lifecycle checks. LAN interoperability requires Windows client and Android device on the same controlled LAN, bidirectional discovery/resolution and authenticated protocol tests; one endpoint resolution is insufficient.

## Evidence record template

For every run record requirement IDs, commit, command/build, test fixture version, OS edition/build/API, device model/provider assurance, network conditions, expected/actual result, logs with sensitive values removed, reviewer and date. A missing environment is **NOT RUN**, never pass. Keep Android runtime and Windows–Android LAN evidence separately identified.

## Release acceptance gate

No security criterion passes by documentation alone. Acceptance requires all normative profile choices frozen, independent written review and disposition of findings, cross-platform vectors, negative/fault evidence, supported-device runtime evidence, owner residual-risk decision and updated matrix. PL-IMP-004 discovery/probe evidence does not satisfy these checks.

## Related

[Normative profile](PL-SEC-002-normative-security-profile.md), [state machine](PL-SEC-002-protocol-state-machine.md), [independent-review package](PL-SEC-002-independent-review-package.md), [PL-SEC-001 acceptance matrix](PL-SEC-001-security-acceptance-matrix.md).
